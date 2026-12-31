//! Black Hole. Coordinates in the disk plane are in units of the shadow radius.
use super::wallpaper::{hash, mix, DrawCtx};
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::Rect;
use std::f32::consts::PI;

/// Keep the silhouette legible even in the small wallpaper pill.
pub(super) fn miniature(p: &Painter, a: Rect) {
    let r = (a.h * 0.232).min(a.w * 0.14);
    let (x, y) = (a.cx(), a.cy() - r * 0.1);
    p.radial_glow(x, y, 2.2 * r, 2.0 * r, rgb(0xff7832));
    p.circle(x, y, 1.09 * r, rgb(0xffda98));
    p.circle(x, y, r, rgb(0x020107));
    p.quad((x - 3.0 * r, y + 0.52 * r), (x, y + 0.65 * r), (x + 3.0 * r, y - 0.52 * r), r * 0.32, rgb(0xff944f));
    p.quad((x - 3.0 * r, y + 0.52 * r), (x, y + 0.59 * r), (x + 3.0 * r, y - 0.52 * r), r * 0.13, rgb(0xfff6d8));
}

pub(super) fn draw(p: &mut Painter, a: Rect, d: &DrawCtx) {
    if d.preview {
        miniature(p, a);
        return;
    }
    let r = (a.h * 0.153).min(a.w * 0.165);
    let x = a.cx() + r * (0.26 + d.mouse.0 * 0.14);
    let y = a.cy() + r * (-0.24 + d.mouse.1 * 0.105);
    let cool = mix(rgb(0x7363ed), d.pal.secondary, 0.22);
    let hot = mix(rgb(0xff853a), d.pal.primary, 0.18);
    p.radial_glow(x + 2.6 * r, y - r, 4.6 * r, 3.2 * r, cool.alpha(0.29));
    p.radial_glow(x - 2.4 * r, y + 0.5 * r, 4.8 * r, 2.4 * r, rgb(0xb84338).alpha(0.2));
    // Depth layers of stars, with a few diffraction spikes on the nearest ones.
    let count = (420.0 + d.density * 1020.0) as u32;
    p.circles((0..count).map(|i| {
        let seed = i * 27;
        let z = hash(seed + 1).powi(5);
        let depth = 0.018 + z * 0.065;
        let sx = a.x + hash(seed + 2) * a.w + d.mouse.0 * r * depth;
        let sy = a.y + hash(seed + 3) * a.h + d.mouse.1 * r * depth;
        let pulse = (d.t * (0.34 + hash(seed + 4)) + i as f32).sin();
        let col = mix(rgb(0xffd7b0), rgb(0xb8ceff), hash(seed + 5));
        let size = (0.42 + z * 0.82) * (r / 150.0).clamp(0.7, 1.6);
        if z > 0.96 {
            let k = size * (5.0 + pulse);
            p.radial_glow(sx, sy, k, k, col.alpha(0.36));
            p.line(sx - k, sy, sx + k, sy, 0.5, col.alpha(0.35));
            p.line(sx, sy - k, sx, sy + k, 0.5, col.alpha(0.35));
        }
        (sx, sy, size, col.alpha(0.3 + z * (0.45 + pulse * 0.23)))
    }));
    p.transformed((0.0, 0.0), (x, y), r, r, -0.19, |p| disk(p, d, hot, cool));
}

