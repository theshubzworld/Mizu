//! Universal shareable Smooth setups with strict security verification:
//! - ComfyUI-style **JSON embedded inside a PNG** (`tEXt` chunk `smooth_setup`)
//! - Copy-paste **`SMOOTH1:...` Share Codes** (URL-safe Base64 JSON)
//! - Privacy-safe sanitization (never exports name, city, GitHub, calendars, AI sources, pins, or local paths)
//! - Anti-malware / anti-polyglot verification: size caps, strict PNG CRC32 & post-IEND trailing-byte rejection,
//!   `deny_unknown_fields`, BiDi/control-char/script/UNC-path rejection, and full `.toml` backup validation.
use crate::config::{Backing, CompanionCfg, Config, DesktopGlass, DesktopShelfStyle, DesktopSort, DiskShows, Edge, Hide, Island, LivingWall, Look, WallColorMode, WallMusicMode};
use serde::{Deserialize, Serialize};

/// PNG `tEXt` chunk keyword storing the embedded JSON setup (ComfyUI-style).
pub const PNG_KEY: &str = "smooth_setup";
/// Prefix for copy-pasteable share codes (also accepts legacy `SMOOTH1:` codes on import).
pub const CODE_PREFIX: &str = "MIZU1:";
const LEGACY_CODE_PREFIX: &str = "SMOOTH1:";

/// Hard safety caps to prevent memory exhaustion / DoS / hidden binaries.
pub const MAX_IMPORT_FILE_BYTES: u64 = 4 * 1024 * 1024; // 4 MB max file
pub const MAX_PRESET_JSON_BYTES: usize = 32 * 1024; // 32 KB max JSON preset
pub const MAX_BACKUP_TOML_BYTES: usize = 256 * 1024; // 256 KB max TOML backup

/// Specific reason an untrusted setup or backup was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectReason {
    FileTooLarge,
    PayloadTooLarge,
    TrailingPngData,
    CorruptPngChecksum,
    DuplicateChunk,
    UnsupportedVersion,
    InvalidSchema,
    UnsafeTextOrPath,
    UnsafeUrlOrNetworkPath,
    InvalidValues,
    NotASmoothSetup,
}

impl RejectReason {
    pub fn message(self) -> &'static str {
        match self {
            Self::FileTooLarge => "File exceeds 4 MB safety limit",
            Self::PayloadTooLarge => "Setup data exceeds safety size limit",
            Self::TrailingPngData => "Rejected: hidden trailing data after PNG end",
            Self::CorruptPngChecksum => "Rejected: corrupted or tampered PNG checksum",
            Self::DuplicateChunk => "Rejected: duplicate setup chunks inside PNG",
            Self::UnsupportedVersion => "Unsupported setup version",
            Self::InvalidSchema => "Rejected: unexpected or malformed setup fields",
            Self::UnsafeTextOrPath => "Rejected: suspicious characters, script, or path detected",
            Self::UnsafeUrlOrNetworkPath => "Rejected: unsafe URL or network UNC path detected",
            Self::InvalidValues => "Rejected: out-of-range or invalid setting values",
            Self::NotASmoothSetup => "Pick a Mizu Setup Card PNG or .toml backup",
        }
    }
}

/// Legacy v0.6 bar style values mapped to `Backing` on import so older Setup Cards stay compatible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum LegacyBarStyle {
    Adaptive,
    Docked,
    Floating,
    Islands,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum LegacyAdaptive {
    Maximised,
    AnyApp,
}

/// Shareable bar layout & styling (strips PC-specific pins, custom icon paths, and hidden apps).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShareBar {
    pub edge: Edge,
    pub backing: Backing,
    pub distance: f32,
    pub order: Vec<Island>,
    pub left: Vec<Island>,
    pub right: Vec<Island>,
    pub floating_panels: bool,
    pub hide: Hide,
    pub icon_size: f32,
    pub magnify: bool,
    pub labels: bool,
    pub disk: DiskShows,
    #[serde(default, skip_serializing)]
    style: Option<LegacyBarStyle>,
    #[serde(default, skip_serializing)]
    adaptive_on: Option<LegacyAdaptive>,
    #[serde(default, skip_serializing)]
    docked_shadow: Option<bool>,
}

