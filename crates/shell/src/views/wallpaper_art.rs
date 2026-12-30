//! Artistic & nature-born procedural Smart Living Wallpapers rendered natively on Direct2D.
//! - `SakuraSpirit`: weeping sakura tree drops luminous petals that swirl and give birth to a
//!   silhouetted anime girl with wind-swept hair, then dissolve back into blossoms on the wind.
//! - `StarlitSwing`: towering moonlit willow tree with a silhouetted anime girl swinging gently
//!   on a rope swing as fireflies drift up from the meadow.
//! - `TwilightRooftop`: lo-fi anime girl with headphones on a rooftop railing overlooking bokeh
//!   city lights and a glowing distant commuter train.
//! - `CoastalTrain`: glassy ocean reflecting twilight clouds & stars with a warm-lit train
//!   gliding smoothly across elevated sea tracks.
//! - `KoiPond`: serene overhead pond with undulating glowing koi fish, floating lotus pads,
//!   and music-reactive concentric ripples.
//! - `MushroomGrove`: miniature insect-perspective beneath giant bioluminescent mushrooms where
//!   falling leaves & spores coalesce into a tiny glowing forest spirit.
use super::wallpaper::{hash, mix, DrawCtx};
use smooth_compose::Painter;
use smooth_core::color::{rgb, Color};
use smooth_core::{rect, Rect};
use std::f32::consts::{PI, TAU};

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 7. Sakura Spirit — sweeping cherry tree on a twilight hilltop; glowing petals fall,
///    spiral into a radiant vortex, give birth to a silhouetted anime girl, linger softly,
///    and dissolve back into rising blossoms.
pub(super) fn draw_sakura_spirit(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.030;
    let py = d.mouse.1 * h * 0.020;

    // 1. Dreamy Makoto Shinkai horizon glow & soft sky clouds.
    let horizon_y = a.y + h * 0.72 + py * 0.25;
    let sun_glow = if d.pal.dark { rgb(0xf472b6) } else { rgb(0xfda4af) };
    let warm_core = if d.pal.dark { rgb(0xfde68a) } else { rgb(0xfff1f2) };
    p.radial_glow(a.x + w * 0.62 + px * 0.2, horizon_y, w * 0.56, h * 0.44, sun_glow.alpha(if d.pal.dark { 0.34 } else { 0.60 }));
    p.radial_glow(a.x + w * 0.62 + px * 0.2, horizon_y - h * 0.04, w * 0.30, h * 0.26, warm_core.alpha(if d.pal.dark { 0.22 } else { 0.55 }));

    // Subtle upper-sky stars in dark/twilight palettes.
    if d.pal.dark {
        let stars = if d.preview { 14 } else { (26.0 + d.density * 28.0).round() as u32 };
        for i in 0..stars {
            let sx = a.x + hash(i * 41 + 3) * w + px * 0.12;
            let sy = a.y + hash(i * 67 + 9) * h * 0.48 + py * 0.1;
            let tw = 0.35 + 0.65 * (d.t * (0.9 + hash(i * 19 + 1) * 1.4) + i as f32).sin().abs();
            let sr = if d.preview { 0.9 } else { 1.1 + hash(i * 23 + 7) * 1.0 };
            p.circle(sx, sy, sr, Color::WHITE.alpha(tw * 0.65));
        }
    }

    // Soft feathered twilight clouds.
    let clouds = if d.preview { 2 } else { 4 };
    for i in 0..clouds {
        let u = (hash(i * 37 + 5) + d.t * (0.005 + i as f32 * 0.0015)).rem_euclid(1.35) - 0.17;
        let cx = a.x + u * w + px * 0.28;
        let cy = a.y + (0.22 + hash(i * 53 + 11) * 0.28) * h + py * 0.22;
        let cw = w * (0.17 + hash(i * 17 + 7) * 0.10);
        let ch = cw * 0.26;
        let col = if d.pal.dark { mix(d.pal.primary, rgb(0xf472b6), 0.45).alpha(0.16) } else { Color::WHITE.alpha(0.62) };
        p.radial_glow(cx, cy, cw, ch, col);
        p.radial_glow(cx + cw * 0.34, cy + ch * 0.12, cw * 0.62, ch * 0.72, col);
    }

    // 2. Layered grassy hilltops framing the bottom.
    let hill_far = if d.pal.dark { mix(d.pal.bg_top, rgb(0x281b38), 0.62) } else { mix(d.pal.primary, rgb(0x7e4d6c), 0.42) };
    let hill_near = if d.pal.dark { rgb(0x130d1d) } else { rgb(0x2e1c33) };
    let mut far_pts = Vec::with_capacity(28);
    far_pts.push((a.x - 4.0, a.bottom() + 4.0));
    for i in 0..=24 {
        let u = i as f32 / 24.0;
        let y = a.y + h * (0.74 + (u * PI * 1.15 + 0.5).sin() * 0.045 + (u * 2.8).cos() * 0.015) + py * 0.38;
        far_pts.push((a.x + u * w + px * 0.35, y));
    }
    far_pts.push((a.right() + 4.0, a.bottom() + 4.0));
    p.poly(&far_pts, hill_far.alpha(0.68));

    let mut near_pts = Vec::with_capacity(30);
    near_pts.push((a.x - 4.0, a.bottom() + 4.0));
    for i in 0..=26 {
        let u = i as f32 / 26.0;
        let crest = 0.80 - ((u - 0.52) * 1.4).cos().max(0.0) * 0.065 - (1.0 - u) * 0.04;
        let y = a.y + h * crest + py * 0.65;
        near_pts.push((a.x + u * w + px * 0.6, y));
    }
    near_pts.push((a.right() + 4.0, a.bottom() + 4.0));
    p.poly_gradient(&near_pts, &[(0.0, hill_near.alpha(0.95)), (1.0, mix(hill_near, rgb(0x06040b), 0.7))], (a.cx(), a.y + h * 0.70), (a.cx(), a.bottom()));

    // 3. Sweeping weeping sakura tree on the left curving gracefully over the hilltop.
    let sway = (d.t * 0.85).sin() * h * 0.012;
    let tree_col = if d.pal.dark { rgb(0x160f21) } else { rgb(0x2d1b2e) };
    let trunk_base = (a.x + w * 0.14 + px * 0.72, a.y + h * 0.84 + py * 0.65);
    let trunk_mid = (a.x + w * 0.19 + px * 0.72, a.y + h * 0.48 + py * 0.58);
    let trunk_top = (a.x + w * 0.34 + px * 0.72, a.y + h * 0.25 + sway * 0.4 + py * 0.52);

    // Tapered organic trunk polygon.
    let tw = if d.preview { w * 0.045 } else { w * 0.036 };
    let trunk = [
        (trunk_base.0 - tw * 0.85, trunk_base.1 + h * 0.06),
        (trunk_mid.0 - tw * 0.44, trunk_mid.1),
        (trunk_top.0 - tw * 0.16, trunk_top.1),
        (trunk_top.0 + tw * 0.14, trunk_top.1 + tw * 0.14),
        (trunk_mid.0 + tw * 0.46, trunk_mid.1 + tw * 0.25),
        (trunk_base.0 + tw * 1.15, trunk_base.1 + h * 0.06),
    ];
    p.poly(&trunk, tree_col);

    // Sweeping canopy boughs extending rightward over the birth clearing.
    let b1_end = (a.x + w * 0.56 + px * 0.72, a.y + h * 0.29 + sway + py * 0.52);
    let b2_end = (a.x + w * 0.46 + px * 0.72, a.y + h * 0.14 + sway * 0.7 + py * 0.50);
    let b3_end = (a.x + w * 0.03 + px * 0.72, a.y + h * 0.24 + sway * 0.6 + py * 0.52);
    let bw = if d.preview { 2.8 } else { 5.8 };
    p.quad(trunk_top, (a.x + w * 0.45 + px * 0.72, a.y + h * 0.20 + sway * 0.5 + py * 0.52), b1_end, bw, tree_col);
    p.quad(trunk_top, (a.x + w * 0.39 + px * 0.72, a.y + h * 0.16 + sway * 0.4 + py * 0.50), b2_end, bw * 0.72, tree_col);
    p.quad(trunk_mid, (a.x + w * 0.11 + px * 0.72, a.y + h * 0.30 + py * 0.52), b3_end, bw * 0.82, tree_col);

    // Layered lush sakura canopy foliage clusters (deep rose-plum depth + glowing sakura blooms + backlit tips).
    let blossom_clusters =
        [(0.08, 0.23, 0.13, 0.085), (0.18, 0.17, 0.15, 0.095), (0.31, 0.14, 0.16, 0.095), (0.43, 0.18, 0.14, 0.085), (0.53, 0.27, 0.11, 0.070), (0.26, 0.27, 0.12, 0.075), (0.39, 0.26, 0.11, 0.068)];
    let shadow_blossom = if d.pal.dark { rgb(0x3b1838) } else { rgb(0x83385b) };
    let mid_blossom = if d.pal.dark { rgb(0x9d3c6e) } else { rgb(0xf472b6) };
    let hi_blossom = if d.pal.dark { rgb(0xfbcfe8) } else { rgb(0xfff1f5) };
    for (idx, &(ux, uy, rx, ry)) in blossom_clusters.iter().enumerate() {
        let bx = a.x + ux * w + px * 0.72 + (d.t * 0.55 + idx as f32).sin() * w * 0.004;
        let by = a.y + uy * h + sway * (0.4 + idx as f32 * 0.08) + py * 0.52;
        p.radial_glow(bx, by, w * rx * 1.25, h * ry * 1.25, rgb(0xf472b6).alpha(if d.pal.dark { 0.34 } else { 0.45 }));
        for puff in 0..7 {
            let ang = puff as f32 * (TAU / 7.0) + idx as f32 * 0.7;
            let dist = 0.28 + hash(idx as u32 * 29 + puff * 11) * 0.42;
            let px_o = bx + ang.cos() * w * rx * dist;
            let py_o = by + ang.sin() * h * ry * dist;
            let prx = w * rx * (0.36 + hash(idx as u32 * 17 + puff * 7) * 0.20);
            let pry = h * ry * (0.38 + hash(idx as u32 * 23 + puff * 5) * 0.20);
            p.ellipse(px_o, py_o + pry * 0.18, prx, pry, shadow_blossom.alpha(if d.pal.dark { 0.62 } else { 0.34 }));
            p.ellipse(px_o, py_o, prx * 0.88, pry * 0.84, mid_blossom.alpha(if d.pal.dark { 0.54 } else { 0.60 }));
            p.ellipse(px_o + prx * 0.16, py_o - pry * 0.18, prx * 0.48, pry * 0.42, hi_blossom.alpha(if d.pal.dark { 0.32 } else { 0.58 }));
        }
    }

    // 4. PETAL-BORN ANIME GIRL CYCLE (24s meditative storytelling loop; frozen at peak beauty in preview).
    let raw_phase = if d.preview { 0.52 } else { (d.t / 24.0).rem_euclid(1.0) };
    // Music keeps her materialized slightly longer and boosts her petal aura.
    let dissolve_start = (0.76 + d.energy * 0.08).min(0.84);
    let presence = smoothstep(0.24, 0.42, raw_phase) * (1.0 - smoothstep(dissolve_start, 0.94, raw_phase));
    let gather_glow = smoothstep(0.08, 0.34, raw_phase) * (1.0 - smoothstep(0.46, 0.74, raw_phase));

    let gx = a.x + w * 0.63 + px * 0.75;
    let gy = a.y + h * 0.765 + py * 0.65;
    let fig_h = h * 0.31;

    // Radiant coalescence bloom beneath the cherry bough.
    if gather_glow > 0.01 || presence > 0.01 {
        let glow_strength = (gather_glow * 0.55 + presence * (0.36 + d.energy * 0.24)).min(0.95);
        p.radial_glow(gx, gy - fig_h * 0.52, fig_h * 0.75, fig_h * 0.90, rgb(0xf9a8d4).alpha(glow_strength * 0.48));
        p.radial_glow(gx, gy - fig_h * 0.54, fig_h * 0.38, fig_h * 0.52, warm_core.alpha(glow_strength * 0.42));
    }

    // Phase A: Luminous petals detaching from the cherry tree and spiraling into her birth point!
    let gather_t = (raw_phase / 0.44).clamp(0.0, 1.0);
    if raw_phase < 0.54 {
        let count = if d.preview { 14 } else { (26.0 + d.density * 18.0).round() as u32 };
        for i in 0..count {
            let delay = hash(i * 31 + 7) * 0.36;
            let u = ((gather_t - delay) / (1.0 - delay)).clamp(0.0, 1.0);
            if u <= 0.0 || u >= 0.99 {
                continue;
            }
            let start_x = b1_end.0 - hash(i * 19 + 3) * w * 0.22;
            let start_y = b1_end.1 + (hash(i * 43 + 5) - 0.5) * h * 0.08;
            let target_x = gx + (hash(i * 11 + 2) - 0.5) * fig_h * 0.28;
            let target_y = gy - hash(i * 29 + 1) * fig_h * 0.92;
            let spiral_r = (1.0 - u) * fig_h * (0.28 + 0.35 * (u * PI).sin());
            let ang = u * TAU * 1.85 + i as f32 * 0.65;
            let x = start_x + (target_x - start_x) * smoothstep(0.0, 1.0, u) + ang.cos() * spiral_r;
            let y = start_y + (target_y - start_y) * smoothstep(0.0, 1.0, u) + ang.sin() * spiral_r * 0.35;
            let alpha = (u * 3.0).min(1.0) * (1.0 - smoothstep(0.84, 1.0, u));
            let pr = if d.preview { 2.1 } else { 4.2 + hash(i * 7 + 1) * 2.5 };
            p.radial_glow(x, y, pr * 2.6, pr * 2.6, rgb(0xf472b6).alpha(alpha * 0.32));
            p.transformed((x, y), (x, y), 1.0, 1.0, ang, |p| {
                p.ellipse(x, y, pr, pr * 0.52, rgb(0xfbcfe8).alpha(alpha * 0.92));
            });
        }
    }

    // Phase B: Materialized silhouetted anime girl with wind-swept hair, flowing dress & raised hand.
    if presence > 0.02 {
        draw_anime_girl_standing(p, gx, gy, fig_h, d.t, presence, d.energy, d.pal.dark);
    }

    // Phase C: Dissolving back into a sweeping burst of rising luminous sakura petals!
    if raw_phase > dissolve_start - 0.04 {
        let diss_t = ((raw_phase - (dissolve_start - 0.04)) / (1.0 - (dissolve_start - 0.04))).clamp(0.0, 1.0);
        let count = if d.preview { 12 } else { (32.0 + d.density * 22.0).round() as u32 };
        for i in 0..count {
            let delay = hash(i * 53 + 11) * 0.28;
            let u = ((diss_t - delay) / (1.0 - delay)).clamp(0.0, 1.0);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let ox = gx + (hash(i * 17 + 3) - 0.5) * fig_h * 0.34;
            let oy = gy - hash(i * 23 + 9) * fig_h * 0.96;
            let lift = smoothstep(0.0, 1.0, u);
            let x = ox + lift * w * (0.16 + hash(i * 41 + 2) * 0.24) + (u * 5.0 + i as f32).sin() * fig_h * 0.09;
            let y = oy - lift * h * (0.28 + hash(i * 61 + 5) * 0.34);
            let alpha = (u * 5.0).min(1.0) * (1.0 - smoothstep(0.65, 1.0, u));
            let pr = if d.preview { 2.0 } else { 4.4 + hash(i * 13 + 4) * 2.8 };
            p.radial_glow(x, y, pr * 2.5, pr * 2.5, rgb(0xf9a8d4).alpha(alpha * 0.35));
            p.transformed((x, y), (x, y), 1.0, 1.0, d.t * 1.4 + i as f32, |p| {
                p.ellipse(x, y, pr, pr * 0.52, rgb(0xffe4e6).alpha(alpha * 0.90));
            });
        }
    }

    // Continuous ambient drifting petals & golden fireflies across the scene.
    let ambient = if d.preview { 10 } else { (22.0 + d.density * 26.0).round() as u32 };
    for i in 0..ambient {
        let prog = (hash(i * 67 + 1) + d.t * (0.025 + hash(i * 29 + 3) * 0.03)).rem_euclid(1.16);
        let x = a.x + ((hash(i * 43 + 7) + prog * 0.42 + (d.t * 0.9 + i as f32).sin() * 0.025).rem_euclid(1.14) - 0.07) * w + px * 0.8;
        let y = a.y + (prog - 0.06) * h + py * 0.6;
        let pr = if d.preview { 1.8 } else { 3.5 + hash(i * 13 + 2) * 2.2 };
        let col = if i % 4 == 0 { rgb(0xfde68a) } else { rgb(0xf9a8d4) };
        p.transformed((x, y), (x, y), 1.0, 1.0, d.t + i as f32 * 1.1, |p| {
            p.ellipse(x, y, pr, pr * 0.50, col.alpha(0.65));
        });
    }
}

