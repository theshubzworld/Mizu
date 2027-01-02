//! A short status message painted on the companion layer. No new window or hit target.
use super::{effective_size, Reaction, StageLayout};
use crate::state::State;
use crate::ui::{g, Ui};
use smooth_compose::{Align, Painter};
use smooth_core::color::Color;
use smooth_core::config::{Edge, SpeechBubbles};
use smooth_core::i18n::{percent, tr};
use smooth_core::{rect, Rect};
use smooth_platform::power::Battery;
use std::time::{Duration, Instant};

pub(super) const LIFETIME: Duration = Duration::from_millis(2500);

fn caption(cue: Reaction, b: Battery, mode: SpeechBubbles) -> Option<&'static str> {
    if mode == SpeechBubbles::Off || !b.source_known {
        return None;
    }
    let playful = mode == SpeechBubbles::Playful;
    Some(match cue {
        Reaction::Connected if b.charging && playful => tr("Powering up!"),
        Reaction::Connected if b.charging => tr("Charging"),
        Reaction::Connected => tr("Plugged in"),
        Reaction::Unplugged if playful => tr("Going mobile!"),
        Reaction::Unplugged => tr("Unplugged"),
        Reaction::Low if playful => tr("Charge me soon!"),
        Reaction::Low => tr("Low battery"),
        Reaction::Full if playful => tr("All powered up!"),
        Reaction::Full => tr("Fully charged"),
        Reaction::SaverOn => tr("Battery saver on"),
        Reaction::SaverOff => tr("Battery saver off"),
        _ => return None,
    })
}

// Battery-independent events must work on desktops with no battery.
fn message(st: &State, cue: Reaction) -> Option<(String, Option<char>)> {
    use Reaction::*;
    let cfg = &st.cfg.companion;
    if !cue.speaks(cfg) { return None; }
    if cue.power() {
        let b = st.battery?;
        let label = caption(cue, b, cfg.bubbles)?;
        return Some((format!("{label} · {}", percent(b.percent)), None));
    }
    let (text, glyph) = match cue {
        Offline => (format!("{} · {}", tr("Network"), tr("Not connected")), g::OFFLINE),
        Online => (tr("Online").into(), g::GLOBE),
        WifiLost => (format!("{} · {}", tr("Wi-Fi"), tr("Not connected")), g::WIFI[0]),
        WifiOnline => (format!("{} · {}", tr("Wi-Fi"), tr("Connected")), g::WIFI[4]),
        HeadphonesOn => (format!("{} · {}", tr("Sound"), tr("Headphones")), g::HEADPHONES),
        HeadphonesOff => (format!("{} · {}", tr("Headphones"), tr("Off")), g::SPEAKER),
        BluetoothOn => (format!("Bluetooth · {}", tr("Connected")), g::BLUETOOTH),
        BluetoothOff => (format!("Bluetooth · {}", tr("Not connected")), g::BLUETOOTH),
        Mic => (tr("Microphone in use").into(), g::MIC),
        Photo => (tr("Screenshot").into(), g::CAMERA),
        Late => (tr("Good night").into(), g::MOON),
        Rain => (tr("Rain").into(), g::LEAF),
        Paused => (tr("Paused").into(), g::PAUSE),
        Water => (tr("Drink water").into(), g::LEAF),
        Stretch => (tr("Stretch").into(), g::PERSON),
        Rest => (tr("Rest your eyes").into(), g::SEE),
        Welcome => (tr("Welcome back!").into(), g::HOME),
        Pet => (super::personality::voice(cfg.kind).into(), g::COMPANION),
        _ => return None,
    };
    let text = if cfg.bubbles == SpeechBubbles::Playful && matches!(cue, Welcome | WifiOnline | Online | Photo) {
        format!("{}  {text}", super::personality::voice(cfg.kind))
    } else { text };
    Some((text, Some(glyph)))
}

