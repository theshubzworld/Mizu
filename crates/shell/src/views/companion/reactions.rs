//! Short cues from state already gathered by the shell.
use super::{detect_situation, Situation, WalkPose};
use crate::state::{State, To};
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::feeds::Sky;
use smooth_core::rect;
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Signals {
    plugged: Option<bool>,
    low: bool,
    full: bool,
    saver: bool,
    mic: bool,
    online: bool,
    wireless: bool,
    screenshot: Option<u64>,
    rain: bool,
    late: bool,
    playing: Option<bool>,
}

impl Signals {
    fn read(st: &State) -> Self {
        Self {
            plugged: st.battery.filter(|b| b.source_known).map(|b| b.plugged),
            low: st.battery.is_some_and(|b| b.source_known && !b.plugged && b.percent <= 15),
            full: st.battery.is_some_and(|b| b.source_known && b.plugged && b.percent == 100),
            saver: st.battery.is_some_and(|b| b.saver),
            mic: !st.in_use.microphone.is_empty(),
            online: st.net.online,
            wireless: st.net.wireless,
            screenshot: st.shot.map(|shot| shot.id),
            rain: st.weather.as_ref().is_some_and(|w| matches!(w.sky, Sky::Rain | Sky::Storm)),
            late: matches!(st.now.rem_euclid(86400) / 3600, 0..=4 | 23),
            playing: st.track.as_ref().map(|track| track.playing),
        }
    }

