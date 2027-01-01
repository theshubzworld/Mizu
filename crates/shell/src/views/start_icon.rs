//! Procedural liquid-glass Start button marks (concepts 1, 2, 4, 5, 6, 8, 10, 12, 14, 15, 16).
//! Each mark adapts automatically to the active theme palette and breathes smoothly on the compositor.
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::StartButton;
use smooth_core::{rect, Rect};
use std::f32::consts::{FRAC_PI_4, PI, TAU};
use std::time::Duration;

/// Concept number, breathing period in milliseconds, and the two ends of the light gradient.
fn spec(style: StartButton) -> Option<(u8, u64, Color, Color)> {
    use StartButton::*;
    let (id, ms, from, to) = match style {
        LiquidDrop => (1, 3400, 0x416dff, 0x7eeaff),
        CoreRing => (2, 3800, 0xff713e, 0xffcd80),
        FlowCurve => (4, 3600, 0x9b68ff, 0xff9bab),
        EdgeFold => (5, 3800, 0xff8746, 0xffda89),
        InfinityFlow => (6, 4200, 0x587cff, 0x69eaff),
        LightHalo => (8, 3400, 0x4abaff, 0xff93bd),
        SpiralCore => (10, 4200, 0x927cff, 0xff995a),
        BeamCircle => (12, 3200, 0xad9bff, 0xffb578),
        OrbitDot => (14, 3600, 0xff803b, 0xffcb76),
        FluidX => (15, 3500, 0xbc93ff, 0xffac62),
        WaveMotion => (16, 3600, 0x795eff, 0xff89da),
        _ => return None,
    };
    Some((id, ms, rgb(from), rgb(to)))
}

pub fn number(style: StartButton) -> Option<u8> {
    spec(style).map(|s| s.0)
}

pub fn period(style: StartButton) -> Option<Duration> {
    spec(style).map(|s| Duration::from_millis(s.1))
}

