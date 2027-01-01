//! Glass Desktop Shelves (replacing native desktop icons, with Recycle Bin & live column reflow)
//! and Ambient Desktop Widgets (Clock + Weather, Now Playing, System Pulse, and live To-Do).
use crate::state::*;
use crate::ui::*;
use smooth_core::apps::Category;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::{DesktopGlass, DesktopShelfStyle, DesktopSort, Island};
use smooth_core::desktop::{self, ShelfKind};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const SHELF_W: f32 = 304.0;
pub const COLLAPSED_SHELF_W: f32 = 168.0;
pub const SHELF_HEAD: f32 = 42.0;
pub const SHELF_PAD: f32 = 10.0;
pub const TILE_W: f32 = 94.0;
pub const TILE_H: f32 = 84.0;
pub const MIN_SHELF_W: f32 = 208.0;
pub const MAX_SHELF_W: f32 = 1040.0;
pub const MIN_SHELF_H: f32 = SHELF_HEAD + TILE_H + SHELF_PAD;

pub const RAIL_SPINE_W: f32 = 164.0;
pub const RAIL_SPINE_H: f32 = 216.0;
pub const RAIL_RIBBON_W: f32 = 148.0;
pub const RAIL_RIBBON_H: f32 = 212.0;
pub const RAIL_COMPACT_W: f32 = 56.0;
pub const RAIL_EXPANDED_W: f32 = 182.0;
pub const RAIL_PILL_W: f32 = 154.0;
pub const RAIL_PILL_COMPACT_W: f32 = 52.0;
pub const RAIL_PILL_EXPANDED_W: f32 = 168.0;
pub const RAIL_PILL_H: f32 = 46.0;
pub const RAIL_PILL_GAP: f32 = 10.0;
pub const DRAWER_W: f32 = 486.0;
pub const DRAWER_HEAD: f32 = 46.0;
pub const DRAWER_CHIPS_H: f32 = 34.0;
pub const DRAWER_TILE_W: f32 = 92.0;

/// Three-stage auto-adaptive sidebar state: idle `Compact`, proximity `Focused`, active `Expanded`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RailStage {
    Compact,
    Focused,
    Expanded,
}

pub fn rail_stage(st: &State) -> RailStage {
    if st.rail_open.is_some() {
        RailStage::Expanded
    } else if !st.cfg.desktop.adaptive_sidebar || st.rail_focused || st.rail_preview || st.rail_hover.is_some() {
        RailStage::Focused
    } else {
        RailStage::Compact
    }
}

/// Frameless `Clear` mode sits directly over the wallpaper (no card fill), so—just like native
/// Windows and macOS desktop icons—it uses crisp white typography with a tight dark drop shadow.
fn is_clear(st: &State) -> bool {
    st.cfg.desktop.glass_style == DesktopGlass::Clear
}

/// Effective text palette for desktop cards (adapts to crisp white-with-shadow in `Clear` mode;
/// glass modes use contrast-guaranteed adaptive frosted cards so text stays crisp with zero muddy halo).
struct DeskInk {
    text: Color,
    dim: Color,
    faint: Color,
    track: Color,
    shadow: Option<Color>,
}

fn ink(st: &State, c: &smooth_core::color::Palette) -> DeskInk {
    if is_clear(st) {
        DeskInk { text: rgb(0xffffff), dim: Color::WHITE.alpha(0.90), faint: Color::WHITE.alpha(0.78), track: Color::BLACK.alpha(0.32), shadow: Some(Color::BLACK.alpha(0.42)) }
    } else {
        DeskInk { text: c.text, dim: c.dim, faint: c.faint, track: c.track, shadow: None }
    }
}

/// High-contrast text color (`#101014` or `#ffffff`) chosen automatically for any solid badge/chip fill.
fn on_color(bg: Color) -> Color {
    if bg.contrast(rgb(0x101014)) >= bg.contrast(Color::WHITE) {
        rgb(0x101014)
    } else {
        Color::WHITE
    }
}

/// Surface-luminance-aware semantic colors `(accent, good, warn, bad)` so dark-frosted surfaces
/// (`Dark` themes, `Clear` mode, and `NeonBlade`) always get luminous jewel tones instead of dark light-mode colors.
fn surface_colors(dark_surf: bool, c: &Palette) -> (Color, Color, Color, Color) {
    if dark_surf {
        (smooth_core::color::readable(c.accent), rgb(0x4ade80), rgb(0xfbbf24), rgb(0xf87171))
    } else {
        (c.accent, rgb(0x16a34a), rgb(0xb45309), rgb(0xdc2626))
    }
}

/// Crisp, shadow-free pill badge with guaranteed high contrast on both light and dark glass surfaces.
#[allow(clippy::too_many_arguments)]
fn draw_count_badge(ui: &mut Ui, r: Rect, text: &str, size: f32, dot: Color, lit: bool, dark_surf: bool, di_text: Color) {
    let bg = if lit {
        dot.alpha(if dark_surf { 0.30 } else { 0.18 })
    } else if dark_surf {
        Color::WHITE.alpha(0.15)
    } else {
        Color::BLACK.alpha(0.09)
    };
    let fg = match (dark_surf, lit) {
        (true, true) => Color::WHITE,
        (true, false) => rgb(0xe8edf5),
        (false, true) => di_text,
        (false, false) => rgb(0x27272e),
    };
    ui.p.fill(r, r.h * 0.5, bg);
    ui.center(text, r, size, 600, fg);
}

fn d_text(ui: &mut Ui, s: &str, r: Rect, size: f32, weight: u16, col: Color, shadow: Option<Color>) {
    if let Some(sh) = shadow {
        ui.text(s, r.offset(0.0, 1.0), size, weight, sh);
    }
    ui.text(s, r, size, weight, col);
}

fn d_center(ui: &mut Ui, s: &str, r: Rect, size: f32, weight: u16, col: Color, shadow: Option<Color>) {
    if let Some(sh) = shadow {
        ui.center(s, r.offset(0.0, 1.0), size, weight, sh);
    }
    ui.center(s, r, size, weight, col);
}

fn d_right(ui: &mut Ui, s: &str, r: Rect, size: f32, weight: u16, col: Color, shadow: Option<Color>) {
    if let Some(sh) = shadow {
        ui.right(s, r.offset(0.0, 1.0), size, weight, sh);
    }
    ui.right(s, r, size, weight, col);
}

pub fn widget_w(st: &State) -> f32 {
    if st.cfg.desktop.compact_widgets {
        228.0
    } else {
        258.0
    }
}
pub fn clock_size(st: &State) -> (f32, f32) {
    (widget_w(st), if st.cfg.desktop.compact_widgets { 78.0 } else { 92.0 })
}
pub fn media_size(st: &State) -> (f32, f32) {
    (widget_w(st), if st.cfg.desktop.compact_widgets { 62.0 } else { 72.0 })
}
pub fn stats_size(st: &State) -> (f32, f32) {
    (widget_w(st), if st.cfg.desktop.compact_widgets { 76.0 } else { 90.0 })
}
pub fn todo_size(st: &State) -> (f32, f32) {
    let open = st.todos.iter().filter(|t| !t.done).count().min(3);
    let compact = st.cfg.desktop.compact_widgets;
    let h = if open == 0 {
        if compact {
            58.0
        } else {
            68.0
        }
    } else {
        let head = if compact { 32.0 } else { 38.0 };
        let row = if compact { 23.0 } else { 26.0 };
        head + open as f32 * row + 10.0
    };
    (widget_w(st), h)
}

pub fn shelf_cols(w: f32) -> usize {
    ((w - 2.0 * SHELF_PAD) / TILE_W).floor().max(2.0) as usize
}

pub fn shelf_title(k: ShelfKind) -> &'static str {
    match k {
        ShelfKind::Apps => tr("Apps"),
        ShelfKind::Folders => tr("Folders"),
        ShelfKind::Files => tr("Files"),
    }
}

pub fn rail_title(t: RailTab) -> &'static str {
    match t {
        RailTab::Apps => tr("Apps"),
        RailTab::Folders => tr("Folders"),
        RailTab::Files => tr("Files"),
        RailTab::Recent => tr("Recent"),
    }
}

fn rail_icon(ui: &mut Ui, tab: RailTab, r: Rect, size: f32, color: Color) {
    rail_icon_scaled(ui, tab, r, size, color, 1.0);
}

fn rail_icon_scaled(ui: &mut Ui, tab: RailTab, r: Rect, size: f32, color: Color, factor: f32) {
    let glyph = rail_glyph(tab);
    if ui.animate_controls {
        ui.out.sprites.push(Sprite { key: format!("rail-{tab:?}"), r, draw: Drawn::Rail(glyph, size, color, factor), badge: None, magnify: false });
    } else {
        ui.p.icon(glyph, r, size * factor, color);
    }
}

fn rail_glyph(t: RailTab) -> char {
    match t {
        RailTab::Apps => g::APPS,
        RailTab::Folders => g::FOLDER,
        RailTab::Files => g::FILE,
        RailTab::Recent => g::CLOCK,
    }
}

fn rail_dot(t: RailTab, dark_surf: bool, c: &Palette) -> Color {
    let (acc, good, warn, _) = surface_colors(dark_surf, c);
    match t {
        RailTab::Apps => acc,
        RailTab::Folders => warn,
        RailTab::Files => good,
        RailTab::Recent => {
            if dark_surf {
                rgb(0xc4b5fd)
            } else {
                rgb(0x7c3aed)
            }
        }
    }
}

pub fn rail_count(st: &State, t: RailTab) -> usize {
    match t {
        RailTab::Apps => shelf_items(st, ShelfKind::Apps).len(),
        RailTab::Folders => shelf_count(st, ShelfKind::Folders, shelf_items(st, ShelfKind::Folders).len()),
        RailTab::Files => shelf_items(st, ShelfKind::Files).len(),
        RailTab::Recent => st.recent.len().min(24),
    }
}

