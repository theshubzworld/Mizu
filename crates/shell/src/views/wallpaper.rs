//! Code-driven Smart Living Wallpapers rendered natively on Direct2D.
//! Procedural worlds adapt to every Smooth theme, playing album art, time of day, live 5-band music
//! audio, live weather (rain/snow/sunbeams), and subtle 3D mouse parallax.
use crate::state::State;
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::{LivingWall, WallColorMode, WallMusicMode};
use smooth_core::date::minutes;
use smooth_core::feeds::Sky;
use smooth_core::themes::ThemePreset;
use smooth_core::{rect, Rect};
use std::f32::consts::{PI, TAU};

/// Live animation state for the procedural wallpaper engine.
#[derive(Clone, Debug)]
pub struct WallRuntime {
    /// Continuous animation clock (seconds, scaled by `wall_speed`).
    pub clock: f32,
    /// Smoothed 5-band audio spectrum (`0.0..=1.0`).
    pub bands: [f32; 5],
    /// Smoothed overall bass/beat energy (`0.0..=1.0`).
    pub energy: f32,
    /// Smoothed normalized cursor position `(-1.0..=1.0, -1.0..=1.0)` for subtle 3D parallax.
    pub mouse: (f32, f32),
    /// Target normalized cursor position.
    pub mouse_target: (f32, f32),
}

impl Default for WallRuntime {
    fn default() -> Self {
        Self { clock: 12.0, bands: [0.0; 5], energy: 0.0, mouse: (0.0, 0.0), mouse_target: (0.0, 0.0) }
    }
}

impl WallRuntime {
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f32, speed: f32, music_mode: WallMusicMode, parallax: bool, focus: bool, playing: bool, levels: [f32; 5]) {
        let dt = dt.clamp(0.001, 0.08);
        let speed = speed.clamp(0.0, 1.0);
        let focus_damp = if focus { 0.35 } else { 1.0 };
        self.clock += dt * (0.18 + speed * 1.45) * focus_damp;

        let music_gain = match music_mode {
            WallMusicMode::Off => 0.0,
            WallMusicMode::Subtle => 0.55,
            WallMusicMode::Vivid => 1.15,
        };
        let react = playing && music_gain > 0.0;
        let mut sum = 0.0f32;
        for (band, level) in self.bands.iter_mut().zip(levels) {
            let target = if react { (level * 1.65 * music_gain).clamp(0.0, 1.0) } else { 0.0 };
            *band += (target - *band) * (dt * 11.0).min(1.0);
            sum += *band;
        }
        let target_energy = (sum / 5.0).clamp(0.0, 1.0);
        self.energy += (target_energy - self.energy) * (dt * 9.0).min(1.0);

        let mt = if parallax { self.mouse_target } else { (0.0, 0.0) };
        self.mouse.0 += (mt.0 - self.mouse.0) * (dt * 5.0).min(1.0);
        self.mouse.1 += (mt.1 - self.mouse.1) * (dt * 5.0).min(1.0);
    }
}

/// Step `st.wall_rt` cleanly without double-borrowing `st`.
pub fn step_state(st: &mut State, dt: f32) {
    let focus = st.cfg.alerts.do_not_disturb || st.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none());
    let playing = st.track.as_ref().is_some_and(|t| t.playing);
    let cfg = &st.cfg.desktop;
    if cfg.wall_intensity <= 0.0 || cfg.wall_speed <= 0.01 {
        return;
    }
    let tempo = ThemePreset::current(&st.cfg).map_or(1.0, |theme| 1.0 + theme.motion().0 as f32 * 0.01);
    // Scale the clock increment, never its absolute phase, when moving a slider.
    let before = st.wall_rt.clock;
    st.wall_rt.step(dt, cfg.wall_speed, cfg.wall_music, cfg.wall_parallax, focus, playing, st.levels);
    st.wall_rt.clock = before + (st.wall_rt.clock - before) * tempo * cfg.wall_intensity;
}

/// Resolved concrete wallpaper kind (`Auto` maps to the active theme's curated world).
pub fn resolve_kind(st: &State) -> Option<LivingWall> {
    match st.cfg.desktop.wall_kind {
        LivingWall::Off => None,
        LivingWall::Auto => {
            let matched = ThemePreset::ALL.iter().copied().find(|p| p.matches(&st.cfg));
            let kind = matched.map(|p| p.default_wall()).unwrap_or_else(|| if st.pal.dark { LivingWall::Aurora } else { LivingWall::Caustics });
            Some(kind)
        }
        other => Some(other),
    }
}

/// Harmonized 5-color atmospheric palette driving any procedural world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallPalette {
    pub bg_top: Color,
    pub bg_bot: Color,
    pub primary: Color,
    pub secondary: Color,
    pub glow: Color,
    pub dark: bool,
}

pub(super) fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: a.a + (b.a - a.a) * t }
}

fn shift_hue(c: Color, deg: f32, sat_mult: f32, lit_delta: f32) -> Color {
    let (h, s, l) = c.hsl();
    Color::from_hsl((h + deg).rem_euclid(360.0), (s * sat_mult).clamp(0.08, 0.95), (l + lit_delta).clamp(0.06, 0.94))
}

/// Compute a harmonious, theme- and context-aware wallpaper palette.
fn resolve_palette(st: &State, kind: LivingWall) -> WallPalette {
    let mut pal = theme_palette(st);
    if kind == LivingWall::BlackHole {
        // Keep the sky dark with light presets and daylight colors. The disk
        // and nebula still pick up the dynamic primary and secondary hues.
        pal.bg_top = rgb(0x03040c);
        pal.bg_bot = rgb(0x090919);
        pal.dark = true;
    }
    pal
}

fn theme_palette(st: &State) -> WallPalette {
    let dark = st.pal.dark;
    let base_accent = match st.cfg.desktop.wall_color {
        WallColorMode::Album => st.cover.as_ref().and_then(|c| c.2).unwrap_or(st.pal.accent),
        _ => st.pal.accent,
    };

    if st.cfg.desktop.wall_color == WallColorMode::TimeOfDay {
        let hour = (minutes(st.now) as f32 / 60.0).rem_euclid(24.0);
        return time_of_day_palette(hour, base_accent);
    }

    let (sw_a, sw_b) = st.cfg.look.gradient.swatch(base_accent);
    let primary = mix(base_accent, sw_a, 0.45);
    let secondary = mix(shift_hue(base_accent, 42.0, 0.95, 0.0), sw_b, 0.55);

    if dark {
        let bg_top = mix(rgb(0x070a14), shift_hue(primary, -14.0, 0.65, -0.34), 0.42);
        let bg_bot = mix(rgb(0x0f1526), shift_hue(secondary, 12.0, 0.55, -0.28), 0.48);
        let glow = shift_hue(primary, 18.0, 1.05, 0.16);
        WallPalette { bg_top, bg_bot, primary, secondary, glow, dark: true }
    } else {
        let bg_top = mix(rgb(0xf4f8ff), shift_hue(primary, -10.0, 0.52, 0.30), 0.36);
        let bg_bot = mix(rgb(0xfdf5f0), shift_hue(secondary, 10.0, 0.50, 0.28), 0.38);
        let glow = shift_hue(primary, -12.0, 0.95, 0.04);
        WallPalette { bg_top, bg_bot, primary, secondary, glow, dark: false }
    }
}

