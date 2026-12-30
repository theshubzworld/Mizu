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
pub const RAIL_SPINE_H: f32 = 214.0;
pub const RAIL_RIBBON_W: f32 = 132.0;
pub const RAIL_RIBBON_H: f32 = 206.0;
pub const RAIL_PILL_W: f32 = 152.0;
pub const RAIL_PILL_H: f32 = 46.0;
pub const RAIL_PILL_GAP: f32 = 10.0;
pub const DRAWER_W: f32 = 486.0;
pub const DRAWER_HEAD: f32 = 46.0;
pub const DRAWER_CHIPS_H: f32 = 34.0;
pub const DRAWER_TILE_W: f32 = 92.0;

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
        DeskInk { text: rgb(0xffffff), dim: Color::WHITE.alpha(0.90), faint: Color::WHITE.alpha(0.76), track: Color::BLACK.alpha(0.36), shadow: Some(Color::BLACK.alpha(0.80)) }
    } else {
        DeskInk { text: c.text, dim: c.dim, faint: c.faint, track: c.track, shadow: None }
    }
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

fn rail_glyph(t: RailTab) -> char {
    match t {
        RailTab::Apps => g::APPS,
        RailTab::Folders => g::FOLDER,
        RailTab::Files => g::FILE,
        RailTab::Recent => g::CLOCK,
    }
}