impl Default for ShareBar {
    fn default() -> Self {
        let b = crate::config::Bar::default();
        Self {
            edge: b.edge,
            backing: b.backing,
            distance: b.distance,
            order: b.order,
            left: b.left,
            right: b.right,
            floating_panels: b.floating_panels,
            hide: b.hide,
            icon_size: b.icon_size,
            magnify: b.magnify,
            labels: b.labels,
            disk: b.disk,
            style: None,
            adaptive_on: None,
            docked_shadow: None,
        }
    }
}

/// Shareable desktop visual styling (strips local hidden paths and monitor-specific pixel boxes).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShareDesktop {
    pub shelves: bool,
    pub shelf_style: DesktopShelfStyle,
    pub wall_kind: LivingWall,
    pub wall_color: WallColorMode,
    pub wall_speed: f32,
    pub wall_density: f32,
    pub wall_music: WallMusicMode,
    pub wall_weather: bool,
    pub wall_parallax: bool,
    pub widgets: bool,
    pub system_widget: bool,
    pub todo_widget: bool,
    pub recycle_bin: bool,
    pub dim_idle: bool,
    pub opacity: f32,
    pub glass_style: DesktopGlass,
    pub glass_fill: f32,
    pub compact_widgets: bool,
    pub sort: DesktopSort,
}

impl Default for ShareDesktop {
    fn default() -> Self {
        let d = crate::config::DesktopCfg::default();
        Self {
            shelves: d.shelves,
            shelf_style: d.shelf_style,
            wall_kind: d.wall_kind,
            wall_color: d.wall_color,
            wall_speed: d.wall_speed,
            wall_density: d.wall_density,
            wall_music: d.wall_music,
            wall_weather: d.wall_weather,
            wall_parallax: d.wall_parallax,
            widgets: d.widgets,
            system_widget: d.system_widget,
            todo_widget: d.todo_widget,
            recycle_bin: d.recycle_bin,
            dim_idle: d.dim_idle,
            opacity: d.opacity,
            glass_style: d.glass_style,
            glass_fill: d.glass_fill,
            compact_widgets: d.compact_widgets,
            sort: d.sort,
        }
    }
}

/// A sanitized, universally shareable Smooth setup preset.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SharePreset {
    pub version: u8,
    pub name: String,
    pub look: Look,
    pub bar: ShareBar,
    pub desktop: ShareDesktop,
    pub companion: CompanionCfg,
}

impl Default for SharePreset {
    fn default() -> Self {
        Self { version: 1, name: "Mizu Setup".into(), look: Look::default(), bar: ShareBar::default(), desktop: ShareDesktop::default(), companion: CompanionCfg::default() }
    }
}

/// A saved entry in the user's local `setups.json` library.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedSetup {
    pub id: u64,
    pub created: i64,
    pub preset: SharePreset,
}

/// Result of auto-detecting and security-verifying an imported file or clipboard snippet.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum ImportPayload {
    Preset(SharePreset),
    FullBackup(Config),
}

impl SharePreset {
    /// Capture only the universal, privacy-safe aesthetic/layout/companion settings from `cfg`.
    pub fn from_config(name: impl Into<String>, cfg: &Config) -> Self {
        let raw_name = name.into();
        let clean_name: String = raw_name.trim().chars().filter(|c| is_safe_label_char(*c)).take(40).collect();
        let name = if clean_name.is_empty() { Self::auto_name(cfg) } else { clean_name };
        Self {
            version: 1,
            name,
            look: cfg.look.clone(),
            bar: ShareBar {
                edge: cfg.bar.edge,
                backing: cfg.bar.backing,
                distance: cfg.bar.distance,
                order: cfg.bar.order.clone(),
                left: cfg.bar.left.clone(),
                right: cfg.bar.right.clone(),
                floating_panels: cfg.bar.floating_panels,
                hide: cfg.bar.hide,
                icon_size: cfg.bar.icon_size,
                magnify: cfg.bar.magnify,
                labels: cfg.bar.labels,
                disk: cfg.bar.disk,
                style: None,
                adaptive_on: None,
                docked_shadow: None,
            },
            desktop: ShareDesktop {
                shelves: cfg.desktop.shelves,
                shelf_style: cfg.desktop.shelf_style,
                wall_kind: cfg.desktop.wall_kind,
                wall_color: cfg.desktop.wall_color,
                wall_speed: cfg.desktop.wall_speed,
                wall_density: cfg.desktop.wall_density,
                wall_music: cfg.desktop.wall_music,
                wall_weather: cfg.desktop.wall_weather,
                wall_parallax: cfg.desktop.wall_parallax,
                widgets: cfg.desktop.widgets,
                system_widget: cfg.desktop.system_widget,
                todo_widget: cfg.desktop.todo_widget,
                recycle_bin: cfg.desktop.recycle_bin,
                dim_idle: cfg.desktop.dim_idle,
                opacity: cfg.desktop.opacity,
                glass_style: cfg.desktop.glass_style,
                glass_fill: cfg.desktop.glass_fill,
                compact_widgets: cfg.desktop.compact_widgets,
                sort: cfg.desktop.sort,
            },
            // A shared appearance must not opt somebody into personal reminders.
            companion: CompanionCfg { wellness: false, ..cfg.companion.clone() },
        }
    }

