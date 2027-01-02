//! Local counts and timing only. No new notification reader, input hook or timer.
use super::{reactions, CompanionRuntime, Reaction};
use crate::state::State;
use smooth_core::config::SpeechBubbles;
use smooth_platform::{audio::Sound, net::Net};
use std::time::Instant;

const AWAY: i64 = 10 * 60;
const BREAK: i64 = 30 * 60;

#[derive(Clone, Debug, Default)]
pub(super) struct Activity {
    began: Option<i64>,
    last: Option<i64>,
    away: Option<i64>,
    returned: Option<(i64, i64)>,
    active: i64,
    next: usize,
}

impl Activity {
    // UTC seconds match notification timestamps. Ignore clock jumps and never
    // credit a sleep interval towards the next break.
    fn sample(&mut self, now: i64, idle: u32, visible: bool, reminders: bool) -> Option<Reaction> {
        let last = self.last.replace(now);
        let dt = last.map_or(0, |at| now - at);
        if dt < 0 || dt > 86400 * 7 {
            *self = Self { began: Some(now), last: Some(now), ..Self::default() };
            return None;
        }
        let began = *self.began.get_or_insert(now);
        if self.returned.is_some_and(|(_, end)| now - end >= 3600) {
            self.returned = None;
        }
        if !reminders { self.active = 0; }
        if !visible || idle >= 180 {
            self.active = 0;
            self.away.get_or_insert((now - i64::from(idle)).max(began));
            return None;
        }
        if let Some(start) = self.away.take() {
            if now - start >= AWAY {
                self.returned = Some((start, now));
                return Some(Reaction::Welcome);
            }
            return None;
        }
        if reminders && dt <= 90 {
            self.active += dt;
            if self.active >= BREAK {
                self.active = 0;
                let cues = [Reaction::Water, Reaction::Stretch, Reaction::Rest];
                let cue = cues[self.next];
                self.next = (self.next + 1) % cues.len();
                return Some(cue);
            }
        }
        None
    }
}

pub fn activity_sample(st: &mut State, visible: bool, now: i64, idle: u32) {
    let cfg = &st.cfg.companion;
    if !cfg.enabled || st.cfg.bar.edge.upright() || st.companion.sleeping {
        st.companion.activity = Activity::default();
        return;
    }
    let reminders = cfg.wellness && cfg.bubbles != SpeechBubbles::Off;
    if let Some(cue) = st.companion.activity.sample(now, idle, visible, reminders) {
        st.companion.reactions.queue(cue);
    }
}

/// Compute only when the menu opens, from items already available to Home.
pub fn summary(st: &State) -> Option<(Option<usize>, Option<usize>)> {
    let (start, end) = st.companion.activity.returned?;
    let notes = (st.cfg.home.notifications && !st.notes_denied).then(|| {
        st.notes.iter().filter(|n| (start..=end).contains(&n.at) && !st.mutes(n)).count()
    });
    let tasks = st.cfg.home.todo.then(|| st.todos.iter().filter(|t| !t.done).count());
    (notes.is_some() || tasks.is_some()).then_some((notes, tasks))
}

impl CompanionRuntime {
    pub fn bluetooth_changed(&mut self, before: &Net, after: &Net) {
        // Device lists may be incomplete. Require two readings of the same
        // stable container. Discovery, list reordering and battery edits are silent.
        if before.device_epoch != after.device_epoch || before.bluetooth != Some(true) || after.bluetooth != Some(true) {
            return;
        }
        for d in &after.devices {
            if d.container == 0 { continue; }
            if before.devices.iter().any(|old| old.container == d.container && old.connected != d.connected) {
                self.reactions.queue(if d.connected { Reaction::BluetoothOn } else { Reaction::BluetoothOff });
                break;
            }
        }
    }
}