/// Graceful backlit anime girl silhouette standing beneath the sakura tree with flowing wind-swept hair.
#[allow(clippy::too_many_arguments)]
fn draw_anime_girl_standing(p: &mut Painter, gx: f32, gy: f32, fh: f32, t: f32, presence: f32, energy: f32, dark: bool) {
    let breeze = (t * 1.35).sin() * fh * (0.042 + energy * 0.025);
    let breeze2 = (t * 2.0 + 1.1).sin() * fh * (0.032 + energy * 0.02);
    let sil = if dark { rgb(0x130b1d) } else { rgb(0x28172f) }.alpha(presence * 0.96);
    let hair_hi = mix(sil, rgb(0xf472b6).alpha(presence * 0.85), 0.24);
    let rim = rgb(0xfbcfe8).alpha(presence * (0.55 + energy * 0.25));

    let head_r = fh * 0.078;
    let head = (gx - fh * 0.012, gy - fh * 0.84 + (t * 1.1).sin() * fh * 0.005);
    let neck = (head.0 + fh * 0.004, head.1 + head_r * 1.05);
    let waist = (gx, gy - fh * 0.52);

    // Sculpted sweeping anime hair cape (smooth tapered polygon curving organically in the breeze).
    let hair_cape = [
        (head.0 - head_r * 0.55, head.1 - head_r * 0.78),
        (head.0 + head_r * 0.42, head.1 - head_r * 0.92),
        (head.0 + fh * 0.15, head.1 - fh * 0.02 + breeze * 0.35),
        (head.0 + fh * 0.30 + breeze * 0.9, head.1 + fh * 0.14 + breeze * 0.55),
        (head.0 + fh * 0.36 + breeze * 1.1, head.1 + fh * 0.26 + breeze2),
        (head.0 + fh * 0.24 + breeze * 0.8, head.1 + fh * 0.29 + breeze * 0.6),
        (head.0 + fh * 0.29 + breeze, head.1 + fh * 0.38 + breeze2 * 0.8),
        (head.0 + fh * 0.15 + breeze * 0.6, head.1 + fh * 0.35),
        (head.0 + fh * 0.08 + breeze * 0.3, head.1 + fh * 0.28),
        (head.0 - head_r * 0.45, head.1 + head_r * 0.95),
    ];
    p.poly_gradient(&hair_cape, &[(0.0, sil), (1.0, hair_hi)], (head.0, head.1), (head.0 + fh * 0.34, head.1 + fh * 0.34));
    // Soft side bangs framing her cheek silhouette.
    let bangs = [
        (head.0 - head_r * 0.65, head.1 - head_r * 0.65),
        (head.0 - head_r * 1.08, head.1 + head_r * 0.35),
        (head.0 - head_r * 0.72, head.1 + head_r * 1.10),
        (head.0 - head_r * 0.35, head.1 + head_r * 0.45),
    ];
    p.poly(&bangs, sil);

    // Slender legs gracefully tapered into the hillside shadow.
    let leg_w = (fh * 0.024).max(1.3);
    p.line(waist.0 - fh * 0.020, gy - fh * 0.16, gx - fh * 0.032, gy + fh * 0.02, leg_w, sil);
    p.line(waist.0 + fh * 0.022, gy - fh * 0.16, gx + fh * 0.036, gy + fh * 0.02, leg_w, sil);

    // Flowing pleated anime sundress/kimono billowing softly rightward in the breeze.
    let skirt_shift = fh * 0.08 + breeze * 0.70;
    let dress = [
        (neck.0 - fh * 0.052, neck.1 + fh * 0.028),
        (neck.0 + fh * 0.052, neck.1 + fh * 0.028),
        (waist.0 + fh * 0.044, waist.1),
        (gx + fh * 0.19 + skirt_shift, gy - fh * 0.12 + breeze2 * 0.3),
        (gx + fh * 0.07 + skirt_shift * 0.55, gy - fh * 0.08),
        (gx - fh * 0.04 + skirt_shift * 0.25, gy - fh * 0.10),
        (gx - fh * 0.12 + skirt_shift * 0.15, gy - fh * 0.12),
        (waist.0 - fh * 0.042, waist.1),
    ];
    p.poly_gradient(&dress, &[(0.0, sil), (1.0, mix(sil, rgb(0xf472b6).alpha(presence * 0.75), 0.26))], (gx, neck.1), (gx + skirt_shift, gy - fh * 0.08));

    // Graceful raised left arm reaching gently upward toward a floating glowing sakura petal.
    let shoulder_l = (neck.0 - fh * 0.044, neck.1 + fh * 0.040);
    let elbow_l = (shoulder_l.0 - fh * 0.085, shoulder_l.1 - fh * 0.025);
    let hand_l = (elbow_l.0 - fh * 0.065, elbow_l.1 - fh * 0.095 + (t * 1.4).sin() * fh * 0.012);
    let arm_w = (fh * 0.020).max(1.2);
    p.quad(shoulder_l, elbow_l, hand_l, arm_w, sil);
    p.radial_glow(hand_l.0 - fh * 0.01, hand_l.1 - fh * 0.032, fh * 0.065, fh * 0.065, rgb(0xfde68a).alpha(presence * 0.62));
    p.circle(hand_l.0 - fh * 0.01, hand_l.1 - fh * 0.032, (fh * 0.014).max(1.2), Color::WHITE.alpha(presence * 0.92));

    // Fluttering waist ribbon trailing gently with the wind.
    p.quad(
        (waist.0 + fh * 0.03, waist.1 + fh * 0.01),
        (waist.0 + fh * 0.15, waist.1 + fh * 0.06 + breeze),
        (waist.0 + fh * 0.27 + breeze * 0.85, waist.1 + fh * 0.15 + breeze2),
        (fh * 0.015).max(1.0),
        rgb(0xf9a8d4).alpha(presence * 0.76),
    );

    // Delicate neck & oval anime head silhouette with backlit crescent rim.
    p.line(neck.0, neck.1 - fh * 0.015, neck.0, neck.1 + fh * 0.04, (fh * 0.026).max(1.3), sil);
    p.ellipse(head.0 - head_r * 0.08, head.1 - head_r * 0.04, head_r * 0.96, head_r * 1.06, rim.alpha(presence * 0.44));
    p.ellipse(head.0, head.1, head_r * 0.92, head_r * 1.02, sil);
}