    /// Generate a friendly descriptive default name from the active theme & companion.
    pub fn auto_name(cfg: &Config) -> String {
        let theme = crate::themes::ThemePreset::ALL.iter().find(|t| t.matches(cfg)).map(|t| t.spec().name).unwrap_or("Custom");
        if cfg.companion.enabled {
            format!("{theme} {:?}", cfg.companion.kind)
        } else {
            format!("{theme} Setup")
        }
    }

    /// Strictly validate every field of an untrusted preset before accepting it.
    pub fn validate(&self) -> Result<(), RejectReason> {
        if self.version != 1 {
            return Err(RejectReason::UnsupportedVersion);
        }
        // Validate setup name: non-empty, <= 40 chars, printable safe chars only, no BiDi/control/script/path chars.
        if self.name.is_empty() || self.name.chars().count() > 40 || !self.name.chars().all(is_safe_label_char) || has_suspicious_token(&self.name) {
            return Err(RejectReason::UnsafeTextOrPath);
        }
        // Validate accent: empty, "windows", or exact #RRGGBB hex.
        let acc = self.look.accent.as_str();
        let acc_ok = acc.is_empty() || acc == "windows" || (acc.len() == 7 && acc.starts_with('#') && acc[1..].bytes().all(|b| b.is_ascii_hexdigit()));
        if !acc_ok {
            return Err(RejectReason::UnsafeTextOrPath);
        }
        // Validate font family: strictly plain safe font name (no paths, no .., no control/shell chars).
        let font = self.look.font.as_str();
        if font.len() > 48 || font.contains("..") || !font.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.')) {
            return Err(RejectReason::UnsafeTextOrPath);
        }
        // Validate all numeric settings are finite and within sane limits.
        let finite_in = |v: f32, lo: f32, hi: f32| v.is_finite() && (lo..=hi).contains(&v);
        if !finite_in(self.look.blur, 0.0, 1.0)
            || !finite_in(self.look.tint, 0.05, 1.0)
            || !finite_in(self.look.shadows, 0.0, 100.0)
            || !finite_in(self.look.corners, 0.0, 100.0)
            || !finite_in(self.bar.icon_size, 16.0, 48.0)
            || !finite_in(self.bar.distance, 0.0, 24.0)
            || !finite_in(self.desktop.opacity, 0.25, 1.0)
            || !finite_in(self.desktop.glass_fill, 0.0, 1.0)
            || !finite_in(self.desktop.wall_speed, 0.0, 1.0)
            || !finite_in(self.desktop.wall_density, 0.2, 1.0)
            || !finite_in(self.companion.size, 0.5, 2.5)
            || !finite_in(self.companion.dance_speed, 0.2, 2.5)
            || self.bar.order.len() > 16
            || self.bar.left.len() > 16
            || self.bar.right.len() > 16
        {
            return Err(RejectReason::InvalidValues);
        }
        Ok(())
    }

    /// Apply this preset onto `cfg` without disturbing any personal data, pins, or monitor layouts.
    pub fn apply(&self, cfg: &mut Config) {
        cfg.look = self.look.clone();
        cfg.bar.edge = self.bar.edge;
        cfg.bar.backing = match self.bar.style {
            Some(LegacyBarStyle::Docked | LegacyBarStyle::Floating) => Backing::Always,
            Some(LegacyBarStyle::Adaptive) => Backing::Filled,
            Some(LegacyBarStyle::Islands) => Backing::Off,
            None => self.bar.backing,
        };
        cfg.bar.distance = self.bar.distance;
        if !self.bar.order.is_empty() || !self.bar.left.is_empty() || !self.bar.right.is_empty() {
            cfg.bar.order = self.bar.order.clone();
            cfg.bar.left = self.bar.left.clone();
            cfg.bar.right = self.bar.right.clone();
        }
        cfg.bar.floating_panels = self.bar.floating_panels;
        cfg.bar.hide = self.bar.hide;
        cfg.bar.icon_size = self.bar.icon_size;
        cfg.bar.magnify = self.bar.magnify;
        cfg.bar.labels = self.bar.labels;
        cfg.bar.disk = self.bar.disk;

        cfg.desktop.shelves = self.desktop.shelves;
        cfg.desktop.shelf_style = self.desktop.shelf_style;
        cfg.desktop.wall_kind = self.desktop.wall_kind;
        cfg.desktop.wall_color = self.desktop.wall_color;
        cfg.desktop.wall_speed = self.desktop.wall_speed;
        cfg.desktop.wall_density = self.desktop.wall_density;
        cfg.desktop.wall_music = self.desktop.wall_music;
        cfg.desktop.wall_weather = self.desktop.wall_weather;
        cfg.desktop.wall_parallax = self.desktop.wall_parallax;
        cfg.desktop.widgets = self.desktop.widgets;
        cfg.desktop.system_widget = self.desktop.system_widget;
        cfg.desktop.todo_widget = self.desktop.todo_widget;
        cfg.desktop.recycle_bin = self.desktop.recycle_bin;
        cfg.desktop.dim_idle = self.desktop.dim_idle;
        cfg.desktop.opacity = self.desktop.opacity;
        cfg.desktop.glass_style = self.desktop.glass_style;
        cfg.desktop.glass_fill = self.desktop.glass_fill;
        cfg.desktop.compact_widgets = self.desktop.compact_widgets;
        cfg.desktop.sort = self.desktop.sort;

        cfg.companion = CompanionCfg { wellness: cfg.companion.wellness, ..self.companion.clone() };
        cfg.repair();
    }

    /// Encode as compact JSON for PNG `tEXt` embedding.
    pub fn to_json(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }

    /// Strictly parse and security-validate a preset JSON string.
    pub fn from_json_verified(s: &str) -> Result<Self, RejectReason> {
        if s.len() > MAX_PRESET_JSON_BYTES {
            return Err(RejectReason::PayloadTooLarge);
        }
        if contains_control_or_bidi(s) || has_suspicious_token(s) {
            return Err(RejectReason::UnsafeTextOrPath);
        }
        let p: SharePreset = serde_json::from_str(s).map_err(|_| RejectReason::InvalidSchema)?;
        p.validate()?;
        Ok(p)
    }

    /// Encode as a copy-pasteable `SMOOTH1:...` share code.
    pub fn to_code(&self) -> Option<String> {
        let json = self.to_json()?;
        Some(format!("{CODE_PREFIX}{}", b64url_encode(json.as_bytes())))
    }

    /// Strictly parse and verify a `MIZU1:...` or legacy `SMOOTH1:...` share code (tolerates surrounding chat text).
    pub fn from_code_verified(raw: &str) -> Result<Self, RejectReason> {
        let (start, plen) =
            raw.find(CODE_PREFIX).map(|i| (i, CODE_PREFIX.len())).or_else(|| raw.find(LEGACY_CODE_PREFIX).map(|i| (i, LEGACY_CODE_PREFIX.len()))).ok_or(RejectReason::NotASmoothSetup)?;
        let rest = &raw[start + plen..];
        let token: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        if token.is_empty() {
            return Err(RejectReason::NotASmoothSetup);
        }
        if token.len() > MAX_PRESET_JSON_BYTES * 2 {
            return Err(RejectReason::PayloadTooLarge);
        }
        let bytes = b64url_decode(&token).ok_or(RejectReason::InvalidSchema)?;
        if bytes.len() > MAX_PRESET_JSON_BYTES {
            return Err(RejectReason::PayloadTooLarge);
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| RejectReason::UnsafeTextOrPath)?;
        Self::from_json_verified(text)
    }
}

