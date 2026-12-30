<p align="center">
  <img src="brand/og-banner.png" width="100%" alt="Mizu — Liquid-Glass Dock & Living Desktop for Windows 11">
</p>

<h1 align="center">Mizu</h1>

<p align="center">
  <strong>Liquid-Glass Dock & Living Desktop for Windows 11.</strong><br>
  A native Rust shell with handcrafted themes, living wallpapers, desktop companions, and a floating glass pill — with zero Electron overhead.
</p>

<p align="center">
  <a href="https://github.com/theshubzworld/Mizu/releases/latest"><strong>Download Latest (v1.0.0)</strong></a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="#licence">GPL-3.0</a>
</p>

---

## Highlights

Mizu replaces the Windows 11 taskbar, Start menu, Alt+Tab switcher, and quick settings with a single native Rust binary rendered directly on the Windows DirectComposition compositor.

- **Theme Studio (16 Themes + Live Hover Preview)** — Hover any preset to preview instantly on your live desktop: *Liquid Light*, *Liquid Dark*, *Frameless Air*, *Aurora Frost*, *Sage Spine*, *Sunset Ribbons*, *Aurora Pills*, *Velvet Cards*, *Sakura Dew*, *Ghibli Sky*, *Matcha Milk*, *Starlight Chibi*, *Dewdrop Moss*, *Honeycomb Sun*, *Firefly Hollow*, and *Petal Canopy*.
- **Smart Living Wallpapers** — Audio-reactive, theme-aware, time-of-day GPU wallpapers rendered directly behind your desktop icons.
- **Desktop Companion** — Animated companion that walks along your dock or climbs the top rim, dances to live music beats, and reacts to alerts.
- **Desktop Shelf & Widgets** — Floating glass shelf panels on your desktop that snap cleanly and automatically clear horizontal or vertical docks.
- **Setup Cards & Share Codes** — Export or import your look in one click with visual PNG Setup Cards, `MIZU1:` share codes (also imports legacy `SMOOTH1:` codes), or full `.toml` backups.
- **Per-App Firewall Blocker** — Toggle outbound Windows Defender Firewall blocks for running network apps right from Settings.
- **Floating Islands & Live Pill** — Multi-monitor bars (bottom, top, left, or right), dynamic pill for music with live spectrum & lyrics, timers, notifications, login-code extraction, screenshots, clipboard history (`Win+V` with OCR & QR codes), AI plan usage rings, and 40 languages (including RTL).
- **Taskbar-Safe Watchdog** — A tiny separate `--watch` guard restores your Windows taskbar and desktop icons automatically if Mizu ever exits or crashes.

---

## Download & Install

Grab the latest release from [GitHub Releases](https://github.com/theshubzworld/Mizu/releases/latest):

| File | Best For |
|---|---|
| **`Mizu-Setup-1.0.0.exe`** | Recommended Windows installer — installs to `%LOCALAPPDATA%\Programs\Mizu`, creates Start Menu & optional Desktop / Startup shortcuts, and registers clean Add/Remove Programs uninstall. |
| **`mizu.exe`** | Standalone portable executable (also used by Mizu's built-in one-click updater). |

### CLI Options (`mizu.exe`)

```powershell
mizu.exe --try        # Run beside the Windows taskbar (nothing hidden, no keys taken)
mizu.exe              # Start Mizu (or open Settings if already running)
mizu.exe --install    # Copy to %LOCALAPPDATA%\Programs\Mizu with Start Menu shortcut
mizu.exe --quit       # Cleanly stop Mizu and restore the Windows taskbar
mizu.exe --restore    # Emergency restore of the Windows taskbar and desktop icons
mizu.exe --uninstall  # Remove installed copy and shortcuts
```

### Migrating from Smooth

If you previously used Smooth, Mizu automatically copies your existing settings (`config.toml`, `setups.json`, `todo.json`, `events.json`, `screen.json`, `stash.json`) from `%LOCALAPPDATA%\Smooth` into `%LOCALAPPDATA%\Mizu` on first launch — without deleting your original Smooth folder.

---

## SHA-256 Verification (`v1.0.0`)

Verify your download in PowerShell before running:

```powershell
Get-FileHash .\Mizu-Setup-1.0.0.exe -Algorithm SHA256
Get-FileHash .\mizu.exe -Algorithm SHA256
```

```text
c3bf6c76c5b4e2d2f8e21b0d879e7a28cf052faf70cca94f9e85a0f3aa10b611  Mizu-Setup-1.0.0.exe
8778aabc1eef7531fc1c1819095c06e03077add56b122dcc1b722a76eca71018  mizu.exe
```

> **Note on Windows SmartScreen / Defender:** Mizu is unsigned open-source software and installs a keyboard hook for `Win`, `Alt+Tab`, and `Win+V` shortcuts. Always verify the SHA-256 hash above against the [GitHub Release](https://github.com/theshubzworld/Mizu/releases/tag/v1.0.0), or build from source below.

---

## Building from Source

Requirements: Windows 11 (x64 or ARM64), [Rust 1.90+](https://rustup.rs), and Visual Studio C++ Build Tools.

```powershell
cargo test --workspace
cargo build --release -p smooth-shell
# Output binary: target\release\mizu.exe
```

To build the Windows Setup Installer (requires NSIS `makensis.exe`):

```powershell
makensis installer\mizu.nsi
# Output installer: out\Mizu-Setup-1.0.0.exe
```

---

## Privacy

- **Zero telemetry, zero accounts.** Everything stays locally in `%LOCALAPPDATA%\Mizu`.
- **Optional network calls only:**
  - **Update check** (toggleable in *Settings → About*): checks [GitHub Releases](https://github.com/theshubzworld/Mizu/releases) for newer versions and verifies SHA-256 digests before updating.
  - **Weather** (when enabled): queries [Open-Meteo](https://open-meteo.com).
  - **Lyrics** (when enabled): queries [LRCLIB](https://lrclib.net) with song title and artist.
  - **GitHub / ICS / custom AI limit URLs**: only contacted if you explicitly configure them.

---

## Architecture

| Crate | Responsibility |
|---|---|
| [`crates/motion`](crates/motion) | Interruptible spring physics |
| [`crates/shapes`](crates/shapes) | Color spaces, wallpaper palette extraction, geometry |
| [`crates/compose`](crates/compose) | Direct2D / DirectComposition liquid glass, shadows, and typography |
| [`crates/core`](crates/core) | Platform-independent state, themes, layouts, presets, and i18n (40 languages) |
| [`crates/platform`](crates/platform) | Win32 windows, audio, media, notifications, firewall/network, taskbar |
| [`crates/shell`](crates/shell) | The `mizu.exe` desktop shell application |

---

## Licence & Attribution

Mizu is free software licensed under the [GNU General Public License v3.0](LICENSE).  
`motion`, `shapes`, and `compose` remain dual-licensed under MIT / Apache-2.0.

**Based on [Smooth](https://github.com/fursonek/smooth)** by Smooth contributors.  
Weather data by [Open-Meteo](https://open-meteo.com) (CC BY 4.0).

Mizu is an independent project by **Shubz World**, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