fn time_of_day_palette(hour: f32, accent: Color) -> WallPalette {
    // 0..5 Midnight, 5..8 Dawn, 8..16 Day, 16..19.5 Sunset, 19.5..24 Night
    if (5.0..8.5).contains(&hour) {
        let t = (hour - 5.0) / 3.5;
        WallPalette {
            bg_top: mix(rgb(0x1f2544), rgb(0x9bc5f0), t),
            bg_bot: mix(rgb(0x6b3b5b), rgb(0xfde2c6), t),
            primary: rgb(0xfb923c),
            secondary: rgb(0xf472b6),
            glow: rgb(0xfef08a),
            dark: t < 0.45,
        }
    } else if (8.5..16.5).contains(&hour) {
        WallPalette { bg_top: rgb(0xcde8ff), bg_bot: rgb(0xeef9f2), primary: mix(rgb(0x38bdf8), accent, 0.35), secondary: rgb(0x34d399), glow: rgb(0xfef3c7), dark: false }
    } else if (16.5..20.0).contains(&hour) {
        let t = (hour - 16.5) / 3.5;
        WallPalette {
            bg_top: mix(rgb(0x52457a), rgb(0x14172b), t),
            bg_bot: mix(rgb(0xf59e6c), rgb(0x362244), t),
            primary: rgb(0xfb7185),
            secondary: rgb(0xf59e0b),
            glow: rgb(0xfde68a),
            dark: t > 0.38,
        }
    } else {
        WallPalette { bg_top: rgb(0x070b18), bg_bot: rgb(0x131d36), primary: mix(rgb(0x6366f1), accent, 0.40), secondary: rgb(0x2dd4bf), glow: rgb(0xbae6fd), dark: true }
    }
}

/// Perceived luminance of the active Smart Wallpaper so glass cards stay contrast-safe.
pub fn estimated_luma(st: &State) -> f32 {
    let p = resolve_palette(st, resolve_kind(st).unwrap_or(LivingWall::Off));
    let mid = mix(p.bg_top, p.bg_bot, 0.5);
    (0.2126 * mid.r + 0.7152 * mid.g + 0.0722 * mid.b).clamp(0.0, 1.0)
}

/// Deterministic pseudo-random `0.0..=1.0` from integer seed.
pub(super) fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9e37_79b9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    ((x & 0x00ff_ffff) as f32) / 16_777_215.0
}

pub(super) struct DrawCtx {
    pub t: f32,
    pub density: f32,
    pub energy: f32,
    pub bands: [f32; 5],
    pub mouse: (f32, f32),
    pub pal: WallPalette,
    pub sky: Option<(Sky, bool)>,
    pub preview: bool,
}

/// A new world or palette starts a transition. Audio, time in the animation
/// and pointer movement only repaint the current layer.
#[derive(Clone, Copy, PartialEq)]
pub struct Scene(LivingWall, WallPalette, Option<ThemePreset>);

impl Scene {
    pub fn depth(self, st: &State) -> f32 {
        let cfg = &st.cfg.desktop;
        if !cfg.wall_parallax {
            return 0.0;
        }
        cfg.parallax_depth * self.2.map_or(1.0, |theme| theme.motion().2)
    }
}

pub fn scene(st: &State) -> Option<Scene> {
    let kind = resolve_kind(st)?;
    Some(Scene(kind, resolve_palette(st, kind), ThemePreset::current(&st.cfg)))
}

pub fn draw_live(p: &mut Painter, st: &State, area: Rect) {
    if let Some(scene) = scene(st) {
        draw_scene(p, st, area, scene);
    }
}

pub fn draw_scene(p: &mut Painter, st: &State, area: Rect, scene: Scene) {
    let Scene(kind, pal, theme) = scene;
    let intensity = if st.reduced_motion() || st.cfg.desktop.wall_speed <= 0.01 { 0.0 } else { st.cfg.desktop.wall_intensity };
    let depth = if intensity > 0.0 { scene.depth(st) } else { 0.0 };
    let d = DrawCtx {
        t: st.wall_rt.clock,
        density: st.cfg.desktop.wall_density.clamp(0.2, 1.0),
        energy: st.wall_rt.energy * intensity,
        bands: st.wall_rt.bands.map(|v| v * intensity),
        mouse: (st.wall_rt.mouse.0 * depth, st.wall_rt.mouse.1 * depth),
        pal,
        sky: st.cfg.desktop.wall_weather.then(|| st.weather.as_ref().map(|w| (w.sky, w.day))).flatten(),
        preview: false,
    };
    draw_world(p, kind, area, &d);
    if st.cfg.desktop.wall_kind == LivingWall::Auto {
        if let Some(theme) = theme {
            draw_accents(p, area, &d, theme);
        }
    }
}

/// Small details distinguish presets sharing a world. Explicit wallpaper
/// choices always retain their own artwork.
fn draw_accents(p: &Painter, a: Rect, d: &DrawCtx, theme: ThemePreset) {
    let t = d.t;
    let unit = a.h / 720.0;
    match theme {
        ThemePreset::HoneycombSun => {
            let r = 18.0 * unit;
            for i in 0..12 {
                let col = i % 4;
                let x = a.x + a.w * 0.74 + (col as f32 - 1.5) * r * 1.5;
                let y = a.y + a.h * 0.23 + (i as f32 / 4.0).floor() * r * 1.732 + (col % 2) as f32 * r * 0.866;
                let pulse = (t * 1.35 - i as f32 * 0.48).cos().max(0.0).powi(4);
                let point = |j: f32| (x + r * (j * TAU / 6.0).cos(), y + r * (j * TAU / 6.0).sin());
                let color = rgb(0xffdf86);
                p.radial_glow(x, y, r, r, color.alpha(0.26 * pulse));
                for j in 0..6 {
                    let (x0, y0) = point(j as f32);
                    let (x1, y1) = point(j as f32 + 1.0);
                    p.line(x0, y0, x1, y1, unit, color.alpha(0.08 + 0.26 * pulse));
                }
            }
        }
        ThemePreset::PetalCanopy => {
            for i in 0..20 {
                let layer = 0.5 + hash(i * 7 + 3);
                let phase = t * layer + i as f32;
                let x = a.x + a.w * (hash(i * 9 + 1) + phase.sin() * 0.026 + d.mouse.0 * 0.035 * layer);
                let y = a.y + a.h * ((hash(i * 13 + 8) + phase * 0.045).rem_euclid(1.12) - 0.06);
                let r = 4.0 * unit * layer;
                p.ellipse(x, y, r, r * (0.15 + 0.48 * phase.cos().abs()), rgb(0xffc5d6).alpha(0.52));
            }
        }
        ThemePreset::SakuraDew | ThemePreset::DewdropMoss => {
            for i in 0..3 {
                let q = (t * 0.28 + i as f32 / 3.0).fract();
                let r = q * 75.0 * unit;
                p.ellipse_stroke(a.x + a.w * (0.32 + i as f32 * 0.19), a.y + a.h * (0.86 - 0.04 * i as f32), r, r * 0.22, unit, Color::WHITE.alpha(0.23 * (PI * q).sin()));
            }
        }
        _ => {}
    }
}

/// Paint a crisp miniature preview card for Settings → Appearance → Smart wallpapers.
pub fn draw_preview(p: &mut Painter, kind: LivingWall, st: &State, area: Rect) {
    let resolved = match kind {
        LivingWall::Off => {
            p.fill_gradient(area, 9.0, &[(0.0, rgb(0x283042)), (1.0, rgb(0x161b26))], true);
            p.line(area.x + 12.0, area.bottom() - 10.0, area.right() - 12.0, area.y + 10.0, 1.6, Color::WHITE.alpha(0.35));
            return;
        }
        LivingWall::Auto => resolve_kind(st).unwrap_or(LivingWall::Aurora),
        other => other,
    };
    let pal = preview_palette(resolved, &st.pal);
    let d = DrawCtx { t: 9.4, density: 0.70, energy: 0.35, bands: [0.35, 0.55, 0.42, 0.30, 0.25], mouse: (0.0, 0.0), pal, sky: None, preview: true };
    p.clip(area);
    draw_world(p, resolved, area, &d);
    p.unclip();
}