pub fn rail_size(st: &State) -> (f32, f32) {
    let stage = rail_stage(st);
    let style = st.cfg.desktop.shelf_style;
    if style == DesktopShelfStyle::BentoGrid && stage != RailStage::Compact {
        let s = if stage == RailStage::Expanded { 202.0 } else { 190.0 };
        return (s, s);
    }
    let h = match style {
        DesktopShelfStyle::Ribbons => RAIL_RIBBON_H,
        DesktopShelfStyle::HaloRings => 224.0,
        DesktopShelfStyle::EventHorizon => 236.0,
        _ => RAIL_SPINE_H,
    };
    let w = match (style, stage) {
        (DesktopShelfStyle::Docked, RailStage::Compact) => 54.0,
        (DesktopShelfStyle::Ribbons | DesktopShelfStyle::EdgeNotch, RailStage::Compact) => 52.0,
        (DesktopShelfStyle::EventHorizon, RailStage::Compact) => 62.0,
        (DesktopShelfStyle::EventHorizon, RailStage::Focused) => 184.0,
        (DesktopShelfStyle::EventHorizon, RailStage::Expanded) => 208.0,
        (_, RailStage::Compact) => RAIL_COMPACT_W,
        (DesktopShelfStyle::Ribbons, RailStage::Focused) => RAIL_RIBBON_W,
        (DesktopShelfStyle::Docked, RailStage::Focused) => 154.0,
        (DesktopShelfStyle::OrigamiFold | DesktopShelfStyle::HaloRings, RailStage::Focused) => 172.0,
        (_, RailStage::Focused) => RAIL_SPINE_W,
        (DesktopShelfStyle::Ribbons, RailStage::Expanded) => 168.0,
        (DesktopShelfStyle::Docked, RailStage::Expanded) => 174.0,
        (DesktopShelfStyle::OrigamiFold | DesktopShelfStyle::HaloRings, RailStage::Expanded) => 190.0,
        (_, RailStage::Expanded) => RAIL_EXPANDED_W,
    };
    (w, h)
}

pub fn rail_pill_size(st: &State) -> (f32, f32) {
    let w = match rail_stage(st) {
        RailStage::Compact => RAIL_PILL_COMPACT_W,
        RailStage::Focused => RAIL_PILL_W,
        RailStage::Expanded => RAIL_PILL_EXPANDED_W,
    };
    (w, RAIL_PILL_H)
}

pub fn rail_radius(st: &State, w: f32, h: f32) -> f32 {
    if st.cfg.desktop.shelf_style == DesktopShelfStyle::EventHorizon {
        return 28.0;
    }
    if rail_stage(st) == RailStage::Compact {
        return (w / 2.0).min(24.0);
    }
    match st.cfg.desktop.shelf_style {
        DesktopShelfStyle::AngleGlow | DesktopShelfStyle::Bracket => 14.0,
        DesktopShelfStyle::OrigamiFold => 16.0,
        DesktopShelfStyle::Ribbons => 16.0,
        DesktopShelfStyle::EdgeNotch | DesktopShelfStyle::HaloRings | DesktopShelfStyle::Docked => 24.0,
        DesktopShelfStyle::BentoGrid => 22.0,
        _ if (h - RAIL_RIBBON_H).abs() < 2.0 => 16.0,
        _ => 20.0,
    }
}

/// Map a local `(x, y)` coordinate inside `What::DesktopRail` to the hovered `RailTab`.
pub fn rail_tab_at(st: &State, local_x: f32, local_y: f32) -> Option<RailTab> {
    let (w, h) = rail_size(st);
    if st.cfg.desktop.shelf_style == DesktopShelfStyle::BentoGrid && rail_stage(st) != RailStage::Compact {
        let pad = 10.0;
        let col = if local_x < w * 0.5 { 0 } else { 1 };
        let row = if local_y < h * 0.5 { 0 } else { 1 };
        if local_x >= pad * 0.5 && local_x <= w - pad * 0.5 && local_y >= pad * 0.5 && local_y <= h - pad * 0.5 {
            return Some(RailTab::ALL[row * 2 + col]);
        }
        return None;
    }
    let pad = if st.cfg.desktop.shelf_style == DesktopShelfStyle::Ribbons { 6.0 } else { 10.0 };
    let usable = (h - pad * 2.0).max(1.0);
    let slot = usable / RailTab::ALL.len() as f32;
    let idx = ((local_y - pad) / slot).floor() as isize;
    (0..RailTab::ALL.len() as isize).contains(&idx).then(|| RailTab::ALL[idx as usize])
}

fn desktop_item_cat(item: &smooth_core::desktop::DesktopItem) -> Category {
    smooth_core::apps::categorize(smooth_core::apps::AppInfo { id: &item.path, name: &item.name, target: &item.path, remove: &smooth_core::removal::Remove::No })
}

fn rail_apps_filtered(st: &State) -> Vec<usize> {
    let mut items = shelf_items(st, ShelfKind::Apps);
    if st.rail_cat != Category::All {
        items.retain(|&idx| st.desktop.get(idx).is_some_and(|d| desktop_item_cat(d) == st.rail_cat));
    }
    items
}

fn rail_app_categories(st: &State) -> Vec<Category> {
    let items = shelf_items(st, ShelfKind::Apps);
    let mut cats = vec![Category::All];
    for c in Category::GROUPS {
        if items.iter().any(|&idx| st.desktop.get(idx).is_some_and(|d| desktop_item_cat(d) == c)) {
            cats.push(c);
        }
    }
    cats
}

pub fn drawer_size(st: &State, tab: RailTab, max_h: f32) -> (f32, f32) {
    let w = DRAWER_W;
    let has_chips = tab == RailTab::Apps && rail_app_categories(st).len() > 2;
    let head = DRAWER_HEAD + if has_chips { DRAWER_CHIPS_H } else { 0.0 };
    let body = match tab {
        RailTab::Recent => {
            let n = st.recent.len().min(16);
            let rows = n.div_ceil(2).max(1) as f32;
            rows * 48.0 + SHELF_PAD * 2.0
        }
        RailTab::Apps => {
            let n = rail_apps_filtered(st).len();
            let cols = ((w - 2.0 * SHELF_PAD) / DRAWER_TILE_W).floor().max(2.0) as usize;
            let rows = n.div_ceil(cols).max(1) as f32;
            rows * TILE_H + SHELF_PAD * 2.0
        }
        RailTab::Folders => {
            let n = shelf_count(st, ShelfKind::Folders, shelf_items(st, ShelfKind::Folders).len());
            let cols = ((w - 2.0 * SHELF_PAD) / DRAWER_TILE_W).floor().max(2.0) as usize;
            let rows = n.div_ceil(cols).max(1) as f32;
            rows * TILE_H + SHELF_PAD * 2.0
        }
        RailTab::Files => {
            let n = shelf_items(st, ShelfKind::Files).len();
            let cols = ((w - 2.0 * SHELF_PAD) / DRAWER_TILE_W).floor().max(2.0) as usize;
            let rows = n.div_ceil(cols).max(1) as f32;
            rows * TILE_H + SHELF_PAD * 2.0
        }
    };
    let h = (head + body).clamp(210.0, max_h.clamp(210.0, 540.0));
    (w, h)
}

