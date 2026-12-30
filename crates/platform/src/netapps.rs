//! Native Windows network-app inspection and Windows Defender Firewall blocking.
//!
//! - Lists apps currently holding active TCP/UDP sockets via `iphlpapi` (no admin rights needed).
//! - Reads Smooth's own `Smooth Block:` Windows Defender Firewall rules directly from the registry
//!   (no admin rights needed, zero console flicker).
//! - Blocks or unblocks a single app (or unblocks all Smooth rules) with a single UAC-elevated
//!   Windows Defender Firewall update, while protecting critical Windows and Smooth binaries.
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, ERROR_INSUFFICIENT_BUFFER, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, HANDLE, WAIT_OBJECT_0};
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCP6TABLE_OWNER_PID, MIB_TCPTABLE_OWNER_PID, MIB_UDP6TABLE_OWNER_PID, MIB_UDPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
};
use windows::Win32::System::Registry::{RegCloseKey, RegEnumValueW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ};
use windows::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, QueryFullProcessImageNameW, WaitForSingleObject, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

const AF_INET: u32 = 2;
const AF_INET6: u32 = 23;
const RULE_PREFIX: &str = "Smooth Block: ";
const FW_RULES_KEY: &str = r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules";

/// An application currently using the network or blocked by Smooth's firewall rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetApp {
    /// Canonical local `.exe` path.
    pub exe: String,
    /// Human-readable display name.
    pub name: String,
    /// Active TCP + UDP socket count (`0` when closed and shown under Blocked).
    pub connections: u32,
    /// Whether Smooth currently has an active Windows Defender Firewall block rule for this app.
    pub blocked: bool,
    /// Core Windows or Smooth binary that must never be blocked.
    pub protected: bool,
}