/// Paint a pill-rounded capsule thumbnail for the bar's `Themes & wallpapers` island.
/// Mirrors Smooth's active Smart Living Wallpaper or active Smooth Theme swatch with zero corner bleed.
pub fn draw_pill_thumb(p: &mut Painter, st: &State, area: Rect) {
    let rad = area.h / 2.0;
    let x0 = area.x + rad * 0.65;
    let x1 = area.right() - rad * 0.65;
    let cy = area.cy();
    if let Some(kind) = resolve_kind(st) {
        let pal = resolve_palette(st, kind);
        p.fill_gradient(area, rad, &[(0.0, pal.bg_top), (1.0, pal.bg_bot)], true);
        // Inner soft radial glows kept strictly inside the capsule so nothing clips outside rounded corners.
        p.radial_glow(x0 + (x1 - x0) * 0.24, cy - area.h * 0.08, area.h * 0.56, area.h * 0.44, pal.primary.alpha(0.55));
        p.radial_glow(x0 + (x1 - x0) * 0.78, cy + area.h * 0.10, area.h * 0.54, area.h * 0.44, pal.secondary.alpha(0.50));
        match kind {
            LivingWall::Aurora => {
                p.quad((x0, cy + 4.0), (area.cx(), cy - 6.0), (x1, cy + 2.0), 2.2, pal.glow.alpha(0.78));
                p.quad((x0 + 4.0, cy + 7.0), (area.cx() + 3.0, cy - 1.0), (x1 - 2.0, cy + 5.0), 1.4, pal.secondary.alpha(0.65));
            }
            LivingWall::Meadow => {
                p.quad((x0, cy + 7.0), (area.cx(), cy + 1.0), (x1, cy + 6.0), 3.0, pal.primary.alpha(0.70));
                for (ux, uy, r) in [(0.22, -0.18, 2.0), (0.54, -0.04, 2.3), (0.80, -0.20, 1.7)] {
                    let gx = x0 + (x1 - x0) * ux;
                    let gy = cy + area.h * uy;
                    p.radial_glow(gx, gy, r * 3.0, r * 3.0, pal.glow.alpha(0.55));
                    p.circle(gx, gy, r * 0.7, Color::WHITE.alpha(0.92));
                }
            }
            LivingWall::Sakura => {
                for (ux, uy, r) in [(0.18, -0.18, 2.5), (0.42, 0.08, 2.1), (0.68, -0.12, 2.6), (0.84, 0.14, 1.9)] {
                    let gx = x0 + (x1 - x0) * ux;
                    let gy = cy + area.h * uy;
                    p.ellipse(gx, gy, r, r * 0.65, rgb(0xf9a8d4).alpha(0.88));
                }
            }
            LivingWall::Horizon => {
                p.line(x0, cy + 2.5, x1, cy + 2.5, 1.0, pal.glow.alpha(0.45));
                p.quad((x0, cy + 2.5), (area.cx() - 6.0, cy - 6.5), (x1, cy + 2.5), 1.8, pal.primary.alpha(0.88));
                p.quad((x0, cy + 2.5), (area.cx() + 7.0, cy + 7.0), (x1, cy + 2.5), 1.5, pal.secondary.alpha(0.75));
            }
            LivingWall::Constellation => {
                let pts = [(0.15, -0.14), (0.38, 0.14), (0.58, -0.18), (0.82, 0.08)];
                for w in pts.windows(2) {
                    p.line(x0 + (x1 - x0) * w[0].0, cy + area.h * w[0].1, x0 + (x1 - x0) * w[1].0, cy + area.h * w[1].1, 0.9, pal.primary.alpha(0.55));
                }
                for (ux, uy) in pts {
                    let gx = x0 + (x1 - x0) * ux;
                    let gy = cy + area.h * uy;
                    p.circle(gx, gy, 1.6, Color::WHITE.alpha(0.92));
                }
            }
            LivingWall::Caustics => {
                for (ux, uy, r) in [(0.25, -0.05, 5.5), (0.55, 0.06, 6.5), (0.80, -0.08, 4.5)] {
                    let gx = x0 + (x1 - x0) * ux;
                    let gy = cy + area.h * uy;
                    p.radial_glow(gx, gy, r * 1.4, r * 1.2, pal.glow.alpha(0.45));
                    p.stroke(rect(gx - r * 0.7, gy - r * 0.7, r * 1.4, r * 1.4), r * 0.7, 0.9, Color::WHITE.alpha(0.45));
                }
            }
            LivingWall::SakuraSpirit => {
                p.quad((x0, cy - 3.0), (area.cx() - 4.0, cy - 7.0), (area.cx() + 8.0, cy - 2.0), 1.6, rgb(0x28172f).alpha(0.85));
                for (ux, uy, r) in [(0.24, -0.22, 2.5), (0.48, -0.14, 2.2), (0.76, 0.04, 2.4)] {
                    p.ellipse(x0 + (x1 - x0) * ux, cy + area.h * uy, r, r * 0.6, rgb(0xfbcfe8).alpha(0.9));
                }
                p.radial_glow(x0 + (x1 - x0) * 0.72, cy + 2.0, 7.0, 9.0, rgb(0xfde68a).alpha(0.55));
            }
            LivingWall::StarlitSwing => {
                p.circle(x0 + (x1 - x0) * 0.68, cy - 3.0, 7.0, rgb(0xfffbeb).alpha(0.90));
                p.line(x0 + (x1 - x0) * 0.56, cy - 8.0, x0 + (x1 - x0) * 0.64, cy + 5.0, 1.0, rgb(0x0b0f1c).alpha(0.85));
                p.circle(x0 + (x1 - x0) * 0.64, cy + 4.5, 2.2, rgb(0x0b0f1c).alpha(0.92));
            }
            LivingWall::TwilightRooftop => {
                p.line(x0, cy + 4.0, x1, cy + 4.0, 1.2, rgb(0x090812).alpha(0.85));
                for (ux, col) in [(0.22, rgb(0xf472b6)), (0.48, rgb(0xfde68a)), (0.72, rgb(0x38bdf8))] {
                    p.radial_glow(x0 + (x1 - x0) * ux, cy - 1.5, 5.0, 5.0, col.alpha(0.65));
                }
            }
            LivingWall::CoastalTrain => {
                p.circle(x0 + (x1 - x0) * 0.26, cy - 3.0, 4.5, rgb(0xfffbeb).alpha(0.88));
                p.line(x0, cy + 2.0, x1, cy + 2.0, 1.2, rgb(0x101324).alpha(0.75));
                p.fill(rect(x0 + (x1 - x0) * 0.42, cy - 1.5, 18.0, 3.2), 1.0, rgb(0xfef08a).alpha(0.92));
            }
            LivingWall::KoiPond => {
                p.stroke(rect(area.cx() - 9.0, cy - 9.0, 18.0, 18.0), 9.0, 0.9, pal.glow.alpha(0.55));
                p.ellipse(x0 + (x1 - x0) * 0.36, cy - 1.5, 5.5, 2.4, rgb(0xf97316).alpha(0.92));
                p.ellipse(x0 + (x1 - x0) * 0.68, cy + 2.5, 5.0, 2.2, rgb(0xfef3c7).alpha(0.90));
            }
            LivingWall::BlackHole => super::black_hole::miniature(p, area),
            LivingWall::MushroomGrove => {
                for (ux, col) in [(0.26, rgb(0x2dd4bf)), (0.76, rgb(0xa78bfa))] {
                    let gx = x0 + (x1 - x0) * ux;
                    p.radial_glow(gx, cy + 1.0, 7.0, 6.0, col.alpha(0.55));
                    p.ellipse(gx, cy - 2.0, 6.0, 3.2, col.alpha(0.88));
                }
                p.circle(area.cx(), cy + 3.0, 2.2, Color::WHITE.alpha(0.90));
            }
            LivingWall::Off | LivingWall::Auto => {}
        }
        p.stroke(area, rad, 1.0, if pal.dark { Color::WHITE.alpha(0.16) } else { Color::BLACK.alpha(0.12) });
        return;
    }

    // Smart wallpaper is off: show Smooth's own active Theme swatch inside the pill!
    let matched = smooth_core::themes::ThemePreset::ALL.iter().find(|t| t.matches(&st.cfg)).map(|t| t.spec());
    let (a, b, accent, dark) = match matched {
        Some(s) => (s.swatch[0], s.swatch[1], s.accent_swatch, s.dark),
        None => {
            let (ga, gb) = st.cfg.look.gradient.swatch(st.pal.accent);
            (ga, gb, st.pal.accent, st.pal.dark)
        }
    };
    p.fill_gradient(area, rad, &[(0.0, a), (1.0, b)], true);
    let chip = rect(area.cx() - 14.0, area.cy() - 4.0, 28.0, 8.0);
    p.fill(chip, 4.0, if dark { Color::WHITE.alpha(0.22) } else { Color::WHITE.alpha(0.70) });
    p.circle(chip.cx(), chip.cy(), 2.6, accent);
    p.stroke(area, rad, 1.0, if dark { Color::WHITE.alpha(0.16) } else { Color::BLACK.alpha(0.12) });
}