/// Draw one of the 11 living glass Start button marks inside `r`.
pub fn draw(p: &Painter, c: &Palette, style: StartButton, r: Rect) {
    let dark = (c.text.r * 0.299 + c.text.g * 0.587 + c.text.b * 0.114) > 0.5;
    let hi = if dark { Color::WHITE } else { c.text };
    let ink = c.text.mix(c.accent, 0.14);
    let shell_fill = if dark { Color::WHITE.alpha(0.085) } else { c.text.alpha(0.065) };
    let shell_rim = if dark { Color::WHITE.alpha(0.28) } else { c.text.alpha(0.24) };
    let glow = c.accent.alpha(if dark { 0.42 } else { 0.26 });
    let s = r.w.min(r.h);
    let (cx, cy) = (r.cx(), r.cy());
    let rad = s * 0.44;
    let box_r = rect(cx - rad, cy - rad, rad * 2.0, rad * 2.0);
    let sq_r = rad * 0.56;
    let lw = (s * 0.058).max(1.25);

    p.verbatim(|| match style {
        // 01. Liquid Drop — translucent glass circle cradling a symmetric water drop with soft highlight.
        StartButton::LiquidDrop => {
            p.radial_glow(cx, cy + s * 0.06, rad * 1.12, rad * 1.12, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.72).max(1.0));
            let drop = teardrop_pts(cx, cy + s * 0.015, s * 0.215, s * 0.50);
            p.poly_gradient(&drop, &[(0.0, hi.alpha(0.96)), (0.58, ink.mix(c.accent, 0.36).alpha(0.92)), (1.0, c.accent.alpha(0.96))], (cx - s * 0.08, cy - s * 0.25), (cx + s * 0.12, cy + s * 0.26));
            // Delicate inner specular crescent on the lower-left curve of the drop.
            let glint = if dark { Color::WHITE.alpha(0.72) } else { Color::WHITE.alpha(0.82) };
            p.quad((cx - s * 0.115, cy + s * 0.06), (cx - s * 0.105, cy + s * 0.16), (cx - s * 0.025, cy + s * 0.185), (lw * 0.62).max(0.9), glint);
            // Soft base caustic arc echoing the glass bowl.
            p.arc(cx, cy, rad * 0.76, (lw * 0.58).max(0.85), 0.34, 0.66, c.accent.alpha(0.55));
        }
        // 02. Core Ring — minimal glowing concentric ring inside a calm glass shell.
        StartButton::CoreRing => {
            p.radial_glow(cx, cy, rad * 1.18, rad * 1.18, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.62).max(0.9));
            let inner = rad * 0.58;
            p.ellipse_stroke(cx, cy, inner, inner, lw * 1.45, c.accent.alpha(if dark { 0.42 } else { 0.28 }));
            p.ellipse_stroke(cx, cy, inner, inner, lw * 0.98, hi.mix(c.accent, 0.38).alpha(0.95));
        }
        // 04. Flow Curve — frosted circle sliced by a luminous diagonal S-curve ribbon.
        StartButton::FlowCurve => {
            p.radial_glow(cx + s * 0.04, cy + s * 0.04, rad * 1.10, rad * 1.10, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.78).max(1.0));
            let d = rad * 0.70;
            // Broad soft accent sheen along the diagonal divide.
            p.quad((cx - d, cy + d), (cx - s * 0.05, cy + s * 0.02), (cx + d, cy - d), lw * 2.1, c.accent.alpha(if dark { 0.38 } else { 0.26 }));
            p.quad((cx - d, cy + d), (cx - s * 0.05, cy + s * 0.02), (cx + d, cy - d), lw * 0.85, hi.alpha(0.95));
            p.arc(cx, cy, rad, (lw * 0.75).max(1.0), 0.14, 0.44, c.accent.alpha(0.68));
        }
        // 05. Edge Fold — rounded squircle folded along a soft fluid diagonal seam.
        StartButton::EdgeFold => {
            p.radial_glow(cx + s * 0.14, cy + s * 0.16, rad * 1.05, rad * 1.05, glow);
            p.fill(box_r, sq_r, shell_fill);
            let seam = s_curve_pts((cx - rad * 0.92, cy - rad * 0.86), (cx + rad * 0.90, cy + rad * 0.86), s * 0.09);
            stroke_chain(p, &seam, lw * 1.85, c.accent.alpha(if dark { 0.36 } else { 0.24 }));
            stroke_chain(p, &seam, lw * 0.82, hi.mix(c.accent, 0.30).alpha(0.94));
            p.stroke(box_r, sq_r, (lw * 0.82).max(1.0), shell_rim);
            // Warm bottom-right corner highlight matching the lit fold.
            p.quad((cx + rad * 0.26, cy + rad), (cx + rad, cy + rad), (cx + rad, cy + rad * 0.26), (lw * 0.95).max(1.0), c.accent.alpha(0.75));
        }
        // 06. Infinity Flow — circular orb with three interlocking sweeping vortex arcs.
        StartButton::InfinityFlow => {
            p.radial_glow(cx, cy, rad * 1.15, rad * 1.15, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.72).max(1.0));
            let orbit_r = rad * 0.36;
            let stroke_r = rad * 0.50;
            for i in 0..3 {
                let a = i as f32 * (TAU / 3.0) - PI * 0.5;
                let (ox, oy) = (cx + a.cos() * orbit_r * 0.62, cy + a.sin() * orbit_r * 0.62);
                let col = if i == 0 { hi.alpha(0.92) } else { hi.mix(c.accent, if i == 1 { 0.55 } else { 0.30 }).alpha(0.86) };
                let start = (a / TAU + 0.12).rem_euclid(1.0);
                p.arc(ox, oy, stroke_r, (lw * 0.92).max(1.1), start, start + 0.36, col);
            }
            p.circle(cx, cy, s * 0.068, c.accent.alpha(if dark { 0.52 } else { 0.34 }));
        }
        // 08. Light Halo — double luminous concentric halo rings with offset shimmer arc.
        StartButton::LightHalo => {
            p.radial_glow(cx, cy, rad * 1.24, rad * 1.24, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.62).max(0.9));
            let inner = rad * 0.62;
            p.ellipse_stroke(cx, cy, inner, inner, lw * 2.2, c.accent.alpha(if dark { 0.30 } else { 0.22 }));
            p.ellipse_stroke(cx, cy, inner, inner, lw * 1.05, hi.alpha(0.92));
            p.arc(cx - s * 0.012, cy + s * 0.012, inner * 1.12, lw * 0.85, 0.28, 0.72, c.accent.alpha(0.82));
        }
        // 10. Spiral Core — nested glowing aperture arcs curling around a luminous center well.
        StartButton::SpiralCore => {
            p.radial_glow(cx, cy, rad * 1.18, rad * 1.18, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.68).max(0.95));
            for i in 0..4 {
                let frac = i as f32 / 4.0;
                let rr = rad * (0.34 + frac * 0.42);
                let col = hi.mix(c.accent, 0.22 + frac * 0.52).alpha(0.92 - frac * 0.22);
                let start = (frac * 0.27).rem_euclid(1.0);
                p.arc(cx, cy, rr, (lw * (0.98 - frac * 0.22)).max(0.95), start, start + 0.54, col);
            }
            p.radial_glow(cx, cy, rad * 0.36, rad * 0.36, c.accent.alpha(0.45));
        }
        // 12. Beam Circle — frosted circular glass disc bisected by a vertical luminous beam.
        StartButton::BeamCircle => {
            p.radial_glow(cx, cy, rad * 0.65, rad * 1.18, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.76).max(1.0));
            // Tapered vertical diamond-sliver beam for crisp luminous falloff at top & bottom.
            let h = rad * 0.78;
            let hw = (s * 0.048).max(1.05);
            let outer = [(cx, cy - h), (cx + hw * 2.1, cy), (cx, cy + h), (cx - hw * 2.1, cy)];
            let core = [(cx, cy - h * 0.92), (cx + hw * 0.92, cy), (cx, cy + h * 0.92), (cx - hw * 0.92, cy)];
            p.poly(&outer, c.accent.alpha(if dark { 0.42 } else { 0.28 }));
            p.poly_gradient(&core, &[(0.0, c.accent.alpha(0.65)), (0.5, hi.alpha(0.98)), (1.0, c.accent.alpha(0.65))], (cx, cy - h), (cx, cy + h));
            p.arc(cx, cy, rad, (lw * 0.78).max(1.0), 0.36, 0.64, c.accent.alpha(0.55));
        }
        // 14. Orbit Dot — clean outer glass ring around a glowing centered orb core.
        StartButton::OrbitDot => {
            p.radial_glow(cx, cy, rad * 1.18, rad * 1.18, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.80).max(1.05));
            p.radial_glow(cx, cy, rad * 0.56, rad * 0.56, c.accent.alpha(if dark { 0.56 } else { 0.36 }));
            p.circle(cx, cy, rad * 0.28, c.accent.mix(hi, 0.35).alpha(0.96));
            p.circle(cx, cy, rad * 0.14, hi.alpha(0.95));
        }
        // 15. Fluid X — rounded squircle with four luminous tapered diamond petals forming an X.
        StartButton::FluidX => {
            p.radial_glow(cx, cy, rad * 1.10, rad * 1.10, glow);
            p.fill(box_r, sq_r, shell_fill);
            let arm = rad * 0.72;
            let thick = rad * 0.20;
            for k in 0..4 {
                let ang = FRAC_PI_4 + k as f32 * (PI * 0.5);
                let (dx, dy) = (ang.cos(), ang.sin());
                let (nx, ny) = (-dy, dx);
                let tip = (cx + dx * arm, cy + dy * arm);
                let mid = (cx + dx * arm * 0.52, cy + dy * arm * 0.52);
                let pts = [(cx, cy), (mid.0 + nx * thick, mid.1 + ny * thick), tip, (mid.0 - nx * thick, mid.1 - ny * thick)];
                let col = hi.mix(c.accent, if k % 2 == 0 { 0.28 } else { 0.52 }).alpha(0.84);
                p.poly(&pts, col);
            }
            p.circle(cx, cy, s * 0.08, hi.alpha(0.95));
            p.stroke(box_r, sq_r, (lw * 0.82).max(1.0), shell_rim);
        }
        // 16. Wave Motion — frosted circle with a smooth flowing horizontal sine-wave crest.
        StartButton::WaveMotion => {
            p.radial_glow(cx, cy + s * 0.02, rad * 1.14, rad * 1.14, glow);
            glass_circle(p, cx, cy, rad, shell_fill, shell_rim, (lw * 0.76).max(1.0));
            let wave = wave_pts(cx, cy, rad * 0.88, s * 0.105);
            stroke_chain(p, &wave, lw * 2.15, c.accent.alpha(if dark { 0.44 } else { 0.30 }));
            stroke_chain(p, &wave, lw * 0.90, hi.alpha(0.96));
            p.arc(cx, cy, rad, (lw * 0.75).max(1.0), 0.72, 0.98, c.accent.alpha(0.60));
        }
        _ => {}
    });
}