/// Auto-detect and strictly security-verify a Setup Card PNG, `SMOOTH1:...` code, JSON preset, or full `.toml` backup.
pub fn parse_any_verified(bytes: &[u8]) -> Result<ImportPayload, RejectReason> {
    if bytes.len() as u64 > MAX_IMPORT_FILE_BYTES {
        return Err(RejectReason::FileTooLarge);
    }
    if bytes.starts_with(PNG_SIG) {
        return png_extract_preset_verified(bytes).map(ImportPayload::Preset);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| RejectReason::UnsafeTextOrPath)?.trim();
    if text.contains(CODE_PREFIX) || text.contains(LEGACY_CODE_PREFIX) {
        return SharePreset::from_code_verified(text).map(ImportPayload::Preset);
    }
    if text.starts_with('{') {
        return SharePreset::from_json_verified(text).map(ImportPayload::Preset);
    }
    validate_and_parse_backup_toml(text).map(ImportPayload::FullBackup)
}

/// Strict security firewall for full `.toml` backups (blocks UNC/NTLM leaks, script URIs, control chars, unsafe paths).
fn validate_and_parse_backup_toml(text: &str) -> Result<Config, RejectReason> {
    if text.len() > MAX_BACKUP_TOML_BYTES {
        return Err(RejectReason::PayloadTooLarge);
    }
    if contains_control_or_bidi(text) {
        return Err(RejectReason::UnsafeTextOrPath);
    }
    let lower = text.to_ascii_lowercase();
    for bad in ["javascript:", "vbscript:", "file://", "ms-msdt:", "data:text/html", "powershell", "cmd.exe", "wscript", "cscript", "mshta", "rundll32", "regsvr32", "<script"] {
        if lower.contains(bad) {
            return Err(RejectReason::UnsafeTextOrPath);
        }
    }
    let tbl: toml::Table = text.parse().map_err(|_| RejectReason::NotASmoothSetup)?;
    let known = ["general", "look", "bar", "desktop", "companion", "switcher", "quick", "status", "pill", "home", "weather", "search", "alerts", "games", "feeds", "ai", "tools"];
    if !known.iter().any(|k| tbl.contains_key(*k)) {
        return Err(RejectReason::NotASmoothSetup);
    }
    let cfg = Config::parse(text);
    // Reject UNC network paths (\\server\share) and non-HTTPS URLs that could trigger outbound NTLM/SMB leaks.
    for path in cfg.bar.icons.values() {
        if !is_safe_local_image_path(path) {
            return Err(RejectReason::UnsafeUrlOrNetworkPath);
        }
    }
    for url in cfg.feeds.calendars.iter().chain(cfg.ai.sources.iter()) {
        if !is_safe_https_source(url) {
            return Err(RejectReason::UnsafeUrlOrNetworkPath);
        }
    }
    for p in cfg.desktop.hidden.iter().chain(cfg.games.exes.iter()).chain(cfg.bar.pins.iter().flatten()) {
        if p.starts_with(r"\\") || p.starts_with("//") || p.contains("..") {
            return Err(RejectReason::UnsafeUrlOrNetworkPath);
        }
    }
    Ok(cfg)
}

