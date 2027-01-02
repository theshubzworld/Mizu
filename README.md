<div align="center">

<img src="brand/og-banner.png" alt="Mizu — Liquid-Glass Dock & Living Desktop for Windows 11" width="100%">

<br>

### Dock. Theme. Live. Flow.

**Free, native Rust liquid-glass dock & living desktop for Windows 11.** Zero Electron, zero telemetry, zero accounts.

<br>

<a href="https://github.com/theshubzworld/Mizu/releases/latest"><img src="https://img.shields.io/badge/%E2%AC%87%20Download-Windows%2011-0ea5e9?style=for-the-badge" alt="Download for Windows 11"></a>&nbsp;
<a href="https://theshubzworld.github.io/Mizu/"><img src="https://img.shields.io/badge/%F0%9F%8C%90%20Website-theshubzworld.github.io%2FMizu-181920?style=for-the-badge" alt="Mizu Website"></a>&nbsp;
<a href="https://discord.gg/pazYhfvaf"><img src="https://img.shields.io/badge/Discord-Join%20Mizu-826BF4?style=for-the-badge&logo=discord&logoColor=white" alt="Join Mizu on Discord"></a>&nbsp;
<a href="https://buymeacoffee.com/shubzworld"><img src="https://img.shields.io/badge/%E2%98%95%20Buy%20Me%20a%20Coffee-Support%20Mizu-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=181920" alt="Buy Me a Coffee"></a>

<br>