/// 8. Starlit Swing — giant moonlit willow tree with a silhouetted anime girl gently swinging
///    on a rope swing above a firefly meadow.
pub(super) fn draw_starlit_swing(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.028;
    let py = d.mouse.1 * h * 0.020;

    // 1. Huge luminous moon + atmospheric halos + twinkling starfield.
    let moon_x = a.x + w * 0.66 + px * 0.18;
    let moon_y = a.y + h * 0.34 + py * 0.14;
    let moon_r = h.min(w) * 0.175;
    let moon_glow = if d.pal.dark { rgb(0xe0f2fe) } else { rgb(0xfef3c7) };
    p.radial_glow(moon_x, moon_y, moon_r * 3.8, moon_r * 3.5, d.pal.primary.alpha(if d.pal.dark { 0.24 } else { 0.32 }));
    p.radial_glow(moon_x, moon_y, moon_r * 2.1, moon_r * 2.1, moon_glow.alpha(if d.pal.dark { 0.34 } else { 0.62 }));
    p.circle(moon_x, moon_y, moon_r, rgb(0xfffbeb).alpha(0.95));
    // Soft moon craters / lunar texture glow.
    p.radial_glow(moon_x - moon_r * 0.24, moon_y - moon_r * 0.16, moon_r * 0.36, moon_r * 0.32, d.pal.bg_top.alpha(0.10));
    p.radial_glow(moon_x + moon_r * 0.28, moon_y + moon_r * 0.22, moon_r * 0.28, moon_r * 0.24, d.pal.bg_top.alpha(0.08));

    // Twinkling stars.
    let stars = if d.preview { 18 } else { (40.0 + d.density * 48.0).round() as u32 };
    for i in 0..stars {
        let sx = a.x + hash(i * 47 + 5) * w + px * 0.10;
        let sy = a.y + hash(i * 71 + 13) * h * 0.68 + py * 0.08;
        if (sx - moon_x).hypot(sy - moon_y) < moon_r * 1.15 {
            continue;
        }
        let tw = 0.35 + 0.65 * (d.t * (0.8 + hash(i * 23 + 3) * 1.5) + i as f32).sin().abs();
        let sr = if d.preview { 0.9 } else { 1.0 + hash(i * 17 + 2) * 1.2 };
        p.circle(sx, sy, sr, Color::WHITE.alpha(tw * if d.pal.dark { 0.85 } else { 0.55 }));
    }

    // 2. Silhouetted hill slope on the left rising under the giant willow tree.
    let sil = if d.pal.dark { rgb(0x0b0f1c) } else { rgb(0x1f2538) };
    let mut hill = Vec::with_capacity(28);
    hill.push((a.x - 4.0, a.bottom() + 4.0));
    for i in 0..=24 {
        let u = i as f32 / 24.0;
        let slope = 0.72 + smoothstep(0.0, 0.75, u) * 0.17 + (u * 3.8).sin() * 0.015;
        hill.push((a.x + u * w + px * 0.55, a.y + h * slope + py * 0.55));
    }
    hill.push((a.right() + 4.0, a.bottom() + 4.0));
    p.poly_gradient(&hill, &[(0.0, sil), (1.0, rgb(0x05070e))], (a.cx(), a.y + h * 0.72), (a.cx(), a.bottom()));

    // 3. Monumental ancient willow tree arching over the glowing moon.
    let sway = (d.t * 0.7).sin() * h * 0.010;
    let tx0 = a.x + w * 0.18 + px * 0.68;
    let ty0 = a.y + h * 0.80 + py * 0.55;
    let tx1 = a.x + w * 0.25 + px * 0.68;
    let ty1 = a.y + h * 0.24 + py * 0.45;
    let tw = if d.preview { w * 0.062 } else { w * 0.048 };
    let trunk = [
        (tx0 - tw * 0.9, ty0 + h * 0.12),
        (tx0 - tw * 0.35, a.y + h * 0.50 + py * 0.50),
        (tx1 - tw * 0.22, ty1),
        (tx1 + tw * 0.26, ty1 + tw * 0.18),
        (tx0 + tw * 0.55, a.y + h * 0.54 + py * 0.50),
        (tx0 + tw * 1.25, ty0 + h * 0.12),
    ];
    p.poly(&trunk, sil);

    // Grand horizontal bough extending right across the giant moon (anchor for the rope swing!).
    let bough_end = (a.x + w * 0.78 + px * 0.68, a.y + h * 0.24 + sway + py * 0.45);
    let bough_ctrl = (a.x + w * 0.48 + px * 0.68, a.y + h * 0.14 + sway * 0.4 + py * 0.45);
    p.quad((tx1, ty1 + tw * 0.12), bough_ctrl, bough_end, if d.preview { 3.5 } else { 7.8 }, sil);
    p.quad((tx1, ty1 + tw * 0.05), (a.x + w * 0.10 + px * 0.68, a.y + h * 0.12 + py * 0.45), (a.x - w * 0.04 + px * 0.68, a.y + h * 0.26 + sway + py * 0.45), if d.preview { 2.8 } else { 6.0 }, sil);

    // Canopy foliage clouds & gently swaying hanging willow strands.
    for &(ux, uy, rx, ry) in &[(0.12, 0.14, 0.16, 0.11), (0.28, 0.12, 0.18, 0.12), (0.45, 0.14, 0.15, 0.10), (0.64, 0.18, 0.13, 0.085)] {
        p.ellipse(a.x + ux * w + px * 0.68, a.y + uy * h + sway * 0.3 + py * 0.45, w * rx, h * ry, sil.alpha(0.95));
    }
    let vines = if d.preview { 8 } else { 18 };
    for i in 0..vines {
        let u = 0.04 + (i as f32 / vines as f32) * 0.40;
        let vx = a.x + u * w + px * 0.68;
        let vy = a.y + (0.15 + (u - 0.24).abs() * 0.12) * h + py * 0.45;
        let vlen = h * (0.14 + hash(i * 31 + 7) * 0.22);
        let vw = (d.t * 1.1 + i as f32 * 0.7).sin() * w * (0.012 + d.energy * 0.008);
        p.quad((vx, vy), (vx + vw * 0.5, vy + vlen * 0.55), (vx + vw, vy + vlen), if d.preview { 1.0 } else { 1.8 }, sil.alpha(0.76));
    }

    // 4. PENDULUM ROPE SWING + SEATED ANIME GIRL silhouetted against the giant glowing moon!
    let pivot_x = a.x + w * 0.56 + px * 0.68;
    let pivot_y = a.y + h * 0.195 + sway * 0.55 + py * 0.45;
    let rope_len = h * 0.43;
    let swing_ang = if d.preview { 0.22 } else { (d.t * 0.92).sin() * (0.27 + d.energy * 0.09) };
    let lag_ang = if d.preview { 0.10 } else { (d.t * 0.92 - 0.35).sin() * (0.30 + d.energy * 0.10) };

    let seat_x = pivot_x + swing_ang.sin() * rope_len;
    let seat_y = pivot_y + swing_ang.cos() * rope_len;
    let rope_sep = (h * 0.016).max(2.0);
    let rope_w = if d.preview { 1.0 } else { 1.8 };
    p.line(pivot_x - rope_sep * 0.6, pivot_y, seat_x - rope_sep, seat_y, rope_w, sil.alpha(0.90));
    p.line(pivot_x + rope_sep * 0.6, pivot_y, seat_x + rope_sep, seat_y, rope_w, sil.alpha(0.90));

    // Seated anime girl silhouette rotated naturally along the pendulum tangent.
    let gh = h * 0.175;
    let rim = moon_glow.alpha(0.42);
    p.transformed((seat_x, seat_y), (seat_x, seat_y), 1.0, 1.0, -swing_ang * 0.75, |p| {
        // Wooden swing plank.
        p.fill(rect(seat_x - gh * 0.22, seat_y - gh * 0.03, gh * 0.44, gh * 0.06), 2.0, sil);
        // Legs extending forward playfully.
        let leg_kick = (lag_ang - swing_ang) * gh * 0.65;
        let knee = (seat_x + gh * 0.22, seat_y + gh * 0.06);
        let foot = (knee.0 + gh * 0.12 + leg_kick, knee.1 + gh * 0.24);
        p.quad((seat_x + gh * 0.04, seat_y), knee, foot, (gh * 0.085).max(1.8), sil);
        // Seated torso & billowing skirt.
        let skirt = [
            (seat_x - gh * 0.14, seat_y - gh * 0.06),
            (seat_x + gh * 0.12, seat_y - gh * 0.08),
            (seat_x + gh * 0.24, seat_y + gh * 0.08),
            (seat_x - gh * 0.26 - (swing_ang * gh * 0.35), seat_y + gh * 0.14),
        ];
        p.poly(&skirt, sil);
        // Slender torso leaning slightly back against the ropes.
        let shoulder = (seat_x - gh * 0.10, seat_y - gh * 0.46);
        let head = (shoulder.0 - gh * 0.02, shoulder.1 - gh * 0.20);
        p.line(seat_x - gh * 0.04, seat_y - gh * 0.05, shoulder.0, shoulder.1, (gh * 0.17).max(3.0), sil);
        // Arm reaching forward to hold the rope.
        p.line(shoulder.0 + gh * 0.04, shoulder.1 + gh * 0.05, seat_x + gh * 0.04, seat_y - gh * 0.34, (gh * 0.055).max(1.3), sil);
        // Wind-trailing sculpted hair cape reacting gracefully to the swing's momentum!
        let hair_trail = -(swing_ang * 1.3 + (lag_ang - swing_ang) * 1.1) * gh * 0.55 - gh * 0.28;
        let hair_poly = [
            (head.0 - gh * 0.06, head.1 - gh * 0.11),
            (head.0 + gh * 0.08, head.1 - gh * 0.10),
            (head.0 + hair_trail * 0.55, head.1 + gh * 0.08),
            (head.0 + hair_trail * 1.05, head.1 + gh * 0.26),
            (head.0 + hair_trail * 0.75, head.1 + gh * 0.32),
            (head.0 + hair_trail * 0.35, head.1 + gh * 0.22),
            (head.0 - gh * 0.09, head.1 + gh * 0.10),
        ];
        p.poly(&hair_poly, sil);
        // Oval anime head with crisp moonlit rim glow.
        p.ellipse(head.0 + gh * 0.02, head.1, gh * 0.125, gh * 0.135, rim);
        p.ellipse(head.0, head.1, gh * 0.118, gh * 0.128, sil);
    });

    // 5. Golden fireflies rising gently from the meadow grass.
    let bugs = if d.preview { 8 } else { (16.0 + d.density * 26.0).round() as u32 };
    for i in 0..bugs {
        let sx = hash(i * 41 + 9);
        let sy = 0.48 + hash(i * 59 + 3) * 0.42;
        let ph = d.t * (0.55 + hash(i * 19 + 5) * 0.75) + i as f32 * 1.9;
        let x = a.x + (sx + (ph * 0.65).sin() * 0.04) * w + px * 0.75;
        let y = a.y + (sy - ((d.t * 0.02 + hash(i * 11 + 2)).rem_euclid(0.32))) * h + py * 0.6;
        let pulse = (0.35 + 0.65 * (ph * 1.5).sin().abs() + d.energy * 0.45).min(1.0);
        let r = if d.preview { 1.4 } else { 2.3 * (0.7 + hash(i * 29 + 7) * 0.6) };
        p.radial_glow(x, y, r * 4.8, r * 4.8, rgb(0xfef08a).alpha(pulse * 0.52));
        p.circle(x, y, r, Color::WHITE.alpha(pulse * 0.90));
    }
}

