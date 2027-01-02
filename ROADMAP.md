# Mizu roadmap

Updated 2 January 2027 · Planning after 1.0.11

Mizu should save people time, keep the desktop predictable and bring a little personality to everyday tasks. Preserve its visual style and lightweight native Rust architecture. Prefer existing controls and event-driven behavior that stays idle when unused.

The first Companion 2.0 changes are in the [1.0.11 changelog](CHANGELOG.md#1011). The other three priorities are recommendations without assigned versions or dates. The two Pill preferences for seconds and paused media are already implemented and listed in the [1.0.10 changelog](CHANGELOG.md#1010).

## In development — Companion 2.0

Make the companion useful at the moment something happens. Preserve click to pet, double-click for Bhangra and scroll to resize. Use the existing native renderer, timer and event feeds. Keep one alert per event, respect quiet hours and reduced motion, and avoid additional background polling.

### Phase 1 · implemented locally, pending live testing

- **Quick menu** — Right-click for Focus, a five-minute break, a dance, an hour-long nap, character selection or Settings. Protect active timers and make it easy to wake the companion early.
- **Smart reactions** — Show short, silent reactions to power, connectivity, microphone use, screenshots, rain, late evenings and music pausing. Avoid repeated reactions to the same state. Use existing signals without reading screen contents or listening to the microphone.
- **Notification courier** — Match the delivery to the event with props such as a package, envelope, calendar or trophy. Put relevant actions on the existing banner, including Join, five more minutes and Show in folder.
- **Success check** — Change character and run a dance without opening Settings. Complete a Focus session, take action on the single alert, and verify that a sleeping companion leaves notifications accessible.

### Speech bubbles · implemented locally, pending live testing

The companion distinguishes charging, a connected charger with charging paused, and unplugging. It uses the actual battery percentage. It also reports low battery at 15% or less while unplugged, full charge at 100% on external power, and battery saver changes.

**One setting in Settings → Companion → Speech bubbles**

| Mode | Behavior |
| --- | --- |
| Off | Keep existing animations and courier alerts. Hide all speech bubbles. |
| Essential (default) | Power, connectivity, audio output, Bluetooth and microphone status. |
| Playful | Adds character greetings, petting, screenshots, rain, late nights and playback pauses. |

### Personalities and welcome back · implemented locally

- **2.1** - In Auto on the desktop, Owl reads, Cat stretches, Dog waves, Fox sneaks, Sprite sparkles, Panda nibbles bamboo, Penguin leans into a slide, Raccoon inspects an icon, Bunny hops and Astro floats. Each has a localized Playful line.
- **2.2** - After ten minutes away, wave on return. Offer a counts-only summary in the right-click menu for one hour. Wellness reminders rotate every 30 active minutes when enabled in Essential or Playful. They default to off and stay local to the user.

**Next steps**

1. Verify live power, sleep, wake and click-through behavior. Check Wi-Fi transitions, switching outputs and reconnecting a Bluetooth headset on real hardware.
2. Check that coming back after a lock shows one greeting, the menu respects Home preferences and reminders stay quiet during Focus and video playback.

**Interaction rules**

- Use one theme-aware glass bubble with a small pointer. Keep it beside the companion for about 2.5 seconds. Flip or clamp it near screen edges. Respect reduced motion.
- Never take focus, intercept clicks, play sounds or create a second notification. A courier delivery takes priority. Suppress bubbles during games, Focus, Do Not Disturb, video playback and naps.
- React to real changes only. Skip startup, repeated samples and stale events after waking. Reuse existing native events and timers without new background polling.

### Later companion ideas

| Phase | Ideas to evaluate |
| --- | --- |
| 2.3 · Desktop interactions | Perch on the Pill or shelves, peek from behind Start, play with the pointer on invitation and react to themes. Keep controls easy to click. |
| 2.4 · Personal touches | Names, favorite dances, theme colors and optional seasonal accessories. |

Avoid care chores, points, persistent speech bubbles and cloud dependencies. Phase numbers describe companion milestones, not app version numbers.

## Other recommended priorities

### 1. Drop Island — collect files across folders

An editor needs a clip, a voice-over and a logo from three folders. Today Stash accepts files and lets people drag one entry out, including a group of files dropped together. Separate drops remain separate entries.

- **First step** — Let people select several file entries in Stash and drag them together into an app that accepts files. Show the file count and let them clear the selection.
- **Success check** — Three separate drops become one drag. A repeated file appears once. Cancelling keeps the selection and leaves the originals untouched.
- **Defer** — A permanent floating tray, ZIP creation and batch renaming.

### 2. Mizu Spaces — restore a desktop with one click

Someone arranging a desktop for recording wants to hide the to-do widget and move a shelf, then return to work. My Setups saves appearance and widget choices, but leaves monitor-specific positions alone.

- **First step** — Extend My Setups with optional local layouts. Remember shelf positions and sizes, widget positions and which widgets are visible. Allow individual widgets to be hidden. Keep device-specific layout data out of shared Setup Cards.
- **Success check** — Switch from Work to Recording and back without manual rearrangement. If a monitor is missing, keep items reachable and preserve the saved arrangement for its return.
- **Defer** — Automatic switching by app, time or device. Start with manual switching so the desktop never changes unexpectedly.

### 3. Window Groups — bring open windows back into place

After a call, an editor wants ShutDaCut on the main screen and Explorer and reference material on the second. Spaces controls Mizu’s own desktop elements. Window Groups would position application windows.

- **First step** — Save the placement of selected open windows and restore it on demand. Skip missing or ambiguous windows and report what was skipped.
- **Success check** — Restore a group without moving unrelated windows, launching duplicate apps or placing a window off-screen. Offer Undo.
- **Defer** — Reopening projects, documents and browser tabs. Validate window matching and mixed display scaling before expanding scope.

## Other candidates from the original roadmap

Original idea numbers are included for reference. Drop Island was #7, Mizu Spaces was #1 and Window Groups was #8.

| Idea | Recommendation | When to revisit |
| --- | --- | --- |
| 2. Living Worlds | Keep the current reactive wallpapers. | A new scene adds useful context and meets idle and battery targets. |
| 3. Smart Dock | Keep pinned apps in predictable positions. | Users regularly need the same app-specific action and a shortcut would save steps. |
| 4. Companion 2.0 | In development above. | Review the first release before adding more behavior. |
| 5. Desktop Designer | Fold individual widget visibility and saved layouts into Spaces. Keep the existing drag, resize, snap, lock and reset controls. | People still struggle to arrange the desktop or recover from accidental moves. Test Undo first. |
| 6. Theme Creator | Continue using Theme Studio and Setup Cards. | Creators identify a specific customization they cannot save or share today. |
| 9. Interactive Corners | Defer new pointer gestures. | A frequent action benefits from a corner shortcut without accidental triggers. |
| 10. Community Gallery | Keep direct Setup Card sharing. | Demand for discovery justifies hosting, moderation and maintenance. |

## Before selecting a feature for release

- Identify a recurring task and the steps the feature removes.
- Check whether an existing control can solve it with fewer changes.
- Test the smallest useful version with a real workflow and check idle resource use.
- Record completed behavior in [CHANGELOG.md](CHANGELOG.md). Keep proposals here until implemented.
