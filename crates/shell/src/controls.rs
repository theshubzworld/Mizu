//! Small retained visuals for the moving parts of controls. Hit testing, accessibility
//! and layout always use the final values recorded by Ui.
use crate::surface::{px, Cx};
use crate::ui::Ui;
use smooth_compose::glass::scale;
use smooth_compose::parts::{Frame, Verse};
use smooth_compose::{Align, Layer, TextStyle};
use smooth_core::color::Color;
use smooth_core::{rect, Rect};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::UI::Composition::ContainerVisual;
use windows_numerics::{Vector2, Vector3};

pub fn enabled(cx: &Cx) -> bool {
    !cx.motion.reduced && !cx.st.saving() && cx.st.pal.edge.is_none()
}

#[derive(Clone)]
pub struct Readout {
    pub digits: Vec<Label>,
    pub value: u64,
}

/// Least significant place first, so 99 -> 100 doesn't move the ones column.
#[derive(Default)]
pub struct Roller {
    columns: Vec<(Rect, Label, Verse)>,
    previous: Option<(u64, Instant)>,
}

impl Roller {
    pub fn sync(&mut self, cx: &Cx, host: &ContainerVisual, readout: Option<&Readout>) -> Result<()> {
        let len = readout.map_or(0, |n| n.digits.len());
        while self.columns.len() > len {
            let (_, _, verse) = self.columns.pop().unwrap();
            host.Children()?.Remove(&verse.visual)?;
        }
        let Some(number) = readout else {
            self.previous = None;
            return Ok(());
        };
        let now = Instant::now();
        let (mut spring, time) = cx.motion.digit();
        let mut down = false;
        if let Some((old, at)) = self.previous {
            down = number.value < old;
            // Closely spaced wheel or key repeats would otherwise keep replacing the
            // incoming glyph before it became legible. Show the latest value directly.
            if now.duration_since(at) < time / 2 || old == number.value {
                spring = None;
            }
        }
        if self.previous.is_none_or(|p| p.0 != number.value) {
            self.previous = Some((number.value, now));
        }
        for (i, label) in number.digits.iter().enumerate() {
            let r = px(label.r, cx.scale);
            if let Some((at, was, verse)) = self.columns.get_mut(i) {
                if *at == r {
                    if *was != *label {
                        verse.roll(cx.gfx, cx.scale, &label.text, label.style, false, spring, time, down)?;
                        *was = label.clone();
                    }
                    continue;
                }
                host.Children()?.Remove(&verse.visual)?;
            }
            let mut verse = Verse::new(cx.gfx, r)?;
            verse.show(cx.gfx, cx.scale, &label.text, label.style, false, None, Duration::ZERO)?;
            host.Children()?.InsertAtTop(&verse.visual)?;
            let column = (r, label.clone(), verse);
            if i == self.columns.len() {
                self.columns.push(column);
            } else {
                self.columns[i] = column;
            }
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq)]
pub struct Label {
    pub r: Rect,
    pub text: String,
    pub style: TextStyle,
}

impl Label {
    pub fn new(r: Rect, text: &str, size: f32, weight: u16, color: Color) -> Self {
        Self { r, text: text.into(), style: Ui::style(size, weight, color, Align::Center) }
    }
}

#[derive(Clone, PartialEq)]
pub enum Face {
    Toggle(bool),
    Level,
    Gallery { radius: f32, line: f32 },
    Segments(Vec<Label>),
    Button(Label),
}

#[derive(Clone, PartialEq)]
pub struct Control {
    pub index: usize,
    pub bounds: Rect,
    pub fill: Rect,
    pub color: Color,
    pub face: Face,
}

impl Control {
    fn same_slot(&self, other: &Self) -> bool {
        self.bounds == other.bounds && std::mem::discriminant(&self.face) == std::mem::discriminant(&other.face)
    }

    pub fn mirror(&mut self, w: f32) {
        self.bounds = self.bounds.mirror(w);
        self.fill = self.fill.mirror(w);
        // Text is painted with the original reading direction inside the mirrored bounds.
    }
}

struct Live {
    root: ContainerVisual,
    fill: Frame,
    track: Option<Frame>,
    labels: Option<Layer>,
    last: Control,
}

impl Live {
    fn new(cx: &Cx, control: &Control) -> Result<Self> {
        let r = px(control.bounds, cx.scale);
        let root = cx.gfx.compositor.CreateContainerVisual()?;
        root.SetSize(Vector2 { X: r.w, Y: r.h })?;
        root.SetOffset(Vector3 { X: r.x, Y: r.y, Z: 0.0 })?;
        root.SetCenterPoint(Vector3 { X: r.w * 0.5, Y: r.h * 0.5, Z: 0.0 })?;
        let kids = root.Children()?;
        let area = (r.w, r.h);
        let track = if matches!(control.face, Face::Toggle(_)) {
            let frame = Frame::new(cx.gfx, area, 0.0, cx.st.pal.accent)?;
            kids.InsertAtTop(&frame.visual)?;
            Some(frame)
        } else {
            None
        };
        let line = if let Face::Gallery { line, .. } = control.face { line * cx.scale } else { 0.0 };
        let fill = Frame::new(cx.gfx, area, line, control.color)?;
        kids.InsertAtTop(&fill.visual)?;
        let labels = if matches!(control.face, Face::Segments(_) | Face::Button(_)) {
            let layer = cx.gfx.layer()?;
            kids.InsertAtTop(&layer.visual)?;
            Some(layer)
        } else {
            None
        };
        let mut live = Self { root, fill, track, labels, last: control.clone() };
        live.update(cx, control, true)?;
        Ok(live)
    }