/// 9. Twilight Rooftop — lo-fi anime girl with headphones overlooking bokeh city lights
///    and a glowing commuter train gliding across a distant bridge.
pub(super) fn draw_twilight_rooftop(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.030;
    let py = d.mouse.1 * h * 0.020;

    // 1. Sunset-to-neon twilight horizon glow & drifting clouds.
    let horizon_y = a.y + h * 0.62 + py * 0.25;
    let coral = if d.pal.dark { mix(rgb(0xf472b6), d.pal.secondary, 0.35) } else { rgb(0xfdba74) };
    p.radial_glow(a.x + w * 0.36 + px * 0.18, horizon_y, w * 0.62, h * 0.42, coral.alpha(if d.pal.dark { 0.36 } else { 0.55 }));
    p.radial_glow(a.x + w * 0.72 + px * 0.20, a.y + h * 0.26, w * 0.44, h * 0.34, d.pal.primary.alpha(0.28));

    // Distant twilight stars.
    let stars = if d.preview { 10 } else { 24 };
    for i in 0..stars {
        let sx = a.x + hash(i * 37 + 11) * w + px * 0.1;
        let sy = a.y + hash(i * 61 + 3) * h * 0.36;
        let tw = 0.35 + 0.65 * (d.t * 1.1 + i as f32).sin().abs();
        p.circle(sx, sy, if d.preview { 0.85 } else { 1.1 }, Color::WHITE.alpha(tw * 0.62));
    }

    // 2. Layered Tokyo-inspired skyline silhouettes with softly glowing lit windows.
    let far_col = if d.pal.dark { mix(d.pal.bg_top, rgb(0x1e1b38), 0.72) } else { mix(d.pal.primary, rgb(0x475569), 0.55) };
    let mid_col = if d.pal.dark { rgb(0x111022) } else { rgb(0x282942) };
    let bld_count = if d.preview { 12 } else { 22 };
    for i in 0..bld_count {
        let u = i as f32 / bld_count as f32;
        let bw = w / bld_count as f32 * (0.85 + hash(i * 19 + 1) * 0.65);
        let bh = h * (0.16 + hash(i * 43 + 7) * 0.28);
        let bx = a.x + u * w + px * 0.32;
        let by = a.y + h * 0.74 - bh + py * 0.32;
        p.fill(rect(bx, by, bw, bh + h * 0.30), 1.5, far_col.alpha(0.75));
        // Blinking rooftop beacon on taller towers.
        if bh > h * 0.34 && i % 3 == 0 {
            let blink = 0.35 + 0.65 * (d.t * 2.2 + i as f32).sin().abs();
            p.radial_glow(bx + bw * 0.5, by - 3.0, 8.0, 8.0, rgb(0xfb7185).alpha(blink * 0.65));
            p.circle(bx + bw * 0.5, by - 3.0, 1.5, rgb(0xfda4af).alpha(blink));
        }
    }

    // 3. Elevated viaduct + warm-lit commuter train gliding smoothly across the skyline!
    let bridge_y = a.y + h * 0.69 + py * 0.45;
    p.fill(rect(a.x - 10.0, bridge_y, w + 20.0, if d.preview { 3.0 } else { 5.5 }), 0.0, mid_col);
    let train_u = if d.preview { 0.34 } else { (d.t * 0.055).rem_euclid(1.45) - 0.25 };
    let train_w = w * 0.26;
    let train_h = if d.preview { 4.2 } else { 9.0 };
    let tx = a.x + train_u * w + px * 0.45;
    let ty = bridge_y - train_h;
    p.radial_glow(tx + train_w * 0.5, ty + train_h * 0.5, train_w * 0.65, train_h * 2.8, rgb(0xfde68a).alpha(0.32));
    p.fill(rect(tx, ty, train_w, train_h), 2.0, rgb(0x1c1933));
    let cars = 5;
    let car_w = (train_w - 8.0) / cars as f32;
    for c_idx in 0..cars {
        let cx = tx + 4.0 + c_idx as f32 * car_w;
        p.fill(rect(cx + 2.0, ty + train_h * 0.28, (car_w - 6.0).max(2.0), (train_h * 0.42).max(1.6)), 1.0, rgb(0xfef08a).alpha(0.92));
    }

    // Midground buildings with warm neon/amber bokeh window lights.
    let mid_count = if d.preview { 9 } else { 15 };
    for i in 0..mid_count {
        let u = i as f32 / mid_count as f32;
        let bw = w / mid_count as f32 * (0.80 + hash(i * 29 + 5) * 0.55);
        let bh = h * (0.10 + hash(i * 53 + 2) * 0.16);
        let bx = a.x + u * w + px * 0.50;
        let by = a.y + h * 0.84 - bh + py * 0.48;
        p.fill(rect(bx, by, bw, bh + h * 0.24), 1.0, mid_col.alpha(0.94));
        if !d.preview {
            let cols = ((bw / 16.0) as u32).clamp(2, 6);
            let rows = ((bh / 18.0) as u32).clamp(2, 6);
            for r in 0..rows {
                for c_idx in 0..cols {
                    if hash(i * 131 + r * 23 + c_idx * 7) > 0.64 {
                        let wx = bx + 6.0 + c_idx as f32 * ((bw - 12.0) / cols as f32);
                        let wy = by + 7.0 + r as f32 * ((bh - 14.0) / rows as f32);
                        let col = if (i + r + c_idx) % 4 == 0 { d.pal.secondary } else { rgb(0xfde68a) };
                        p.fill(rect(wx, wy, 5.5, 4.0), 1.0, col.alpha(0.58 + d.energy * 0.25));
                    }
                }
            }
        }
    }

    // Music-reactive soft neon city bokeh orbs hovering above the skyline!
    let bokeh = if d.preview { 8 } else { (16.0 + d.density * 18.0).round() as u32 };
    for i in 0..bokeh {
        let bx = a.x + hash(i * 59 + 1) * w + px * 0.55;
        let by = a.y + (0.56 + hash(i * 31 + 7) * 0.26) * h + py * 0.5;
        let band = d.bands[(i as usize) % 5];
        let rad = (if d.preview { 4.5 } else { 10.0 + hash(i * 17 + 3) * 14.0 }) * (1.0 + band * 0.35);
        let col = match i % 3 {
            0 => rgb(0xf472b6),
            1 => rgb(0x38bdf8),
            _ => rgb(0xfde68a),
        };
        p.radial_glow(bx, by, rad, rad, col.alpha(0.18 + band * 0.22));
    }

    // 4. Foreground rooftop parapet, safety railings & Lo-Fi anime girl wearing headphones!
    let roof_y = a.y + h * 0.84 + py * 0.72;
    let rail_top = roof_y - h * 0.13;
    let fg = rgb(0x090812);
    // Horizontal railing bars & posts.
    p.line(a.x - 10.0, rail_top, a.right() + 10.0, rail_top, if d.preview { 1.6 } else { 3.2 }, fg);
    p.line(a.x - 10.0, rail_top + h * 0.065, a.right() + 10.0, rail_top + h * 0.065, if d.preview { 1.0 } else { 2.0 }, fg.alpha(0.85));
    for i in 0..8 {
        let post_x = a.x + (i as f32 / 7.0) * w + px * 0.75;
        p.line(post_x, rail_top, post_x, roof_y, if d.preview { 1.4 } else { 2.6 }, fg);
    }
    p.fill(rect(a.x - 10.0, roof_y, w + 20.0, h * 0.24), 0.0, fg);

    // Lo-Fi anime girl perched on the rooftop ledge (right-of-center) gazing over the glowing city!
    let gx = a.x + w * 0.71 + px * 0.78;
    let seat_y = roof_y + h * 0.005;
    let fh = h * 0.29;
    let bob = (d.t * 3.8).sin() * fh * (0.006 + d.energy * 0.022);
    let breeze = (d.t * 1.4).sin() * fh * 0.04;
    let rim = coral.alpha(0.45 + d.energy * 0.25);

    // Subtle music aura around her silhouette.
    p.radial_glow(gx, seat_y - fh * 0.42, fh * 0.55, fh * 0.55, d.pal.primary.alpha(0.16 + d.energy * 0.24));

    // Gently swinging legs hanging over the ledge.
    let swing1 = (d.t * 1.3).sin() * fh * 0.045;
    let swing2 = (d.t * 1.3 + 2.2).sin() * fh * 0.045;
    let leg_w = (fh * 0.052).max(2.0);
    p.quad((gx - fh * 0.06, seat_y), (gx - fh * 0.14, seat_y + fh * 0.18), (gx - fh * 0.18 + swing1, seat_y + fh * 0.36), leg_w, fg);
    p.quad((gx + fh * 0.01, seat_y), (gx - fh * 0.06, seat_y + fh * 0.19), (gx - fh * 0.09 + swing2, seat_y + fh * 0.37), leg_w, fg);

    // Hoodie torso leaning slightly forward toward the skyline.
    let shoulder = (gx + fh * 0.03, seat_y - fh * 0.38 + bob);
    let head = (shoulder.0 - fh * 0.03, shoulder.1 - fh * 0.16 + bob * 0.6);
    let torso = [(gx - fh * 0.11, seat_y + fh * 0.03), (gx + fh * 0.13, seat_y + fh * 0.03), (shoulder.0 + fh * 0.09, shoulder.1 + fh * 0.02), (shoulder.0 - fh * 0.08, shoulder.1 + fh * 0.02)];
    p.poly(&torso, fg);
    // Leaning hands braced casually on the ledge.
    p.line(shoulder.0 + fh * 0.06, shoulder.1 + fh * 0.04, gx + fh * 0.16, seat_y + fh * 0.01, (fh * 0.042).max(1.6), fg);

    // Sculpted swaying anime ponytail streaming softly in the night breeze!
    let hr = fh * 0.105;
    let pony = [
        (head.0 + hr * 0.35, head.1 - hr * 0.55),
        (head.0 + fh * 0.15, head.1 + fh * 0.02 + breeze * 0.6),
        (head.0 + fh * 0.26 + breeze, head.1 + fh * 0.18 + breeze * 0.5),
        (head.0 + fh * 0.29 + breeze * 1.1, head.1 + fh * 0.28 + breeze * 0.7),
        (head.0 + fh * 0.17 + breeze * 0.7, head.1 + fh * 0.24),
        (head.0 + hr * 0.45, head.1 + hr * 0.45),
    ];
    p.poly(&pony, fg);

    // Oval 3/4 anime head + sleek proportional over-ear headphones with subtle music glow!
    p.ellipse(head.0 - hr * 0.08, head.1, hr * 0.96, hr * 1.04, rim.alpha(0.50));
    p.ellipse(head.0, head.1, hr * 0.92, hr * 1.0, fg);
    p.quad((head.0 - hr * 0.55, head.1 - hr * 0.62), (head.0 + hr * 0.04, head.1 - hr * 1.18), (head.0 + hr * 0.58, head.1 - hr * 0.42), (hr * 0.18).max(1.3), fg);
    let cup_x = head.0 + hr * 0.22;
    let cup_y = head.1 + hr * 0.06;
    p.radial_glow(cup_x, cup_y, hr * 0.75, hr * 0.75, d.pal.secondary.alpha(0.28 + d.energy * 0.45));
    p.ellipse(cup_x, cup_y, hr * 0.24, hr * 0.32, rgb(0x1f1d35));
    p.stroke(rect(cup_x - hr * 0.20, cup_y - hr * 0.26, hr * 0.40, hr * 0.52), hr * 0.20, (hr * 0.09).max(0.9), d.pal.secondary.alpha(0.75 + d.energy * 0.25));
}

