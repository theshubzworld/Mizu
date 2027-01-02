//! A piece of glass together with what is in it. Painting happens only here; everything that
//! moves is handed to the compositor.
mod start_light;

use crate::controls::{self, Controls, Roller};
use crate::state::{Act, Field, State, What};
use crate::ui::{draw_sprite, Ctx, Drawn, Out, Spot, Sprite, Ui};
use crate::views;
use smooth_compose::glass::{fade, go, scale, zoom};
use smooth_compose::parts::{glide, push, soft_edges, Caret, Frame, Lens, Marquee, Verse, Wave};
use smooth_compose::play;
use smooth_compose::reading::reads_rtl;
use smooth_compose::{Gfx, Glass, GlassStyle, Layer, Shape};
use smooth_core::color::Color;
use smooth_core::date::Date;
use smooth_core::start::{Target, Tile, Zone};
use smooth_core::{rect, Rect};
use smooth_motion::{Motion, Spring};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// What painting needs to know.
pub struct Cx<'a> {
    pub gfx: &'a Rc<Gfx>,
    pub st: &'a State,
    pub motion: Motion,
    pub ctx: Ctx,
    pub scale: f32,
    pub lens: &'a Lens,
}

const TILE: f32 = 480.0;
/// Where strip `i` begins and how high it is. It ends on a whole pixel, or two strips would share one,
/// and what is translucent would show a line there.
fn strip(i: i32, total: f32, k: f32) -> (f32, f32) {
    let tile = tile(k);
    let y = i as f32 * tile;
    // A hair less than whole pixels, as layers round up.
    (y, (tile - 0.01 / k).min(total - y).max(1.0))
}
fn tile(k: f32) -> f32 {
    (TILE * k).round() / k
}
/// How long a list goes on after a finger has pushed it, in seconds: by then it has lost two thirds of its speed.
const PUSHED: f32 = 0.3;
/// How wide the edge is that a list can be dragged by.
const GRIP: f32 = 8.0;

pub fn px(r: Rect, k: f32) -> Rect {
    let (x, y) = ((r.x * k).round(), (r.y * k).round());
    rect(x, y, (r.right() * k).round() - x, (r.bottom() * k).round() - y)
}

/// One of the clickable places of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Chrome(usize),
    Body(usize),
    /// In the list of the day.
    Day(usize),
}

/// Leave four units around the icon for the folder's shadow.
const DRAG_SIZE: f32 = views::start::ICON_SIZE + 8.0;

/// One small layer follows the pointer without repainting the grid. Losing capture drops it too.
pub struct DragIcon {
    host: ContainerVisual,
    layer: Layer,
}

impl DragIcon {
    pub fn grouping(&self, on: bool, motion: Motion) {
        let _ = fade(&self.layer.visual, None, if on { 0.0 } else { 0.85 }, motion.content_in(), Duration::ZERO);
    }

    pub fn move_to(&self, x: f32, y: f32, scale: f32) {
        let half = DRAG_SIZE / 2.0;
        let _ = self.layer.visual.SetOffset(Vector3 { X: ((x - half) * scale).round(), Y: ((y - half - 10.0) * scale).round(), Z: 0.0 });
    }
}

impl Drop for DragIcon {
    fn drop(&mut self) {
        let _ = self.host.Children().and_then(|c| c.Remove(&self.layer.visual));
    }
}

/// The scrolled part. It is painted in strips, and only the ones near the view exist.
struct Body {
    controls: Controls,
    clip: ContainerVisual,
    scroller: ContainerVisual,
    strips: BTreeMap<i32, (Layer, Vec<Sprite>)>,
    /// Only during a drag. The tile and its label travel together in the scroller.
    pins: HashMap<Tile, (Layer, Rect, bool)>,
    hover: Frame,
    sprites_host: ContainerVisual,
    sprites: HashMap<String, Live>,
    hovered_pic: Option<String>,
    ring: Option<Frame>,
    focus: Option<Frame>,
    caret: Option<Caret>,
    /// The mark that shows how far down the list is.
    thumb: SpriteVisual,
    /// The pointer is at it, so it stays in sight and can be dragged.
    held: bool,
    area: Rect,
    total: f32,
    scroll: f32,
    /// What was brought into the middle last.
    centre: Option<Rect>,
    /// A finger has pushed it: when, from where, how fast, and how it comes to rest.
    pushed: Option<(Instant, f32, f32, Spring)>,
    /// Whose list it is, if it is the list of a day.
    day: Option<Date>,
    /// Read from right to left, so its mark is on the left.
    rtl: bool,
    out: Out,
}

fn has_controls(w: &What) -> bool {
    matches!(w, What::Settings(_) | What::Quick(crate::state::Quick::Power) | What::Widget(smooth_core::config::Island::Wallpaper))
}

/// What shows where the pointer is: a light, or a frame in a contrast theme.
fn hover(cx: &Cx, area: (f32, f32)) -> Result<Frame> {
    let pal = &cx.st.pal;
    match pal.edge {
        Some(_) => Frame::new(cx.gfx, area, (2.0 * cx.scale).round(), pal.accent),
        None => Frame::new(cx.gfx, area, 0.0, pal.glow),
    }
}

impl Body {
    fn new(cx: &Cx, host: &ContainerVisual, area: Rect, total: f32, day: Option<Date>) -> Result<Body> {
        let c = &cx.gfx.compositor;
        let k = cx.scale;
        let a = px(area, k);
        let clip = c.CreateContainerVisual()?;
        clip.SetOffset(Vector3 { X: a.x, Y: a.y, Z: 0.0 })?;
        clip.SetSize(Vector2 { X: a.w, Y: a.h })?;
        clip.SetClip(&c.CreateInsetClip()?)?;
        let scroller = c.CreateContainerVisual()?;
        clip.Children()?.InsertAtTop(&scroller)?;
        let hover = hover(cx, (a.w, total * k))?;
        scroller.Children()?.InsertAtTop(&hover.visual)?;
        let sprites_host = c.CreateContainerVisual()?;
        scroller.Children()?.InsertAtTop(&sprites_host)?;
        let thumb = c.CreateSpriteVisual()?;
        thumb.SetBrush(&c.CreateColorBrushWithColor(smooth_compose::glass::ui_color(cx.st.pal.faint))?)?;
        thumb.SetOpacity(0.0)?;
        clip.Children()?.InsertAtTop(&thumb)?;
        host.Children()?.InsertAtTop(&clip)?;
        Ok(Body {
            controls: Controls::default(),
            clip,
            scroller,
            strips: BTreeMap::new(),
            pins: HashMap::new(),
            hover,
            sprites_host,
            sprites: HashMap::new(),
            hovered_pic: None,
            ring: None,
            focus: None,
            caret: None,
            thumb,
            held: false,
            area,
            total,
            scroll: 0.0,
            centre: None,
            pushed: None,
            day,
            rtl: cx.st.rtl,
            out: Out::default(),
        })
    }
    fn paint(&mut self, cx: &Cx, w: &What, again: bool) -> Result<()> {
        let k = cx.scale;
        let tile = tile(k);
        let last = ((self.total / tile).ceil() as i32 - 1).max(0);
        // All that comes past on the way.
        let (top, end) = self.pushed.filter(|p| p.0.elapsed().as_secs() < 2).map_or((self.scroll, self.scroll), |p| (p.1.min(self.scroll), p.1.max(self.scroll)));
        let from = (((top - tile * 0.5) / tile).floor() as i32).clamp(0, last);
        let to = (((end + self.area.h + tile * 0.5) / tile).floor() as i32).clamp(0, last);
        let kids = self.scroller.Children()?;
        self.strips.retain(|i, (l, _)| {
            let keep = (from - !again as i32..=to + !again as i32).contains(i);
            if !keep {
                let _ = kids.Remove(&l.visual);
            }
            keep
        });
        for i in from..=to {
            if self.strips.contains_key(&i) && !again {
                continue;
            }
            let (y, h) = strip(i, self.total, k);
            let fresh = !self.strips.contains_key(&i);
            if fresh {
                self.strips.insert(i, (cx.gfx.layer()?, vec![]));
            }
            let limit = self.limit();
            let (l, strip_sprites) = self.strips.get_mut(&i).unwrap();
            let out = &mut self.out;
            let mut gathered = vec![];
            l.paint(self.area.w, h, k, |p| {
                p.inner(rect(0.0, -y, self.area.w, self.total), |p| {
                    let mut ui = Ui::new(p, cx.st, cx.ctx);
                    ui.animate_controls = has_controls(w) && controls::enabled(cx);
                    if self.day.is_some() {
                        views::day(&mut ui);
                    } else {
                        views::body(&mut ui, w);
                    }
                    let mut done = ui.done();
                    gathered = std::mem::take(&mut done.sprites);
                    *out = done;
                })
            })?;
            *strip_sprites = gathered;
            if fresh {
                let top = (y * k).round();
                l.visual.SetOffset(Vector3 { X: 0.0, Y: top, Z: 0.0 })?;
                if limit > 0.0 {
                    soft_edges(cx.gfx, l, &self.scroller.cast()?, top, self.area.h * k, self.total * k, 26.0 * k)?;
                }
                kids.InsertAtBottom(&l.visual)?;
            }
        }
        if has_controls(w) {
            let top = *self.strips.keys().next().unwrap_or(&from) as f32 * tile;
            let bottom = (*self.strips.keys().next_back().unwrap_or(&to) + 1) as f32 * tile;
            self.controls.sync(cx, &self.sprites_host, &self.out.controls, top, bottom)?;
        }
        self.sync_sprites(cx)?;
        if !self.pins.is_empty() || !self.out.pin_cells.is_empty() && cx.st.pin_drag.is_some() {
            self.moving_pins(cx, w)?;
        }
        match self.out.ring {
            Some((r, q)) => {
                if self.ring.is_none() {
                    let f = Frame::new(cx.gfx, (self.area.w * k, self.total * k), (2.0 * k).round(), cx.st.pal.accent)?;
                    kids.InsertAtTop(&f.visual)?;
                    self.ring = Some(f);
                }
                self.ring.as_ref().unwrap().go(px(r, k), q * k, cx.motion.follow(), Duration::ZERO)?;
            }
            None => {
                if let Some(f) = self.ring.take() {
                    kids.Remove(&f.visual)?;
                }
            }
        }
        match (self.out.caret, &self.caret) {
            (Some(r), Some(c)) => c.place(px(r, k))?,
            (Some(r), None) => {
                let c = Caret::new(cx.gfx, cx.st.pal.accent)?;
                kids.InsertAtTop(&c.visual)?;
                c.place(px(r, k))?;
                self.caret = Some(c);
            }
            (None, _) => {
                if let Some(c) = self.caret.take() {
                    kids.Remove(&c.visual)?;
                }
            }
        }
        Ok(())
    }
    /// Keep floating tile icons in sync with the painted strips.
    fn sync_sprites(&mut self, cx: &Cx) -> Result<()> {
        let k = cx.scale;
        let kids = self.sprites_host.Children()?;
        let mut old = std::mem::take(&mut self.sprites);
        for (_, strip_sprites) in self.strips.values() {
            for s in strip_sprites {
                if self.sprites.contains_key(&s.key) {
                    continue;
                }
                let r = px(s.r, k);
                let was = old.remove(&s.key);
                let fresh = was.is_none();
                let mut live = was.unwrap_or(Live { sprite: s.clone(), pic: None, dot: None, badge: None, light: None });
                let changed = live.sprite.draw != s.draw || live.sprite.r.w != s.r.w || live.sprite.r.h != s.r.h;
                if live.pic.is_none() {
                    let (holder, l) = (cx.gfx.compositor.CreateContainerVisual()?, cx.gfx.layer()?);
                    holder.Children()?.InsertAtTop(&l.visual)?;
                    kids.InsertAtTop(&holder)?;
                    live.pic = Some((holder, l));
                }
                let (holder, l) = live.pic.as_ref().unwrap();
                if fresh || changed || l.stale() {
                    // Slight oversampling keeps icons sharp while lifted and scaled on hover.
                    l.paint(s.r.w, s.r.h, k * 1.25, |p| {
                        let a = p.area();
                        draw_sprite(p, &cx.st.pal, &s.draw, a)
                    })?;
                    l.stretch()?;
                    l.visual.SetSize(Vector2 { X: r.w, Y: r.h })?;
                    holder.SetSize(Vector2 { X: r.w, Y: r.h })?;
                }
                if fresh {
                    l.visual.SetCenterPoint(Vector3 { X: r.w / 2.0, Y: r.h / 2.0, Z: 0.0 })?;
                }
                if let Drawn::Theme(preset) = s.draw {
                    if fresh || changed {
                        if let Some(dot) = live.dot.take() {
                            l.visual.Children()?.Remove(&dot.visual)?;
                        }
                        let dot = Frame::new(cx.gfx, (r.w, r.h), 0.0, preset.spec().accent_swatch)?;
                        l.visual.Children()?.InsertAtTop(&dot.visual)?;
                        live.dot = Some(dot);
                        live.mini_dock(cx, self.hovered_pic.as_ref() == Some(&s.key), r)?;
                    }
                }
                glide(holder, r.x, r.y, cx.motion.follow().filter(|_| !fresh))?;
                live.sync_light(cx, s, fresh || changed)?;
                live.sprite = s.clone();
                self.sprites.insert(s.key.clone(), live);
            }
        }
        for (_, l) in old {
            if let Some((holder, _)) = l.pic {
                let _ = kids.Remove(&holder);
            }
        }
        if self.hovered_pic.as_ref().is_some_and(|key| !self.sprites.contains_key(key)) {
            self.hovered_pic = None;
        }
        Ok(())
    }

