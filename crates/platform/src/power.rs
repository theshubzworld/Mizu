//! Battery, power modes and plans, screen brightness.
use crate::Post;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::OnceLock;
use windows::core::*;
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::SystemServices::{GUID_POWERSCHEME_PERSONALITY, NO_SUBGROUP_GUID};
use windows::Win32::System::IO::DeviceIoControl;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
    /// Positive battery-side charge rate, when the driver provides it.
    pub charge_mw: Option<u32>,
    pub plugged: bool,
    pub source_known: bool,
    pub saver: bool,
    pub minutes: Option<u32>,
}
pub fn battery() -> Option<Battery> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).ok()? };
    let rate = if s.ACLineStatus == 1 && s.BatteryFlag & 8 != 0 && s.BatteryLifePercent < 100 {
        let mut info = SYSTEM_BATTERY_STATE::default();
        let ok = unsafe { CallNtPowerInformation(SystemBatteryState, None, 0, Some(std::ptr::addr_of_mut!(info).cast()), size_of::<SYSTEM_BATTERY_STATE>() as u32) };
        (ok.is_ok() && info.BatteryPresent && info.AcOnLine).then_some(if info.Charging && !info.Discharging { info.Rate as i32 } else { 0 })
    } else {
        None
    };
    battery_reading(s, rate)
}

fn battery_reading(s: SYSTEM_POWER_STATUS, rate: Option<i32>) -> Option<Battery> {
    // A zero rate can also mean a discharge-only sensor. Use neutral "Plugged in"
    // in that case, without inferring a vendor charge limit.
    let charging = s.ACLineStatus == 1 && s.BatteryFlag & 8 != 0 && s.BatteryLifePercent < 100 && rate.is_none_or(|mw| mw > 0);
    // 128: no battery; 255: unknown.
    (s.BatteryFlag & 128 == 0 && s.BatteryFlag != 255 && s.BatteryLifePercent <= 100).then_some(Battery {
        percent: s.BatteryLifePercent,
        charging,
        charge_mw: rate.filter(|_| charging).map(|mw| mw as u32),
        plugged: s.ACLineStatus == 1,
        source_known: matches!(s.ACLineStatus, 0 | 1),
        saver: s.SystemStatusFlag == 1,
        minutes: (s.ACLineStatus == 0 && s.BatteryLifeTime != u32::MAX).then_some(s.BatteryLifeTime.div_ceil(60).max(1)),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Efficiency,
    Balanced,
    Performance,
}
const EFFICIENCY: GUID = GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a);
const BETTER: GUID = GUID::from_u128(0x3af9b8d9_7c97_431d_ad78_34a8bfea439f);
const BEST: GUID = GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238);