/// Draw the left-edge signature decorative chrome for all unified Adaptive Sidebar designs (A–F, H).
fn draw_rail_chrome(ui: &mut Ui, a: Rect, rad: f32, style: DesktopShelfStyle, stage: RailStage) {
    let (st, c) = (ui.st, ui.c);
    let compact = stage == RailStage::Compact;
    let expanded = stage == RailStage::Expanded;
    let (sw_a, sw_b) = st.cfg.look.gradient.swatch(c.accent);
    let glow_a = c.accent;
    let glow_b = if sw_b == sw_a { rgb(0xa78bfa) } else { sw_b };
    let boost = if expanded {
        1.0
    } else if compact {
        0.72
    } else {
        0.88
    };

    if is_clear(st) {
        ui.p.fill(a.inset(1.0, 1.0), rad, Color::BLACK.alpha(0.40));
        ui.p.stroke(a.inset(1.0, 1.0), rad, 0.9, Color::WHITE.alpha(0.24));
    } else if !c.dark && !matches!(style, DesktopShelfStyle::NeonBlade | DesktopShelfStyle::PaperLantern) {
        // Gentle frosted veil on light glass so dark wallpaper silhouettes never reduce label legibility.
        ui.p.fill(a.inset(1.0, 1.0), rad, Color::WHITE.alpha(0.24));
    }

    match style {
        DesktopShelfStyle::LiquidWave => {
            // A. Liquid Wave — glowing sinusoidal fluid wave along the left edge + soft liquid sheen.
            ui.p.clip(a);
            ui.p.radial_glow(a.x + 12.0, a.y + a.h * 0.28, 42.0, a.h * 0.46, glow_a.alpha(0.34 * boost));
            ui.p.radial_glow(a.x + 14.0, a.y + a.h * 0.74, 40.0, a.h * 0.44, glow_b.alpha(0.30 * boost));
            let x_base = a.x + 6.5;
            let amp = if compact { 3.6 } else { 6.2 };
            let y0 = a.y + 14.0;
            let y1 = a.bottom() - 14.0;
            let ym = (y0 + y1) * 0.5;
            let q1 = (y0 + ym) * 0.5;
            let q3 = (ym + y1) * 0.5;
            ui.p.quad((x_base, y0), (x_base + amp * 1.45, q1), (x_base, ym), 8.0, glow_a.alpha(0.30 * boost));
            ui.p.quad((x_base, ym), (x_base - amp * 0.85, q3), (x_base + 1.5, y1), 8.0, glow_b.alpha(0.28 * boost));
            ui.p.quad((x_base, y0), (x_base + amp * 1.45, q1), (x_base, ym), 3.0, glow_a.alpha(0.92 * boost));
            ui.p.quad((x_base, ym), (x_base - amp * 0.85, q3), (x_base + 1.5, y1), 3.0, glow_b.alpha(0.88 * boost));
            ui.p.quad((x_base - 0.6, y0 + 2.0), (x_base + amp * 1.15, q1), (x_base - 0.4, ym), 1.2, Color::WHITE.alpha(0.72 * boost));
            ui.p.unclip();
        }
        DesktopShelfStyle::AuroraGlass => {
            // B. Aurora Glass — seamless horizontal aurora gradient wash fading smoothly across the panel.
            ui.p.clip(a);
            ui.p.fill_gradient(a, rad, &[(0.0, glow_a.alpha(0.34 * boost)), (0.42, glow_b.alpha(0.16 * boost)), (1.0, glow_b.alpha(0.0))], true);
            ui.p.radial_glow(a.x + 14.0, a.y + 24.0, 56.0, 74.0, glow_a.alpha(0.30 * boost));
            ui.p.radial_glow(a.x + 16.0, a.bottom() - 26.0, 56.0, 74.0, glow_b.alpha(0.26 * boost));
            ui.p.unclip();
            ui.p.stroke(a.inset(1.0, 1.0), rad, 1.2, glow_a.alpha(0.45 * boost));
        }
        DesktopShelfStyle::AngleGlow => {
            // C. Angle Glow — crisp luminous angled corner bevels and electric perimeter highlight.
            let ins = a.inset(1.5, 1.5);
            ui.p.stroke(ins, rad, 1.4, glow_a.alpha(0.58 * boost));
            let bevel = if compact { 10.0 } else { 18.0 };
            ui.p.line(ins.x + 2.0, ins.y + bevel, ins.x + bevel, ins.y + 2.0, 2.2, Color::WHITE.alpha(0.75 * boost));
            ui.p.line(ins.right() - bevel, ins.y + 2.0, ins.right() - 2.0, ins.y + bevel, 1.6, glow_b.alpha(0.72 * boost));
            ui.p.line(ins.x + 2.0, ins.bottom() - bevel, ins.x + bevel, ins.bottom() - 2.0, 1.8, glow_b.alpha(0.68 * boost));
            ui.p.line(ins.x + 2.5, ins.y + bevel, ins.x + 2.5, ins.bottom() - bevel, 2.2, glow_a.alpha(0.78 * boost));
        }
        DesktopShelfStyle::Bracket => {
            // D. Bracket Glass — architectural luminous C-bracket hugging top-left, spine, and bottom-left.
            let ins = a.inset(2.0, 2.0);
            let arm = if compact { 16.0 } else { 38.0 };
            let col = glow_a.alpha(0.86 * boost);
            ui.p.stroke(ins, rad, 0.9, glow_a.alpha(0.24 * boost));
            ui.p.line(ins.x + 3.0, ins.y + 10.0, ins.x + 3.0, ins.bottom() - 10.0, 2.6, col);
            ui.p.line(ins.x + 3.0, ins.y + 10.0, ins.x + 3.0 + arm, ins.y + 2.0, 2.2, col);
            ui.p.line(ins.x + 3.0, ins.bottom() - 10.0, ins.x + 3.0 + arm, ins.bottom() - 2.0, 2.2, glow_b.alpha(0.76 * boost));
            ui.p.radial_glow(ins.x + 8.0, ins.cy(), 26.0, ins.h * 0.44, glow_a.alpha(0.18 * boost));
        }
        DesktopShelfStyle::Ribbons => {
            // E. Ribbon Flow — intertwining translucent layered silk wave ribbons along the left spine.
            ui.p.clip(a);
            let x0 = a.x + 5.5;
            let y0 = a.y + 12.0;
            let y1 = a.bottom() - 12.0;
            let ym = (y0 + y1) * 0.5;
            let q1 = (y0 + ym) * 0.5;
            let q3 = (ym + y1) * 0.5;
            ui.p.quad((x0, y0), (x0 + 7.5, q1), (x0 + 1.0, ym), 4.6, glow_a.alpha(0.36 * boost));
            ui.p.quad((x0 + 1.0, ym), (x0 - 4.0, q3), (x0 + 2.0, y1), 4.6, glow_b.alpha(0.34 * boost));
            ui.p.quad((x0 + 3.0, y0 + 6.0), (x0 - 2.5, q1), (x0 + 4.5, ym), 2.4, glow_b.alpha(0.80 * boost));
            ui.p.quad((x0 + 4.5, ym), (x0 + 9.0, q3), (x0 + 2.0, y1 - 4.0), 2.4, glow_a.alpha(0.82 * boost));
            ui.p.unclip();
        }
        DesktopShelfStyle::Spine => {
            // F. Vertical Accent — crisp full-height glowing accent spine bar along the far left.
            let bar = rect(a.x + 4.5, a.y + 14.0, 3.5, (a.h - 28.0).max(20.0));
            ui.p.radial_glow(bar.cx() + 2.0, bar.cy(), 18.0, bar.h * 0.48, glow_a.alpha(0.24 * boost));
            ui.p.fill_gradient(bar, 1.75, &[(0.0, glow_a.alpha(0.92 * boost)), (1.0, glow_b.alpha(0.86 * boost))], false);
        }
        DesktopShelfStyle::Docked => {
            // H. Glass Docked — sleek frosted inner icon dock capsule on the left holding circular medallions.
            let dock_w = if compact { a.w - 10.0 } else { 42.0 };
            let dock = rect(a.x + 5.0, a.y + 6.0, dock_w, (a.h - 12.0).max(24.0));
            let dark_surf = c.dark || is_clear(st);
            let dock_bg = if dark_surf { Color::WHITE.alpha(0.11) } else { Color::WHITE.alpha(0.62) };
            ui.p.fill(dock, (dock_w / 2.0).min(20.0), dock_bg);
            ui.p.stroke(dock, (dock_w / 2.0).min(20.0), 1.0, Color::WHITE.alpha(if dark_surf { 0.18 } else { 0.72 }));
        }
        DesktopShelfStyle::OrigamiFold => {
            // J. Origami Fold — faceted sky → violet → coral folded edge matching Mizu's Wave Wing mark.
            let fw = if compact { 7.0 } else { 12.0 };
            let strip = rect(a.x + 3.0, a.y + 10.0, fw, (a.h - 20.0).max(20.0));
            ui.p.fill_gradient(strip, 5.0, &[(0.0, rgb(0x0ea5e9).alpha(0.92 * boost)), (0.50, rgb(0x7c3aed).alpha(0.90 * boost)), (1.0, rgb(0xf43f5e).alpha(0.92 * boost))], false);
            // Crisp origami facet bevel lines cutting inward like folded glass wings.
            let mid_y = strip.cy();
            ui.p.line(strip.right() - 0.5, strip.y + 10.0, strip.x + fw * 0.44, mid_y, 1.5, Color::WHITE.alpha(0.76 * boost));
            ui.p.line(strip.x + fw * 0.44, mid_y, strip.right() - 0.5, strip.bottom() - 10.0, 1.5, Color::WHITE.alpha(0.72 * boost));
            ui.p.radial_glow(strip.right() + 5.0, mid_y, 26.0, strip.h * 0.45, rgb(0x818cf8).alpha(0.22 * boost));
            ui.p.stroke(a.inset(1.0, 1.0), rad, 1.0, Color::WHITE.alpha(if c.dark { 0.22 } else { 0.65 }));
        }
        DesktopShelfStyle::KoiGlow => {
            // K. Koi Glow — dual sky-blue & coral atmospheric mist glowing softly across frosted glass.
            ui.p.clip(a);
            ui.p.radial_glow(a.x + 18.0, a.y + a.h * 0.24, a.w * 0.58, a.h * 0.44, rgb(0x38bdf8).alpha(0.38 * boost));
            ui.p.radial_glow(a.x + 18.0, a.y + a.h * 0.76, a.w * 0.58, a.h * 0.44, rgb(0xfb7185).alpha(0.36 * boost));
            ui.p.unclip();
            ui.p.stroke(a.inset(1.0, 1.0), rad, 1.1, Color::WHITE.alpha(if c.dark { 0.22 } else { 0.72 }));
        }
        DesktopShelfStyle::BentoGrid => {
            // L. Bento Grid — subtle soft glass frame around the 2×2 frosted tiles.
            ui.p.stroke(a.inset(1.0, 1.0), rad, 1.1, Color::WHITE.alpha(if c.dark { 0.18 } else { 0.75 }));
        }
        DesktopShelfStyle::EdgeNotch => {
            // M. Edge Notch — flush left-edge petal tab with crisp 4px gradient spine and soft edge wash.
            ui.p.fill_gradient(a.inset(1.0, 1.0), rad, &[(0.0, glow_a.alpha(0.20 * boost)), (0.35, glow_a.alpha(0.05 * boost)), (1.0, glow_a.alpha(0.0))], true);
            let bar = rect(a.x + 2.5, a.y + 20.0, 3.8, (a.h - 40.0).max(20.0));
            ui.p.fill_gradient(bar, 1.9, &[(0.0, rgb(0x0ea5e9).alpha(0.95 * boost)), (1.0, glow_b.alpha(0.90 * boost))], false);
            ui.p.stroke(a.inset(1.0, 1.0), rad, 1.0, Color::WHITE.alpha(if c.dark || is_clear(st) { 0.22 } else { 0.65 }));
        }
        DesktopShelfStyle::HaloRings => {
            // N. Halo Rings — airy translucent glass shell with soft inner sheen.
            ui.p.stroke(a.inset(1.0, 1.0), rad, 1.1, Color::WHITE.alpha(if c.dark { 0.20 } else { 0.76 }));
        }
        DesktopShelfStyle::PaperLantern => {
            // O. Paper Lantern — warm Ghibli cream glass wash with terracotta-gold rim and lantern glow.
            ui.p.clip(a);
            let wash = if c.dark { rgb(0x3a2614).alpha(0.55) } else { rgb(0xfff7e6).alpha(0.68) };
            ui.p.fill(a.inset(1.0, 1.0), rad, wash);
            ui.p.radial_glow(a.cx(), a.y + 24.0, a.w * 0.65, a.h * 0.48, rgb(0xfb923c).alpha(if c.dark { 0.22 } else { 0.16 } * boost));
            ui.p.unclip();
            ui.p.stroke(a.inset(1.2, 1.2), rad, 1.4, rgb(0xea580c).alpha(if c.dark { 0.55 } else { 0.42 } * boost));
        }
        DesktopShelfStyle::NeonBlade => {
            // P. Neon Blade — dark obsidian glass card with glowing vertical cyan→violet→coral light-bar.
            ui.p.clip(a);
            ui.p.fill_gradient(a, rad, &[(0.0, rgb(0x101422).alpha(0.90)), (1.0, rgb(0x1a1e34).alpha(0.86))], true);
            let blade = rect(a.x + 5.5, a.y + 16.0, 3.8, (a.h - 32.0).max(20.0));
            ui.p.radial_glow(blade.cx() + 3.0, blade.cy(), 24.0, blade.h * 0.56, rgb(0x38bdf8).alpha(0.38 * boost));
            ui.p.fill_gradient(blade, 1.9, &[(0.0, rgb(0x38bdf8)), (0.5, rgb(0xa855f7)), (1.0, rgb(0xfb7185))], false);
            ui.p.unclip();
            ui.p.stroke(a.inset(1.0, 1.0), rad, 1.2, rgb(0x93c5fd).alpha(0.30 * boost));
        }
        DesktopShelfStyle::Pills | DesktopShelfStyle::WaterDroplets | DesktopShelfStyle::Cards | DesktopShelfStyle::EventHorizon => {}
    }
}

/// The compositor turns this small layer while the glyph stays upright.
pub(crate) fn orbit_particles(p: &smooth_compose::Painter, area: Rect, index: u8) {
    let (x, y) = (area.cx(), area.cy());
    let phase = 0.12 + f32::from(index) * 0.295;
    for (angle, radius, size, col) in [(phase, 16.5, 1.6, rgb(0xffca85)), (phase + 0.44, 18.0, 0.95, rgb(0xbbaaff))] {
        let (sin, cos) = (angle * std::f32::consts::TAU).sin_cos();
        let (sx, sy) = (x + radius * sin, y - radius * cos);
        for i in 0..4 {
            let end = angle - i as f32 * 0.018;
            p.arc(x, y, radius, size * 0.76, end - 0.018, end, col.alpha(0.66 - i as f32 * 0.16));
        }
        p.radial_glow(sx, sy, 4.5, 4.5, col.alpha(0.72));
        p.circle(sx, sy, size, col);
    }
}