    /// Gently lifts and scales the hovered icon on a compositor spring.
    fn hover_pic(&mut self, cx: &Cx, key: Option<&str>) -> Result<()> {
        if self.hovered_pic.as_deref() == key {
            return Ok(());
        }
        let lift = cx.motion.follow().map(|s| Spring::new(s.omega * 1.15, s.zeta));
        let rest = cx.motion.feedback();
        if let Some(old) = self.hovered_pic.take() {
            if let Some(live) = self.sprites.get(&old) {
                if let Some(light) = &live.light {
                    light.change(|s| s.hovered = false)?;
                }
                live.mini_dock(cx, false, px(live.sprite.r, cx.scale))?;
            }
            if let Some((_, l)) = self.sprites.get(&old).filter(|s| s.light.is_none()).and_then(|s| s.pic.as_ref()) {
                scale(&l.visual, None, 1.0, rest, Duration::ZERO)?;
                go(&l.visual, h!("Offset.Y"), None, 0.0, rest, Duration::ZERO)?;
            }
        }
        if let Some(new) = key {
            if let Some(light) = self.sprites.get(new).and_then(|s| s.light.as_ref()) {
                light.change(|s| s.hovered = true)?;
                self.hovered_pic = Some(new.to_string());
                return Ok(());
            }
            if let Some((_, l)) = self.sprites.get(new).and_then(|s| s.pic.as_ref()) {
                if !cx.motion.reduced {
                    let live = &self.sprites[new];
                    let miniature = matches!(live.sprite.draw, Drawn::Theme(_));
                    live.mini_dock(cx, true, px(live.sprite.r, cx.scale))?;
                    let (factor, dy) = if miniature { (1.035, -2.0) } else { (1.16, -4.0) };
                    scale(&l.visual, None, factor, lift, Duration::ZERO)?;
                    go(&l.visual, h!("Offset.Y"), None, dy * cx.scale, lift, Duration::ZERO)?;
                }
                self.hovered_pic = Some(new.to_string());
            }
        }
        Ok(())
    }
    /// Keep in the middle what belongs there. A list that has only just come begins with it.
    fn middle(&mut self, cx: &Cx, w: &What) -> Result<()> {
        let before = std::mem::replace(&mut self.centre, self.out.centre);
        let Some(r) = self.centre.filter(|_| before != self.centre) else { return Ok(()) };
        let to = (r.cy() - self.area.h / 2.0).clamp(0.0, self.limit());
        if to == self.scroll {
            return Ok(());
        }
        self.scroll = to;
        self.paint(cx, w, false)?;
        let spring = cx.motion.follow().filter(|_| before.is_some()).map(|s| Spring::new(s.omega * 0.6, 1.0));
        glide(&self.scroller, 0.0, -(to * cx.scale).round(), spring)?;
        self.mark(cx.scale, spring)
    }
    fn moving_pins(&mut self, cx: &Cx, w: &What) -> Result<()> {
        let kids = self.scroller.Children()?;
        let mut old = std::mem::take(&mut self.pins);
        if let Some(d) = cx.st.pin_drag.as_ref().filter(|d| d.folder.is_some() == matches!(w, What::StartFolder(_))) {
            for (i, tile) in d.tiles.iter().enumerate() {
                if i == d.from {
                    continue;
                }
                let Some(&cell) = self.out.pin_cells.get(d.position(i)) else { continue };
                if cell.bottom() < self.scroll - cell.h || cell.y > self.scroll + self.area.h + cell.h {
                    continue;
                }
                let r = px(cell, cx.scale);
                let group = d.target == Target::Group(i);
                let previous = old.remove(tile);
                let fresh = previous.is_none();
                let (layer, prev, was_group) = match previous {
                    Some(l) => l,
                    None => {
                        let l = cx.gfx.layer()?;
                        kids.InsertAtTop(&l.visual)?;
                        let start = px(self.out.pin_cells.get(i).copied().unwrap_or(cell), cx.scale);
                        glide(&l.visual, start.x, start.y, None)?;
                        l.visual.SetCenterPoint(Vector3 { X: r.w / 2.0, Y: r.h / 2.0, Z: 0.0 })?;
                        (l, start, false)
                    }
                };
                if fresh || was_group != group || layer.stale() || prev.w != r.w || prev.h != r.h {
                    layer.paint(cell.w, cell.h, cx.scale, |p| {
                        let ui = Ui::new(p, cx.st, cx.ctx);
                        views::start::paint_tile(&ui, ui.p.area(), tile, d.preview(i));
                    })?;
                }
                if prev != r {
                    glide(&layer.visual, r.x, r.y, cx.motion.follow())?;
                }
                if group && !was_group {
                    scale(&layer.visual, Some(0.62), 1.0, cx.motion.bounce(), Duration::ZERO)?;
                    fade(&layer.visual, Some(0.45), 1.0, cx.motion.content_in(), Duration::ZERO)?;
                }
                self.pins.insert(tile.clone(), (layer, r, group));
            }
        }
        for (layer, ..) in old.into_values() {
            kids.Remove(&layer.visual)?;
        }
        Ok(())
    }

    /// Scroll no further than it takes to see all of `r`.
    fn show(&mut self, cx: &Cx, w: &What, r: Rect) -> Result<()> {
        let spring = cx.motion.follow().map(|s| Spring::new(s.omega, 1.0));
        // Clear of the edges, where everything fades. At the top the heading above it comes along.
        const EDGE: f32 = 24.0;
        if r.y < 60.0 {
            self.go(cx, w, 0.0, spring)
        } else if r.y - EDGE < self.scroll {
            self.go(cx, w, r.y - EDGE, spring)
        } else if r.bottom() + EDGE > self.scroll + self.area.h {
            self.go(cx, w, r.bottom() + EDGE - self.area.h, spring)
        } else {
            Ok(())
        }
    }
    fn limit(&self) -> f32 {
        (self.total - self.area.h).max(0.0)
    }
    /// Put the mark on the edge where lines end, as far down as the scrolling has got to.
    fn mark(&self, k: f32, spring: Option<Spring>) -> Result<()> {
        let (y, h) = self.marked();
        let w = if self.held { 6.0 } else { 3.0 };
        self.thumb.SetSize(Vector2 { X: (w * k).round(), Y: h * k })?;
        let x = if self.rtl { 1.0 } else { self.area.w - w - 1.0 };
        glide(&self.thumb, (x * k).round(), y * k, spring)
    }
    /// Where the mark is, and how long.
    fn marked(&self) -> (f32, f32) {
        let h = (self.area.h * self.area.h / self.total.max(1.0)).max(24.0);
        ((self.area.h - h) * self.scroll / self.limit().max(1.0), h)
    }
    fn go(&mut self, cx: &Cx, w: &What, to: f32, spring: Option<Spring>) -> Result<()> {
        let to = to.clamp(0.0, self.limit());
        if to == self.scroll {
            return Ok(());
        }
        (self.scroll, self.pushed) = (to, None);
        self.paint(cx, w, false)?;
        glide(&self.scroller, 0.0, -(to * cx.scale).round(), spring)?;
        self.mark(cx.scale, spring)?;
        self.glimpse(cx)
    }
    /// Go on as fast as a finger has pushed it, slower and slower, and no further than there is.
    fn push(&mut self, cx: &Cx, w: &What, speed: f32) -> Result<()> {
        let (was, to) = (self.scroll, (self.scroll + speed * PUSHED).clamp(0.0, self.limit()));
        if (to - was).abs() < 1.0 || cx.motion.reduced {
            return Ok(());
        }
        // With this one it neither jerks when the finger lifts nor runs over the end.
        let spring = Spring::new(speed / (to - was), 1.0);
        (self.scroll, self.pushed) = (to, Some((Instant::now(), was, speed, spring)));
        self.paint(cx, w, false)?;
        push(&self.scroller, -(to * cx.scale).round(), -speed * cx.scale, spring)?;
        self.mark(cx.scale, Some(spring))?;
        self.glimpse(cx)
    }
    /// A finger has come down on it. If it is still on its way, it stays where it is.
    fn stop(&mut self, cx: &Cx, w: &What) -> Result<bool> {
        let Some((since, from, speed, spring)) = self.pushed else { return Ok(false) };
        let at = spring.sample(from, speed, self.scroll, since.elapsed().as_secs_f32()).0;
        let far = (at - self.scroll).abs() > 2.0;
        if far {
            self.go(cx, w, at, None)?;
        }
        self.pushed = None;
        Ok(far)
    }
    /// Show for a moment where we are.
    fn glimpse(&self, cx: &Cx) -> Result<()> {
        if self.held {
            return Ok(());
        }
        let a = cx.gfx.compositor.CreateScalarKeyFrameAnimation()?;
        for (t, v) in [(0.1, 1.0), (0.6, 1.0), (1.0, 0.0)] {
            a.InsertKeyFrame(t, v)?;
        }
        a.SetDuration(smooth_compose::glass::span(Duration::from_millis(900)))?;
        self.thumb.StartAnimation(h!("Opacity"), &a)
    }
    /// Begin where the page before this one had got to.
    fn resume(&mut self, cx: &Cx, w: &What, at: f32) -> Result<()> {
        self.scroll = at.clamp(0.0, self.limit());
        self.paint(cx, w, false)?;
        glide(&self.scroller, 0.0, -(self.scroll * cx.scale).round(), None)?;
        self.mark(cx.scale, None)
    }
}

/// A sprite on screen. A picture has two parts: the outer one glides to its place and grows under
/// the pointer, the picture inside gives way and hops.
struct Live {
    sprite: Sprite,
    pic: Option<(ContainerVisual, Layer)>,
    dot: Option<Frame>,
    /// On the picture, and a part of it, so it grows and hops along. Painted apart, for it reaches over the edge.
    badge: Option<Layer>,
    light: Option<start_light::Light>,
}
impl Live {
    /// The miniature dock's accent dot stretches into a pill on hover.
    fn mini_dock(&self, cx: &Cx, hovered: bool, r: Rect) -> Result<()> {
        let Some(dot) = &self.dot else { return Ok(()) };
        let k = cx.scale;
        let width = if hovered { 16.0 * k } else { 3.6 * k };
        let at = rect((r.w - width) * 0.5, r.h - 7.55 * k, width, 3.6 * k);
        dot.go(at, 1.8 * k, cx.motion.follow(), Duration::ZERO)
    }

    fn wear(&mut self, cx: &Cx, s: &Sprite) -> Result<()> {
        let Some((_, l)) = &self.pic else { return Ok(()) };
        let Some(b) = &s.badge else {
            return self.badge.take().map_or(Ok(()), |old| l.visual.Children()?.Remove(&old.visual));
        };
        let new = self.badge.is_none();
        if new {
            let v = cx.gfx.layer()?;
            l.visual.Children()?.InsertAtTop(&v.visual)?;
            self.badge = Some(v);
        }
        let Some(v) = &self.badge else { return Ok(()) };
        if new || self.sprite.badge != s.badge || self.sprite.r.w != s.r.w || v.stale() {
            let (k, at) = (cx.scale, b.place(s.r));
            v.paint(at.w, at.h, k * 2.0, |p| b.draw(p, p.area()))?;
            v.stretch()?;
            v.visual.SetSize(Vector2 { X: at.w * k, Y: at.h * k })?;
            v.visual.SetOffset(Vector3 { X: ((at.x - s.r.x) * k).round(), Y: ((at.y - s.r.y) * k).round(), Z: 0.0 })?;
        }
        Ok(())
    }
}

/// What a finger does to a list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pull {
    /// It has come down.
    Stop,
    By(f32),
    /// Lifted while it was moving this fast.
    Push(f32),
}

/// What can happen to a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Poke {
    Down,
    Up,
    /// So many units high.
    Hop(f32),
    Dip,
}
/// How far a hop goes when something opens, and when it only comes to the front.
pub const LEAP: f32 = 15.0;
pub const STEP: f32 = 6.0;

/// One content of the glass. Another panel is a new page fading in; another list under the
/// same chrome keeps this page and cross-fades only the list.
pub struct Page {
    controls: Controls,
    roller: Roller,
    root: ContainerVisual,
    above: ContainerVisual,
    chrome: Layer,
    size: Rect,
    body: Option<Body>,
    /// The list of the day, which scrolls apart from the other one.
    day: Option<Body>,
    hover: Option<Frame>,
    ring: Option<Frame>,
    focus: Option<Frame>,
    caret: Option<Caret>,
    wave: Option<(Rect, Color, Wave)>,
    marquee: Option<(Rect, String, Marquee)>,
    verse: Option<(Rect, String, Verse)>,
    sprites: HashMap<String, Live>,
    /// On their way out: from where to take them, and when.
    gone: Vec<(ContainerVisual, Visual, Instant)>,
    /// Follows the pointer, so it is not told where to be.
    held: Option<String>,
    landing: Option<Frame>,
    pub out: Out,
}

/// Live window pictures are drawn above our visuals, so a gliding ring would pass behind them.
fn ring_spring(follow: Option<Spring>, has_thumbs: bool) -> Option<Spring> {
    follow.filter(|_| !has_thumbs)
}