/// 10. Coastal Sea Train — Spirited Away shallow mirror ocean, towering pastel clouds,
///     silhouetted water tracks, and a warm-lit train gliding softly across the horizon.
pub(super) fn draw_coastal_train(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.025;
    let py = d.mouse.1 * h * 0.016;
    let sea_y = a.y + h * 0.58 + py * 0.35;

    // 1. Sky glow + glowing sun/moon orb hovering near the sea horizon.
    let sun_x = a.x + w * 0.28 + px * 0.18;
    let sun_y = sea_y - h * 0.14;
    let sun_r = h.min(w) * 0.095;
    let sun_col = if d.pal.dark { rgb(0xfde68a) } else { rgb(0xfffbeb) };
    let warm_tint = if d.pal.dark { rgb(0xf472b6) } else { rgb(0xfdba74) };
    p.radial_glow(sun_x, sea_y, w * 0.52, h * 0.38, warm_tint.alpha(if d.pal.dark { 0.34 } else { 0.56 }));
    p.radial_glow(sun_x, sun_y, sun_r * 3.0, sun_r * 3.0, sun_col.alpha(0.38));
    p.circle(sun_x, sun_y, sun_r, sun_col.alpha(0.92));

    // Towering Ghibli cumulus clouds on the horizon.
    let clouds = [(0.62, 0.42, 0.16), (0.76, 0.36, 0.20), (0.86, 0.46, 0.14), (0.14, 0.44, 0.12)];
    for (idx, &(ux, uy, rad)) in clouds.iter().enumerate() {
        let cx = a.x + ((ux + d.t * 0.004 * (if idx % 2 == 0 { 1.0 } else { 0.7 })).rem_euclid(1.3) - 0.15) * w + px * 0.25;
        let cy = a.y + uy * h + py * 0.2;
        let col = if d.pal.dark { mix(d.pal.primary, rgb(0xfbcfe8), 0.35).alpha(0.24) } else { Color::WHITE.alpha(0.76) };
        p.radial_glow(cx, cy, w * rad, h * rad * 0.9, col);
        p.radial_glow(cx + w * rad * 0.32, cy - h * rad * 0.22, w * rad * 0.72, h * rad * 0.72, col);
    }

    // 2. Mirror ocean lower half reflecting the sky & glowing orb!
    let sea_top = mix(d.pal.bg_bot, warm_tint, if d.pal.dark { 0.22 } else { 0.28 });
    let sea_bot = mix(d.pal.bg_top, rgb(0x0b1224), if d.pal.dark { 0.55 } else { 0.18 });
    p.fill_gradient(rect(a.x, sea_y, w, a.bottom() - sea_y + 2.0), 0.0, &[(0.0, sea_top), (1.0, sea_bot)], false);
    // Shimmering sun reflection pillar down the ocean surface.
    p.radial_glow(sun_x, sea_y + h * 0.12, sun_r * 2.4, h * 0.22, sun_col.alpha(0.32));

    let glints = if d.preview { 14 } else { (34.0 + d.density * 32.0).round() as u32 };
    for i in 0..glints {
        let depth = hash(i * 43 + 7);
        let gy = sea_y + 3.0 + depth * (a.bottom() - sea_y - 6.0);
        let spread = 0.06 + depth * 0.18;
        let gx = sun_x + (hash(i * 19 + 3) - 0.5) * w * spread + (d.t * 1.6 + i as f32).sin() * 8.0;
        let gw = (if d.preview { 8.0 } else { 18.0 }) * (0.4 + depth * 1.1);
        let alpha = (0.20 + 0.50 * (d.t * 2.0 + i as f32).sin().abs()) * (1.0 - depth * 0.45);
        p.line(gx - gw * 0.5, gy, gx + gw * 0.5, gy, if d.preview { 1.0 } else { 1.8 }, sun_col.alpha(alpha));
    }

    // 3. Silhouetted elevated sea rail track & catenary utility poles + water reflections!
    let track_y = sea_y + h * 0.055 + py * 0.42;
    let rail_col = if d.pal.dark { rgb(0x101324) } else { rgb(0x28324a) };
    p.line(a.x - 10.0, track_y, a.right() + 10.0, track_y, if d.preview { 2.0 } else { 4.2 }, rail_col);
    p.line(a.x - 10.0, track_y - h * 0.075, a.right() + 10.0, track_y - h * 0.075, if d.preview { 0.6 } else { 1.1 }, rail_col.alpha(0.45));
    let poles = if d.preview { 6 } else { 10 };
    for i in 0..poles {
        let pole_x = a.x + ((i as f32 + 0.4) / poles as f32) * w + px * 0.52;
        let pole_top = track_y - h * 0.095;
        p.line(pole_x, pole_top, pole_x, track_y + h * 0.02, if d.preview { 1.1 } else { 2.2 }, rail_col);
        p.line(pole_x - 6.0, pole_top + 4.0, pole_x + 6.0, pole_top + 4.0, if d.preview { 0.9 } else { 1.6 }, rail_col);
        // Subtle vertical reflection of the pole in the shallow water.
        p.line(pole_x, track_y + h * 0.02, pole_x, track_y + h * 0.14, if d.preview { 1.0 } else { 2.0 }, rail_col.alpha(0.24));
    }

    // 4. Warm-lit Spirited Away ocean train gliding smoothly across the sea!
    let train_u = if d.preview { 0.44 } else { (d.t * 0.048).rem_euclid(1.55) - 0.30 };
    let cars = 5;
    let car_w = w * 0.088;
    let car_gap = (w * 0.004).max(2.0);
    let car_h = if d.preview { 7.0 } else { h * 0.036 };
    let total_w = cars as f32 * (car_w + car_gap);
    let tx = a.x + train_u * w + px * 0.52;
    let ty = track_y - car_h;

    // Warm golden ambient glow around the train & shimmering reflection across the ocean waves!
    p.radial_glow(tx + total_w * 0.5, ty + car_h * 0.5, total_w * 0.62, car_h * 3.4, rgb(0xfde68a).alpha(0.26 + d.energy * 0.18));
    p.radial_glow(tx + total_w * 0.5, track_y + car_h * 2.2, total_w * 0.58, car_h * 3.6, rgb(0xfbbf24).alpha(0.22 + d.energy * 0.16));

    for c_idx in 0..cars {
        let cx = tx + c_idx as f32 * (car_w + car_gap);
        p.fill(rect(cx, ty, car_w, car_h), 2.5, rail_col);
        // Lit golden windows inside each carriage.
        let wins = 4;
        let ww = (car_w - 8.0) / wins as f32;
        for j in 0..wins {
            let wx = cx + 4.0 + j as f32 * ww;
            let wy = ty + car_h * 0.24;
            p.fill(rect(wx + 1.5, wy, (ww - 3.5).max(1.5), (car_h * 0.42).max(2.0)), 1.0, rgb(0xfef08a).alpha(0.94));
            // Dancing golden reflection stripe in the water directly below each window!
            let wave_off = (d.t * 2.8 + (c_idx * 4 + j) as f32).sin() * 3.5;
            p.fill(rect(wx + 1.5 + wave_off, track_y + car_h * 0.65, (ww - 3.5).max(1.5), car_h * (1.25 + d.energy * 0.55)), 2.0, rgb(0xfde68a).alpha(0.32));
        }
    }
    // Headlight beam sweeping forward across the sea track!
    let front_x = tx + total_w;
    p.radial_glow(front_x + car_w * 0.4, ty + car_h * 0.55, car_w * 0.7, car_h * 1.2, rgb(0xfffbeb).alpha(0.45));

    // Occasional graceful shooting star across the upper sky.
    let star_cycle = (d.t * 0.16).rem_euclid(1.0);
    if !d.preview && star_cycle < 0.16 {
        let u = star_cycle / 0.16;
        let sx = a.x + w * (0.82 - u * 0.24);
        let sy = a.y + h * (0.10 + u * 0.14);
        let alpha = (u * 5.0).min(1.0) * (1.0 - u);
        p.line(sx, sy, sx + w * 0.055, sy - h * 0.032, 1.8, Color::WHITE.alpha(alpha * 0.85));
        p.circle(sx, sy, 2.2, Color::WHITE.alpha(alpha));
    }
}

