//! Processes, single instance, pipe security, startup registration and paths.
use super::{from_wide, wide};
use std::{collections::HashMap, path::PathBuf, ptr};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, *},
    System::{Diagnostics::ToolHelp::*, Registry::*, Threading::*},
};

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("ChanduNet")
}

/// Directory containing the running executable.
pub fn install_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_default()
}

/// Returns false when another instance holds the named mutex. The handle lives until exit.
pub fn single_instance(name: &str) -> bool {
    // SAFETY: the name is a valid NUL-terminated string.
    unsafe {
        let handle = CreateMutexW(ptr::null(), 0, wide(&format!("Local\\{name}")).as_ptr());
        !handle.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}

fn current_user_sid() -> Option<String> {
    // SAFETY: buffers are sized by the first call and outlive every pointer into them.
    unsafe {
        let mut token: HANDLE = ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut len = 0;
        GetTokenInformation(token, TokenUser, ptr::null_mut(), 0, &mut len);
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        let ok = GetTokenInformation(token, TokenUser, buf.as_mut_ptr().cast(), len, &mut len);
        CloseHandle(token);
        if ok == 0 {
            return None;
        }
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut text: *mut u16 = ptr::null_mut();
        if ConvertSidToStringSidW(user.User.Sid, &mut text) == 0 {
            return None;
        }
        let mut n = 0;
        while *text.add(n) != 0 {
            n += 1;
        }
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, n));
        LocalFree(text.cast());
        Some(sid)
    }
}

/// Security attributes granting access to the current user only, at medium integrity so the
/// non-elevated dashboard can reach an elevated Core. The descriptor is intentionally leaked:
/// it is created once and needed for the process lifetime.
pub struct PipeSecurity(pub SECURITY_ATTRIBUTES);

impl PipeSecurity {
    pub fn current_user() -> Option<PipeSecurity> {
        let sddl = wide(&format!("D:P(A;;GA;;;{})S:(ML;;NW;;;ME)", current_user_sid()?));
        let mut descriptor: PSECURITY_DESCRIPTOR = ptr::null_mut();
        // SAFETY: `sddl` is NUL-terminated and `descriptor` receives a LocalAlloc'd block.
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), 1, &mut descriptor, ptr::null_mut())
        };
        (ok != 0).then(|| {
            PipeSecurity(SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor,
                bInheritHandle: 0,
            })
        })
    }
}

pub struct ProcessInfo {
    pub name: String,
    pub path: String,
    pub started_at: i64,
}

/// Names of all processes, used when a process cannot be opened.
pub fn process_names() -> HashMap<u32, String> {
    let mut names = HashMap::new();
    // SAFETY: standard Toolhelp iteration with a correctly sized entry.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return names;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 {
            names.insert(entry.th32ProcessID, from_wide(&entry.szExeFile));
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    names
}

/// Path and start time. Protected processes return None; no identity is guessed.
pub fn process_info(pid: u32) -> Option<ProcessInfo> {
    // SAFETY: the handle is checked and closed; buffers are passed with their lengths.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let have_path = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len) != 0;
        let mut created: FILETIME = std::mem::zeroed();
        let mut other: [FILETIME; 3] = std::mem::zeroed();
        let [a, b, c] = &mut other;
        let have_time = GetProcessTimes(handle, &mut created, a, b, c) != 0;
        CloseHandle(handle);
        if !have_path {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let name = path.rsplit('\\').next().unwrap_or(&path).to_string();
        let ticks = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
        let started_at = if have_time { (ticks / 10_000_000) as i64 - 11_644_473_600 } else { 0 };
        Some(ProcessInfo { name, path, started_at })
    }
}

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Adds or removes the per-user Run entry. No administrator rights needed.
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let key = wide(RUN_KEY);
    let name = wide("ChanduNet");
    // SAFETY: all strings are NUL-terminated and the data length is in bytes.
    let status = unsafe {
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let value = wide(&format!("\"{}\" --supervise", exe.display()));
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr())
        }
    };
    if status == ERROR_SUCCESS || (!enabled && status == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(format!("registry error {status}"))
    }
}

/// Starts the dashboard through Explorer so it never inherits Core's elevation.
pub fn open_dashboard() {
    // Tauri uses `productName` as the Windows executable basename.
    let exe = install_dir().join("ChanduNet.exe");
    if exe.exists() {
        let _ = std::process::Command::new("explorer.exe").arg(exe).spawn();
    }
}