impl Page {
    fn new(cx: &Cx, glass: &Glass) -> Result<Page> {
        let c = &cx.gfx.compositor;
        let (root, above) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let chrome = cx.gfx.layer()?;
        root.Children()?.InsertAtTop(&chrome.visual)?;
        glass.content.Children()?.InsertAtTop(&root)?;
        glass.above.Children()?.InsertAtTop(&above)?;
        Ok(Page {
            controls: Controls::default(),
            roller: Roller::default(),
            root,
            above,
            chrome,
            size: Rect::default(),
            body: None,
            day: None,
            hover: None,
            ring: None,
            focus: None,
            caret: None,
            wave: None,
            marquee: None,
            verse: None,
            sprites: HashMap::new(),
            gone: vec![],
            held: None,
            landing: None,
            out: Out::default(),
        })
    }

    fn drop_part(&self, v: &impl Interface) {
        if let Ok(v) = v.cast::<Visual>() {
            let _ = self.root.Children().and_then(|c| c.Remove(&v));
        }
    }

    /// The scrolled part a place is in.
    fn part(&self, p: Place) -> Option<&Body> {
        match p {
            Place::Chrome(_) => None,
            Place::Body(_) => self.body.as_ref(),
            Place::Day(_) => self.day.as_ref(),
        }
    }
    /// Put a scrolled part where the chrome has left room for it. It stays where it was scrolled to,
    /// unless it shows something else now.
    fn lay(&mut self, cx: &Cx, w: &What, was: Option<Body>, room: Option<(Rect, f32)>, day: Option<Date>, swap: bool) -> Result<Option<Body>> {
        let Some((area, total)) = room else {
            match was {
                Some(b) if swap => self.retire(cx, b)?,
                Some(b) => self.drop_part(&b.clip),
                None => {}
            }
            return Ok(None);
        };
        let mut previous = None;
        let mut b = match was {
            Some(b) if !swap && b.area == area && b.total == total && b.day == day => b,
            was => {
                let mut b = Body::new(cx, &self.root, area, total, day)?;
                if swap {
                    b.scroll = 0.0;
                    fade(&b.clip, Some(0.0), 1.0, cx.motion.content_in(), Duration::ZERO)?;
                    if let Some(old) = was {
                        self.retire(cx, old)?;
                    }
                } else if let Some(old) = was {
                    self.drop_part(&old.clip);
                    b.scroll = if old.day == day { old.scroll.clamp(0.0, b.limit()) } else { 0.0 };
                    glide(&b.scroller, 0.0, -(b.scroll * cx.scale).round(), None)?;
                    if has_controls(w) {
                        previous = Some(old);
                    }
                }
                // It must be in its place before it is seen for the first time.
                b.mark(cx.scale, None)?;
                b
            }
        };
        b.paint(cx, w, true)?;
        if let Some(mut old) = previous {
            b.controls.inherit(cx, &b.sprites_host, &mut old.controls, &old.sprites_host)?;
        }
        b.middle(cx, w)?;
        Ok(Some(b))
    }

    /// The list that was there fades out under the new one, then goes.
    fn retire(&mut self, cx: &Cx, old: Body) -> Result<()> {
        let out = cx.motion.content_out();
        fade(&old.clip, None, 0.0, out, Duration::ZERO)?;
        self.gone.push((self.root.clone(), old.clip.cast()?, Instant::now() + out));
        Ok(())
    }

    /// `at`: the glass' target in units of the interface. `swap`: another list under the same
    /// chrome, so the list cross-fades and starts at its top, however alike the two lists are.
    fn paint(&mut self, cx: &Cx, glass: &Glass, w: &What, at: Rect, swap: bool) -> Result<()> {
        let k = cx.scale;
        let p = px(at, k);
        if (p.w, p.h) != (self.size.w, self.size.h) {
            self.size = p;
            glass.pin(&self.root, p.w, p.h)?;
            glass.pin(&self.above, p.w, p.h)?;
            // These are as large as the page.
            for f in [self.hover.take(), self.ring.take(), self.focus.take()].into_iter().flatten() {
                self.drop_part(&f.visual);
            }
        }
        // An island a little different: the new picture is there before the old one goes, so what is in both does not move.
        let soft = swap && matches!(w, What::Island(_)) && !cx.motion.content_in().is_zero();
        if soft {
            let new = cx.gfx.layer()?;
            self.root.Children()?.InsertAbove(&new.visual, &self.chrome.visual)?;
            let old = std::mem::replace(&mut self.chrome, new);
            fade(&self.chrome.visual, Some(0.0), 1.0, cx.motion.content_in(), Duration::ZERO)?;
            self.part_out(cx, old.visual.cast()?, true)?;
        }
        let mut out = Out::default();
        self.chrome.paint(at.w, at.h, k, |p| {
            let mut ui = Ui::new(p, cx.st, cx.ctx);
            ui.animate_controls = matches!(w, What::Island(smooth_core::config::Island::Pill) | What::DesktopRail | What::DesktopRailPill(_)) && controls::enabled(cx);
            views::draw(&mut ui, w);
            out = ui.done();
        })?;
        self.out = out;
        self.controls.sync(cx, &self.root, &self.out.controls, 0.0, at.h)?;
        self.roller.sync(cx, &self.root, self.out.readout.as_ref())?;
        self.parts(cx, soft)?;
        self.sprites(cx)?;
        let (body, day) = (self.body.take(), self.day.take());
        self.body = self.lay(cx, w, body, self.out.body, None, swap)?;
        self.day = self.lay(cx, w, day, self.out.day, Some(cx.st.day), false)?;
        if swap {
            // Places have new numbers: no frame may stay on the place it had.
            self.hover(cx, None)?;
            self.focus(cx, w, None)?;
        }
        Ok(())
    }

    /// Take a part away. `soft`: while another one comes in its place.
    fn part_out(&mut self, cx: &Cx, v: Visual, soft: bool) -> Result<()> {
        if !soft {
            self.drop_part(&v);
            return Ok(());
        }
        let time = cx.motion.content_in();
        fade(&v, None, 0.0, time, time.mul_f32(0.5))?;
        self.gone.push((self.root.clone(), v, Instant::now() + time.mul_f32(1.5)));
        Ok(())
    }

    fn parts(&mut self, cx: &Cx, soft: bool) -> Result<()> {
        let (k, pal, kids) = (cx.scale, &cx.st.pal, self.root.Children()?);
        let area = (self.size.w, self.size.h);
        match self.out.ring {
            Some((r, q)) => {
                if self.ring.is_none() {
                    let f = Frame::new(cx.gfx, area, (2.0 * k).round(), pal.accent)?;
                    kids.InsertAtTop(&f.visual)?;
                    self.ring = Some(f);
                }
                let spring = ring_spring(cx.motion.follow(), !self.out.thumbs.is_empty());
                self.ring.as_ref().unwrap().go(px(r, k), q * k, spring, Duration::ZERO)?;
            }
            None => {
                if let Some(f) = self.ring.take() {
                    self.drop_part(&f.visual);
                }
            }
        }
        match self.out.wave {
            Some((r, c)) => {
                let r = px(r, k);
                match &mut self.wave {
                    Some((at, col, w)) if *at == r => {
                        if *col != c {
                            *col = c;
                            w.color(cx.gfx, c)?;
                        }
                    }
                    _ => {
                        if let Some(w) = self.wave.take() {
                            self.part_out(cx, w.2.visual.cast()?, soft)?;
                        }
                        let w = Wave::new(cx.gfx, r, c)?;
                        if soft {
                            fade(&w.visual, Some(0.0), 1.0, cx.motion.content_in(), Duration::ZERO)?;
                        }
                        kids.InsertAtTop(&w.visual)?;
                        self.wave = Some((r, c, w));
                    }
                }
            }
            None => {
                if let Some(w) = self.wave.take() {
                    self.part_out(cx, w.2.visual.cast()?, soft)?;
                }
            }
        }
        match self.out.marquee.clone() {
            Some((r, t, s)) => {
                let r = px(r, k);
                if self.marquee.as_ref().is_none_or(|m| m.0 != r || m.1 != t) {
                    if let Some(m) = self.marquee.take() {
                        self.part_out(cx, m.2.visual.cast()?, soft)?;
                    }
                    let m = Marquee::new(cx.gfx, r, k, &t, s, cx.st.rtl && reads_rtl(&t))?;
                    if soft {
                        fade(&m.visual, Some(0.0), 1.0, cx.motion.content_in(), Duration::ZERO)?;
                    }
                    kids.InsertAtTop(&m.visual)?;
                    self.marquee = Some((r, t, m));
                }
            }
            None => {
                if let Some(m) = self.marquee.take() {
                    self.part_out(cx, m.2.visual.cast()?, soft)?;
                }
            }
        }
        match self.out.verse.clone() {
            Some((r, t, s)) => {
                let r = px(r, k);
                if self.verse.as_ref().is_none_or(|v| v.0 != r) {
                    if let Some(v) = self.verse.take() {
                        self.part_out(cx, v.2.visual.cast()?, soft)?;
                    }
                    let v = Verse::new(cx.gfx, r)?;
                    if soft {
                        fade(&v.visual, Some(0.0), 1.0, cx.motion.content_in(), Duration::ZERO)?;
                    }
                    kids.InsertAtTop(&v.visual)?;
                    self.verse = Some((r, String::new(), v));
                }
                // Another theme writes the same words anew.
                let now = format!("{t}\n{:?}", s.color);
                if let Some(v) = self.verse.as_mut().filter(|v| v.1 != now) {
                    let (on, time) = cx.motion.verse();
                    v.2.show(cx.gfx, k, &t, s, cx.st.rtl, on, time)?;
                    v.1 = now;
                }
            }
            None => {
                if let Some(v) = self.verse.take() {
                    self.part_out(cx, v.2.visual.cast()?, soft)?;
                }
            }
        }
        match self.out.caret {
            Some(r) => {
                if self.caret.is_none() {
                    let c = Caret::new(cx.gfx, pal.accent)?;
                    kids.InsertAtTop(&c.visual)?;
                    self.caret = Some(c);
                }
                self.caret.as_ref().unwrap().place(px(r, k))?;
            }
            None => {
                if let Some(c) = self.caret.take() {
                    self.drop_part(&c.visual);
                }
            }
        }
        Ok(())
    }

