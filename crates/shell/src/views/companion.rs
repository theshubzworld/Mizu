//! Bottom-bar walking Companion & Notification Courier (10 vector characters).
//! Renders crisp Direct2D characters patrolling the open right-side stretch of the bar,
//! with Bhangra dance, Moonwalk, Breakdance Spin, Cool Hands-Back, Patrol, Crazy Zoomies,
//! Sneaky Tiptoe, Chai Break, Sleepy Nap, live size scaling, music-reactive beat groove,
//! and Push-from-Right / Toss-Upward notification banner deliveries.
mod reactions;
mod speech;
mod activity;
mod personality;
use reactions::Reaction;
pub use reactions::observe;
pub use activity::{activity_sample, audio_changed, summary};
pub(crate) use reactions::observe_at;
use crate::layout;
use crate::state::*;
use crate::ui::*;
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::{CompanionCfg, CompanionKind, Edge, FocusBehavior, MusicBehavior, NotifDelivery, VideoBehavior, WalkStyle, WorkBehavior};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::f32::consts::{PI, TAU};
use std::time::{Duration, Instant};

pub const BANNER_W: f32 = 348.0;
pub const BANNER_H: f32 = 80.0;
pub const BASE_SIZE: f32 = 62.0;
pub const HERO_SCALE: f32 = 1.34;
pub const MIN_SIZE_MULT: f32 = 0.65;
pub const MAX_SIZE_MULT: f32 = 2.0;

/// Concrete walk/dance mood currently being performed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WalkPose {
    #[default]
    Cool,
    Patrol,
    Bhangra,
    Moonwalk,
    Spin,
    Crazy,
    Sneaky,
    Chai,
    Watch,
    Nap,
    Idle,
}

/// Live desktop situation used to adapt companion behavior automatically.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Situation {
    #[default]
    Desktop,
    Working,
    Music,
    Video,
    Focus,
}

/// Distinguish video playback (YouTube, VLC, Netflix, Twitch, etc.) from pure audio/music apps.
pub fn is_video_track(st: &State, t: &smooth_platform::media::Track) -> bool {
    let app = t.app.to_lowercase();
    let title = t.title.to_lowercase();
    let artist = t.artist.to_lowercase();
    let is_dedicated_video = ["vlc", "mpv", "mpc-hc", "mpc-be", "potplayer", "video.ui", "netflix", "primevideo", "disney", "plex", "kodi", "stremio", "movies", "kmplayer", "gom", "media player"]
        .iter()
        .any(|k| app.contains(k));
    if is_dedicated_video {
        return true;
    }
    let is_dedicated_music =
        ["spotify", "applemusic", "musicbee", "foobar", "aimp", "winamp", "tidal", "deezer", "itunes", "amazonmusic", "soundcloud", "zune", "ytmusic", "music.ui"].iter().any(|k| app.contains(k));
    if is_dedicated_music {
        return false;
    }
    let is_browser = ["chrome", "msedge", "edge", "firefox", "brave", "opera", "vivaldi", "arc", "comet", "zen", "chromium"].iter().any(|k| app.contains(k));
    if is_browser {
        // Check browser window titles for streaming video vs web music players.
        let win_titles: Vec<String> = st.wins.iter().filter(|w| !w.minimized).map(|w| w.title.to_lowercase()).collect();
        if win_titles
            .iter()
            .any(|wt| wt.contains("youtube music") || wt.contains("spotify") || wt.contains("soundcloud") || wt.contains("apple music") || wt.contains("tidal") || wt.contains("deezer"))
        {
            return false;
        }
        if win_titles.iter().any(|wt| {
            wt.contains("youtube")
                || wt.contains("netflix")
                || wt.contains("twitch")
                || wt.contains("prime video")
                || wt.contains("disney+")
                || wt.contains("hotstar")
                || wt.contains("vimeo")
                || wt.contains("crunchyroll")
                || wt.contains("bilibili")
                || wt.contains("kick")
        }) {
            return true;
        }
        if title.contains("official video") || title.contains("episode") || title.contains("trailer") || title.ends_with(".mp4") || title.ends_with(".mkv") || artist.is_empty() {
            return true;
        }
    }
    false
}

/// Detect the user's current situation on the primary screen for situational companion rules.
pub fn detect_situation(st: &State) -> Situation {
    let in_focus = st.cfg.alerts.do_not_disturb || st.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none());
    if in_focus {
        return Situation::Focus;
    }
    if let Some(t) = st.track.as_ref().filter(|t| t.playing) {
        return if is_video_track(st, t) { Situation::Video } else { Situation::Music };
    }
    let working = st.active != 0 && st.wins.iter().any(|w| w.hwnd == st.active && !w.minimized && w.monitor == st.main);
    if working {
        Situation::Working
    } else {
        Situation::Desktop
    }
}

/// Whether situational settings request hiding the companion right now (notifications still wake it up!).
pub fn hidden_by_situation(st: &State) -> bool {
    if st.companion.delivery.is_some() || (st.toast.is_some() && st.uses_companion_toast()) || st.companion.dance_t > 0.0 {
        return false;
    }
    let cfg = &st.cfg.companion;
    match detect_situation(st) {
        Situation::Focus => cfg.on_focus == FocusBehavior::Hide,
        Situation::Video => cfg.on_video == VideoBehavior::Hide,
        Situation::Working => cfg.on_work == WorkBehavior::Hide,
        Situation::Music | Situation::Desktop => false,
    }
}

/// Stages of companion-driven notification choreography.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliverPhase {
    Rush,
    Push,
    WindUp,
    Toss,
    Present,
    Retreat,
}

#[derive(Clone, Debug)]
pub struct DeliveryState {
    pub toast_key: u64,
    pub mode: NotifDelivery,
    pub phase: DeliverPhase,
    pub t: f32,
}

/// Live animation state for the bottom-bar companion.
#[derive(Clone, Debug)]
pub struct CompanionRuntime {
    /// Horizontal position along the right-side runway (`0.0` = left bound, `1.0` = right bound).
    pub x_norm: f32,
    /// Travel / facing direction: `+1.0` right, `-1.0` left.
    pub dir: f32,
    /// Continuous stride/dance cycle clock in radians.
    pub phase: f32,
    /// Continuous ambient clock in seconds.
    pub clock: f32,
    /// Current walk/dance pose when patrolling.
    pub pose: WalkPose,
    /// Seconds left before rotating mood in `WalkStyle::Auto`.
    pub pose_left: f32,
    /// Index cycling through Auto moods cleanly.
    pub cycle: usize,
    /// Countdown to next natural eye blink (seconds).
    pub blink_in: f32,
    /// Active blink progress (`> 0` means eyelids closing/opening).
    pub blink_t: f32,
    /// Pointer is hovering the companion (triggers look-up + wave).
    pub hovered: bool,
    /// Petting celebration timer (`0.95 → 0.0` seconds).
    pub pet_t: f32,
    /// Last click timestamp so a rapid double-click launches Bhangra dance!
    pub last_click: Option<Instant>,
    /// On-demand Bhangra dance burst timer (`> 0` seconds).
    pub dance_t: f32,
    pub sleeping: bool,
    reactions: reactions::Reactions,
    activity: activity::Activity,
    /// Startled `!` wake-up timer when woken from `Nap`.
    pub wake_t: f32,
    /// Smoothed live audio beat level (`0.0..=1.0`) when music is playing.
    pub beat: f32,
    /// Current dynamic scale multiplier (`1.0` walking, `HERO_SCALE` delivering notification).
    pub scale: f32,
    /// Whether the companion has climbed onto the top rim of the bar because inline space is tight.
    pub on_roof: bool,
    /// Smooth climb transition (`0.0` = inline on bar, `1.0` = walking on top rim of bar).
    pub roof_t: f32,
    /// Active notification delivery choreography, if any.
    pub delivery: Option<DeliveryState>,
    /// Last displayed toast snapshot so `Retreat` can glide the banner away smoothly.
    pub ghost_toast: Option<Toast>,
}

impl Default for CompanionRuntime {
    fn default() -> Self {
        Self {
            x_norm: 0.62,
            dir: -1.0,
            phase: 0.0,
            clock: 0.0,
            pose: WalkPose::Cool,
            pose_left: 5.5,
            cycle: 0,
            blink_in: 2.6,
            blink_t: 0.0,
            hovered: false,
            pet_t: 0.0,
            last_click: None,
            dance_t: 0.0,
            sleeping: false,
            reactions: Default::default(),
            activity: Default::default(),
            wake_t: 0.0,
            beat: 0.0,
            scale: 1.0,
            on_roof: false,
            roof_t: 0.0,
            delivery: None,
            ghost_toast: None,
        }
    }
}

impl CompanionRuntime {
    /// Whether the companion is actively delivering or presenting a notification banner.
    #[cfg(test)]
    pub fn banner_visible(&self) -> bool {
        let Some(d) = &self.delivery else { return false };
        match d.mode {
            NotifDelivery::PushRight => matches!(d.phase, DeliverPhase::Push | DeliverPhase::Present | DeliverPhase::Retreat),
            NotifDelivery::TossUp => matches!(d.phase, DeliverPhase::Present | DeliverPhase::Retreat),
            NotifDelivery::Pill => false,
        }
    }

    /// Trigger a happy pet jump + hearts (or a full Bhangra burst on double-click!).
    pub fn pet(&mut self, cfg_walk: WalkStyle) {
        let now = Instant::now();
        let double = self.last_click.is_some_and(|t| now.duration_since(t) < Duration::from_millis(420));
        self.last_click = Some(now);
        if self.pose == WalkPose::Nap {
            self.wake_t = 0.48;
        }
        if double {
            self.dance(WalkPose::Bhangra);
            return;
        }
        self.pet_t = 0.95;
        self.reactions.queue(Reaction::Pet);
        if cfg_walk == WalkStyle::Auto && self.dance_t <= 0.0 {
            self.cycle = (self.cycle + 1) % 7;
            (self.pose, self.pose_left) = Self::auto_slot(self.cycle);
        }
    }

    pub fn reset_reactions(&mut self) {
        self.reactions = Default::default();
    }

    pub fn bubble_end(&self) -> Option<Instant> {
        self.reactions.speech_cue().map(|(_, end)| end).filter(|end| *end > Instant::now())
    }

    pub fn set_sleeping(&mut self, sleeping: bool) {
        self.sleeping = sleeping;
        self.reactions = Default::default();
        self.activity = Default::default();
        self.delivery = None;
        self.ghost_toast = None;
        self.scale = 1.0;
        self.pet_t = 0.0;
        self.dance_t = 0.0;
        self.last_click = None;
        self.wake_t = if sleeping { 0.0 } else { 0.48 };
        self.pose = if sleeping { WalkPose::Nap } else { WalkPose::Idle };
        self.pose_left = 1.0;
    }

    pub fn dance(&mut self, pose: WalkPose) {
        self.reactions.interrupt();
        if self.pose == WalkPose::Nap {
            self.wake_t = 0.48;
        }
        self.pose = pose;
        self.dance_t = 6.5;
        self.pet_t = 0.0;
    }

    /// Calm ambient cycle used in `Auto` when no music is playing (Bhangra is reserved for music or explicit triggers).
    fn auto_slot(idx: usize) -> (WalkPose, f32) {
        match idx % 7 {
            0 => (WalkPose::Cool, 7.5),
            1 => (WalkPose::Idle, 3.2),
            2 => (WalkPose::Patrol, 6.8),
            3 => (WalkPose::Chai, 5.0),
            4 => (WalkPose::Moonwalk, 5.6),
            5 => (WalkPose::Sneaky, 5.5),
            _ => (WalkPose::Nap, 6.2),
        }
    }

    /// Advance animation state by `dt` seconds.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f32, cfg: &CompanionCfg, toast: Option<&Toast>, toast_key: u64, runway_w: f32, situation: Situation, audio_energy: f32) {
        let dt = dt.clamp(0.001, 0.08);
        self.clock += dt;
        if self.pet_t > 0.0 {
            self.pet_t = (self.pet_t - dt).max(0.0);
        }
        if self.dance_t > 0.0 {
            self.dance_t = (self.dance_t - dt).max(0.0);
            if self.dance_t == 0.0 {
                (self.pose, self.pose_left) = Self::auto_slot(self.cycle);
            }
        }
        if self.wake_t > 0.0 {
            self.wake_t = (self.wake_t - dt).max(0.0);
        }
        let media_playing = matches!(situation, Situation::Music | Situation::Video);
        let target_beat = if media_playing { audio_energy.clamp(0.0, 1.0) } else { 0.0 };
        self.beat += (target_beat - self.beat) * (dt * 14.0).min(1.0);

        // Smoothly hop between inline bar lane and bar top rim when space tightens or opens up.
        let target_roof = if self.on_roof { 1.0 } else { 0.0 };
        if (self.roof_t - target_roof).abs() < 0.01 {
            self.roof_t = target_roof;
        } else {
            self.roof_t += (target_roof - self.roof_t).signum() * (dt * 4.2).min((target_roof - self.roof_t).abs());
        }

        // Natural blinking.
        if self.blink_t > 0.0 {
            self.blink_t = (self.blink_t - dt).max(0.0);
        } else {
            self.blink_in -= dt;
            if self.blink_in <= 0.0 {
                self.blink_t = 0.16;
                self.blink_in = 2.4 + ((self.clock * 1.73).sin().abs()) * 2.2;
            }
        }

