//! The idle slot of the automatic walk. All artwork stays in character space.
use super::{ArmMode, EyeMode};
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::config::CompanionKind::{self, *};
use smooth_core::i18n::tr;
use smooth_core::rect;
use std::f32::consts::TAU;

pub(super) fn voice(kind: CompanionKind) -> &'static str {
    match kind {
        Owl => tr("Hoot hoot!"),
        Cat => tr("Purr…"),
        Dog => tr("Woof!"),
        Fox => tr("Sneaky!"),
        Sprite => tr("Sparkle!"),
        Panda => tr("Snack time!"),
        Penguin => tr("Whee!"),
        Raccoon => tr("Found it!"),
        Bunny => tr("Hop hop!"),
        Astro => tr("Liftoff!"),
    }
}

// Ease into and out of each short routine. The caller keeps manual poses,
// hovering, alerts, playback, focus and reduced motion in control.
pub(super) fn pose(kind: CompanionKind, t: f32) -> (f32, f32, f32, f32, ArmMode, EyeMode) {
    use ArmMode::*;
    use EyeMode::*;
    let a = (t * std::f32::consts::PI).sin().powi(2);
    let beat = (t * TAU * 2.0).sin();
    let (x, y, angle, hop, arms, eyes) = match kind {
        Owl => (0.02, -0.04, 0.08 * beat, 0.0, HoldOrb, Normal),
        Cat => (-0.09, 0.15, -0.07, 0.0, Cheer, Sleep),
        Dog => (0.02, 0.04 * beat, 0.10 * beat, 3.0 * beat.abs(), Wave, Happy),
        Fox => (0.09, -0.14, 0.14, 0.0, Sneak, Sneaky),
        Sprite => (0.02, 0.02, 0.14 * beat, 8.0 + 4.0 * beat, Cheer, Excited),
        Panda => (0.04, -0.05, 0.05 * beat, 0.0, HoldOrb, Happy),
        Penguin => (0.22, -0.26, 0.62, 2.0, Flail, Happy),
        Raccoon => (0.04, -0.06, 0.18 * beat, 0.0, HoldOrb, Normal),
        Bunny => (0.09 * beat, -0.11 * beat, 0.04, 14.0 * beat.abs(), Cheer, Happy),
        Astro => (0.0, 0.0, -0.21, 11.0 + beat * 3.0, Wave, Excited),
    };
    (1.0 + a * x, 1.0 + a * y, a * angle, a * hop, arms, eyes)
}

pub(super) fn prop(p: &mut Painter, kind: CompanionKind, t: f32, accent: Color) {
    let alpha = (t.min(1.0 - t) * 7.0).clamp(0.0, 1.0);
    let ink = rgb(0x21334e).alpha(alpha);
    let paper = rgb(0xfff7db).alpha(alpha);
    let accent = accent.alpha(alpha);
    let wave = (t * TAU * 2.0).sin();
    match kind {
        Owl => {
            for side in [-1.0, 1.0] {
                let x = 50.0 + side * 22.0;
                p.poly(&[(50.0, 64.0), (x, 58.0), (x, 76.0), (50.0, 82.0)], paper);
                p.line(50.0, 82.0, x, 76.0, 2.5, ink);
                for y in [68.0, 73.0] {
                    p.line(50.0 + side * 5.0, y, x - side * 4.0, y - 3.5, 1.3, ink);
                }
            }
            p.line(50.0, 64.0, 50.0, 82.0, 1.8, accent);
        }
        Panda => {
            let leaf = rgb(0x72ce61).alpha(alpha);
            let y = 56.0 + wave * 2.0;
            p.line(44.0, y, 81.0, 73.0, 5.0, ink);
            p.line(44.0, y, 81.0, 73.0, 3.5, leaf);
            p.poly(&[(69.0, 68.0), (78.0, 57.0), (88.0, 55.0), (80.0, 64.0)], leaf);
        }
        Raccoon => {
            let x = 65.0 + wave * 5.0;
            p.fill(rect(x - 7.0, 54.0, 14.0, 14.0), 4.0, accent);
            p.line(x + 8.0, 69.0, x + 16.0, 77.0, 5.0, ink);
            p.ellipse_stroke(x, 61.0, 11.0, 11.0, 3.0, ink);
            p.circle(x - 3.0, 58.0, 2.5, paper);
        }
        Sprite | Astro => {
            for (x, y, phase) in [(10.0, 39.0, 0.0), (86.0, 19.0, 2.0), (89.0, 70.0, 4.0)] {
                let r = 4.0 + 2.5 * (phase + t * TAU * 3.0).sin();
                p.poly(&[(x, y-r), (x+1.4, y-1.4), (x+r, y), (x+1.4, y+1.4), (x, y+r), (x-1.4, y+1.4), (x-r, y), (x-1.4, y-1.4)], paper);
            }
        }
        _ => {}
    }
}