    /// Match the sprites on screen with the ones the view declared: move, change, add, remove.
    fn sprites(&mut self, cx: &Cx) -> Result<()> {
        let k = cx.scale;
        let kids = self.above.Children()?;
        let edge = cx.st.cfg.bar.edge;
        let (long, deep) = edge.turn((self.size.w, self.size.h));
        let list = std::mem::take(&mut self.out.sprites);
        let first = self.sprites.is_empty();
        let mut old = std::mem::take(&mut self.sprites);
        for s in &list {
            let r = px(s.r, k);
            let was = old.remove(&s.key);
            let fresh = was.is_none();
            let mut live = was.unwrap_or(Live { sprite: s.clone(), pic: None, dot: None, badge: None, light: None });
            let q = r.h / 2.0;
            match &s.draw {
                Drawn::Dot(col) => {
                    if live.dot.is_none() {
                        let f = Frame::new(cx.gfx, edge.turn((long * 4.0, deep * 2.0)), 0.0, *col)?;
                        if s.key == "active-desktop" {
                            kids.InsertAtTop(&f.visual)?;
                        } else {
                            kids.InsertAtBottom(&f.visual)?;
                        }
                        live.dot = Some(f);
                    }
                    let d = live.dot.as_ref().unwrap();
                    if live.sprite.draw != s.draw {
                        d.color(cx.gfx, *col)?;
                    }
                    if s.key == "active-desktop" {
                        d.go(r, q, cx.motion.feedback().filter(|_| controls::enabled(cx)), Duration::ZERO)?;
                    } else {
                        d.go(r, q, cx.motion.follow(), cx.motion.content_in())?;
                    }
                }
                _ => {
                    let changed = live.sprite.draw != s.draw || live.sprite.r.w != s.r.w || live.sprite.r.h != s.r.h;
                    if live.pic.is_none() {
                        let (holder, l) = (cx.gfx.compositor.CreateContainerVisual()?, cx.gfx.layer()?);
                        holder.Children()?.InsertAtTop(&l.visual)?;
                        kids.InsertAtTop(&holder)?;
                        live.pic = Some((holder, l));
                    }
                    let (holder, l) = live.pic.as_ref().unwrap();
                    if fresh || changed || l.stale() {
                        // Twice the pixels where the picture may grow.
                        let more = if s.magnify || s.key == views::bar::START { 2.0 } else { 1.0 };
                        l.paint(s.r.w, s.r.h, k * more, |p| {
                            let a = p.area();
                            draw_sprite(p, &cx.st.pal, &s.draw, a)
                        })?;
                        l.stretch()?;
                        l.visual.SetSize(Vector2 { X: r.w, Y: r.h })?;
                        holder.SetSize(Vector2 { X: r.w, Y: r.h })?;
                    }
                    let pill_icon = matches!(s.draw, Drawn::Cover(_) | Drawn::CopyStatus(_));
                    let start = s.key == views::bar::START;
                    if fresh || changed {
                        let ground = if pill_icon || start || matches!(s.draw, Drawn::Orbit(_)) { (0.5, 0.5) } else { edge.anchor() };
                        l.visual.SetCenterPoint(Vector3 { X: r.w * ground.0, Y: r.h * ground.1, Z: 0.0 })?;
                    }
                    if let Drawn::Orbit(index) = s.draw {
                        if fresh {
                            smooth_compose::parts::orbit(&l.visual, Duration::from_millis(8200 + 1450 * u64::from(index)))?;
                        }
                    }
                    if let Drawn::Rail(_, _, _, factor) = s.draw {
                        if fresh || changed {
                            holder.SetCenterPoint(Vector3 { X: r.w * 0.5, Y: r.h * 0.5, Z: 0.0 })?;
                            scale(holder, None, factor, cx.motion.feedback().filter(|_| !fresh), Duration::ZERO)?;
                        }
                    }
                    if fresh && s.magnify {
                        let ground = edge.anchor();
                        holder.SetCenterPoint(Vector3 { X: r.w * ground.0, Y: r.h * ground.1, Z: 0.0 })?;
                        if cx.st.cfg.bar.magnify && !cx.motion.reduced {
                            let spread = controls::enabled(cx) && (edge.upright() || !cx.st.cfg.bar.titles);
                            cx.lens.attach(&holder.cast()?, 92.0 * k, cx.st.cfg.bar.grows(), edge.upright(), spread)?;
                        }
                    }
                    if self.held.as_deref() != Some(&s.key) {
                        let spring = if self.held.is_some() && s.magnify && controls::enabled(cx) { cx.motion.dock_snap() } else { cx.motion.follow() };
                        glide(holder, r.x, r.y, spring.filter(|_| !fresh))?;
                    }
                    if pill_icon && (fresh || changed) {
                        let start = match s.draw {
                            Drawn::Cover(_) => 0.84,
                            Drawn::CopyStatus(true) => 0.65,
                            _ => 1.0,
                        };
                        if start < 1.0 {
                            fade(holder, Some(0.0), 1.0, cx.motion.popover(), Duration::ZERO)?;
                            scale(&l.visual, Some(start), 1.0, cx.motion.control(), Duration::ZERO)?;
                        }
                    } else if fresh && !first {
                        fade(holder, Some(0.0), 1.0, cx.motion.content_in(), Duration::ZERO)?;
                        if !start {
                            scale(&l.visual, Some(0.35), 1.0, cx.motion.bounce(), Duration::ZERO)?;
                        }
                    }
                    live.sync_light(cx, s, fresh || changed)?;
                }
            }
            live.wear(cx, s)?;
            live.sprite = s.clone();
            self.sprites.insert(s.key.clone(), live);
        }
        let out = cx.motion.popover();
        for (key, l) in old {
            let start = key == views::bar::START;
            let v: Visual = match (&l.pic, &l.dot) {
                (Some((holder, l)), _) => {
                    if !start {
                        zoom(&l.visual, None, 0.4, out)?;
                    }
                    holder.cast()?
                }
                (_, Some(d)) => d.visual.cast()?,
                _ => continue,
            };
            fade(&v, None, 0.0, out, Duration::ZERO)?;
            self.gone.push((self.above.clone(), v, Instant::now() + out));
        }
        self.out.sprites = list;
        // New ones came in on top.
        self.raise_held()?;
        self.mark_landing(cx)
    }
    fn raise_held(&self) -> Result<()> {
        if let Some((holder, _)) = self.held.as_ref().and_then(|k| self.sprites.get(k)?.pic.as_ref()) {
            let kids = self.above.Children()?;
            kids.Remove(holder)?;
            kids.InsertAtTop(holder)?;
        }
        Ok(())
    }
    /// The marker follows the real destination, including when other apps move aside.
    fn mark_landing(&mut self, cx: &Cx) -> Result<()> {
        let slot = self.held.as_ref().and_then(|key| self.sprites.get(key)).filter(|_| controls::enabled(cx));
        let Some(icon) = slot else {
            if let Some(marker) = self.landing.take() {
                let out = cx.motion.content_out();
                marker.hide(out)?;
                self.gone.push((self.root.clone(), marker.visual.cast()?, Instant::now() + out));
            }
            return Ok(());
        };
        let k = cx.scale;
        if self.landing.is_none() {
            let marker = Frame::new(cx.gfx, (self.size.w, self.size.h), 1.5 * k, cx.st.pal.accent.alpha(0.88))?;
            self.root.Children()?.InsertAtTop(&marker.visual)?;
            self.landing = Some(marker);
        }
        let r = px(icon.sprite.r.center(36.0, 36.0), k);
        self.landing.as_ref().unwrap().go(r, 10.0 * k, cx.motion.dock_snap(), cx.motion.content_in())
    }
    /// The holder tracks the pointer. Only the picture lifts away from the glass.
    pub fn carry(&mut self, cx: &Cx, key: &str, at: f32) -> Result<()> {
        let (edge, k) = (cx.st.cfg.bar.edge, cx.scale);
        if self.held.as_deref() != Some(key) {
            self.held = Some(key.into());
            self.raise_held()?;
            if let Some((_, l)) = self.sprites.get(key).and_then(|s| s.pic.as_ref()).filter(|_| controls::enabled(cx)) {
                let (x, y) = edge.inward(7.0 * k);
                glide(&l.visual, x, y, cx.motion.control())?;
                scale(&l.visual, None, 1.10, cx.motion.control(), Duration::ZERO)?;
                if let Ok(shadow) = cx.gfx.compositor.CreateDropShadow() {
                    let _ = shadow.SetMask(l.brush());
                    let _ = shadow.SetBlurRadius(11.0 * k);
                    let _ = shadow.SetOffset(Vector3 { X: -x * 0.65, Y: -y * 0.65, Z: 0.0 });
                    let _ = shadow.SetOpacity(0.38);
                    let _ = l.visual.SetShadow(&shadow);
                }
            }
            self.mark_landing(cx)?;
        }
        if let Some((l, s)) = self.sprites.get(key).and_then(|l| Some((l.pic.as_ref()?, &l.sprite))) {
            let r = edge.slide(s.r, at - edge.turn((s.r.w, s.r.h)).0 / 2.0);
            glide(&l.0, (r.x * k).round(), (r.y * k).round(), None)?;
        }
        Ok(())
    }

    /// Both a mouse-up and a lost capture must put the picture back.
    pub fn release_app(&mut self, cx: &Cx) -> Result<()> {
        let held = self.held.take();
        self.mark_landing(cx)?;
        if let Some((_, l)) = held.and_then(|key| self.sprites.get(&key)?.pic.as_ref()) {
            let _ = l.visual.SetShadow(None::<&CompositionShadow>);
            let spring = cx.motion.dock_snap().filter(|_| controls::enabled(cx));
            glide(&l.visual, 0.0, 0.0, spring)?;
            scale(&l.visual, None, 1.0, spring, Duration::ZERO)?;
        }
        Ok(())
    }

    /// Let a picture feel what happened to it.
    pub fn poke(&self, cx: &Cx, key: &str, p: Poke) -> Result<()> {
        if key == views::bar::START {
            return self.start_light(|s| s.pressed = matches!(p, Poke::Down));
        }
        if let Some((_, l)) = self.sprites.get(key).and_then(|l| l.pic.as_ref()) {
            let up = |by: f32| cx.st.cfg.bar.edge.inward(by * cx.scale);
            let v: Visual = l.visual.cast()?;
            return match p {
                _ if cx.motion.reduced => Ok(()),
                Poke::Down => scale(&v, None, 0.9, cx.motion.feedback(), Duration::ZERO),
                Poke::Up => scale(&v, None, 1.0, cx.motion.bounce(), Duration::ZERO),
                Poke::Hop(_) if cx.motion.hop().is_zero() => scale(&v, None, 1.0, cx.motion.bounce(), Duration::ZERO),
                // A smaller hop takes less time.
                Poke::Hop(high) => play::hop(&v, up(high), cx.motion.hop().mul_f32((high / LEAP).sqrt().min(1.0))),
                Poke::Dip => play::dip(&v, up(-7.0), cx.motion.bounce()),
            };
        }
        let Some(b) = &self.body else { return Ok(()) };
        if let Some(light) = b.sprites.get(key).and_then(|l| l.light.as_ref()) {
            return light.change(|s| s.pressed = matches!(p, Poke::Down));
        }
        let Some((_, l)) = b.sprites.get(key).and_then(|l| l.pic.as_ref()) else { return Ok(()) };
        if cx.motion.reduced {
            return Ok(());
        }
        let v: Visual = l.visual.cast()?;
        match p {
            Poke::Down => {
                scale(&v, None, 0.88, cx.motion.feedback(), Duration::ZERO)?;
                go(&v, h!("Offset.Y"), None, 0.0, cx.motion.feedback(), Duration::ZERO)
            }
            Poke::Up => {
                let hovered = b.hovered_pic.as_deref() == Some(key);
                scale(&v, None, if hovered { 1.16 } else { 1.0 }, cx.motion.bounce(), Duration::ZERO)?;
                go(&v, h!("Offset.Y"), None, if hovered { -4.0 * cx.scale } else { 0.0 }, cx.motion.bounce(), Duration::ZERO)
            }
            Poke::Hop(_) if cx.motion.hop().is_zero() => scale(&v, None, 1.0, cx.motion.bounce(), Duration::ZERO),
            Poke::Hop(high) => play::hop(&v, (0.0, -high * cx.scale), cx.motion.hop().mul_f32((high / LEAP).sqrt().min(1.0))),
            Poke::Dip => Ok(()),
        }
    }
    /// The pictures come out one after another, starting at the pointer. `at` is where along the page that is.
    pub fn emerge(&self, cx: &Cx, at: f32, after: Duration) -> Result<()> {
        let edge = cx.st.cfg.bar.edge;
        let (x, y) = edge.inward(-30.0 * cx.scale);
        if let Some((holder, _)) = self.sprites.get(views::bar::START).and_then(|l| l.pic.as_ref()) {
            fade(holder, Some(0.0), 1.0, cx.motion.content_in(), after)?;
        }
        for l in self.sprites.values().filter(|l| l.sprite.magnify) {
            let Some((_, p)) = &l.pic else { continue };
            let far = (edge.turn(l.sprite.r.center_point()).0 - at).abs();
            let after = after + cx.motion.wave(far * 2.2);
            let on = cx.motion.emerge((1.0 - far / 400.0).max(0.0));
            let (offset, from) = if edge.upright() { (h!("Offset.X"), x) } else { (h!("Offset.Y"), y) };
            go(&p.visual, offset, on.map(|_| from), 0.0, on, after)?;
            scale(&p.visual, on.map(|_| 0.3), 1.0, on, after)?;
        }
        Ok(())
    }
    fn start_light(&self, edit: impl FnOnce(&mut start_light::State)) -> Result<()> {
        if let Some(light) = self.sprites.get(views::bar::START).and_then(|s| s.light.as_ref()) {
            light.change(edit)?;
        }
        Ok(())
    }

    pub fn start_open(&self, open: bool) -> Result<()> {
        self.start_light(|s| s.open = open)
    }

    /// A place gives way under the finger and lights up from there; `None` when it is let go.
    pub fn press(&mut self, cx: &Cx, p: Place, at: Option<(f32, f32)>) -> Result<()> {
        if self.spot(p).is_some_and(|s| s.pic.as_deref() == Some(views::bar::START) && s.glow.is_none()) {
            return Ok(());
        }
        match p {
            Place::Chrome(i) => self.controls.press(cx, i, at.is_some())?,
            Place::Body(i) => {
                if let Some(b) = &self.body {
                    b.controls.press(cx, i, at.is_some())?;
                }
            }
            Place::Day(_) => {}
        }
        let k = cx.scale;
        let frame = match p {
            Place::Chrome(_) => self.hover.as_ref(),
            _ => self.part(p).map(|b| &b.hover),
        };
        if let Some(f) = frame {
            let (by, on) = if at.is_some() { (2.0 * k, cx.motion.feedback()) } else { (0.0, cx.motion.bounce()) };
            f.squeeze(by, on)?;
        }
        let time = cx.motion.bloom();
        let Some(((x, y), (r, q))) = at.zip(self.spot(p).and_then(|s| Some((s.r, s.glow?)))).filter(|_| !time.is_zero()) else { return Ok(()) };
        let c = cx.st.pal.glow;
        let light = c.alpha((c.a * 3.2).min(0.5));
        // Above what is painted, below what moves.
        let (host, above, x, y): (_, Visual, _, _) = match self.part(p) {
            Some(b) => (b.scroller.clone(), b.hover.visual.cast()?, x - b.area.x, y - b.area.y + b.scroll),
            _ => (self.root.clone(), self.chrome.visual.cast()?, x, y),
        };
        let v = play::bloom(cx.gfx, px(r, k), q * k, (x * k, y * k), light, time)?;
        host.Children()?.InsertAbove(&v, &above)?;
        self.gone.push((host, v.cast()?, Instant::now() + time));
        Ok(())
    }