fn disk(p: &Painter, d: &DrawCtx, hot: Color, cool: Color) {
    let light = rgb(0xffefcf);
    let power = 0.85 + 0.12 * d.energy + 0.03 * (d.t * 0.61).cos();
    // Light from the far side bends around the shadow. The upper image is
    // much wider than the thin secondary image below the equatorial plane.
    p.radial_glow(0.0, 0.0, 2.95, 2.6, rgb(0xe35725).alpha(0.51 * power));
    p.radial_glow(-1.62, 0.0, 4.62, 0.93, hot.alpha(0.68 * power));
    p.radial_glow(1.96, 0.0, 4.15, 0.76, cool.alpha(0.75 * power));
    // The hot equatorial line disappears behind the silhouette.
    for (x, col) in [(-1.48, hot), (1.48, cool)] {
        p.radial_glow(x, 0.0, 2.75, 0.37, col.alpha(0.71 * power));
        p.radial_glow(x, 0.0, 2.40, 0.10, hot.alpha(0.88 * power));
        p.radial_glow(x, 0.0, 2.95, 0.029, light.alpha(0.94));
    }
    for i in 0..68 {
        let u = i as f32 / 68.0;
        let spread = u * (0.25 + u * 0.75);
        let flicker = 0.8 + 0.2 * (d.t * 0.32 + 21.0 * u).sin();
        let color = mix(light, hot, (u * 2.8).min(1.0));
        let width = 0.015 + 0.11 * spread;
        let opacity = (1.0 - u).powi(2) * flicker;
        p.ellipse_stroke(0.0, -0.4 * spread, 1.018 + spread * 1.21, 1.018 + spread * 0.63, width, color.alpha(opacity * 0.65));
    }
    p.radial_glow(-0.84, -0.55, 0.84, 0.92, hot.alpha(0.62));
    // Short, sheared streaks in the upper image of the disk.
    for i in 0..52 {
        let u = hash(i * 19 + 9);
        let phase = (hash(i * 13 + 1) + d.t * (0.067 - 0.038 * u)).fract();
        let radius = 1.026 + 0.24 * u;
        let col = mix(light, hot, u);
        p.arc(0.0, -0.026 * u, radius, 0.003 + 0.006 * hash(i * 19 + 1), phase * 0.5 - 0.25, phase * 0.5 - 0.2, col.alpha((PI * phase).sin() * 0.38 * (1.0 - u)));
    }
    p.circle(0.0, 0.0, 1.013, rgb(0x381810));
    p.arc(0.0, 0.0, 1.0, 0.03, 0.0, 1.0, hot.alpha(0.52));
    p.arc(0.0, 0.0, 1.0, 0.008, 0.0, 1.0, light);
    p.circle(0.0, 0.0, 0.992, rgb(0x010105));

    // Near-side plasma. Each filament has its own radius, orbital speed
    // and phase. Farther material takes longer to cross the line of sight.
    p.radial_glow(0.0, 0.27, 4.9, 0.54, hot.alpha(0.38));
    for i in 0..84 {
        let u = i as f32 / 84.0;
        let radius = 1.48 + 3.32 * u;
        let height = 0.135 + 0.46 * u;
        let col = mix(light, hot, (u * 3.4).min(1.0));
        let strength = (1.0 - u).powi(2) * power;
        p.quad((-radius, 0.0), (0.0, height * 2.0), (radius, 0.0), 0.008 + 0.019 * hash(i + 7), col.alpha(0.58 * strength));
    }
    for i in 0..(60.0 + 96.0 * d.density) as u32 {
        let u = hash(i * 7 + 1);
        let radius = 1.53 + 3.1 * u;
        let height = 0.139 + 0.46 * u + hash(i * 7 + 2) * 0.03;
        let phase = (d.t * 0.44 / radius.powf(1.5) + hash(i * 7 + 3) * PI).rem_euclid(PI);
        let dx = 0.016 + 0.092 * hash(i * 7 + 4);
        let point = |angle: f32| {
            let x = angle.cos();
            (x * radius, height * (1.0 - x * x))
        };
        let col = mix(hot, light, hash(i * 7 + 5));
        p.quad(point(phase - dx), point(phase), point(phase + dx), 0.003 + hash(i * 7 + 6) * 0.009, col.alpha(phase.sin() * (1.0 - u) * 0.70));
    }
    p.radial_glow(0.0, 0.18, 2.4, 0.088, light.alpha(0.47 * power));
    p.radial_glow(1.28, 0.03, 1.62, 0.23, hot.alpha(0.58 * power));
    p.radial_glow(-1.51 + 0.26 * (d.t * 0.44).sin(), 0.03, 1.22, 0.22, light.alpha(0.72 * power));
}