/// Snapshot of every app currently holding network sockets merged with Smooth's blocked apps list.
pub fn snapshot() -> Vec<NetApp> {
    let blocked_paths = read_smooth_blocked_apps();
    let blocked_keys: BTreeSet<String> = blocked_paths.iter().map(|p| normalize_key(p)).collect();

    let mut by_key: BTreeMap<String, (String, u32)> = BTreeMap::new();
    let pid_counts = active_socket_pids();
    for (pid, count) in pid_counts {
        if pid <= 4 {
            continue;
        }
        let Some(exe) = process_exe(pid) else { continue };
        let key = normalize_key(&exe);
        let entry = by_key.entry(key).or_insert_with(|| (exe, 0));
        entry.1 = entry.1.saturating_add(count);
    }

    // Ensure every Smooth-blocked app is always visible even when currently closed.
    for path in blocked_paths {
        let key = normalize_key(&path);
        by_key.entry(key).or_insert_with(|| (path, 0));
    }

    let mut out: Vec<NetApp> = by_key
        .into_iter()
        .map(|(key, (exe, connections))| {
            let blocked = blocked_keys.contains(&key);
            let protected = is_protected(&exe);
            let name = pretty_name(&exe);
            NetApp { exe, name, connections, blocked, protected }
        })
        .collect();

    // Sort: non-protected active apps first (highest connections first), then blocked, then protected.
    out.sort_by(|a, b| a.protected.cmp(&b.protected).then(b.connections.cmp(&a.connections)).then(b.blocked.cmp(&a.blocked)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

/// Core Windows OS processes and Smooth itself must never be accidentally blocked.
pub fn is_protected(exe: &str) -> bool {
    let lower = exe.trim().replace('/', "\\").to_ascii_lowercase();
    if lower.is_empty() {
        return true;
    }
    if let Ok(self_exe) = std::env::current_exe() {
        if normalize_key(&self_exe.to_string_lossy()) == lower {
            return true;
        }
    }
    if lower.contains(r"\windows\system32\") || lower.contains(r"\windows\syswow64\") || lower.contains(r"\windows\winsxs\") || lower.ends_with(r"\windows\explorer.exe") {
        return true;
    }
    let file = Path::new(&lower).file_name().and_then(|s| s.to_str()).unwrap_or("");
    matches!(
        file,
        "system"
            | "svchost.exe"
            | "lsass.exe"
            | "csrss.exe"
            | "wininit.exe"
            | "services.exe"
            | "smss.exe"
            | "winlogon.exe"
            | "dwm.exe"
            | "explorer.exe"
            | "taskhostw.exe"
            | "sihost.exe"
            | "spoolsv.exe"
            | "dashost.exe"
            | "runtimebroker.exe"
            | "searchhost.exe"
            | "shellexperiencehost.exe"
            | "startmenuexperiencehost.exe"
            | "audiodg.exe"
            | "fontdrvhost.exe"
            | "conhost.exe"
            | "dllhost.exe"
            | "msmpeng.exe"
            | "nissrv.exe"
            | "securityhealthservice.exe"
            | "tiworker.exe"
            | "trustedinstaller.exe"
            | "wmiprvse.exe"
            | "smooth.exe"
    )
}

/// Validate that a candidate path is a safe local `.exe` path (never UNC, never control chars).
pub fn validate_exe_path(exe: &str, must_exist: bool) -> std::result::Result<String, &'static str> {
    let trimmed = exe.trim().trim_matches('"');
    if trimmed.len() < 7 || trimmed.len() > 320 {
        return Err("Invalid executable path");
    }
    if trimmed.chars().any(|c| c.is_control() || c == '"' || c == '\0') {
        return Err("Executable path contains invalid characters");
    }
    if trimmed.starts_with(r"\\") || trimmed.contains("..") {
        return Err("Network and relative paths are not allowed");
    }
    let bytes = trimmed.as_bytes();
    if !(bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/')) {
        return Err("Only local executable paths can be managed");
    }
    let norm = trimmed.replace('/', "\\");
    if !norm.to_ascii_lowercase().ends_with(".exe") {
        return Err("Only .exe applications can be blocked");
    }
    if is_protected(&norm) {
        return Err("System and Smooth processes are protected");
    }
    if must_exist && !Path::new(&norm).is_file() {
        return Err("Application file not found");
    }
    Ok(norm)
}

/// Block or unblock outbound & inbound Windows Defender Firewall access for `exe`.
/// Returns `Ok(true)` if applied, `Ok(false)` if the user cancelled the UAC prompt.
pub fn set_blocked(exe: &str, block: bool) -> std::result::Result<bool, String> {
    let clean = validate_exe_path(exe, block).map_err(|e| e.to_string())?;
    let ps_path = ps_quote(&clean);
    let (out_rule, in_rule) = rule_names(&clean);
    let ps_out = ps_quote(&out_rule);
    let ps_in = ps_quote(&in_rule);

    let script = if block {
        format!(
            "$ErrorActionPreference = 'Stop'; \
             & netsh advfirewall firewall delete rule name={ps_out} | Out-Null; \
             & netsh advfirewall firewall delete rule name={ps_in} | Out-Null; \
             & netsh advfirewall firewall add rule name={ps_out} dir=out action=block program={ps_path} enable=yes profile=any | Out-Null; \
             if ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}; \
             & netsh advfirewall firewall add rule name={ps_in} dir=in action=block program={ps_path} enable=yes profile=any | Out-Null; \
             exit $LASTEXITCODE"
        )
    } else {
        // Delete our deterministic rule names plus any matching Smooth Block rule for this exact path.
        format!(
            "$ErrorActionPreference = 'SilentlyContinue'; \
             & netsh advfirewall firewall delete rule name={ps_out} | Out-Null; \
             & netsh advfirewall firewall delete rule name={ps_in} | Out-Null; \
             $target = ({ps_path}).ToLowerInvariant(); \
             $reg = Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Services\\SharedAccess\\Parameters\\FirewallPolicy\\FirewallRules' -ErrorAction SilentlyContinue; \
             if ($reg) {{ \
               foreach ($prop in $reg.PSObject.Properties) {{ \
                 $v = [string]$prop.Value; \
                 if ($v -like '*Name=Smooth Block:*') {{ \
                   $app = ''; $rn = ''; \
                   foreach ($part in ($v -split '\\|')) {{ \
                     if ($part.StartsWith('App=')) {{ $app = [Environment]::ExpandEnvironmentVariables($part.Substring(4)).ToLowerInvariant() }} \
                     elseif ($part.StartsWith('Name=')) {{ $rn = $part.Substring(5) }} \
                   }} \
                   if ($app -eq $target -and $rn.StartsWith('Smooth Block:')) {{ \
                     & netsh advfirewall firewall delete rule name=$rn | Out-Null \
                   }} \
                 }} \
               }} \
             }}; \
             exit 0"
        )
    };
    run_elevated_ps(&script)
}

/// Remove every Windows Defender Firewall rule created by Smooth in a single UAC prompt.
/// Returns `Ok(true)` if cleared, `Ok(false)` if cancelled.
pub fn unblock_all() -> std::result::Result<bool, String> {
    let script = "$ErrorActionPreference = 'SilentlyContinue'; \
        $reg = Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Services\\SharedAccess\\Parameters\\FirewallPolicy\\FirewallRules' -ErrorAction SilentlyContinue; \
        if ($reg) { \
          $names = New-Object System.Collections.Generic.HashSet[string]; \
          foreach ($prop in $reg.PSObject.Properties) { \
            $v = [string]$prop.Value; \
            if ($v -like '*Name=Smooth Block:*') { \
              foreach ($part in ($v -split '\\|')) { \
                if ($part.StartsWith('Name=Smooth Block:')) { [void]$names.Add($part.Substring(5)) } \
              } \
            } \
          } \
          foreach ($rn in $names) { & netsh advfirewall firewall delete rule name=$rn | Out-Null } \
        }; \
        exit 0";
    run_elevated_ps(script)
}

/// Deterministic, collision-free pair of Windows Defender Firewall rule names for `exe`.
fn rule_names(exe: &str) -> (String, String) {
    let key = normalize_key(exe);
    let mut hash: u32 = 0x811c_9dc5;
    for b in key.as_bytes() {
        hash ^= *b as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    let stem: String = Path::new(exe).file_name().and_then(|s| s.to_str()).unwrap_or("app.exe").chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' ')).take(40).collect();
    let tag = format!("{RULE_PREFIX}{stem} [{hash:08x}]");
    (format!("{tag} (Out)"), format!("{tag} (In)"))
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn encode_utf16_base64(script: &str) -> String {
    let mut bytes = Vec::with_capacity(script.len() * 2);
    for u in script.encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let v = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((v >> 18) & 63) as usize] as char);
        out.push(T[((v >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((v >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(v & 63) as usize] as char } else { '=' });
    }
    out
}

fn run_elevated_ps(script: &str) -> std::result::Result<bool, String> {
    let encoded = encode_utf16_base64(script);
    let verb = wide("runas");
    let file = wide("powershell.exe");
    let params = wide(&format!("-NoProfile -NonInteractive -WindowStyle Hidden -EncodedCommand {encoded}"));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if let Err(err) = ShellExecuteExW(&mut info) {
            if err.code() == ERROR_CANCELLED.to_hresult() || (err.code().0 as u32 & 0xFFFF) == ERROR_CANCELLED.0 {
                return Ok(false);
            }
            return Err(format!("Could not elevate firewall change: {err}"));
        }
        if !info.hProcess.is_invalid() && info.hProcess != HANDLE::default() {
            let waited = WaitForSingleObject(info.hProcess, 30_000);
            let mut code = 1u32;
            let _ = GetExitCodeProcess(info.hProcess, &mut code);
            let _ = CloseHandle(info.hProcess);
            if waited != WAIT_OBJECT_0 {
                return Err("Firewall update timed out".into());
            }
            if code != 0 {
                return Err(format!("Windows Firewall returned code {code}"));
            }
        }
    }
    Ok(true)
}

/// Read Smooth's active Windows Defender Firewall block rules directly from the registry (no admin required).
pub fn read_smooth_blocked_apps() -> Vec<String> {
    let mut out = BTreeMap::<String, String>::new();
    let key_w = wide(FW_RULES_KEY);
    let mut hkey = HKEY::default();
    unsafe {
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(key_w.as_ptr()), Some(0), KEY_READ, &mut hkey).is_err() {
            return vec![];
        }
        let mut idx = 0u32;
        let mut name_buf = vec![0u16; 512];
        let mut data_buf = vec![0u8; 4096];
        loop {
            let mut name_len = name_buf.len() as u32;
            let mut data_len = data_buf.len() as u32;
            let mut kind = 0u32;
            let res = RegEnumValueW(hkey, idx, Some(PWSTR(name_buf.as_mut_ptr())), &mut name_len, None, Some(&mut kind), Some(data_buf.as_mut_ptr()), Some(&mut data_len));
            if res == ERROR_NO_MORE_ITEMS {
                break;
            }
            if res == ERROR_MORE_DATA {
                data_buf.resize(data_len as usize + 16, 0);
                continue;
            }
            idx += 1;
            if res.is_err() || kind != REG_SZ.0 || data_len < 2 {
                continue;
            }
            let words: Vec<u16> = data_buf[..data_len as usize].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
            let text = String::from_utf16_lossy(&words);
            let text = text.trim_end_matches('\0');
            if let Some(app) = parse_smooth_block_rule(text) {
                let expanded = expand_env_vars(&app);
                out.entry(normalize_key(&expanded)).or_insert(expanded);
            }
        }
        let _ = RegCloseKey(hkey);
    }
    out.into_values().collect()
}

