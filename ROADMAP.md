# Mizu roadmap

Updated 1 January 2027 · Planning after 1.0.10

Mizu should save people time, keep the desktop predictable and bring a little personality to everyday tasks. Preserve its visual style and lightweight native Rust architecture. Prefer existing controls and event-driven behavior that stays idle when unused.

The three priorities below are recommendations. No release dates or versions are assigned. The two Pill preferences for seconds and paused media are already implemented and listed in the [1.0.10 changelog](CHANGELOG.md#1010).

## Recommended priorities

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
| 4. Companion 2.0 | Explore optional reminders before adding personalities or accessories. | A reminder helps without repeating an existing notification. |
| 5. Desktop Designer | Fold individual widget visibility and saved layouts into Spaces. Keep the existing drag, resize, snap, lock and reset controls. | People still struggle to arrange the desktop or recover from accidental moves. Test Undo first. |
| 6. Theme Creator | Continue using Theme Studio and Setup Cards. | Creators identify a specific customization they cannot save or share today. |
| 9. Interactive Corners | Defer new pointer gestures. | A frequent action benefits from a corner shortcut without accidental triggers. |
| 10. Community Gallery | Keep direct Setup Card sharing. | Demand for discovery justifies hosting, moderation and maintenance. |

## Before selecting a feature for release

- Identify a recurring task and the steps the feature removes.
- Check whether an existing control can solve it with fewer changes.
- Test the smallest useful version with a real workflow and check idle resource use.
- Record completed behavior in [CHANGELOG.md](CHANGELOG.md). Keep proposals here until implemented.
