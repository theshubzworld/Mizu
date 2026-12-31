//! Curated one-click theme studio presets (Glassmorphism, Anime Cute Minimal, and Living Miniature World).
//! Supports instant live hover preview across the entire desktop, bar, shelves, and widgets.
use crate::color::{rgb, Color};
use crate::config::{Config, DesktopGlass, DesktopShelfStyle, Glass, Gradient, LivingWall, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemePreset {
    LiquidLight,
    LiquidDark,
    FramelessAir,
    AuroraFrost,
    SageSpine,
    SunsetRibbons,
    AuroraPills,
    VelvetCards,
    SakuraDew,
    GhibliSky,
    MatchaMilk,
    StarlightChibi,
    DewdropMoss,
    HoneycombSun,
    FireflyHollow,
    PetalCanopy,
    BlackHole,
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeSpec {
    pub preset: ThemePreset,
    pub name: &'static str,
    pub dark: bool,
    /// Visual miniature swatch backdrop `[top_left, bottom_right]` + vivid accent dot.
    pub swatch: [Color; 2],
    pub accent_swatch: Color,
    pub theme: Theme,
    pub glass: Glass,
    pub gradient: Gradient,
    pub blur: f32,
    pub tint: f32,
    pub accent: &'static str,
    pub desktop_glass: DesktopGlass,
    pub desktop_fill: f32,
    pub dim_idle: bool,
    /// Optional signature left-side desktop shelf / hover rail style bundled with this theme.
    pub shelf_style: Option<DesktopShelfStyle>,
}

impl ThemePreset {
    pub const ALL: [ThemePreset; 17] = [
        Self::LiquidLight,
        Self::LiquidDark,
        Self::FramelessAir,
        Self::AuroraFrost,
        Self::SageSpine,
        Self::SunsetRibbons,
        Self::AuroraPills,
        Self::VelvetCards,
        Self::SakuraDew,
        Self::GhibliSky,
        Self::MatchaMilk,
        Self::StarlightChibi,
        Self::DewdropMoss,
        Self::HoneycombSun,
        Self::FireflyHollow,
        Self::PetalCanopy,
        Self::BlackHole,
    ];

    pub fn spec(self) -> ThemeSpec {
        match self {
            Self::LiquidLight => ThemeSpec {
                preset: self,
                name: "Liquid Light",
                dark: false,
                swatch: [rgb(0xeaf5ff), rgb(0xfdf2ff)],
                accent_swatch: rgb(0x38bdf8),
                theme: Theme::Light,
                glass: Glass::Live,
                gradient: Gradient::Accent,
                blur: 0.45,
                tint: 0.18,
                accent: "",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.18,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::WaterDroplets),
            },
            Self::LiquidDark => ThemeSpec {
                preset: self,
                name: "Liquid Dark",
                dark: true,
                swatch: [rgb(0x1b2234), rgb(0x10131d)],
                accent_swatch: rgb(0x60a5fa),
                theme: Theme::Dark,
                glass: Glass::Live,
                gradient: Gradient::Midnight,
                blur: 0.55,
                tint: 0.24,
                accent: "",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.22,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::NeonBlade),
            },
            Self::FramelessAir => ThemeSpec {
                preset: self,
                name: "Frameless Air",
                dark: false,
                swatch: [rgb(0xdcfce7), rgb(0xe0f2fe)],
                accent_swatch: rgb(0x22c55e),
                theme: Theme::Auto,
                glass: Glass::Live,
                gradient: Gradient::Accent,
                blur: 0.35,
                tint: 0.22,
                accent: "",
                desktop_glass: DesktopGlass::Clear,
                desktop_fill: 0.0,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::EdgeNotch),
            },
            Self::AuroraFrost => ThemeSpec {
                preset: self,
                name: "Aurora Frost",
                dark: true,
                swatch: [rgb(0x1e2952), rgb(0x134e4a)],
                accent_swatch: rgb(0x2dd4bf),
                theme: Theme::Dark,
                glass: Glass::Gradient,
                gradient: Gradient::Aurora,
                blur: 0.65,
                tint: 0.34,
                accent: "#2dd4bf",
                desktop_glass: DesktopGlass::Frosted,
                desktop_fill: 0.34,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::AuroraGlass),
            },
            Self::SageSpine => ThemeSpec {
                preset: self,
                name: "Sage Spine",
                dark: true,
                swatch: [rgb(0x28363c), rgb(0x4b5c58)],
                accent_swatch: rgb(0x60a5fa),
                theme: Theme::Dark,
                glass: Glass::Gradient,
                gradient: Gradient::Forest,
                blur: 0.62,
                tint: 0.32,
                accent: "#60a5fa",
                desktop_glass: DesktopGlass::Frosted,
                desktop_fill: 0.36,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::Spine),
            },
            Self::SunsetRibbons => ThemeSpec {
                preset: self,
                name: "Sunset Ribbons",
                dark: false,
                swatch: [rgb(0xfde6c4), rgb(0xe5c39c)],
                accent_swatch: rgb(0xea580c),
                theme: Theme::Light,
                glass: Glass::Gradient,
                gradient: Gradient::Sunset,
                blur: 0.56,
                tint: 0.28,
                accent: "#ea580c",
                desktop_glass: DesktopGlass::Frosted,
                desktop_fill: 0.38,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::Ribbons),
            },
            Self::AuroraPills => ThemeSpec {
                preset: self,
                name: "Aurora Pills",
                dark: true,
                swatch: [rgb(0x131733), rgb(0x1c3a5e)],
                accent_swatch: rgb(0x38bdf8),
                theme: Theme::Dark,
                glass: Glass::Gradient,
                gradient: Gradient::Aurora,
                blur: 0.68,
                tint: 0.28,
                accent: "#38bdf8",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.26,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::Pills),
            },
            Self::VelvetCards => ThemeSpec {
                preset: self,
                name: "Velvet Cards",
                dark: true,
                swatch: [rgb(0x1f2235), rgb(0x312e52)],
                accent_swatch: rgb(0xa78bfa),
                theme: Theme::Dark,
                glass: Glass::Gradient,
                gradient: Gradient::Slate,
                blur: 0.58,
                tint: 0.36,
                accent: "#a78bfa",
                desktop_glass: DesktopGlass::Frosted,
                desktop_fill: 0.38,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::HaloRings),
            },
            Self::SakuraDew => ThemeSpec {
                preset: self,
                name: "Sakura Dew",
                dark: false,
                swatch: [rgb(0xffdce9), rgb(0xfff1f5)],
                accent_swatch: rgb(0xf472b6),
                theme: Theme::Light,
                glass: Glass::Gradient,
                gradient: Gradient::Sakura,
                blur: 0.58,
                tint: 0.24,
                accent: "#f472b6",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.22,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::KoiGlow),
            },
            Self::GhibliSky => ThemeSpec {
                preset: self,
                name: "Ghibli Sky",
                dark: false,
                swatch: [rgb(0xc8ecff), rgb(0xdff9ec)],
                accent_swatch: rgb(0x0ea5e9),
                theme: Theme::Light,
                glass: Glass::Gradient,
                gradient: Gradient::Sky,
                blur: 0.52,
                tint: 0.22,
                accent: "#0ea5e9",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.22,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::LiquidWave),
            },
            Self::MatchaMilk => ThemeSpec {
                preset: self,
                name: "Matcha Milk",
                dark: false,
                swatch: [rgb(0xdcf2de), rgb(0xf9f6e8)],
                accent_swatch: rgb(0x52b788),
                theme: Theme::Light,
                glass: Glass::Gradient,
                gradient: Gradient::Matcha,
                blur: 0.48,
                tint: 0.30,
                accent: "#52b788",
                desktop_glass: DesktopGlass::Frosted,
                desktop_fill: 0.30,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::PaperLantern),
            },
            Self::StarlightChibi => ThemeSpec {
                preset: self,
                name: "Starlight Chibi",
                dark: true,
                swatch: [rgb(0x2d1b4e), rgb(0x1b2447)],
                accent_swatch: rgb(0xc084fc),
                theme: Theme::Dark,
                glass: Glass::Gradient,
                gradient: Gradient::Starlight,
                blur: 0.65,
                tint: 0.30,
                accent: "#c084fc",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.28,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::AngleGlow),
            },
            Self::DewdropMoss => ThemeSpec {
                preset: self,
                name: "Dewdrop Moss",
                dark: false,
                swatch: [rgb(0xc6f6d5), rgb(0xe6fffa)],
                accent_swatch: rgb(0x22c55e),
                theme: Theme::Light,
                glass: Glass::Gradient,
                gradient: Gradient::Moss,
                blur: 0.45,
                tint: 0.20,
                accent: "#22c55e",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.18,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::BentoGrid),
            },
            Self::HoneycombSun => ThemeSpec {
                preset: self,
                name: "Honeycomb Sun",
                dark: false,
                swatch: [rgb(0xfef0c7), rgb(0xfde68a)],
                accent_swatch: rgb(0xf59e0b),
                theme: Theme::Light,
                glass: Glass::Gradient,
                gradient: Gradient::Honey,
                blur: 0.48,
                tint: 0.24,
                accent: "#f59e0b",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.22,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::Bracket),
            },
            Self::FireflyHollow => ThemeSpec {
                preset: self,
                name: "Firefly Hollow",
                dark: true,
                swatch: [rgb(0x10291e), rgb(0x1a2614)],
                accent_swatch: rgb(0xa3e635),
                theme: Theme::Dark,
                glass: Glass::Gradient,
                gradient: Gradient::Firefly,
                blur: 0.58,
                tint: 0.28,
                accent: "#a3e635",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.26,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::OrigamiFold),
            },
            Self::BlackHole => ThemeSpec {
                preset: self,
                name: "Black Hole",
                dark: true,
                swatch: [rgb(0x080812), rgb(0x1d1e42)],
                accent_swatch: rgb(0xffbc79),
                theme: Theme::Dark,
                glass: Glass::Gradient,
                gradient: Gradient::Eclipse,
                blur: 0.66,
                tint: 0.40,
                accent: "#ffbc79",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.34,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::EventHorizon),
            },
            Self::PetalCanopy => ThemeSpec {
                preset: self,
                name: "Petal Canopy",
                dark: false,
                swatch: [rgb(0xf5d0fe), rgb(0xe0f2fe)],
                accent_swatch: rgb(0xd946ef),
                theme: Theme::Light,
                glass: Glass::Gradient,
                gradient: Gradient::Petal,
                blur: 0.50,
                tint: 0.20,
                accent: "#d946ef",
                desktop_glass: DesktopGlass::Liquid,
                desktop_fill: 0.20,
                dim_idle: false,
                shelf_style: Some(DesktopShelfStyle::Docked),
            },
        }
    }

    /// Applies this preset's glass, palette, and desktop translucency settings onto `cfg`.
    pub fn apply(self, cfg: &mut Config) {
        let s = self.spec();
        cfg.look.theme = s.theme;
        cfg.look.glass = s.glass;
        cfg.look.gradient = s.gradient;
        cfg.look.blur = s.blur;
        cfg.look.tint = s.tint;
        cfg.look.accent = s.accent.into();
        cfg.desktop.glass_style = s.desktop_glass;
        cfg.desktop.glass_fill = s.desktop_fill;
        cfg.desktop.dim_idle = s.dim_idle;
        cfg.desktop.opacity = 1.0;
        if let Some(style) = s.shelf_style {
            cfg.desktop.shelves = true;
            cfg.desktop.shelf_style = style;
        }
    }

    pub fn current(cfg: &Config) -> Option<Self> {
        Self::ALL.iter().copied().find(|preset| preset.matches(cfg))
    }

    /// Relative tempo, elasticity multiplier and depth of the background.
    pub fn motion(self) -> (i8, f32, f32) {
        match self {
            Self::LiquidLight => (4, 1.08, 0.92),
            Self::LiquidDark => (-10, 0.81, 0.72),
            Self::FramelessAir => (13, 0.90, 1.12),
            Self::AuroraFrost => (-6, 0.86, 1.03),
            Self::SageSpine => (-7, 0.72, 0.62),
            Self::SunsetRibbons => (2, 1.04, 1.14),
            Self::AuroraPills => (10, 1.18, 0.84),
            Self::VelvetCards => (-9, 0.68, 0.84),
            Self::SakuraDew => (-5, 0.92, 1.08),
            Self::GhibliSky => (-3, 0.84, 1.22),
            Self::MatchaMilk => (-12, 0.64, 0.6),
            Self::StarlightChibi => (12, 1.30, 1.1),
            Self::DewdropMoss => (-8, 0.89, 0.82),
            Self::HoneycombSun => (8, 1.02, 0.87),
            Self::FireflyHollow => (-4, 0.82, 1.16),
            Self::BlackHole => (-9, 0.72, 1.24),
            Self::PetalCanopy => (-2, 0.98, 1.18),
        }
    }

    /// Returns `true` when `cfg` currently matches this preset (independent of customized sidebar layout).
    pub fn matches(self, cfg: &Config) -> bool {
        let s = self.spec();
        cfg.look.theme == s.theme
            && cfg.look.glass == s.glass
            && (s.glass != Glass::Gradient || cfg.look.gradient == s.gradient)
            && cfg.look.accent.eq_ignore_ascii_case(s.accent)
            && cfg.desktop.glass_style == s.desktop_glass
            && (cfg.look.tint - s.tint).abs() < 0.03
            && (cfg.desktop.glass_fill - s.desktop_fill).abs() < 0.03
    }

    /// Curated Smart Living Wallpaper paired with this theme when `wall_kind == LivingWall::Auto`.
    pub fn default_wall(self) -> LivingWall {
        match self {
            Self::AuroraFrost | Self::AuroraPills => LivingWall::Aurora,
            Self::HoneycombSun | Self::FireflyHollow | Self::PetalCanopy => LivingWall::Meadow,
            Self::BlackHole => LivingWall::BlackHole,
            Self::DewdropMoss => LivingWall::MushroomGrove,
            Self::SakuraDew => LivingWall::SakuraSpirit,
            Self::GhibliSky => LivingWall::StarlitSwing,
            Self::SunsetRibbons => LivingWall::CoastalTrain,
            Self::MatchaMilk => LivingWall::KoiPond,
            Self::StarlightChibi => LivingWall::TwilightRooftop,
            Self::LiquidDark | Self::SageSpine => LivingWall::Horizon,
            Self::VelvetCards => LivingWall::Constellation,
            Self::LiquidLight | Self::FramelessAir => LivingWall::Caustics,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_preset_applies_and_matches_cleanly() {
        for preset in ThemePreset::ALL {
            let mut cfg = Config::default();
            preset.apply(&mut cfg);
            cfg.repair();
            assert_eq!(ThemePreset::current(&cfg), Some(preset));
            assert!(preset.matches(&cfg), "{preset:?} did not match after apply + repair");
        }
    }
}