/// Extract the `App=` executable path from a Windows Firewall registry rule string if it is an active Smooth block rule.
pub fn parse_smooth_block_rule(rule: &str) -> Option<String> {
    let (mut is_block, mut is_active, mut is_smooth) = (false, false, false);
    let mut app: Option<&str> = None;
    for part in rule.split('|') {
        if let Some(v) = part.strip_prefix("Action=") {
            is_block = v.eq_ignore_ascii_case("Block");
        } else if let Some(v) = part.strip_prefix("Active=") {
            is_active = v.eq_ignore_ascii_case("TRUE");
        } else if let Some(v) = part.strip_prefix("Name=") {
            is_smooth = v.starts_with(RULE_PREFIX);
        } else if let Some(v) = part.strip_prefix("App=") {
            if !v.trim().is_empty() {
                app = Some(v.trim());
            }
        }
    }
    (is_block && is_active && is_smooth).then(|| app.map(|s| s.to_string())).flatten()
}

fn expand_env_vars(path: &str) -> String {
    let mut out = path.to_string();
    for (token, env_key) in [
        ("%SystemRoot%", "SystemRoot"),
        ("%ProgramFiles%", "ProgramFiles"),
        ("%ProgramFiles(x86)%", "ProgramFiles(x86)"),
        ("%LocalAppData%", "LOCALAPPDATA"),
        ("%AppData%", "APPDATA"),
        ("%UserProfile%", "USERPROFILE"),
    ] {
        if let Ok(val) = std::env::var(env_key) {
            if let Some(pos) = out.to_ascii_lowercase().find(&token.to_ascii_lowercase()) {
                out.replace_range(pos..pos + token.len(), &val);
            }
        }
    }
    out
}