fn preview_palette(kind: LivingWall, pal: &Palette) -> WallPalette {
    match kind {
        LivingWall::Aurora => WallPalette { bg_top: rgb(0x0c1428), bg_bot: rgb(0x112b3c), primary: rgb(0x6366f1), secondary: rgb(0x2dd4bf), glow: rgb(0x38bdf8), dark: true },
        LivingWall::Meadow => {
            if pal.dark {
                WallPalette { bg_top: rgb(0x0f241c), bg_bot: rgb(0x1c3a25), primary: rgb(0x4ade80), secondary: rgb(0xa3e635), glow: rgb(0xfef08a), dark: true }
            } else {
                WallPalette { bg_top: rgb(0xd7f7e0), bg_bot: rgb(0xfef3c7), primary: rgb(0x22c55e), secondary: rgb(0x16a34a), glow: rgb(0xfde047), dark: false }
            }
        }
        LivingWall::Sakura => {
            if pal.dark {
                WallPalette { bg_top: rgb(0x24163b), bg_bot: rgb(0x3b1f48), primary: rgb(0xf472b6), secondary: rgb(0xfb923c), glow: rgb(0xfde68a), dark: true }
            } else {
                WallPalette { bg_top: rgb(0xffdce9), bg_bot: rgb(0xe0f2fe), primary: rgb(0xf472b6), secondary: rgb(0xf9a8d4), glow: rgb(0xffffff), dark: false }
            }
        }
        LivingWall::Horizon => WallPalette { bg_top: rgb(0x11172b), bg_bot: rgb(0x2d2a4a), primary: rgb(0x7aa2f7), secondary: rgb(0xf472b6), glow: rgb(0xfde68a), dark: true },
        LivingWall::Constellation => WallPalette { bg_top: rgb(0x080c1c), bg_bot: rgb(0x181f3f), primary: rgb(0x818cf8), secondary: rgb(0x38bdf8), glow: rgb(0xe0f2fe), dark: true },
        LivingWall::Caustics => {
            if pal.dark {
                WallPalette { bg_top: rgb(0x0d1b2a), bg_bot: rgb(0x1b3b4b), primary: rgb(0x38bdf8), secondary: rgb(0x2dd4bf), glow: rgb(0xe0f2fe), dark: true }
            } else {
                WallPalette { bg_top: rgb(0xe8f5ff), bg_bot: rgb(0xf6f0ff), primary: rgb(0x38bdf8), secondary: rgb(0xa78bfa), glow: rgb(0xffffff), dark: false }
            }
        }
        LivingWall::SakuraSpirit => WallPalette { bg_top: rgb(0x1f1638), bg_bot: rgb(0x522546), primary: rgb(0xf472b6), secondary: rgb(0xfbbf24), glow: rgb(0xfde68a), dark: true },
        LivingWall::StarlitSwing => WallPalette { bg_top: rgb(0x0a1026), bg_bot: rgb(0x1d2b4e), primary: rgb(0x818cf8), secondary: rgb(0x38bdf8), glow: rgb(0xfef08a), dark: true },
        LivingWall::TwilightRooftop => WallPalette { bg_top: rgb(0x1b1538), bg_bot: rgb(0x5b284c), primary: rgb(0xa78bfa), secondary: rgb(0x38bdf8), glow: rgb(0xfde68a), dark: true },
        LivingWall::CoastalTrain => WallPalette { bg_top: rgb(0x312e68), bg_bot: rgb(0xf48fb1), primary: rgb(0xf472b6), secondary: rgb(0xfdba74), glow: rgb(0xfffbeb), dark: true },
        LivingWall::KoiPond => WallPalette { bg_top: rgb(0x081c24), bg_bot: rgb(0x0f343d), primary: rgb(0x14b8a6), secondary: rgb(0x38bdf8), glow: rgb(0x99f6e4), dark: true },
        LivingWall::BlackHole => WallPalette { bg_top: rgb(0x05050e), bg_bot: rgb(0x10132a), primary: rgb(0xffbc79), secondary: rgb(0x7978e6), glow: rgb(0xffeed8), dark: true },
        LivingWall::MushroomGrove => WallPalette { bg_top: rgb(0x071a18), bg_bot: rgb(0x132f2b), primary: rgb(0x2dd4bf), secondary: rgb(0xa78bfa), glow: rgb(0xa7f3d0), dark: true },
        _ => WallPalette { bg_top: rgb(0x0e1324), bg_bot: rgb(0x19233c), primary: pal.accent, secondary: rgb(0x2dd4bf), glow: rgb(0xbae6fd), dark: true },
    }
}

fn draw_world(p: &mut Painter, kind: LivingWall, a: Rect, d: &DrawCtx) {
    let rad = if d.preview { 9.0 } else { 0.0 };
    p.fill_gradient(a, rad, &[(0.0, d.pal.bg_top), (1.0, d.pal.bg_bot)], true);
    match kind {
        LivingWall::Aurora => draw_aurora(p, a, d),
        LivingWall::Meadow => draw_meadow(p, a, d),
        LivingWall::Sakura => draw_sakura(p, a, d),
        LivingWall::Horizon => draw_horizon(p, a, d),
        LivingWall::Constellation => draw_constellation(p, a, d),
        LivingWall::Caustics => draw_caustics(p, a, d),
        LivingWall::SakuraSpirit => super::wallpaper_art::draw_sakura_spirit(p, a, d),
        LivingWall::StarlitSwing => super::wallpaper_art::draw_starlit_swing(p, a, d),
        LivingWall::TwilightRooftop => super::wallpaper_art::draw_twilight_rooftop(p, a, d),
        LivingWall::CoastalTrain => super::wallpaper_art::draw_coastal_train(p, a, d),
        LivingWall::KoiPond => super::wallpaper_art::draw_koi_pond(p, a, d),
        LivingWall::BlackHole => super::black_hole::draw(p, a, d),
        LivingWall::MushroomGrove => super::wallpaper_art::draw_mushroom_grove(p, a, d),
        LivingWall::Off | LivingWall::Auto => {}
    }
    if !d.preview {
        if let Some((sky, day)) = d.sky {
            draw_weather_overlay(p, a, d, sky, day);
        }
    }
}

