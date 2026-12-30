//! Desktop items, live folder watching, and fail-safe hiding/restoring of native desktop icons.
use crate::util::data_dir;
use crate::Post;
use smooth_core::desktop::DesktopItem;
use std::os::windows::fs::MetadataExt;
use std::path::PathBuf;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::{FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification, FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Threading::{WaitForMultipleObjects, INFINITE};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn note() -> PathBuf {
    data_dir().join("desktop.txt")
}

/// Finds Windows Explorer's native desktop icon list (`SysListView32` under `SHELLDLL_DefView`).
fn find_listview() -> Option<HWND> {
    unsafe {
        let child_lv = |parent: HWND| -> Option<HWND> {
            let def = FindWindowExW(Some(parent), None, w!("SHELLDLL_DefView"), None).ok()?;
            FindWindowExW(Some(def), None, w!("SysListView32"), None).ok()
        };
        if let Ok(progman) = FindWindowW(w!("Progman"), None) {
            if let Some(lv) = child_lv(progman) {
                return Some(lv);
            }
        }
        let mut after = None;
        while let Ok(worker) = FindWindowExW(None, after, w!("WorkerW"), None) {
            if let Some(lv) = child_lv(worker) {
                return Some(lv);
            }
            after = Some(worker);
        }
        None
    }
}

pub fn icons_hidden() -> bool {
    note().exists()
}

/// Hides Windows' native desktop icons, recording the fact in `desktop.txt` so they are always restored.
pub fn hide_icons() {
    let Some(lv) = find_listview() else { return };
    unsafe {
        if !icons_hidden() {
            // Respect the user if they already hid Windows desktop icons themselves.
            if !IsWindowVisible(lv).as_bool() {
                return;
            }
            if smooth_core::store::write_atomic(&note(), b"1").is_err() {
                return;
            }
        }
        let _ = ShowWindow(lv, SW_HIDE);
    }
}

/// Restores Windows' native desktop icons if Smooth hid them.
pub fn restore_icons() {
    if !icons_hidden() {
        return;
    }
    if let Some(lv) = find_listview() {
        unsafe {
            let _ = ShowWindow(lv, SW_SHOW);
        }
        let _ = std::fs::remove_file(note());
    }
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as _));
        s.map(PathBuf::from)
    }
}

fn desktop_dirs() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = vec![];
    for id in [&FOLDERID_Desktop, &FOLDERID_PublicDesktop] {
        if let Some(p) = known_folder(id) {
            let s = p.to_string_lossy();
            if p.is_dir() && !out.iter().any(|x| x.to_string_lossy().eq_ignore_ascii_case(&s)) {
                out.push(p);
            }
        }
    }
    out
}

/// Returns the user's primary Desktop directory path, if available.
pub fn user_desktop_dir() -> Option<PathBuf> {
    known_folder(&FOLDERID_Desktop).filter(|p| p.is_dir())
}

/// Returns `true` when the Windows Recycle Bin contains at least one item.
pub fn recycle_bin_has_items() -> bool {
    unsafe {
        let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
        SHQueryRecycleBinW(None, &mut info).is_ok() && info.i64NumItems > 0
    }
}

/// Asks Windows to empty the Recycle Bin using its standard safe confirmation dialog, then notifies `done`.
pub fn empty_recycle_bin(done: Post<()>) {
    crate::util::thread("empty-recycle-bin", move || {
        unsafe {
            let _ = SHEmptyRecycleBinW(None, None, 0);
        }
        done(());
    });
}

/// Loads the authentic Windows 11 Empty or Full Recycle Bin shell icon.
pub fn recycle_bin_icon(full: bool) -> Option<crate::image::Pixels> {
    unsafe {
        let mut info = SHSTOCKICONINFO { cbSize: size_of::<SHSTOCKICONINFO>() as u32, ..Default::default() };
        let id = if full { SIID_RECYCLERFULL } else { SIID_RECYCLER };
        SHGetStockIconInfo(id, SHGSI_ICON | SHGSI_LARGEICON, &mut info).ok()?;
        let px = crate::image::from_hicon(info.hIcon).map(crate::image::trim);
        let _ = DestroyIcon(info.hIcon);
        px
    }
}

/// Moves (or copies across volumes) dropped files into `dest_dir`, skipping collisions safely.
pub fn move_files_to(files: &[String], dest_dir: &str) -> usize {
    let dest = std::path::Path::new(dest_dir);
    if !dest.is_dir() {
        return 0;
    }
    let mut moved = 0;
    for src_str in files {
        let src = std::path::Path::new(src_str);
        let Some(name) = src.file_name() else { continue };
        let target = dest.join(name);
        if target == src || target.exists() {
            continue;
        }
        if std::fs::rename(src, &target).is_ok() {
            moved += 1;
        } else if src.is_file() && std::fs::copy(src, &target).is_ok() {
            moved += 1;
        }
    }
    moved
}

/// Reads all visible items from the user and public Desktop folders.
pub fn items() -> Vec<DesktopItem> {
    const HIDDEN_OR_SYSTEM: u32 = 0x2 | 0x4;
    let mut out = vec![];
    for dir in desktop_dirs() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if meta.file_attributes() & HIDDEN_OR_SYSTEM != 0 {
                continue;
            }
            let path = entry.path();
            let raw_name = entry.file_name().to_string_lossy().into_owned();
            let lower = raw_name.to_ascii_lowercase();
            let is_link = lower.ends_with(".lnk") || lower.ends_with(".url");
            let name = if is_link { raw_name[..raw_name.len() - 4].to_string() } else { raw_name };
            out.push(DesktopItem { name, path: path.to_string_lossy().into_owned(), is_dir: meta.is_dir(), is_link });
        }
    }
    out
}

/// Watches the Desktop folders in a background thread and posts whenever items change.
pub fn watch(post: Post<()>) {
    crate::util::thread("desktop", move || {
        let dirs = desktop_dirs();
        let handles: Vec<HANDLE> = dirs
            .iter()
            .filter_map(|p| unsafe {
                let h = FindFirstChangeNotificationW(&HSTRING::from(p.as_os_str()), false, FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME).ok()?;
                (!h.is_invalid()).then_some(h)
            })
            .collect();
        if handles.is_empty() {
            return;
        }
        loop {
            let r = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
            let i = (r.0.wrapping_sub(WAIT_OBJECT_0.0)) as usize;
            if i >= handles.len() {
                break;
            }
            // Coalesce bursts when installing or dropping multiple files at once.
            std::thread::sleep(std::time::Duration::from_millis(250));
            let _ = unsafe { FindNextChangeNotification(handles[i]) };
            post(());
        }
        for h in handles {
            let _ = unsafe { FindCloseChangeNotification(h) };
        }
    });
}