fn draw_event_horizon(ui: &mut Ui, stage: RailStage) {
    let st = ui.st;
    let a = ui.p.area();
    let amber = rgb(0xffb775);
    let pearl = rgb(0xfff0de);
    let violet = rgb(0x9989ff);
    let rad = rail_radius(st, a.w, a.h);
    let active = st.rail_open.or_else(|| (st.rail_preview && st.rail_hover.is_none()).then_some(RailTab::Apps));
    let focus = st.rail_hover.or(active);
    let center = focus.and_then(|tab| RailTab::ALL.iter().position(|&t| t == tab));
    let rows = a.inset(6.0, 10.0);
    let step = rows.h / RailTab::ALL.len() as f32;
    let light_y = rows.y + (center.unwrap_or(1) as f32 + 0.5) * step;
    ui.p.fill_gradient(a, rad, &[(0.0, rgb(0x211725).alpha(0.9)), (0.47, rgb(0x080912).alpha(0.86)), (1.0, rgb(0x171630).alpha(0.84))], false);
    ui.p.stroke(a.inset(0.7, 0.7), rad, 1.0, amber.alpha(0.44));
    ui.p.stroke(a.inset(2.7, 2.7), rad - 2.0, 0.8, violet.alpha(0.18));
    // A warm reflection follows the selected row along the leading glass edge.
    let edge_y = light_y.clamp(a.y + 53.0, a.bottom() - 53.0);
    ui.p.radial_glow(a.x + 13.0, edge_y, 13.0, 48.0, amber.alpha(0.34));
    ui.p.fill_gradient(rect(a.x + 1.0, edge_y - 32.0, 1.7, 64.0), 0.85, &[(0.0, amber.alpha(0.0)), (0.5, pearl), (1.0, amber.alpha(0.0))], false);

    for (i, tab) in RailTab::ALL.into_iter().enumerate() {
        let selected = active == Some(tab);
        let lit = focus == Some(tab);
        let slot = rect(rows.x, rows.y + i as f32 * step, rows.w, step);
        let pill = slot.inset(0.0, 3.0);
        let title = rail_title(tab);
        if lit {
            ui.p.fill_gradient(pill, 22.0, &[(0.0, amber.alpha(0.24)), (0.56, amber.alpha(0.1)), (1.0, violet.alpha(0.14))], true);
            ui.p.stroke(pill, 22.0, 0.95, amber.alpha(0.46));
        }
        let s = ui.spot(pill, title, 22.0, Act::RailSelect(tab));
        s.alt = Act::Open(What::Menu(Menu::DesktopCard));
        s.role = Role::Toggle(selected);

        // Only the artwork moves. Fixed row bounds keep adjacent targets stable.
        let pull = if st.reduced_motion() {
            0.0
        } else {
            match center.map(|n| n.abs_diff(i)) {
                Some(0) => 1.0,
                Some(1) => 0.28,
                _ => 0.0,
            }
        };
        let x = pill.x + 25.0 + 3.0 * pull;
        let y = pill.cy();
        let ring = rect(x - 23.0, y - 23.0, 46.0, 46.0);
        let glow = if lit { amber } else { violet };
        ui.p.radial_glow(x, y, 23.0, 23.0, glow.alpha(if lit { 0.79 } else { 0.34 }));
        ui.p.circle(x, y, 15.6, rgb(0x070710).alpha(0.91));
        ui.p.ellipse_stroke(x, y, 16.5, 16.5, 0.8, glow.alpha(if lit { 0.84 } else { 0.45 }));
        if ui.animate_controls {
            ui.out.sprites.push(Sprite { key: format!("orbit-{tab:?}"), r: ring, draw: Drawn::Orbit(i as u8), badge: None, magnify: false });
        } else {
            orbit_particles(ui.p, ring, i as u8);
        }
        rail_icon_scaled(ui, tab, ring.center(24.0, 24.0), 14.0, if lit { amber } else { pearl }, 1.0 + 0.26 * pull);
        if stage != RailStage::Compact {
            let mut text = pill;
            text.cut_left(54.0);
            text.cut_right(12.0);
            if stage == RailStage::Expanded {
                let count = rail_count(st, tab).to_string();
                let width = (ui.p.measure(&count, 10.5, 600) + 12.0).max(21.0);
                let badge = text.cut_right(width).center(width, 19.0);
                ui.p.fill(badge, 9.5, if lit { amber } else { Color::WHITE.alpha(0.09) });
                ui.center(&count, badge, 10.5, 600, if lit { rgb(0x241425) } else { pearl });
                text.cut_right(4.0);
            } else if lit {
                let tip = text.cut_right(12.0);
                ui.p.circle(tip.cx(), tip.cy(), 2.0, amber);
            }
            d_text(ui, title, text, 13.0, if lit { 650 } else { 500 }, if lit { pearl } else { rgb(0xd6d4e7) }, None);
        }
    }
}