    pub fn drag_icon(&self, cx: &Cx, tile: &smooth_core::start::Tile) -> Result<DragIcon> {
        let layer = cx.gfx.layer()?;
        layer.paint(DRAG_SIZE, DRAG_SIZE, cx.scale, |p| views::start::drag_icon(&Ui::new(p, cx.st, cx.ctx), tile))?;
        layer.visual.SetOpacity(0.85)?;
        self.above.Children()?.InsertAtTop(&layer.visual)?;
        Ok(DragIcon { host: self.above.clone(), layer })
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        if let Some(w) = &self.wave {
            let _ = w.2.set(v, time);
        }
    }
    pub fn has_wave(&self) -> bool {
        self.wave.is_some()
    }

    /// What is at a point of the page. Later spots lie on top of earlier ones.
    pub fn hit(&self, x: f32, y: f32) -> Option<Place> {
        for (b, place) in [(&self.body, Place::Body as fn(usize) -> Place), (&self.day, Place::Day)] {
            if let Some(b) = b.as_ref().filter(|b| b.area.contains(x, y)) {
                let (bx, by) = (x - b.area.x, y - b.area.y + b.scroll);
                return b.out.spots.iter().rposition(|s| s.r.contains(bx, by)).map(place);
            }
        }
        self.out.spots.iter().rposition(|s| s.r.contains(x, y)).map(Place::Chrome)
    }
    /// Grid position including the gutters, in the same coordinates as the painted cells.
    pub fn pin_cell(&self, x: f32, y: f32) -> Option<Zone> {
        let b = self.body.as_ref().filter(|b| b.area.contains(x, y))?;
        let (x, y) = (x - b.area.x, y - b.area.y + b.scroll);
        let (i, r) = b.out.pin_cells.iter().enumerate().find(|(_, r)| r.contains(x, y))?;
        let along = (x - r.x) / r.w;
        Some(Zone::at(i, if b.rtl { 1.0 - along } else { along }, (y - r.y) / r.h))
    }
    pub fn spot(&self, p: Place) -> Option<&Spot> {
        match p {
            Place::Chrome(i) => self.out.spots.get(i),
            Place::Body(i) | Place::Day(i) => self.part(p)?.out.spots.get(i),
        }
    }
    /// Where a spot is on the page, scrolling included.
    pub fn place(&self, p: Place) -> Option<Rect> {
        let r = self.spot(p)?.r;
        Some(self.part(p).map_or(r, |b| r.offset(b.area.x, b.area.y - b.scroll)))
    }
    /// Whether a place can be seen, or has been scrolled away. `r` is where it is on the page.
    pub fn in_view(&self, p: Place, r: Rect) -> bool {
        self.part(p).is_none_or(|b| r.bottom() > b.area.y + 2.0 && r.y < b.area.bottom() - 2.0)
    }
    /// All places in reading order: what is above a scrolled part, the part itself, the rest.
    pub fn order(&self) -> Vec<Place> {
        let mut chrome: Vec<usize> = (0..self.out.spots.len()).collect();
        let mut all = vec![];
        for (b, place) in [(&self.body, Place::Body as fn(usize) -> Place), (&self.day, Place::Day)] {
            let Some(b) = b else { continue };
            let (top, bottom) = chrome.into_iter().partition(|i| self.out.spots[*i].r.y < b.area.y);
            chrome = bottom;
            all.extend(Vec::into_iter(top).map(Place::Chrome).chain((0..b.out.spots.len()).map(place)));
        }
        all.extend(chrome.into_iter().map(Place::Chrome));
        all
    }
    /// The place of a field's text on the page and the size of its letters.
    pub fn edit(&self, f: Field) -> Option<(Rect, f32)> {
        let find = |o: &Out| o.edits.iter().find(|e| e.0 == f).map(|e| (e.1, e.2));
        find(&self.out).or_else(|| {
            let b = self.body.as_ref()?;
            find(&b.out).map(|(r, s)| (r.offset(b.area.x, b.area.y - b.scroll), s))
        })
    }
    /// The caret on the page, for input methods.
    pub fn caret(&self) -> Option<Rect> {
        self.out.caret.or_else(|| {
            let b = self.body.as_ref()?;
            b.out.caret.map(|r| r.offset(b.area.x, b.area.y - b.scroll))
        })
    }

    /// One short glint over the selected miniature. Its host clips it to the
    /// preview, and tick removes it even when the card immediately scrolls away.
    pub fn confirm_theme(&mut self, cx: &Cx, preset: smooth_core::themes::ThemePreset) -> Result<()> {
        if !controls::enabled(cx) {
            return Ok(());
        }
        let Some(live) = self.body.as_ref().and_then(|b| b.sprites.get(&format!("theme-{preset:?}"))) else {
            return Ok(());
        };
        let Some((holder, _)) = &live.pic else {
            return Ok(());
        };
        let size = holder.Size()?;
        let c = &cx.gfx.compositor;
        let clip = c.CreateContainerVisual()?;
        clip.SetSize(size)?;
        clip.SetClip(&c.CreateInsetClip()?)?;
        let light = cx.gfx.layer()?;
        light.paint(40., 42., cx.scale, |p| p.radial_glow(20., 21., 20., 21., Color::WHITE.alpha(0.48)))?;
        let time = cx.motion.theme();
        let sweep = c.CreateScalarKeyFrameAnimation()?;
        sweep.InsertKeyFrame(0., -40. * cx.scale)?;
        sweep.InsertKeyFrame(1., size.X)?;
        sweep.SetDuration(smooth_compose::glass::span(time))?;
        light.visual.StartAnimation(h!("Offset.X"), &sweep)?;
        clip.Children()?.InsertAtTop(&light.visual)?;
        holder.Children()?.InsertAtTop(&clip)?;
        self.gone.push((holder.clone(), clip.cast()?, Instant::now() + time));
        Ok(())
    }

    pub fn hover(&mut self, cx: &Cx, p: Option<Place>) -> Result<()> {
        let over_start = p.and_then(|place| self.spot(place)?.pic.as_deref()) == Some(views::bar::START);
        self.start_light(|s| s.hovered = over_start)?;
        let k = cx.scale;
        let glow = p.and_then(|p| self.spot(p).and_then(|s| Some((p, s.r, s.glow?))));
        let body_pic = match p {
            Some(Place::Body(_)) => self.spot(p.unwrap()).and_then(|s| s.pic.clone()),
            _ => None,
        };
        let (time, spring) = (cx.motion.content_in().mul_f32(0.6), cx.motion.feedback());
        // Within a list the highlight slides, across the page it does not.
        let near = |f: &Frame, r: Rect| spring.filter(|_| f.seen().is_some_and(|a| hover_neighbors(a, r)));
        // In an icon grid, let the highlight glide smoothly even diagonally.
        let near_grid = |f: &Frame, r: Rect| {
            cx.motion.follow().filter(|_| f.seen().is_some_and(|a| (a.w - r.w).abs() <= 1.0 && (a.h - r.h).abs() <= 1.0 && (a.cx() - r.cx()).hypot(a.cy() - r.cy()) < r.w.max(r.h) * 4.5))
        };
        match glow {
            Some((Place::Chrome(_), r, q)) => {
                if self.hover.is_none() {
                    let f = hover(cx, (self.size.w, self.size.h))?;
                    self.root.Children()?.InsertAbove(&f.visual, &self.chrome.visual)?;
                    self.hover = Some(f);
                }
                let f = self.hover.as_ref().unwrap();
                let r = px(r, k);
                f.go(r, q * k, near(f, r), time)?;
            }
            Some((p, r, q)) => {
                if let Some(b) = self.part(p) {
                    let r = px(r, k);
                    let glide = if matches!(p, Place::Body(_)) && body_pic.is_some() { near_grid(&b.hover, r) } else { near(&b.hover, r) };
                    b.hover.go(r, q * k, glide, time)?;
                }
            }
            None => {}
        }
        let on = glow.map(|g| g.0);
        // Over nothing it may only be on its way to the next one.
        let wait = if on.is_some() { Duration::ZERO } else { time.mul_f32(0.5) };
        if let Some(f) = self.hover.as_ref().filter(|_| !matches!(on, Some(Place::Chrome(_)))) {
            f.hide_after(time, wait)?;
        }
        if let Some(b) = &mut self.body {
            if !matches!(on, Some(Place::Body(_))) {
                b.hover.hide_after(time, wait)?;
            }
            b.hover_pic(cx, body_pic.as_deref())?;
        }
        if let Some(b) = self.day.as_ref().filter(|_| !matches!(on, Some(Place::Day(_)))) {
            b.hover.hide_after(time, wait)?;
        }
        Ok(())
    }

    /// The frame that shows where the keyboard is.
    pub fn focus(&mut self, cx: &Cx, w: &What, p: Option<Place>) -> Result<()> {
        if let Some(f) = &self.focus {
            f.hide(Duration::ZERO)?;
        }
        for f in [&self.body, &self.day].into_iter().flatten().filter_map(|b| b.focus.as_ref()) {
            f.hide(Duration::ZERO)?;
        }
        let Some((p, r, q)) = p.and_then(|p| self.spot(p).map(|s| (p, s.r, s.glow.unwrap_or(10.0)))) else { return Ok(()) };
        let k = cx.scale;
        let make = |w: f32, h: f32| Frame::new(cx.gfx, (w, h), (2.0 * k).round(), cx.st.pal.text);
        match p {
            Place::Chrome(_) => {
                if self.focus.is_none() {
                    let f = make(self.size.w, self.size.h)?;
                    self.root.Children()?.InsertAtTop(&f.visual)?;
                    self.focus = Some(f);
                }
                self.focus.as_ref().unwrap().go(px(r, k), q * k, None, Duration::ZERO)
            }
            Place::Body(_) | Place::Day(_) => {
                let Some(b) = (if matches!(p, Place::Day(_)) { &mut self.day } else { &mut self.body }) else { return Ok(()) };
                if b.focus.is_none() {
                    let f = make(b.area.w * k, b.total * k)?;
                    b.scroller.Children()?.InsertAtTop(&f.visual)?;
                    b.focus = Some(f);
                }
                b.focus.as_ref().unwrap().go(px(r, k), q * k, None, Duration::ZERO)?;
                b.show(cx, w, r)
            }
        }
    }

    /// Bring what is selected in the scrolled part into view.
    pub fn reveal(&mut self, cx: &Cx, w: &What) -> Result<()> {
        match self.body.as_mut().and_then(|b| Some((b.out.ring?.0, b))) {
            Some((r, b)) => b.show(cx, w, r),
            None => Ok(()),
        }
    }
    /// Scroll to a height in the list. Returns the first app from there on.
    pub fn jump(&mut self, cx: &Cx, w: &What, y: f32) -> Result<Option<Place>> {
        let Some(b) = &mut self.body else { return Ok(None) };
        b.go(cx, w, y, cx.motion.follow().map(|s| Spring::new(s.omega, 1.0)))?;
        Ok(b.out.spots.iter().position(|s| s.r.y >= y && matches!(s.act, Act::Launch(_) | Act::AppFolder(_))).map(Place::Body))
    }
    /// Bring row `i` of the list of the day into view.
    pub fn reveal_event(&mut self, cx: &Cx, w: &What, i: usize) -> Result<()> {
        match &mut self.day {
            Some(b) => b.show(cx, w, views::day_row(b.area.w, i)),
            None => Ok(()),
        }
    }
    /// Returns whether there was anything to scroll. The list of the day scrolls when the pointer is on it,
    /// the other one from anywhere on the page.
    pub fn scroll(&mut self, cx: &Cx, w: &What, at: Option<(f32, f32)>, turn: crate::win::Wheel) -> Result<bool> {
        // A touchpad brings its own momentum. With a spring on top the list would trail behind the fingers.
        let spring = cx.motion.follow().filter(|_| !turn.fine).map(|s| Spring::new(s.omega, 1.0));
        match self.list(at) {
            Some(b) => b.go(cx, w, b.scroll + turn.distance(crate::win::wheel_lines(), b.area.h), spring).map(|_| true),
            None => Ok(false),
        }
    }
    fn list(&mut self, at: Option<(f32, f32)>) -> Option<&mut Body> {
        let day = self.day.as_mut().filter(|b| b.limit() > 0.0 && at.is_some_and(|(x, y)| b.area.contains(x, y)));
        day.or(self.body.as_mut()).filter(|b| b.limit() > 0.0)
    }
    /// The same with a finger that came down at `at`.
    pub fn finger(&mut self, cx: &Cx, w: &What, at: Option<(f32, f32)>, does: Pull) -> Result<bool> {
        match (self.list(at), does) {
            (None, _) => Ok(false),
            (Some(b), Pull::Stop) => b.stop(cx, w),
            (Some(b), Pull::By(d)) => b.go(cx, w, b.scroll + d, None).map(|_| true),
            (Some(b), Pull::Push(speed)) => b.push(cx, w, speed).map(|_| true),
        }
    }
    /// The edge a list is dragged by, if that is where the point is: how far down the mark it is held.
    pub fn edge(&self, x: f32, y: f32) -> Option<f32> {
        let b = self.body.as_ref().filter(|b| b.limit() > 0.0)?;
        let ((top, h), down) = (b.marked(), y - b.area.y);
        let on = rect(if b.rtl { b.area.x } else { b.area.right() - GRIP }, b.area.y, GRIP, b.area.h).contains(x, y);
        on.then(|| if (top..=top + h).contains(&down) { down - top } else { h / 2.0 })
    }
    /// The pointer has come to that edge, or left it.
    pub fn hold(&mut self, cx: &Cx, on: bool) -> Result<()> {
        let Some(b) = &mut self.body else { return Ok(()) };
        b.held = on;
        b.mark(cx.scale, None)?;
        fade(&b.thumb, None, on as u8 as f32, cx.motion.content_in(), Duration::ZERO)
    }
    /// Scroll until the mark is at `top`.
    pub fn drag(&mut self, cx: &Cx, w: &What, top: f32) -> Result<()> {
        let Some(b) = &mut self.body else { return Ok(()) };
        let room = (b.area.h - b.marked().1).max(1.0);
        b.go(cx, w, (top - b.area.y) / room * b.limit(), None)
    }