/// 1. Liquid Silk Aurora — feathered mesh glows and gradient-faded silk aurora curtains.
fn draw_aurora(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.03;
    let py = d.mouse.1 * h * 0.03;

    // Silky Gaussian-like atmospheric mesh glows (zero hard circle edges!).
    let orb_specs = [
        (0.22, 0.32, 0.48, 0.40, d.pal.primary, if d.pal.dark { 0.48 } else { 0.34 }),
        (0.78, 0.66, 0.52, 0.44, d.pal.secondary, if d.pal.dark { 0.42 } else { 0.30 }),
        (0.52, 0.24, 0.40, 0.32, d.pal.glow, if d.pal.dark { 0.28 } else { 0.24 }),
    ];
    for (i, (ux, uy, rx, ry, col, alpha)) in orb_specs.into_iter().enumerate() {
        let ph = d.t * (0.26 + i as f32 * 0.09) + i as f32 * 2.1;
        let cx = a.x + (ux + ph.sin() * 0.06) * w + px * (0.6 + i as f32 * 0.2);
        let cy = a.y + (uy + (ph * 0.8).cos() * 0.05) * h + py * (0.6 + i as f32 * 0.2);
        let boost = 1.0 + d.energy * 0.20;
        p.radial_glow(cx, cy, rx * w * boost, ry * h * boost, col.alpha((alpha + d.energy * 0.14).min(0.85)));
    }

    // Layered gradient-faded silk aurora curtains.
    let ribbons = if d.preview { 3 } else { (3.0 + d.density * 2.0).round() as usize };
    let steps = if d.preview { 14 } else { 36 };
    for r in 0..ribbons {
        let rf = r as f32 / ribbons.max(1) as f32;
        let col = mix(d.pal.primary, d.pal.secondary, rf);
        let band = d.bands[r % 5];
        let base_y = a.y + h * (0.34 + rf * 0.34) + py * (0.5 + rf);
        let thick = h * (0.14 + rf * 0.05) * (1.0 + band * 0.42);
        let alpha = (if d.pal.dark { 0.30 } else { 0.24 }) + band * 0.16;
        let mut pts = Vec::with_capacity((steps + 1) * 2);
        for s in 0..=steps {
            let u = s as f32 / steps as f32;
            let x = a.x - w * 0.04 + u * w * 1.08 + px * (0.4 + rf * 0.6);
            let wave = (u * TAU * (1.05 + rf * 0.35) + d.t * (0.42 + rf * 0.14) + rf * 2.1).sin() * h * (0.085 + band * 0.065) + (u * PI * 2.8 - d.t * 0.30).cos() * h * 0.032;
            pts.push((x, base_y + wave - thick * 0.45));
        }
        for s in (0..=steps).rev() {
            let u = s as f32 / steps as f32;
            let x = a.x - w * 0.04 + u * w * 1.08 + px * (0.4 + rf * 0.6);
            let wave = (u * TAU * (1.05 + rf * 0.35) + d.t * (0.42 + rf * 0.14) + rf * 2.1).sin() * h * (0.085 + band * 0.065) + (u * PI * 2.8 - d.t * 0.30).cos() * h * 0.032;
            pts.push((x, base_y + wave + thick * 0.65));
        }
        let stops = [(0.0, d.pal.glow.alpha(alpha * 0.95)), (0.32, col.alpha(alpha * 0.72)), (1.0, col.alpha(0.0))];
        p.poly_gradient(&pts, &stops, (a.cx(), base_y - thick * 0.6), (a.cx(), base_y + thick * 0.9));
        for s in 0..steps {
            let (x0, y0) = pts[s];
            let (x1, y1) = pts[s + 1];
            p.line(x0, y0, x1, y1, if d.preview { 0.9 } else { 1.4 }, d.pal.glow.alpha(alpha * 0.85));
        }
    }
}

/// 2. Living Miniature Meadow ("Insect-Eye World") — warm sunlit bokeh, mossy hills, tapered grass blades & golden fireflies.
fn draw_meadow(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.028;
    let sun_col = if d.pal.dark { rgb(0xfef08a) } else { rgb(0xfde68a) };
    let firefly_col = rgb(0xfef08a);

    // Warm golden sunlight / moonlight feathered halo + subtle diagonal sunbeams.
    let sun_x = a.x + w * 0.74 + px * 0.3;
    let sun_y = a.y + h * 0.22;
    p.radial_glow(sun_x, sun_y, h * 0.56, h * 0.52, sun_col.alpha(if d.pal.dark { 0.24 } else { 0.62 }));
    p.radial_glow(sun_x, sun_y, h * 0.20, h * 0.20, rgb(0xffffff).alpha(if d.pal.dark { 0.16 } else { 0.52 }));
    for i in 0..3 {
        let bx = sun_x - w * (0.04 + i as f32 * 0.10);
        let bw = w * (0.08 + i as f32 * 0.02);
        let pts = [(bx, a.y), (bx + bw, a.y), (bx - w * 0.22 + bw, a.bottom()), (bx - w * 0.22, a.bottom())];
        p.poly_gradient(&pts, &[(0.0, sun_col.alpha(if d.pal.dark { 0.08 } else { 0.16 })), (1.0, sun_col.alpha(0.0))], (bx, a.y), (bx - w * 0.15, a.bottom()));
    }

    // Soft feathered bokeh pollen/sunlight orbs floating in the warm air.
    let bokeh_n = if d.preview { 7 } else { (12.0 + d.density * 14.0).round() as u32 };
    for i in 0..bokeh_n {
        let bx = hash(i * 17 + 3);
        let by = hash(i * 29 + 7);
        let spd = 0.05 + hash(i * 11 + 5) * 0.10;
        let x = a.x + ((bx + (d.t * spd * 0.25).sin() * 0.04).rem_euclid(1.0)) * w + px * (0.3 + (i % 3) as f32 * 0.25);
        let y = a.y + ((by - d.t * spd * 0.04).rem_euclid(0.78)) * h;
        let r = h * (0.035 + hash(i * 31 + 1) * 0.065);
        let col = if i % 3 == 0 { rgb(0xffffff) } else { sun_col };
        p.radial_glow(x, y, r, r, col.alpha(if d.pal.dark { 0.16 } else { 0.30 }));
    }

    // Soft distant rolling mossy hills at the bottom so the meadow feels grounded and dimensional.
    let hill_far = if d.pal.dark { rgb(0x10291e) } else { rgb(0x68b882) };
    let hill_near = if d.pal.dark { rgb(0x0a1c14) } else { rgb(0x2f7a4b) };
    for (idx, (base_f, col)) in [(0.82f32, hill_far.alpha(0.55)), (0.90f32, hill_near.alpha(0.78))].into_iter().enumerate() {
        let mut pts = Vec::with_capacity(28);
        for s in 0..=24 {
            let u = s as f32 / 24.0;
            let x = a.x + u * w;
            let y = a.y + h * base_f - (u * PI * (1.3 + idx as f32 * 0.5) + idx as f32 * 1.4).sin() * h * 0.06;
            pts.push((x, y));
        }
        pts.push((a.right(), a.bottom() + 2.0));
        pts.push((a.x, a.bottom() + 2.0));
        p.poly(&pts, col);
    }

    // 3 parallax layers of sleek TAPERED organic grass blades (wide base curving gracefully to a razor tip!).
    let layers = if d.preview { 2 } else { 3 };
    for layer in 0..layers {
        let lf = layer as f32 / layers.max(1) as f32;
        let count = if d.preview { 18 } else { ((32.0 + d.density * 38.0) * (1.0 - lf * 0.18)).round() as u32 };
        let blade_col = mix(hill_far, hill_near, lf * 0.85).alpha(0.38 + lf * 0.52);
        let base_w = (if d.preview { 2.8 } else { 6.2 }) * (0.65 + lf * 0.72);
        for i in 0..count {
            let u = (i as f32 + hash(layer as u32 * 101 + i * 7) * 0.85) / count as f32;
            let x0 = a.x + u * w + px * (0.3 + lf * 0.9);
            let y0 = a.bottom() + 4.0;
            let bh = h * (0.16 + hash(layer as u32 * 53 + i * 13) * 0.24) * (0.70 + lf * 0.45);
            let lean = (hash(layer as u32 * 71 + i * 19) - 0.5) * w * 0.08;
            let wind = (d.t * (0.85 + lf * 0.35) + u * 5.2 + layer as f32).sin() * (w * 0.020 + d.energy * w * 0.014);
            let mx = x0 + (lean + wind) * 0.42;
            let my = y0 - bh * 0.54;
            let tx = x0 + lean + wind;
            let ty = y0 - bh;
            let blade = [(x0 - base_w * 0.5, y0), (mx - base_w * 0.24, my), (tx, ty), (mx + base_w * 0.24, my), (x0 + base_w * 0.5, y0)];
            p.poly(&blade, blade_col);
            if i % 9 == 0 {
                let bud = if i % 18 == 0 { firefly_col } else { rgb(0xf9a8d4) };
                p.radial_glow(tx, ty, base_w * 1.4, base_w * 1.4, bud.alpha(0.45));
                p.circle(tx, ty, base_w * 0.42, bud.alpha(0.88));
            }
        }
    }

    // Warm golden fireflies pulsing gently to the music beat!
    let bugs = if d.preview { 7 } else { (14.0 + d.density * 24.0).round() as u32 };
    for i in 0..bugs {
        let sx = hash(i * 43 + 9);
        let sy = 0.26 + hash(i * 61 + 2) * 0.62;
        let ph = d.t * (0.55 + hash(i * 13 + 4) * 0.85) + i as f32 * 1.7;
        let x = a.x + (sx + (ph * 0.7).sin() * 0.045) * w + px * 0.7;
        let y = a.y + (sy + (ph * 0.9).cos() * 0.035) * h;
        let pulse = (0.35 + 0.65 * (ph * 1.6).sin().abs() + d.energy * 0.45).min(1.0);
        let r = (if d.preview { 1.5 } else { 2.4 }) * (0.7 + hash(i * 23 + 11) * 0.7);
        p.radial_glow(x, y, r * 5.2, r * 5.2, firefly_col.alpha(pulse * 0.52));
        p.circle(x, y, r, rgb(0xffffff).alpha(pulse * 0.92));
    }
}