        // Sync toast arrival / dismissal into delivery choreography.
        let use_companion_toast = cfg.delivery != NotifDelivery::Pill;
        if let Some(t) = toast.filter(|_| use_companion_toast) {
            if self.pose == WalkPose::Nap && self.delivery.is_none() {
                self.wake_t = 0.48;
            }
            self.ghost_toast = Some(t.clone());
            let start_new = match &self.delivery {
                None => true,
                Some(d) => d.toast_key != toast_key || d.phase == DeliverPhase::Retreat,
            };
            if start_new {
                let first = match cfg.delivery {
                    NotifDelivery::PushRight => DeliverPhase::Rush,
                    NotifDelivery::TossUp => DeliverPhase::WindUp,
                    NotifDelivery::Pill => DeliverPhase::Present,
                };
                self.delivery = Some(DeliveryState { toast_key, mode: cfg.delivery, phase: first, t: 0.0 });
            }
        } else if let Some(d) = &mut self.delivery {
            if d.phase != DeliverPhase::Retreat {
                d.phase = DeliverPhase::Retreat;
                d.t = 0.0;
            }
        }

        // Keep Hero scale comfortable even when user sets giant 1.5x–2.0x companion size.
        let hero_mult = (HERO_SCALE - (cfg.size - 1.0).max(0.0) * 0.22).max(1.12);

        // Advance active delivery choreography.
        if let Some(d) = &mut self.delivery {
            d.t += dt;
            let want_scale = if d.phase == DeliverPhase::Retreat { 1.0 } else { hero_mult };
            self.scale += (want_scale - self.scale) * (dt * 10.0).min(1.0);
            match (d.mode, d.phase) {
                (NotifDelivery::PushRight, DeliverPhase::Rush) => {
                    self.dir = 1.0;
                    self.phase += dt * 16.0;
                    self.x_norm = (self.x_norm + dt * 2.4).min(1.0);
                    if d.t >= 0.22 {
                        d.phase = DeliverPhase::Push;
                        d.t = 0.0;
                    }
                }
                (NotifDelivery::PushRight, DeliverPhase::Push) => {
                    self.dir = -1.0;
                    self.phase += dt * 14.0;
                    if d.t >= 0.56 {
                        d.phase = DeliverPhase::Present;
                        d.t = 0.0;
                    }
                }
                (NotifDelivery::TossUp, DeliverPhase::WindUp) => {
                    self.dir = -1.0;
                    self.phase += dt * 5.0;
                    if d.t >= 0.24 {
                        d.phase = DeliverPhase::Toss;
                        d.t = 0.0;
                    }
                }
                (NotifDelivery::TossUp, DeliverPhase::Toss) => {
                    self.dir = -1.0;
                    self.phase += dt * 8.0;
                    if d.t >= 0.42 {
                        d.phase = DeliverPhase::Present;
                        d.t = 0.0;
                    }
                }
                (_, DeliverPhase::Present) => {
                    self.dir = -1.0;
                    self.phase += dt * 4.5;
                }
                (_, DeliverPhase::Retreat) => {
                    self.dir = 1.0;
                    self.phase += dt * 9.0;
                    if d.t >= 0.34 {
                        self.delivery = None;
                        self.ghost_toast = None;
                        self.x_norm = 0.86;
                        self.dir = -1.0;
                    }
                }
                _ => {
                    self.delivery = None;
                }
            }
            return;
        }

        // Smoothly settle dynamic scale back to 1.0 during normal patrol/dance.
        self.scale += (1.0 - self.scale) * (dt * 8.0).min(1.0);

        // Apply situational speed damping while working in Slow mode.
        let mut work_slow = 1.0f32;

        // Select walk / dance mood based on explicit triggers, situation, and user style.
        if self.dance_t <= 0.0 && cfg.walk == WalkStyle::Auto {
            match situation {
                Situation::Focus => match cfg.on_focus {
                    FocusBehavior::Nap => self.pose = WalkPose::Nap,
                    FocusBehavior::Sit | FocusBehavior::Hide => self.pose = WalkPose::Idle,
                },
                Situation::Video => match cfg.on_video {
                    VideoBehavior::Watch | VideoBehavior::Hide => self.pose = WalkPose::Watch,
                    VideoBehavior::Nap => self.pose = WalkPose::Nap,
                    VideoBehavior::Dance => self.pose = WalkPose::Bhangra,
                },
                Situation::Music => match cfg.on_music {
                    MusicBehavior::Bhangra => self.pose = WalkPose::Bhangra,
                    MusicBehavior::Chill => self.pose = WalkPose::Cool,
                    MusicBehavior::Normal => {
                        if matches!(self.pose, WalkPose::Bhangra | WalkPose::Watch) {
                            (self.pose, self.pose_left) = Self::auto_slot(self.cycle);
                        }
                        self.pose_left -= dt;
                        if self.pose_left <= 0.0 {
                            self.cycle = (self.cycle + 1) % 7;
                            (self.pose, self.pose_left) = Self::auto_slot(self.cycle);
                        }
                    }
                },
                Situation::Working => match cfg.on_work {
                    WorkBehavior::Sit | WorkBehavior::Hide => {
                        if !matches!(self.pose, WalkPose::Idle | WalkPose::Chai) {
                            self.pose = WalkPose::Idle;
                            self.pose_left = 8.0;
                        }
                        self.pose_left -= dt;
                        if self.pose_left <= 0.0 {
                            self.pose = if self.pose == WalkPose::Idle { WalkPose::Chai } else { WalkPose::Idle };
                            self.pose_left = 7.0;
                        }
                    }
                    WorkBehavior::Slow => {
                        work_slow = 0.55;
                        if !matches!(self.pose, WalkPose::Cool | WalkPose::Idle | WalkPose::Chai | WalkPose::Nap) {
                            self.pose = WalkPose::Cool;
                            self.pose_left = 8.0;
                        }
                        self.pose_left -= dt;
                        if self.pose_left <= 0.0 {
                            self.cycle = (self.cycle + 1) % 4;
                            (self.pose, self.pose_left) = match self.cycle {
                                0 => (WalkPose::Cool, 8.0),
                                1 => (WalkPose::Idle, 5.0),
                                2 => (WalkPose::Chai, 6.0),
                                _ => (WalkPose::Nap, 6.5),
                            };
                        }
                    }
                    WorkBehavior::Normal => {
                        if matches!(self.pose, WalkPose::Bhangra | WalkPose::Watch) {
                            (self.pose, self.pose_left) = Self::auto_slot(self.cycle);
                        }
                        self.pose_left -= dt;
                        if self.pose_left <= 0.0 {
                            self.cycle = (self.cycle + 1) % 7;
                            (self.pose, self.pose_left) = Self::auto_slot(self.cycle);
                        }
                    }
                },
                Situation::Desktop => {
                    if matches!(self.pose, WalkPose::Bhangra | WalkPose::Watch) {
                        (self.pose, self.pose_left) = Self::auto_slot(self.cycle);
                    }
                    self.pose_left -= dt;
                    if self.pose_left <= 0.0 {
                        self.cycle = (self.cycle + 1) % 7;
                        (self.pose, self.pose_left) = Self::auto_slot(self.cycle);
                    }
                }
            }
        } else if self.dance_t <= 0.0 {
            self.pose = match cfg.walk {
                WalkStyle::Auto => WalkPose::Cool,
                WalkStyle::Bhangra => WalkPose::Bhangra,
                WalkStyle::Moonwalk => WalkPose::Moonwalk,
                WalkStyle::Cool => WalkPose::Cool,
                WalkStyle::Patrol => WalkPose::Patrol,
                WalkStyle::Crazy => WalkPose::Crazy,
                WalkStyle::Sneaky => WalkPose::Sneaky,
            };
        }

        // Hovering pauses walking (and wakes up a napping buddy!) so it's easy to pet or double-click.
        if self.hovered && self.pose == WalkPose::Nap {
            self.wake_t = 0.45;
            self.pose = WalkPose::Idle;
            self.pose_left = 2.0;
        }
        let dance_spd = cfg.dance_speed.clamp(0.35, 1.8);
        let active_pose = if (self.hovered && self.dance_t <= 0.0) || self.pet_t > 0.0 || self.reactions.current(Instant::now()).is_some() { WalkPose::Idle } else { self.pose };
        let px_per_sec = match active_pose {
            WalkPose::Idle | WalkPose::Chai | WalkPose::Watch | WalkPose::Nap | WalkPose::Spin => 0.0,
            WalkPose::Bhangra => 8.5 * dance_spd,
            WalkPose::Moonwalk => 24.0 * work_slow,
            WalkPose::Cool => 20.0 * work_slow,
            WalkPose::Patrol => 28.0 * work_slow,
            WalkPose::Crazy => 76.0,
            WalkPose::Sneaky => 15.0 * work_slow,
        };
        let stride_rate = match active_pose {
            WalkPose::Idle | WalkPose::Chai | WalkPose::Watch => 2.0,
            WalkPose::Nap => 1.4,
            WalkPose::Bhangra => (4.8 + self.beat * 2.4) * dance_spd,
            WalkPose::Moonwalk => 4.6 * work_slow,
            WalkPose::Spin => 8.0 * dance_spd,
            WalkPose::Cool => 3.8 * work_slow,
            WalkPose::Patrol => 5.2 * work_slow,
            WalkPose::Crazy => 13.0,
            WalkPose::Sneaky => 3.4 * work_slow,
        };
        self.phase += dt * stride_rate;
        // In ultra-tight gaps (< 72 DIPs), perch cleanly in place instead of ping-ponging back and forth.
        if px_per_sec > 0.0 && runway_w >= 72.0 {
            self.x_norm += (self.dir * px_per_sec * dt) / runway_w;
            if self.x_norm >= 1.0 {
                self.x_norm = 1.0;
                self.dir = -1.0;
            } else if self.x_norm <= 0.0 {
                self.x_norm = 0.0;
                self.dir = 1.0;
            }
        }
    }
}

/// Computed screen layout for the companion stage and (optional) notification banner.
#[derive(Clone, Copy, Debug)]
pub struct StageLayout {
    /// Horizontal patrol runway `(min_x, max_x)` for the companion's center.
    pub runway: (f32, f32),
    /// Companion visual center X and foot baseline Y (in interface units).
    pub comp_cx: f32,
    pub comp_feet_y: f32,
    /// Interactive bounding box for the companion on screen.
    pub comp_hit: Rect,
    /// Notification banner rect if visible on screen right now.
    pub banner: Option<Rect>,
    /// Optional tossed alert orb `(cx, cy, radius, burst_0_to_1)` during `TossUp`.
    pub orb: Option<(f32, f32, f32, f32)>,
}

fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    let c = 1.70158;
    1.0 + (c + 1.0) * t * t * t + c * t * t
}

/// Effective visual height in interface units for the companion right now.
/// Compensates for `General → Size` so your Companion size slider stays consistent across UI scales.
pub fn effective_size(st: &State) -> f32 {
    let ui_factor = (st.cfg.general.size / 100.0).max(0.5);
    (BASE_SIZE / ui_factor) * st.cfg.companion.size.clamp(MIN_SIZE_MULT, MAX_SIZE_MULT) * st.companion.scale
}

/// Ideal open right-side width needed to keep the companion walking inline inside the bar.
pub fn min_inline_space(st: &State) -> f32 {
    (effective_size(st) * 2.25).clamp(118.0, 176.0)
}

/// Whether inline right-side space is too tight so the companion should climb onto the top rim of the bar.
pub fn needs_rooftop(st: &State, ctx: Ctx, islands_right: f32, right_edge: f32) -> bool {
    let size = effective_size(st);
    let pad = (size * 0.45).clamp(22.0, 48.0);
    let available = (right_edge - pad) - (islands_right + pad);
    let threshold = if st.companion.on_roof { (size * 1.45).max(88.0) } else { (size * 1.15).max(68.0) };
    available < threshold || ctx.w < 420.0
}

