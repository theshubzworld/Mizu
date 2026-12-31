//! Start and its gallery previews share two transparent surfaces. Only their light changes.
//! The dock lens, pointer feedback and the idle cycle never animate the same property.
use super::{controls, Cx, Drawn, Live, Sprite};
use crate::views::{bar::START, start_icon};
use smooth_compose::glass::{fade, span};
use smooth_compose::Layer;
use smooth_core::color::Color;
use smooth_core::config::StartButton;
use std::cell::Cell;
use std::time::Duration;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::Vector2;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct State {
    pub selected: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub open: bool,
}

impl State {
    fn active(self) -> bool {
        self.selected || self.hovered || self.open || self.pressed
    }
    fn level(self) -> f32 {
        if self.pressed {
            1.0
        } else if self.open {
            0.79
        } else if self.hovered {
            0.63
        } else {
            0.0
        }
    }
}

pub(super) struct Light {
    lit: Layer,
    spark: Layer,
    props: CompositionPropertySet,
    style: StartButton,
    pub state: Cell<State>,
}

impl Light {
    fn new(cx: &Cx, base: &Layer, style: StartButton, size: f32) -> Result<Self> {
        let c = &cx.gfx.compositor;
        let px = base.visual.Size()?;
        let lit = cx.gfx.layer()?;
        lit.paint(size, size, cx.scale * 2.0, |p| start_icon::illuminate(p, style, p.area()))?;
        lit.fill_size(px.X, px.Y)?;
        let spark = cx.gfx.layer()?;
        spark.paint(size, size, cx.scale, |p| {
            let d = size / 2.0;
            p.radial_glow(d, d, d, d, Color::WHITE.alpha(0.93));
            p.radial_glow(d, d, d * 0.36, d * 0.36, Color::WHITE);
        })?;
        spark.fill_size(px.X * 0.31, px.Y * 0.31)?;
        lit.visual.Children()?.InsertAtTop(&spark.visual)?;
        let props = c.CreatePropertySet()?;
        props.InsertScalar(h!("pulse"), 0.0)?;
        props.InsertScalar(h!("level"), 0.0)?;
        // The interaction sets a brightness floor without restarting the breath.
        let combined = c.CreateExpressionAnimationWithExpression(h!("light.level + (1 - light.level) * light.pulse"))?;
        combined.SetReferenceParameter(h!("light"), &props)?;
        lit.visual.StartAnimation(h!("Opacity"), &combined)?;
        base.visual.Children()?.InsertAtTop(&lit.visual)?;
        Ok(Self { lit, spark, props, style, state: Cell::default() })
    }

    fn cycle(&self) -> Result<()> {
        let c = self.props.Compositor()?;
        let Some(duration) = start_icon::period(self.style) else { return Ok(()) };
        let ease = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.42, Y: 0.0 }, Vector2 { X: 0.58, Y: 1.0 })?;
        let loop_curve = |keys: &[(f32, f32)]| -> Result<ScalarKeyFrameAnimation> {
            let a = c.CreateScalarKeyFrameAnimation()?;
            for &(t, v) in keys {
                a.InsertKeyFrameWithEasingFunction(t, v, &ease)?;
            }
            a.SetDuration(span(duration))?;
            a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
            Ok(a)
        };
        let pulse = loop_curve(&[(0.0, 0.0), (0.46, 0.86), (1.0, 0.0)])?;
        self.props.StartAnimation(h!("pulse"), &pulse)?;
        let shine = loop_curve(&[(0.0, 0.0), (0.38, 0.88), (0.78, 0.0), (1.0, 0.0)])?;
        self.spark.visual.StartAnimation(h!("Opacity"), &shine)?;
        let px = self.lit.visual.Size()?;
        let spark = self.spark.visual.Size()?;
        if self.style == StartButton::OrbitDot {
            return self.spark.offset((px.X - spark.X) * 0.5, (px.Y - spark.Y) * 0.5);
        }
        let linear = c.CreateLinearEasingFunction()?;
        for (axis, name, width, diameter) in [(0, h!("Offset.X"), px.X, spark.X), (1, h!("Offset.Y"), px.Y, spark.Y)] {
            let a = c.CreateScalarKeyFrameAnimation()?;
            for i in 0..=32 {
                let t = i as f32 / 32.0;
                let (x, y) = start_icon::highlight(self.style, t);
                let at = [x, y][axis];
                a.InsertKeyFrameWithEasingFunction(t * 0.78, (0.5 + at) * width - diameter * 0.5, &linear)?;
            }
            a.SetDuration(span(duration))?;
            a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
            self.spark.visual.StartAnimation(name, &a)?;
        }
        Ok(())
    }

    pub fn change(&self, edit: impl FnOnce(&mut State)) -> Result<()> {
        let before = self.state.get();
        let mut next = before;
        edit(&mut next);
        if before == next {
            return Ok(());
        }
        if next.active() && !before.active() {
            self.cycle()?;
        } else if !next.active() {
            // Unselected gallery tiles have no continuous animations.
            self.props.StopAnimation(h!("pulse"))?;
            self.props.InsertScalar(h!("pulse"), 0.0)?;
            for name in [h!("Offset.X"), h!("Offset.Y"), h!("Opacity")] {
                self.spark.visual.StopAnimation(name)?;
            }
            fade(&self.spark.visual, None, 0.0, Duration::from_millis(120), Duration::ZERO)?;
        }
        if next.level() != before.level() {
            let c = self.props.Compositor()?;
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrameWithEasingFunction(1.0, next.level(), &smooth_compose::glass::ease(&c)?)?;
            let ms = if next.pressed {
                65
            } else if next.level() > before.level() {
                180
            } else {
                320
            };
            a.SetDuration(span(Duration::from_millis(ms)))?;
            self.props.StartAnimation(h!("level"), &a)?;
        }
        self.state.set(next);
        Ok(())
    }
}

impl Live {
    pub(super) fn sync_light(&mut self, cx: &Cx, s: &Sprite, repaint: bool) -> Result<()> {
        let Some((_, base)) = &self.pic else { return Ok(()) };
        let style = match s.draw {
            Drawn::StartMark(style) if controls::enabled(cx) => Some(style),
            _ => None,
        };
        let mut state = State::default();
        if self.light.as_ref().is_some_and(|l| repaint || style != Some(l.style) || l.lit.stale() || l.spark.stale()) {
            let old = self.light.take().unwrap();
            base.visual.Children()?.Remove(&old.lit.visual)?;
            state = old.state.get();
        }
        if let Some(style) = style {
            let selected = s.key == START || style == cx.st.cfg.bar.start_button;
            if let Some(light) = &self.light {
                light.change(|s| s.selected = selected)?;
            } else {
                let light = Light::new(cx, base, style, s.r.w)?;
                state.selected = selected;
                light.change(|s| *s = state)?;
                self.light = Some(light);
            }
        }
        Ok(())
    }
}