fn powrprof(name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    static DLL: OnceLock<Option<isize>> = OnceLock::new();
    let h = (*DLL.get_or_init(|| unsafe { LoadLibraryExW(w!("powrprof.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok().map(|h| h.0 as isize) }))?;
    unsafe { GetProcAddress(HMODULE(h as _), name) }
}
type Read = unsafe extern "system" fn(*mut GUID) -> u32;
type Write = unsafe extern "system" fn(*const GUID) -> u32;
/// Bind a control to the source it represents even if the charger changes mid-click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Plugged,
    Battery,
    Current,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modes {
    Separate { plugged: Mode, battery: Mode },
    Single(Mode),
}
impl Modes {
    pub fn get(self, source: Source) -> Option<Mode> {
        match (self, source) {
            (Self::Separate { plugged, .. }, Source::Plugged) => Some(plugged),
            (Self::Separate { battery, .. }, Source::Battery) => Some(battery),
            (Self::Single(m), Source::Current) => Some(m),
            _ => None,
        }
    }
    pub fn active(self, ac: Option<bool>) -> Option<Mode> {
        match self {
            Self::Single(m) => Some(m),
            Self::Separate { plugged, battery } => Some(if ac? { plugged } else { battery }),
        }
    }
}

fn functions(source: Source) -> Option<(Read, Write)> {
    let pair = |(get, set)| unsafe {
        Some((std::mem::transmute::<unsafe extern "system" fn() -> isize, Read>(powrprof(get)?), std::mem::transmute::<unsafe extern "system" fn() -> isize, Write>(powrprof(set)?)))
    };
    match source {
        Source::Plugged => pair((s!("PowerGetUserConfiguredACPowerMode"), s!("PowerSetUserConfiguredACPowerMode"))),
        Source::Battery => pair((s!("PowerGetUserConfiguredDCPowerMode"), s!("PowerSetUserConfiguredDCPowerMode"))),
        Source::Current => {
            let set = s!("PowerSetActiveOverlayScheme");
            [s!("PowerGetActualOverlayScheme"), s!("PowerGetEffectiveOverlayScheme")].into_iter().find_map(|get| pair((get, set)))
        }
    }
}

fn read_mode(source: Source) -> Option<Mode> {
    read_overlay(functions(source)?.0)
}

// The effective overlay can differ from the stored AC/DC preferences.
// Keep this read-only and independent of the plan's friendly name.
fn effective_mode() -> Option<Mode> {
    let get = powrprof(s!("PowerGetEffectiveOverlayScheme"))?;
    read_overlay(unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, Read>(get) })
}

fn read_overlay(read: Read) -> Option<Mode> {
    let mut g = GUID::zeroed();
    if unsafe { read(&mut g) } != 0 {
        return None;
    }
    match g {
        EFFICIENCY => Some(Mode::Efficiency),
        BEST | BETTER => Some(Mode::Performance),
        g if g == GUID::zeroed() => Some(Mode::Balanced),
        _ => None,
    }
}

fn modes() -> Option<Modes> {
    if !has_modes(&active_plan()?) {
        return None;
    }
    let mut s = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.BatteryFlag & 128 == 0 {
        if let (Some(plugged), Some(battery)) = (read_mode(Source::Plugged), read_mode(Source::Battery)) {
            return Some(Modes::Separate { plugged, battery });
        }
    }
    read_mode(Source::Current).map(Modes::Single)
}

pub fn mode() -> Option<Mode> {
    modes()?.active(ac_plugged())
}
fn set_mode(source: Source, m: Mode) -> bool {
    let g = match m {
        Mode::Efficiency => EFFICIENCY,
        Mode::Balanced => GUID::zeroed(),
        Mode::Performance => BEST,
    };
    functions(source).is_some_and(|(_, write)| unsafe { write(&g) == 0 })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub id: u128,
    pub name: String,
    pub active: bool,
}
fn active_plan() -> Option<GUID> {
    unsafe {
        let mut p = std::ptr::null_mut();
        if PowerGetActiveScheme(None, &mut p).is_err() || p.is_null() {
            return None;
        }
        let g = *p;
        let _ = LocalFree(Some(HLOCAL(p as _)));
        Some(g)
    }
}
/// Every plan is of one of three kinds, also those of its maker: saving, fast or balanced. Only the last has modes, but
/// asked for the mode of another one Windows says "balanced".
fn has_modes(plan: &GUID) -> bool {
    let mut kind = 2;
    let _ = unsafe { PowerReadACValueIndex(None, Some(plan), Some(&NO_SUBGROUP_GUID), Some(&GUID_POWERSCHEME_PERSONALITY), &mut kind) };
    kind == 2
}
pub fn plans() -> Vec<Plan> {
    unsafe {
        let active = active_plan();
        let mut out = vec![];
        for i in 0.. {
            let (mut g, mut n) = (GUID::zeroed(), 16u32);
            if PowerEnumerate(None, None, None, ACCESS_SCHEME, i, Some(&mut g as *mut _ as _), &mut n).is_err() {
                break;
            }
            let (mut b, mut n) = ([0u16; 256], 512u32);
            if PowerReadFriendlyName(None, Some(&g), None, None, Some(b.as_mut_ptr() as _), &mut n).is_ok() {
                out.push(Plan { id: g.to_u128(), name: crate::util::text(&b), active: Some(g) == active });
            }
        }
        out
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    Refresh,
    Mode(Source, Mode),
    Plan(u128),
}

#[derive(Debug)]
pub struct Schemes {
    pub modes: Option<Modes>,
    pub effective: Option<Mode>,
    pub plans: Vec<Plan>,
    /// Refreshes never dismiss a failure. The next confirmed choice does.
    pub applied: Option<bool>,
}

impl Schemes {
    fn confirmed(&self, pick: Pick) -> bool {
        match pick {
            Pick::Refresh => true,
            Pick::Mode(source, m) => self.modes.and_then(|ms| ms.get(source)) == Some(m),
            Pick::Plan(id) => self.plans.iter().any(|p| p.id == id && p.active),
        }
    }
}

/// Run Windows calls off the UI thread. Always report the read-back, including
/// after a rejected write. A queued refresh must not swallow a write result.
pub fn schemes(post: Post<Schemes>) -> Sender<Pick> {
    let (tx, rx) = channel::<Pick>();
    crate::util::thread("schemes", move || {
        while let Ok(first) = rx.recv() {
            let mut requested = Vec::new();
            for pick in std::iter::once(first).chain(rx.try_iter()) {
                if pick == Pick::Refresh {
                    continue;
                }
                // Coalesce rapid clicks on the same selector before calling Windows.
                requested.retain(|old| !matches!((*old, pick), (Pick::Plan(_), Pick::Plan(_)))
                    && !matches!((*old, pick), (Pick::Mode(a, _), Pick::Mode(b, _)) if a == b));
                requested.push(pick);
            }
            let mut ok = true;
            for &pick in &requested {
                ok &= match pick {
                    Pick::Refresh => true,
                    Pick::Mode(source, m) => set_mode(source, m),
                    Pick::Plan(id) => unsafe { PowerSetActiveScheme(None, Some(&GUID::from_u128(id))).is_ok() },
                };
            }
            let modes = modes();
            let effective = modes.and_then(|_| effective_mode());
            let mut now = Schemes { modes, effective, plans: plans(), applied: None };
            if !requested.is_empty() {
                now.applied = Some(ok && requested.iter().all(|&p| now.confirmed(p)));
            }
            post(now);
        }
    });
    tx
}

/// One screen whose brightness can be changed, 0–1.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub monitor: isize,
    pub level: f32,
}
#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Refresh,
    Set(isize, f32),
}

const QUERY: u32 = 0x23_0498;
const SET: u32 = 0x23_049C;
fn ac_plugged() -> Option<bool> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).ok()? };
    match s.ACLineStatus {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}
fn panel_level(b: [u8; 3], plugged: Option<bool>) -> f32 {
    let raw = match b[0] {
        1 => b[1],
        2 => b[2],
        _ => {
            if plugged == Some(false) {
                b[2]
            } else {
                b[1]
            }
        }
    };
    raw.min(100) as f32 / 100.0
}
/// The laptop's own panel.
fn panel(set: Option<f32>) -> Option<f32> {
    unsafe {
        let h = CreateFileW(w!(r"\\.\LCD"), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok()?;
        let mut n = 0u32;
        let r = if let Some(v) = set {
            let v = v.clamp(0.0, 1.0);
            let p = (v * 100.0).round() as u8;
            let b = [3u8, p, p];
            DeviceIoControl(h, SET, Some(b.as_ptr() as _), 3, None, 0, Some(&mut n), None).ok().map(|_| v)
        } else {
            let mut b = [0u8; 3];
            DeviceIoControl(h, QUERY, None, 0, Some(b.as_mut_ptr() as _), 3, Some(&mut n), None).ok().filter(|_| n == 3).map(|_| panel_level(b, ac_plugged()))
        };
        let _ = CloseHandle(h);
        r
    }
}
thread_local! {
    /// The darkest and the brightest of the monitors that were asked.
    static RANGES: std::cell::RefCell<std::collections::HashMap<isize, (u32, u32)>> = Default::default();
}
/// A monitor on a cable, through DDC/CI. Each call takes tens of milliseconds.
fn external(id: isize, set: Option<f32>) -> Option<f32> {
    unsafe {
        let m = HMONITOR(id as _);
        let mut n = 0;
        GetNumberOfPhysicalMonitorsFromHMONITOR(m, &mut n).ok()?;
        let mut v = vec![PHYSICAL_MONITOR::default(); n as usize];
        GetPhysicalMonitorsFromHMONITOR(m, &mut v).ok()?;
        let mut out = None;
        for p in &v {
            let h = p.hPhysicalMonitor;
            // While a slider is dragged there is no time to ask again. Two monitors that show the same can differ.
            let known = RANGES.with_borrow(|r| r.get(&id).copied()).filter(|_| v.len() == 1);
            if let Some((x, (lo, hi))) = set.zip(known) {
                if SetMonitorBrightness(h, lo + ((hi - lo) as f32 * x).round() as u32) != 0 {
                    out = set;
                    continue;
                }
            }
            let (mut lo, mut now, mut hi) = (0, 0, 0);
            if GetMonitorBrightness(h, &mut lo, &mut now, &mut hi) != 0 && hi > lo {
                out = Some((now.saturating_sub(lo)) as f32 / (hi - lo) as f32);
                RANGES.with_borrow_mut(|r| r.insert(id, (lo, hi)));
                if let Some(x) = set {
                    SetMonitorBrightness(h, lo + ((hi - lo) as f32 * x).round() as u32);
                    out = set;
                }
            }
        }
        let _ = DestroyPhysicalMonitors(&v);
        out
    }
}

/// Is a screen wired into the computer itself, going by how Windows says it is connected?
fn built_in(t: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY) -> bool {
    [DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED].contains(&t)
}
/// The names (`\\.\DISPLAY1`) of the screens in use that are built in. `None` when Windows does not say.
fn built_in_names() -> Option<Vec<String>> {
    unsafe {
        let (mut np, mut nm) = (0, 0);
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm).ok().ok()?;
        let (mut paths, mut modes) = (vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize], vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize]);
        QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut np, paths.as_mut_ptr(), &mut nm, modes.as_mut_ptr(), None).ok().ok()?;
        paths.truncate(np as usize);
        let mut out = vec![];
        for p in paths.iter().filter(|p| built_in(p.targetInfo.outputTechnology)) {
            let mut n = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            n.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            n.header.size = size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
            n.header.adapterId = p.sourceInfo.adapterId;
            n.header.id = p.sourceInfo.id;
            if DisplayConfigGetDeviceInfo(&mut n.header) == 0 {
                out.push(crate::util::text(&n.viewGdiDeviceName));
            }
        }
        Some(out)
    }
}
/// The monitor that is the laptop's own panel. It need not be the main one: with a big screen on the desk it seldom is.
fn own_panel(all: &[crate::util::Monitor], names: Option<&[String]>) -> Option<isize> {
    match names {
        Some(n) => all.iter().find(|m| n.contains(&m.name)).map(|m| m.id),
        None => all.iter().find(|m| m.primary || all.len() == 1).map(|m| m.id),
    }
}