/// 3. Sakura & Sky Drift — dreamy anime sunrise glow, silhouetted sakura bough, drifting clouds & tumbling petals/lanterns.
fn draw_sakura(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.03;
    let py = d.mouse.1 * h * 0.02;

    // Warm horizon / sunrise radial glow so the anime sky feels deep and luminous.
    let glow_col = if d.pal.dark { rgb(0xf472b6) } else { rgb(0xfbcfe8) };
    p.radial_glow(a.x + w * 0.68 + px * 0.25, a.y + h * 0.78, w * 0.55, h * 0.48, glow_col.alpha(if d.pal.dark { 0.28 } else { 0.65 }));
    p.radial_glow(a.x + w * 0.26, a.y + h * 0.20, w * 0.42, h * 0.34, d.pal.secondary.alpha(if d.pal.dark { 0.18 } else { 0.32 }));

    // Soft feathered Ghibli clouds drifting across the upper sky.
    let clouds = if d.preview { 3 } else { 5 };
    for i in 0..clouds {
        let u = (hash(i * 37 + 5) + d.t * (0.008 + i as f32 * 0.002)).rem_euclid(1.3) - 0.15;
        let cx = a.x + u * w + px * 0.35;
        let cy = a.y + (0.20 + hash(i * 59 + 11) * 0.38) * h + py * 0.3;
        let cw = w * (0.14 + hash(i * 19 + 3) * 0.10);
        let ch = cw * 0.34;
        let col = if d.pal.dark { d.pal.primary.alpha(0.16) } else { Color::WHITE.alpha(0.65) };
        p.radial_glow(cx, cy, cw, ch, col);
        p.radial_glow(cx - cw * 0.32, cy + ch * 0.12, cw * 0.68, ch * 0.78, col);
        p.radial_glow(cx + cw * 0.32, cy + ch * 0.10, cw * 0.62, ch * 0.74, col);
    }

    // Graceful silhouetted sakura branch framing the top-left corner with soft blossom clusters!
    let sway = (d.t * 0.75).sin() * h * 0.012;
    let bough = if d.pal.dark { rgb(0x3a2438).alpha(0.75) } else { rgb(0x7c4d5b).alpha(0.55) };
    let bx0 = a.x - w * 0.02 + px * 0.5;
    let by0 = a.y + h * 0.16 + py * 0.5;
    let btip = (a.x + w * 0.34 + px * 0.5, a.y + h * 0.26 + sway + py * 0.5);
    p.quad((bx0, by0), (a.x + w * 0.16 + px * 0.5, a.y + h * 0.25 + sway * 0.4 + py * 0.5), btip, if d.preview { 2.2 } else { 4.2 }, bough);
    let b2tip = (a.x + w * 0.24 + px * 0.5, a.y + h * 0.10 + sway * 0.7 + py * 0.5);
    p.quad((a.x + w * 0.12 + px * 0.5, a.y + h * 0.21 + py * 0.5), (a.x + w * 0.18 + px * 0.5, a.y + h * 0.14 + py * 0.5), b2tip, if d.preview { 1.5 } else { 2.6 }, bough);
    for (bx, by, rad) in [
        (a.x + w * 0.08, a.y + h * 0.19, h * 0.055),
        (a.x + w * 0.17, a.y + h * 0.23 + sway * 0.4, h * 0.065),
        (a.x + w * 0.24, a.y + h * 0.11 + sway * 0.7, h * 0.052),
        (a.x + w * 0.32, a.y + h * 0.25 + sway, h * 0.060),
    ] {
        p.radial_glow(bx + px * 0.5, by + py * 0.5, rad * 1.4, rad * 1.2, rgb(0xf472b6).alpha(if d.pal.dark { 0.38 } else { 0.52 }));
        p.radial_glow(bx + px * 0.5 + rad * 0.25, by + py * 0.5 - rad * 0.15, rad * 0.85, rad * 0.8, rgb(0xfff1f5).alpha(if d.pal.dark { 0.32 } else { 0.65 }));
    }

    // 3 parallax layers of tumbling cherry-blossom petals (or glowing paper lanterns in dark mode!).
    let items = if d.preview { 16 } else { (30.0 + d.density * 42.0).round() as u32 };
    for i in 0..items {
        let depth = (i % 3) as f32 / 2.0;
        let speed = 0.03 + depth * 0.045 + hash(i * 23 + 1) * 0.02;
        let seed_x = hash(i * 41 + 3);
        let seed_y = hash(i * 67 + 9);

        if d.pal.dark && i % 3 == 0 {
            let y = a.y + (1.08 - (seed_y + d.t * speed * 0.55).rem_euclid(1.16)) * h + py * (0.4 + depth * 0.6);
            let x = a.x + (seed_x + (d.t * 0.5 + i as f32).sin() * 0.025) * w + px * (0.4 + depth * 0.6);
            let lr = (if d.preview { 2.4 } else { 5.2 }) * (0.7 + depth * 0.6);
            let glow = (0.7 + 0.3 * (d.t * 2.2 + i as f32).sin().abs() + d.energy * 0.3).min(1.0);
            p.radial_glow(x, y, lr * 4.5, lr * 4.5, rgb(0xfb923c).alpha(0.42 * glow));
            p.fill(rect(x - lr * 0.75, y - lr, lr * 1.5, lr * 2.0), lr * 0.45, rgb(0xfde68a).alpha(0.90));
            p.fill(rect(x - lr * 0.45, y - lr * 0.5, lr * 0.9, lr * 1.1), lr * 0.3, rgb(0xfef9c3));
        } else {
            let prog = (seed_y + d.t * speed).rem_euclid(1.15);
            let x = a.x + ((seed_x + prog * 0.38 + (d.t * 1.1 + i as f32).sin() * 0.03).rem_euclid(1.12) - 0.06) * w + px * (0.3 + depth * 0.8);
            let y = a.y + (prog - 0.06) * h + py * (0.3 + depth * 0.8);
            let rx = (if d.preview { 2.6 } else { 6.0 }) * (0.55 + depth * 0.75);
            let ry = rx * (0.48 + 0.32 * (d.t * 2.4 + i as f32 * 1.3).sin().abs());
            let ang = d.t * (0.85 + depth * 0.65) + i as f32;
            let col = if i % 2 == 0 { rgb(0xf472b6) } else { rgb(0xf9a8d4) }.alpha(0.48 + depth * 0.42);
            p.transformed((x, y), (x, y), 1.0, 1.0, ang, |p| {
                p.ellipse(x, y, rx, ry, col);
                p.ellipse(x + rx * 0.2, y, rx * 0.55, ry * 0.55, Color::WHITE.alpha(0.35));
            });
        }
    }
}