fn is_safe_label_char(c: char) -> bool {
    !c.is_control() && !is_bidi_char(c) && !matches!(c, '<' | '>' | ';' | '|' | '`' | '$' | '\\' | '/')
}

fn is_bidi_char(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}')
}

fn contains_control_or_bidi(s: &str) -> bool {
    s.chars().any(|c| is_bidi_char(c) || (c.is_control() && !matches!(c, '\t' | '\n' | '\r')))
}

fn has_suspicious_token(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    ["<script", "javascript:", "vbscript:", "powershell", "cmd.exe", "mshta", "rundll32", "\\\\", "file://"].iter().any(|k| l.contains(k))
}

fn is_safe_local_image_path(path: &str) -> bool {
    if path.is_empty() || path.len() > 260 || path.starts_with(r"\\") || path.starts_with("//") || path.contains("..") || path.contains("://") {
        return false;
    }
    let l = path.to_ascii_lowercase();
    [".png", ".ico", ".jpg", ".jpeg", ".webp", ".bmp"].iter().any(|ext| l.ends_with(ext))
}

fn is_safe_https_source(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.len() > 512 || t.starts_with(r"\\") || t.starts_with("//") || t.contains("..") {
        return false;
    }
    if let Some(rest) = t.strip_prefix("https://") {
        // Disallow credentials-in-URL (`user:pass@host`) and whitespace.
        let authority = rest.split('/').next().unwrap_or("");
        return !authority.is_empty() && !authority.contains('@') && !t.chars().any(char::is_whitespace);
    }
    false
}

// ---------------------------------------------------------------------------
// PNG `tEXt` chunk embedding & strict verified extraction (ComfyUI-style)
// ---------------------------------------------------------------------------