/// Windows counts the brightness of ordinary content on an HDR screen in thousandths of 80 nits.
/// Its own slider has a hundred steps, from 80 to 480 nits.
const DIMMEST: u32 = 1000;
const STEP: u32 = 50;
fn level_of(white: u32) -> f32 {
    (white.saturating_sub(DIMMEST) as f32 / STEP as f32 / 100.0).min(1.0)
}
fn white_of(level: f32) -> u32 {
    DIMMEST + STEP * (level.clamp(0.0, 1.0) * 100.0).round() as u32
}

/// `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2`, which tells HDR from a wide range of colours.
#[repr(C)]
struct ColorInfo {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    flags: u32,
    encoding: u32,
    bits: u32,
    mode: u32,
}
#[repr(C)]
struct SetWhite {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    white: u32,
    last: u8,
}
const COLOR_INFO: i32 = 15;
const HDR: u32 = 2;
/// Not documented, though Twinkle Tray uses it too. So the answer is always checked.
const SET_WHITE: i32 = 0xFFFF_FFEE_u32 as i32;
static REFUSED: AtomicBool = AtomicBool::new(false);

fn header<T>(kind: i32, t: &DISPLAYCONFIG_PATH_TARGET_INFO) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
    DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(kind), size: size_of::<T>() as u32, adapterId: t.adapterId, id: t.id }
}
/// Whether a target shows HDR right now. Versions of Windows without the newer question only know "advanced colour".
fn shows_hdr(t: &DISPLAYCONFIG_PATH_TARGET_INFO) -> bool {
    unsafe {
        let mut c = ColorInfo { header: header::<ColorInfo>(COLOR_INFO, t), flags: 0, encoding: 0, bits: 0, mode: 0 };
        if DisplayConfigGetDeviceInfo(&mut c.header) == 0 {
            return c.mode == HDR;
        }
        let kind = DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO.0;
        let mut c = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO { header: header::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>(kind, t), ..Default::default() };
        DisplayConfigGetDeviceInfo(&mut c.header) == 0 && c.Anonymous.value & 2 != 0
    }
}
/// Which picture goes to which screen.
fn paths() -> Vec<DISPLAYCONFIG_PATH_INFO> {
    unsafe {
        let (mut n, mut k) = (0, 0);
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n, &mut k) != ERROR_SUCCESS {
            return vec![];
        }
        let (mut paths, mut modes) = (vec![DISPLAYCONFIG_PATH_INFO::default(); n as usize], vec![DISPLAYCONFIG_MODE_INFO::default(); k as usize]);
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut n, paths.as_mut_ptr(), &mut k, modes.as_mut_ptr(), None) != ERROR_SUCCESS {
            return vec![];
        }
        paths.truncate(n as usize);
        paths
    }
}
/// Do two screens show the same picture, as a laptop and a projector do?
pub fn duplicated() -> bool {
    let paths = paths();
    let source = |p: &DISPLAYCONFIG_PATH_INFO| (p.sourceInfo.adapterId.HighPart, p.sourceInfo.adapterId.LowPart, p.sourceInfo.id);
    paths.iter().enumerate().any(|(i, p)| paths[..i].iter().any(|q| source(q) == source(p)))
}
/// The targets behind a screen on a cable that shows HDR; more than one when it is duplicated.
fn hdr_targets(m: isize) -> Vec<DISPLAYCONFIG_PATH_TARGET_INFO> {
    let Some(screen) = crate::util::monitors().into_iter().find(|s| s.id == m) else { return vec![] };
    let paths = paths();
    unsafe {
        let here = |p: &DISPLAYCONFIG_PATH_INFO| {
            let header = DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                adapterId: p.sourceInfo.adapterId,
                id: p.sourceInfo.id,
            };
            let mut s = DISPLAYCONFIG_SOURCE_DEVICE_NAME { header, ..Default::default() };
            DisplayConfigGetDeviceInfo(&mut s.header) == 0 && crate::util::text(&s.viewGdiDeviceName) == screen.name
        };
        // The panel of a laptop keeps its own brightness, with HDR too.
        paths.iter().filter(|p| here(p)).map(|p| p.targetInfo).filter(|t| !built_in(t.outputTechnology) && shows_hdr(t)).collect()
    }
}
/// A screen that shows HDR. Some of them take a brightness over the cable and then do nothing with it, so
/// this is the one Windows has for ordinary content, as in Settings → Display → HDR.
fn hdr(m: isize, set: Option<f32>) -> Option<f32> {
    if REFUSED.load(Ordering::Relaxed) {
        return None;
    }
    let mut out = None;
    for t in hdr_targets(m) {
        unsafe {
            if let Some(v) = set {
                let s = SetWhite { header: header::<SetWhite>(SET_WHITE, &t), white: white_of(v), last: 1 };
                if DisplayConfigSetDeviceInfo(&s.header) != 0 {
                    REFUSED.store(true, Ordering::Relaxed);
                    return None;
                }
                out = set;
            } else {
                let kind = DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL.0;
                let mut w = DISPLAYCONFIG_SDR_WHITE_LEVEL { header: header::<DISPLAYCONFIG_SDR_WHITE_LEVEL>(kind, &t), ..Default::default() };
                if DisplayConfigGetDeviceInfo(&mut w.header) == 0 {
                    out = Some(level_of(w.SDRWhiteLevel));
                }
            }
        }
    }
    out
}