/// Compute runway, companion placement, and banner position for an overlay screen.
pub fn layout_stage(st: &State, ctx: Ctx, islands_right: f32, right_edge: f32) -> StageLayout {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let size = effective_size(st);
    let pad_right = (size * 0.50).clamp(24.0, 56.0);

    // Inline right-side lane inside the bar.
    let inline_max_x = (right_edge - pad_right).clamp(pad_right, (ctx.w - pad_right).max(pad_right));
    let inline_min_x = (islands_right + pad_right).min(inline_max_x).max((inline_max_x - 460.0).max(pad_right));

    // Rooftop lane along the top ledge of the bar when inline space is crowded (e.g. Size = Large / Larger).
    let roof_max_x = (ctx.w - pad_right).max(pad_right);
    let roof_min_x = (roof_max_x - 300.0).max(ctx.w * 0.54).min((roof_max_x - 110.0).max(pad_right)).max(pad_right);

    let comp = &st.companion;
    let rt = ease_out_cubic(comp.roof_t);
    let min_x = inline_min_x + (roof_min_x - inline_min_x) * rt;
    let max_x = inline_max_x + (roof_max_x - inline_max_x) * rt;
    let runway = (min_x, max_x.max(min_x));

    let strip = layout::strip(st);
    let inline_feet_y = if bottom { ctx.h - 10.0 } else { strip + 6.0 };
    let roof_feet_y = if bottom {
        let bar_top = if st.cfg.bar.backing != smooth_core::config::Backing::Off { ctx.h - strip } else { ctx.h - st.cfg.bar.distance - super::bar::PILL_H };
        (bar_top + 1.0).max(size * 0.94 + 6.0)
    } else {
        (strip + size * 0.94).min(ctx.h - 8.0)
    };
    let hop_arc = (comp.roof_t * PI).sin() * 14.0 * if bottom { -1.0 } else { 1.0 };
    let base_feet_y = inline_feet_y + (roof_feet_y - inline_feet_y) * rt + hop_arc;

    let mut comp_cx = min_x + (max_x - min_x) * comp.x_norm;
    let mut comp_feet_y = base_feet_y;
    let mut banner = None;
    let mut orb = None;

    if let Some(d) = &comp.delivery {
        let hero_gap = (size * 0.96).clamp(76.0, 128.0);
        match d.mode {
            NotifDelivery::PushRight => {
                let final_bx = (ctx.w - hero_gap - BANNER_W).max(16.0);
                let by = if bottom { ctx.h - strip - BANNER_H - 10.0 } else { strip + 10.0 };
                let hero_feet = if bottom { by + BANNER_H + 4.0 } else { by + BANNER_H };
                match d.phase {
                    DeliverPhase::Rush => {
                        let p = ease_out_cubic(d.t / 0.22);
                        comp_cx = comp_cx + (ctx.w - pad_right - comp_cx) * p;
                        comp_feet_y = base_feet_y + (hero_feet - base_feet_y) * p;
                    }
                    DeliverPhase::Push => {
                        let p = ease_out_cubic(d.t / 0.56);
                        let bx = ctx.w + 10.0 + (final_bx - (ctx.w + 10.0)) * p;
                        banner = Some(rect(bx, by, BANNER_W, BANNER_H));
                        comp_cx = (bx + BANNER_W + size * 0.34).min(ctx.w - size * 0.40);
                        comp_feet_y = hero_feet;
                    }
                    DeliverPhase::Present => {
                        banner = Some(rect(final_bx, by, BANNER_W, BANNER_H));
                        comp_cx = (final_bx + BANNER_W + size * 0.44).min(ctx.w - size * 0.44);
                        comp_feet_y = hero_feet;
                    }
                    DeliverPhase::Retreat => {
                        let p = ease_out_cubic(d.t / 0.34);
                        let bx = final_bx + (ctx.w + 24.0 - final_bx) * p;
                        if bx < ctx.w + 12.0 {
                            banner = Some(rect(bx, by, BANNER_W, BANNER_H));
                        }
                        comp_cx = (final_bx + BANNER_W + size * 0.44).min(ctx.w - size * 0.44);
                        comp_feet_y = hero_feet + (base_feet_y - hero_feet) * p;
                    }
                    _ => {}
                }
            }
            NotifDelivery::TossUp => {
                let final_bx = (ctx.w - 18.0 - BANNER_W).max(16.0);
                let clearance = (size * 0.92).clamp(72.0, 128.0);
                let target_by = if bottom { ctx.h - strip - BANNER_H - clearance } else { strip + clearance };
                let launch_x = (final_bx + BANNER_W * 0.52).min(ctx.w - pad_right);
                comp_cx = launch_x;
                comp_feet_y = base_feet_y;
                match d.phase {
                    DeliverPhase::WindUp => {
                        let p = (d.t / 0.24).clamp(0.0, 1.0);
                        let oy = if bottom { base_feet_y - size * 0.48 + p * 8.0 } else { base_feet_y + 20.0 };
                        orb = Some((launch_x - size * 0.22, oy, 11.0, 0.0));
                    }
                    DeliverPhase::Toss => {
                        let p = (d.t / 0.42).clamp(0.0, 1.0);
                        let start_y = if bottom { base_feet_y - size * 0.55 } else { base_feet_y + 24.0 };
                        let end_y = target_by + BANNER_H * 0.5;
                        let arc = -((p * PI).sin()) * 32.0 * if bottom { 1.0 } else { -1.0 };
                        let oy = start_y + (end_y - start_y) * ease_out_cubic(p) + arc;
                        let burst = ((p - 0.72) / 0.28).clamp(0.0, 1.0);
                        orb = Some((launch_x, oy, 11.0 + burst * 8.0, burst));
                    }
                    DeliverPhase::Present => {
                        let pop = ease_out_back((d.t / 0.28).clamp(0.0, 1.0));
                        let lift = (1.0 - pop) * 18.0 * if bottom { 1.0 } else { -1.0 };
                        banner = Some(rect(final_bx, target_by + lift, BANNER_W, BANNER_H));
                    }
                    DeliverPhase::Retreat => {
                        let p = ease_out_cubic(d.t / 0.34);
                        let slide = p * 26.0 * if bottom { -1.0 } else { 1.0 };
                        if p < 0.85 {
                            banner = Some(rect(final_bx + p * (BANNER_W + 40.0), target_by + slide, BANNER_W, BANNER_H));
                        }
                    }
                    _ => {}
                }
            }
            NotifDelivery::Pill => {}
        }
    }

    // Keep companion cleanly inside screen bounds at every UI scale (Small..Larger) & companion size.
    comp_cx = comp_cx.clamp(pad_right, (ctx.w - pad_right).max(pad_right));
    comp_feet_y = comp_feet_y.clamp(size * 0.92, (ctx.h - 4.0).max(size * 0.92));

    let comp_hit = rect(comp_cx - size * 0.39, comp_feet_y - size * 0.90, size * 0.78, size * 0.92);
    StageLayout { runway, comp_cx, comp_feet_y, comp_hit, banner, orb }
}

/// Draw a clean mini portrait of any companion inside a Settings gallery card.
pub fn draw_portrait(p: &mut Painter, kind: CompanionKind, pal: &Palette, r: Rect) {
    let k = (r.w.min(r.h) / 96.0).min(0.62);
    let frame = CharFrame {
        stride: 0.25,
        clock: 0.8,
        arm_mode: if kind == CompanionKind::Panda { ArmMode::Bhangra } else { ArmMode::Relax },
        eye_mode: if kind == CompanionKind::Fox { EyeMode::Cool } else { EyeMode::Normal },
        blinking: false,
        accent: pal.accent,
        dark: pal.dark,
        bhangra: kind == CompanionKind::Panda,
        moonwalk: false,
        belly_slide: false,
        hop: 0.0,
        dance_speed: 0.75,
    };
    p.transformed((50.0, 54.0), (r.cx(), r.cy() + 2.0), k, k, 0.0, |p| draw_kind(p, kind, &frame));
}

