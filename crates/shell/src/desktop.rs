//! Bottom-most desktop layer for collapsible Glass Shelves and Ambient Desktop Widgets.
//! Stays permanently at `HWND_BOTTOM` behind all app windows, with multi-monitor support,
//! live drag-to-move, live resize, idle peek fade, hover tooltips, launch hop, and file drop.
use crate::layout;
use crate::state::*;
use crate::surface::{px, Cx, Place, Poke, Surface, STEP};
use crate::ui::{Ctx, Spot};
use crate::views::wallpaper::{draw_scene, Scene};
use crate::views::{self, desktop as vd, topic};
use crate::win;
use smooth_compose::glass::{fade, zoom};
use smooth_compose::parts::Lens;
use smooth_compose::{Backdrop, Bitmap, Gfx, GlassStyle, Layer};
use smooth_core::config::Edge;
use smooth_core::{rect, Rect};
use smooth_motion::Motion;
use smooth_platform::util::Monitor;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;

/// Which interactive zone of a desktop card the pointer is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeHit {
    Body,
    Move,
    ResizeE,
    ResizeS,
    ResizeSE,
}

pub fn card_key(w: &What) -> &'static str {
    match w {
        What::DesktopShelf(k) => k.key(),
        What::DesktopRail => "rail",
        What::DesktopRailPill(_) => "rail-pill",
        What::DesktopDrawer(_) => "rail-drawer",
        What::DesktopClock => "clock",
        What::DesktopMedia => "media",
        What::DesktopStats => "stats",
        What::DesktopTodo => "todo",
        _ => "",
    }
}

pub struct DesktopOverlay {
    pub m: Monitor,
    pub screen_index: usize,
    pub scale: f32,
    pub ctx: Ctx,
    pub show: isize,
    pub input: isize,
    gfx: Rc<Gfx>,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    cards_root: ContainerVisual,
    wall_bg: WallpaperLayers,
    style: GlassStyle,
    wall: Option<Layer>,
    lens: Lens,
    surfaces: Vec<(What, Surface)>,
    leaving: Vec<Surface>,
    rail_bridge: Option<Rect>,
    rail_proximity: Option<Rect>,
    region: Vec<(i32, i32, i32, i32, i32)>,
    hovered: Option<(usize, Place)>,
    /// Whether the pointer is currently over any card on this desktop layer (for idle peek fade).
    pointer_inside: bool,
    applied_opacity: f32,
    /// Active drag or resize preview `(card_key, rect)` before mouse release commits it.
    live: Option<(String, Rect)>,
}

impl DesktopOverlay {
    pub fn new(gfx: &Rc<Gfx>, st: &State, m: &Monitor, screen_index: usize) -> Result<DesktopOverlay> {
        let (show, input) = win::desktop_pair(m.x, m.y, m.w, m.h)?;
        Self::inside(gfx, st, m, screen_index, show, input).inspect_err(|_| {
            win::destroy(input);
            win::destroy(show);
        })
    }