/// The endpoint reports routing, not whether a jack is physically plugged in.
/// Keep the Pill's existing hint whenever the companion cannot take it.
pub fn audio_changed(st: &mut State, previous: &str, after: &Sound, visible: bool) -> bool {
    // The UI may already show a requested route. Compare the two confirmed Windows outputs.
    if previous.is_empty() || previous == after.device || !visible || !reactions::available(st) { return false; }
    let route = |s: &Sound, id: &str| s.devices.iter().find(|d| !id.is_empty() && d.id == id).map(|d| d.headphones);
    let (Some(old), Some(new)) = (route(&st.sound, previous), route(after, &after.device)) else { return false };
    if old == new { return false; }
    let cue = if new { Reaction::HeadphonesOn } else { Reaction::HeadphonesOff };
    st.companion.reactions.queue(cue);
    cue.speaks(&st.cfg.companion) && !st.companion.reactions.current(Instant::now()).is_some_and(|r| r.power())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::companion::observe;
    use smooth_platform::{audio::Device, net::Bluetooth};

    #[test]
    fn return_requires_a_real_absence_and_only_greets_once() {
        let mut a = Activity::default();
        assert_eq!(a.sample(0, 0, true, false), None);
        a.sample(60, 0, false, false);
        assert_eq!(a.sample(659, 0, true, false), None);
        a.sample(900, 200, true, false);
        assert_eq!(a.sample(1300, 0, true, false), Some(Reaction::Welcome));
        assert_eq!(a.returned, Some((700, 1300)));
        assert_eq!(a.sample(1360, 0, true, false), None);
        a.sample(1420, 0, false, false);
        a.sample(1500, 0, false, false);
        assert_eq!(a.sample(2020, 0, true, false), Some(Reaction::Welcome));
        assert_eq!(a.returned, Some((1420, 2020)));
        assert_eq!(a.sample(2000, 0, true, false), None);
        assert_eq!(a.returned, None);
    }

    #[test]
    fn startup_does_not_inherit_idle_time_and_old_summaries_expire() {
        let mut a = Activity::default();
        a.sample(10000, 5400, true, false);
        assert_eq!(a.sample(10030, 0, true, false), None);
        assert_eq!(a.returned, None);
        a.sample(10060, 0, false, false);
        assert_eq!(a.sample(10660, 0, true, false), Some(Reaction::Welcome));
        a.sample(14260, 0, true, false);
        assert_eq!(a.returned, None);
    }

    #[test]
    fn reminders_rotate_only_during_active_opted_in_time() {
        let mut a = Activity::default();
        for i in 0..=60 { assert_eq!(a.sample(i*60, 0, true, false), None); }
        let mut seen = vec![];
        for i in 61..=150 {
            if let Some(cue) = a.sample(i*60, 0, true, true) { seen.push((i,cue)); }
        }
        assert_eq!(seen, [(90, Reaction::Water), (120, Reaction::Stretch), (150, Reaction::Rest)]);
        for i in 151..180 { assert_eq!(a.sample(i*60, 0, true, true), None); }
        assert_eq!(a.sample(180*60, 240, true, true), None);
        assert_eq!(a.sample(181*60, 0, true, true), None);
        assert_eq!(a.active, 0);
    }

    #[test]
    fn quiet_reminders_are_discarded_and_off_never_schedules_them() {
        let mut st = crate::ui::tests::state();
        st.cfg.companion.wellness = true;
        st.cfg.companion.bubbles = SpeechBubbles::Off;
        for i in 0..=30 { activity_sample(&mut st, true, i*60, 0); }
        assert_eq!(st.companion.activity.active, 0);
        st.cfg.companion.bubbles = SpeechBubbles::Essential;
        st.cfg.alerts.do_not_disturb = true;
        for i in 31..=60 { activity_sample(&mut st, true, i*60, 0); }
        observe(&mut st, true);
        st.cfg.alerts.do_not_disturb = false;
        observe(&mut st, true);
        assert!(st.companion.bubble_end().is_none());
    }

    #[test]
    fn bluetooth_ignores_initial_inventory_reordering_missing_ids_and_battery_edits() {
        let mut st = crate::ui::tests::state();
        let first = Net { bluetooth: Some(true), devices: vec![
            Bluetooth { container: 11, connected: true, ..Default::default() },
            Bluetooth { container: 12, ..Default::default() },
            Bluetooth::default(),
        ], ..Default::default() };
        let mut next = first.clone();
        next.devices.reverse();
        next.devices[0].connected = true;
        next.devices[2].battery = Some(42);
        st.companion.bluetooth_changed(&Net::default(), &first);
        st.companion.bluetooth_changed(&first, &next);
        observe(&mut st, true);
        assert!(st.companion.bubble_end().is_none());
        next.devices[2].connected = false;
        next.device_epoch = 1;
        st.companion.bluetooth_changed(&first, &next);
        observe(&mut st, true);
        assert!(st.companion.bubble_end().is_none());
        next.device_epoch = 0;
        st.companion.bluetooth_changed(&first, &next);
        observe(&mut st, true);
        assert_eq!(st.companion.reactions.current(Instant::now()), Some(Reaction::BluetoothOff));
        st.companion.bluetooth_changed(&next, &first);
        observe(&mut st, true);
        assert_eq!(st.companion.reactions.current(Instant::now()), Some(Reaction::BluetoothOn));
    }

    #[test]
    fn audio_needs_two_known_routes_and_preserves_the_pill_when_silent() {
        let mut st = crate::ui::tests::state();
        let route = |id: &str, headphones| Sound { device: id.into(),
            devices: vec![Device { id: id.into(), headphones, ..Default::default() }], ..Default::default() };
        let speaker = route("speaker", false);
        let phones = route("phones", true);
        assert!(!audio_changed(&mut st, "speaker", &phones, true));
        st.sound = speaker.clone();
        assert!(!audio_changed(&mut st, "phones", &speaker, true));
        assert!(!audio_changed(&mut st, "speaker", &phones, false));
        st.sound.device = "phones".into();
        assert!(audio_changed(&mut st, "speaker", &phones, true));
        st.sound = phones;
        observe(&mut st, true);
        assert_eq!(st.companion.reactions.current(Instant::now()), Some(Reaction::HeadphonesOn));
        st.companion.reactions.queue(Reaction::BluetoothOn);
        observe(&mut st, true);
        assert_eq!(st.companion.reactions.current(Instant::now()), Some(Reaction::HeadphonesOn));
        assert!(audio_changed(&mut st, "phones", &speaker, true));
        observe(&mut st, true);
        assert_eq!(st.companion.reactions.current(Instant::now()), Some(Reaction::HeadphonesOff));
        st.cfg.companion.bubbles = SpeechBubbles::Off;
        assert!(!audio_changed(&mut st, "phones", &speaker, true));
        observe(&mut st, true);
        assert!(st.companion.bubble_end().is_none());
    }
}