/// Draw the unified left-edge Adaptive Sidebar.
pub fn draw_rail(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let style = st.cfg.desktop.shelf_style;
    let stage = rail_stage(st);
    let compact = stage == RailStage::Compact;
    let expanded = stage == RailStage::Expanded;
    if style == DesktopShelfStyle::EventHorizon && c.edge.is_none() {
        draw_event_horizon(ui, stage);
        return;
    }
    let neon = style == DesktopShelfStyle::NeonBlade;
    let lantern = style == DesktopShelfStyle::PaperLantern;
    let dark_surf = neon || (c.dark && !lantern) || (is_clear(st) && !lantern);
    let di = if neon {
        DeskInk { text: rgb(0xf1f5f9), dim: rgb(0xcbd5e1), faint: rgb(0x94a3b8), track: Color::WHITE.alpha(0.14), shadow: None }
    } else if lantern {
        if c.dark {
            DeskInk { text: rgb(0xfef3c7), dim: rgb(0xfde68a), faint: rgb(0xd97706), track: Color::WHITE.alpha(0.14), shadow: None }
        } else {
            DeskInk { text: rgb(0x2b1d12), dim: rgb(0x5c4330), faint: rgb(0x8a6a50), track: Color::BLACK.alpha(0.08), shadow: None }
        }
    } else {
        ink(st, &c)
    };
    let a = ui.p.area();
    let ribbons = style == DesktopShelfStyle::Ribbons;
    let docked = style == DesktopShelfStyle::Docked;
    let halo = style == DesktopShelfStyle::HaloRings;
    let rad = rail_radius(st, a.w, a.h);

    draw_rail_chrome(ui, a, rad, style, stage);

    // L. Bento Grid — 2×2 frosted glass tiles when Focused or Expanded!
    if style == DesktopShelfStyle::BentoGrid && !compact {
        let inner = a.inset(10.0, 10.0);
        let gap = 8.0;
        let tw = (inner.w - gap) * 0.5;
        let th = (inner.h - gap) * 0.5;
        for (i, tab) in RailTab::ALL.into_iter().enumerate() {
            let col = (i % 2) as f32;
            let row = (i / 2) as f32;
            let tile = rect(inner.x + col * (tw + gap), inner.y + row * (th + gap), tw, th);
            let active = st.rail_open == Some(tab) || (st.rail_preview && st.rail_hover.is_none() && tab == RailTab::Apps);
            let pending = st.rail_hover == Some(tab);
            let lit = active || pending;
            let dot = rail_dot(tab, dark_surf, &c);
            let title = rail_title(tab);
            let count = rail_count(st, tab);

            let tile_bg = if lit {
                dot.alpha(if dark_surf { 0.28 } else { 0.16 })
            } else if dark_surf {
                Color::WHITE.alpha(0.11)
            } else {
                Color::WHITE.alpha(0.76)
            };
            ui.p.fill(tile, 15.0, tile_bg);
            ui.p.stroke(tile, 15.0, if lit { 1.4 } else { 1.0 }, if lit { dot.alpha(0.82) } else { Color::WHITE.alpha(if dark_surf { 0.20 } else { 0.85 }) });
            ui.p.circle(tile.right() - 10.0, tile.y + 10.0, if active { 3.5 } else { 2.8 }, dot);
            if expanded && count > 0 {
                let cs = count.to_string();
                let cw = (ui.p.measure(&cs, 10.0, 600) + 9.0).max(18.0);
                draw_count_badge(ui, rect(tile.x + 7.0, tile.y + 6.0, cw, 16.0), &cs, 10.0, dot, lit, dark_surf, di.text);
            }
            rail_icon(ui, tab, rect(tile.cx() - 13.0, tile.cy() - 20.0, 26.0, 26.0), 17.5, if lit { dot } else { di.text });
            d_center(ui, title, rect(tile.x + 4.0, tile.cy() + 9.0, tile.w - 8.0, 18.0), 12.0, if lit { 700 } else { 600 }, di.text, di.shadow);

            let s = ui.spot(tile, title, 15.0, Act::RailSelect(tab));
            s.alt = Act::Open(What::Menu(Menu::DesktopCard));
            s.role = Role::Toggle(active);
        }
        return;
    }

    let pad_y = if ribbons { 6.0 } else { 10.0 };
    let pad_l = match style {
        DesktopShelfStyle::Docked => 5.0,
        DesktopShelfStyle::OrigamiFold if !compact => 18.0,
        DesktopShelfStyle::NeonBlade if !compact => 15.0,
        DesktopShelfStyle::Ribbons | DesktopShelfStyle::EdgeNotch if !compact => 11.0,
        DesktopShelfStyle::LiquidWave | DesktopShelfStyle::Spine if !compact => 12.0,
        _ if compact => 6.0,
        _ => 10.0,
    };
    let pad_r = if compact || ribbons { 6.0 } else { 9.0 };
    let mut col = rect(a.x + pad_l, a.y + pad_y, (a.w - pad_l - pad_r).max(1.0), (a.h - pad_y * 2.0).max(1.0));
    let row_h = col.h / RailTab::ALL.len() as f32;

    for tab in RailTab::ALL {
        let slot = col.cut_top(row_h);
        let active = st.rail_open == Some(tab) || (st.rail_preview && st.rail_hover.is_none() && tab == RailTab::Apps);
        let pending = st.rail_hover == Some(tab);
        let lit = active || pending;
        let dot = rail_dot(tab, dark_surf, &c);
        let title = rail_title(tab);
        let count = rail_count(st, tab);

        let pill = if compact {
            slot.center((slot.w).min(42.0), (slot.h - 6.0).min(40.0))
        } else if ribbons {
            let right_inset = if lit { 0.0 } else { 8.0 };
            rect(slot.x, slot.y + 3.0, (slot.w - right_inset).max(20.0), (slot.h - 6.0).max(24.0))
        } else {
            slot.inset(0.0, 3.0)
        };
        let pill_rad = if compact {
            (pill.h / 2.0).min(16.0)
        } else if style == DesktopShelfStyle::AngleGlow {
            10.0
        } else {
            13.0
        };

        if lit {
            let bg = if neon {
                dot.alpha(if active { 0.24 } else { 0.14 })
            } else if lantern {
                rgb(0xf97316).alpha(if active { 0.22 } else { 0.12 })
            } else if dark_surf {
                Color::WHITE.alpha(if active { 0.20 } else { 0.12 })
            } else {
                Color::WHITE.alpha(if active { 0.84 } else { 0.58 })
            };
            ui.p.fill(pill, pill_rad, bg);
            ui.p.stroke(pill, pill_rad, 1.1, dot.alpha(if active { 0.65 } else { 0.34 }));
            if matches!(style, DesktopShelfStyle::Spine | DesktopShelfStyle::LiquidWave | DesktopShelfStyle::Bracket) && !compact {
                let bar = rect(pill.x + 3.5, pill.cy() - 9.0, 3.2, 18.0);
                ui.p.fill(bar, 1.6, dot);
            }
        } else if ribbons && !compact {
            ui.p.fill(pill, pill_rad, if dark_surf { Color::WHITE.alpha(0.08) } else { c.card.alpha(0.40) });
        }

        let s = ui.spot(pill, title, pill_rad, Act::RailSelect(tab));
        s.alt = Act::Open(What::Menu(Menu::DesktopCard));
        s.role = Role::Toggle(active);

        if compact {
            // Stage 1 (Compact): Pure icons + subtle status dot — zero text overflow!
            if docked || halo {
                let disc = pill.center(32.0, 32.0);
                ui.p.fill(
                    disc,
                    16.0,
                    if lit {
                        dot.alpha(0.24)
                    } else if dark_surf {
                        Color::WHITE.alpha(0.12)
                    } else {
                        c.card.alpha(0.78)
                    },
                );
                if halo {
                    ui.p.ring(disc.cx(), disc.cy(), 15.0, 2.0, 1.0, dot, dot);
                }
            }
            rail_icon(ui, tab, pill.center(22.0, 22.0), 15.0, if lit { dot } else { di.dim });
            if !halo {
                ui.p.circle(pill.right() - 7.0, pill.bottom() - 7.0, 2.4, dot.alpha(if lit { 0.95 } else { 0.65 }));
            }
        } else if docked {
            // H. Glass Docked in Focused/Expanded: circular icon medallion inside the left dock + crisp label to the right.
            let mut inner = pill;
            let disc_slot = inner.cut_left(42.0);
            let disc = disc_slot.center(32.0, 32.0);
            ui.p.fill(
                disc,
                16.0,
                if lit {
                    dot.alpha(0.24)
                } else if dark_surf {
                    Color::WHITE.alpha(0.12)
                } else {
                    c.card.alpha(0.80)
                },
            );
            if lit {
                ui.p.stroke(disc, 16.0, 1.1, dot.alpha(0.65));
            }
            rail_icon(ui, tab, disc, 14.5, if lit { dot } else { di.dim });
            inner.cut_left(8.0);
            if expanded {
                let dr = inner.cut_right(14.0);
                if active {
                    ui.p.circle(dr.cx(), dr.cy(), 5.5, dot.alpha(0.25));
                }
                ui.p.circle(dr.cx(), dr.cy(), 3.2, dot);
            }
            d_text(ui, title, inner, 13.0, if lit { 600 } else { 500 }, di.text, di.shadow);
        } else if halo {
            // N. Halo Rings: glowing color-coded circular ring around each tab icon!
            let mut inner = pill.inset(6.0, 0.0);
            let disc_slot = inner.cut_left(34.0);
            let disc = disc_slot.center(30.0, 30.0);
            ui.p.radial_glow(disc.cx(), disc.cy(), 19.0, 19.0, dot.alpha(if lit { 0.34 } else { 0.16 }));
            ui.p.fill(disc, 15.0, if dark_surf { rgb(0x161926).alpha(0.88) } else { Color::WHITE.alpha(0.92) });
            ui.p.ring(disc.cx(), disc.cy(), 14.5, if lit { 2.4 } else { 1.9 }, 1.0, dot, dot);
            rail_icon(ui, tab, disc, 13.5, if lit { dot } else { di.text });
            inner.cut_left(9.0);
            if expanded && count > 0 {
                let cs = count.to_string();
                let cw = (ui.p.measure(&cs, 10.5, 600) + 10.0).max(20.0);
                let br = inner.cut_right(cw).center(cw, 18.0);
                draw_count_badge(ui, br, &cs, 10.5, dot, lit, dark_surf, di.text);
                inner.cut_right(4.0);
            }
            d_text(ui, title, inner, 13.0, if lit { 600 } else { 500 }, di.text, di.shadow);
        } else {
            // Focused / Expanded unified styles (A–F, J, K, M, O, P).
            let mut inner = pill.inset(10.0, 0.0);
            if lit && matches!(style, DesktopShelfStyle::Spine | DesktopShelfStyle::LiquidWave | DesktopShelfStyle::Bracket) {
                inner.cut_left(3.0);
            }
            let ic = inner.cut_left(18.0);
            rail_icon(ui, tab, ic.center(18., 18.), 14.5, if lit { dot } else { di.dim });
            inner.cut_left(8.0);
            if expanded {
                // Stage 3 (Expanded): colored status dot + count pill!
                let dr = inner.cut_right(12.0);
                if active {
                    ui.p.circle(dr.cx(), dr.cy(), 5.6, dot.alpha(0.26));
                }
                ui.p.circle(dr.cx(), dr.cy(), 3.2, dot);
                if count > 0 {
                    inner.cut_right(4.0);
                    let cs = count.to_string();
                    let cw = (ui.p.measure(&cs, 10.5, 600) + 10.0).max(20.0);
                    let br = inner.cut_right(cw).center(cw, 18.0);
                    draw_count_badge(ui, br, &cs, 10.5, dot, lit, dark_surf, di.text);
                    inner.cut_right(4.0);
                }
            } else if ribbons || neon || matches!(style, DesktopShelfStyle::OrigamiFold | DesktopShelfStyle::KoiGlow | DesktopShelfStyle::EdgeNotch | DesktopShelfStyle::PaperLantern) {
                let dr = inner.cut_right(12.0);
                ui.p.circle(dr.cx(), dr.cy(), 3.0, dot.alpha(if lit { 0.95 } else { 0.68 }));
            }
            d_text(ui, title, inner, 13.0, if lit { 600 } else { 500 }, di.text, di.shadow);
        }
    }
}

/// Draw an individual sculpted Floating Pill (`Pills` — G. Floating Pills, or `WaterDroplets` — I. Water Droplets).
pub fn draw_rail_pill(ui: &mut Ui, tab: RailTab) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let a = ui.p.area();
    let rad = (a.h / 2.0).min(24.0);
    let stage = rail_stage(st);
    let compact = stage == RailStage::Compact;
    let expanded = stage == RailStage::Expanded;
    let droplet = st.cfg.desktop.shelf_style == DesktopShelfStyle::WaterDroplets;
    let active = st.rail_open == Some(tab) || (st.rail_preview && st.rail_hover.is_none() && tab == RailTab::Apps);
    let pending = st.rail_hover == Some(tab);
    let lit = active || pending;
    let dark_surf = c.dark || is_clear(st);
    let dot = rail_dot(tab, dark_surf, &c);
    let title = rail_title(tab);
    let (sw_a, sw_b) = st.cfg.look.gradient.swatch(c.accent);
    let drop_b = if sw_b == sw_a { rgb(0x818cf8) } else { sw_b };

    if droplet {
        // I. Water Droplets — glossy liquid gradient pill on active/hover, soft aqua glass droplet at rest.
        if active {
            ui.p.fill_gradient(a.inset(1.0, 1.0), rad, &[(0.0, rgb(0x38bdf8)), (1.0, drop_b)], true);
            ui.p.stroke(a.inset(1.2, 1.2), rad, 1.3, Color::WHITE.alpha(0.75));
        } else {
            let idle_a = if dark_surf { Color::BLACK.alpha(0.42) } else { Color::WHITE.alpha(0.78) };
            let idle_b = if dark_surf { rgb(0x38bdf8).alpha(0.24) } else { rgb(0xbae6fd).alpha(0.58) };
            ui.p.fill_gradient(a.inset(1.0, 1.0), rad, &[(0.0, idle_a), (1.0, idle_b)], true);
            ui.p.stroke(a.inset(1.0, 1.0), rad, if pending { 1.4 } else { 1.1 }, if pending { dot.alpha(0.78) } else { Color::WHITE.alpha(if dark_surf { 0.25 } else { 0.88 }) });
        }
        // Subtle specular water droplet highlight along the top curve.
        ui.p.line(a.x + 14.0, a.y + 4.5, a.right() - 16.0, a.y + 4.5, 1.2, Color::WHITE.alpha(if active { 0.45 } else { 0.35 }));
    } else {
        if is_clear(st) {
            ui.p.fill(a.inset(1.0, 1.0), rad, Color::BLACK.alpha(0.36));
        }
        if lit {
            ui.p.fill(a.inset(1.0, 1.0), rad, dot.alpha(if c.dark { 0.16 } else { 0.12 }));
            ui.p.stroke(a.inset(1.2, 1.2), rad, if active { 1.8 } else { 1.2 }, dot.alpha(if active { 0.88 } else { 0.45 }));
        } else if is_clear(st) {
            ui.p.stroke(a.inset(1.0, 1.0), rad, 0.9, Color::WHITE.alpha(0.22));
        }
    }

    let s = ui.spot(a.inset(2.0, 2.0), title, rad, Act::RailSelect(tab));
    s.alt = Act::Open(What::Menu(Menu::DesktopCard));
    s.role = Role::Toggle(active);

    let fg = if droplet && active { Color::WHITE } else { di.text };
    let ic_col = if droplet && active {
        Color::WHITE
    } else if lit {
        dot
    } else {
        di.dim
    };
    let dot_col = if droplet && active {
        Color::WHITE
    } else if lit || expanded {
        dot
    } else {
        dot.alpha(0.72)
    };

    if compact {
        rail_icon(ui, tab, a.center(22.0, 22.0), 16.0, ic_col);
        ui.p.circle(a.right() - 10.0, a.bottom() - 10.0, 2.6, dot_col);
    } else {
        let mut inner = a.inset(15.0, 0.0);
        let ic = inner.cut_left(20.0);
        rail_icon(ui, tab, ic.center(20., 20.), 15.5, ic_col);
        inner.cut_left(9.0);
        let dr = inner.cut_right(14.0);
        if active || expanded {
            ui.p.circle(dr.cx(), dr.cy(), 6.5, dot_col.alpha(if active { 0.28 } else { 0.16 }));
        }
        ui.p.circle(dr.cx(), dr.cy(), 3.5, dot_col);
        d_text(ui, title, inner, 13.5, if lit { 600 } else { 500 }, fg, if droplet && active { None } else { di.shadow });
    }
}