/// Draw the companion + dust/sparkles/orb/dances inside a transparent GPU `Layer`.
pub fn draw_companion(p: &mut Painter, st: &State, stage: &StageLayout) {
    let comp = &st.companion;
    let pal = &st.pal;
    let kind = st.cfg.companion.kind;

    // 1. Tossed glowing alert orb & burst sparkles (during TossUp).
    if let Some((ox, oy, rad, burst)) = stage.orb {
        let glow = pal.accent;
        p.circle(ox, oy, rad * 1.65, glow.alpha(0.24 * (1.0 - burst * 0.5)));
        p.circle(ox, oy, rad, glow.alpha(0.92 * (1.0 - burst * 0.4)));
        p.circle(ox - rad * 0.28, oy - rad * 0.28, rad * 0.32, Color::WHITE.alpha(0.75 * (1.0 - burst)));
        if burst > 0.05 {
            for i in 0..8 {
                let ang = i as f32 * (TAU / 8.0) + burst * 0.5;
                let dist = rad + burst * 26.0;
                let sx = ox + ang.cos() * dist;
                let sy = oy + ang.sin() * dist;
                p.circle(sx, sy, (3.2 * (1.0 - burst)).max(0.8), if i % 2 == 0 { glow } else { rgb(0xfde68a) }.alpha(1.0 - burst));
            }
        }
    }

    // 2. Compute pose dynamics (squash, stretch, tilt, hop, arms style, eye expression).
    let delivering = comp.delivery.as_ref();
    let reaction = if let Some(delivery) = delivering {
        comp.ghost_toast.as_ref().filter(|_| delivery.phase == DeliverPhase::Present).map(|t| Reaction::courier(&t.to))
    } else if comp.sleeping || comp.pet_t > 0.0 || comp.dance_t > 0.0 || st.reduced_motion() {
        None
    } else {
        comp.reactions.current(Instant::now())
    };
    let active_pose = if comp.sleeping {
        WalkPose::Nap
    } else if let Some(r) = reaction {
        r.pose()
    } else if (comp.hovered && comp.dance_t <= 0.0) || comp.pet_t > 0.0 {
        WalkPose::Idle
    } else {
        comp.pose
    };
    let stride = comp.phase.sin();
    let stride2 = (comp.phase * 2.0).sin();

    let routine = (delivering.is_none() && reaction.is_none() && !comp.sleeping && !comp.hovered
        && comp.pet_t <= 0.0 && comp.wake_t <= 0.0 && comp.dance_t <= 0.0
        && active_pose == WalkPose::Idle && comp.cycle == 1 && st.cfg.companion.walk == WalkStyle::Auto
        && !st.reduced_motion() && detect_situation(st) == Situation::Desktop)
        .then(|| (1.0 - comp.pose_left / 3.2).clamp(0.0, 1.0));
    let (mut sx, mut sy, mut tilt, mut hop_y, mut arm_mode, mut eye_mode) = match delivering {
        Some(d) => match (d.mode, d.phase) {
            (NotifDelivery::PushRight, DeliverPhase::Rush) => (1.06, 0.94, 0.16, stride.abs() * 5.0, ArmMode::Swing, EyeMode::Excited),
            (NotifDelivery::PushRight, DeliverPhase::Push) => (1.08, 0.93, 0.22, stride.abs() * 3.0, ArmMode::Push, EyeMode::Effort),
            (NotifDelivery::TossUp, DeliverPhase::WindUp) => {
                let k = (d.t / 0.24).clamp(0.0, 1.0);
                (1.0 + 0.16 * k, 1.0 - 0.20 * k, -0.08 * k, 0.0, ArmMode::HoldOrb, EyeMode::Excited)
            }
            (NotifDelivery::TossUp, DeliverPhase::Toss) => {
                let k = (1.0 - d.t / 0.42).clamp(0.0, 1.0);
                (1.0 - 0.10 * k, 1.0 + 0.18 * k, -0.06 * k, (k * PI).sin() * 14.0, ArmMode::Cheer, EyeMode::Happy)
            }
            (_, DeliverPhase::Present) => (1.0, 1.0 + stride2 * 0.03, -0.04, stride.abs() * 3.5, ArmMode::Wave, EyeMode::Happy),
            (_, DeliverPhase::Retreat) => (1.0, 1.0, 0.08, stride.abs() * 3.0, ArmMode::Swing, EyeMode::Normal),
            _ => (1.0, 1.0, 0.0, 0.0, ArmMode::Swing, EyeMode::Normal),
        },
        None => match active_pose {
            WalkPose::Bhangra => {
                // Smooth single-beat Bhangra bounce (no double-time jitter) driven by `dance_speed` & live audio beat.
                let bounce = stride.abs() * (7.5 + comp.beat * 7.5);
                let pump = stride * 0.14;
                (1.0 + stride.abs() * 0.05, 1.0 - stride.abs() * 0.05, pump, bounce, ArmMode::Bhangra, EyeMode::Bhangra)
            }
            WalkPose::Moonwalk => (1.0, 1.0 + stride2 * 0.025, 0.08, stride.abs() * 2.2, ArmMode::Moonwalk, EyeMode::Cool),
            WalkPose::Spin => {
                let spin_cos = (comp.clock * 14.0).cos();
                let sign = if spin_cos >= 0.0 { 1.0 } else { -1.0 };
                let spin_sx = sign * spin_cos.abs().max(0.26);
                (spin_sx, 1.06, 0.0, (comp.clock * 14.0).sin().abs() * 7.0, ArmMode::Cheer, EyeMode::Happy)
            }
            WalkPose::Cool => (1.0, 1.0 + stride2 * 0.025, -0.10, stride.abs() * 3.2, ArmMode::HandsBack, EyeMode::Cool),
            WalkPose::Patrol => (1.0, 1.0 + stride2 * 0.04, 0.04, stride.abs() * 5.5, ArmMode::Swing, EyeMode::Normal),
            WalkPose::Crazy => {
                // Penguins belly-slide on crazy zoomies!
                if kind == CompanionKind::Penguin {
                    (1.12, 0.88, 0.42, 2.0, ArmMode::Flail, EyeMode::Crazy)
                } else {
                    (1.07, 0.93 + stride2 * 0.05, 0.21, stride.abs() * 9.0, ArmMode::Flail, EyeMode::Crazy)
                }
            }
            WalkPose::Sneaky => (1.05, 0.87, 0.14, stride.abs() * 2.0, ArmMode::Sneak, EyeMode::Sneaky),
            WalkPose::Chai => (1.02, 0.96 + (comp.clock * 2.2).sin() * 0.018, -0.02, 0.0, ArmMode::Chai, EyeMode::Happy),
            WalkPose::Watch => (1.01, 0.97 + (comp.clock * 1.9).sin() * 0.015, -0.03, 0.0, ArmMode::Popcorn, EyeMode::Normal),
            WalkPose::Nap => (1.09, 0.86 + (comp.clock * 1.8).sin() * 0.028, 0.04, 0.0, ArmMode::Relax, EyeMode::Sleep),
            WalkPose::Idle if routine.is_some() => personality::pose(kind, routine.unwrap_or_default()),
            WalkPose::Idle => {
                (1.0, 1.0 + (comp.clock * 2.6).sin() * 0.022, 0.0, 0.0, if comp.hovered { ArmMode::Wave } else { ArmMode::Relax }, if comp.hovered { EyeMode::Happy } else { EyeMode::Normal })
            }
        },
    };

    if let Some(r) = reaction {
        if r.carry() {
            arm_mode = ArmMode::HoldOrb;
            eye_mode = if r.concerned() { EyeMode::Normal } else { EyeMode::Happy };
        }
        if r.concerned() { eye_mode = EyeMode::Normal; }
        if matches!(r, Reaction::Welcome | Reaction::Pet | Reaction::BluetoothOn) {
            arm_mode = ArmMode::Wave;
            eye_mode = EyeMode::Happy;
        }
        if matches!(r, Reaction::Connected | Reaction::Full | Reaction::Online | Reaction::WifiOnline | Reaction::Stretch) {
            arm_mode = ArmMode::Cheer;
            eye_mode = EyeMode::Happy;
            hop_y = (comp.clock * 6.0).sin().abs() * 5.0;
        }
    }

    // Petting celebration overrides hop & eyes!
    if comp.pet_t > 0.0 {
        let p = 1.0 - (comp.pet_t / 0.95);
        hop_y = (p * PI * 2.0).sin().abs() * 15.0;
        sy = 1.0 + (p * PI * 2.0).sin() * 0.08;
        sx = 1.0 - (p * PI * 2.0).sin() * 0.06;
        tilt = 0.0;
        eye_mode = EyeMode::Happy;
        arm_mode = ArmMode::Cheer;
    }

    // Wake-up startled hop!
    if comp.wake_t > 0.0 {
        let wp = 1.0 - (comp.wake_t / 0.48);
        hop_y = hop_y.max((wp * PI).sin() * 14.0);
    }

    let blinking = comp.blink_t > 0.0 && !matches!(eye_mode, EyeMode::Happy | EyeMode::Crazy | EyeMode::Sleep | EyeMode::Bhangra);
    let size = effective_size(st);
    let k = size / 100.0;
    let cx = stage.comp_cx;
    let fy = stage.comp_feet_y;

    // 3. Soft ground contact shadow under feet (plus Bhangra beat ring!).
    let shadow_w = (22.0 * k * (1.0 - hop_y * 0.012)).max(8.0);
    p.ellipse(cx, fy + 1.0, shadow_w, 4.2 * k, Color::BLACK.alpha(if pal.dark { 0.42 } else { 0.24 }));

    let dance_spd = st.cfg.companion.dance_speed.clamp(0.35, 1.8);
    let is_bhangra = active_pose == WalkPose::Bhangra && delivering.is_none();
    if is_bhangra {
        let beat_p = (comp.phase / PI).fract();
        let ring_r = (16.0 + beat_p * 24.0) * k;
        p.ellipse_stroke(cx, fy + 1.0, ring_r, ring_r * 0.24, 1.8, pal.accent.alpha((1.0 - beat_p) * 0.68));
        // Festive colorful Bhangra confetti & dual musical notes paced to `dance_speed`!
        let colors = [rgb(0xf59e0b), rgb(0xec4899), rgb(0x22d3ee), rgb(0x4ade80), pal.accent];
        for i in 0..5 {
            let ph = (comp.clock * (1.15 * dance_spd) + i as f32 * 0.21).fract();
            let ang = -PI * 0.85 + (i as f32 / 4.0) * PI * 0.7;
            let dist = (34.0 + ph * 34.0) * k;
            let px_c = cx + ang.cos() * dist;
            let py_c = fy - size * 0.65 + ang.sin() * dist - ph * 10.0;
            let a = (1.0 - ph).clamp(0.0, 1.0);
            let col = colors[i % colors.len()].alpha(a);
            if i % 2 == 0 {
                p.circle(px_c, py_c, 2.7 * k.max(0.7), col);
            } else {
                p.circle(px_c, py_c, 2.3 * k.max(0.7), col);
                p.line(px_c + 2.0, py_c, px_c + 2.0, py_c - 7.5, 1.5, col);
                p.line(px_c + 2.0, py_c - 7.5, px_c + 6.5, py_c - 5.8, 1.7, col);
            }
        }
    }

    // 4. Dust puffs behind feet during Crazy zoomies or Push effort!
    let dusty = matches!(active_pose, WalkPose::Crazy) && delivering.is_none() || delivering.is_some_and(|d| d.phase == DeliverPhase::Push);
    if dusty {
        let trail = -comp.dir;
        for i in 0..3 {
            let phase = (comp.clock * 4.5 + i as f32 * 0.34).fract();
            let dx = trail * (14.0 + phase * 34.0) * k;
            let dy = -3.0 * k - phase * 11.0 * k;
            let r = (3.5 + phase * 5.0) * k;
            p.circle(cx + dx, fy + dy, r, Color::WHITE.alpha((1.0 - phase) * 0.48));
        }
    }

    // 5. Moonwalk sparkling stardust trail!
    if active_pose == WalkPose::Moonwalk && delivering.is_none() {
        let trail = -comp.dir;
        for i in 0..4 {
            let ph = (comp.clock * 3.0 + i as f32 * 0.25).fract();
            let sx_p = cx + trail * (10.0 + ph * 36.0) * k;
            let sy_p = fy - (4.0 + (ph * PI).sin() * 14.0) * k;
            let col = if i % 2 == 0 { rgb(0xfde047) } else { pal.accent }.alpha((1.0 - ph) * 0.85);
            p.circle(sx_p, sy_p, (2.6 * (1.0 - ph * 0.5)).max(1.0), col);
        }
    }

    // 6. Spin orbiting stars!
    if active_pose == WalkPose::Spin && delivering.is_none() {
        for i in 0..3 {
            let ang = comp.clock * 8.0 + i as f32 * (TAU / 3.0);
            let ox = cx + ang.cos() * 26.0 * k;
            let oy = fy - size * 0.96 + ang.sin() * 6.0 * k;
            p.circle(ox, oy, 2.8, rgb(0xfde047).alpha(0.9));
        }
    }

    // 7. Cool-walk floating music note!
    if active_pose == WalkPose::Cool && delivering.is_none() && comp.pet_t <= 0.0 {
        let ny = fy - size * 0.96 - ((comp.clock * 2.2).sin() * 4.0);
        let nx = cx - comp.dir * (size * 0.34);
        let note_col = pal.accent.alpha(0.72 + (comp.clock * 2.2).cos() * 0.2);
        p.circle(nx, ny, 2.8, note_col);
        p.line(nx + 2.4, ny, nx + 2.4, ny - 9.0, 1.6, note_col);
        p.line(nx + 2.4, ny - 9.0, nx + 7.5, ny - 7.2, 1.8, note_col);
    }

    // 8. Sleepy Nap floating `z Z z` bubbles!
    if active_pose == WalkPose::Nap && delivering.is_none() {
        for (i, ch) in ["z", "Z", "z"].into_iter().enumerate() {
            let ph = (comp.clock * 0.7 + i as f32 * 0.33).fract();
            let zx = cx + (14.0 + ph * 18.0 + (ph * TAU).sin() * 3.0) * k;
            let zy = fy - size * 0.72 - ph * 28.0 * k;
            let a = ((1.0 - ph) * 1.2).clamp(0.0, 0.9);
            let sz = (10.0 + i as f32 * 2.0) * k.max(0.75);
            p.text(ch, rect(zx, zy, 18.0, 18.0), Ui::style(sz, 700, pal.accent.alpha(a), smooth_compose::Align::Center));
        }
    }

    // 9. Startled `!` when woken from Nap!
    if comp.wake_t > 0.0 {
        let a = (comp.wake_t / 0.48).clamp(0.0, 1.0);
        p.text("!", rect(cx - 10.0, fy - size * 1.18, 20.0, 22.0), Ui::style(17.0, 800, rgb(0xfbbf24).alpha(a), smooth_compose::Align::Center));
    }

    // 10. Petting floating hearts & sparkles!
    if comp.pet_t > 0.0 {
        let prog = 1.0 - (comp.pet_t / 0.95);
        for (i, dx) in [-14.0f32, 0.0, 15.0].into_iter().enumerate() {
            let hy = fy - size * 0.85 - prog * 28.0 - i as f32 * 5.0;
            let hx = cx + dx + (prog * 5.0 + i as f32).sin() * 3.5;
            let a = (1.0 - prog).clamp(0.0, 1.0);
            let col = if i == 1 { rgb(0xf472b6) } else { pal.accent }.alpha(a);
            p.circle(hx - 2.3, hy, 2.8, col);
            p.circle(hx + 2.3, hy, 2.8, col);
            p.poly(&[(hx - 5.0, hy + 1.0), (hx + 5.0, hy + 1.0), (hx, hy + 6.4)], col);
        }
    }

    // 11. Render the character in 100×100 local space anchored at feet (50, 92).
    // Moonwalk faces OPPOSITE its travel direction for the iconic backward glide!
    let visual_dir = if active_pose == WalkPose::Moonwalk && delivering.is_none() { -comp.dir } else { comp.dir };
    let flip = if visual_dir < 0.0 { -1.0 } else { 1.0 };
    let angle = tilt * flip;
    let frame = CharFrame {
        stride,
        clock: comp.clock,
        arm_mode,
        eye_mode,
        blinking,
        accent: pal.accent,
        dark: pal.dark,
        bhangra: is_bhangra,
        moonwalk: active_pose == WalkPose::Moonwalk && delivering.is_none(),
        belly_slide: kind == CompanionKind::Penguin && (active_pose == WalkPose::Crazy || routine.is_some()) && delivering.is_none(),
        hop: hop_y,
        dance_speed: dance_spd,
    };

    p.transformed((50.0, 97.5), (cx, fy - hop_y), sx * flip * k, sy * k, angle, |p| {
        draw_kind(p, kind, &frame);
        if let Some(t) = routine { personality::prop(p, kind, t, pal.accent); }
        if let Some(r) = reaction {
            r.draw(p, comp.clock, pal.accent);
        }
    });

    if let Some((cue, end)) = comp.reactions.speech_cue() {
        if delivering.is_none() && st.toast.is_none() && !comp.sleeping && comp.dance_t <= 0.0 {
            speech::draw(p, st, stage, cue, end);
        }
    }

    // Subtle effort lines beside hands when pushing banner.
    if delivering.is_some_and(|d| d.phase == DeliverPhase::Push) {
        let ex = cx - 44.0 * k;
        let ey = fy - hop_y - 62.0 * k;
        let pulse = (comp.clock * 14.0).sin().abs();
        let col = rgb(0xfde68a).alpha(0.55 + pulse * 0.4);
        p.line(ex - 6.0, ey - 6.0, ex - 12.0, ey - 10.0, 1.8, col);
        p.line(ex - 7.0, ey + 1.0, ex - 14.0, ey + 1.0, 1.8, col);
    }
}