/// 11. Zen Koi Pond — serene top-down pond with undulating glowing koi fish, floating lotus
///     pads & blossoms, drifting petals, and music-reactive concentric ripples.
pub(super) fn draw_koi_pond(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.022;
    let py = d.mouse.1 * h * 0.022;

    // 1. Deep translucent underwater light caustics & shadowed river pebbles.
    p.radial_glow(a.x + w * 0.30 + px * 0.3, a.y + h * 0.36 + py * 0.3, w * 0.44, h * 0.42, d.pal.primary.alpha(if d.pal.dark { 0.22 } else { 0.26 }));
    p.radial_glow(a.x + w * 0.72 + px * 0.3, a.y + h * 0.68 + py * 0.3, w * 0.42, h * 0.38, d.pal.secondary.alpha(if d.pal.dark { 0.20 } else { 0.24 }));

    // 2. Music-reactive expanding concentric water ripples.
    let ripples = if d.preview { 3 } else { 6 };
    for i in 0..ripples {
        let cycle = (d.t * (0.24 + (i % 3) as f32 * 0.05) + hash(i * 53 + 7)).rem_euclid(1.0);
        let rx = a.x + (0.18 + hash(i * 31 + 2) * 0.64) * w + px * 0.45;
        let ry = a.y + (0.18 + hash(i * 47 + 5) * 0.64) * h + py * 0.45;
        let max_r = h.min(w) * (0.10 + d.energy * 0.07);
        let rad = 6.0 + cycle * max_r;
        let alpha = (1.0 - cycle) * (0.28 + d.energy * 0.28);
        p.stroke(rect(rx - rad, ry - rad, rad * 2.0, rad * 2.0), rad, if d.preview { 0.9 } else { 1.4 }, d.pal.glow.alpha(alpha));
    }

    // 3. Articulated undulating Koi fish swimming smooth figure-8 & orbital paths!
    let koi_specs = [
        (0.42, 0.48, 0.24, 0.20, 0.28, 0.0, rgb(0xf97316), rgb(0xfff7ed)),  // Classic Kohaku orange-white
        (0.60, 0.54, 0.22, 0.18, -0.24, 2.1, rgb(0xfef3c7), rgb(0xfbbf24)), // Golden Yamabuki
        (0.36, 0.62, 0.20, 0.16, 0.21, 4.2, rgb(0xfb7185), rgb(0xfff1f2)),  // Sakura Pink-ivory
        (0.66, 0.38, 0.18, 0.15, -0.26, 1.1, rgb(0xf43f5e), rgb(0xfde68a)), // Crimson-gold
    ];
    let koi_count = if d.preview { 3 } else { 4 };
    for (idx, &(cxu, cyu, rxu, ryu, spd, ph0, body_col, accent_col)) in koi_specs.iter().take(koi_count).enumerate() {
        let t = d.t * spd + ph0;
        let pos = |tau: f32| {
            let x = a.x + (cxu + tau.cos() * rxu) * w + px * 0.55;
            let y = a.y + (cyu + (tau * 1.5).sin() * ryu) * h + py * 0.55;
            (x, y)
        };
        let head = pos(t);
        let ahead = pos(t + 0.06);
        let heading = (ahead.1 - head.1).atan2(ahead.0 - head.0);
        let fish_len = h.min(w) * (if d.preview { 0.18 } else { 0.115 + (idx % 2) as f32 * 0.018 });
        let fish_w = fish_len * 0.22;

        // Soft underwater drop shadow slightly offset downward for true pond depth.
        p.radial_glow(head.0 + 4.0, head.1 + 6.0, fish_len * 0.55, fish_len * 0.55, Color::BLACK.alpha(0.24));

        // 7-segment articulated undulating spine trailing behind the head!
        let mut spine = [(0.0f32, 0.0f32); 7];
        for (s, slot) in spine.iter_mut().enumerate() {
            let sf = s as f32 / 6.0;
            let back = pos(t - sf * 0.36 * (if spd >= 0.0 { 1.0 } else { -1.0 }));
            let wiggle = (d.t * 4.8 + idx as f32 * 1.7 - sf * 3.4).sin() * fish_w * sf * 0.72;
            let perp = heading + PI * 0.5;
            *slot = (back.0 + perp.cos() * wiggle, back.1 + perp.sin() * wiggle);
        }

        // Translucent flowing pectoral fins near segment 1.
        let p1 = spine[1];
        for side in [-1.0f32, 1.0] {
            let fin_ang = heading + side * (1.05 + (d.t * 3.6 + idx as f32).sin() * 0.16);
            let fx = p1.0 + fin_ang.cos() * fish_w * 1.15;
            let fy = p1.1 + fin_ang.sin() * fish_w * 1.15;
            p.transformed((fx, fy), (fx, fy), 1.0, 1.0, fin_ang, |p| {
                p.ellipse(fx, fy, fish_w * 0.78, fish_w * 0.34, accent_col.alpha(0.55));
            });
        }

        // Flowing forked tail fin at the final segment.
        let tail = spine[6];
        let tail_dir = (tail.1 - spine[4].1).atan2(tail.0 - spine[4].0);
        for side in [-0.35f32, 0.35] {
            let tang = tail_dir + side;
            let tx = tail.0 + tang.cos() * fish_w * 1.25;
            let ty = tail.1 + tang.sin() * fish_w * 1.25;
            p.transformed((tx, ty), (tx, ty), 1.0, 1.0, tang, |p| {
                p.ellipse(tx, ty, fish_w * 0.95, fish_w * 0.32, accent_col.alpha(0.62));
            });
        }

        // Tapered dorsal body segments with iconic koi calico markings.
        let widths = [0.75, 1.0, 0.92, 0.72, 0.50, 0.30, 0.16];
        for s in (0..7).rev() {
            let r = (fish_w * widths[s]).max(1.4);
            let col = if s == 0 || s == 2 || s == 4 { body_col } else { accent_col };
            p.circle(spine[s].0, spine[s].1, r, col.alpha(0.92));
        }
        // Subtle luminous sheen on head.
        p.radial_glow(spine[0].0, spine[0].1, fish_w * 1.5, fish_w * 1.5, accent_col.alpha(0.28));
    }

    // 4. Floating lotus pads & luminous pink/ivory lotus blossoms on the surface.
    let pads = [(0.16, 0.24, 0.085, true), (0.24, 0.18, 0.055, false), (0.82, 0.76, 0.095, true), (0.74, 0.84, 0.060, false), (0.84, 0.26, 0.068, false)];
    let pad_col = if d.pal.dark { rgb(0x14532d) } else { rgb(0x16a34a) };
    let pad_hi = if d.pal.dark { rgb(0x22c55e) } else { rgb(0x86efac) };
    for (idx, &(ux, uy, ru, has_flower)) in pads.iter().enumerate() {
        let bob_x = (d.t * 0.65 + idx as f32).sin() * 4.0;
        let bob_y = (d.t * 0.55 + idx as f32 * 1.4).cos() * 3.0;
        let lx = a.x + ux * w + bob_x + px * 0.75;
        let ly = a.y + uy * h + bob_y + py * 0.75;
        let lr = h.min(w) * ru;
        // Shadow beneath lily pad.
        p.circle(lx + 4.0, ly + 5.0, lr, Color::BLACK.alpha(0.26));
        p.circle(lx, ly, lr, pad_col.alpha(0.88));
        p.radial_glow(lx - lr * 0.2, ly - lr * 0.2, lr * 0.85, lr * 0.85, pad_hi.alpha(0.28));
        // Characteristic V-notch cut into the lily pad.
        let notch_ang = idx as f32 * 1.3 + 0.5;
        let notch = [
            (lx, ly),
            (lx + (notch_ang - 0.22).cos() * (lr + 2.0), ly + (notch_ang - 0.22).sin() * (lr + 2.0)),
            (lx + (notch_ang + 0.22).cos() * (lr + 2.0), ly + (notch_ang + 0.22).sin() * (lr + 2.0)),
        ];
        p.poly(&notch, d.pal.bg_top.alpha(0.92));
        if has_flower {
            let fr = lr * 0.42;
            p.radial_glow(lx, ly, fr * 2.2, fr * 2.2, rgb(0xfbcfe8).alpha(0.35 + d.energy * 0.25));
            for pet in 0..8 {
                let ang = pet as f32 * (TAU / 8.0) + d.t * 0.08;
                let fx = lx + ang.cos() * fr * 0.55;
                let fy = ly + ang.sin() * fr * 0.55;
                p.transformed((fx, fy), (fx, fy), 1.0, 1.0, ang, |p| {
                    p.ellipse(fx, fy, fr * 0.58, fr * 0.26, rgb(0xfbcfe8).alpha(0.90));
                });
            }
            p.circle(lx, ly, fr * 0.24, rgb(0xfef08a));
        }
    }
}