/// Draw the blooming Hover Rail Drawer header + category filter chips + scrollable body declaration.
pub fn draw_drawer(ui: &mut Ui, tab: RailTab) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let dark_surf = c.dark || is_clear(st);
    let (acc, _, _, _) = surface_colors(dark_surf, &c);
    let dot = rail_dot(tab, dark_surf, &c);
    let title = rail_title(tab);
    let count = rail_count(st, tab);
    let full = ui.p.area();
    let mut a = full;

    if is_clear(st) {
        ui.p.fill(full.inset(1.0, 1.0), 22.0, Color::BLACK.alpha(0.46));
        ui.p.stroke(full.inset(1.0, 1.0), 22.0, 1.0, Color::WHITE.alpha(0.24));
    } else {
        if !c.dark {
            ui.p.fill(full.inset(1.0, 1.0), 22.0, Color::WHITE.alpha(0.22));
        }
        ui.p.stroke(full.inset(0.8, 0.8), 22.0, 1.0, dot.alpha(if c.dark { 0.24 } else { 0.16 }));
    }

    let head = a.cut_top(DRAWER_HEAD);
    let mut row = head.inset(16.0, 8.0);
    let dr = row.cut_left(10.0);
    ui.p.circle(dr.cx(), dr.cy(), 4.0, dot);
    row.cut_left(8.0);

    // Pin-open button on far right.
    let pin_r = row.cut_right(30.0).center(28.0, 28.0);
    if st.rail_pinned {
        ui.p.fill(pin_r, 9.0, acc.alpha(0.24));
    }
    let pin_tip = if st.rail_pinned { tr("Unpin drawer") } else { tr("Pin drawer open") };
    let ps = ui.spot(pin_r, pin_tip, 9.0, Act::RailPin);
    ps.tip = Some(pin_tip.into());
    ps.role = Role::Toggle(st.rail_pinned);
    ui.p.icon(if st.rail_pinned { g::UNPIN } else { g::PIN }, pin_r, 13.0, if st.rail_pinned { acc } else { di.dim });
    row.cut_right(4.0);

    // Sort button for Apps tab.
    if tab == RailTab::Apps {
        let sr = row.cut_right(30.0).center(28.0, 28.0);
        let by_cat = st.cfg.desktop.sort == DesktopSort::Category;
        let tip = if by_cat { tr("Sort A–Z") } else { tr("Sort by category") };
        let ss = ui.spot(
            sr,
            tip,
            9.0,
            Act::Set(Rc::new(|cfg| {
                cfg.desktop.sort = if cfg.desktop.sort == DesktopSort::Category { DesktopSort::Name } else { DesktopSort::Category };
            })),
        );
        ss.tip = Some(tip.into());
        ui.p.icon(g::APPS, sr, 13.0, if by_cat { acc } else { di.dim });
        row.cut_right(6.0);
    }

    // Title + count pill.
    let tw = ui.p.measure(title, 15.0, 600) + 4.0;
    d_text(ui, title, row.cut_left(tw), 15.0, 600, di.text, di.shadow);
    row.cut_left(6.0);
    let cs = count.to_string();
    let cw = (ui.p.measure(&cs, 11.5, 600) + 14.0).max(24.0);
    let badge = row.cut_left(cw).center(cw, 20.0);
    draw_count_badge(ui, badge, &cs, 11.5, dot, true, dark_surf, di.text);

    // Category filter chips row on Apps tab (just like Design 3!).
    if tab == RailTab::Apps {
        let cats = rail_app_categories(st);
        if cats.len() > 2 {
            let mut chip_row = a.cut_top(DRAWER_CHIPS_H).inset(14.0, 4.0);
            for cat in cats {
                let label = tr(cat.key());
                let w = (ui.p.measure(label, 11.5, 600) + 18.0).min(chip_row.w);
                if w < 26.0 || chip_row.w < w {
                    break;
                }
                let r = chip_row.cut_left(w);
                let active = st.rail_cat == cat;
                let bg = if active {
                    acc
                } else if dark_surf {
                    Color::WHITE.alpha(0.13)
                } else {
                    Color::BLACK.alpha(0.08)
                };
                let fg = if active {
                    on_color(acc)
                } else if dark_surf {
                    Color::WHITE.alpha(0.88)
                } else {
                    di.dim
                };
                ui.p.fill(r, r.h / 2.0, bg);
                ui.center(label, r, 11.5, 600, fg);
                let s = ui.spot(r, label, r.h / 2.0, Act::RailCategory(cat));
                s.role = Role::Radio(active);
                chip_row.cut_left(6.0);
            }
        }
    }

    let body_area = rect(a.x + SHELF_PAD, a.y + 2.0, (a.w - 2.0 * SHELF_PAD).max(1.0), (a.h - SHELF_PAD - 2.0).max(1.0));
    let total = match tab {
        RailTab::Recent => {
            let n = st.recent.len().min(24);
            n.div_ceil(2).max(1) as f32 * 48.0
        }
        _ => {
            let n = match tab {
                RailTab::Apps => rail_apps_filtered(st).len(),
                RailTab::Folders => shelf_count(st, ShelfKind::Folders, shelf_items(st, ShelfKind::Folders).len()),
                RailTab::Files => shelf_items(st, ShelfKind::Files).len(),
                RailTab::Recent => 0,
            };
            let cols = (body_area.w / DRAWER_TILE_W).floor().max(2.0) as usize;
            n.div_ceil(cols).max(1) as f32 * TILE_H
        }
    };
    ui.out.body = Some((body_area, total));
}

pub fn body_drawer(ui: &mut Ui, tab: RailTab) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let mut a = ui.p.area();

    if tab == RailTab::Recent {
        if st.recent.is_empty() {
            d_center(ui, tr("No recent files yet"), a, 12.5, 400, di.faint, di.shadow);
            return;
        }
        for pair in st.recent.iter().take(24).collect::<Vec<_>>().chunks(2) {
            let row = a.cut_top(48.0);
            for ((name, path), cell) in pair.iter().zip(row.columns(2, 8.0)) {
                let q = cell.inset(2.0, 4.0);
                let s = ui.spot(q, name, 12.0, Act::DesktopLaunch(path.clone()));
                s.alt = Act::Open(What::Menu(Menu::File(path.clone())));
                s.tip = Some(path.clone());
                if !ui.p.sees(q) {
                    continue;
                }
                ui.p.fill(q, 12.0, if c.dark || is_clear(st) { Color::WHITE.alpha(0.12) } else { c.card.alpha(0.55) });
                let mut inner = q.inset(10.0, 0.0);
                let ic = inner.cut_left(24.0).center(24.0, 24.0);
                let key = format!("desk:recent:{path}");
                let draw = match st.icon(path) {
                    Some(bmp) => Drawn::Icon(bmp, 5.0),
                    None => Drawn::Letter(name.clone()),
                };
                ui.out.sprites.push(Sprite { key, r: ic, draw, badge: None, magnify: false });
                inner.cut_left(8.0);
                d_text(ui, name, inner, 12.5, 500, di.text, di.shadow);
            }
        }
        return;
    }

    let mut tiles: Vec<TileKind> = vec![];
    match tab {
        RailTab::Apps => tiles.extend(rail_apps_filtered(st).into_iter().map(TileKind::Item)),
        RailTab::Folders => {
            if st.cfg.desktop.recycle_bin {
                tiles.push(TileKind::RecycleBin);
            }
            tiles.extend(shelf_items(st, ShelfKind::Folders).into_iter().map(TileKind::Item));
        }
        RailTab::Files => tiles.extend(shelf_items(st, ShelfKind::Files).into_iter().map(TileKind::Item)),
        RailTab::Recent => {}
    }

    if tiles.is_empty() {
        d_center(ui, tr("Nothing here yet"), a, 12.5, 400, di.faint, di.shadow);
        return;
    }

    let cols = (a.w / DRAWER_TILE_W).floor().max(2.0) as usize;
    let key_prefix = match tab {
        RailTab::Apps => "apps",
        RailTab::Folders => "folders",
        RailTab::Files => "files",
        RailTab::Recent => "recent",
    };
    for row in tiles.chunks(cols) {
        for (tile, r) in row.iter().zip(a.cut_top(TILE_H).columns(cols, 0.0)) {
            let q = r.inset(3.0, 3.0);
            let label_box = rect(q.x + 4.0, q.bottom() - 24.0, q.w - 8.0, 18.0);
            match tile {
                TileKind::RecycleBin => {
                    let name = tr("Recycle Bin");
                    let clipped = ui.p.measure(name, 11.5, 400) > label_box.w;
                    let pic_key = "drawer:recycle".to_string();
                    let s = ui.spot(q, name, 14.0, Act::DesktopLaunch("shell:RecycleBinFolder".into()));
                    s.alt = Act::Open(What::Menu(Menu::DesktopRecycleBin));
                    s.pic = Some(pic_key.clone());
                    if clipped {
                        s.tip = Some(name.into());
                    }
                    if !ui.p.sees(q) {
                        continue;
                    }
                    let icon_key = if st.recycle_full { "sys:recycle-full" } else { "sys:recycle-empty" };
                    let draw = match st.icon(icon_key) {
                        Some(bmp) => Drawn::Icon(bmp, 7.0),
                        None => Drawn::Letter(name.into()),
                    };
                    ui.out.sprites.push(Sprite { key: pic_key, r: rect(q.cx() - 19.0, q.y + 9.0, 38.0, 38.0), draw, badge: None, magnify: false });
                    d_center(ui, name, label_box, 11.5, 500, di.text, di.shadow);
                }
                TileKind::Item(idx) => {
                    let item = &st.desktop[*idx];
                    let clipped = ui.p.measure(&item.name, 11.5, 400) > label_box.w;
                    let pic_key = format!("drawer:{key_prefix}:{}", item.path);
                    let s = ui.spot(q, &item.name, 14.0, Act::DesktopLaunch(item.path.clone()));
                    s.alt = Act::Open(What::Menu(Menu::DesktopFile(item.path.clone())));
                    s.pic = Some(pic_key.clone());
                    if clipped {
                        s.tip = Some(item.name.clone());
                    }
                    if !ui.p.sees(q) {
                        continue;
                    }
                    let draw = match st.icon(&item.path) {
                        Some(bmp) => Drawn::Icon(bmp, 7.0),
                        None => Drawn::Letter(item.name.clone()),
                    };
                    ui.out.sprites.push(Sprite { key: pic_key, r: rect(q.cx() - 19.0, q.y + 9.0, 38.0, 38.0), draw, badge: None, magnify: false });
                    d_center(ui, &item.name, label_box, 11.5, 500, di.text, di.shadow);
                }
            }
        }
    }
}