fn rail_dot(t: RailTab, c: &Palette) -> Color {
    match t {
        RailTab::Apps => c.accent,
        RailTab::Folders => c.warn,
        RailTab::Files => c.good,
        RailTab::Recent => rgb(0xa78bfa),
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
    match st.cfg.desktop.shelf_style {
        DesktopShelfStyle::Ribbons => (RAIL_RIBBON_W, RAIL_RIBBON_H),
        _ => (RAIL_SPINE_W, RAIL_SPINE_H),
    }
}

pub fn rail_pill_size() -> (f32, f32) {
    (RAIL_PILL_W, RAIL_PILL_H)
}

pub fn rail_radius(h: f32) -> f32 {
    if (h - RAIL_RIBBON_H).abs() < 2.0 {
        16.0
    } else {
        20.0
    }
}

/// Map a local Y coordinate inside `What::DesktopRail` to the hovered `RailTab`.
pub fn rail_tab_at_y(st: &State, local_y: f32) -> Option<RailTab> {
    let (_, h) = rail_size(st);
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
    let h = (head + body).clamp(210.0, max_h.min(540.0).max(210.0));
    (w, h)
}

/// Draw the unified left-edge Hover Rail for `Glass Spine` (Design 1) and `Edge Ribbons` (Design 2).
pub fn draw_rail(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let a = ui.p.area();
    let ribbons = st.cfg.desktop.shelf_style == DesktopShelfStyle::Ribbons;
    let pad_y = if ribbons { 6.0 } else { 10.0 };
    let pad_x = if ribbons { 0.0 } else { 8.0 };
    let mut col = rect(a.x + pad_x, a.y + pad_y, (a.w - pad_x * 2.0).max(1.0), (a.h - pad_y * 2.0).max(1.0));
    let row_h = col.h / RailTab::ALL.len() as f32;

    if is_clear(st) {
        ui.p.fill(a.inset(1.0, 1.0), rail_radius(a.h), Color::BLACK.alpha(0.32));
        ui.p.stroke(a.inset(1.0, 1.0), rail_radius(a.h), 0.9, Color::WHITE.alpha(0.22));
    }

    for tab in RailTab::ALL {
        let slot = col.cut_top(row_h);
        let active = st.rail_open == Some(tab);
        let pending = st.rail_hover == Some(tab);
        let lit = active || pending;
        let dot = rail_dot(tab, &c);
        let title = rail_title(tab);
        let count = rail_count(st, tab);

        let pill = if ribbons {
            let right_inset = if lit { 4.0 } else { 11.0 };
            rect(slot.x, slot.y + 3.0, (slot.w - right_inset).max(20.0), (slot.h - 6.0).max(24.0))
        } else {
            slot.inset(0.0, 3.0)
        };
        let rad = if ribbons { 12.0 } else { 13.0 };

        if lit {
            let bg = if c.dark { Color::WHITE.alpha(if active { 0.16 } else { 0.10 }) } else { Color::WHITE.alpha(if active { 0.82 } else { 0.56 }) };
            ui.p.fill(pill, rad, bg);
            ui.p.stroke(pill, rad, 1.1, dot.alpha(if active { 0.58 } else { 0.28 }));
            if !ribbons {
                // Signature glowing vertical accent bar on the left side of the active spine pill.
                let bar = rect(pill.x + 4.0, pill.cy() - 10.0, 3.5, 20.0);
                ui.p.fill(bar, 1.75, dot);
            }
        } else if ribbons {
            ui.p.fill(pill, rad, c.card.alpha(if c.dark { 0.55 } else { 0.45 }));
        }

        let s = ui.spot(pill, title, rad, Act::RailSelect(tab));
        s.alt = Act::Open(What::Menu(Menu::DesktopCard));
        s.role = Role::Toggle(active);

        let mut inner = pill.inset(if ribbons { 10.0 } else { 12.0 }, 0.0);
        if !ribbons {
            if lit {
                inner.cut_left(2.0);
            }
            let ic = inner.cut_left(18.0);
            ui.p.icon(rail_glyph(tab), ic, 14.5, if lit { dot } else { di.dim });
            inner.cut_left(8.0);
            if count > 0 {
                let cs = count.to_string();
                let cw = (ui.p.measure(&cs, 11.0, 600) + 12.0).max(22.0);
                let br = inner.cut_right(cw).center(cw, 20.0);
                ui.p.fill(br, 10.0, if lit { dot.alpha(0.20) } else { di.track });
                d_center(ui, &cs, br, 11.0, 600, if lit { dot } else { di.faint }, di.shadow);
                inner.cut_right(4.0);
            }
            d_text(ui, title, inner, 13.0, if lit { 600 } else { 500 }, di.text, di.shadow);
        } else {
            // Flush edge ribbon layout: icon + label + luminous right dot.
            let ic = inner.cut_left(17.0);
            ui.p.icon(rail_glyph(tab), ic, 13.5, if lit { dot } else { di.dim });
            inner.cut_left(7.0);
            let dr = inner.cut_right(12.0);
            if active {
                ui.p.circle(dr.cx(), dr.cy(), 5.5, dot.alpha(0.26));
            }
            ui.p.circle(dr.cx(), dr.cy(), 3.2, if lit { dot } else { dot.alpha(0.70) });
            d_text(ui, title, inner, 12.5, if lit { 600 } else { 500 }, di.text, di.shadow);
        }
    }
}

/// Draw an individual sculpted floating Island Pill (Design 3 — `DesktopShelfStyle::Pills`).
pub fn draw_rail_pill(ui: &mut Ui, tab: RailTab) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let a = ui.p.area();
    let rad = (a.h / 2.0).min(24.0);
    let active = st.rail_open == Some(tab);
    let pending = st.rail_hover == Some(tab);
    let lit = active || pending;
    let dot = rail_dot(tab, &c);
    let title = rail_title(tab);

    if is_clear(st) {
        ui.p.fill(a.inset(1.0, 1.0), rad, Color::BLACK.alpha(0.36));
    }
    if lit {
        ui.p.fill(a.inset(1.0, 1.0), rad, dot.alpha(if c.dark { 0.16 } else { 0.12 }));
        ui.p.stroke(a.inset(1.2, 1.2), rad, if active { 1.8 } else { 1.2 }, dot.alpha(if active { 0.88 } else { 0.45 }));
    } else if is_clear(st) {
        ui.p.stroke(a.inset(1.0, 1.0), rad, 0.9, Color::WHITE.alpha(0.22));
    }

    let s = ui.spot(a.inset(2.0, 2.0), title, rad, Act::RailSelect(tab));
    s.alt = Act::Open(What::Menu(Menu::DesktopCard));
    s.role = Role::Toggle(active);

    let mut inner = a.inset(15.0, 0.0);
    let ic = inner.cut_left(20.0);
    ui.p.icon(rail_glyph(tab), ic, 15.5, if lit { dot } else { di.dim });
    inner.cut_left(9.0);
    let dr = inner.cut_right(14.0);
    if active {
        ui.p.circle(dr.cx(), dr.cy(), 6.8, dot.alpha(0.26));
    }
    ui.p.circle(dr.cx(), dr.cy(), 3.6, if lit { dot } else { dot.alpha(0.75) });
    d_text(ui, title, inner, 13.5, if lit { 600 } else { 500 }, di.text, di.shadow);
}