/// 12. Giant Mushroom Grove — miniature insect-perspective looking up under glowing giant
///     bioluminescent mushrooms & ferns, where falling leaves & spores give birth to a tiny forest spirit!
pub(super) fn draw_mushroom_grove(p: &mut Painter, a: Rect, d: &DrawCtx) {
    let (w, h) = (a.w, a.h);
    let px = d.mouse.0 * w * 0.032;
    let py = d.mouse.1 * h * 0.022;

    // 1. Diagonal volumetric moonbeams streaming down through the enchanted canopy!
    let beam_col = if d.pal.dark { rgb(0x99f6e4) } else { rgb(0xfef9c3) };
    for i in 0..3 {
        let bx = a.x + (0.24 + i as f32 * 0.26) * w + (d.t * 0.25 + i as f32).sin() * w * 0.02 + px * 0.25;
        let bw = w * (0.09 + i as f32 * 0.025);
        let beam = [(bx, a.y - 4.0), (bx + bw, a.y - 4.0), (bx - w * 0.14 + bw * 1.4, a.bottom() + 4.0), (bx - w * 0.14, a.bottom() + 4.0)];
        p.poly_gradient(&beam, &[(0.0, beam_col.alpha(if d.pal.dark { 0.11 } else { 0.20 })), (1.0, beam_col.alpha(0.0))], (bx, a.y), (bx - w * 0.10, a.bottom()));
    }

    // 2. Lush mossy forest floor mound (insect-eye low horizon).
    let moss_dark = if d.pal.dark { rgb(0x0b1f1a) } else { rgb(0x164e3f) };
    let moss_lit = if d.pal.dark { rgb(0x134e4a) } else { rgb(0x10b981) };
    let mut floor = Vec::with_capacity(28);
    floor.push((a.x - 4.0, a.bottom() + 4.0));
    for i in 0..=24 {
        let u = i as f32 / 24.0;
        let y = a.y + h * (0.82 + (u * PI * 2.0 + 0.4).sin() * 0.035) + py * 0.55;
        floor.push((a.x + u * w + px * 0.55, y));
    }
    floor.push((a.right() + 4.0, a.bottom() + 4.0));
    p.poly_gradient(&floor, &[(0.0, moss_lit.alpha(0.62)), (1.0, moss_dark.alpha(0.96))], (a.cx(), a.y + h * 0.78), (a.cx(), a.bottom()));

    // 3. Towering giant bioluminescent mushrooms curving overhead!
    let mushrooms = [
        (0.16, 0.34, 0.16, 0.09, rgb(0x2dd4bf), 0.70),  // Tall left cyan mushroom
        (0.32, 0.48, 0.12, 0.07, rgb(0x38bdf8), 0.60),  // Mid-left sky-blue mushroom
        (0.82, 0.30, 0.18, 0.10, rgb(0xa78bfa), 0.72),  // Monumental right violet mushroom
        (0.68, 0.52, 0.11, 0.065, rgb(0x4ade80), 0.62), // Emerald mushroom
    ];
    for (idx, &(ux, cap_yu, rxu, ryu, glow_col, depth)) in mushrooms.iter().enumerate() {
        let sway = (d.t * 0.75 + idx as f32 * 1.4).sin() * w * 0.006;
        let cx = a.x + ux * w + px * depth + sway;
        let cy = a.y + cap_yu * h + py * depth * 0.8;
        let base_x = a.x + (ux + if ux < 0.5 { -0.04 } else { 0.05 }) * w + px * depth;
        let base_y = a.y + h * 0.90 + py * 0.55;
        let rx = w * rxu;
        let ry = h * ryu;
        let stem_w = (rx * 0.16).max(if d.preview { 2.5 } else { 6.0 });

        // Curved translucent glowing stem.
        let stem_col = mix(rgb(0xe2e8f0), glow_col, 0.38).alpha(0.68);
        p.quad((base_x, base_y), ((base_x + cx) * 0.5 + (if ux < 0.5 { 18.0 } else { -18.0 }), (base_y + cy) * 0.5), (cx, cy + ry * 0.2), stem_w, stem_col);

        // Bioluminescent gill glow shining down from underneath the umbrella cap!
        let pulse = 0.78 + 0.22 * (d.t * 1.4 + idx as f32).sin().abs() + d.energy * 0.28;
        p.radial_glow(cx, cy + ry * 0.35, rx * 1.45, ry * 2.1, glow_col.alpha((0.36 * pulse).min(0.80)));

        // Umbrella cap dome (layered poly dome + luminous spots).
        let mut dome = Vec::with_capacity(20);
        for s in 0..=16 {
            let ang = PI + (s as f32 / 16.0) * PI;
            dome.push((cx + ang.cos() * rx, cy + ang.sin() * ry * 1.15 + ry * 0.22));
        }
        let cap_dark = mix(glow_col, rgb(0x101828), 0.52);
        p.poly_gradient(&dome, &[(0.0, cap_dark.alpha(0.95)), (1.0, glow_col.alpha(0.85))], (cx, cy - ry), (cx, cy + ry * 0.3));
        // Glowing under-gill rim ellipse.
        p.ellipse(cx, cy + ry * 0.24, rx * 0.96, ry * 0.26, mix(glow_col, Color::WHITE, 0.45).alpha(0.75));
        // Bioluminescent cap speckles.
        for sp in 0..5 {
            let sx = cx + (hash(idx as u32 * 31 + sp * 7) - 0.5) * rx * 1.25;
            let sy = cy - hash(idx as u32 * 43 + sp * 13) * ry * 0.65;
            p.circle(sx, sy, (rx * 0.055).max(1.3), Color::WHITE.alpha(0.55));
        }
    }

    // 4. LEAF-BORN MINIATURE FOREST SPRITE CYCLE (22s loop; materialized peak in preview!).
    let raw_phase = if d.preview { 0.52 } else { (d.t / 22.0).rem_euclid(1.0) };
    let diss = (0.76 + d.energy * 0.08).min(0.84);
    let presence = smoothstep(0.24, 0.42, raw_phase) * (1.0 - smoothstep(diss, 0.94, raw_phase));
    let sp_x = a.x + w * 0.50 + px * 0.72;
    let sp_y = a.y + h * 0.81 + py * 0.55;
    let sh = h * 0.145;

    // Falling glowing emerald leaves & golden spores swirling down from the mushrooms to form the sprite!
    if raw_phase < 0.52 {
        let gt = (raw_phase / 0.44).clamp(0.0, 1.0);
        let cnt = if d.preview { 10 } else { 22 };
        for i in 0..cnt {
            let delay = hash(i * 29 + 3) * 0.34;
            let u = ((gt - delay) / (1.0 - delay)).clamp(0.0, 1.0);
            if u <= 0.0 || u >= 0.99 {
                continue;
            }
            let sx0 = a.x + (0.28 + hash(i * 19 + 1) * 0.48) * w;
            let sy0 = a.y + (0.34 + hash(i * 37 + 5) * 0.14) * h;
            let ang = u * TAU * 1.7 + i as f32 * 0.8;
            let rad = (1.0 - u) * sh * 0.95;
            let x = sx0 + (sp_x - sx0) * smoothstep(0.0, 1.0, u) + ang.cos() * rad;
            let y = sy0 + (sp_y - sh * 0.45 - sy0) * smoothstep(0.0, 1.0, u) + ang.sin() * rad * 0.4;
            let alpha = (u * 3.0).min(1.0) * (1.0 - smoothstep(0.85, 1.0, u));
            let lr = if d.preview { 2.0 } else { 3.8 };
            p.radial_glow(x, y, lr * 3.0, lr * 3.0, rgb(0x6ee7b7).alpha(alpha * 0.45));
            p.transformed((x, y), (x, y), 1.0, 1.0, ang, |p| {
                p.ellipse(x, y, lr, lr * 0.48, rgb(0xa7f3d0).alpha(alpha * 0.92));
            });
        }
    }

    // Materialized tiny luminous Kodama / Ori-style forest spirit gazing up at the giant glowing mushrooms!
    if presence > 0.02 {
        let bob = (d.t * 2.2).sin() * sh * (0.04 + d.energy * 0.04);
        let glow_col = rgb(0xa7f3d0);
        p.radial_glow(sp_x, sp_y - sh * 0.46 + bob, sh * 1.15, sh * 1.20, rgb(0x34d399).alpha(presence * (0.38 + d.energy * 0.25)));
        p.radial_glow(sp_x, sp_y - sh * 0.48 + bob, sh * 0.55, sh * 0.62, rgb(0xfef9c3).alpha(presence * 0.48));
        // Rounded pear body + floating leaf scarf.
        let body = Color::WHITE.alpha(presence * 0.94);
        p.ellipse(sp_x, sp_y - sh * 0.28 + bob, sh * 0.22, sh * 0.28, body);
        // Cute tilted head + tiny glowing leaf-ears sprouting on top!
        let head = (sp_x, sp_y - sh * 0.66 + bob);
        p.circle(head.0, head.1, sh * 0.22, body);
        let ear_wiggle = (d.t * 1.8).sin() * 0.14;
        for side in [-1.0f32, 1.0] {
            let ex = head.0 + side * sh * 0.17;
            let ey = head.1 - sh * 0.22;
            p.transformed((ex, ey), (ex, ey), 1.0, 1.0, side * 0.42 + ear_wiggle, |p| {
                p.ellipse(ex, ey, sh * 0.09, sh * 0.19, glow_col.alpha(presence * 0.92));
            });
        }
        // Soft curious dark eyes looking slightly upward at the mushrooms.
        let eye_col = rgb(0x0f2922).alpha(presence * 0.92);
        p.circle(head.0 - sh * 0.075, head.1 - sh * 0.02, (sh * 0.032).max(1.2), eye_col);
        p.circle(head.0 + sh * 0.075, head.1 - sh * 0.02, (sh * 0.032).max(1.2), eye_col);
        // Tiny fluttering emerald scarf tail.
        let scarf_wave = (d.t * 2.6).sin() * sh * 0.12;
        p.quad(
            (sp_x + sh * 0.14, sp_y - sh * 0.46 + bob),
            (sp_x + sh * 0.34, sp_y - sh * 0.44 + bob + scarf_wave),
            (sp_x + sh * 0.52, sp_y - sh * 0.34 + bob - scarf_wave * 0.5),
            (sh * 0.06).max(1.6),
            rgb(0x34d399).alpha(presence * 0.85),
        );
    }

    // Dissolving back into rising golden forest fireflies & spores!
    if raw_phase > diss - 0.04 {
        let dt = ((raw_phase - (diss - 0.04)) / (1.0 - (diss - 0.04))).clamp(0.0, 1.0);
        let cnt = if d.preview { 10 } else { 24 };
        for i in 0..cnt {
            let u = ((dt - hash(i * 41 + 9) * 0.25) / 0.75).clamp(0.0, 1.0);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let x = sp_x + (hash(i * 23 + 3) - 0.5) * sh * (0.6 + u * 2.8) + (u * 5.0 + i as f32).sin() * sh * 0.2;
            let y = sp_y - sh * 0.45 - smoothstep(0.0, 1.0, u) * h * (0.28 + hash(i * 59 + 1) * 0.28);
            let alpha = (u * 4.0).min(1.0) * (1.0 - smoothstep(0.65, 1.0, u));
            let r = if d.preview { 1.5 } else { 2.6 };
            p.radial_glow(x, y, r * 4.0, r * 4.0, rgb(0xfef08a).alpha(alpha * 0.55));
            p.circle(x, y, r, Color::WHITE.alpha(alpha * 0.90));
        }
    }

    // 5. Giant silhouetted foreground curved fern fronds with organic tapered leaflets.
    let fern_col = rgb(0x061512).alpha(0.92);
    for &(fx, dir) in &[(0.02, 1.0f32), (0.98, -1.0)] {
        let sway = (d.t * 0.8 + fx * 5.0).sin() * w * 0.012;
        let x0 = a.x + fx * w + px * 0.95;
        let y0 = a.bottom() + 6.0;
        let ctrl = (x0 + dir * w * 0.07, a.y + h * 0.68);
        let tip = (x0 + dir * w * 0.21 + sway, a.y + h * 0.56 + py * 0.75);
        p.quad((x0, y0), ctrl, tip, if d.preview { 1.8 } else { 3.8 }, fern_col);
        for leaf in 1..8 {
            let lf = leaf as f32 / 8.0;
            let inv = 1.0 - lf;
            let lx = inv * inv * x0 + 2.0 * inv * lf * ctrl.0 + lf * lf * tip.0;
            let ly = inv * inv * y0 + 2.0 * inv * lf * ctrl.1 + lf * lf * tip.1;
            let llen = w * 0.048 * (1.0 - lf * 0.55);
            for side in [-1.0f32, 1.0] {
                let ang = if dir > 0.0 { -0.55 } else { PI + 0.55 } + side * 0.72;
                let ex = lx + ang.cos() * llen * 0.55;
                let ey = ly + ang.sin() * llen * 0.55;
                p.transformed((ex, ey), (ex, ey), 1.0, 1.0, ang, |p| {
                    p.ellipse(ex, ey, llen * 0.58, llen * 0.16, fern_col);
                });
            }
        }
    }

    // Drifting glowing ambient spores across the grove.
    let spores = if d.preview { 10 } else { (22.0 + d.density * 28.0).round() as u32 };
    for i in 0..spores {
        let sx = hash(i * 47 + 2);
        let sy = (hash(i * 61 + 5) - d.t * (0.015 + hash(i * 17 + 1) * 0.015)).rem_euclid(1.0);
        let x = a.x + (sx + (d.t * 0.6 + i as f32).sin() * 0.03) * w + px * 0.8;
        let y = a.y + sy * h + py * 0.6;
        let pulse = (0.4 + 0.6 * (d.t * 1.6 + i as f32).sin().abs() + d.energy * 0.35).min(1.0);
        let r = if d.preview { 1.3 } else { 2.0 + hash(i * 13 + 7) * 1.4 };
        let col = if i % 2 == 0 { rgb(0x6ee7b7) } else { rgb(0xfef08a) };
        p.radial_glow(x, y, r * 4.2, r * 4.2, col.alpha(pulse * 0.42));
        p.circle(x, y, r * 0.75, Color::WHITE.alpha(pulse * 0.88));
    }
}