pub fn is_collapsed(st: &State, k: ShelfKind) -> bool {
    st.cfg.desktop.collapsed.iter().any(|c| c == k.key())
}

/// Active desktop shelves after hidden filtering, sorting, and optional Recycle Bin inclusion.
pub fn shelf_groups(st: &State) -> Vec<(ShelfKind, Vec<usize>)> {
    let mut groups = desktop::group_filtered(&st.desktop, &st.cfg.desktop.hidden, st.cfg.desktop.sort);
    if st.cfg.desktop.recycle_bin && !groups.iter().any(|(k, _)| *k == ShelfKind::Folders) {
        let pos = usize::from(groups.first().is_some_and(|(k, _)| *k == ShelfKind::Apps));
        groups.insert(pos, (ShelfKind::Folders, vec![]));
    }
    groups
}

fn shelf_items(st: &State, k: ShelfKind) -> Vec<usize> {
    shelf_groups(st).into_iter().find(|(kind, _)| *kind == k).map_or(vec![], |(_, v)| v)
}

fn shelf_count(st: &State, k: ShelfKind, list_len: usize) -> usize {
    list_len + usize::from(k == ShelfKind::Folders && st.cfg.desktop.recycle_bin)
}

pub fn shelf_size(st: &State, k: ShelfKind, max_h: f32) -> (f32, f32) {
    if is_collapsed(st, k) {
        return (COLLAPSED_SHELF_W, SHELF_HEAD);
    }
    let w = st.cfg.desktop.layout.get(k.key()).map_or(SHELF_W, |b| b.w.clamp(MIN_SHELF_W, MAX_SHELF_W));
    let cols = shelf_cols(w);
    let count = shelf_count(st, k, shelf_items(st, k).len());
    let rows = count.div_ceil(cols).max(1) as f32;
    let body = rows * TILE_H + SHELF_PAD;
    (w, (SHELF_HEAD + body).min(max_h.max(MIN_SHELF_H)))
}

pub fn draw_shelf(ui: &mut Ui, k: ShelfKind) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let collapsed = is_collapsed(st, k);
    let list = shelf_items(st, k);
    let total_items = shelf_count(st, k, list.len());
    let full = ui.p.area();
    let mut a = full;
    let head = a.cut_top(SHELF_HEAD);
    let title = shelf_title(k);

    if is_clear(st) {
        // Subtle frosted pill behind the header in Clear mode so the shelf boundary & drag handle stay obvious.
        ui.p.fill(head.inset(6.0, 5.0), 12.0, Color::BLACK.alpha(0.24));
        ui.p.stroke(head.inset(6.0, 5.0), 12.0, 0.8, Color::WHITE.alpha(0.22));
    }

    let mut head_hit = head.inset(4.0, 4.0);
    let mut sort_rect = None;
    if k == ShelfKind::Apps && !collapsed {
        sort_rect = Some(head_hit.cut_right(28.0).center(26.0, 26.0));
    }

    let spot = ui.spot(head_hit, title, 14.0, Act::ToggleShelf(k));
    spot.alt = Act::Open(What::Menu(Menu::DesktopCard));
    spot.role = Role::Toggle(!collapsed);

    if let Some(sr) = sort_rect {
        let by_cat = st.cfg.desktop.sort == DesktopSort::Category;
        let tip = if by_cat { tr("Sort A–Z") } else { tr("Sort by category") };
        let s = ui.spot(
            sr,
            tip,
            9.0,
            Act::Set(Rc::new(|cfg| {
                cfg.desktop.sort = if cfg.desktop.sort == DesktopSort::Category { DesktopSort::Name } else { DesktopSort::Category };
            })),
        );
        s.tip = Some(tip.into());
        s.alt = Act::Open(What::Menu(Menu::DesktopCard));
        ui.p.icon(g::APPS, sr, 12.0, if by_cat { c.accent } else { di.faint });
    }

    let mut row = head_hit.inset(10.0, 0.0);
    let (acc, good, warn, _) = surface_colors(c.dark || is_clear(st), &c);
    let dot_col = match k {
        ShelfKind::Apps => acc,
        ShelfKind::Folders => warn,
        ShelfKind::Files => good,
    };
    let dot = row.cut_left(10.0);
    ui.p.circle(dot.cx(), dot.cy(), 3.5, dot_col);
    row.cut_left(8.0);
    ui.p.icon(if collapsed { g::RIGHT } else { g::DOWN }, row.cut_right(16.0), 11.5, di.faint);
    row.cut_right(6.0);
    let count = total_items.to_string();
    let cw = ui.p.measure(&count, 12.0, 400) + 4.0;
    d_right(ui, &count, row.cut_right(cw), 12.0, 400, di.faint, di.shadow);
    row.cut_right(6.0);
    d_text(ui, title, row, 13.0, 600, di.text, di.shadow);

    if !st.cfg.desktop.locked && !collapsed {
        let grip = di.faint.alpha(0.65);
        let (rx, by) = (full.right() - 8.5, full.bottom() - 8.5);
        ui.p.circle(rx, by, 1.2, grip);
        ui.p.circle(rx - 4.5, by, 1.2, grip);
        ui.p.circle(rx, by - 4.5, 1.2, grip);
    }

    if collapsed || total_items == 0 {
        return;
    }
    let cols = shelf_cols(full.w);
    let body_area = rect(a.x + SHELF_PAD, a.y, (a.w - 2.0 * SHELF_PAD).max(1.0), (a.h - SHELF_PAD).max(1.0));
    let total = total_items.div_ceil(cols) as f32 * TILE_H;
    ui.out.body = Some((body_area, total));
}

enum TileKind {
    RecycleBin,
    Item(usize),
}

pub fn body_shelf(ui: &mut Ui, k: ShelfKind) {
    let (st, c) = (ui.st, ui.c);
    if is_collapsed(st, k) {
        return;
    }
    let di = ink(st, &c);
    let mut tiles: Vec<TileKind> = vec![];
    if k == ShelfKind::Folders && st.cfg.desktop.recycle_bin {
        tiles.push(TileKind::RecycleBin);
    }
    tiles.extend(shelf_items(st, k).into_iter().map(TileKind::Item));

    let mut a = ui.p.area();
    let cols = shelf_cols(a.w + 2.0 * SHELF_PAD);
    for row in tiles.chunks(cols) {
        for (tile, r) in row.iter().zip(a.cut_top(TILE_H).columns(cols, 0.0)) {
            let q = r.inset(3.0, 3.0);
            let label_box = rect(q.x + 4.0, q.bottom() - 24.0, q.w - 8.0, 18.0);
            match tile {
                TileKind::RecycleBin => {
                    let name = tr("Recycle Bin");
                    let clipped = ui.p.measure(name, 11.5, 400) > label_box.w;
                    let pic_key = "desk:recycle".to_string();
                    let s = ui.spot(q, name, 14.0, Act::DesktopLaunch("shell:RecycleBinFolder".into()));
                    s.alt = Act::Open(What::Menu(Menu::DesktopRecycleBin));
                    s.pic = Some(pic_key.clone());
                    if clipped {
                        s.tip = Some(name.into());
                    }
                    if !ui.p.sees(q) {
                        continue;
                    }
                    let icon_key = if st.recycle_full { "sys:recycle-full" } else { "sys:recycle-empty" };
                    let draw = match st.icon(icon_key) {
                        Some(bmp) => Drawn::Icon(bmp, 7.0),
                        None => Drawn::Letter(name.into()),
                    };
                    ui.out.sprites.push(Sprite { key: pic_key, r: rect(q.cx() - 18.0, q.y + 10.0, 36.0, 36.0), draw, badge: None, magnify: false });
                    if is_clear(st) {
                        ui.p.fill(label_box.inset(-2.0, 0.0), 6.0, Color::BLACK.alpha(0.34));
                    }
                    d_center(ui, name, label_box, 11.5, 500, di.text, di.shadow);
                }
                TileKind::Item(idx) => {
                    let item = &st.desktop[*idx];
                    let clipped = ui.p.measure(&item.name, 11.5, 400) > label_box.w;
                    let pic_key = format!("desk:{}:{}", k.key(), item.path);
                    let s = ui.spot(q, &item.name, 14.0, Act::DesktopLaunch(item.path.clone()));
                    s.alt = Act::Open(What::Menu(Menu::DesktopFile(item.path.clone())));
                    s.pic = Some(pic_key.clone());
                    if clipped {
                        s.tip = Some(item.name.clone());
                    }
                    if !ui.p.sees(q) {
                        continue;
                    }
                    let draw = match st.icon(&item.path) {
                        Some(bmp) => Drawn::Icon(bmp, 7.0),
                        None => Drawn::Letter(item.name.clone()),
                    };
                    ui.out.sprites.push(Sprite { key: pic_key, r: rect(q.cx() - 18.0, q.y + 10.0, 36.0, 36.0), draw, badge: None, magnify: false });
                    if is_clear(st) {
                        ui.p.fill(label_box.inset(-2.0, 0.0), 6.0, Color::BLACK.alpha(0.34));
                    }
                    d_center(ui, &item.name, label_box, 11.5, 500, di.text, di.shadow);
                }
            }
        }
    }
}

fn sky_label(s: smooth_core::feeds::Sky) -> &'static str {
    use smooth_core::feeds::Sky;
    match s {
        Sky::Clear => tr("Clear"),
        Sky::Partly => tr("Partly"),
        Sky::Cloudy => tr("Cloudy"),
        Sky::Fog => tr("Fog"),
        Sky::Rain => tr("Rain"),
        Sky::Snow => tr("Snow"),
        Sky::Storm => tr("Storm"),
    }
}