/// Count active TCP (IPv4/IPv6) and UDP (IPv4/IPv6) sockets per owning PID via native `iphlpapi`.
fn active_socket_pids() -> BTreeMap<u32, u32> {
    let mut counts = BTreeMap::<u32, u32>::new();
    // TCP IPv4
    if let Some(buf) = query_tcp_table(AF_INET) {
        unsafe {
            let tbl = &*(buf.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
            let rows = std::slice::from_raw_parts(tbl.table.as_ptr(), tbl.dwNumEntries as usize);
            for r in rows {
                // Count active network connections (Established, SynSent, SynRcvd, FinWait1/2, CloseWait, LastAck)
                if matches!(r.dwState, 3..=8 | 10) && r.dwRemoteAddr != 0 && !is_loopback_v4(r.dwRemoteAddr) {
                    *counts.entry(r.dwOwningPid).or_insert(0) += 1;
                }
            }
        }
    }
    // TCP IPv6
    if let Some(buf) = query_tcp_table(AF_INET6) {
        unsafe {
            let tbl = &*(buf.as_ptr() as *const MIB_TCP6TABLE_OWNER_PID);
            let rows = std::slice::from_raw_parts(tbl.table.as_ptr(), tbl.dwNumEntries as usize);
            for r in rows {
                if matches!(r.dwState, 3..=8 | 10) && !is_zero_or_loopback_v6(&r.ucRemoteAddr) {
                    *counts.entry(r.dwOwningPid).or_insert(0) += 1;
                }
            }
        }
    }
    // UDP IPv4 (count active non-loopback UDP endpoints, e.g. QUIC/HTTP3 browsers, games, voice)
    if let Some(buf) = query_udp_table(AF_INET) {
        unsafe {
            let tbl = &*(buf.as_ptr() as *const MIB_UDPTABLE_OWNER_PID);
            let rows = std::slice::from_raw_parts(tbl.table.as_ptr(), tbl.dwNumEntries as usize);
            for r in rows {
                if r.dwLocalPort != 0 && !is_loopback_v4(r.dwLocalAddr) {
                    *counts.entry(r.dwOwningPid).or_insert(0) += 1;
                }
            }
        }
    }
    // UDP IPv6
    if let Some(buf) = query_udp_table(AF_INET6) {
        unsafe {
            let tbl = &*(buf.as_ptr() as *const MIB_UDP6TABLE_OWNER_PID);
            let rows = std::slice::from_raw_parts(tbl.table.as_ptr(), tbl.dwNumEntries as usize);
            for r in rows {
                if r.dwLocalPort != 0 && !is_loopback_v6(&r.ucLocalAddr) {
                    *counts.entry(r.dwOwningPid).or_insert(0) += 1;
                }
            }
        }
    }
    counts
}

fn is_loopback_v4(addr_net: u32) -> bool {
    (addr_net & 0xFF) == 127
}
fn is_loopback_v6(addr: &[u8; 16]) -> bool {
    addr[..15].iter().all(|&b| b == 0) && addr[15] == 1
}
fn is_zero_or_loopback_v6(addr: &[u8; 16]) -> bool {
    addr.iter().all(|&b| b == 0) || is_loopback_v6(addr)
}

fn query_tcp_table(family: u32) -> Option<Vec<u8>> {
    let mut size = 0u32;
    unsafe {
        let _ = GetExtendedTcpTable(None, &mut size, false, family, TCP_TABLE_OWNER_PID_ALL, 0);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize + 4096];
        size = buf.len() as u32;
        let rc = GetExtendedTcpTable(Some(buf.as_mut_ptr() as _), &mut size, false, family, TCP_TABLE_OWNER_PID_ALL, 0);
        if rc == 0 {
            Some(buf)
        } else if rc == ERROR_INSUFFICIENT_BUFFER.0 {
            buf.resize(size as usize + 4096, 0);
            size = buf.len() as u32;
            (GetExtendedTcpTable(Some(buf.as_mut_ptr() as _), &mut size, false, family, TCP_TABLE_OWNER_PID_ALL, 0) == 0).then_some(buf)
        } else {
            None
        }
    }
}