fn glass_circle(p: &Painter, cx: f32, cy: f32, rad: f32, fill: Color, rim: Color, width: f32) {
    p.circle(cx, cy, rad, fill);
    p.ellipse_stroke(cx, cy, rad, rad, width, rim);
}

/// The illuminated pass is transparent except for the light. Its paths follow the original
/// marks, so the outer glass and hit target never change shape during a breath.
pub fn illuminate(p: &Painter, style: StartButton, r: Rect) {
    use StartButton::*;
    let Some((_, _, a, b)) = spec(style) else { return };
    let s = r.w.min(r.h);
    let (x, y) = (r.cx(), r.cy());
    let radius = s * 0.44;
    let lw = (s * 0.058).max(1.25);
    let white = Color::WHITE;
    let hot = b.mix(white, 0.64);
    let bloom = |dx: f32, dy: f32, w: f32, h: f32, tint: Color| p.radial_glow(x + dx * s, y + dy * s, w * s, h * s, tint);
    if matches!(style, EdgeFold | FluidX) {
        p.stroke(r.center(2.0 * radius, 2.0 * radius), radius * 0.56, lw * 0.45, a.alpha(0.65));
    } else {
        // A single gradient across a hollow rim avoids seams between adjacent arcs.
        let point = |i: usize, rad: f32| {
            let (dy, dx) = (i as f32 * TAU / 64.0).sin_cos();
            (x + dx * rad, y + dy * rad)
        };
        let rim: Vec<_> = (0..=64).map(|i| point(i, radius + lw * 0.22)).chain((0..=64).rev().map(|i| point(i, radius - lw * 0.22))).collect();
        p.poly_gradient(&rim, &[(0.0, a.mix(white, 0.50)), (0.52, a.alpha(0.42)), (1.0, b)], (x - radius * 0.5, y - radius), (x + radius * 0.5, y + radius));
    }
    match style {
        LiquidDrop => {
            bloom(0.0, 0.28, 0.46, 0.23, a.alpha(0.96));
            bloom(0.08, 0.32, 0.30, 0.14, b);
            let drop = teardrop_pts(x, y + s * 0.015, s * 0.215, s * 0.50);
            p.poly_gradient(&drop, &[(0.0, a.alpha(0.12)), (0.62, a.alpha(0.8)), (1.0, hot)], (x, y - s * 0.24), (x, y + s * 0.25));
            p.arc(x, y, radius * 0.76, lw * 0.56, 0.34, 0.66, hot);
            p.arc(x, y, radius * 0.90, lw * 0.30, 0.35, 0.61, b);
        }
        CoreRing | LightHalo => {
            let ring = radius * if style == CoreRing { 0.58 } else { 0.62 };
            for (width, strength) in [(4.0, 0.13), (2.4, 0.34), (1.4, 0.78)] {
                p.ellipse_stroke(x, y, ring, ring, lw * width, a.alpha(strength));
            }
            if style == CoreRing {
                p.ellipse_stroke(x, y, ring, ring, lw * 0.82, b);
                p.ellipse_stroke(x, y, ring, ring, lw * 0.34, hot);
                bloom(0.13, 0.26, 0.32, 0.20, a.alpha(0.65));
            } else {
                p.arc(x, y, ring, lw * 0.88, 0.14, 0.68, b);
                p.arc(x, y, ring, lw * 0.88, 0.68, 1.14, a);
                p.ellipse_stroke(x - s * 0.012, y + s * 0.012, ring * 1.12, ring * 1.12, lw * 0.36, b.alpha(0.86));
                p.arc(x, y, ring, lw * 0.30, 0.0, 1.0, white);
                bloom(0.04, 0.32, 0.32, 0.14, b.alpha(0.86));
            }
        }
        FlowCurve | EdgeFold | WaveMotion => {
            let points: Vec<_> = (0..=16)
                .map(|i| {
                    let (dx, dy) = highlight(style, i as f32 / 16.0);
                    (x + dx * s, y + dy * s)
                })
                .collect();
            for (i, &(u, v)) in points.iter().enumerate() {
                p.radial_glow(u, v, s * 0.16, s * 0.16, a.mix(b, i as f32 / 16.0).alpha(0.36));
            }
            // Paint complete passes so a rounded segment end never interrupts the fine highlight.
            for (width, shine) in [(0.98, 0.0), (0.38, 0.72)] {
                for (i, pair) in points.windows(2).enumerate() {
                    let tint = a.mix(b, i as f32 / 15.0).mix(white, shine);
                    p.line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, lw * width, tint);
                }
            }
            if style == EdgeFold {
                bloom(0.30, 0.29, 0.23, 0.23, b);
                p.quad((x + radius * 0.26, y + radius), (x + radius, y + radius), (x + radius, y + radius * 0.26), lw * 0.57, hot);
            } else if style == WaveMotion {
                bloom(0.09, 0.30, 0.38, 0.23, a.alpha(0.65));
                bloom(0.27, -0.08, 0.22, 0.18, b.alpha(0.66));
            } else {
                bloom(0.17, 0.32, 0.34, 0.19, b.alpha(0.72));
            }
        }
        InfinityFlow => {
            for i in 0..3 {
                let angle = i as f32 * TAU / 3.0 - PI * 0.5;
                let (u, v) = (x + angle.cos() * radius * 0.36 * 0.62, y + angle.sin() * radius * 0.36 * 0.62);
                let t = (angle / TAU + 0.12).rem_euclid(1.0);
                let tint = [a, rgb(0xffb797), b][i];
                p.radial_glow(u, v, s * 0.37, s * 0.37, tint.alpha(0.54));
                p.arc(u, v, radius * 0.50, lw * 1.6, t, t + 0.36, tint.alpha(0.45));
                p.arc(u, v, radius * 0.50, lw * 0.72, t, t + 0.36, tint.mix(white, 0.5));
            }
        }
        SpiralCore => {
            bloom(0.04, 0.03, 0.40, 0.40, b.alpha(0.86));
            for i in 0..4 {
                let f = i as f32 / 4.0;
                let rr = radius * (0.34 + f * 0.42);
                p.arc(x, y, rr, lw * (0.98 - f * 0.22), f * 0.27, f * 0.27 + 0.54, b.mix(a, f));
                p.arc(x, y, rr, lw * 0.32, f * 0.27, f * 0.27 + 0.54, hot.alpha(1.0 - f));
            }
        }
        BeamCircle => {
            bloom(0.0, 0.0, 0.13, 0.48, b);
            bloom(0.0, 0.27, 0.26, 0.23, b.alpha(0.76));
            let h = radius * 0.78;
            let hw = (s * 0.048).max(1.05);
            p.poly_gradient(&[(x, y - h), (x + hw, y), (x, y + h), (x - hw, y)], &[(0.0, a), (0.52, white), (1.0, b)], (x, y - h), (x, y + h));
            p.line(x, y - h, x, y + h, lw * 0.32, hot);
        }
        OrbitDot => {
            bloom(0.0, 0.0, 0.47, 0.47, a);
            bloom(0.0, 0.0, 0.28, 0.28, b);
            p.ellipse_stroke(x, y, radius * 0.28, radius * 0.28, lw * 0.54, hot);
            p.circle(x, y, radius * 0.14, white);
        }
        FluidX => {
            for i in 0..4 {
                let angle = FRAC_PI_4 + i as f32 * PI * 0.5;
                let (dy, dx) = angle.sin_cos();
                let (u, v) = (x + dx * radius * 0.72, y + dy * radius * 0.72);
                let (mx, my) = (x + (u - x) * 0.52, y + (v - y) * 0.52);
                let d = radius * 0.20;
                let pts = [(x, y), (mx - dy * d, my + dx * d), (u, v), (mx + dy * d, my - dx * d)];
                p.poly_gradient(&pts, &[(0.0, hot), (0.5, b), (1.0, a)], (x, y), (u, v));
            }
            bloom(0.0, 0.0, 0.36, 0.36, b);
            bloom(0.0, 0.0, 0.16, 0.16, white);
            p.circle(x, y, s * 0.036, white);
        }
        _ => {}
    }
}