fn draw_kind(p: &mut Painter, kind: CompanionKind, f: &CharFrame) {
    match kind {
        CompanionKind::Owl => draw_owl(p, f),
        CompanionKind::Cat => draw_cat(p, f),
        CompanionKind::Dog => draw_dog(p, f),
        CompanionKind::Fox => draw_fox(p, f),
        CompanionKind::Sprite => draw_sprite(p, f),
        CompanionKind::Panda => draw_panda(p, f),
        CompanionKind::Penguin => draw_penguin(p, f),
        CompanionKind::Raccoon => draw_raccoon(p, f),
        CompanionKind::Bunny => draw_bunny(p, f),
        CompanionKind::Astro => draw_astro(p, f),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArmMode {
    Relax,
    Swing,
    HandsBack,
    Bhangra,
    Moonwalk,
    Chai,
    Popcorn,
    Flail,
    Sneak,
    Wave,
    Push,
    HoldOrb,
    Cheer,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EyeMode {
    Normal,
    Cool,
    Bhangra,
    Crazy,
    Sneaky,
    Happy,
    Sleep,
    Excited,
    Effort,
}

struct CharFrame {
    stride: f32,
    clock: f32,
    arm_mode: ArmMode,
    eye_mode: EyeMode,
    blinking: bool,
    accent: Color,
    dark: bool,
    bhangra: bool,
    moonwalk: bool,
    belly_slide: bool,
    hop: f32,
    dance_speed: f32,
}

/// Shared expressive anime/Pixar eye pair (character faces +X right).
fn draw_eyes(p: &mut Painter, f: &CharFrame, lx: f32, rx: f32, y: f32, r: f32, iris: Color) {
    let pupil_dx = match f.eye_mode {
        EyeMode::Sneaky => (f.clock * 2.0).sin() * 2.0,
        EyeMode::Crazy => 1.5,
        _ => 1.2,
    };
    for (idx, ex) in [lx, rx].into_iter().enumerate() {
        if f.blinking {
            p.quad((ex - r, y), (ex, y + 1.6), (ex + r, y), 2.3, rgb(0x1e1b24));
            continue;
        }
        match f.eye_mode {
            EyeMode::Sleep => {
                p.quad((ex - r * 0.85, y - 0.5), (ex, y + r * 0.72), (ex + r * 0.85, y - 0.5), 2.5, rgb(0x1e1b24));
            }
            EyeMode::Happy | EyeMode::Bhangra => {
                p.quad((ex - r * 0.9, y + 1.5), (ex, y - r * 0.85), (ex + r * 0.9, y + 1.5), 2.8, rgb(0x1e1b24));
                if f.eye_mode == EyeMode::Bhangra {
                    // Sparkly joyful highlight dot above happy eyes!
                    p.circle(ex + r * 0.7, y - r * 0.65, 1.5, rgb(0xfde047));
                }
            }
            EyeMode::Effort => {
                let dir = if idx == 0 { 1.0 } else { -1.0 };
                p.line(ex - r * 0.7 * dir, y - r * 0.55, ex + r * 0.5 * dir, y, 2.6, rgb(0x1e1b24));
                p.line(ex + r * 0.5 * dir, y, ex - r * 0.7 * dir, y + r * 0.55, 2.6, rgb(0x1e1b24));
            }
            EyeMode::Crazy => {
                let er = r * if idx == 0 { 1.25 } else { 1.05 };
                p.circle(ex, y, er, Color::WHITE);
                p.ellipse_stroke(ex, y, er, er, 1.5, rgb(0x1e1b24));
                let jitter = (f.clock * 18.0 + idx as f32 * 2.0).sin() * 1.4;
                p.circle(ex + pupil_dx + jitter, y + jitter * 0.6, er * 0.42, rgb(0x111118));
                p.circle(ex + pupil_dx - 1.2, y - 1.5, er * 0.20, Color::WHITE);
            }
            _ => {
                p.circle(ex, y, r, iris);
                p.circle(ex + pupil_dx, y, r * 0.58, rgb(0x14131c));
                p.circle(ex + pupil_dx - r * 0.24, y - r * 0.28, r * 0.26, Color::WHITE);
                p.circle(ex + pupil_dx + r * 0.22, y + r * 0.22, r * 0.12, Color::WHITE.alpha(0.75));
                if f.eye_mode == EyeMode::Cool {
                    p.fill(rect(ex - r - 0.5, y - r - 0.5, r * 2.0 + 1.0, r * 0.85), 2.0, rgb(0x2d2a3a).alpha(0.88));
                    p.line(ex - r * 1.05, y - r * 0.22, ex + r * 1.05, y - r * 0.22, 2.2, rgb(0x14131c));
                }
            }
        }
    }
}

/// Subtle depth shade for the far leg/arm so left and right limbs always match in hue.
fn shade_limb(c: Color, factor: f32) -> Color {
    Color { r: (c.r * factor).clamp(0.0, 1.0), g: (c.g * factor).clamp(0.0, 1.0), b: (c.b * factor).clamp(0.0, 1.0), a: c.a }
}

/// Shared articulated legs + feet anchored from hips (`y = 80`) down to ground (`y = 95.5`),
/// using matching colors and symmetric proportions on both left and right legs.
fn draw_feet(p: &mut Painter, f: &CharFrame, leg: Color, foot: Color, rim: Option<Color>) {
    let hip_y = 80.0;
    let ground_y = 95.5;
    let leg_w = 5.8;
    let foot_rx = 6.9;
    let foot_ry = 3.8;
    let toe = 1.5;
    let back_leg = shade_limb(leg, 0.90);
    let back_foot = shade_limb(foot, 0.92);

    let draw_leg = |p: &mut Painter, hip_x: f32, kx: f32, ky: f32, fx: f32, fy: f32, lc: Color, fc: Color| {
        if let Some(o) = rim {
            p.quad((hip_x, hip_y), (kx, ky), (fx, fy), leg_w + 1.8, o);
        }
        p.quad((hip_x, hip_y), (kx, ky), (fx, fy), leg_w, lc);
        p.ellipse(fx + toe, fy, foot_rx, foot_ry, fc);
        if let Some(o) = rim {
            p.ellipse_stroke(fx + toe, fy, foot_rx, foot_ry, 1.1, o);
        }
    };

    if f.bhangra {
        // Real Bhangra alternating bent-knee lifts: standing leg planted firmly, opposite knee bends out & up!
        let lift_l = (-f.stride).max(0.0);
        let lift_r = f.stride.max(0.0);

        let lx = 42.0 - lift_l * 5.0;
        let ly = ground_y - lift_l * 8.0;
        let lkx = 39.0 - lift_l * 10.5;
        let lky = 88.0 - lift_l * 4.5;
        draw_leg(p, 43.0, lkx, lky, lx, ly, back_leg, back_foot);

        let rx = 58.0 + lift_r * 5.0;
        let ry = ground_y - lift_r * 8.0;
        let rkx = 61.0 + lift_r * 10.5;
        let rky = 88.0 - lift_r * 4.5;
        draw_leg(p, 57.0, rkx, rky, rx, ry, leg, foot);
        return;
    }

    if f.moonwalk {
        // Classic moonwalk: front foot glides flat while back foot pops onto its toe/heel with a sleek knee bend!
        let slide = f.stride * 7.5;
        let pop_l = if f.stride > 0.0 { 3.5 } else { 0.0 };
        let pop_r = if f.stride <= 0.0 { 3.5 } else { 0.0 };

        let (lx, ly) = (43.0 - slide, ground_y - pop_l);
        draw_leg(p, 43.0, 44.0 - slide * 0.4, 88.0 - pop_l * 0.6, lx, ly, back_leg, back_foot);

        let (rx, ry) = (57.0 + slide, ground_y - pop_r);
        draw_leg(p, 57.0, 58.0 + slide * 0.4, 88.0 - pop_r * 0.6, rx, ry, leg, foot);
        return;
    }

    let (amp, lift_amp) = match f.arm_mode {
        ArmMode::Relax | ArmMode::Wave | ArmMode::HoldOrb | ArmMode::Cheer | ArmMode::Chai | ArmMode::Popcorn => (0.0, 0.0),
        ArmMode::Flail => (8.5, 6.0),
        ArmMode::Sneak => (5.5, 6.5),
        ArmMode::Push => (6.5, 4.5),
        _ => (6.8, 4.8),
    };
    let swing = f.stride * amp;
    let lift_l = (-f.stride).max(0.0) * lift_amp;
    let lift_r = f.stride.max(0.0) * lift_amp;

    // Back leg + foot (symmetric geometry, subtle 10% depth shade)
    let (lx, ly) = (43.0 - swing, ground_y - lift_l);
    draw_leg(p, 43.0, 43.0 - swing * 0.45 + 2.2, 88.0 - lift_l * 0.65, lx, ly, back_leg, back_foot);

    // Front leg + foot
    let (rx, ry) = (57.0 + swing, ground_y - lift_r);
    draw_leg(p, 57.0, 57.0 + swing * 0.45 + 2.2, 88.0 - lift_r * 0.65, rx, ry, leg, foot);
}

/// Draw cute arms/wings in every walk, dance, and delivery style (character faces +X right).
fn draw_arms(p: &mut Painter, f: &CharFrame, col: Color, accent: Color, y_shoulder: f32) {
    match f.arm_mode {
        ArmMode::Bhangra => {
            // Iconic Bhangra pose: BOTH arms thrown high with smooth shoulder pump & wrist-twist hands!
            let pump = f.stride * 7.5;
            let twist = (f.clock * (8.5 * f.dance_speed)).sin() * 4.2;
            let (lx, ly) = (20.0 + twist * 0.4, y_shoulder - 27.0 - pump);
            let (rx, ry) = (80.0 - twist * 0.4, y_shoulder - 27.0 + pump);
            p.quad((34.0, y_shoulder), (18.0, y_shoulder - 8.0 - pump), (lx, ly), 6.4, col);
            p.quad((66.0, y_shoulder), (82.0, y_shoulder - 8.0 + pump), (rx, ry), 6.4, col);
            // Bright festive wristband cuffs + expressive wrist-flick jazz hands so arms pop on dark wallpapers too!
            p.circle(lx, ly + 4.0, 3.6, f.accent);
            p.circle(rx, ry + 4.0, 3.6, f.accent);
            p.ellipse(20.0 + twist * 0.6, y_shoulder - 29.0 - pump, 4.8, 3.4, accent);
            p.ellipse(80.0 - twist * 0.6, y_shoulder - 29.0 + pump, 4.8, 3.4, accent);
        }
        ArmMode::Moonwalk => {
            // One hand hovering near hat/forehead, one sleekly bent behind!
            p.quad((62.0, y_shoulder), (76.0, y_shoulder - 8.0), (66.0, y_shoulder - 23.0), 5.8, col);
            p.circle(66.0, y_shoulder - 23.0, 3.6, accent);
            p.quad((36.0, y_shoulder + 2.0), (20.0, y_shoulder + 8.0), (26.0, y_shoulder + 17.0), 5.6, col);
        }
        ArmMode::Popcorn => {
            // Cozy video-watching pose: holding a classic red-and-white striped mini popcorn tub!
            p.quad((36.0, y_shoulder + 2.0), (43.0, y_shoulder + 14.0), (50.0, y_shoulder + 13.0), 5.4, col);
            p.quad((64.0, y_shoulder + 2.0), (68.0, y_shoulder + 13.0), (62.0, y_shoulder + 13.0), 5.4, col);
            let tub = rect(49.0, y_shoulder + 5.0, 16.0, 14.0);
            p.fill(tub, 3.0, rgb(0xffffff));
            p.fill(rect(52.0, y_shoulder + 5.5, 3.2, 13.0), 1.0, rgb(0xef4444));
            p.fill(rect(59.0, y_shoulder + 5.5, 3.2, 13.0), 1.0, rgb(0xef4444));
            p.stroke(tub, 3.0, 1.2, rgb(0xdc2626));
            // Fluffy buttered popcorn puffs on top!
            p.circle(52.0, y_shoulder + 4.0, 3.4, rgb(0xfef08a));
            p.circle(57.0, y_shoulder + 2.6, 3.8, rgb(0xfde047));
            p.circle(62.0, y_shoulder + 4.2, 3.2, rgb(0xfef08a));
        }
        ArmMode::Chai => {
            // Cozy steaming chai / coffee cup held in front!
            p.quad((36.0, y_shoulder + 2.0), (44.0, y_shoulder + 13.0), (54.0, y_shoulder + 12.0), 5.6, col);
            p.quad((64.0, y_shoulder + 2.0), (68.0, y_shoulder + 12.0), (60.0, y_shoulder + 12.0), 5.6, col);
            let cup = rect(51.0, y_shoulder + 4.0, 14.0, 13.0);
            p.fill(cup, 3.5, rgb(0xfef3c7));
            p.stroke(cup, 3.5, 1.4, rgb(0xb45309));
            p.ellipse_stroke(65.5, y_shoulder + 10.5, 3.2, 3.8, 1.8, rgb(0xb45309));
            // Rising warm steam curls!
            for (i, dx) in [55.0f32, 60.5].into_iter().enumerate() {
                let sw = (f.clock * 4.0 + i as f32 * 1.8).sin() * 2.5;
                p.quad((dx, y_shoulder + 2.0), (dx + sw, y_shoulder - 4.0), (dx - sw * 0.7, y_shoulder - 10.0), 1.6, Color::WHITE.alpha(0.75));
            }
        }
        ArmMode::HandsBack => {
            p.quad((38.0, y_shoulder), (21.0, y_shoulder + 10.0), (27.0, y_shoulder + 17.0), 6.2, col);
            p.circle(27.0, y_shoulder + 17.0, 3.6, accent);
        }
        ArmMode::Push => {
            p.line(58.0, y_shoulder - 1.0, 84.0, y_shoulder - 5.0, 6.4, col);
            p.line(54.0, y_shoulder + 5.0, 83.0, y_shoulder + 3.0, 6.0, shade_limb(col, 0.88));
            p.circle(85.0, y_shoulder - 5.0, 4.2, accent);
            p.circle(84.0, y_shoulder + 3.0, 4.0, accent);
        }
        ArmMode::HoldOrb => {
            p.quad((54.0, y_shoulder), (68.0, y_shoulder + 8.0), (76.0, y_shoulder - 2.0), 5.8, col);
        }
        ArmMode::Cheer => {
            let w = (f.clock * 14.0).sin() * 5.0;
            p.quad((36.0, y_shoulder), (22.0, y_shoulder - 12.0), (24.0, y_shoulder - 22.0 + w), 5.8, col);
            p.quad((64.0, y_shoulder), (78.0, y_shoulder - 12.0), (76.0, y_shoulder - 22.0 - w), 5.8, col);
        }
        ArmMode::Wave => {
            let w = (f.clock * 10.0).sin() * 7.0;
            p.quad((62.0, y_shoulder), (75.0, y_shoulder - 6.0), (80.0 + w * 0.4, y_shoulder - 19.0 + w * 0.3), 5.8, col);
            p.quad((36.0, y_shoulder + 2.0), (28.0, y_shoulder + 12.0), (33.0, y_shoulder + 17.0), 5.2, col);
        }
        ArmMode::Flail => {
            let w = f.stride * 15.0;
            p.quad((36.0, y_shoulder), (20.0, y_shoulder - 6.0 - w), (16.0, y_shoulder - 14.0 - w), 5.8, col);
            p.quad((64.0, y_shoulder), (80.0, y_shoulder - 6.0 + w), (84.0, y_shoulder - 14.0 + w), 5.8, col);
        }
        ArmMode::Sneak => {
            p.quad((60.0, y_shoulder), (73.0, y_shoulder - 3.0), (77.0, y_shoulder + 5.0), 5.4, col);
            p.quad((38.0, y_shoulder + 1.0), (26.0, y_shoulder + 7.0), (23.0, y_shoulder + 13.0), 5.2, col);
        }
        ArmMode::Swing => {
            let w = f.stride * 11.0;
            p.quad((38.0, y_shoulder + 1.0), (28.0 - w * 0.5, y_shoulder + 11.0), (32.0 - w, y_shoulder + 18.0), 5.6, col);
            p.quad((60.0, y_shoulder + 1.0), (70.0 + w * 0.5, y_shoulder + 11.0), (66.0 + w, y_shoulder + 18.0), 5.6, col);
        }
        ArmMode::Relax => {
            p.quad((36.0, y_shoulder + 2.0), (27.0, y_shoulder + 12.0), (32.0, y_shoulder + 18.0), 5.4, col);
            p.quad((63.0, y_shoulder + 2.0), (72.0, y_shoulder + 12.0), (67.0, y_shoulder + 18.0), 5.4, col);
        }
    }
}

/// 1. Owl (Owlio-inspired wise owl with fluffy ear tufts & golden amber eyes).
fn draw_owl(p: &mut Painter, f: &CharFrame) {
    let body = rgb(0x4b445e);
    let body_hi = rgb(0x635b7a);
    let belly = rgb(0xf5efe6);
    let feather = rgb(0xd7cbb8);
    let wing = rgb(0x3a344b);
    let beak = rgb(0xf59e0b);

    draw_feet(p, f, rgb(0xf59e0b), rgb(0xf59e0b), None);
    p.poly(&[(30.0, 26.0), (23.0, 9.0), (41.0, 19.0)], body);
    p.poly(&[(68.0, 26.0), (76.0, 9.0), (58.0, 19.0)], body);
    p.poly(&[(31.0, 23.0), (27.0, 13.0), (38.0, 20.0)], body_hi);
    p.poly(&[(67.0, 23.0), (72.0, 13.0), (61.0, 20.0)], body_hi);
    p.ellipse(50.0, 56.0, 27.0, 31.0, body);
    p.ellipse(50.0, 48.0, 24.0, 23.0, body_hi.alpha(0.45));
    p.ellipse(52.0, 66.0, 17.5, 18.0, belly);
    for (cx, cy) in [(46.0, 62.0), (54.0, 62.0), (61.0, 62.0), (50.0, 70.0), (58.0, 70.0)] {
        p.quad((cx - 3.0, cy), (cx, cy + 3.2), (cx + 3.0, cy), 1.6, feather);
    }
    p.circle(42.0, 38.0, 12.2, rgb(0xfaf5ee));
    p.circle(60.0, 38.0, 12.2, rgb(0xfaf5ee));
    p.ellipse_stroke(42.0, 38.0, 12.2, 12.2, 1.5, body.alpha(0.35));
    p.ellipse_stroke(60.0, 38.0, 12.2, 12.2, 1.5, body.alpha(0.35));
    draw_eyes(p, f, 42.0, 60.0, 38.0, 7.6, rgb(0xf59e0b));
    p.poly(&[(48.0, 43.0), (57.0, 43.0), (52.8, 51.5)], beak);
    p.poly(&[(50.0, 44.0), (55.0, 44.0), (52.5, 47.0)], rgb(0xfde68a));
    p.ellipse(31.0, 46.0, 4.0, 2.3, rgb(0xf472b6).alpha(0.35));
    p.ellipse(71.0, 46.0, 4.0, 2.3, rgb(0xf472b6).alpha(0.35));
    p.fill(rect(31.0, 52.0, 38.0, 5.5), 3.0, f.accent.alpha(0.88));
    draw_arms(p, f, wing, body_hi, 56.0);
}

/// 2. Cat (Cute warm ginger/cream Neko with swishing tail & whiskers).
fn draw_cat(p: &mut Painter, f: &CharFrame) {
    let coat = rgb(0xf7b267);
    let shade = rgb(0xe08e45);
    let cream = rgb(0xfff5e6);
    let ear_in = rgb(0xf9a8d4);

    let wag = (f.clock * if f.arm_mode == ArmMode::Flail || f.bhangra { 14.0 } else { 5.0 }).sin() * 11.0;
    p.quad((28.0, 74.0), (10.0, 62.0 + wag * 0.5), (14.0 + wag * 0.3, 40.0 + wag * 0.4), 6.2, shade);
    p.circle(14.0 + wag * 0.3, 40.0 + wag * 0.4, 3.2, cream);
    draw_feet(p, f, coat, cream, None);
    p.ellipse(50.0, 65.0, 22.0, 22.0, coat);
    p.ellipse(53.0, 68.0, 13.0, 14.0, cream);
    p.poly(&[(30.0, 34.0), (26.0, 11.0), (45.0, 24.0)], coat);
    p.poly(&[(70.0, 34.0), (74.0, 11.0), (55.0, 24.0)], coat);
    p.poly(&[(32.0, 31.0), (29.5, 17.0), (42.0, 25.0)], ear_in);
    p.poly(&[(68.0, 31.0), (70.5, 17.0), (58.0, 25.0)], ear_in);
    p.ellipse(50.0, 38.0, 24.5, 20.5, coat);
    p.line(47.0, 19.0, 47.0, 25.0, 2.5, shade);
    p.line(52.0, 18.0, 52.0, 26.0, 2.5, shade);
    p.line(57.0, 19.0, 57.0, 25.0, 2.5, shade);
    for dy in [-2.5f32, 2.5] {
        p.line(23.0, 43.0 + dy, 33.0, 43.5 + dy * 0.5, 1.3, rgb(0x4a3423).alpha(0.65));
        p.line(77.0, 43.0 + dy, 69.0, 43.5 + dy * 0.5, 1.3, rgb(0x4a3423).alpha(0.65));
    }
    draw_eyes(p, f, 42.0, 61.0, 38.0, 6.2, rgb(0x34d399));
    p.poly(&[(50.0, 43.0), (55.5, 43.0), (52.7, 46.2)], rgb(0xf472b6));
    p.quad((47.5, 47.5), (50.0, 50.5), (52.7, 47.2), 1.8, rgb(0x3f2a1d));
    p.quad((52.7, 47.2), (55.5, 50.5), (58.0, 47.5), 1.8, rgb(0x3f2a1d));
    p.line(35.0, 55.0, 65.0, 55.0, 4.2, f.accent);
    p.circle(54.0, 58.0, 3.3, rgb(0xfbbf24));
    draw_arms(p, f, coat, cream, 60.0);
}

/// 3. Dog (Bouncy Shiba/Corgi pup with wagging tail, perky ears & happy tongue).
fn draw_dog(p: &mut Painter, f: &CharFrame) {
    let tan = rgb(0xe8a14a);
    let cream = rgb(0xfff7eb);

    let wag = (f.clock * if f.arm_mode == ArmMode::Flail || f.bhangra { 18.0 } else { 8.5 }).sin() * 9.0;
    p.quad((27.0, 72.0), (14.0, 60.0 + wag * 0.5), (22.0 + wag * 0.4, 49.0), 7.2, tan);
    p.circle(22.0 + wag * 0.4, 49.0, 3.8, cream);
    draw_feet(p, f, tan, cream, None);
    p.ellipse(50.0, 66.0, 23.0, 21.5, tan);
    p.ellipse(54.0, 68.0, 14.0, 14.5, cream);
    let bounce = f.stride.abs() * 3.0;
    p.poly(&[(30.0, 33.0), (24.0, 12.0 - bounce), (44.0, 23.0)], tan);
    p.poly(&[(70.0, 33.0), (76.0, 12.0 - bounce), (56.0, 23.0)], tan);
    p.poly(&[(32.0, 30.0), (28.0, 17.0 - bounce), (41.0, 24.0)], rgb(0xfbd5c0));
    p.poly(&[(68.0, 30.0), (72.0, 17.0 - bounce), (59.0, 24.0)], rgb(0xfbd5c0));
    p.ellipse(50.0, 38.0, 24.0, 20.5, tan);
    p.ellipse(53.0, 46.5, 18.5, 11.5, cream);
    p.ellipse(42.0, 29.0, 3.0, 1.8, cream);
    p.ellipse(60.0, 29.0, 3.0, 1.8, cream);
    draw_eyes(p, f, 42.0, 60.0, 37.5, 5.8, rgb(0x3b2718));
    p.ellipse(53.5, 43.0, 4.2, 3.0, rgb(0x1f1918));
    p.circle(52.2, 42.0, 1.1, Color::WHITE.alpha(0.75));
    if matches!(f.arm_mode, ArmMode::Swing | ArmMode::Flail | ArmMode::Wave | ArmMode::Cheer | ArmMode::Bhangra) {
        p.ellipse(53.5, 50.0, 3.5, 4.3, rgb(0xfb7185));
    }
    p.quad((47.5, 46.8), (53.5, 51.0), (59.5, 46.8), 1.9, rgb(0x2d1f18));
    p.line(34.0, 56.0, 66.0, 56.0, 4.8, f.accent);
    p.circle(55.0, 59.0, 3.2, rgb(0xfde047));
    draw_arms(p, f, tan, cream, 60.0);
}

/// 4. Fox (Sleek Kitsune with huge fluffy white-tipped tail & tall dark-tipped ears).
fn draw_fox(p: &mut Painter, f: &CharFrame) {
    let rust = rgb(0xf97316);
    let deep = rgb(0xc2410c);
    let cream = rgb(0xfff7ed);
    let tip = rgb(0x27202b);

    let wag = (f.clock * if f.bhangra { 12.0 } else { 5.2 }).sin() * 8.0;
    p.quad((29.0, 74.0), (6.0, 66.0 + wag * 0.4), (11.0 + wag * 0.3, 44.0 + wag * 0.3), 12.5, rust);
    p.circle(11.0 + wag * 0.3, 44.0 + wag * 0.3, 6.8, cream);
    draw_feet(p, f, tip, tip, None);
    p.ellipse(50.0, 66.0, 20.5, 21.5, rust);
    p.ellipse(54.0, 68.0, 12.5, 15.0, cream);
    p.poly(&[(29.0, 34.0), (22.0, 7.0), (45.0, 23.0)], rust);
    p.poly(&[(71.0, 34.0), (78.0, 7.0), (55.0, 23.0)], rust);
    p.poly(&[(24.0, 15.0), (22.0, 7.0), (31.0, 13.0)], tip);
    p.poly(&[(76.0, 15.0), (78.0, 7.0), (69.0, 13.0)], tip);
    p.poly(&[(31.0, 30.0), (27.5, 16.0), (41.0, 24.0)], cream);
    p.poly(&[(69.0, 30.0), (72.5, 16.0), (59.0, 24.0)], cream);
    p.ellipse(50.0, 38.0, 24.0, 19.5, rust);
    p.poly(&[(27.0, 42.0), (53.0, 56.0), (75.0, 42.0), (62.0, 40.0), (53.0, 47.0), (41.0, 40.0)], cream);
    draw_eyes(p, f, 42.0, 61.0, 37.0, 6.0, rgb(0xf59e0b));
    p.ellipse(54.5, 44.5, 3.6, 2.5, tip);
    p.quad((49.0, 48.0), (54.5, 51.0), (60.5, 47.2), 1.8, tip);
    p.fill(rect(34.0, 54.0, 33.0, 4.8), 2.5, f.accent);
    draw_arms(p, f, deep, tip, 60.0);
}

/// 5. Chibi Sprite (Adorable Miyazaki/miniature-world glowing dewdrop leaf spirit).
fn draw_sprite(p: &mut Painter, f: &CharFrame) {
    let base = Color { r: (0.76 + f.accent.r * 0.24).min(1.0), g: (0.84 + f.accent.g * 0.16).min(1.0), b: (0.86 + f.accent.b * 0.14).min(1.0), a: 1.0 };
    let rim = f.accent.alpha(if f.dark { 0.85 } else { 0.65 });
    let leaf = rgb(0x4ade80);
    let leaf_dark = rgb(0x16a34a);

    for i in 0..3 {
        let ph = (f.clock * 2.4 + i as f32 * 2.1).sin();
        p.circle(20.0 + i as f32 * 6.0, 58.0 - i as f32 * 11.0 + ph * 4.0, 2.2, f.accent.alpha(0.55 + ph * 0.3));
    }
    draw_feet(p, f, base, f.accent, Some(rim));
    let sway = (f.clock * 4.0).sin() * 5.0;
    p.quad((50.0, 22.0), (50.0 + sway * 0.5, 13.0), (53.0 + sway, 7.0), 2.6, leaf_dark);
    p.ellipse(60.0 + sway, 9.0, 8.5, 4.5, leaf);
    p.ellipse(44.0 + sway * 0.7, 12.0, 6.0, 3.2, rgb(0x86efac));
    p.ellipse(50.0, 55.0, 31.0, 32.0, f.accent.alpha(0.16));
    p.ellipse(50.0, 56.0, 25.5, 27.5, base);
    p.ellipse_stroke(50.0, 56.0, 25.5, 27.5, 2.0, rim);
    p.ellipse(42.0, 37.0, 7.5, 4.0, Color::WHITE.alpha(0.65));
    p.ellipse(34.0, 50.0, 5.0, 3.0, rgb(0xf472b6).alpha(0.45));
    p.ellipse(68.0, 50.0, 5.0, 3.0, rgb(0xf472b6).alpha(0.45));
    draw_eyes(p, f, 42.0, 61.0, 44.0, 6.4, rgb(0x312e81));
    p.quad((48.5, 51.0), (52.0, 54.5), (55.5, 51.0), 2.0, rgb(0x312e81));
    draw_arms(p, f, base, f.accent, 60.0);
}

/// 6. Panda (Chunky Kung-Fu / Bhangra Panda with festive headband!).
fn draw_panda(p: &mut Painter, f: &CharFrame) {
    let white = rgb(0xfafaf9);
    let shade = rgb(0xe7e5e4);
    let ink = rgb(0x1f2229);
    let ink_hi = rgb(0x363b47);

    draw_feet(p, f, ink, ink, None);
    // Chunky round body + shoulder harness band
    p.ellipse(50.0, 66.0, 25.0, 22.5, white);
    p.ellipse_stroke(50.0, 66.0, 25.0, 22.5, 1.5, shade);
    p.fill(rect(28.0, 53.0, 44.0, 8.0), 4.0, ink);
    // Cute round black ears
    p.circle(30.0, 20.0, 9.5, ink);
    p.circle(70.0, 20.0, 9.5, ink);
    p.circle(30.0, 20.0, 4.5, ink_hi);
    p.circle(70.0, 20.0, 4.5, ink_hi);
    // Big round head
    p.ellipse(50.0, 37.0, 25.5, 21.0, white);
    p.ellipse_stroke(50.0, 37.0, 25.5, 21.0, 1.4, shade);
    // Festive Kung-Fu / Bhangra headband with swaying tails!
    let tail_w = (f.clock * 8.0).sin() * 4.0;
    p.line(26.0, 26.0, 13.0, 30.0 + tail_w, 3.6, f.accent);
    p.line(26.0, 26.0, 16.0, 37.0 - tail_w * 0.6, 3.2, f.accent.alpha(0.85));
    p.fill(rect(27.0, 22.5, 46.0, 5.2), 2.5, f.accent);
    // Classic panda oval eye patches
    p.ellipse(41.0, 38.5, 9.2, 7.6, ink);
    p.ellipse(61.0, 38.5, 9.2, 7.6, ink);
    // Expressive eyes on dark patches (bright catchlights)
    if matches!(f.eye_mode, EyeMode::Happy | EyeMode::Bhangra) {
        p.quad((36.5, 39.5), (41.0, 34.5), (45.5, 39.5), 2.5, Color::WHITE);
        p.quad((56.5, 39.5), (61.0, 34.5), (65.5, 39.5), 2.5, Color::WHITE);
    } else if f.eye_mode == EyeMode::Sleep {
        p.quad((36.5, 38.5), (41.0, 41.5), (45.5, 38.5), 2.2, Color::WHITE);
        p.quad((56.5, 38.5), (61.0, 41.5), (65.5, 38.5), 2.2, Color::WHITE);
    } else {
        draw_eyes(p, f, 41.0, 61.0, 38.5, 4.6, Color::WHITE);
    }
    // Rosy cheeks + button nose + joyful grin
    p.ellipse(31.0, 45.0, 4.2, 2.5, rgb(0xf472b6).alpha(0.45));
    p.ellipse(71.0, 45.0, 4.2, 2.5, rgb(0xf472b6).alpha(0.45));
    p.ellipse(52.0, 43.8, 4.4, 2.8, ink);
    p.quad((46.5, 48.0), (52.0, 52.0), (57.5, 48.0), 2.0, ink);
    draw_arms(p, f, ink, ink_hi, 58.0);
}

/// 7. Penguin (Boss Tuxedo Penguin — waddles, slaps flippers, belly-slides on zoomies!).
fn draw_penguin(p: &mut Painter, f: &CharFrame) {
    let tux = rgb(0x1e293b);
    let tux_hi = rgb(0x334155);
    let belly = rgb(0xf8fafc);
    let orange = rgb(0xf97316);
    let gold = rgb(0xfbbf24);

    if !f.belly_slide {
        draw_feet(p, f, orange, orange, None);
    }
    // Sleek tuxedo body + snowy belly
    p.ellipse(50.0, 56.0, 26.0, 32.0, tux);
    p.ellipse(50.0, 46.0, 22.0, 20.0, tux_hi.alpha(0.45));
    p.ellipse(52.0, 64.0, 18.5, 21.5, belly);
    // Heart-shaped white facial mask
    p.circle(42.5, 37.5, 10.5, belly);
    p.circle(59.5, 37.5, 10.5, belly);
    p.ellipse(51.0, 43.0, 16.0, 9.0, belly);
    // Cute head tuft
    p.poly(&[(45.0, 25.0), (51.0, 15.0), (55.0, 25.0)], tux);
    draw_eyes(p, f, 42.5, 59.5, 37.5, 5.4, rgb(0x38bdf8));
    // Rosy cheeks + golden beak
    p.ellipse(32.5, 44.0, 4.0, 2.3, rgb(0xfb7185).alpha(0.42));
    p.ellipse(69.5, 44.0, 4.0, 2.3, rgb(0xfb7185).alpha(0.42));
    p.poly(&[(46.5, 42.5), (58.0, 42.5), (52.5, 50.0)], orange);
    p.poly(&[(48.5, 43.2), (56.0, 43.2), (52.5, 46.5)], gold);
    // Dapper bow-tie in accent color!
    p.poly(&[(44.0, 52.0), (52.0, 55.5), (44.0, 59.0)], f.accent);
    p.poly(&[(60.0, 52.0), (52.0, 55.5), (60.0, 59.0)], f.accent);
    p.circle(52.0, 55.5, 2.6, Color::WHITE);
    draw_arms(p, f, tux, tux_hi, 56.0);
}

/// 8. Raccoon (Mischievous Trash-Panda Bandit with striped tail & bandit mask!).
fn draw_raccoon(p: &mut Painter, f: &CharFrame) {
    let fur = rgb(0x7c8594);
    let fur_lt = rgb(0xcbd5e1);
    let mask = rgb(0x1f2430);
    let cream = rgb(0xf1f5f9);

    // Striped bushy tail
    let wag = (f.clock * if f.bhangra { 12.0 } else { 5.8 }).sin() * 8.0;
    p.quad((28.0, 74.0), (8.0, 64.0 + wag * 0.4), (13.0 + wag * 0.3, 44.0 + wag * 0.3), 11.5, fur);
    p.circle(12.0 + wag * 0.25, 54.0 + wag * 0.3, 5.2, mask);
    p.circle(13.0 + wag * 0.3, 44.0 + wag * 0.3, 5.6, mask);

    draw_feet(p, f, mask, mask, None);
    p.ellipse(50.0, 66.0, 22.0, 21.5, fur);
    p.ellipse(53.0, 68.0, 13.5, 14.5, fur_lt);
    // Rounded white-rimmed raccoon ears
    p.poly(&[(29.0, 33.0), (26.0, 12.0), (44.0, 23.0)], fur);
    p.poly(&[(71.0, 33.0), (74.0, 12.0), (56.0, 23.0)], fur);
    p.poly(&[(31.0, 30.0), (29.0, 17.0), (41.0, 24.0)], cream);
    p.poly(&[(69.0, 30.0), (71.0, 17.0), (59.0, 24.0)], cream);
    // Head + iconic dark bandit eye mask!
    p.ellipse(50.0, 38.0, 25.0, 19.5, fur);
    p.fill(rect(28.0, 31.0, 46.0, 13.5), 6.5, mask);
    p.ellipse(53.0, 46.5, 12.5, 8.5, cream);
    // Bright eyes inside dark bandit mask
    if matches!(f.eye_mode, EyeMode::Happy | EyeMode::Bhangra) {
        p.quad((37.0, 39.0), (42.0, 34.0), (47.0, 39.0), 2.5, rgb(0xfde047));
        p.quad((56.0, 39.0), (61.0, 34.0), (66.0, 39.0), 2.5, rgb(0xfde047));
    } else if f.eye_mode == EyeMode::Sleep {
        p.quad((37.0, 38.0), (42.0, 41.0), (47.0, 38.0), 2.2, Color::WHITE);
        p.quad((56.0, 38.0), (61.0, 41.0), (66.0, 38.0), 2.2, Color::WHITE);
    } else {
        draw_eyes(p, f, 42.0, 61.0, 37.5, 5.0, rgb(0xfbbf24));
    }
    p.ellipse(54.0, 43.5, 3.8, 2.6, mask);
    p.quad((49.0, 47.5), (54.0, 50.5), (59.0, 47.2), 1.8, mask);
    // Bandana scarf!
    p.poly(&[(36.0, 54.0), (66.0, 54.0), (53.0, 64.0)], f.accent);
    draw_arms(p, f, fur, mask, 60.0);
}

/// 9. Bunny (Plump Mochi Rabbit with tall springy bouncing ears & fluffy puff tail).
fn draw_bunny(p: &mut Painter, f: &CharFrame) {
    let mochi = rgb(0xfff5f7);
    let rim = rgb(0xfbcfe8);
    let pink = rgb(0xf9a8d4);

    // Fluffy cotton puff tail!
    p.circle(27.0, 74.0, 7.5, Color::WHITE);
    p.ellipse_stroke(27.0, 74.0, 7.5, 7.5, 1.2, rim);
    draw_feet(p, f, mochi, mochi, Some(rim));

    // Tall springy bunny ears that visibly flop & bounce with hop + stride!
    let flop = (f.stride * 5.0) + (f.hop * 0.45);
    p.ellipse(39.0 - flop * 0.3, 15.0 + flop * 0.2, 6.2, 16.5, mochi);
    p.ellipse(39.0 - flop * 0.3, 16.0 + flop * 0.2, 3.2, 11.5, pink);
    p.ellipse(60.0 + flop * 0.3, 15.0 - flop * 0.2, 6.2, 16.5, mochi);
    p.ellipse(60.0 + flop * 0.3, 16.0 - flop * 0.2, 3.2, 11.5, pink);

    // Chubby mochi body & head
    p.ellipse(50.0, 66.0, 22.5, 22.0, mochi);
    p.ellipse_stroke(50.0, 66.0, 22.5, 22.0, 1.4, rim);
    p.ellipse(50.0, 41.0, 24.0, 20.0, mochi);
    p.ellipse_stroke(50.0, 41.0, 24.0, 20.0, 1.4, rim);

    // Rosy cheeks + expressive eyes + tiny pink Y-nose
    p.ellipse(33.0, 46.5, 4.8, 2.8, rgb(0xf472b6).alpha(0.45));
    p.ellipse(70.0, 46.5, 4.8, 2.8, rgb(0xf472b6).alpha(0.45));
    draw_eyes(p, f, 42.0, 61.0, 40.0, 5.8, rgb(0xec4899));
    p.ellipse(53.0, 45.0, 3.0, 2.2, rgb(0xf472b6));
    p.quad((49.0, 48.0), (51.5, 50.8), (53.0, 48.0), 1.6, rgb(0x701a75));
    p.quad((53.0, 48.0), (54.5, 50.8), (57.0, 48.0), 1.6, rgb(0x701a75));

    // Cute accent ribbon collar
    p.line(35.0, 56.5, 65.0, 56.5, 4.2, f.accent);
    draw_arms(p, f, mochi, pink, 61.0);
}

/// 10. Astro Bot (Chibi Astronaut with glossy visor LED emoji eyes & glowing jetpack!).
fn draw_astro(p: &mut Painter, f: &CharFrame) {
    let suit = rgb(0xf1f5f9);
    let shade = rgb(0xcbd5e1);
    let visor = rgb(0x0f172a);
    let led = if f.bhangra { rgb(0xfde047) } else { rgb(0x38bdf8) };

    // Mini jetpack + glowing thruster flame on jumps / dances!
    p.fill(rect(22.0, 52.0, 14.0, 24.0), 5.0, shade);
    if f.hop > 2.5 || f.bhangra || f.moonwalk {
        let flame = 8.0 + (f.clock * 24.0).sin().abs() * 6.0;
        p.poly(&[(24.0, 76.0), (34.0, 76.0), (29.0, 76.0 + flame)], rgb(0xf97316));
        p.poly(&[(26.5, 76.0), (31.5, 76.0), (29.0, 76.0 + flame * 0.6)], rgb(0xfde047));
    }

    draw_feet(p, f, suit, f.accent, Some(shade));
    // Space suit torso + chest status badge
    p.fill(rect(31.0, 52.0, 38.0, 33.0), 14.0, suit);
    p.stroke(rect(31.0, 52.0, 38.0, 33.0), 14.0, 1.5, shade);
    p.fill(rect(42.0, 61.0, 18.0, 10.0), 4.0, visor);
    p.circle(47.0, 66.0, 2.2, rgb(0x4ade80));
    p.circle(54.5, 66.0, 2.2, f.accent);

    // Glowing bobbing antenna
    let sway = (f.clock * 5.0).sin() * 4.0;
    p.line(50.0, 18.0, 50.0 + sway, 8.0, 2.5, shade);
    p.circle(50.0 + sway, 7.0, 4.2, f.accent);
    p.circle(50.0 + sway, 7.0, 2.0, Color::WHITE.alpha(0.8));

    // Big glossy helmet + dark curved visor
    p.ellipse(50.0, 37.0, 25.5, 22.0, suit);
    p.ellipse_stroke(50.0, 37.0, 25.5, 22.0, 1.6, shade);
    p.fill(rect(31.0, 25.0, 41.0, 23.0), 11.0, visor);
    p.ellipse(39.0, 29.0, 6.0, 2.2, Color::WHITE.alpha(0.28));

    // Animated LED emoji face inside visor!
    match f.eye_mode {
        EyeMode::Happy | EyeMode::Bhangra => {
            p.quad((38.0, 38.0), (43.5, 31.5), (49.0, 38.0), 2.8, led);
            p.quad((55.0, 38.0), (60.5, 31.5), (66.0, 38.0), 2.8, led);
            p.quad((47.0, 41.5), (52.0, 45.5), (57.0, 41.5), 2.0, led);
        }
        EyeMode::Sleep => {
            p.line(38.0, 37.0, 47.0, 37.0, 2.4, led.alpha(0.65));
            p.line(55.0, 37.0, 64.0, 37.0, 2.4, led.alpha(0.65));
        }
        EyeMode::Effort => {
            p.line(39.0, 33.0, 46.0, 36.5, 2.6, rgb(0xfde047));
            p.line(46.0, 36.5, 39.0, 40.0, 2.6, rgb(0xfde047));
            p.line(63.0, 33.0, 56.0, 36.5, 2.6, rgb(0xfde047));
            p.line(56.0, 36.5, 63.0, 40.0, 2.6, rgb(0xfde047));
        }
        EyeMode::Cool => {
            p.fill(rect(37.0, 33.0, 12.0, 4.5), 2.0, led);
            p.fill(rect(54.0, 33.0, 12.0, 4.5), 2.0, led);
            p.line(48.0, 42.0, 57.0, 41.0, 2.0, led);
        }
        EyeMode::Crazy => {
            p.circle(43.0, 36.5, 5.2, led);
            p.circle(60.0, 36.5, 3.8, rgb(0xf472b6));
            p.circle(43.0, 36.5, 2.0, visor);
            p.circle(60.0, 36.5, 1.5, visor);
        }
        _ => {
            if f.blinking {
                p.line(38.0, 37.0, 47.0, 37.0, 2.5, led);
                p.line(55.0, 37.0, 64.0, 37.0, 2.5, led);
            } else {
                p.ellipse(43.5, 36.5, 3.6, 5.2, led);
                p.ellipse(60.5, 36.5, 3.6, 5.2, led);
            }
        }
    }
    draw_arms(p, f, suit, f.accent, 59.0);
}

/// Draw the frosted glass Notification Courier Banner (`What::CompanionToast`).
pub fn draw_banner(ui: &mut Ui) {
    let c = ui.c;
    let toast = ui.st.toast.as_ref().or(ui.st.companion.ghost_toast.as_ref());
    let Some(t) = toast else { return };
    let Toast { note: n, to, .. } = t;
    let full = ui.p.area();

    let open_act = match to {
        To::Sender | To::Flash => Act::NoteOpen(n.id),
        To::Thread(id) => Act::Agent(id.clone()),
        To::File(path) => Act::Reveal(path.clone()),
        To::Update => Act::Open(What::Update),
        To::Timer(_) => Act::Open(What::Home),
        To::Event(Some(url)) => Act::Join(url.clone()),
        To::Event(None) => Act::Open(What::Calendar),
    };
    let label = format!("{}: {}. {}", n.app, n.title, n.body);
    let offered = super::bar::offered(ui.st);
    let spot = ui.spot(full, &label, 18.0, open_act);
    spot.alt = Act::NoteDismiss(n.id);
    spot.take = offered;

    ui.p.fill(rect(6.0, 14.0, 3.5, full.h - 28.0), 2.0, c.accent);

    let mut row = full.inset(14.0, 9.0);
    let av = row.cut_left(40.0).center(38.0, 38.0);
    let icon = match to {
        To::Event(_) => g::CALENDAR,
        To::Timer(true) => g::FOCUS,
        To::Timer(false) => g::TIMER,
        To::File(_) | To::Update => g::DOWNLOAD,
        _ => g::BELL,
    };
    if !n.aumid.is_empty() || n.face.is_some() {
        ui.sender(n, av);
    } else if let Some(picked) = Color::parse(&n.body) {
        ui.p.fill(av.center(32.0, 32.0), 10.0, picked);
    } else {
        ui.p.fill(av, 12.0, c.accent.alpha(0.16));
        ui.p.icon(icon, av, 19.0, c.accent);
    }
    row.cut_left(11.0);

    let close_r = row.cut_right(28.0).center(26.0, 26.0);
    ui.icon_button(close_r, g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
    row.cut_right(6.0);
    if let Some((text, name, act, width)) = super::note::extra(ui.p.shared(), t) {
        let width = width.min(98.0);
        let button = row.cut_right(width).center(width, 30.0);
        ui.button(button, None, &text, Kind::Normal, act).label = name.into();
        row.cut_right(8.0);
    } else if let To::File(path) = to {
        let button = row.cut_right(30.0).center(28.0, 28.0);
        ui.icon_button(button, g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone()));
        row.cut_right(6.0);
    }

    let title = if n.title.is_empty() { &n.app } else { &n.title };
    let body = n.body.replace('\n', " · ");
    let sub = if body.is_empty() { &n.app } else { &body };

    if ui.p.measure(sub, 12.2, 400) <= row.w {
        row.cut_top(10.0);
    }
    let mut head = row.cut_top(20.0);
    if !n.app.is_empty() && n.app != *title && head.w > 190.0 {
        let aw = ui.p.measure(&n.app, 11.0, 500).min(82.0) + 4.0;
        let app_r = head.cut_right(aw);
        ui.right(&n.app, app_r, 11.0, 500, c.faint);
        head.cut_right(4.0);
    }
    ui.text(title, head, 13.5, 600, c.text);
    row.cut_top(2.0);
    let mut style = Ui::style(12.2, 400, c.dim, smooth_compose::Align::Left);
    style.wrap = true;
    ui.p.text(sub, row, style);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_toast() -> Toast {
        Toast {
            note: smooth_platform::notify::Note {
                id: 7,
                app: "Mizu".into(),
                aumid: String::new(),
                title: "Hello".into(),
                body: "World".into(),
                at: 0,
                face: None,
                click: None,
                source: None,
                tray: None,
                asks: false,
            },
            until: Instant::now() + Duration::from_secs(10),
            to: To::Sender,
        }
    }

    #[test]
    fn return_summary_counts_only_unmuted_alerts_during_absence_and_open_tasks() {
        let mut st = crate::ui::tests::state();
        assert_eq!(summary(&st), None);
        activity_sample(&mut st, false, 200, 0);
        activity_sample(&mut st, true, 1200, 0);
        for (at, app) in [(199, "early"), (201, "ok"), (202, "muted"), (1201, "late")] {
            let mut note = sample_toast().note;
            note.at = at;
            note.aumid = app.to_string();
            st.notes.push(note);
        }
        st.cfg.alerts.muted.push("muted".into());
        for done in [false, true] {
            st.todos.push(smooth_core::store::Todo { text: "private".into(), done, day: st.today() });
        }
        st.cfg.home.notifications = true;
        st.cfg.home.todo = true;
        assert_eq!(summary(&st), Some((Some(1), Some(1))));
        st.notes_denied = true;
        assert_eq!(summary(&st), Some((None, Some(1))));
        st.cfg.home.todo = false;
        assert_eq!(summary(&st), None);
    }

    #[test]
    fn temporary_dances_return_to_the_selected_walk() {
        let cfg = CompanionCfg { walk: WalkStyle::Patrol, ..Default::default() };
        for pose in [WalkPose::Bhangra, WalkPose::Moonwalk, WalkPose::Spin] {
            let mut c = CompanionRuntime::default();
            c.dance(pose);
            for _ in 0..100 {
                c.step(0.05, &cfg, None, 0, 320.0, Situation::Desktop, 0.0);
                assert_eq!(c.pose, pose);
            }
            for _ in 0..32 {
                c.step(0.05, &cfg, None, 0, 320.0, Situation::Desktop, 0.0);
            }
            assert_eq!(c.pose, WalkPose::Patrol);
        }
    }

    #[test]
    fn nap_stops_the_delivery_and_leaves_the_notification_in_the_pill() {
        let mut st = crate::ui::tests::state();
        st.toast = Some(sample_toast());
        for _ in 0..40 {
            st.companion.step(0.033, &st.cfg.companion, st.toast.as_ref(), 1, 320.0, Situation::Desktop, 0.0);
        }
        assert!(st.companion.banner_visible());
        st.companion.set_sleeping(true);
        assert!(st.companion.delivery.is_none() && st.companion.ghost_toast.is_none());
        assert_eq!(st.companion.pose, WalkPose::Nap);
        assert!(!st.uses_companion_toast());
        assert_eq!(st.pill(1), Pill::Toast);
        st.companion.set_sleeping(false);
        assert!(st.uses_companion_toast());
        assert_ne!(st.pill(1), Pill::Toast);
    }

    #[test]
    fn push_right_choreography_reaches_present_and_retreats() {
        let mut c = CompanionRuntime::default();
        let cfg = CompanionCfg::default();
        let t = sample_toast();
        for _ in 0..40 {
            c.step(0.033, &cfg, Some(&t), 1, 320.0, Situation::Desktop, 0.0);
        }
        assert!(c.banner_visible());
        assert_eq!(c.delivery.as_ref().map(|d| d.phase), Some(DeliverPhase::Present));
        assert!(c.scale > 1.25);

        for _ in 0..20 {
            c.step(0.033, &cfg, None, 1, 320.0, Situation::Desktop, 0.0);
        }
        assert!(c.delivery.is_none());
        assert!(!c.banner_visible());
    }

    #[test]
    fn toss_up_choreography_launches_and_presents() {
        let mut c = CompanionRuntime::default();
        let cfg = CompanionCfg { delivery: NotifDelivery::TossUp, walk: WalkStyle::Cool, ..Default::default() };
        let t = sample_toast();
        for _ in 0..30 {
            c.step(0.033, &cfg, Some(&t), 2, 320.0, Situation::Desktop, 0.0);
        }
        assert!(c.banner_visible());
        assert_eq!(c.delivery.as_ref().map(|d| d.phase), Some(DeliverPhase::Present));
    }

    #[test]
    fn situational_rules_handle_music_video_work_and_focus() {
        let mut c = CompanionRuntime::default();
        let cfg = CompanionCfg::default();
        // Quiet Desktop Auto mode never spontaneously starts Bhangra.
        for _ in 0..300 {
            c.step(0.05, &cfg, None, 0, 320.0, Situation::Desktop, 0.0);
            assert_ne!(c.pose, WalkPose::Bhangra);
        }
        // Music playing triggers Bhangra with live audio beat.
        c.step(0.033, &cfg, None, 0, 320.0, Situation::Music, 0.85);
        assert_eq!(c.pose, WalkPose::Bhangra);
        assert!(c.beat > 0.2);
        // Video playing switches to calm popcorn Watch pose by default.
        c.step(0.033, &cfg, None, 0, 320.0, Situation::Video, 0.5);
        assert_eq!(c.pose, WalkPose::Watch);
        // Focus / DND puts the companion into a peaceful Nap.
        c.step(0.033, &cfg, None, 0, 320.0, Situation::Focus, 0.0);
        assert_eq!(c.pose, WalkPose::Nap);
        // Working in an app in Slow mode settles into calm Cool/Idle/Chai/Nap.
        c.step(0.033, &cfg, None, 0, 320.0, Situation::Working, 0.0);
        assert!(matches!(c.pose, WalkPose::Cool | WalkPose::Idle | WalkPose::Chai | WalkPose::Nap));

        // Explicit dance trigger works anytime.
        c.dance(WalkPose::Bhangra);
        c.step(0.033, &cfg, None, 0, 320.0, Situation::Desktop, 0.0);
        assert_eq!(c.pose, WalkPose::Bhangra);
        assert!(c.dance_t > 6.0);
    }

    #[test]
    fn collapsed_shelf_uses_compact_pill_width_without_losing_saved_width() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.desktop.layout.insert("apps".into(), smooth_core::config::DesktopBox { x: 20.0, y: 20.0, w: 840.0, h: 420.0, monitor: 0 });
        st.cfg.desktop.collapsed.push("apps".into());
        let (cw, ch) = crate::views::desktop::shelf_size(&st, smooth_core::desktop::ShelfKind::Apps, 500.0);
        assert_eq!((cw, ch), (crate::views::desktop::COLLAPSED_SHELF_W, crate::views::desktop::SHELF_HEAD));
        st.cfg.desktop.collapsed.clear();
        let (ew, _) = crate::views::desktop::shelf_size(&st, smooth_core::desktop::ShelfKind::Apps, 500.0);
        assert_eq!(ew, 840.0);
    }

    #[test]
    fn companion_climbs_bar_top_when_bar_is_full_and_keeps_consistent_size_across_ui_scales() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.general.size = 100.0;
        let normal_phys = effective_size(&st) * (st.cfg.general.size / 100.0);
        st.cfg.general.size = 130.0;
        let larger_phys = effective_size(&st) * (st.cfg.general.size / 100.0);
        assert!((normal_phys - larger_phys).abs() < 0.05);

        let ctx = Ctx { apps: 10, monitor: 0, w: 1180.0, h: 664.0 };
        assert!(needs_rooftop(&st, ctx, 1080.0, ctx.w));
        assert!(!needs_rooftop(&st, ctx, 840.0, ctx.w));
        st.companion.on_roof = true;
        st.companion.roof_t = 1.0;
        let stage = layout_stage(&st, ctx, 1080.0, ctx.w);
        assert!(stage.runway.1 - stage.runway.0 >= 110.0);
        assert!(stage.comp_feet_y <= ctx.h - layout::strip(&st) + 8.0);
        assert!(stage.comp_hit.right() <= ctx.w + 1.0);
        assert!(stage.comp_hit.y >= 0.0);
    }
}