/// The laptop panel is asked as such first; everything else only by way of its own cable, never by way of the panel.
fn level(m: isize, own: Option<isize>, set: Option<f32>) -> Option<f32> {
    (own == Some(m)).then(|| panel(set)).flatten().or_else(|| hdr(m, set)).or_else(|| external(m, set))
}

pub fn brightness(post: Post<Vec<Screen>>) -> Sender<Cmd> {
    let (tx, rx) = channel::<Cmd>();
    crate::util::thread("brightness", move || {
        let mut screens: Vec<Screen> = vec![];
        let own = |all: &[crate::util::Monitor]| own_panel(all, built_in_names().as_deref());
        while let Ok(first) = rx.recv() {
            // A dragged slider sends many values; only the last one for each screen matters.
            let (mut look, mut set) = (false, vec![]);
            for c in std::iter::once(first).chain(rx.try_iter()) {
                match c {
                    Cmd::Refresh => look = true,
                    Cmd::Set(m, v) => {
                        set.retain(|s: &(isize, f32)| s.0 != m);
                        set.push((m, v.clamp(0.0, 1.0)));
                    }
                }
            }
            let mine = if set.is_empty() { None } else { own(&crate::util::monitors()) };
            for (m, v) in set {
                if level(m, mine, Some(v)).is_some() {
                    if let Some(s) = screens.iter_mut().find(|s| s.monitor == m) {
                        s.level = v;
                    }
                }
            }
            if look {
                let all = crate::util::monitors();
                let mine = own(&all);
                screens = all.iter().filter_map(|m| level(m.id, mine, None).map(|level| Screen { monitor: m.id, level })).collect();
                post(screens.clone());
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    fn screen(id: isize, name: &str, primary: bool) -> crate::util::Monitor {
        crate::util::Monitor { id, name: name.into(), x: 0, y: 0, w: 1920, h: 1200, scale: 1.0, primary }
    }
    #[test]
    fn the_laptop_panel_need_not_be_the_main_screen() {
        let desk = [screen(1, "D2", true), screen(2, "D1", false)];
        assert_eq!(own_panel(&desk, Some(&["D1".to_string()])), Some(2));
        assert_eq!(own_panel(&desk, Some(&[])), None, "lid shut, or a desktop computer");
        assert_eq!(own_panel(&desk, None), Some(1));
        assert_eq!(own_panel(&desk[1..], None), Some(2));
    }
    #[test]
    fn brightness_of_an_hdr_screen_is_that_of_the_windows_slider() {
        assert_eq!((level_of(1000), level_of(3500), level_of(6000)), (0.0, 0.5, 1.0));
        assert_eq!((white_of(0.0), white_of(0.5), white_of(1.0)), (1000, 3500, 6000));
        assert_eq!((level_of(0), level_of(9000), white_of(-1.0), white_of(2.0)), (0.0, 1.0, 1000, 6000));
        for n in 0..=100 {
            assert_eq!(white_of(level_of(1000 + 50 * n)), 1000 + 50 * n);
        }
    }
    #[test]
    fn panel_brightness_follows_policy_and_power_source() {
        assert_eq!((panel_level([1, 30, 70], Some(true)), panel_level([1, 30, 70], Some(false)), panel_level([1, 30, 70], None)), (0.3, 0.3, 0.3));
        assert_eq!((panel_level([2, 30, 70], Some(true)), panel_level([2, 30, 70], Some(false)), panel_level([2, 30, 70], None)), (0.7, 0.7, 0.7));
        assert_eq!((panel_level([3, 30, 70], Some(true)), panel_level([3, 30, 70], Some(false)), panel_level([3, 30, 70], None)), (0.3, 0.7, 0.3));
        assert_eq!((panel_level([1, 150, 20], Some(false)), panel_level([2, 20, 255], Some(true))), (1.0, 1.0));
        assert_eq!((panel_level([3, 200, 120], Some(true)), panel_level([3, 200, 120], Some(false)), panel_level([3, 200, 120], None)), (1.0, 1.0, 1.0));
    }
    #[test]
    fn charge_rate_requires_consistent_power_readings() {
        let mut s = SYSTEM_POWER_STATUS { ACLineStatus: 1, BatteryFlag: 9, BatteryLifePercent: 80, BatteryLifeTime: 123, ..Default::default() };
        let plugged = battery_reading(s, Some(0)).unwrap();
        assert!(plugged.plugged && !plugged.charging && plugged.charge_mw.is_none() && plugged.minutes.is_none());
        assert_eq!(battery_reading(s, Some(-12000)), Some(plugged));
        assert!(battery_reading(s, None).unwrap().charging);
        let charging = battery_reading(s, Some(18300)).unwrap();
        assert!(charging.charging && charging.charge_mw == Some(18300));
        s.BatteryLifePercent = 100;
        assert!(!battery_reading(s, Some(18300)).unwrap().charging);
        s.BatteryLifePercent = 80;
        s.ACLineStatus = 255;
        let unknown = battery_reading(s, Some(18300)).unwrap();
        assert!(!unknown.source_known && !unknown.charging && unknown.minutes.is_none());
        s.ACLineStatus = 0;
        assert_eq!(battery_reading(s, None).unwrap().minutes, Some(3));
        s.BatteryFlag = 128;
        assert!(battery_reading(s, None).is_none());
    }

    #[test]
    fn ac_and_dc_choices_are_verified_against_the_requested_source() {
        let ms = Modes::Separate { plugged: Mode::Performance, battery: Mode::Efficiency };
        assert_eq!(ms.active(None), None);
        assert_eq!(ms.active(Some(false)), Some(Mode::Efficiency));
        assert_eq!(ms.active(Some(true)), Some(Mode::Performance));
        let mut read = Schemes { modes: Some(ms), effective: Some(Mode::Efficiency), plans: vec![Plan { name: "OEM".into(), id: 3, active: true }], applied: None };
        assert!(read.confirmed(Pick::Mode(Source::Battery, Mode::Efficiency)));
        assert!(!read.confirmed(Pick::Mode(Source::Plugged, Mode::Efficiency)));
        assert!(!read.confirmed(Pick::Plan(2)));
        assert!(read.confirmed(Pick::Plan(3)));
        read.modes = Some(Modes::Single(Mode::Balanced));
        assert!(read.confirmed(Pick::Mode(Source::Current, Mode::Balanced)));
        assert!(!read.confirmed(Pick::Mode(Source::Battery, Mode::Balanced)));
        read.modes = None;
        assert!(!read.confirmed(Pick::Mode(Source::Current, Mode::Balanced)));
    }

    #[test]
    fn there_is_a_way_to_read_the_mode() {
        let source = if ac_plugged().unwrap_or(true) { Source::Plugged } else { Source::Battery };
        let (read, _) = functions(source).or_else(|| functions(Source::Current)).unwrap();
        assert_eq!(unsafe { read(&mut GUID::zeroed()) }, 0);
    }
    #[test]
    fn structures_have_the_size_windows_expects() {
        assert_eq!((size_of::<ColorInfo>(), size_of::<SetWhite>()), (36, 28));
    }
}