    fn update(&mut self, cx: &Cx, control: &Control, fresh: bool) -> Result<()> {
        let k = cx.scale;
        let bounds = control.bounds;
        let r = px(bounds, k);
        let fill = px(control.fill, k).offset(-r.x, -r.y);
        let (radius, spring) = match &control.face {
            Face::Toggle(on) => {
                if let Some(track) = &self.track {
                    let time = if fresh { Duration::ZERO } else { cx.motion.popover() };
                    if *on {
                        track.go(rect(0.0, 0.0, r.w, r.h), r.h * 0.5, None, time)?;
                    } else {
                        track.hide(time)?;
                    }
                }
                (fill.h * 0.5, cx.motion.control())
            }
            Face::Level => (fill.h * 0.5, cx.motion.level()),
            Face::Gallery { radius, .. } => (*radius * k, cx.motion.feedback()),
            Face::Button(_) => ((14.0 * k).min(fill.h * 0.5), None),
            Face::Segments(_) => (9.5 * k, cx.motion.feedback()),
        };
        if self.last.color != control.color {
            self.fill.color(cx.gfx, control.color)?;
        }
        self.fill.go(fill, radius, spring, Duration::ZERO)?;
        if let Some(layer) = &self.labels {
            let labels = match &control.face {
                Face::Button(label) => std::slice::from_ref(label),
                Face::Segments(labels) => labels.as_slice(),
                _ => &[],
            };
            layer.paint(bounds.w, bounds.h, k, |p| {
                p.mirror(cx.st.rtl);
                for label in labels {
                    p.text(&label.text, label.r, label.style);
                }
            })?;
        }
        self.last = control.clone();
        Ok(())
    }
}

#[derive(Default)]
pub struct Controls(HashMap<usize, Live>);

impl Controls {
    /// A setting may reveal a new row, rebuilding the scroller while the switch is
    /// still travelling. Keep matching visuals and their compositor velocity.
    pub fn inherit(&mut self, cx: &Cx, host: &ContainerVisual, previous: &mut Self, old_host: &ContainerVisual) -> Result<()> {
        for (i, live) in &mut self.0 {
            let Some(old) = previous.0.get_mut(i) else { continue };
            if !old.last.same_slot(&live.last) || old.root.Size()? != live.root.Size()? {
                continue;
            }
            if let Some(track) = &old.track {
                track.color(cx.gfx, cx.st.pal.accent)?;
            }
            old.update(cx, &live.last, false)?;
            old_host.Children()?.Remove(&old.root)?;
            host.Children()?.InsertAtTop(&old.root)?;
            host.Children()?.Remove(&live.root)?;
            std::mem::swap(old, live);
        }
        Ok(())
    }

    /// Keep controls only for the cached strips. A new row at the same index must never
    /// inherit motion from a different kind of control or from a different position.
    pub fn sync(&mut self, cx: &Cx, host: &ContainerVisual, controls: &[Control], top: f32, bottom: f32) -> Result<()> {
        if self.0.is_empty() && controls.is_empty() {
            return Ok(());
        }
        let kids = host.Children()?;
        // Ui records these in spot order. Reuse the map on scroll and on repeated level changes.
        let visible = |c: &Control| c.bounds.bottom() > top && c.bounds.y < bottom;
        debug_assert!(controls.windows(2).all(|pair| pair[0].index < pair[1].index));
        self.0.retain(|index, live| {
            let keep = controls.binary_search_by_key(index, |c| c.index).is_ok_and(|i| visible(&controls[i]) && live.last.same_slot(&controls[i]));
            if !keep {
                let _ = kids.Remove(&live.root);
            }
            keep
        });
        for c in controls.iter().filter(|c| visible(c)) {
            if let Some(live) = self.0.get_mut(&c.index) {
                if live.last != *c || live.labels.as_ref().is_some_and(Layer::stale) {
                    live.update(cx, c, false)?;
                }
                continue;
            }
            let live = Live::new(cx, c)?;
            kids.InsertAtTop(&live.root)?;
            self.0.insert(c.index, live);
        }
        Ok(())
    }

    pub fn press(&self, cx: &Cx, index: usize, down: bool) -> Result<()> {
        if let Some(live) = self.0.get(&index).filter(|v| matches!(v.last.face, Face::Button(_))) {
            scale(&live.root, None, if down { 0.965 } else { 1.0 }, if down { cx.motion.level() } else { cx.motion.control() }, Duration::ZERO)?;
        }
        Ok(())
    }
}