/// 4. Audio Horizon Dunes — feathered atmospheric sun/moon glow & 5 smooth gradient-filled audio-reactive dune waves.
fn draw_horizon(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.025;
    let py = d.mouse.1 * h * 0.02;

    // Soft feathered atmospheric sun/moon glow above the horizon (zero hard outline!).
    let sx = a.x + w * 0.50 + px * 0.4;
    let sy = a.y + h * 0.36 + py * 0.3;
    let sr = h * (0.24 + d.energy * 0.05);
    p.radial_glow(sx, sy, sr * 2.2, sr * 1.9, d.pal.primary.alpha(if d.pal.dark { 0.34 } else { 0.38 }));
    p.radial_glow(sx, sy, sr * 1.15, sr * 1.15, d.pal.glow.alpha(if d.pal.dark { 0.46 } else { 0.62 }));
    p.radial_glow(sx, sy, sr * 0.45, sr * 0.45, Color::WHITE.alpha(if d.pal.dark { 0.32 } else { 0.55 }));

    // 5 smooth gradient-filled topographic waves — each directly coupled to Smooth's 5 live audio bands!
    let layers = 5usize;
    let steps = if d.preview { 18 } else { 48 };
    for l in 0..layers {
        let lf = l as f32 / (layers - 1) as f32;
        let band = d.bands[l];
        let base_y = a.y + h * (0.50 + lf * 0.34) + py * (0.3 + lf * 0.7);
        let amp = h * (0.030 + (1.0 - lf) * 0.026 + band * 0.105);
        let col = mix(d.pal.primary, d.pal.secondary, lf);
        let top_col = mix(col, d.pal.glow, 0.25).alpha(0.38 + lf * 0.30 + band * 0.14);
        let bot_col = mix(d.pal.bg_bot, col, 0.18 + lf * 0.22).alpha(0.92);

        let mut pts = Vec::with_capacity(steps + 3);
        let mut min_y = base_y;
        for s in 0..=steps {
            let u = s as f32 / steps as f32;
            let x = a.x + u * w;
            let env = (u * PI).sin().powf(0.65);
            let y = base_y
                - (u * TAU * (1.15 + lf * 0.55) + d.t * (0.38 + lf * 0.16) + l as f32 * 1.4).sin() * amp * (0.45 + 0.55 * env)
                - (u * TAU * 2.5 - d.t * 0.50 + l as f32).cos() * amp * 0.28 * env
                + px * (lf - 0.5) * 0.12;
            min_y = min_y.min(y);
            pts.push((x, y));
        }
        pts.push((a.right(), a.bottom() + 2.0));
        pts.push((a.x, a.bottom() + 2.0));
        p.poly_gradient(&pts, &[(0.0, top_col), (0.55, bot_col), (1.0, d.pal.bg_bot.alpha(0.98))], (a.cx(), min_y), (a.cx(), a.bottom()));

        let crest = d.pal.glow.alpha((if d.pal.dark { 0.30 } else { 0.42 }) + band * 0.45);
        for s in 0..steps {
            p.line(pts[s].0, pts[s].1, pts[s + 1].0, pts[s + 1].1, if d.preview { 0.9 } else { 1.4 }, crest);
        }
    }
}

/// 5. Midnight Constellation & Nebula — silky feathered radial nebulae, twinkling stars & interactive cursor constellations.
fn draw_constellation(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.035;
    let py = d.mouse.1 * h * 0.035;

    // True Gaussian-soft feathered nebula clouds (zero hard circle boundaries!).
    for (i, (ux, uy, rx, ry, col)) in [(0.24, 0.32, 0.48, 0.40, d.pal.primary), (0.76, 0.64, 0.52, 0.44, d.pal.secondary), (0.52, 0.48, 0.36, 0.30, d.pal.glow)].into_iter().enumerate() {
        let ph = d.t * 0.20 + i as f32 * 1.9;
        let cx = a.x + (ux + ph.sin() * 0.04) * w + px * 0.4;
        let cy = a.y + (uy + ph.cos() * 0.04) * h + py * 0.4;
        p.radial_glow(cx, cy, rx * w * (1.0 + d.energy * 0.18), ry * h * (1.0 + d.energy * 0.18), col.alpha(0.32 + d.energy * 0.14));
    }

    // Collect constellation star nodes with soft radial halos.
    let count = if d.preview { 24 } else { (38.0 + d.density * 48.0).round() as u32 };
    let mut stars: Vec<(f32, f32, f32)> = Vec::with_capacity(count as usize);
    let star_col = if d.pal.dark { Color::WHITE } else { d.pal.primary };
    for i in 0..count {
        let depth = 0.35 + hash(i * 19 + 5) * 0.65;
        let sx = hash(i * 31 + 7);
        let sy = hash(i * 47 + 13);
        let drift_x = (d.t * 0.12 * depth + i as f32).sin() * 0.012;
        let drift_y = (d.t * 0.10 * depth + i as f32 * 1.3).cos() * 0.012;
        let x = a.x + (sx + drift_x) * w + px * depth;
        let y = a.y + (sy + drift_y) * h + py * depth;
        let twinkle = 0.35 + 0.65 * (d.t * (1.4 + hash(i * 11 + 3) * 1.8) + i as f32 * 2.1).sin().abs();
        let r = (if d.preview { 1.1 } else { 1.8 }) * depth;
        p.radial_glow(x, y, r * 4.2, r * 4.2, d.pal.glow.alpha(twinkle * 0.40));
        p.circle(x, y, r, star_col.alpha(twinkle * 0.92));
        stars.push((x, y, twinkle));
    }

    // Geometric constellation links between nearby stars (brighter near cursor!).
    let link_dist = w.min(h) * if d.preview { 0.28 } else { 0.15 };
    let cursor_x = a.cx() + d.mouse.0 * w * 0.45;
    let cursor_y = a.cy() + d.mouse.1 * h * 0.45;
    for i in 0..stars.len() {
        for j in (i + 1)..stars.len() {
            let (x0, y0, _) = stars[i];
            let (x1, y1, _) = stars[j];
            let dist = (x1 - x0).hypot(y1 - y0);
            if dist < link_dist {
                let near_cursor = ((x0 + x1) * 0.5 - cursor_x).hypot((y0 + y1) * 0.5 - cursor_y);
                let boost = (1.0 - near_cursor / (w * 0.28)).clamp(0.0, 1.0);
                let a_line = (1.0 - dist / link_dist) * (0.16 + boost * 0.36 + d.energy * 0.14);
                p.line(x0, y0, x1, y1, if d.preview { 0.8 } else { 1.0 }, d.pal.glow.alpha(a_line));
            }
        }
    }

    // Occasional sleek tapered shooting star streak!
    let cycle = (d.t * 0.22).fract();
    if cycle < 0.24 {
        let k = cycle / 0.24;
        let seed = (d.t * 0.22).floor() as u32;
        let sx = a.x + (0.18 + hash(seed * 29 + 3) * 0.55) * w + k * w * 0.26;
        let sy = a.y + (0.10 + hash(seed * 43 + 7) * 0.32) * h + k * h * 0.16;
        let tail = w * 0.085 * (k * PI).sin();
        let alpha = (k * PI).sin() * 0.90;
        p.radial_glow(sx, sy, 10.0, 10.0, d.pal.glow.alpha(alpha * 0.7));
        let tx = sx - tail;
        let ty = sy - tail * 0.58;
        p.poly_gradient(&[(sx, sy - 1.5), (sx, sy + 1.5), (tx, ty)], &[(0.0, Color::WHITE.alpha(alpha)), (1.0, d.pal.glow.alpha(0.0))], (sx, sy), (tx, ty));
        p.circle(sx, sy, if d.preview { 1.4 } else { 2.2 }, Color::WHITE.alpha(alpha));
    }
}