pub fn draw_clock(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let compact = st.cfg.desktop.compact_widgets;
    let a = ui.p.area();
    if is_clear(st) {
        ui.p.fill(a.inset(2.0, 2.0), 18.0, Color::BLACK.alpha(0.30));
        ui.p.stroke(a.inset(2.0, 2.0), 18.0, 0.8, Color::WHITE.alpha(0.22));
    }

    let pad_x = if compact { 12.0 } else { 15.0 };
    let pad_y = if compact { 9.0 } else { 11.0 };
    let mut inner = a.inset(pad_x, pad_y);

    // Right side: dedicated built-in Weather capsule (always balanced, never leaves an empty half).
    let weather_w = if compact { 76.0 } else { 86.0 };
    let weather_r = inner.cut_right(weather_w);
    inner.cut_right(if compact { 8.0 } else { 10.0 });

    // Left side: crisp Time + compact Date clickable to open Home.
    let s_clock = ui.spot(inner.inset(-4.0, -3.0), tr("Clock and status"), 14.0, Act::Open(What::Home));
    s_clock.alt = Act::Open(What::Menu(Menu::DesktopCard));

    let time = st.clock(smooth_core::date::minutes(st.now));
    let time_h = if compact { 32.0 } else { 38.0 };
    d_text(ui, &time, inner.cut_top(time_h), if compact { 23.0 } else { 27.0 }, 700, di.text, di.shadow);
    inner.cut_top(if compact { 2.0 } else { 4.0 });
    let day = st.today();
    let mon = smooth_core::i18n::month(day.m);
    let mon_short: String = mon.chars().take(3).collect();
    let date_short = format!("{}, {} {}", smooth_core::i18n::weekday_short(day.weekday()), mon_short, day.d);
    d_text(ui, &date_short, inner, if compact { 11.5 } else { 12.2 }, 500, di.dim, di.shadow);

    // Weather pill surface & click target.
    let pill_bg = if is_clear(st) { Color::WHITE.alpha(0.14) } else { c.accent.alpha(if c.dark { 0.14 } else { 0.10 }) };
    let pill_rim = if is_clear(st) { Color::WHITE.alpha(0.20) } else { c.line };
    ui.p.fill(weather_r, 14.0, pill_bg);
    ui.p.stroke(weather_r, 14.0, 1.0, pill_rim);

    let weather_act = if st.weather.is_some() { Act::Open(What::Weather) } else { Act::Open(What::Settings(Page::Feeds)) };
    let s_w = ui.spot(weather_r, tr("Weather"), 14.0, weather_act);
    s_w.alt = Act::Open(What::Menu(Menu::DesktopCard));

    let mut wb = weather_r.inset(6.0, if compact { 6.0 } else { 8.0 });
    if let Some(w) = &st.weather {
        let deg = super::bar::degrees(st, w.temp);
        let glyph = super::bar::sky_glyph(w.sky, w.day);
        let top_line = format!("{glyph} {deg}");
        d_center(ui, &top_line, wb.cut_top(if compact { 26.0 } else { 30.0 }), if compact { 15.0 } else { 17.0 }, 700, di.text, di.shadow);
        let sub = if let Some(today) = w.days.first() { format!("{} / {}", super::bar::degrees(st, today.high), super::bar::degrees(st, today.low)) } else { sky_label(w.sky).into() };
        d_center(ui, &sub, wb, if compact { 10.5 } else { 11.0 }, 500, di.dim, di.shadow);
    } else {
        d_center(ui, "⛅", wb.cut_top(if compact { 24.0 } else { 28.0 }), if compact { 16.0 } else { 18.0 }, 400, di.text, di.shadow);
        d_center(ui, tr("Weather"), wb, if compact { 10.5 } else { 11.0 }, 500, di.dim, di.shadow);
    }
}

pub fn draw_media(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let di = ink(st, &c);
    let compact = st.cfg.desktop.compact_widgets;
    let a = ui.p.area();
    if is_clear(st) {
        ui.p.fill(a.inset(2.0, 2.0), 18.0, Color::BLACK.alpha(0.24));
        ui.p.stroke(a.inset(2.0, 2.0), 18.0, 0.8, Color::WHITE.alpha(0.20));
    }
    let pad = if compact { 9.0 } else { 12.0 };
    let mut inner = a.inset(pad, pad);
    let art = if compact { 42.0 } else { 48.0 };
    let pic = inner.cut_left(art).center(art, art);
    match &st.cover {
        Some((_, b, _)) => {
            ui.p.image(b, pic, 10.0, 1.0);
            ui.p.stroke(pic, 10.0, 1.0, c.line);
        }
        None => {
            ui.p.fill(pic, 10.0, di.track);
            ui.p.icon(if t.playing { g::PAUSE } else { g::PLAY }, pic, 15.0, di.dim);
        }
    }
    inner.cut_left(10.0);

    // Inline play/pause + wave indicator on right side.
    let btn = inner.cut_right(28.0).center(26.0, 26.0);
    ui.icon_button(btn, if t.playing { g::PAUSE } else { g::PLAY }, if t.playing { tr("Pause") } else { tr("Play") }, Act::Media(smooth_platform::media::Cmd::Toggle));
    inner.cut_right(4.0);
    if t.playing {
        let wave = inner.cut_right(22.0).center(20.0, 18.0);
        let col = st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or(c.accent);
        ui.out.wave = Some((wave, col));
        inner.cut_right(4.0);
    }

    let s = ui.spot(inner.inset(-2.0, -2.0), &t.title, 12.0, Act::Open(What::Home));
    s.alt = Act::Open(What::Menu(Menu::DesktopCard));

    let text_top = if compact { 2.0 } else { 4.0 };
    inner.cut_top(text_top);
    d_text(ui, &t.title, inner.cut_top(if compact { 18.0 } else { 20.0 }), if compact { 12.5 } else { 13.0 }, 600, di.text, di.shadow);
    d_text(ui, &t.artist, inner, 11.5, 400, di.dim, di.shadow);
}

pub fn draw_stats(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let compact = st.cfg.desktop.compact_widgets;
    let a = ui.p.area();
    if is_clear(st) {
        ui.p.fill(a.inset(2.0, 2.0), 18.0, Color::BLACK.alpha(0.24));
        ui.p.stroke(a.inset(2.0, 2.0), 18.0, 0.8, Color::WHITE.alpha(0.20));
    }
    let s = ui.spot(a.inset(4.0, 4.0), tr("System pulse"), 16.0, Act::Open(What::Widget(Island::Cpu)));
    s.alt = Act::Open(What::Menu(Menu::DesktopCard));
    let pad_x = if compact { 12.0 } else { 15.0 };
    let pad_y = if compact { 9.0 } else { 11.0 };
    let mut inner = a.inset(pad_x, pad_y);
    let cpu = st.stats.cpu.clamp(0.0, 1.0);
    let mem = if st.stats.mem_total > 0 { (st.stats.mem_used as f32 / st.stats.mem_total as f32).clamp(0.0, 1.0) } else { 0.0 };
    let disk = st.stats.disks.first().filter(|d| d.total > 0).map_or(0.0, |d| (1.0 - d.free as f32 / d.total as f32).clamp(0.0, 1.0));
    let rows = [(g::CPU, tr("CPU"), cpu), (g::MEMORY, tr("Memory"), mem), (g::DISK, tr("Disk"), disk)];
    let row_h = inner.h / 3.0;
    let (acc, _, warn, bad) = surface_colors(c.dark || is_clear(st), &c);
    for (glyph, label, frac) in rows {
        let mut r = inner.cut_top(row_h);
        let pct = format!("{}%", (frac * 100.0).round() as u32);
        let ic = r.cut_left(16.0);
        ui.p.icon(glyph, ic, 11.5, di.faint);
        r.cut_left(5.0);
        let label_r = r.cut_left(if compact { 52.0 } else { 58.0 });
        d_text(ui, label, label_r, 11.5, 500, di.dim, di.shadow);
        let pct_r = r.cut_right(34.0);
        d_right(ui, &pct, pct_r, 11.5, 600, di.text, di.shadow);
        let bar = r.inset(6.0, 0.0).center(r.w.saturating_sub_f32(12.0), 6.0);
        ui.p.fill(bar, 3.0, di.track);
        let fill_col = if frac > 0.88 {
            bad
        } else if frac > 0.72 {
            warn
        } else {
            acc
        };
        let fw = (bar.w * frac).max(if frac > 0.01 { 6.0 } else { 0.0 });
        if fw > 0.0 {
            ui.p.fill(rect(bar.x, bar.y, fw, bar.h), 3.0, fill_col);
        }
    }
}

trait SatSub {
    fn saturating_sub_f32(self, rhs: f32) -> f32;
}
impl SatSub for f32 {
    fn saturating_sub_f32(self, rhs: f32) -> f32 {
        (self - rhs).max(1.0)
    }
}

pub fn draw_todo(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let compact = st.cfg.desktop.compact_widgets;
    let a = ui.p.area();
    if is_clear(st) {
        ui.p.fill(a.inset(2.0, 2.0), 18.0, Color::BLACK.alpha(0.24));
        ui.p.stroke(a.inset(2.0, 2.0), 18.0, 0.8, Color::WHITE.alpha(0.20));
    }
    let pad_x = if compact { 12.0 } else { 15.0 };
    let pad_y = if compact { 8.0 } else { 10.0 };
    let mut inner = a.inset(pad_x, pad_y);
    let open: Vec<(usize, &str)> = st.todos.iter().enumerate().filter(|(_, t)| !t.done).map(|(i, t)| (i, t.text.as_str())).collect();

    let mut head = inner.cut_top(if compact { 22.0 } else { 24.0 });
    let hs = ui.spot(head, tr("To do"), 10.0, Act::Open(What::Home));
    hs.alt = Act::Open(What::Menu(Menu::DesktopCard));
    let dark_surf = c.dark || is_clear(st);
    let (acc, good, _, _) = surface_colors(dark_surf, &c);
    let cnt = open.len().to_string();
    let cw = ui.p.measure(&cnt, 11.5, 600) + 12.0;
    let badge = head.cut_right(cw).center(cw, 18.0);
    draw_count_badge(ui, badge, &cnt, 11.0, if open.is_empty() { good } else { acc }, true, dark_surf, di.text);
    d_text(ui, tr("To do"), head, 12.5, 600, di.text, di.shadow);

    if open.is_empty() {
        let s = ui.spot(inner, tr("All done"), 10.0, Act::Open(What::Home));
        s.alt = Act::Open(What::Menu(Menu::DesktopCard));
        let mut row = inner;
        let ck = row.cut_left(18.0);
        ui.p.icon(g::CHECK, ck, 12.0, good);
        row.cut_left(4.0);
        d_text(ui, tr("All done"), row, 12.0, 500, di.dim, di.shadow);
        return;
    }

    inner.cut_top(3.0);
    let max_rows = 3;
    let row_h = (inner.h / open.len().min(max_rows) as f32).max(22.0);
    for (idx, text) in open.into_iter().take(max_rows) {
        let r = inner.cut_top(row_h);
        let clipped = ui.p.measure(text, 12.0, 400) > r.w - 28.0;
        let s = ui.spot(r, text, 9.0, Act::TodoDone(idx));
        s.alt = Act::Open(What::Menu(Menu::DesktopCard));
        if clipped {
            s.tip = Some(text.into());
        }
        let mut q = r;
        let box_r = q.cut_left(18.0);
        ui.p.ring(box_r.cx(), box_r.cy(), 5.5, 1.4, 1.0, di.dim, di.track);
        q.cut_left(5.0);
        d_text(ui, text, q, 12.0, 400, di.text, di.shadow);
    }
}