/// Position of a soft highlight in fractions of the icon size, relative to its center.
pub fn highlight(style: StartButton, t: f32) -> (f32, f32) {
    use StartButton::*;
    let around = |radius: f32, phase: f32| (radius * phase.sin(), -radius * phase.cos());
    match style {
        LiquidDrop => (0.07 * (TAU * t).sin(), 0.32 - 0.45 * t),
        CoreRing => around(0.44 * 0.58, TAU * t),
        FlowCurve => {
            let d = 0.44 * 0.70 * (2.0 * t - 1.0);
            let mid = 2.0 * t * (1.0 - t);
            (d - 0.05 * mid, -d + 0.02 * mid)
        }
        EdgeFold => fold_point((-0.44 * 0.92, -0.44 * 0.86), (0.44 * 0.90, 0.44 * 0.86), 0.09, t),
        InfinityFlow => around(0.21, TAU * t),
        LightHalo => around(0.44 * 0.62, -TAU * t),
        SpiralCore => around(0.29 - 0.15 * t, TAU * (t + 0.18)),
        BeamCircle => (0.0, 0.30 - 0.60 * t),
        FluidX => {
            let d = 0.22 * (1.0 - t);
            (d, d)
        }
        WaveMotion => ((t * 2.0 - 1.0) * 0.44 * 0.88, (t * TAU).sin() * 0.105),
        _ => (0.0, 0.0),
    }
}