    fn inside(gfx: &Rc<Gfx>, st: &State, m: &Monitor, screen_index: usize, show: isize, input: isize) -> Result<DesktopOverlay> {
        let scale = m.scale * st.cfg.general.size / 100.0;
        let c = &gfx.compositor;
        let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(smooth_platform::util::hwnd(show), false)? };
        let root = c.CreateContainerVisual()?;
        let cards_root = c.CreateContainerVisual()?;
        root.Children()?.InsertAtTop(&cards_root)?;
        target.SetRoot(&root)?;
        let initial_op = Self::target_opacity(st, false);
        cards_root.SetOpacity(initial_op)?;
        let o = DesktopOverlay {
            ctx: Ctx { apps: 0, monitor: m.id, w: m.w as f32 / scale, h: m.h as f32 / scale },
            m: m.clone(),
            screen_index,
            scale,
            show,
            input,
            gfx: gfx.clone(),
            _target: target,
            root,
            cards_root,
            wall_bg: WallpaperLayers::default(),
            style: GlassStyle::new(gfx, Backdrop::Solid, scale, (if st.pal.dark { 1.0 } else { 0.55 }, st.cfg.look.corners / 100.0), (0.0, -1.0))?,
            wall: None,
            lens: Lens::new(gfx)?,
            surfaces: vec![],
            leaving: vec![],
            rail_bridge: None,
            rail_proximity: None,
            region: vec![],
            hovered: None,
            pointer_inside: false,
            applied_opacity: initial_op,
            live: None,
        };
        win::visible(show, true);
        win::visible(input, true);
        Ok(o)
    }

    fn target_opacity(st: &State, inside: bool) -> f32 {
        let base = st.cfg.desktop.opacity.clamp(0.35, 1.0);
        if st.cfg.desktop.dim_idle && !inside {
            (base * 0.42).max(0.22)
        } else {
            base
        }
    }

    pub fn sync_opacity(&mut self, st: &State, motion: Motion, inside: bool) {
        self.pointer_inside = inside;
        let want = Self::target_opacity(st, inside);
        if (want - self.applied_opacity).abs() > 0.005 {
            self.applied_opacity = want;
            let dur = if motion.transitioning { motion.theme() } else { motion.content_in() };
            let _ = fade(&self.cards_root, None, want, dur, Duration::ZERO);
        }
    }

    pub fn point(&self, sx: i32, sy: i32) -> (f32, f32) {
        ((sx - self.m.x) as f32 / self.scale, (sy - self.m.y) as f32 / self.scale)
    }

    fn bounds(&self, st: &State) -> (f32, f32, f32, f32) {
        let strip = layout::strip(st);
        let left = if st.cfg.bar.edge == Edge::Left { strip + 12.0 } else { 14.0 };
        let top = if st.cfg.bar.edge == Edge::Top { strip + 12.0 } else { 14.0 };
        let right = if st.cfg.bar.edge == Edge::Right { strip + 12.0 } else { 14.0 };
        let bottom = if st.cfg.bar.edge == Edge::Bottom { strip + 12.0 } else { 14.0 };
        (left, top, right, bottom)
    }

    fn clamp_rect(&self, st: &State, what: &What, mut r: Rect) -> Rect {
        let (left, top, right, bottom) = self.bounds(st);
        let max_w = (self.ctx.w - left - right).max(vd::MIN_SHELF_W);
        let max_h = (self.ctx.h - top - bottom).max(vd::MIN_SHELF_H);
        match what {
            What::DesktopShelf(k) => {
                if vd::is_collapsed(st, *k) {
                    r.w = vd::COLLAPSED_SHELF_W;
                    r.h = vd::SHELF_HEAD;
                } else {
                    r.w = r.w.clamp(vd::MIN_SHELF_W, vd::MAX_SHELF_W.min(max_w));
                    r.h = r.h.clamp(vd::MIN_SHELF_H, max_h);
                }
            }
            What::DesktopClock => {
                let (w, h) = vd::clock_size(st);
                (r.w, r.h) = (w, h);
            }
            What::DesktopMedia => {
                let (w, h) = vd::media_size(st);
                (r.w, r.h) = (w, h);
            }
            What::DesktopStats => {
                let (w, h) = vd::stats_size(st);
                (r.w, r.h) = (w, h);
            }
            What::DesktopTodo => {
                let (w, h) = vd::todo_size(st);
                (r.w, r.h) = (w, h);
            }
            _ => {}
        }
        let margin = if matches!(what, What::DesktopClock | What::DesktopMedia | What::DesktopStats | What::DesktopTodo) { 18.0 } else { 12.0 };
        let min_x = left.max(margin);
        let max_x = (self.ctx.w - r.w - right.max(margin)).max(min_x);
        r.x = r.x.clamp(min_x, max_x);
        r.y = r.y.clamp(top, (self.ctx.h - bottom - r.h).max(top));
        r
    }

    pub fn restyle(&mut self, st: &State, motion: Motion, solid: bool, wall: Option<&Rc<Bitmap>>) -> Result<()> {
        let backdrop = match wall {
            _ if solid => Backdrop::Solid,
            Some(b) => {
                let l = self.gfx.layer()?;
                l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0))?;
                l.stretch()?;
                let brush = l.brush().cast()?;
                self.wall = Some(l);
                Backdrop::Wallpaper(brush)
            }
            None => Backdrop::Live,
        };
        let blur = st.cfg.look.blur * 40.0 * self.scale;
        let gradient = (st.cfg.look.glass == smooth_core::config::Glass::Gradient).then(|| {
            let mut stops = st.cfg.look.gradient.stops_on(st.pal.dark, st.pal.accent, st.cfg.look.tint, st.wall_luma);
            if solid {
                for c in &mut stops {
                    c.a = 1.0;
                }
            }
            stops
        });
        let shadow = if st.pal.dark { 0.85 } else { 0.45 };
        let adapted = smooth_core::color::adaptive_glass_alpha(st.pal.dark, st.cfg.desktop.glass_fill, st.wall_luma);
        let (fill_alpha, rim_boost) = match st.cfg.desktop.glass_style {
            smooth_core::config::DesktopGlass::Auto => (None, if st.cfg.look.tint < 0.30 { 1.45 } else { 1.0 }),
            smooth_core::config::DesktopGlass::Liquid => (Some(adapted), 1.65),
            smooth_core::config::DesktopGlass::Frosted => (Some(adapted), 1.25),
            smooth_core::config::DesktopGlass::Clear => (Some(0.0), 0.0),
            smooth_core::config::DesktopGlass::Solid => (Some(st.cfg.desktop.glass_fill.clamp(0.05, 1.0)), 1.0),
        };
        let rim_color = (st.cfg.look.glass == smooth_core::config::Glass::Gradient).then(|| st.cfg.look.gradient.rim_tint(st.pal.dark)).flatten();
        self.style = GlassStyle::new(&self.gfx, backdrop, self.scale, (shadow, st.cfg.look.corners / 100.0), (0.0, -1.0))?
            .with_blur(blur)
            .with_gradient(gradient)
            .with_fill_alpha(fill_alpha)
            .with_rim_boost(rim_boost)
            .with_rim_color(rim_color);
        self.sync_opacity(st, motion, self.pointer_inside);
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        for (_, s) in &mut self.surfaces {
            s.redo(&cx, &self.style)?;
        }
        Ok(())
    }

    /// Computes desired rects for active Glass Shelves and Ambient Widgets belonging to this monitor.
    fn plan(&self, st: &State, screen_count: usize) -> Vec<(What, Rect)> {
        let mut all = vec![];
        let (left_pad, top_pad, right_pad, bottom_pad) = self.bounds(st);
        let usable_h = (self.ctx.h - top_pad - bottom_pad).max(160.0);

        if st.cfg.desktop.shelves {
            use smooth_core::config::DesktopShelfStyle;
            match st.cfg.desktop.shelf_style {
                DesktopShelfStyle::Cards => {
                    let groups = vd::shelf_groups(st);
                    let open_count = groups.iter().filter(|(k, _)| !vd::is_collapsed(st, *k)).count().max(1);
                    let collapsed_h: f32 = groups.iter().filter(|(k, _)| vd::is_collapsed(st, *k)).count() as f32 * vd::SHELF_HEAD;
                    let gaps = groups.len().saturating_sub(1) as f32 * 12.0;
                    let per_open = ((usable_h - collapsed_h - gaps) / open_count as f32).max(vd::MIN_SHELF_H);
                    let card_x = left_pad.max(18.0);
                    let mut y = top_pad;
                    for (kind, _) in groups {
                        let what = What::DesktopShelf(kind);
                        let (w, h) = vd::shelf_size(st, kind, per_open);
                        let default_r = if y + h > self.ctx.h - bottom_pad + 4.0 {
                            let room = (self.ctx.h - bottom_pad - y).max(vd::SHELF_HEAD);
                            let r = rect(card_x, y, w, room);
                            y += room + 12.0;
                            r
                        } else {
                            let r = rect(card_x, y, w, h);
                            y += h + 12.0;
                            r
                        };
                        all.push((what, default_r));
                    }
                }
                style => {
                    let max_y = (self.ctx.h - bottom_pad).max(top_pad + 100.0);
                    let (rail_x, rail_right, rail_cy, gap) = match style {
                        DesktopShelfStyle::Ribbons | DesktopShelfStyle::EdgeNotch => {
                            let (rw, rh) = vd::rail_size(st);
                            let rx = if st.cfg.bar.edge == Edge::Left { left_pad } else { -2.0 };
                            let ry = ((self.ctx.h - rh) * 0.44).clamp(top_pad, (max_y - rh).max(top_pad));
                            all.push((What::DesktopRail, rect(rx, ry, rw, rh)));
                            (rx.max(0.0), rx + rw, ry + rh * 0.5, 10.0)
                        }
                        DesktopShelfStyle::Pills | DesktopShelfStyle::WaterDroplets => {
                            let (pw, ph) = vd::rail_pill_size(st);
                            let total_h = RailTab::ALL.len() as f32 * ph + (RailTab::ALL.len() - 1) as f32 * vd::RAIL_PILL_GAP;
                            let y0 = ((self.ctx.h - total_h) * 0.44).clamp(top_pad, (max_y - total_h).max(top_pad));
                            for (i, tab) in RailTab::ALL.into_iter().enumerate() {
                                let shift = if st.rail_open == Some(tab) {
                                    10.0
                                } else if style == DesktopShelfStyle::WaterDroplets && st.rail_hover == Some(tab) {
                                    6.0
                                } else {
                                    0.0
                                };
                                let ry = y0 + i as f32 * (ph + vd::RAIL_PILL_GAP);
                                all.push((What::DesktopRailPill(tab), rect(left_pad + shift, ry, pw, ph)));
                            }
                            (left_pad, left_pad + pw + 10.0, y0 + total_h * 0.5, 12.0)
                        }
                        DesktopShelfStyle::Cards => unreachable!(),
                        _ => {
                            let (rw, rh) = vd::rail_size(st);
                            let rx = left_pad;
                            let ry = ((self.ctx.h - rh) * 0.44).clamp(top_pad, (max_y - rh).max(top_pad));
                            all.push((What::DesktopRail, rect(rx, ry, rw, rh)));
                            (rx, rx + rw, ry + rh * 0.5, 12.0)
                        }
                    };
                    if let Some(tab) = st.rail_open {
                        let (dw_raw, dh) = vd::drawer_size(st, tab, usable_h);
                        let right_reserve = if st.cfg.desktop.widgets { vd::widget_w(st) + right_pad.max(18.0) + 16.0 } else { right_pad + 6.0 };
                        let max_dw = (self.ctx.w - rail_right - gap - right_reserve).max(260.0);
                        let dw = dw_raw.min(max_dw);
                        let dx = (rail_right + gap).min((self.ctx.w - dw - right_pad).max(rail_x + 20.0));
                        let dy = (rail_cy - dh * 0.5).clamp(top_pad, (max_y - dh).max(top_pad));
                        all.push((What::DesktopDrawer(tab), rect(dx, dy, dw, dh)));
                    }
                }
            }
        }

        if st.cfg.desktop.widgets {
            let ww = vd::widget_w(st);
            let right_margin = right_pad.max(18.0);
            let x = (self.ctx.w - ww - right_margin).max(left_pad.max(18.0));
            let mut y = top_pad;
            let (_, ch) = vd::clock_size(st);
            all.push((What::DesktopClock, rect(x, y, ww, ch)));
            y += ch + 10.0;
            if st.track.is_some() {
                let (_, mh) = vd::media_size(st);
                all.push((What::DesktopMedia, rect(x, y, ww, mh)));
                y += mh + 10.0;
            }
            if st.cfg.desktop.system_widget {
                let (_, sh) = vd::stats_size(st);
                all.push((What::DesktopStats, rect(x, y, ww, sh)));
                y += sh + 10.0;
            }
            if st.cfg.desktop.todo_widget {
                let (_, th) = vd::todo_size(st);
                all.push((What::DesktopTodo, rect(x, y, ww, th)));
            }
        }

        let mut items = vec![];
        for (what, default_r) in all {
            let key = card_key(&what);
            if let Some((lk, lr)) = &self.live {
                if lk == key {
                    items.push((what.clone(), self.clamp_rect(st, &what, *lr), true));
                    continue;
                }
            }
            let is_rail = matches!(what, What::DesktopRail | What::DesktopRailPill(_) | What::DesktopDrawer(_));
            if is_rail {
                if self.screen_index == 0 {
                    items.push((what, default_r, false));
                }
                continue;
            }
            let owner = st.cfg.desktop.layout.get(key).map_or(0, |b| b.monitor.min(screen_count.saturating_sub(1)));
            if owner != self.screen_index {
                continue;
            }
            let r = match st.cfg.desktop.layout.get(key) {
                Some(saved) => {
                    let mut r = self.clamp_rect(st, &what, rect(saved.x, saved.y, saved.w, saved.h));
                    // Right-column widgets snap cleanly to a single aligned vertical rail so UI scale
                    // changes or media appearing/disappearing never cause jagged horizontal staggering.
                    let is_widget = matches!(what, What::DesktopClock | What::DesktopMedia | What::DesktopStats | What::DesktopTodo);
                    if is_widget && (r.x - default_r.x).abs() <= 64.0 {
                        r.x = default_r.x;
                    }
                    r
                }
                None => self.clamp_rect(st, &what, default_r),
            };
            items.push((what, r, false));
        }

        // Prevent shelves and widgets from overlapping each other (e.g. when Apps is expanded/resized
        // taller or UI size changes): keep any actively dragged card fixed and nudge colliding cards
        // below or into an adjacent free column. Also close stale vertical gaps in the aligned right
        // widget column when all widgets sit on the right rail.
        let (left_pad, top_pad, right_pad, bottom_pad) = self.bounds(st);
        let min_x = left_pad.min(12.0).max(left_pad);
        let max_y = (self.ctx.h - bottom_pad).max(top_pad + 40.0);
        let max_x = (self.ctx.w - right_pad).max(min_x + 80.0);
        let right_x = (self.ctx.w - vd::widget_w(st) - right_pad.max(18.0)).max(left_pad.max(18.0));
        let mut right_y = top_pad;
        let mut placed: Vec<Rect> = items.iter().filter(|(_, _, live)| *live).map(|(_, r, _)| *r).collect();
        let mut out = Vec::with_capacity(items.len());
        for (what, mut r, live) in items {
            if !live {
                let is_rail = matches!(what, What::DesktopRail | What::DesktopRailPill(_) | What::DesktopDrawer(_));
                let is_widget = matches!(what, What::DesktopClock | What::DesktopMedia | What::DesktopStats | What::DesktopTodo);
                if is_widget && (r.x - right_x).abs() <= 2.0 {
                    r.x = right_x;
                    r.y = right_y.min((max_y - r.h).max(top_pad));
                    right_y = r.bottom() + 10.0;
                }
                if !is_rail {
                    r = resolve_desktop_overlap(r, &placed, left_pad, top_pad, max_y, max_x);
                }
                placed.push(r);
            }
            out.push((what, r));
        }
        out
    }

    pub fn refresh(&mut self, st: &State, motion: Motion, dirty: u32, screen_count: usize) -> Result<()> {
        self.sync_opacity(st, motion, self.pointer_inside);
        let want = self.plan(st, screen_count);
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let mut old = std::mem::take(&mut self.surfaces);
        let mut arrivals = 0;
        for (what, r) in want {
            let live = self.live.as_ref().is_some_and(|(k, _)| k == card_key(&what));
            let matched = old.iter().position(|(w, _)| *w == what || (matches!(w, What::DesktopDrawer(_)) && matches!(what, What::DesktopDrawer(_))));
            match matched {
                Some(i) => {
                    let (_, mut s) = old.remove(i);
                    let spring = if live { None } else { motion.panel() };
                    s.update(&cx, &what, r, dirty, spring)?;
                    self.surfaces.push((what, s));
                }
                None => {
                    let anchor = if matches!(what, What::DesktopDrawer(_)) { (0.0, 0.5) } else { (0.0, 0.0) };
                    let s = Surface::new(&cx, &self.style, size, &what, r, anchor)?;
                    self.cards_root.Children()?.InsertAtTop(&s.glass.root)?;
                    let p = px(r, self.scale);
                    let pop_from = if matches!(what, What::DesktopDrawer(_)) { (p.x, p.cy()) } else { (p.cx(), p.cy()) };
                    let delay = if matches!(what, What::DesktopDrawer(_) | What::DesktopRail) {
                        Duration::ZERO
                    } else {
                        arrivals += 1;
                        motion.stagger(arrivals - 1)
                    };
                    s.glass.pop_after(pop_from, motion.popover(), delay)?;
                    self.surfaces.push((what, s));
                }
            }
        }
        // Keep at most one retiring layout during rapid Theme Studio previews.
        // Retiring cards never participate in hit testing or the input region.
        let animate = crate::controls::enabled(&cx);
        if !old.is_empty() || !animate {
            for s in self.leaving.drain(..) {
                let _ = self.cards_root.Children()?.Remove(&s.glass.root);
            }
        }
        for (w, s) in old {
            let retiring = animate
                && match w {
                    What::DesktopDrawer(_) => s.glass.pop_out(motion.popover().mul_f32(0.8)).is_ok(),
                    What::DesktopShelf(_) | What::DesktopRail | What::DesktopRailPill(_) => s.glass.fade_out(motion.content_out()).is_ok(),
                    _ => false,
                };
            if retiring {
                self.leaving.push(s);
            } else {
                let _ = self.cards_root.Children()?.Remove(&s.glass.root);
            }
        }
        let rail_bounds = self
            .surfaces
            .iter()
            .filter(|(w, _)| matches!(w, What::DesktopRail | What::DesktopRailPill(_)))
            .map(|(_, s)| s.rect)
            .reduce(|a, b| rect(a.x.min(b.x), a.y.min(b.y), a.right().max(b.right()) - a.x.min(b.x), a.bottom().max(b.bottom()) - a.y.min(b.y)));
        // Invisible hover-bridge rectangle between the left rail and an open drawer so
        // diagonal cursor travel from a tab into the drawer never triggers accidental collapse.
        self.rail_bridge = self.surfaces.iter().find(|(w, _)| matches!(w, What::DesktopDrawer(_))).and_then(|(_, ds)| {
            let rb = rail_bounds?;
            let x0 = rb.right() - 4.0;
            let x1 = ds.rect.x + 6.0;
            let y0 = rb.y.min(ds.rect.y);
            let y1 = rb.bottom().max(ds.rect.bottom());
            (x1 > x0).then(|| rect(x0, y0, x1 - x0, y1 - y0))
        });
        // Subtle proximity wake zone around a compact idle sidebar so moving near it smoothly focuses it.
        self.rail_proximity = if st.cfg.desktop.adaptive_sidebar && !st.rail_focused && st.rail_open.is_none() {
            rail_bounds.map(|rb| rect((rb.x - 16.0).max(0.0), (rb.y - 14.0).max(0.0), rb.w + 42.0, rb.h + 28.0))
        } else {
            None
        };
        self.mask(st);
        Ok(())
    }

    /// Which left-edge Hover Rail tab `(x, y)` lies over, if any.
    pub fn rail_hit_tab(&self, st: &State, x: f32, y: f32) -> Option<RailTab> {
        for (w, s) in self.surfaces.iter().rev() {
            if !s.rect.contains(x, y) {
                continue;
            }
            match w {
                What::DesktopRailPill(t) => return Some(*t),
                What::DesktopRail => return vd::rail_tab_at(st, x - s.rect.x, y - s.rect.y),
                _ => {}
            }
        }
        None
    }

    /// Whether `(x, y)` lies anywhere inside the Hover Rail, hover bridge, or open Drawer.
    pub fn in_rail_zone(&self, x: f32, y: f32) -> bool {
        if self.rail_bridge.is_some_and(|b| b.contains(x, y)) || self.rail_proximity.is_some_and(|p| p.contains(x, y)) {
            return true;
        }
        self.surfaces.iter().any(|(w, s)| matches!(w, What::DesktopRail | What::DesktopRailPill(_) | What::DesktopDrawer(_)) && s.rect.contains(x, y))
    }

    fn mask(&mut self, st: &State) {
        let k = self.scale;
        let mut v: Vec<_> = self
            .surfaces
            .iter()
            .map(|(w, s)| {
                let r = px(s.rect, k);
                (r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, (views::radius(st, w, (s.rect.w, s.rect.h)) * k) as i32)
            })
            .collect();
        for extra in [self.rail_bridge, self.rail_proximity].into_iter().flatten() {
            let r = px(extra, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, 0));
        }
        if v != self.region {
            let bounds = smooth_core::layout::input_bounds(&v, self.m.w, self.m.h);
            win::place(self.input, self.m.x + bounds.0, self.m.y + bounds.1, bounds.2, bounds.3);
            win::region(self.input, (bounds.0, bounds.1), &v);
            self.region = v;
        }
    }

    pub fn hit(&self, x: f32, y: f32) -> Option<(usize, Option<Place>)> {
        for (i, (_, s)) in self.surfaces.iter().enumerate().rev() {
            if s.rect.contains(x, y) {
                return Some((i, s.page.hit(x - s.rect.x, y - s.rect.y)));
            }
        }
        None
    }

    pub fn surface_info(&self, idx: usize) -> Option<(String, What, Rect)> {
        let (w, s) = self.surfaces.get(idx)?;
        Some((card_key(w).to_string(), w.clone(), s.rect))
    }

    /// Which drag/resize zone `(x, y)` lies in on card `idx`.
    pub fn zone(&self, st: &State, idx: usize, x: f32, y: f32) -> EdgeHit {
        if st.cfg.desktop.locked {
            return EdgeHit::Body;
        }
        let Some((w, s)) = self.surfaces.get(idx) else { return EdgeHit::Body };
        let r = s.rect;
        match w {
            What::DesktopShelf(k) => {
                if !vd::is_collapsed(st, *k) {
                    if x >= r.right() - 18.0 && y >= r.bottom() - 18.0 {
                        return EdgeHit::ResizeSE;
                    }
                    if x >= r.right() - 8.0 && y >= r.y + vd::SHELF_HEAD {
                        return EdgeHit::ResizeE;
                    }
                    if y >= r.bottom() - 8.0 {
                        return EdgeHit::ResizeS;
                    }
                }
                if y <= r.y + vd::SHELF_HEAD {
                    EdgeHit::Move
                } else {
                    EdgeHit::Body
                }
            }
            What::DesktopClock | What::DesktopMedia | What::DesktopStats | What::DesktopTodo => EdgeHit::Move,
            _ => EdgeHit::Body,
        }
    }

    /// Clamps and snaps a dragged desktop card to screen margins, sibling edges, or a 12px grid (`free` disables snapping).
    pub fn snap_move(&self, st: &State, key: &str, mut r: Rect, free: bool) -> Rect {
        let (left, top, right, bottom) = self.bounds(st);
        let min_x = if st.cfg.bar.edge == Edge::Left { left } else { 8.0 };
        let max_x = (self.ctx.w - r.w - if st.cfg.bar.edge == Edge::Right { right } else { 8.0 }).max(min_x);
        let max_y = (self.ctx.h - bottom - r.h).max(top);
        r.x = r.x.clamp(min_x, max_x);
        r.y = r.y.clamp(top, max_y);
        if free {
            return rect(r.x.round(), r.y.round(), r.w, r.h);
        }
        const SNAP: f32 = 10.0;
        const GAP: f32 = 12.0;
        let mut sx: Option<f32> = None;
        let mut sy: Option<f32> = None;
        let mut try_x = |target: f32| {
            if (r.x - target).abs() <= SNAP && sx.is_none_or(|b| (r.x - target).abs() < (r.x - b).abs()) {
                sx = Some(target);
            }
        };
        let mut try_y = |target: f32| {
            if (r.y - target).abs() <= SNAP && sy.is_none_or(|b| (r.y - target).abs() < (r.y - b).abs()) {
                sy = Some(target);
            }
        };
        try_x(left.max(18.0));
        try_x((self.ctx.w - r.w - right.max(18.0)).max(min_x));
        try_y(top);
        try_y((self.ctx.h - bottom - r.h).max(top));
        for (w, s) in &self.surfaces {
            if card_key(w) == key {
                continue;
            }
            let o = s.rect;
            try_x(o.x);
            try_x(o.right() - r.w);
            try_x(o.right() + GAP);
            try_x(o.x - r.w - GAP);
            try_y(o.y);
            try_y(o.bottom() - r.h);
            try_y(o.bottom() + GAP);
            try_y(o.y - r.h - GAP);
        }
        let x = sx.unwrap_or_else(|| (r.x / 12.0).round() * 12.0).clamp(min_x, max_x);
        let y = sy.unwrap_or_else(|| (r.y / 12.0).round() * 12.0).clamp(top, max_y);
        rect(x.round(), y.round(), r.w, r.h)
    }

    /// Computes live resized shelf bounds with clean clamping and subtle 12px grid snapping.
    pub fn snap_resize(&self, st: &State, edge: EdgeHit, origin: Rect, dx: f32, dy: f32, free: bool) -> Rect {
        let (_, _, right, bottom) = self.bounds(st);
        let right_margin = if st.cfg.bar.edge == Edge::Right { right } else { 8.0 };
        let max_w = (self.ctx.w - origin.x - right_margin).clamp(vd::MIN_SHELF_W, vd::MAX_SHELF_W);
        let max_h = (self.ctx.h - bottom - origin.y).max(vd::MIN_SHELF_H);
        let mut w = origin.w;
        let mut h = origin.h;
        if matches!(edge, EdgeHit::ResizeE | EdgeHit::ResizeSE) {
            w = (origin.w + dx).clamp(vd::MIN_SHELF_W, max_w);
            if !free {
                w = ((w / 12.0).round() * 12.0).clamp(vd::MIN_SHELF_W, max_w);
            }
        }
        if matches!(edge, EdgeHit::ResizeS | EdgeHit::ResizeSE) {
            h = (origin.h + dy).clamp(vd::MIN_SHELF_H, max_h);
            if !free {
                h = ((h / 12.0).round() * 12.0).clamp(vd::MIN_SHELF_H, max_h);
            }
        }
        rect(origin.x, origin.y, w.round(), h.round())
    }

    /// Applies an immediate live drag or resize preview directly in the compositor (reflowing columns live).
    pub fn preview_live(&mut self, st: &State, motion: Motion, key: String, r: Rect) {
        self.live = Some((key.clone(), r));
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        if let Some((w, s)) = self.surfaces.iter_mut().find(|(w, _)| card_key(w) == key) {
            let resized = (s.rect.w - r.w).abs() > 0.5 || (s.rect.h - r.h).abs() > 0.5;
            let dirty = if resized { topic::VIEW } else { 0 };
            let _ = s.update(&cx, w, r, dirty, None);
        }
        self.mask(st);
    }

    pub fn end_live(&mut self) -> Option<(String, Rect)> {
        self.live.take()
    }

    /// Triggers a tactile launch bounce on the shelf icon matching `path`.
    pub fn hop_path(&mut self, st: &State, motion: Motion, path: &str) {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        for (w, s) in &mut self.surfaces {
            let What::DesktopShelf(k) = w else { continue };
            let key = if path.eq_ignore_ascii_case("shell:RecycleBinFolder") { "desk:recycle".to_string() } else { format!("desk:{}:{}", k.key(), path) };
            let _ = s.page.poke(&cx, &key, Poke::Hop(STEP));
        }
    }

    /// Resolves a file drop point on this desktop overlay to either a hovered desktop folder or the Desktop directory.
    pub fn drop_target(&self, x: f32, y: f32) -> Option<String> {
        let (idx, place) = self.hit(x, y)?;
        if let Some(p) = place {
            if let Some((spot, _)) = self.spot(idx, p) {
                if let Act::DesktopLaunch(path) = &spot.act {
                    if std::path::Path::new(path).is_dir() {
                        return Some(path.clone());
                    }
                }
            }
        }
        if matches!(self.surfaces.get(idx).map(|(w, _)| w), Some(What::DesktopShelf(_))) {
            return smooth_platform::desktop::user_desktop_dir().map(|p| p.to_string_lossy().into_owned());
        }
        None
    }

    pub fn spot(&self, idx: usize, place: Place) -> Option<(&Spot, Rect)> {
        let (_, s) = self.surfaces.get(idx)?;
        Some((s.page.spot(place)?, s.page.place(place)?.offset(s.rect.x, s.rect.y)))
    }

    pub fn hover(&mut self, st: &State, motion: Motion, at: Option<(usize, Place)>) {
        if self.hovered == at {
            return;
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        if let Some((old_i, _)) = self.hovered {
            if at.is_none_or(|(i, _)| i != old_i) {
                if let Some((_, s)) = self.surfaces.get_mut(old_i) {
                    let _ = s.page.hover(&cx, None);
                }
            }
        }
        if let Some((i, p)) = at {
            if let Some((_, s)) = self.surfaces.get_mut(i) {
                let _ = s.page.hover(&cx, Some(p));
            }
        }
        self.hovered = at;
    }

    pub fn feel(&mut self, st: &State, motion: Motion, idx: usize, place: Place, at: Option<(f32, f32)>) {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        if let Some((_, s)) = self.surfaces.get_mut(idx) {
            let _ = s.page.press(&cx, place, at.map(|(x, y)| (x - s.rect.x, y - s.rect.y)));
            if let Some(key) = s.page.spot(place).and_then(|p| p.pic.clone()) {
                let _ = s.page.poke(&cx, &key, if at.is_some() { Poke::Down } else { Poke::Up });
            }
        }
    }

    pub fn scroll(&mut self, st: &State, motion: Motion, x: f32, y: f32, turn: crate::win::Wheel) -> bool {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        for (w, s) in self.surfaces.iter_mut().rev() {
            if s.rect.contains(x, y) {
                return s.page.scroll(&cx, w, Some((x - s.rect.x, y - s.rect.y)), turn).unwrap_or(false);
            }
        }
        false
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        for (_, s) in &self.surfaces {
            s.page.levels(v, time);
        }
    }

    pub fn has_wave(&self) -> bool {
        self.surfaces.iter().any(|(_, s)| s.page.has_wave())
    }

    pub fn has_stats(&self) -> bool {
        self.surfaces.iter().any(|(w, _)| *w == What::DesktopStats)
    }

    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let mut next = self.wall_bg.tick(&self.root, now);
        for (_, s) in &mut self.surfaces {
            if let Some(t) = s.tick(now) {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        }
        self.leaving.retain(|s| {
            let left = s.glass.left(now);
            if left.is_zero() {
                let _ = self.cards_root.Children().and_then(|c| c.Remove(&s.glass.root));
                false
            } else {
                let at = now + left;
                next = Some(next.map_or(at, |n| n.min(at)));
                true
            }
        });
        next
    }

    pub fn clear_wallpaper(&mut self) -> Result<()> {
        self.wall_bg.clear(&self.root)
    }

    /// Both layers stay below the cards and outside the input mask.
    pub fn sync_wallpaper(&mut self, st: &State, scene: Scene, motion: Motion) -> Result<()> {
        let time = if st.saving() || st.pal.edge.is_some() { Duration::ZERO } else { motion.wallpaper() };
        let (w, h) = (self.m.w as f32, self.m.h as f32);
        let depth = if st.cfg.desktop.wall_speed > 0.01 { scene.depth(st) * st.cfg.desktop.wall_intensity } else { 0.0 };
        self.wall_bg.paint(&self.root, &self.gfx, scene, time, depth, |layer| {
            // One scale keeps circular features round on portrait and ultrawide displays.
            let scale = 0.62_f32.min(1440.0 / w).min(860.0 / h);
            let bw = (w * scale).round().max(1.0);
            let bh = (h * scale).round().max(1.0);
            layer.paint(bw, bh, 1.0, |p| draw_scene(p, st, rect(0.0, 0.0, bw, bh), scene))?;
            layer.fill_size(w, h)
        })
    }
}