const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// Inject a `tEXt` chunk containing `smooth_setup\0<json>` right before `IEND`.
pub fn png_embed_preset(png: &[u8], preset: &SharePreset) -> Option<Vec<u8>> {
    let json = preset.to_json()?;
    png_embed_text(png, PNG_KEY, &json)
}

/// Strictly verify a PNG file (exact chunk structure, no trailing polyglot data after `IEND`,
/// exact IEEE CRC32 checksum, no duplicate `smooth_setup` chunks) and extract the verified `SharePreset`.
pub fn png_extract_preset_verified(png: &[u8]) -> Result<SharePreset, RejectReason> {
    if png.len() < 8 || &png[..8] != PNG_SIG {
        return Err(RejectReason::NotASmoothSetup);
    }
    let mut i = 8usize;
    let mut found: Option<String> = None;
    let mut saw_iend = false;
    while i + 12 <= png.len() {
        let len = u32::from_be_bytes(png[i..i + 4].try_into().map_err(|_| RejectReason::InvalidSchema)?) as usize;
        let kind = &png[i + 4..i + 8];
        let end = i.checked_add(12).and_then(|v| v.checked_add(len)).ok_or(RejectReason::InvalidSchema)?;
        if end > png.len() {
            return Err(RejectReason::InvalidSchema);
        }
        let data = &png[i + 8..i + 8 + len];
        let stored_crc = u32::from_be_bytes(png[end - 4..end].try_into().map_err(|_| RejectReason::InvalidSchema)?);

        if kind == b"tEXt" || kind == b"iTXt" {
            if let Some(nul) = data.iter().position(|&b| b == 0) {
                if &data[..nul] == PNG_KEY.as_bytes() {
                    if found.is_some() {
                        return Err(RejectReason::DuplicateChunk);
                    }
                    if crc32(kind, data) != stored_crc {
                        return Err(RejectReason::CorruptPngChecksum);
                    }
                    let text_bytes = if kind == b"tEXt" {
                        &data[nul + 1..]
                    } else {
                        if data.get(nul + 1) != Some(&0) {
                            return Err(RejectReason::InvalidSchema);
                        }
                        let rest = &data[nul + 3..];
                        let n1 = rest.iter().position(|&b| b == 0).ok_or(RejectReason::InvalidSchema)?;
                        let rest = &rest[n1 + 1..];
                        let n2 = rest.iter().position(|&b| b == 0).ok_or(RejectReason::InvalidSchema)?;
                        &rest[n2 + 1..]
                    };
                    if text_bytes.len() > MAX_PRESET_JSON_BYTES {
                        return Err(RejectReason::PayloadTooLarge);
                    }
                    let s = std::str::from_utf8(text_bytes).map_err(|_| RejectReason::UnsafeTextOrPath)?;
                    found = Some(s.to_string());
                }
            }
        }
        i = end;
        if kind == b"IEND" {
            if crc32(kind, data) != stored_crc {
                return Err(RejectReason::CorruptPngChecksum);
            }
            saw_iend = true;
            // Reject polyglot PNGs with hidden data/EXE/ZIP appended after IEND!
            if i != png.len() {
                return Err(RejectReason::TrailingPngData);
            }
            break;
        }
    }
    if !saw_iend {
        return Err(RejectReason::InvalidSchema);
    }
    let json = found.ok_or(RejectReason::NotASmoothSetup)?;
    SharePreset::from_json_verified(&json)
}

pub fn png_embed_text(png: &[u8], key: &str, value: &str) -> Option<Vec<u8>> {
    if png.len() < 8 || &png[..8] != PNG_SIG {
        return None;
    }
    let mut out = Vec::with_capacity(png.len() + key.len() + value.len() + 24);
    out.extend_from_slice(PNG_SIG);
    let mut i = 8usize;
    let mut inserted = false;
    while i + 12 <= png.len() {
        let len = u32::from_be_bytes(png[i..i + 4].try_into().ok()?) as usize;
        let kind = &png[i + 4..i + 8];
        let end = i.checked_add(12)?.checked_add(len)?;
        if end > png.len() {
            return None;
        }
        let is_same_key = kind == b"tEXt" && png[i + 8..i + 8 + len].starts_with(key.as_bytes()) && png.get(i + 8 + key.len()) == Some(&0);
        if kind == b"IEND" && !inserted {
            write_text_chunk(&mut out, key, value);
            inserted = true;
        }
        if !is_same_key {
            out.extend_from_slice(&png[i..end]);
        }
        i = end;
    }
    inserted.then_some(out)
}