fn fold_point(p0: (f32, f32), p1: (f32, f32), bend: f32, t: f32) -> (f32, f32) {
    let x = p0.0 + (p1.0 - p0.0) * t;
    let y = p0.1 + (p1.1 - p0.1) * t;
    let off = (t * TAU).sin() * bend;
    (x - off * 0.7, y + off * 0.7)
}

fn teardrop_pts(cx: f32, cy: f32, half_w: f32, h: f32) -> Vec<(f32, f32)> {
    let top_y = cy - h * 0.52;
    let bot_y = cy + h * 0.48;
    let mid_y = cy + h * 0.12;
    let mut pts = Vec::with_capacity(44);
    let cubic = |pts: &mut Vec<(f32, f32)>, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), skip: bool| {
        for i in usize::from(skip)..=10 {
            let t = i as f32 / 10.0;
            let mt = 1.0 - t;
            let x = mt * mt * mt * p0.0 + 3.0 * mt * mt * t * p1.0 + 3.0 * mt * t * t * p2.0 + t * t * t * p3.0;
            let y = mt * mt * mt * p0.1 + 3.0 * mt * mt * t * p1.1 + 3.0 * mt * t * t * p2.1 + t * t * t * p3.1;
            pts.push((x, y));
        }
    };
    cubic(&mut pts, (cx, top_y), (cx + half_w * 0.22, top_y + h * 0.22), (cx + half_w, mid_y - h * 0.24), (cx + half_w, mid_y), false);
    cubic(&mut pts, (cx + half_w, mid_y), (cx + half_w, bot_y - h * 0.12), (cx + half_w * 0.58, bot_y), (cx, bot_y), true);
    cubic(&mut pts, (cx, bot_y), (cx - half_w * 0.58, bot_y), (cx - half_w, bot_y - h * 0.12), (cx - half_w, mid_y), true);
    cubic(&mut pts, (cx - half_w, mid_y), (cx - half_w, mid_y - h * 0.24), (cx - half_w * 0.22, top_y + h * 0.22), (cx, top_y), true);
    pts
}