    /// Let the glass start opening before revealing its contents.
    fn enter(&self, motion: Motion, (ax, ay): (f32, f32)) -> Result<()> {
        let into = motion.content_in();
        if !into.is_zero() {
            for v in [&self.root, &self.above] {
                fade(v, Some(0.0), 1.0, into, motion.content_out() / 2)?;
                v.SetCenterPoint(Vector3 { X: self.size.w * ax, Y: self.size.h * ay, Z: 0.0 })?;
                zoom(v, Some(0.95), 1.0, into * 3)?;
            }
        }
        Ok(())
    }
    fn leave(&self, time: Duration) -> Result<()> {
        fade(&self.root, None, 0.0, time, Duration::ZERO)?;
        fade(&self.above, None, 0.0, time, Duration::ZERO)
    }
    fn remove(&self, glass: &Glass) {
        let _ = glass.content.Children().and_then(|c| c.Remove(&self.root));
        let _ = glass.above.Children().and_then(|c| c.Remove(&self.above));
    }
    fn tick(&mut self, now: Instant) -> Option<Instant> {
        // Touching the compositor without need would wake this thread again, forever.
        self.gone.retain(|(host, v, t)| {
            if now >= *t {
                let _ = host.Children().and_then(|c| c.Remove(v));
            }
            now < *t
        });
        self.gone.iter().map(|g| g.2).min()
    }
}

pub struct Surface {
    pub what: What,
    key: views::Key,
    /// The list under the chrome changed since anyone asked: places have new numbers.
    pub swapped: bool,
    pub glass: Glass,
    pub page: Page,
    old: Vec<(Page, Instant)>,
    /// Where it is or is heading, in units of the interface.
    pub rect: Rect,
}

impl Surface {
    /// `anchor`: the point that stays while the glass grows.
    pub fn new(cx: &Cx, style: &GlassStyle, overlay: (f32, f32), what: &What, r: Rect, anchor: (f32, f32)) -> Result<Surface> {
        let glass = Glass::new(cx.gfx, overlay)?;
        if matches!(what, What::Menu(_) | What::StartFolder(_)) {
            glass.over()?;
        }
        glass.style(style, &cx.st.pal)?;
        glass.set_anchor(anchor.0, anchor.1)?;
        let mut s = Surface { what: what.clone(), key: views::key(cx.st, what, cx.ctx.monitor), swapped: false, page: Page::new(cx, &glass)?, glass, old: vec![], rect: r };
        s.glass.move_to(s.shape(cx, r), None)?;
        s.page.paint(cx, &s.glass, what, r, false)?;
        Ok(s)
    }
    fn shape(&self, cx: &Cx, r: Rect) -> Shape {
        Shape { rect: px(r, cx.scale), radius: views::radius(cx.st, &self.what, (r.w, r.h)) * cx.scale }
    }
    /// Find the icon on the current page, including its scroll offset and monitor scale.
    pub fn folder_icon(&self, id: u32, scale: f32) -> Option<Shape> {
        let body = self.page.body.as_ref()?;
        let index = body.out.spots.iter().position(|s| matches!(s.act, Act::StartTile(Tile::Folder(f)) if f == id))?;
        let at = Place::Body(index);
        let icon = views::start::tile_icon(self.page.place(at)?);
        self.page.in_view(at, icon).then(|| Shape { rect: px(icon.offset(self.rect.x, self.rect.y), scale), radius: views::start::FOLDER_RADIUS * scale })
    }
    pub fn unfold(&self, cx: &Cx, icon: Option<Shape>) -> Result<()> {
        if self.glass.leaving() {
            // Reverse both fades and the shape spring without jumping back to the icon.
            for v in [&self.page.root, &self.page.above] {
                fade(v, None, 1.0, cx.motion.content_in(), Duration::ZERO)?;
            }
        } else {
            if let Some(from) = icon.filter(|_| !cx.motion.reduced) {
                self.glass.move_to(from, None)?;
            }
            self.page.enter(cx.motion, self.glass.anchor())?;
        }
        self.glass.move_to(self.shape(cx, self.rect), cx.motion.panel())?;
        self.glass.fade_in(cx.motion.content_in())
    }
    pub fn fold(&self, motion: Motion, icon: Option<Shape>) -> Result<()> {
        let out = motion.content_out();
        // When Start itself is going away, the icon is no longer there.
        let Some(to) = icon else { return self.glass.fade_out(out) };
        self.page.leave(out)?;
        self.glass.move_to(to, motion.retreat())?;
        self.glass.fade_out(self.glass.left(Instant::now()))
    }
    /// Show `what` at `r`. Paints only when `dirty` touches what is shown.
    pub fn update(&mut self, cx: &Cx, what: &What, r: Rect, dirty: u32, spring: Option<Spring>) -> Result<()> {
        let key = views::key(cx.st, what, cx.ctx.monitor);
        let mut change = views::change(&self.key, &key);
        let other = self.what != *what;
        // The words of a bubble that stays where it is simply change.
        let stays = matches!(what, What::Tip(_)) && (self.rect.cx() - r.cx()).abs() < 1.0 && self.rect.y == r.y;
        if change == views::Change::InPlace && other && !stays && !views::flows(&self.what, what) {
            change = views::Change::Page;
        }
        let direction = match (&self.what, what) {
            (What::Settings(from), What::Settings(to)) if from != to => {
                if (*to as usize) > (*from as usize) {
                    1.0
                } else {
                    -1.0
                }
            }
            _ => 0.0,
        };
        self.what = what.clone();
        let sized = (px(r, cx.scale).w, px(r, cx.scale).h) != (self.page.size.w, self.page.size.h);
        if change == views::Change::Content {
            // The chrome is painted again where it stands; only the list cross-fades.
            self.key = key;
            self.swapped = true;
            self.page.paint(cx, &self.glass, what, r, true)?;
            if direction != 0.0 && controls::enabled(cx) {
                if let Some(body) = &self.page.body {
                    // Slide the contents inside the clip, keeping the scrollbar and nav fixed.
                    go(&body.scroller, h!("Offset.Y"), Some(14.0 * direction * cx.scale), -(body.scroll * cx.scale).round(), cx.motion.follow(), Duration::ZERO)?;
                }
            }
        } else if change == views::Change::Page {
            self.key = key;
            let ring = self.page.ring.as_ref().and_then(|f| f.at());
            let mut next = Page::new(cx, &self.glass)?;
            let mut fill = || -> Result<()> {
                // The selection frame crosses over from the old page.
                if let Some(at) = ring {
                    let f = Frame::new(cx.gfx, (px(r, cx.scale).w, px(r, cx.scale).h), (2.0 * cx.scale).round(), cx.st.pal.accent)?;
                    f.go(at, 12.0 * cx.scale, None, Duration::ZERO)?;
                    next.root.Children()?.InsertAtTop(&f.visual)?;
                    next.size = px(r, cx.scale);
                    self.glass.pin(&next.root, next.size.w, next.size.h)?;
                    self.glass.pin(&next.above, next.size.w, next.size.h)?;
                    next.ring = Some(f);
                }
                next.paint(cx, &self.glass, what, r, false)
            };
            // Half a page must not stay behind.
            fill().inspect_err(|_| next.remove(&self.glass))?;
            let out = cx.motion.content_out();
            // The pages change places even if they do not move: one of them would stay for good.
            let entered = next.enter(cx.motion, self.glass.anchor());
            if matches!(what, What::Island(smooth_core::config::Island::Pill))
                && controls::enabled(cx)
                && cx.st.pill(cx.ctx.monitor) == crate::state::Pill::Toast
                && cx.st.toast.as_ref().is_some_and(|t| matches!(t.to, crate::state::To::Timer(_)))
            {
                // A single settling pulse for the timer alert, with no repeating work.
                let _ = scale(&next.root, Some(0.94), 1.0, cx.motion.panel(), Duration::ZERO);
            }
            let was = std::mem::replace(&mut self.page, next);
            let left = was.leave(out);
            self.old.push((was, Instant::now() + out));
            entered.and(left)?;
        } else if sized || other || dirty & views::topics(cx.st, what) != 0 {
            self.page.paint(cx, &self.glass, what, r, false)?;
        }
        self.rect = r;
        self.glass.move_to(self.shape(cx, r), spring)
    }
    /// Glass and painted content share the wallpaper's compositor easing and duration.
    pub fn redo(&mut self, cx: &Cx, style: &GlassStyle) -> Result<()> {
        let time = cx.motion.theme_transition();
        self.glass.transition(style, &cx.st.pal, time)?;
        // Rail icons retain their individual springs while the glass reshapes.
        // The next layout pass paints the new geometry and retargets each tab.
        if !time.is_zero() && matches!(self.what, What::DesktopRail | What::DesktopRailPill(_)) {
            return Ok(());
        }
        if time.is_zero() {
            for (p, _) in self.old.drain(..) {
                p.remove(&self.glass);
            }
        }
        let mut next = Page::new(cx, &self.glass)?;
        next.paint(cx, &self.glass, &self.what, self.rect, false).inspect_err(|_| next.remove(&self.glass))?;
        if let (Some(b), Some(old)) = (&mut next.body, &self.page.body) {
            b.resume(cx, &self.what, old.scroll).inspect_err(|_| next.remove(&self.glass))?;
        }
        if let (Some(b), Some(old)) = (&mut next.day, &self.page.day) {
            b.resume(cx, &self.what, old.scroll)?;
        }
        if let (Some(b), Some(old)) = (&mut next.body, &mut self.page.body) {
            if b.rtl == old.rtl && has_controls(&self.what) {
                if let Some(key) = old.hovered_pic.as_deref().filter(|key| b.sprites.contains_key(*key)) {
                    b.hover_pic(cx, Some(key))?;
                }
                b.controls.inherit(cx, &b.sprites_host, &mut old.controls, &old.sprites_host).inspect_err(|_| next.remove(&self.glass))?;
            }
        }
        let previous = std::mem::replace(&mut self.page, next);
        if time.is_zero() {
            previous.remove(&self.glass);
        } else {
            // Only the new page receives input. Let earlier interrupted fades finish.
            let result = previous.leave(time);
            self.old.push((previous, Instant::now() + time));
            result?;
            for visual in [&self.page.root, &self.page.above] {
                fade(visual, Some(0.0), 1.0, time, Duration::ZERO)?;
            }
        }
        Ok(())
    }
    /// A point of the overlay as a point of the page, if it is on this glass.
    pub fn local(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        self.rect.contains(x, y).then_some((x - self.rect.x, y - self.rect.y))
    }
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let glass = &self.glass;
        self.old.retain(|(p, t)| {
            if now >= *t {
                p.remove(glass);
            }
            now < *t
        });
        let a = self.glass.tick(now).ok().flatten();
        let b = self.page.tick(now);
        self.old.iter().map(|o| o.1).chain(a).chain(b).min()
    }
}