    fn change(self, last: Self) -> Option<Reaction> {
        // Only two known samples establish a power transition. A low unplug gets one cue.
        if self.full && !last.full && last.plugged.is_some() {
            Some(Reaction::Full)
        } else if self.plugged == Some(true) && last.plugged == Some(false) {
            Some(Reaction::Connected)
        } else if self.low && !last.low && last.plugged.is_some() {
            Some(Reaction::Low)
        } else if self.plugged == Some(false) && last.plugged == Some(true) {
            Some(Reaction::Unplugged)
        } else if self.plugged.is_some() && last.plugged.is_some() && self.saver != last.saver {
            Some(if self.saver { Reaction::SaverOn } else { Reaction::SaverOff })
        } else if self.online != last.online {
            Some(match (self.online, self.wireless, last.wireless) {
                (true, true, _) => Reaction::WifiOnline,
                (true, false, _) => Reaction::Online,
                (false, false, true) => Reaction::WifiLost,
                _ => Reaction::Offline,
            })
        } else if self.online && self.wireless != last.wireless {
            Some(if self.wireless { Reaction::WifiOnline } else { Reaction::Online })
        } else if self.mic && !last.mic {
            Some(Reaction::Mic)
        } else if self.screenshot.is_some() && self.screenshot != last.screenshot {
            Some(Reaction::Photo)
        } else if self.rain && !last.rain {
            Some(Reaction::Rain)
        } else if self.playing == Some(false) && last.playing == Some(true) {
            Some(Reaction::Paused)
        } else if self.late && !last.late {
            Some(Reaction::Late)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Reactions {
    last: Option<Signals>,
    active: Option<(Reaction, Instant)>,
    muted: bool,
    pending: Option<Reaction>,
    // Avoid celebrating the initial network discovery as a reconnect.
    disconnected: bool,
}

impl Reactions {
    pub(super) fn queue(&mut self, cue: Reaction) {
        if self.pending.is_none_or(|other| cue.priority() >= other.priority()) {
            self.pending = Some(cue);
        }
    }

    pub(super) fn interrupt(&mut self) {
        self.active = None;
        self.pending = None;
    }

    pub(super) fn speech_cue(&self) -> Option<(Reaction, Instant)> {
        self.active.filter(|_| !self.muted)
    }

    pub(super) fn current(&self, now: Instant) -> Option<Reaction> {
        self.active.filter(|(_, until)| now < *until).map(|(cue, _)| cue)
    }

    fn update(&mut self, signals: Signals, available: bool, now: Instant) {
        let pending = self.pending.take();
        // Seed passive readings silently. An explicit welcome or pet can arrive
        // in the first refresh after resume.
        let last = self.last.replace(signals).unwrap_or(signals);
        let mut cue = signals.change(last);
        if matches!(cue, Some(Reaction::Online | Reaction::WifiOnline)) && !last.online && !self.disconnected {
            cue = None;
        }
        if signals.online != last.online {
            self.disconnected = !signals.online;
        }
        if let Some(extra) = pending {
            if cue.is_none_or(|c| extra.priority() > c.priority()) {
                cue = Some(extra);
            }
        }
        if !available {
            self.active = None;
            return;
        }
        if self.current(now).is_some_and(|r| r.power() && signals.plugged.is_none())
            || matches!(self.current(now), Some(Reaction::Full) if !signals.full)
            || matches!(self.current(now), Some(Reaction::Mic) if !signals.mic)
            || matches!(self.current(now), Some(Reaction::Paused) if signals.playing != Some(false))
            || matches!(self.current(now), Some(Reaction::Low) if !signals.low)
        {
            self.active = None;
        }
        if let Some(cue) = cue {
            // Windows may send the automatic saver change after unplugging.
            // Keep the original message and its deadline. A real reversal still wins.
            if let Some(current) = self.current(now) {
                if current.priority() > cue.priority() || (current.power() && cue.saver() && !current.saver()) {
                    return;
                }
                // A Bluetooth headset may also switch the default output.
                if current.device() && cue.device() && current.bluetooth() != cue.bluetooth()
                    && current.connecting() == cue.connecting() {
                    return;
                }
            }
            // A burst of captures or rapid app switches should not restart the same animation.
            if self.current(now) != Some(cue) {
                self.muted = false;
                self.active = Some((cue, now + super::speech::LIFETIME));
            }
        }
    }
}

pub fn observe(st: &mut State, visible: bool) {
    observe_at(st, visible, Instant::now());
}

pub(crate) fn observe_at(st: &mut State, visible: bool, now: Instant) {
    if !st.cfg.companion.enabled || st.cfg.bar.edge.upright() || st.companion.sleeping {
        st.companion.reactions = Reactions::default();
        st.companion.activity = Default::default();
        return;
    }
    let signals = Signals::read(st);
    let reactions = &st.companion.reactions;
    if reactions.pending.is_none() && reactions.last == Some(signals) && reactions.current(now).is_none() {
        return;
    }
    let show = visible && available(st);
    st.companion.reactions.update(signals, show, now);
    if let Some(cue) = st.companion.reactions.current(now) {
        if !cue.speaks(&st.cfg.companion) {
            st.companion.reactions.muted = true;
        }
    }
}

pub(super) fn available(st: &State) -> bool {
    st.cfg.companion.enabled && !st.companion.sleeping && !st.cfg.bar.edge.upright()
        && !super::hidden_by_situation(st)
        && st.toast.is_none()
        && st.companion.delivery.is_none()
        && st.companion.dance_t <= 0.0
        && !matches!(detect_situation(st), Situation::Focus | Situation::Video)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Reaction {
    Low,
    Connected,
    Unplugged,
    Full,
    SaverOn,
    SaverOff,
    Mic,
    Offline,
    Online,
    WifiLost,
    WifiOnline,
    HeadphonesOn,
    HeadphonesOff,
    BluetoothOn,
    BluetoothOff,
    Welcome,
    Pet,
    Water,
    Stretch,
    Rest,
    Photo,
    Rain,
    Late,
    Paused,
    Package,
    Envelope,
    Calendar,
    Trophy,
    Bell,
    Gift,
}

impl Reaction {
    fn bluetooth(self) -> bool {
        matches!(self, Self::BluetoothOn | Self::BluetoothOff)
    }

    fn connecting(self) -> bool {
        matches!(self, Self::HeadphonesOn | Self::BluetoothOn)
    }

    fn device(self) -> bool {
        self.bluetooth() || matches!(self, Self::HeadphonesOn | Self::HeadphonesOff)
    }

    fn priority(self) -> u8 {
        match self {
            _ if self.power() => 4,
            Self::Offline | Self::Online | Self::WifiOnline | Self::WifiLost => 3,
            Self::Mic | Self::HeadphonesOn | Self::HeadphonesOff | Self::BluetoothOn | Self::BluetoothOff => 2,
            Self::Welcome | Self::Pet | Self::Water | Self::Stretch | Self::Rest => 1,
            _ => 0,
        }
    }

    pub(super) fn speaks(self, cfg: &smooth_core::config::CompanionCfg) -> bool {
        use smooth_core::config::SpeechBubbles;
        cfg.bubbles != SpeechBubbles::Off && match self {
            Self::Water | Self::Stretch | Self::Rest => cfg.wellness,
            Self::Pet | Self::Rain | Self::Late | Self::Photo | Self::Paused | Self::Welcome => cfg.bubbles == SpeechBubbles::Playful,
            _ => self.priority() >= 2,
        }
    }

    pub(super) fn power(self) -> bool {
        matches!(self, Self::Low | Self::Connected | Self::Unplugged | Self::Full) || self.saver()
    }

    fn saver(self) -> bool {
        matches!(self, Self::SaverOn | Self::SaverOff)
    }

    pub(super) fn courier(to: &To) -> Self {
        match to {
            To::File(_) => Self::Package,
            To::Event(_) => Self::Calendar,
            To::Timer(true) => Self::Trophy,
            To::Timer(false) => Self::Bell,
            To::Update => Self::Gift,
            To::Sender | To::Flash | To::Thread(_) => Self::Envelope,
        }
    }

    pub(super) fn pose(self) -> WalkPose {
        match self {
            Self::Paused | Self::Water => WalkPose::Chai,
            Self::Late | Self::Rest => WalkPose::Nap,
            _ => WalkPose::Idle,
        }
    }

    pub(super) fn carry(self) -> bool {
        matches!(self, Self::Low | Self::Unplugged | Self::SaverOn | Self::SaverOff | Self::Offline | Self::WifiLost | Self::Photo | Self::Rain
            | Self::Envelope | Self::Calendar | Self::Package | Self::Trophy | Self::Bell | Self::Gift)
    }

    pub(super) fn concerned(self) -> bool {
        matches!(self, Self::Low | Self::Offline | Self::WifiLost | Self::BluetoothOff | Self::HeadphonesOff)
    }

    // The companion's local 100-unit coordinate system keeps props aligned with the hands,
    // including on the top edge, while scaling the UI and when facing the other direction.
    pub(super) fn draw(self, p: &mut Painter, clock: f32, accent: Color) {
        let ink = rgb(0x26344b);
        let paper = rgb(0xfffcf0);
        let gold = rgb(0xffc34a);
        let red = rgb(0xf05161);
        let green = rgb(0x33cc92);
        let y = 59.0 + (clock * 5.0).sin() * 1.6;
        match self {
            Self::Paused | Self::Late | Self::Pet | Self::Welcome | Self::Water | Self::Stretch | Self::Rest => {}
            Self::HeadphonesOff | Self::BluetoothOff => {
                p.circle(83.0, y - 27.0, 10.0, ink);
                p.line(78.0, y - 27.0, 88.0, y - 27.0, 3.0, paper);
            }
            Self::Mic | Self::HeadphonesOn => {
                p.quad((22.0, 39.0), (22.0, -17.0), (77.0, 12.0), 5.0, ink);
                p.quad((77.0, 12.0), (80.0, 15.0), (80.0, 39.0), 5.0, ink);
                for x in [16.0, 74.0] {
                    p.fill(rect(x, 27.0, 13.0, 23.0), 6.0, ink);
                    p.fill(rect(x + 3.0, 30.0, 7.0, 16.0), 3.5, accent);
                }
                if self == Self::HeadphonesOn { return; }
                p.quad((80.0, 43.0), (79.0, 55.0), (61.0, 52.0), 2.7, ink);
                p.circle(61.0, 52.0, 4.0, red);
            }
            Self::Rain => {
                p.line(81.0, 15.0, 81.0, 61.0, 3.0, ink);
                p.quad((81.0, 60.0), (81.0, 70.0), (74.0, 62.0), 3.0, ink);
                p.ellipse(80.0, 16.0, 23.0, 12.0, rgb(0x528cf7));
                p.ellipse(80.0, 16.0, 10.0, 12.0, rgb(0x85d7ff));
                p.circle(80.0, 4.0, 2.5, ink);
                for (i, x) in [86.0, 94.0, 101.0].into_iter().enumerate() {
                    let top = 29.0 + (clock * 2.0 + i as f32 * 0.3).fract() * 19.0;
                    p.line(x, top, x - 1.0, top + 4.0, 2.3, rgb(0x6ecfff));
                }
            }
            Self::Low => {
                p.quad((71.0, y + 6.0), (77.0, y + 26.0), (93.0, y + 11.0), 3.4, ink);
                p.fill(rect(58.0, y - 10.0, 28.0, 18.0), 4.0, paper);
                p.stroke(rect(58.0, y - 10.0, 28.0, 18.0), 4.0, 2.0, ink);
                p.fill(rect(61.0, y - 7.0, 6.0, 12.0), 1.5, red);
                p.fill(rect(87.0, y - 5.0, 4.0, 8.0), 1.0, ink);
                p.fill(rect(88.0, y + 6.0, 10.0, 8.0), 2.0, ink);
                for x in [90.0, 96.0] { p.line(x, y + 6.0, x, y + 2.0, 2.0, paper); }
            }
            Self::Unplugged | Self::SaverOn | Self::SaverOff => {
                p.fill(rect(60.0, y - 10.0, 28.0, 18.0), 4.0, paper);
                p.stroke(rect(60.0, y - 10.0, 28.0, 18.0), 4.0, 2.0, ink);
                p.fill(rect(89.0, y - 5.0, 4.0, 8.0), 1.0, ink);
                p.line(75.0, y - 6.0, 71.0, y, 2.6, ink);
                p.line(71.0, y, 77.0, y, 2.6, ink);
                p.line(77.0, y, 73.0, y + 5.0, 2.6, ink);
            }
            Self::Connected | Self::Full | Self::Online | Self::WifiOnline | Self::BluetoothOn => {
                p.circle(83.0, y - 27.0, 12.0, ink);
                p.circle(83.0, y - 27.0, 10.4, green);
                p.line(77.5, y - 27.0, 81.0, y - 23.0, 3.0, paper);
                p.line(81.0, y - 23.0, 89.0, y - 31.0, 3.0, paper);
            }
            Self::Offline | Self::WifiLost => {
                p.circle(77.0, y, 15.5, ink);
                for n in [6.0, 10.5] {
                    p.quad((77.0 - n, y + 3.0 - n), (77.0, y - 1.6 * n), (77.0 + n, y + 3.0 - n), 2.4, paper);
                }
                p.circle(77.0, y + 5.0, 2.6, paper);
                p.line(67.0, y - 10.0, 87.0, y + 10.0, 3.4, red);
            }
            Self::Photo | Self::Calendar | Self::Envelope => {
                let card = rect(61.0, y - 12.0, 31.0, 23.0);
                p.fill(card, 3.0, paper);
                p.stroke(card, 3.0, 1.8, ink);
                if self == Self::Photo {
                    p.fill(card.inset(3.0, 3.0), 1.0, rgb(0x57aaf7));
                    p.circle(81.0, y - 5.0, 3.0, gold);
                    p.line(66.0, y + 6.0, 72.0, y, 4.0, green);
                    p.line(72.0, y, 81.0, y + 6.0, 4.0, green);
                } else if self == Self::Calendar {
                    p.fill(rect(62.0, y - 11.0, 29.0, 7.0), 2.0, red);
                    for x in [68.0, 76.0, 84.0] { p.circle(x, y + 2.0, 2.0, ink); }
                } else {
                    p.line(62.0, y - 9.0, 76.5, y + 2.0, 2.2, ink);
                    p.line(76.5, y + 2.0, 91.0, y - 9.0, 2.2, ink);
                    p.circle(76.5, y + 2.0, 3.0, red);
                }
            }
            Self::Trophy => {
                p.ellipse_stroke(76.0, y - 5.0, 14.0, 8.0, 3.0, gold);
                p.fill(rect(66.0, y - 14.0, 20.0, 20.0), 7.0, gold);
                p.fill(rect(65.0, y - 15.0, 22.0, 4.0), 1.0, paper);
                p.fill(rect(73.0, y + 4.0, 6.0, 7.0), 1.0, gold);
                p.fill(rect(67.0, y + 10.0, 18.0, 5.0), 2.0, ink);
            }
            Self::Bell => {
                p.circle(76.0, y + 9.0, 4.0, ink);
                p.circle(76.0, y - 12.0, 3.0, ink);
                p.fill(rect(66.0, y - 11.0, 20.0, 21.0), 9.0, gold);
                p.fill(rect(62.0, y + 4.0, 28.0, 5.0), 2.5, rgb(0xe98c20));
            }
            Self::Package | Self::Gift => {
                let box_color = if self == Self::Gift { red } else { rgb(0xe7a357) };
                let ribbon = if self == Self::Gift { gold } else { paper };
                let parcel = rect(61.0, y - 11.0, 30.0, 24.0);
                p.fill(parcel, 3.0, box_color);
                p.stroke(parcel, 3.0, 2.0, ink);
                p.line(62.0, y - 4.0, 90.0, y - 4.0, 2.0, ink);
                p.fill(rect(73.0, y - 10.0, 6.0, 22.0), 1.0, ribbon);
                if self == Self::Gift {
                    for x in [71.0, 81.0] { p.ellipse_stroke(x, y - 15.0, 5.0, 4.0, 2.4, gold); }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::SpeechBubbles;
    use smooth_platform::power::Battery;
    use std::time::Duration;

    fn sample(percent: u8, plugged: bool) -> Battery {
        Battery { percent, plugged, source_known: true, charge_mw: None, charging: plugged && percent < 100, saver: false, minutes: None }
    }

    fn power_state(b: Battery, now: Instant) -> State {
        let mut st = crate::ui::tests::state();
        st.cfg.companion.enabled = true;
        st.battery = Some(b);
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.speech_cue(), None);
        st
    }

    #[test]
    fn plug_reversals_replace_the_message_but_percent_updates_do_not_extend_it() {
        let now = Instant::now();
        let mut st = power_state(sample(42, false), now);
        for (ms, plugged, cue) in [(0, true, Reaction::Connected), (50, false, Reaction::Unplugged), (100, true, Reaction::Connected)] {
            st.battery = Some(sample(42, plugged));
            let at = now + Duration::from_millis(ms);
            observe_at(&mut st, true, at);
            assert_eq!(st.companion.reactions.current(at), Some(cue));
        }
        st.battery = Some(Battery { charging: false, ..sample(43, true) });
        observe_at(&mut st, true, now + Duration::from_secs(2));
        assert_eq!(st.companion.reactions.current(now + Duration::from_millis(2599)), Some(Reaction::Connected));
        assert_eq!(st.companion.reactions.current(now + Duration::from_millis(2600)), None);
    }

    #[test]
    fn unknown_or_missing_power_and_wake_reseed_silently() {
        let now = Instant::now();
        for gap in [None, Some(Battery { source_known: false, saver: true, ..sample(10, false) })] {
            let mut st = power_state(sample(99, false), now);
            st.battery = Some(sample(99, true));
            observe_at(&mut st, true, now);
            assert_eq!(st.companion.reactions.current(now), Some(Reaction::Connected));
            st.battery = gap;
            observe_at(&mut st, true, now);
            assert_eq!(st.companion.reactions.current(now), None);
            st.battery = Some(sample(10, false));
            observe_at(&mut st, true, now);
            assert_eq!(st.companion.reactions.current(now), None);
            st.companion.reset_reactions();
            st.battery = Some(sample(100, true));
            observe_at(&mut st, true, now);
            assert_eq!(st.companion.reactions.current(now), None);
        }
    }

    #[test]
    fn full_and_low_take_priority_and_saver_changes_do_not_interrupt() {
        let now = Instant::now();
        let mut st = power_state(sample(99, true), now);
        st.battery = Some(sample(100, true));
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.current(now), Some(Reaction::Full));
        let later = now + Duration::from_secs(3);
        observe_at(&mut st, true, later);
        assert_eq!(st.companion.reactions.current(later), None);
        st.battery = Some(sample(15, false));
        observe_at(&mut st, true, later);
        assert_eq!(st.companion.reactions.current(later), Some(Reaction::Low));
        st.battery.as_mut().unwrap().saver = true;
        observe_at(&mut st, true, later);
        assert_eq!(st.companion.reactions.current(later), Some(Reaction::Low));
        st.battery = Some(sample(100, true));
        observe_at(&mut st, true, later);
        assert_eq!(st.companion.reactions.current(later), Some(Reaction::Full));
    }

    #[test]
    fn saver_switches_once_each_way_and_off_keeps_the_gesture_silent() {
        let now = Instant::now();
        let mut st = power_state(sample(35, false), now);
        for (saver, cue) in [(true, Reaction::SaverOn), (false, Reaction::SaverOff)] {
            st.battery.as_mut().unwrap().saver = saver;
            observe_at(&mut st, true, now);
            assert_eq!(st.companion.reactions.speech_cue().unwrap().0, cue);
        }
        st.cfg.companion.bubbles = SpeechBubbles::Off;
        st.battery = Some(sample(35, true));
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.current(now), Some(Reaction::Connected));
        assert_eq!(st.companion.bubble_end(), None);
        st.cfg.companion.bubbles = SpeechBubbles::Playful;
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.speech_cue(), None);
    }

    #[test]
    fn courier_preempts_power_and_quiet_transitions_are_consumed() {
        use super::super::{DeliverPhase, DeliveryState};
        let now = Instant::now();
        let mut st = power_state(sample(55, false), now);
        st.battery = Some(sample(55, true));
        observe_at(&mut st, true, now);
        assert!(st.companion.reactions.speech_cue().is_some());
        st.companion.delivery = Some(DeliveryState {
            toast_key: 1, mode: smooth_core::config::NotifDelivery::PushRight, phase: DeliverPhase::Rush, t: 0.0,
        });
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.speech_cue(), None);
        st.companion.delivery = None;
        st.cfg.alerts.do_not_disturb = true;
        st.battery = Some(sample(55, false));
        observe_at(&mut st, true, now);
        st.cfg.alerts.do_not_disturb = false;
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.current(now), None);
        st.companion.set_sleeping(true);
        st.battery = Some(sample(55, true));
        observe_at(&mut st, true, now);
        st.companion.set_sleeping(false);
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.current(now), None);
    }

    #[test]
    fn only_changes_trigger_a_cue_and_repeated_events_do_not_extend_it() {
        let mut reactions = Reactions::default();
        let now = Instant::now();
        let base = Signals { plugged: Some(false), ..Default::default() };
        reactions.update(base, true, now);
        assert_eq!(reactions.current(now), None);
        let low = Signals { low: true, ..base };
        reactions.update(low, true, now);
        assert_eq!(reactions.current(now), Some(Reaction::Low));
        reactions.update(low, true, now + Duration::from_secs(2));
        assert_eq!(reactions.current(now + Duration::from_secs(3)), None);
        reactions.update(Signals { plugged: Some(true), ..base }, true, now + Duration::from_secs(4));
        assert_eq!(reactions.current(now + Duration::from_secs(4)), Some(Reaction::Connected));
    }

    #[test]
    fn wifi_ignores_discovery_and_signal_strength_and_recovers_without_a_battery() {
        let now = Instant::now();
        let mut st = crate::ui::tests::state();
        st.battery = None;
        observe_at(&mut st, true, now);
        st.net.online = true;
        st.net.wireless = true;
        observe_at(&mut st, true, now);
        st.net.bars = 2;
        observe_at(&mut st, true, now);
        assert!(st.companion.bubble_end().is_none());
        st.net.online = false;
        st.net.wireless = false;
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.current(now), Some(Reaction::WifiLost));
        st.net.online = true;
        st.net.wireless = true;
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.current(now), Some(Reaction::WifiOnline));
        st.net.wireless = false;
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.current(now), Some(Reaction::Online));
        st.net.online = false;
        observe_at(&mut st, false, now);
        observe_at(&mut st, true, now);
        assert_eq!(st.companion.reactions.current(now), None);
    }

    #[test]
    fn headset_reversal_beats_duplicate_suppression() {
        let mut r = Reactions::default();
        let now = Instant::now();
        for (cue, expected) in [
            (Reaction::BluetoothOn, Reaction::BluetoothOn),
            (Reaction::HeadphonesOn, Reaction::BluetoothOn),
            (Reaction::HeadphonesOff, Reaction::HeadphonesOff),
            (Reaction::BluetoothOff, Reaction::HeadphonesOff),
            (Reaction::BluetoothOn, Reaction::BluetoothOn),
        ] {
            r.queue(cue);
            r.update(Signals::default(), true, now);
            assert_eq!(r.current(now), Some(expected));
        }
    }

    #[test]
    fn network_startup_is_quiet_and_reconnection_is_real() {
        let mut reactions = Reactions::default();
        let now = Instant::now();
        let off = Signals::default();
        let on = Signals { online: true, ..off };
        reactions.update(off, true, now);
        reactions.update(on, true, now);
        assert_eq!(reactions.current(now), None);
        reactions.update(off, true, now);
        assert_eq!(reactions.current(now), Some(Reaction::Offline));
        reactions.update(on, true, now);
        assert_eq!(reactions.current(now), Some(Reaction::Online));
    }

    #[test]
    fn muted_events_are_consumed_without_replaying_when_visible() {
        let mut st = crate::ui::tests::state();
        st.cfg.companion.enabled = true;
        observe(&mut st, true);
        st.cfg.alerts.do_not_disturb = true;
        st.in_use.microphone.push("app".into());
        observe(&mut st, true);
        st.cfg.alerts.do_not_disturb = false;
        observe(&mut st, true);
        assert_eq!(st.companion.reactions.current(Instant::now()), None);
        st.in_use.microphone.clear();
        observe(&mut st, true);
        st.in_use.microphone.push("app".into());
        observe(&mut st, true);
        assert_eq!(st.companion.reactions.current(Instant::now()), Some(Reaction::Mic));
        observe(&mut st, false);
        assert_eq!(st.companion.reactions.current(Instant::now()), None);
    }

    #[test]
    fn pause_rain_and_capture_are_discrete_events() {
        let base = Signals { playing: Some(true), ..Default::default() };
        let mut reactions = Reactions::default();
        let now = Instant::now();
        reactions.update(base, true, now);
        reactions.update(Signals { playing: Some(false), ..base }, true, now);
        assert_eq!(reactions.current(now), Some(Reaction::Paused));
        reactions.update(base, true, now);
        assert_eq!(reactions.current(now), None);
        let rain = Signals { rain: true, ..base };
        assert_eq!(rain.change(base), Some(Reaction::Rain));
        assert_eq!(rain.change(rain), None);
        let shot = Signals { screenshot: Some(42), ..rain };
        assert_eq!(shot.change(rain), Some(Reaction::Photo));
        assert_eq!(shot.change(shot), None);
        assert_eq!(Signals { late: true, ..base }.change(base), Some(Reaction::Late));
    }

    #[test]
    fn courier_props_reflect_the_action() {
        assert_eq!(Reaction::courier(&To::Timer(true)), Reaction::Trophy);
        assert_eq!(Reaction::courier(&To::Timer(false)), Reaction::Bell);
        assert_eq!(Reaction::courier(&To::Event(None)), Reaction::Calendar);
        assert_eq!(Reaction::courier(&To::File("clip.mov".into())), Reaction::Package);
        assert_eq!(Reaction::courier(&To::Sender), Reaction::Envelope);
        assert_eq!(Reaction::courier(&To::Update), Reaction::Gift);
    }
}