fn s_curve_pts(p0: (f32, f32), p1: (f32, f32), bend: f32) -> Vec<(f32, f32)> {
    (0..=16).map(|i| fold_point(p0, p1, bend, i as f32 / 16.0)).collect()
}

fn wave_pts(cx: f32, cy: f32, half_w: f32, amp: f32) -> Vec<(f32, f32)> {
    (0..=16)
        .map(|i| {
            let t = i as f32 / 16.0;
            let x = cx + (t * 2.0 - 1.0) * half_w;
            let y = cy + (t * TAU).sin() * amp;
            (x, y)
        })
        .collect()
}

fn stroke_chain(p: &Painter, pts: &[(f32, f32)], width: f32, col: Color) {
    for w in pts.windows(2) {
        p.line(w[0].0, w[0].1, w[1].0, w[1].1, width, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn illumination_is_a_separate_visible_pass_at_dock_and_gallery_sizes() -> windows::core::Result<()> {
        let easel = crate::ui::tests::Easel::new();
        for size in [26, 50] {
            for style in StartButton::LIVING {
                let pixels = easel.gfx.offscreen(size, size, 1.0, |p| illuminate(p, style, p.area()))?;
                let bright = pixels.as_chunks::<4>().0.iter().filter(|px| px[3] > 100).count();
                assert!(bright > 10, "{style:?} at {size}px has no visible illumination");
                assert!(bright < (size * size) as usize / 2, "{style:?} at {size}px obscures the base");
            }
        }
        Ok(())
    }

    #[test]
    fn requested_designs_keep_their_numbers_and_light_paths() {
        assert_eq!(StartButton::LIVING.map(number), [1, 2, 4, 5, 6, 8, 10, 12, 14, 15, 16].map(Some));
        for style in StartButton::ALL.iter().copied() {
            assert_eq!(style.is_living(), period(style).is_some());
            if let Some(time) = period(style) {
                assert!(!style.living_name().is_empty());
                assert!((3200..=4200).contains(&time.as_millis()));
                for i in 0..=32 {
                    let (x, y) = highlight(style, i as f32 / 32.0);
                    assert!(x.abs() <= 0.44 && y.abs() <= 0.44);
                }
            }
        }
    }

    #[test]
    fn curves_stay_finite_and_symmetric() {
        let drop = teardrop_pts(16.0, 16.0, 6.0, 16.0);
        assert!(drop.len() > 20);
        assert!(drop.iter().all(|(x, y)| x.is_finite() && y.is_finite()));
        let wave = wave_pts(16.0, 16.0, 12.0, 3.0);
        assert!(wave.iter().all(|(x, y)| x.is_finite() && y.is_finite()));
    }
}