fn query_udp_table(family: u32) -> Option<Vec<u8>> {
    let mut size = 0u32;
    unsafe {
        let _ = GetExtendedUdpTable(None, &mut size, false, family, UDP_TABLE_OWNER_PID, 0);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize + 4096];
        size = buf.len() as u32;
        let rc = GetExtendedUdpTable(Some(buf.as_mut_ptr() as _), &mut size, false, family, UDP_TABLE_OWNER_PID, 0);
        if rc == 0 {
            Some(buf)
        } else if rc == ERROR_INSUFFICIENT_BUFFER.0 {
            buf.resize(size as usize + 4096, 0);
            size = buf.len() as u32;
            (GetExtendedUdpTable(Some(buf.as_mut_ptr() as _), &mut size, false, family, UDP_TABLE_OWNER_PID, 0) == 0).then_some(buf)
        } else {
            None
        }
    }
}

fn process_exe(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        if !ok || len == 0 {
            return None;
        }
        let s = OsString::from_wide(&buf[..len as usize]).to_string_lossy().into_owned();
        (!s.is_empty()).then_some(s)
    }
}

fn normalize_key(path: &str) -> String {
    path.trim().replace('/', "\\").to_ascii_lowercase()
}

fn pretty_name(exe: &str) -> String {
    let stem = Path::new(exe).file_stem().and_then(|s| s.to_str()).unwrap_or(exe);
    let mut chars = stem.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
        _ => stem.to_string(),
    }
}

fn wide(s: &str) -> Vec<u16> {
    OsString::from(s).encode_wide().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_smooth_block_firewall_rules_and_ignores_others() {
        let valid = r"v2.31|Action=Block|Active=TRUE|Dir=Out|App=C:\Program Files\Demo\demo.exe|Name=Smooth Block: demo.exe [1234abcd] (Out)|";
        assert_eq!(parse_smooth_block_rule(valid).as_deref(), Some(r"C:\Program Files\Demo\demo.exe"));

        let inactive = r"v2.31|Action=Block|Active=FALSE|Dir=Out|App=C:\Program Files\Demo\demo.exe|Name=Smooth Block: demo.exe [1234abcd] (Out)|";
        assert!(parse_smooth_block_rule(inactive).is_none());

        let foreign = r"v2.31|Action=Block|Active=TRUE|Dir=Out|App=C:\Program Files\Demo\demo.exe|Name=Other Firewall Rule|";
        assert!(parse_smooth_block_rule(foreign).is_none());
    }

    #[test]
    fn protects_critical_windows_and_rejects_unsafe_paths() {
        assert!(is_protected(r"C:\Windows\System32\svchost.exe"));
        assert!(is_protected(r"C:\Apps\smooth.exe"));
        assert!(!is_protected(r"C:\Program Files\Google\Chrome\Application\chrome.exe"));

        assert!(validate_exe_path(r"\\evil-server\share\bad.exe", false).is_err());
        assert!(validate_exe_path(r"C:\Windows\System32\svchost.exe", false).is_err());
        assert!(validate_exe_path(r"C:\Apps\note.txt", false).is_err());
        assert!(validate_exe_path(r"C:\Apps\demo.exe", false).is_ok());
    }
}