fn hover_neighbors(a: Rect, r: Rect) -> bool {
    // Rounding both edges in px can give equal logical slots widths one pixel apart.
    let dx = (a.cx() - r.cx()).abs();
    let dy = (a.cy() - r.cy()).abs();
    (a.w - r.w).abs() <= 1.0 && dx.min(dy) < 1.0 && dx.hypot(dy) < r.w.max(r.h) * 1.6
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Face;
    use crate::ui::tests::{screen, state, Easel};
    use smooth_core::config::{Edge, Island, Marks};

    #[test]
    fn desktop_marker_follows_the_selected_radio_on_every_edge() -> Result<()> {
        use smooth_core::config::Desks;
        use smooth_platform::desks::Desk;
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let mut st = state();
        st.cfg.bar.desktops = Desks::Dots;
        st.desks.all = (0..3).map(|i| Desk { id: i.to_string(), name: String::new() }).collect();
        let w = What::Island(Island::Desktops);
        let ctx = screen(1080.0);
        for edge in Edge::ALL.iter().copied() {
            st.cfg.bar.edge = edge;
            st.rtl = matches!(edge, Edge::Right | Edge::Top);
            let glass = Glass::new(gfx, (1920.0, 1080.0))?;
            let cx = Cx { gfx, st: &st, motion: Motion::default(), ctx, scale: 1.25, lens: &lens };
            let mut page = Page::new(&cx, &glass)?;
            let mut marker = None;
            for n in [0, 2, 1] {
                st.desks.shown = n;
                let cx = Cx { gfx, st: &st, motion: Motion::default(), ctx, scale: 1.25, lens: &lens };
                let (width, height) = views::size(&st, &gfx.shared, ctx, &w);
                page.paint(&cx, &glass, &w, rect(0.0, 0.0, width, height), false)?;
                let dot = page.sprites["active-desktop"].dot.as_ref().unwrap();
                let spot = page.out.spots.iter().find(|s| matches!(s.act, Act::Desktop(i) if i == n)).unwrap();
                assert_eq!(spot.role, crate::ui::Role::Radio(true));
                let (dw, dh) = edge.turn((20.0, 7.0));
                assert_eq!(dot.at(), Some(px(spot.r.center(dw, dh), cx.scale)));
                assert_eq!(marker.get_or_insert_with(|| dot.visual.clone()), &dot.visual);
            }
        }
        Ok(())
    }

    #[test]
    fn sidebar_keeps_icon_visuals_across_layouts() -> Result<()> {
        use smooth_core::config::DesktopShelfStyle;
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let mut st = state();
        st.rail_preview = true;
        let ctx = screen(1080.0);
        let motion = Motion { transitioning: true, ..Motion::default() };
        let style = GlassStyle::new(gfx, smooth_compose::Backdrop::Solid, 1.0, (0.4, 0.5), (0., 1.))?;
        let cx = Cx { gfx, st: &st, motion, ctx, scale: 1., lens: &lens };
        let w = What::DesktopRail;
        let mut surface = Surface::new(&cx, &style, (ctx.w, ctx.h), &w, rect(0., 0., 160., 220.), (0., 0.))?;
        let icon = |page: &Page| page.sprites["rail-Apps"].pic.as_ref().unwrap().0.clone();
        let first = icon(&surface.page);
        for layout in [DesktopShelfStyle::BentoGrid, DesktopShelfStyle::EventHorizon, DesktopShelfStyle::HaloRings, DesktopShelfStyle::Docked] {
            st.cfg.desktop.shelf_style = layout;
            let cx = Cx { gfx, st: &st, motion, ctx, scale: 1., lens: &lens };
            let (width, height) = views::desktop::rail_size(&st);
            surface.redo(&cx, &style)?;
            surface.update(&cx, &w, rect(10., 40., width, height), u32::MAX, motion.panel())?;
            assert_eq!(icon(&surface.page), first);
            assert_eq!(surface.glass.target().rect.w, width);
        }
        Ok(())
    }

    #[test]
    fn theme_changes_keep_one_interactive_page_and_release_glints_and_old_pages() -> Result<()> {
        use smooth_core::themes::ThemePreset;
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let mut st = state();
        let ctx = screen(1080.0);
        let motion = Motion { transitioning: true, ..Motion::default() };
        let w = What::Widget(Island::Wallpaper);
        let style = GlassStyle::new(gfx, smooth_compose::Backdrop::Solid, 1.0, (0.4, 0.5), (0.0, 1.0))?;
        let cx = Cx { gfx, st: &st, motion, ctx, scale: 1.0, lens: &lens };
        let mut surface = Surface::new(&cx, &style, (ctx.w, ctx.h), &w, rect(0., 0., 480., 460.), (0.5, 0.5))?;
        for preset in [ThemePreset::LiquidDark, ThemePreset::FramelessAir, ThemePreset::BlackHole] {
            preset.apply(&mut st.cfg);
            st.colour(preset.spec().dark, preset.spec().accent_swatch);
            let cx = Cx { gfx, st: &st, motion, ctx, scale: 1.0, lens: &lens };
            let body = surface.page.body.as_ref().unwrap();
            let i = body.out.spots.iter().position(|s| matches!(s.act, Act::ApplyTheme(t) if t == preset)).unwrap();
            surface.page.hover(&cx, Some(Place::Body(i)))?;
            let next = GlassStyle::new(gfx, smooth_compose::Backdrop::Solid, 1.0, (0.8, 0.5), (0.0, 1.0))?.with_fill_alpha(Some(st.cfg.desktop.glass_fill));
            surface.redo(&cx, &next)?;
            let body = surface.page.body.as_ref().unwrap();
            assert_eq!(body.hovered_pic, body.out.spots[i].pic);
            assert_eq!(body.sprites.len(), ThemePreset::ALL.len());
        }
        assert_eq!(surface.old.len(), 3);
        let cx = Cx { gfx, st: &st, motion, ctx, scale: 1.0, lens: &lens };
        surface.page.confirm_theme(&cx, ThemePreset::BlackHole)?;
        assert_eq!(surface.page.gone.len(), 1);
        surface.tick(Instant::now() + Duration::from_secs(1));
        assert!(surface.old.is_empty() && surface.page.gone.is_empty());
        let cx = Cx { motion: Motion { reduced: true, ..motion }, ..cx };
        surface.redo(&cx, &style)?;
        surface.page.confirm_theme(&cx, ThemePreset::BlackHole)?;
        assert!(surface.old.is_empty() && surface.page.gone.is_empty());
        assert!(surface.page.body.as_ref().unwrap().sprites.is_empty());
        Ok(())
    }

    #[test]
    fn gallery_outlines_match_radio_targets_across_themes_and_layout_directions() -> Result<()> {
        use crate::state::WallTab;
        use smooth_core::themes::ThemePreset;
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let ctx = screen(1080.0);
        let mut st = state();
        let w = What::Widget(Island::Wallpaper);
        for rtl in [false, true] {
            st.rtl = rtl;
            let host = gfx.compositor.CreateContainerVisual()?;
            let cx = Cx { gfx, st: &st, motion: Motion::default(), ctx, scale: 1.25, lens: &lens };
            let mut body = Body::new(&cx, &host, rect(0.0, 0.0, 480.0, 380.0), 720.0, None)?;
            for tab in [WallTab::Themes, WallTab::Wallpapers, WallTab::Shelves] {
                st.wall_tab = tab;
                for (i, reduced) in [(0, false), (15, false), (ThemePreset::ALL.len() - 1, false), (6, true)] {
                    ThemePreset::ALL[i].apply(&mut st.cfg);
                    st.cfg.desktop.wall_kind = smooth_core::config::LivingWall::ALL[i % smooth_core::config::LivingWall::ALL.len()];
                    let cx = Cx { gfx, st: &st, motion: Motion { reduced, ..Motion::default() }, ctx, scale: 1.25, lens: &lens };
                    body.paint(&cx, &w, true)?;
                    let direct = easel.draw(&st, ctx, (480.0, 720.0), |ui| views::body(ui, &w));
                    let targets = |out: &Out| out.spots.iter().map(|s| (s.r, s.role)).collect::<Vec<_>>();
                    assert_eq!(targets(&body.out), targets(&direct));
                    if reduced {
                        assert!(body.out.controls.is_empty());
                        assert_eq!(body.sprites_host.Children()?.Count()?, 0);
                    } else {
                        let gallery = body.out.controls.iter().find(|c| matches!(c.face, Face::Gallery { .. })).unwrap();
                        let active = direct.spots.iter().find(|s| s.role == crate::ui::Role::Radio(true)).unwrap();
                        assert_eq!(gallery.fill, active.r);
                        assert!(gallery.bounds.contains(active.r.cx(), active.r.cy()));
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn start_light_survives_presses_reveal_and_style_changes_without_app_motion() -> Result<()> {
        use smooth_core::config::StartButton;
        use views::bar::START;
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let mut st = state();
        st.cfg.bar.magnify = true;
        st.tasks = vec![smooth_core::tasks::Task { id: "app".into(), pinned: true, windows: vec![1] }];
        let ctx = Ctx { apps: 8, ..screen(1080.0) };
        let w = What::Island(Island::Apps);
        let glass = Glass::new(gfx, (1920.0, 1080.0))?;
        let mut page = Page::new(&Cx { gfx, st: &st, motion: Motion::default(), ctx, scale: 1.25, lens: &lens }, &glass)?;
        for style in StartButton::LIVING.into_iter().chain([StartButton::Squares, StartButton::Smooth, StartButton::Picture]) {
            st.cfg.bar.start_button = style;
            let cx = Cx { gfx, st: &st, motion: Motion::default(), ctx, scale: 1.25, lens: &lens };
            let (width, height) = views::size(&st, &gfx.shared, ctx, &w);
            let r = rect(0.0, 0.0, width, height);
            page.paint(&cx, &glass, &w, r, false)?;
            let i = page.out.spots.iter().position(|s| s.pic.as_deref() == Some(START)).unwrap();
            assert!(matches!(page.out.spots[i].act, Act::Toggle(What::Start)));
            assert!(matches!(page.out.spots[i].alt, Act::Open(What::Menu(crate::state::Menu::System))));
            assert!(page.out.sprites.iter().any(|s| s.magnify && s.key != START));
            assert!(!page.sprites[START].sprite.magnify);
            page.hover(&cx, Some(Place::Chrome(i)))?;
            page.poke(&cx, START, Poke::Down)?;
            let state = |page: &Page| page.sprites[START].light.as_ref().map(|l| l.state.get());
            assert_eq!(state(&page).is_some(), style.is_living());
            if let Some(light) = state(&page) {
                assert!(light.pressed && light.hovered && light.selected);
            }
            page.poke(&cx, START, Poke::Up)?;
            page.start_open(true)?;
            page.hover(&cx, None)?;
            page.emerge(&cx, 0.0, Duration::ZERO)?;
            page.paint(&cx, &glass, &w, r, false)?;
            if let Some(light) = state(&page) {
                assert!(light.open && !light.pressed && !light.hovered);
            }
            page.start_open(false)?;
            let (holder, base) = page.sprites[START].pic.as_ref().unwrap();
            assert_eq!(base.visual.Children()?.Count()?, i32::from(style.is_living()));
            assert_eq!(base.visual.RotationAngleInDegrees()?, 0.0);
            assert_eq!((holder.Scale()?.X, base.visual.Scale()?.Y, base.visual.Offset()?.Y), (1.0, 1.0, 0.0));
            if style == StartButton::CoreRing {
                let reduced = Cx { motion: Motion { reduced: true, ..cx.motion }, ..cx };
                page.paint(&reduced, &glass, &w, r, false)?;
                assert!(state(&page).is_none());
                assert_eq!(page.sprites[START].pic.as_ref().unwrap().1.visual.Children()?.Count()?, 0);
                page.paint(&cx, &glass, &w, r, false)?;
                assert!(state(&page).unwrap().selected);
            }
        }
        Ok(())
    }

    #[test]
    fn start_gallery_previews_are_stationary_and_only_clicks_change_the_selection() -> Result<()> {
        use crate::ui::Role;
        use smooth_core::config::StartButton;
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let ctx = screen(1080.0);
        let mut st = state();
        let w = What::Settings(crate::state::Page::Search);
        for rtl in [false, true] {
            st.rtl = rtl;
            st.cfg.general.win_key = !rtl;
            st.cfg.bar.start_button = StartButton::LiquidDrop;
            let cx = Cx { gfx, st: &st, motion: Motion::default(), ctx, scale: 1.25, lens: &lens };
            let host = gfx.compositor.CreateContainerVisual()?;
            let mut body = Body::new(&cx, &host, rect(0.0, 0.0, if rtl { 400.0 } else { 840.0 }, 780.0), 2000.0, None)?;
            body.paint(&cx, &w, true)?;
            assert_eq!(body.sprites.len(), 11);
            assert_eq!(body.out.spots.iter().any(|s| s.label == smooth_core::i18n::tr("No button")), st.cfg.general.win_key);
            assert!(body.out.spots.iter().any(|s| matches!(&s.act, Act::ChooseIcon(id) if id == views::bar::START)));
            for style in StartButton::LIVING {
                let spot = body.out.spots.iter().find(|s| s.label == style.living_name()).unwrap();
                let key = spot.pic.clone().unwrap();
                assert_eq!(spot.role, Role::Radio(style == st.cfg.bar.start_button));
                let sprite = &body.sprites[&key].sprite;
                assert!(spot.r.contains(sprite.r.cx(), sprite.r.cy()));
                let Act::Set(set) = &spot.act else { panic!("missing selection action") };
                let mut config = st.cfg.clone();
                set(&mut config);
                assert_eq!(config.bar.start_button, style);
                body.hover_pic(&cx, Some(&key))?;
                let light = body.sprites[&key].light.as_ref().unwrap();
                assert!(light.state.get().hovered);
                let v = &body.sprites[&key].pic.as_ref().unwrap().1.visual;
                assert_eq!((v.Scale()?.X, v.Offset()?.Y), (1.0, 0.0));
                body.hover_pic(&cx, None)?;
                assert!(!body.sprites[&key].light.as_ref().unwrap().state.get().hovered);
            }
            assert_eq!(st.cfg.bar.start_button, StartButton::LiquidDrop);
            let reduced = Cx { motion: Motion { reduced: true, ..cx.motion }, ..cx };
            body.paint(&reduced, &w, true)?;
            assert!(body.sprites.is_empty());
            assert_eq!(body.out.spots.iter().filter(|s| StartButton::LIVING.iter().any(|b| b.living_name() == s.label)).count(), 11);
        }
        Ok(())
    }

    #[test]
    fn dock_compositor_preserves_targets_and_cleans_up_after_drag() -> Result<()> {
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let mut st = state();
        let ctx = Ctx { apps: 8, ..screen(1080.0) };
        let w = What::Island(Island::Apps);
        st.cfg.bar.magnify = true;
        st.cfg.bar.titles = false;
        st.cfg.bar.marks = Marks::Dots;
        st.tasks = (1..=3).map(|n| smooth_core::tasks::Task { id: format!("test-{n}"), pinned: true, windows: vec![n] }).collect();
        for edge in Edge::ALL.iter().copied() {
            for reduced in [false, true] {
                st.cfg.bar.edge = edge;
                st.active = 1;
                let motion = Motion { reduced, ..Motion::default() };
                let scale = if edge.upright() { 1.5 } else { 1.25 };
                let cx = Cx { gfx, st: &st, motion, ctx, scale, lens: &lens };
                let (width, height) = views::size(&st, &gfx.shared, ctx, &w);
                let r = rect(0.0, 0.0, width, height);
                let glass = Glass::new(gfx, (1920.0, 1080.0))?;
                let mut page = Page::new(&cx, &glass)?;
                page.paint(&cx, &glass, &w, r, false)?;
                let hit = |p: &Page| p.out.spots.iter().map(|s| (s.drag.clone(), s.r)).collect::<Vec<_>>();
                let before = hit(&page);
                let key = before.iter().find_map(|b| b.0.as_deref()).unwrap();
                let first = edge.turn(page.sprites[key].sprite.r.center_point()).0;
                lens.follow(first * scale, scale, motion.lens_recovery())?;
                lens.strength(1.0, motion.popover())?;
                lens.follow((first + 32.0) * scale, scale, motion.lens_recovery())?;
                lens.strength(0.0, motion.popover())?;
                page.carry(&cx, key, first + 10.0)?;
                assert_eq!(hit(&page), before);
                assert_eq!(page.landing.is_some(), !reduced);
                let was = page.landing.as_ref().and_then(Frame::at);
                st.tasks.swap(0, 1);
                st.active = 2;
                let cx = Cx { gfx, st: &st, motion, ctx, scale, lens: &lens };
                page.paint(&cx, &glass, &w, r, false)?;
                if !reduced {
                    assert_ne!(page.landing.as_ref().and_then(Frame::at), was);
                    assert!(page.sprites[key].pic.as_ref().unwrap().1.visual.Shadow().is_ok());
                }
                page.release_app(&cx)?;
                assert!(page.held.is_none() && page.landing.is_none());
                assert!(page.sprites[key].pic.as_ref().unwrap().1.visual.Shadow().is_err());
                page.paint(&cx, &glass, &w, r, false)?;
                page.tick(Instant::now() + Duration::from_secs(1));
                assert!(page.gone.is_empty());
                assert_eq!(page.root.Children()?.Count()?, 1);
            }
        }
        Ok(())
    }

    #[test]
    fn dock_reflection_reuses_one_clipped_layer_and_releases_it_on_restyle() -> Result<()> {
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let st = state();
        let style = GlassStyle::new(gfx, smooth_compose::Backdrop::Solid, 1.0, (0.0, 0.0), (0.0, 1.0))?;
        let glass = Glass::new(gfx, (1920.0, 1080.0))?;
        let body = glass.content.Parent()?.Children()?;
        let base = body.Count()?;
        let fade = Motion::default().popover();
        for vertical in [false, true] {
            glass.reflect((80.0, 30.0), 1.5, vertical, st.pal.accent, Duration::ZERO)?;
            assert_eq!(body.Count()?, base);
            for x in 0..40 {
                glass.reflect((x as f32, 30.0), 1.5, vertical, st.pal.accent, fade)?;
            }
            assert_eq!(body.Count()?, base + 1);
            glass.dim_reflection(fade)?;
            glass.style(&style, &st.pal)?;
            assert_eq!(body.Count()?, base);
        }
        Ok(())
    }

    #[test]
    fn settings_controls_keep_their_spots_through_toggles_and_scrolling() -> Result<()> {
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let ctx = screen(1080.0);
        let w = What::Settings(crate::state::Page::General);
        let mut st = state();
        let host = gfx.compositor.CreateContainerVisual()?;
        let mut body = None;
        for reduced in [false, false, true] {
            let cx = Cx { gfx, st: &st, motion: Motion { reduced, ..Motion::default() }, ctx, scale: 1.25, lens: &lens };
            if body.is_none() {
                body = Some(Body::new(&cx, &host, rect(0.0, 0.0, 800.0, 600.0), 1450.0, None)?);
            }
            let b = body.as_mut().unwrap();
            b.paint(&cx, &w, true)?;
            // Changing a default can add a Reset row. Compare both renderers for the same state.
            let direct = easel.draw(&st, ctx, (800.0, 1450.0), |ui| views::body(ui, &w));
            let spots = |out: &Out| out.spots.iter().map(|s| (s.label.clone(), s.r, s.role, s.value)).collect::<Vec<_>>();
            assert_eq!(spots(&direct), spots(&b.out));
            if reduced {
                assert!(b.out.controls.is_empty());
                assert_eq!(b.sprites_host.Children()?.Count()?, 0);
            } else {
                assert!(b.out.controls.iter().any(|c| matches!(c.face, Face::Toggle(on) if on == st.autostart)));
                assert!(b.out.controls.iter().any(|c| matches!(c.face, Face::Segments(_))));
                assert!(b.out.controls.iter().any(|c| matches!(c.face, Face::Level)));
                let button = b.out.controls.iter().find(|c| matches!(c.face, Face::Button(_))).unwrap();
                b.controls.press(&cx, button.index, true)?;
                b.controls.press(&cx, button.index, false)?;
                let n = b.sprites_host.Children()?.Count()?;
                b.go(&cx, &w, 700.0, None)?;
                b.go(&cx, &w, 0.0, None)?;
                b.paint(&cx, &w, true)?;
                assert_eq!(b.sprites_host.Children()?.Count()?, n);
            }
            st.autostart ^= true;
            st.cfg.general.clock = smooth_core::config::Clock::H12;
            st.size = Some(110.0);
        }
        Ok(())
    }

    #[test]
    fn every_settings_page_has_ordered_controls_in_both_directions() {
        let easel = Easel::new();
        let mut st = state();
        for rtl in [false, true] {
            st.rtl = rtl;
            for page in crate::state::Page::ALL {
                let w = What::Settings(page);
                let ctx = screen(1080.0);
                let chrome = easel.draw(&st, ctx, views::settings::size(ctx), |ui| views::draw(ui, &w));
                let (area, total) = chrome.body.unwrap();
                let out = easel.draw(&st, ctx, (area.w, total), |ui| {
                    ui.animate_controls = true;
                    views::body(ui, &w);
                });
                assert!(out.controls.windows(2).all(|p| p[0].index < p[1].index), "{page:?}");
                for control in &out.controls {
                    let spot = &out.spots[control.index];
                    assert!(
                        control.bounds.contains(spot.r.cx(), spot.r.cy()) || spot.r.contains(control.bounds.cx(), control.bounds.cy()),
                        "{page:?} {}: {:?} vs {:?}",
                        spot.label,
                        control.bounds,
                        spot.r
                    );
                }
            }
        }
    }

    #[test]
    fn settings_keep_controls_when_reset_row_appears_and_remove_them_in_saver() -> Result<()> {
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let mut st = state();
        let ctx = screen(1080.0);
        let motion = Motion::default();
        let w = What::Settings(crate::state::Page::General);
        let style = GlassStyle::new(gfx, smooth_compose::Backdrop::Solid, 1.0, (0.0, 0.0), (0.0, 1.0))?;
        let cx = Cx { gfx, st: &st, motion, ctx, scale: 1.0, lens: &lens };
        let mut surface = Surface::new(&cx, &style, (ctx.w, ctx.h), &w, rect(10.0, 10.0, 1000.0, 740.0), (0.5, 0.5))?;
        let old = surface.page.body.as_ref().unwrap().total;
        st.cfg.general.replace_taskbar ^= true;
        let cx = Cx { gfx, st: &st, motion, ctx, scale: 1.0, lens: &lens };
        surface.update(&cx, &w, surface.rect, u32::MAX, None)?;
        let body = surface.page.body.as_ref().unwrap();
        assert!(body.total > old);
        let count = body.sprites_host.Children()?.Count()?;
        assert!(count > 0);
        surface.redo(&cx, &style)?;
        assert_eq!(surface.page.body.as_ref().unwrap().sprites_host.Children()?.Count()?, count);
        st.cfg.look.saving = smooth_core::config::Saving::Always;
        let cx = Cx { gfx, st: &st, motion, ctx, scale: 1.0, lens: &lens };
        surface.redo(&cx, &style)?;
        assert_eq!(surface.page.body.as_ref().unwrap().sprites_host.Children()?.Count()?, 0);
        Ok(())
    }

    #[test]
    fn pill_timer_rollover_and_code_feedback_are_independent() -> Result<()> {
        use crate::state::{Code, Timer};
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let mut st = state();
        let ctx = screen(1080.0);
        let w = What::Island(smooth_core::config::Island::Pill);
        let motion = Motion::default();
        let glass = Glass::new(gfx, (1920.0, 1080.0))?;
        let mut page = Page::new(&Cx { gfx, st: &st, motion, ctx, scale: 1.0, lens: &lens }, &glass)?;
        let paint = |p: &mut Page, st: &State| {
            let cx = Cx { gfx, st, motion, ctx, scale: 1.0, lens: &lens };
            let (width, height) = views::size(st, &gfx.shared, ctx, &w);
            p.paint(&cx, &glass, &w, rect(0.0, 0.0, width, height), false)
        };
        for (seconds, expected) in [(600, 1000), (599, 959)] {
            let mut timer = Timer::new(600, false);
            timer.paused = Some(Duration::from_secs(seconds));
            st.timer = Some(timer);
            paint(&mut page, &st)?;
            assert_eq!(page.out.readout.as_ref().unwrap().value, expected);
        }
        let until = Instant::now() + Duration::from_secs(30);
        st.light = Some((0.8, until));
        paint(&mut page, &st)?;
        assert_eq!(page.out.readout.as_ref().unwrap().value, 80);
        st.light = None;
        for copied in [false, true] {
            st.code = Some(Code { digits: "123456".into(), from: String::new(), copied, until });
            paint(&mut page, &st)?;
            assert!(page.out.readout.is_none());
            assert!(matches!(page.out.sprites[0].draw, Drawn::CopyStatus(on) if on == copied));
            assert_eq!(page.above.Children()?.Count()?, 1);
        }
        Ok(())
    }

    #[test]
    fn pill_rolls_only_changed_places_and_clears_layers_on_reduced_motion() -> Result<()> {
        let easel = Easel::new();
        let gfx = &easel.gfx;
        let lens = Lens::new(gfx)?;
        let mut st = state();
        let ctx = screen(1080.0);
        let w = What::Island(smooth_core::config::Island::Pill);
        let glass = Glass::new(gfx, (1920.0, 1080.0))?;
        let mut page = None;
        let mut width = None;
        let mut ones = None;
        st.volume_until = Some(Instant::now() + Duration::from_secs(30));
        st.sound.muted = false;
        for percent in [0, 9, 10, 99, 100, 0, 50] {
            st.sound.volume = percent as f32 / 100.0;
            let reduced = percent == 50;
            let cx = Cx { gfx, st: &st, motion: Motion { reduced, ..Motion::default() }, ctx, scale: 1.5, lens: &lens };
            if page.is_none() {
                page = Some(Page::new(&cx, &glass)?);
            }
            let p = page.as_mut().unwrap();
            let (width_now, h) = views::size(&st, &gfx.shared, ctx, &w);
            assert_eq!(*width.get_or_insert(width_now), width_now);
            p.paint(&cx, &glass, &w, rect(0.0, 0.0, width_now, h), false)?;
            if reduced {
                assert!(p.out.readout.is_none());
                assert_eq!(p.root.Children()?.Count()?, 1);
            } else {
                let readout = p.out.readout.as_ref().unwrap();
                assert_eq!(readout.value, percent);
                assert_eq!(readout.digits.len(), percent.to_string().len());
                let column = px(readout.digits[0].r, cx.scale);
                assert_eq!(*ones.get_or_insert(column), column);
                assert_eq!(p.root.Children()?.Count()?, 2 + readout.digits.len() as i32);
            }
        }
        Ok(())
    }
    #[test]
    fn tray_hover_slides_in_both_directions_at_110_dpi() {
        let [a, b, c] = [5.0, 37.0, 69.0].map(|x| px(rect(x, 0.0, 32.0, 32.0), 110.0 / 96.0));
        for (from, to) in [(a, b), (b, a), (b, c), (c, b)] {
            assert!(hover_neighbors(from, to));
        }
        assert!(!hover_neighbors(a, c));
        assert!(!hover_neighbors(a, b.offset(0.0, 2.0)));
        assert!(!hover_neighbors(a, rect(b.x, b.y, a.w + 2.0, b.h)));
    }
    #[test]
    fn strips_meet_without_sharing_a_pixel() {
        for screen in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 3.0] {
            for size in [0.88, 1.0, 1.14, 1.3] {
                let k: f32 = screen * size;
                for i in 0..20 {
                    let (y, h) = strip(i, 1e5, k);
                    let next = strip(i + 1, 1e5, k).0;
                    assert_eq!((y * k).round() + (h * k).ceil(), (next * k).round(), "strip {i} at {k}");
                    assert!(((y * k) - (y * k).round()).abs() < 0.01);
                }
            }
        }
    }

    #[test]
    fn ring_skips_glide_when_live_thumbnails_are_present() {
        let s = Some(Spring::new(18.0, 0.9));
        assert_eq!(ring_spring(s, false), s);
        assert_eq!(ring_spring(s, true), None);
        assert_eq!(ring_spring(None, false), None);
        assert_eq!(ring_spring(None, true), None);
    }
}