/// Draw the blooming Hover Rail Drawer header + category filter chips + scrollable body declaration.
pub fn draw_drawer(ui: &mut Ui, tab: RailTab) {
    let (st, c) = (ui.st, ui.c);
    let di = ink(st, &c);
    let dot = rail_dot(tab, &c);
    let title = rail_title(tab);
    let count = rail_count(st, tab);
    let full = ui.p.area();
    let mut a = full;

    if is_clear(st) {
        ui.p.fill(full.inset(1.0, 1.0), 22.0, Color::BLACK.alpha(0.46));
        ui.p.stroke(full.inset(1.0, 1.0), 22.0, 1.0, Color::WHITE.alpha(0.24));
    } else {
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
        ui.p.fill(pin_r, 9.0, c.accent.alpha(0.20));
    }
    let pin_tip = if st.rail_pinned { tr("Unpin drawer") } else { tr("Pin drawer open") };
    let ps = ui.spot(pin_r, pin_tip, 9.0, Act::RailPin);
    ps.tip = Some(pin_tip.into());
    ps.role = Role::Toggle(st.rail_pinned);
    ui.p.icon(if st.rail_pinned { g::UNPIN } else { g::PIN }, pin_r, 13.0, if st.rail_pinned { c.accent } else { di.dim });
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
        ui.p.icon(g::APPS, sr, 13.0, if by_cat { c.accent } else { di.dim });
        row.cut_right(6.0);
    }

    // Title + count pill.
    let tw = ui.p.measure(title, 15.0, 600) + 4.0;
    d_text(ui, title, row.cut_left(tw), 15.0, 600, di.text, di.shadow);
    row.cut_left(6.0);
    let cs = count.to_string();
    let cw = (ui.p.measure(&cs, 11.5, 600) + 14.0).max(24.0);
    let badge = row.cut_left(cw).center(cw, 20.0);
    ui.p.fill(badge, 10.0, dot.alpha(0.16));
    d_center(ui, &cs, badge, 11.5, 600, dot, di.shadow);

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
                let bg = if active { c.accent } else { di.track };
                let fg = if active { rgb(0x0f121a) } else { di.dim };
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
                ui.p.fill(q, 12.0, c.card.alpha(if c.dark { 0.65 } else { 0.55 }));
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
    let dot_col = match k {
        ShelfKind::Apps => c.accent,
        ShelfKind::Folders => c.warn,
        ShelfKind::Files => c.good,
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
            c.bad
        } else if frac > 0.72 {
            c.warn
        } else {
            c.accent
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
    let cnt = open.len().to_string();
    let cw = ui.p.measure(&cnt, 11.5, 600) + 12.0;
    let badge = head.cut_right(cw).center(cw, 18.0);
    ui.p.fill(badge, 9.0, if open.is_empty() { c.good.alpha(0.16) } else { c.accent.alpha(0.16) });
    d_center(ui, &cnt, badge, 11.0, 600, if open.is_empty() { c.good } else { c.accent }, di.shadow);
    d_text(ui, tr("To do"), head, 12.5, 600, di.text, di.shadow);

    if open.is_empty() {
        let s = ui.spot(inner, tr("All done"), 10.0, Act::Open(What::Home));
        s.alt = Act::Open(What::Menu(Menu::DesktopCard));
        let mut row = inner;
        let ck = row.cut_left(18.0);
        ui.p.icon(g::CHECK, ck, 12.0, c.good);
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