[![Latest release](https://img.shields.io/github/v/release/theshubzworld/Mizu?style=flat-square&color=181920&label=release)](https://github.com/theshubzworld/Mizu/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/theshubzworld/Mizu/total?style=flat-square&color=0ea5e9)](https://github.com/theshubzworld/Mizu/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2011-0284c7?style=flat-square)](https://github.com/theshubzworld/Mizu/releases)
[![Built with](https://img.shields.io/badge/Rust%20%2B%20DirectComposition-181920?style=flat-square)](#-building-from-source)
[![License](https://img.shields.io/badge/license-GPL--3.0-10b981?style=flat-square)](LICENSE)
[![PRs welcome](https://img.shields.io/badge/PRs-welcome-f43f5e?style=flat-square)](https://github.com/theshubzworld/Mizu/issues)

<br>

[**Why Mizu**](#-why-mizu) ·
[**Quick start**](#-quick-start) ·
[**Features**](#-features) ·
[**Theme Studio**](#-theme-studio--17-themes--smart-living-wallpapers) ·
[**Shortcuts**](#-keyboard--mouse-shortcuts) ·
[**Privacy**](#-privacy-by-design) ·
[**Build**](#-building-from-source) ·
[**Changelog**](CHANGELOG.md) · [**License**](#-licence--attribution)

</div>

---

## ✨ Why Mizu

Mizu replaces the Windows 11 taskbar, Start menu, Alt+Tab switcher, and quick settings with a single **~5 MB native Rust binary** drawn directly by Windows DirectComposition. No browser engine, no DLL injection, no admin rights, and a tiny separate `--watch` process that automatically brings your Windows taskbar back if anything ever exits.

<p align="center">
  <img src="docs/assets/shot-themes.jpg" alt="Mizu Theme Studio — 17 live-preview themes in Black Hole Eclipse glass" width="49%">
  <img src="docs/assets/shot-home.jpg" alt="Mizu Aurora Frost — Home panel, living silk waves, and liquid-glass dock" width="49%">
</p>
<p align="center">
  <img src="docs/assets/shot-bar.png" alt="Mizu Black Hole liquid-glass dock with new glass M Start button" width="100%">
</p>

---

## 🚀 Quick start

1. Download **[`Mizu-Setup-1.0.12.exe` (2.33 MB)](https://github.com/theshubzworld/Mizu/releases/download/v1.0.12/Mizu-Setup-1.0.12.exe)** for a clean per-user Windows install, or grab standalone **[`mizu.exe` (4.96 MB)](https://github.com/theshubzworld/Mizu/releases/download/v1.0.12/mizu.exe)** from the [latest release](https://github.com/theshubzworld/Mizu/releases/latest).
2. Want a risk-free test first? Run `mizu.exe --try` to launch Mizu beside your normal Windows taskbar without hiding anything or taking any hotkeys.
3. Open **Settings → Appearance** and hover across the **17 Theme Studio presets** to preview your desktop live.

> **Upgrading from Smooth?** Mizu automatically copies your existing `config.toml`, `setups.json`, `todo.json`, `events.json`, `screen.json`, and `stash.json` from `%LOCALAPPDATA%\Smooth` into `%LOCALAPPDATA%\Mizu` on first launch — without deleting your original folder.

<details>
<summary>Verify SHA-256 checksums for unsigned v1.0.12 binaries</summary>

In PowerShell, run `Get-FileHash .\Mizu-Setup-1.0.12.exe -Algorithm SHA256` (or `.\mizu.exe`) and compare against the published hashes below:

```text
6ae33431b1d4c9808293062204ea7feaea6eba173e358ef96e7712eccef76e58  Mizu-Setup-1.0.12.exe
4a61d546c87b65b4658e71bba4aafab647cda0c3b69d2bd0cd7c5ceebc4e89cd  mizu.exe
```

Mizu is unsigned open-source software and registers an optional keyboard hook for `Win`, `Alt+Tab`, and `Win+V` shortcuts, which some heuristic scanners flag. Always verify the SHA-256 hash or build directly from source.

</details>

<details>
<summary>CLI commands (mizu.exe)</summary>

| Command | Action |
| --- | --- |
| `mizu.exe --try` | Start beside the Windows taskbar (nothing hidden, no keys taken) |
| `mizu.exe` | Start Mizu, or open Settings if already running |
| `mizu.exe --install` | Copy to `%LOCALAPPDATA%\Programs\Mizu` with Start Menu shortcut |
| `mizu.exe --quit` | Cleanly stop Mizu and restore the Windows taskbar |
| `mizu.exe --restore` | Emergency restore of the Windows taskbar and desktop icons |
| `mizu.exe --uninstall` | Remove installed copy and shortcuts |
| `mizu.exe --version` | Print installed Mizu version |

</details>

---

## 🧰 Features

| What you want to do | How Mizu helps |
| --- | --- |
| 🎨 **Restyle your whole desktop** | Hover any of **17 handcrafted themes** in Theme Studio for a live desktop preview, with fine controls for blur, tint, shadows, and corner radius. |
| 🌊 **Animate your wallpaper** | Switch on **Smart Living Wallpapers** for GPU-composited art that reacts to your active theme, album art, time of day, and a live 5-band audio visualizer. |
| 🐾 **Add life to your dock** | Enable the **Desktop Companion** to patrol your dock or top rim, bounce to music beats, and react to incoming notifications. |
| 🧩 **Organize desktop widgets** | Pin glass **Desktop Shelf** widgets that snap cleanly and automatically clear horizontal or vertical docks. |
| 💊 **Control everything from one pill** | Track now-playing music with synced lyrics, timers, notifications, screenshot fly-ins, login codes, and quick file drops in the center pill. |
| 📋 **Supercharge your clipboard** | Press `Win+V` for encrypted clipboard history with image previews, offline text extraction (OCR), and instant QR codes for links. |
| 🛡️ **Share setups & block noisy apps** | Export/import PNG **Setup Cards**, `MIZU1:` codes (legacy `SMOOTH1:` supported), full `.toml` backups, and one-click per-app Windows Firewall outbound blocks. |
| 🌍 **Use on every screen & language** | Place bars on bottom, top, left, or right across multi-monitor setups in **40 languages** (including full RTL Arabic & Persian mirroring). |
| 🔒 **Never lose your taskbar** | A separate `<1 MB` `--watch` watchdog restores your Windows taskbar and desktop icons automatically on quit, kill, or crash. |

---

## 🎨 Theme Studio — 17 Themes + Smart Living Wallpapers

Open **Settings → Appearance** and move your cursor across the gallery — Mizu previews each look live on your desktop without restarting or breaking app icons.

**Black Hole** pairs Eclipse glass and amber highlights with a moving accretion disk. Choose **Settings → Desktop → Match theme** to follow the preset, or select **Black Hole** there to keep its star field with any other theme.

Cards lift immediately. Hold the pointer over a card for 80 ms to preview its theme, then click to keep it. A short grace period lets you cross the gaps between cards without resetting the desktop.

Choose **Instant**, **Calm**, **Fluid** (default) or **Playful** under **Settings → Appearance → Motion**. Adjust speed and spring strength there. **Settings → Desktop** contains wallpaper motion intensity and parallax depth. Choose **Match theme** for the paired scenes and effects.

<p align="center">
  <img src="docs/assets/themes/black-hole.jpg" alt="Black Hole with Eclipse glass, an amber accretion disk and a violet star field" width="100%">
  <img src="docs/assets/themes-all-16.jpg" alt="The original 16 Mizu themes with Smart Living Wallpapers" width="100%">
</p>

[**Hover & explore all 17 themes full-screen on the Mizu Website →**](https://theshubzworld.github.io/Mizu/#themes)

<details>
<summary>See all 17 built-in themes</summary>

| Light & Pastel | Dark & Atmospheric |
| --- | --- |
| `Liquid Light` | `Liquid Dark` |
| `Frameless Air` | `Aurora Frost` |
| `Sunset Ribbons` | `Sage Spine` |
| `Sakura Dew` | `Aurora Pills` |
| `Ghibli Sky` | `Velvet Cards` |
| `Matcha Milk` | `Starlight Chibi` |
| `Dewdrop Moss` | `Firefly Hollow` |
| `Honeycomb Sun` | `Petal Canopy` |
| | `Black Hole` |

</details>

---

## ⌨️ Keyboard & mouse shortcuts

| Shortcut | Action |
| :-- | :-- |
| `Win` or `Ctrl+Esc` | Open categorized Start & instant search (apps, files, Steam, Windows tools, math, timers, web) |
| `Win+V` | Encrypted clipboard history (`Ctrl+P` pin, `Ctrl+Tab` filter images/text/files) |
| `Alt+Tab` | Live window switcher (type to filter, number to jump, `Delete`/`Ctrl+W` to close) |
| `Win+A` / `Win+N` | Quick settings (Wi-Fi, Bluetooth batteries, brightness, USB eject) / Notifications |
| `Win+Ctrl+V` | Per-app volume mixer and audio output switcher |
| `Win+1`…`9` | Focus app on bar (`+Shift` opens a new window) |
| `Win+X` | Windows power tools, Terminal, and session actions (`Shift+Restart` for Windows Recovery) |
| Scroll over pill / status | Adjust volume (or switch virtual desktops) |
| Drag window preview card | Move that window directly — including across monitors |

*Every shortcut can be handed back to Windows individually under **Settings → Shortcuts**.*

---

## 🔒 Privacy by design

- **Zero telemetry, zero accounts.** All config, notes, and encrypted clipboard items stay locally in `%LOCALAPPDATA%\Mizu`.
- **Optional network features only:**
  - **Update check** (toggleable in *Settings → About*): checks [GitHub Releases](https://github.com/theshubzworld/Mizu/releases) and verifies SHA-256 digests before applying any update.
  - **Weather** (when enabled): queries [Open-Meteo](https://open-meteo.com).
  - **Lyrics** (when enabled): queries [LRCLIB](https://lrclib.net) with song title and artist.
  - **GitHub / ICS / custom AI plan limit URLs**: contacted only if you configure them yourself.

---

## 🛠️ Building from source

### Prerequisites
- Windows 11 (x64 or ARM64)
- [Rust 1.90+](https://rustup.rs) + Visual Studio C++ Build Tools
- Optional: NSIS (`makensis.exe`) to compile the Windows Setup Installer

```powershell
git clone https://github.com/theshubzworld/Mizu.git
cd Mizu
cargo test --workspace
cargo build --release -p smooth-shell
# Standalone binary: target\release\mizu.exe

# Optional Windows installer:
makensis /DVERSION=1.0.12 installer\mizu.nsi
# Setup executable: out\Mizu-Setup-1.0.12.exe
```

<details>
<summary>Workspace crate map</summary>

| Crate | Responsibility |
| --- | --- |
| [`crates/motion`](crates/motion) | Interruptible spring physics |
| [`crates/shapes`](crates/shapes) | Color spaces, wallpaper palette extraction, geometry |
| [`crates/compose`](crates/compose) | Direct2D / DirectComposition glass, shadows, and typography |
| [`crates/core`](crates/core) | Platform-independent state, themes, layouts, presets, and 40-language i18n |
| [`crates/platform`](crates/platform) | Win32 windows, audio, media, notifications, firewall, taskbar |
| [`crates/shell`](crates/shell) | The `mizu.exe` desktop shell binary |

</details>

---

## 📄 Licence & Attribution

Mizu is free software licensed under the **[GNU General Public License v3.0](LICENSE)** (including Mizu's built-in themes, Smart Living Wallpapers, Desktop Shelf, and Desktop Companion implementations).  
`motion`, `shapes`, and `compose` remain dual-licensed under MIT / Apache-2.0.

**Based on [Smooth](https://github.com/fursonek/smooth)** by Smooth contributors.  
Weather data by [Open-Meteo](https://open-meteo.com) (CC BY 4.0).

**Brand & Artwork:** The **Mizu** name, liquid-glass `M` icon, and eclipse banner are owned by **[Shubz World](https://github.com/theshubzworld)** and are not licensed under GPL-3.0. Forks are welcome to reuse and modify the code under GPL-3.0, provided they rebrand with their own name and logo.

Mizu is an independent project by **[Shubz World](https://github.com/theshubzworld)**, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