/// 6. Sunlit Glass Caustics — architectural gradient prism light shafts & dreamy feathered glass bokeh.
fn draw_caustics(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.03;
    let py = d.mouse.1 * h * 0.03;

    // Soft atmospheric corner refraction glows.
    p.radial_glow(a.x + w * 0.20 + px * 0.3, a.y + h * 0.18, w * 0.55, h * 0.50, d.pal.primary.alpha(if d.pal.dark { 0.34 } else { 0.30 }));
    p.radial_glow(a.x + w * 0.82 + px * 0.3, a.y + h * 0.76, w * 0.52, h * 0.48, d.pal.secondary.alpha(if d.pal.dark { 0.30 } else { 0.28 }));

    // Diagonal sunlit prism shafts with smooth gradient fade.
    let beams = if d.preview { 3 } else { 5 };
    for i in 0..beams {
        let bf = i as f32 / beams as f32;
        let sway = (d.t * (0.26 + bf * 0.12) + i as f32 * 1.5).sin() * w * 0.04;
        let x0 = a.x + w * (0.06 + bf * 0.21) + sway + px * 0.4;
        let bw = w * (0.10 + (i % 2) as f32 * 0.05);
        let col = if i % 2 == 0 { d.pal.glow } else { d.pal.primary };
        let alpha = (if d.pal.dark { 0.16 } else { 0.24 }) + d.energy * 0.06;
        let pts = [(x0, a.y), (x0 + bw, a.y), (x0 + bw + w * 0.28, a.bottom()), (x0 + w * 0.28, a.bottom())];
        p.poly_gradient(&pts, &[(0.0, col.alpha(alpha)), (0.65, col.alpha(alpha * 0.35)), (1.0, col.alpha(0.0))], (x0, a.y), (x0 + w * 0.22, a.bottom()));
    }

    // Feathered translucent glass prism bokeh orbs + soft delicate specular highlights.
    let orbs = if d.preview { 6 } else { (10.0 + d.density * 14.0).round() as u32 };
    for i in 0..orbs {
        let depth = 0.4 + (i % 3) as f32 * 0.3;
        let ph = d.t * (0.24 + hash(i * 17 + 2) * 0.22) + i as f32 * 1.4;
        let cx = a.x + (hash(i * 31 + 5) + ph.sin() * 0.05) * w + px * depth;
        let cy = a.y + (hash(i * 53 + 9) + (ph * 0.8).cos() * 0.05) * h + py * depth;
        let rad = h * (0.075 + hash(i * 71 + 11) * 0.14) * (1.0 + d.energy * 0.14);
        let col = if i % 2 == 0 { d.pal.primary } else { d.pal.secondary };
        p.radial_glow(cx, cy, rad, rad, col.alpha(if d.pal.dark { 0.24 } else { 0.22 }));
        p.radial_glow(cx - rad * 0.25, cy - rad * 0.25, rad * 0.45, rad * 0.45, Color::WHITE.alpha(if d.pal.dark { 0.14 } else { 0.35 }));
    }
}

/// Optional live weather overlay (soft rain streaks, gentle snow flurries, or sunlit bloom).
fn draw_weather_overlay(p: &mut Painter, a: Rect, d: &DrawCtx, sky: Sky, day: bool) {
    let (w, h) = (a.w, a.h);
    match sky {
        Sky::Rain | Sky::Storm => {
            let drops = (24.0 + d.density * 28.0).round() as u32;
            let col = if d.pal.dark { rgb(0xbae6fd).alpha(0.24) } else { rgb(0x3b82f6).alpha(0.20) };
            for i in 0..drops {
                let prog = (hash(i * 47 + 3) + d.t * (0.55 + hash(i * 19 + 1) * 0.35)).rem_euclid(1.1);
                let x = a.x + (hash(i * 31 + 9) + prog * 0.08).rem_euclid(1.0) * w;
                let y = a.y + prog * h;
                p.line(x, y, x - 3.5, y + 18.0, 1.2, col);
            }
        }
        Sky::Snow => {
            let flakes = (24.0 + d.density * 26.0).round() as u32;
            for i in 0..flakes {
                let prog = (hash(i * 59 + 5) + d.t * (0.06 + hash(i * 13 + 7) * 0.05)).rem_euclid(1.08);
                let x = a.x + (hash(i * 23 + 11) + (d.t * 0.8 + i as f32).sin() * 0.025).rem_euclid(1.0) * w;
                let y = a.y + prog * h;
                p.circle(x, y, 1.8 + hash(i * 7 + 1) * 2.2, Color::WHITE.alpha(0.55));
            }
        }
        Sky::Clear if day => {
            p.circle(a.x + w * 0.84, a.y + h * 0.14, h * 0.28, rgb(0xfef3c7).alpha(if d.pal.dark { 0.06 } else { 0.16 }));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_resolves_a_living_wallpaper_in_auto_mode() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        for preset in ThemePreset::ALL {
            let mut st = State::new(Default::default(), look);
            preset.apply(&mut st.cfg);
            st.cfg.desktop.wall_kind = LivingWall::Auto;
            let resolved = resolve_kind(&st);
            assert!(resolved.is_some());
            assert_ne!(resolved, Some(LivingWall::Off));
            assert_ne!(resolved, Some(LivingWall::Auto));
        }
    }

    #[test]
    fn black_hole_follows_auto_and_respects_manual_wallpapers() {
        let mut st = crate::ui::tests::state();
        st.cfg.desktop.wall_kind = LivingWall::Auto;
        ThemePreset::BlackHole.apply(&mut st.cfg);
        st.cfg = smooth_core::config::Config::parse(&st.cfg.text().unwrap());
        assert_eq!(ThemePreset::current(&st.cfg), Some(ThemePreset::BlackHole));
        assert_eq!(resolve_kind(&st), Some(LivingWall::BlackHole));
        for kind in [LivingWall::Off, LivingWall::KoiPond, LivingWall::BlackHole] {
            st.cfg.desktop.wall_kind = kind;
            ThemePreset::LiquidLight.apply(&mut st.cfg);
            assert_eq!(resolve_kind(&st), (kind != LivingWall::Off).then_some(kind));
            ThemePreset::BlackHole.apply(&mut st.cfg);
            assert_eq!(st.cfg.desktop.wall_kind, kind);
        }
        st.pal.dark = false;
        assert!(estimated_luma(&st) < 0.1);
    }

    #[test]
    fn auto_scenes_draw_opaque_frames_and_respond_to_time() {
        let easel = crate::ui::tests::Easel::new();
        let mut st = crate::ui::tests::state();
        st.cfg.desktop.wall_kind = LivingWall::Auto;
        let frame = |st: &State| easel.gfx.offscreen(320, 180, 0.5, |p| draw_live(p, st, p.area())).unwrap();
        for theme in ThemePreset::ALL {
            theme.apply(&mut st.cfg);
            st.colour(theme.spec().dark, theme.spec().accent_swatch);
            let before = frame(&st);
            assert!(before.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255), "{theme:?}");
            st.wall_rt.clock += 0.4;
            assert!(before != frame(&st), "{theme:?}");
        }
    }

    #[test]
    fn wallpaper_sliders_change_depth_and_rate_without_changing_phase() {
        let mut st = crate::ui::tests::state();
        ThemePreset::GhibliSky.apply(&mut st.cfg);
        st.cfg.desktop.wall_kind = LivingWall::Auto;
        st.cfg.desktop.wall_speed = 0.65;
        st.cfg.desktop.wall_parallax = true;
        st.cfg.desktop.parallax_depth = 1.0;
        let scene = scene(&st).unwrap();
        let full = scene.depth(&st);
        assert_eq!(full, ThemePreset::GhibliSky.motion().2);
        st.cfg.desktop.parallax_depth = 0.5;
        assert_eq!(scene.depth(&st), full * 0.5);
        st.cfg.desktop.wall_parallax = false;
        assert_eq!(scene.depth(&st), 0.0);
        st.cfg.desktop.wall_intensity = 1.0;
        let start = st.wall_rt.clock;
        step_state(&mut st, 0.04);
        let step = st.wall_rt.clock - start;
        st.cfg.desktop.wall_intensity = 0.5;
        step_state(&mut st, 0.04);
        assert!((st.wall_rt.clock - start - 1.5 * step).abs() < 0.00001);
        let stopped = st.wall_rt.clock;
        st.cfg.desktop.wall_intensity = 0.0;
        step_state(&mut st, 0.04);
        assert_eq!(st.wall_rt.clock, stopped);
    }

    #[test]
    fn wall_runtime_steps_smoothly_and_reacts_to_music_and_focus() {
        let mut rt = WallRuntime::default();
        let before = rt.clock;
        for _ in 0..15 {
            rt.step(0.033, 0.65, WallMusicMode::Vivid, true, false, true, [0.8, 0.7, 0.5, 0.4, 0.3]);
        }
        assert!(rt.clock > before);
        assert!(rt.energy > 0.35);
    }
}