fn write_text_chunk(out: &mut Vec<u8>, key: &str, value: &str) {
    let mut payload = Vec::with_capacity(key.len() + 1 + value.len());
    payload.extend_from_slice(key.as_bytes());
    payload.push(0);
    payload.extend_from_slice(value.as_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(b"tEXt");
    out.extend_from_slice(&payload);
    let crc = crc32(b"tEXt", &payload);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(kind: &[u8], data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in kind.iter().chain(data.iter()) {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

// ---------------------------------------------------------------------------
// Zero-dependency URL-safe Base64 (RFC 4648 §5, no padding)
// ---------------------------------------------------------------------------

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn b64url_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[((n >> 18) & 63) as usize] as char);
        out.push(B64[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64[((n >> 6) & 63) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(B64[(n & 63) as usize] as char);
        }
    }
    out
}

fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    let val = |b: u8| -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some((b - b'A') as u32),
            b'a'..=b'z' => Some((b - b'a' + 26) as u32),
            b'0'..=b'9' => Some((b - b'0' + 52) as u32),
            b'-' | b'+' => Some(62),
            b'_' | b'/' => Some(63),
            _ => None,
        }
    };
    let bytes: Vec<u8> = s.bytes().filter(|&b| b != b'=').collect();
    if bytes.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        out.push(((a << 2) | (b >> 4)) as u8);
        if chunk.len() > 2 {
            let c = val(chunk[2])?;
            out.push((((b & 15) << 4) | (c >> 2)) as u8);
            if chunk.len() > 3 {
                let d = val(chunk[3])?;
                out.push((((c & 3) << 6) | d) as u8);
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CompanionKind, Glass, Gradient, VideoBehavior};

    fn minimal_png() -> Vec<u8> {
        let mut png = Vec::new();
        png.extend_from_slice(PNG_SIG);
        let ihdr = [0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0];
        png.extend_from_slice(&(ihdr.len() as u32).to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&ihdr);
        png.extend_from_slice(&crc32(b"IHDR", &ihdr).to_be_bytes());
        png.extend_from_slice(&0u32.to_be_bytes());
        png.extend_from_slice(b"IEND");
        png.extend_from_slice(&crc32(b"IEND", &[]).to_be_bytes());
        png
    }

    #[test]
    fn share_code_and_png_embedding_round_trip_and_strip_private_data() {
        let mut cfg = Config::default();
        cfg.general.name = "Secret Name".into();
        cfg.feeds.github = "private-user".into();
        cfg.bar.pins = Some(vec!["personal-app".into()]);
        cfg.look.glass = Glass::Gradient;
        cfg.look.gradient = Gradient::Sakura;
        cfg.companion.kind = CompanionKind::Panda;
        cfg.companion.size = 1.45;
        cfg.companion.on_video = VideoBehavior::Nap;
        cfg.companion.wellness = true;

        let preset = SharePreset::from_config("Sakura Panda", &cfg);
        assert!(!preset.companion.wellness);
        let code = preset.to_code().unwrap();
        assert!(code.starts_with(CODE_PREFIX));
        let json = preset.to_json().unwrap();
        assert!(!json.contains("Secret Name"));
        assert!(!json.contains("private-user"));
        assert!(!json.contains("personal-app"));

        let decoded = SharePreset::from_code_verified(&format!("Check out my Smooth setup! {code}")).unwrap();
        assert_eq!(decoded, preset);

        let embedded = png_embed_preset(&minimal_png(), &preset).unwrap();
        let extracted = png_extract_preset_verified(&embedded).unwrap();
        assert_eq!(extracted, preset);

        assert_eq!(parse_any_verified(&embedded), Ok(ImportPayload::Preset(preset.clone())));
        assert_eq!(parse_any_verified(code.as_bytes()), Ok(ImportPayload::Preset(preset.clone())));

        let mut recipient = Config::default();
        recipient.general.name = "Friend".into();
        recipient.companion.wellness = true;
        recipient.bar.pins = Some(vec!["friend-app".into()]);
        extracted.apply(&mut recipient);
        assert!(recipient.companion.wellness);
        assert_eq!(recipient.general.name, "Friend");
        assert_eq!(recipient.bar.pins, Some(vec!["friend-app".into()]));
        assert_eq!(recipient.look.gradient, Gradient::Sakura);
        assert_eq!(recipient.companion.kind, CompanionKind::Panda);
        assert_eq!(recipient.companion.on_video, VideoBehavior::Nap);
    }

    #[test]
    fn rejects_polyglot_png_and_corrupted_crc() {
        let preset = SharePreset::from_config("Clean", &Config::default());
        let mut embedded = png_embed_preset(&minimal_png(), &preset).unwrap();
        // 1. Polyglot attack: append fake ZIP/EXE payload after IEND!
        let mut polyglot = embedded.clone();
        polyglot.extend_from_slice(b"PK\x03\x04evil_payload");
        assert_eq!(parse_any_verified(&polyglot), Err(RejectReason::TrailingPngData));

        // 2. Tampered CRC32 on the smooth_setup chunk!
        if let Some(pos) = embedded.windows(12).position(|w| w == b"smooth_setup") {
            embedded[pos + 16] ^= 0x01;
        }
        assert_eq!(parse_any_verified(&embedded), Err(RejectReason::CorruptPngChecksum));
    }

    #[test]
    fn rejects_fishy_unknown_fields_scripts_bidi_and_unc_ntlm_leaks() {
        // Unknown smuggled field in JSON preset
        let smuggled = r#"{"version":1,"name":"Test","evil_cmd":"calc.exe"}"#;
        assert_eq!(SharePreset::from_json_verified(smuggled), Err(RejectReason::InvalidSchema));

        // Script / shell / BiDi override in preset name or font
        let bad_name = r#"{"version":1,"name":"<script>alert(1)</script>"}"#;
        assert_eq!(SharePreset::from_json_verified(bad_name), Err(RejectReason::UnsafeTextOrPath));

        let bad_font = r#"{"version":1,"name":"Nice","look":{"font":"..\\..\\evil.ttf"}}"#;
        assert_eq!(SharePreset::from_json_verified(bad_font), Err(RejectReason::UnsafeTextOrPath));

        // UNC path in full TOML backup (SMB/NTLM credential theft vector)
        let unc_toml = "[bar.icons]\napp = \"\\\\\\\\evil.example\\\\share\\\\leak.ico\"\n";
        assert_eq!(parse_any_verified(unc_toml.as_bytes()), Err(RejectReason::UnsafeUrlOrNetworkPath));

        // Plain HTTP / credentialed URL in TOML calendar feed
        let bad_url = "[feeds]\ncalendars = [\"http://evil.example/cal.ics\"]\n";
        assert_eq!(parse_any_verified(bad_url.as_bytes()), Err(RejectReason::UnsafeUrlOrNetworkPath));

        // PowerShell command smuggled inside TOML
        let ps_toml = "[general]\nname = \"powershell -enc AAAA\"\n";
        assert_eq!(parse_any_verified(ps_toml.as_bytes()), Err(RejectReason::UnsafeTextOrPath));
    }

    #[test]
    fn imports_legacy_v06_preset_and_maps_bar_style() {
        let v06_json = r#"{"version":1,"name":"Sakura v0.6","look":{"theme":"light","glass":"gradient","gradient":"sakura","blur":0.7,"tint":0.35},"bar":{"edge":"bottom","style":"docked","adaptive_on":"any-app","docked_shadow":false,"icon_size":28.0},"companion":{"enabled":true,"kind":"cat"}}"#;
        let preset = SharePreset::from_json_verified(v06_json).unwrap();
        let mut cfg = Config::default();
        preset.apply(&mut cfg);
        assert_eq!(cfg.bar.backing, Backing::Always);
        assert_eq!(cfg.look.gradient, Gradient::Sakura);
        assert_eq!(cfg.companion.kind, CompanionKind::Cat);
    }

    #[test]
    fn full_toml_backup_parses_via_parse_any_verified() {
        let mut cfg = Config::default();
        cfg.general.name = "My PC".into();
        cfg.companion.kind = CompanionKind::Astro;
        let text = toml::to_string_pretty(&cfg).unwrap();
        match parse_any_verified(text.as_bytes()) {
            Ok(ImportPayload::FullBackup(loaded)) => {
                assert_eq!(loaded.general.name, "My PC");
                assert_eq!(loaded.companion.kind, CompanionKind::Astro);
            }
            other => panic!("expected FullBackup, got {other:?}"),
        }
    }
}