/// Fade the frozen image above the live one so the desktop never shows
/// through the middle of a wallpaper change.
#[derive(Default)]
struct WallpaperLayers {
    live: Option<(Scene, Layer)>,
    fading: Vec<(Layer, Instant)>,
}

impl WallpaperLayers {
    fn finish(&mut self, root: &ContainerVisual) -> Result<()> {
        while let Some((layer, _)) = self.fading.last() {
            root.Children()?.Remove(&layer.visual)?;
            self.fading.pop();
        }
        Ok(())
    }

    fn clear(&mut self, root: &ContainerVisual) -> Result<()> {
        self.finish(root)?;
        if let Some((_, layer)) = &self.live {
            root.Children()?.Remove(&layer.visual)?;
            self.live = None;
        }
        Ok(())
    }

    fn tick(&mut self, root: &ContainerVisual, now: Instant) -> Option<Instant> {
        self.fading.retain(|(layer, end)| {
            if now < *end {
                return true;
            }
            let _ = root.Children().and_then(|c| c.Remove(&layer.visual));
            false
        });
        self.fading.iter().map(|(_, end)| *end).min()
    }

    fn paint(&mut self, root: &ContainerVisual, gfx: &Rc<Gfx>, scene: Scene, time: Duration, depth: f32, draw: impl FnOnce(&Layer) -> Result<()>) -> Result<()> {
        if time.is_zero() || self.live.as_ref().is_some_and(|(_, layer)| layer.stale()) {
            self.finish(root)?;
        }
        if let Some((current, layer)) = &mut self.live {
            if *current == scene || time.is_zero() || layer.stale() {
                if time.is_zero() {
                    layer.visual.SetScale(windows_numerics::Vector3 { X: 1., Y: 1., Z: 1. })?;
                }
                draw(layer)?;
                *current = scene;
                return Ok(());
            }
        }
        // Each outgoing frame keeps its original opacity animation. The live
        // layer stays opaque underneath, even on A -> B -> C interruptions.
        // Bound texture use for input faster than the normal hover delay.
        self.tick(root, Instant::now());
        if self.fading.len() >= 6 {
            root.Children()?.Remove(&self.fading[0].0.visual)?;
            self.fading.remove(0);
        }
        let next = gfx.layer()?;
        draw(&next)?;
        if self.live.is_some() && depth > 0.0 {
            let size = next.visual.Size()?;
            next.visual.SetCenterPoint(windows_numerics::Vector3 { X: size.X * 0.5, Y: size.Y * 0.5, Z: 0. })?;
            zoom(&next.visual, Some(1.0 + 0.022 * depth), 1.0, time)?;
        }
        root.Children()?.InsertAtBottom(&next.visual)?;
        if let Some((_, old)) = self.live.replace((scene, next)) {
            if fade(&old.visual, Some(1.0), 0.0, time, Duration::ZERO).is_ok() {
                self.fading.push((old, Instant::now() + time));
            } else {
                root.Children()?.Remove(&old.visual)?;
            }
        }
        Ok(())
    }
}