// Coordinates are local to the bounded GPU layer, which may be narrower than the monitor.
fn place(bounds: Rect, cx: f32, feet: f32, size: f32, width: f32, bottom: bool) -> (Rect, bool) {
    let w = width.min((bounds.w - 12.0).max(1.0));
    let h = 34.0;
    let x = (cx - w * 0.5).clamp(6.0, (bounds.w - w - 6.0).max(6.0));
    let above = feet - size * 1.04 - h - 13.0;
    // The click mask extends 2% below the feet and snaps outwards by up to
    // four units. Leave room for both the pointer and its entrance travel.
    let below = feet + size * 0.02 + 17.0;
    let up = above >= 6.0 && (bottom || below + h + 6.0 > bounds.h);
    let y = (if up { above } else { below }).clamp(6.0, (bounds.h - h - 6.0).max(6.0));
    (rect(x, y, w, h), up)
}

pub(super) fn draw(p: &mut Painter, st: &State, stage: &StageLayout, cue: Reaction, end: Instant) {
    let now = Instant::now();
    if now >= end || p.area().w < 100.0 || p.area().h < 60.0 {
        return;
    }
    let Some((text, glyph)) = message(st, cue) else { return };
    let pal = &st.pal;
    let width = (p.measure(&text, 13.0, 600) + 54.0).ceil();
    let (mut r, up) = place(p.area(), stage.comp_cx, stage.comp_feet_y, effective_size(st), width, st.cfg.bar.edge == Edge::Bottom);
    let left = end.duration_since(now).as_secs_f32();
    let age = (LIFETIME.as_secs_f32() - left).max(0.0);
    let dir = if up { 1.0 } else { -1.0 };
    let alpha = if st.reduced_motion() || st.battery.is_some_and(|b| b.saver) {
        1.0
    } else {
        r.y += dir * 6.0 * (1.0 - super::ease_out_back((age / 0.22).min(1.0)));
        (age / 0.10).min(left / 0.24).min(1.0)
    };
    let tint = pal.solid.mix(pal.tint.0, 0.28);
    let glass = if st.look.transparency && pal.edge.is_none() { 0.94 } else { 1.0 };
    let edge = pal.edge.unwrap_or(pal.rim.0).alpha(0.76 * alpha);
    p.fill(r.offset(0.0, 2.5), 16.0, Color::BLACK.alpha(0.14 * alpha));
    let highlight = tint.mix(pal.accent, 0.12);
    p.fill_gradient(r, 16.0, &[(0.0, highlight.alpha(glass * alpha)), (1.0, tint.alpha(glass * alpha))], false);
    p.stroke(r, 16.0, 1.0, edge);
    let tip = stage.comp_cx.clamp(r.x + 17.0, r.right() - 17.0);
    let y = if up { r.bottom() } else { r.y };
    let point = y + dir * 6.0;
    let base = y - dir;
    let fill = if up { tint } else { highlight };
    p.poly(&[(tip - 8.0, base), (tip, point), (tip + 8.0, base)], fill.alpha(alpha));
    for side in [-7.0, 7.0] {
        p.line(tip + side, y, tip, point, 1.0, edge);
    }
    let ink = match cue {
        r if r.concerned() => pal.bad,
        Reaction::Unplugged | Reaction::SaverOff => pal.accent,
        _ => pal.good,
    }.alpha(alpha);
    let x = if st.rtl { r.right() - 31.0 } else { r.x + 13.0 };
    if let Some(icon) = glyph {
        p.icon(icon, rect(x, r.cy() - 10.0, 19.0, 20.0), 15.0, ink);
    } else if let Some(b) = st.battery {
        let cell = rect(x, r.cy() - 5.0, 17.0, 10.0);
        p.stroke(cell, 2.6, 1.4, ink);
        p.fill(rect(cell.right() + 1.6, r.cy() - 2.0, 1.7, 4.0), 0.8, ink);
        if b.percent > 0 {
            p.fill(rect(x + 2.0, r.cy() - 3.0, (13.0 * b.percent as f32 / 100.0).max(1.0), 6.0), 1.0, ink);
        }
    }
    let words = rect(if st.rtl { r.x + 10.0 } else { r.x + 38.0 }, r.y, r.w - 48.0, r.h);
    let font = (13.0 * (words.w - 2.0) / (width - 54.0).max(1.0)).clamp(10.0, 13.0);
    // Mirror only the text layout so DirectWrite keeps the percent sign beside
    // its number. The companion stage itself uses physical coordinates.
    let mirrored = p.mirrored();
    p.mirror(st.rtl);
    let words = if st.rtl { words.mirror(p.area().w) } else { words };
    p.text(&text, words, Ui::style(font, 600, pal.text.alpha(alpha), Align::Center));
    p.mirror(mirrored);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_events_need_no_battery_and_obey_each_mode() {
        use Reaction::*;
        let mut st = crate::ui::tests::state();
        st.battery = None;
        assert!(message(&st, Connected).is_none());
        for cue in [WifiLost, WifiOnline, Offline, Online, HeadphonesOn, HeadphonesOff, BluetoothOn, BluetoothOff, Mic] {
            st.cfg.companion.bubbles = SpeechBubbles::Essential;
            let (text, icon) = message(&st, cue).unwrap();
            assert!(icon.is_some() && !text.contains('%'));
            st.cfg.companion.bubbles = SpeechBubbles::Off;
            assert!(message(&st, cue).is_none());
        }
        for cue in [Pet, Welcome, Photo, Paused, Rain, Late] {
            st.cfg.companion.bubbles = SpeechBubbles::Essential;
            assert!(message(&st, cue).is_none());
            st.cfg.companion.bubbles = SpeechBubbles::Playful;
            assert!(message(&st, cue).is_some());
        }
        assert!(message(&st, Stretch).is_none());
        st.cfg.companion.wellness = true;
        assert!(message(&st, Stretch).is_some());
        let mut voices = std::collections::HashSet::new();
        for &kind in smooth_core::config::CompanionKind::ALL {
            st.cfg.companion.kind = kind;
            voices.insert(message(&st, Pet).unwrap().0);
        }
        assert_eq!(voices.len(), 10);
    }

    #[test]
    fn bounded_placement_at_both_edges() {
        for (w,h) in [(580.0,340.0), (260.0,185.0)] {
            for x in [4.0, w/2.0, w-4.0] {
                for bottom in [false,true] {
                    let (r, up) = place(rect(0.0,0.0,w,h), x, if bottom { h-8.0 } else { 72.0 }, 62.0, 270.0, bottom);
                    assert_eq!(up, bottom);
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h);
                }
            }
        }
    }

    #[test]
    fn bubble_clears_the_hit_box_on_both_runways() {
        use super::super::layout_stage;
        let mut st = crate::ui::tests::state();
        let bounds = rect(0.0, 0.0, 580.0, 340.0);
        let mut ctx = crate::ui::tests::screen(bounds.h);
        ctx.w = bounds.w;
        for edge in [Edge::Top, Edge::Bottom] {
            st.cfg.bar.edge = edge;
            for scale in [80.0, 100.0, 130.0] {
                st.cfg.general.size = scale;
                for size in [0.65, 1.0, 2.0] {
                    st.cfg.companion.size = size;
                    for roof in [0.0, 0.5, 1.0] {
                        st.companion.roof_t = roof;
                        for x in [0.0, 0.5, 1.0] {
                            st.companion.x_norm = x;
                            let stage = layout_stage(&st, ctx, 0.0, ctx.w);
                            let (r, up) = place(bounds, stage.comp_cx, stage.comp_feet_y, effective_size(&st), 350.0, edge == Edge::Bottom);
                            assert_eq!(up, edge == Edge::Bottom);
                            assert!(r.x >= 6.0 && r.right() <= bounds.w - 6.0);
                            // Include the pointer and the six-unit entrance movement.
                            assert!(r.bottom() + 12.0 <= stage.comp_hit.y || r.y - 12.0 >= stage.comp_hit.bottom());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn correct_wording_for_held_charge_and_silent_modes() {
        let mut b = Battery { percent: 80, plugged: true, source_known: true, charge_mw: None, charging: false, saver: false, minutes: None };
        assert_eq!(caption(Reaction::Connected, b, SpeechBubbles::Essential), Some(tr("Plugged in")));
        b.charging = true;
        assert_eq!(caption(Reaction::Connected, b, SpeechBubbles::Essential), Some(tr("Charging")));
        assert_ne!(caption(Reaction::Connected, b, SpeechBubbles::Playful), Some(tr("Charging")));
        assert_eq!(caption(Reaction::Connected, b, SpeechBubbles::Off), None);
        b.source_known = false;
        assert_eq!(caption(Reaction::Unplugged, b, SpeechBubbles::Essential), None);
    }
}