impl Drop for DesktopOverlay {
    fn drop(&mut self) {
        crate::drop::refuse(self.input);
        win::destroy(self.input);
        win::destroy(self.show);
    }
}

fn rects_overlap(a: Rect, b: Rect, pad: f32) -> bool {
    a.x < b.right() + pad && a.right() + pad > b.x && a.y < b.bottom() + pad && a.bottom() + pad > b.y
}

/// Nudge a desktop card out of any overlap with already-placed cards:
/// first try shifting downward in the same column, then flowing into an adjacent column to the right
/// (or left if the right side is full).
fn resolve_desktop_overlap(mut r: Rect, placed: &[Rect], left_pad: f32, top_pad: f32, max_y: f32, max_x: f32) -> Rect {
    let pad = 8.0;
    let min_x = left_pad.max(12.0);
    if !placed.iter().any(|&b| rects_overlap(r, b, pad)) {
        return r;
    }

    let fits = |cand: Rect| cand.x >= min_x && cand.right() <= max_x && cand.y >= top_pad && cand.bottom() <= max_y && !placed.iter().any(|&b| rects_overlap(cand, b, pad));

    // 1. Try shifting down in the same column.
    let mut down = r;
    for _ in 0..8 {
        if let Some(hit) = placed.iter().copied().filter(|&b| rects_overlap(down, b, pad)).max_by(|a, b| a.bottom().total_cmp(&b.bottom())) {
            down.y = hit.bottom() + 12.0;
        } else {
            break;
        }
    }
    if fits(down) {
        return down;
    }

    // 2. Try flowing into free columns to the right (e.g. Folders & Files beside a tall Apps shelf).
    let mut xs: Vec<f32> = placed.iter().map(|b| b.right() + 14.0).collect();
    xs.sort_by(|a, b| a.total_cmp(b));
    xs.dedup_by(|a, b| (*a - *b).abs() < 4.0);
    for cx in xs {
        if cx + r.w > max_x {
            continue;
        }
        let mut cand = rect(cx, top_pad, r.w, r.h);
        for _ in 0..8 {
            if let Some(hit) = placed.iter().copied().filter(|&b| rects_overlap(cand, b, pad)).max_by(|a, b| a.bottom().total_cmp(&b.bottom())) {
                cand.y = hit.bottom() + 12.0;
            } else {
                break;
            }
        }
        if fits(cand) {
            return cand;
        }
    }

    // 3. Fallback: try placing to the left of blocking cards.
    let mut lxs: Vec<f32> = placed.iter().map(|b| b.x - r.w - 14.0).collect();
    lxs.sort_by(|a, b| b.total_cmp(a));
    for cx in lxs {
        if cx < min_x {
            continue;
        }
        let mut cand = rect(cx, top_pad, r.w, r.h);
        for _ in 0..8 {
            if let Some(hit) = placed.iter().copied().filter(|&b| rects_overlap(cand, b, pad)).max_by(|a, b| a.bottom().total_cmp(&b.bottom())) {
                cand.y = hit.bottom() + 12.0;
            } else {
                break;
            }
        }
        if fits(cand) {
            return cand;
        }
    }

    r.x = r.x.clamp(min_x, (max_x - r.w).max(min_x));
    r.y = r.y.clamp(top_pad, (max_y - r.h).max(top_pad));
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wallpaper_changes_keep_one_live_layer_and_release_the_frozen_frame() -> Result<()> {
        use crate::ui::tests::{state, Easel};
        use smooth_core::config::LivingWall;
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let root = gfx.compositor.CreateContainerVisual()?;
        let kids = root.Children()?;
        let cards = gfx.compositor.CreateContainerVisual()?;
        kids.InsertAtTop(&cards)?;
        let mut layers = WallpaperLayers::default();
        let mut st = state();
        let time = Motion::default().wallpaper();
        let paint = |walls: &mut WallpaperLayers, st: &State, time| {
            let scene = views::wallpaper::scene(st).unwrap();
            walls.paint(&root, gfx, scene, time, scene.depth(st), |l| l.paint(360.0, 220.0, 1.0, |p| draw_scene(p, st, p.area(), scene)))
        };
        st.cfg.desktop.wall_kind = LivingWall::Aurora;
        paint(&mut layers, &st, time)?;
        let first = layers.live.as_ref().unwrap().1.visual.clone();
        st.wall_rt.clock += 1.0;
        st.wall_rt.energy = 0.7;
        paint(&mut layers, &st, time)?;
        assert_eq!(layers.live.as_ref().unwrap().1.visual, first);
        assert_eq!(kids.Count()?, 2);
        for kind in [LivingWall::Sakura, LivingWall::Meadow, LivingWall::Horizon] {
            st.cfg.desktop.wall_kind = kind;
            paint(&mut layers, &st, time)?;
            assert_eq!(kids.Count()?, 2 + layers.fading.len() as i32);
            assert!(Some(layers.live.as_ref().unwrap().0) == views::wallpaper::scene(&st));
        }
        assert_eq!(layers.fading.len(), 3);
        assert_eq!(layers.fading[0].0.visual, first);
        let start = layers.fading[0].1;
        let end = layers.fading.last().unwrap().1;
        assert_eq!(layers.tick(&root, start - Duration::from_millis(1)), Some(start));
        assert_eq!(layers.tick(&root, end), None);
        assert_eq!(kids.Count()?, 2);
        st.pal.dark = !st.pal.dark;
        paint(&mut layers, &st, time)?;
        assert_eq!(kids.Count()?, 3);
        paint(&mut layers, &st, Duration::ZERO)?;
        assert_eq!(kids.Count()?, 2);
        st.cfg.desktop.wall_kind = LivingWall::Aurora;
        paint(&mut layers, &st, Duration::ZERO)?;
        assert!(layers.fading.is_empty());
        layers.clear(&root)?;
        assert_eq!(kids.Count()?, 1);
        Ok(())
    }

    #[test]
    fn folders_and_files_never_overlap_tall_apps_shelf() {
        let apps = rect(18.0, 14.0, 480.0, 820.0);
        let placed_1 = vec![apps];
        let folders = resolve_desktop_overlap(rect(18.0, 68.0, 168.0, 42.0), &placed_1, 14.0, 14.0, 880.0, 1460.0);
        assert!(!rects_overlap(apps, folders, 8.0));
        assert!(folders.x >= apps.right() + 12.0);

        let placed_2 = vec![apps, folders];
        let files = resolve_desktop_overlap(rect(18.0, 650.0, 168.0, 42.0), &placed_2, 14.0, 14.0, 880.0, 1460.0);
        assert!(!rects_overlap(apps, files, 8.0));
        assert!(!rects_overlap(folders, files, 8.0));
        assert!(files.y >= folders.bottom() + 10.0);
    }
}
