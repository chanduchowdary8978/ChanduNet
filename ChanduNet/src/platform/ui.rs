//! Global hotkey and optional tray icon on one message-loop thread. No visible window,
//! so there is never a taskbar button.
use super::wide;
use std::{
    ptr,
    sync::atomic::{AtomicU32, Ordering},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};

const WM_TRAY: u32 = WM_APP + 1;
const WM_RECONFIGURE: u32 = WM_APP + 2;
static THREAD: AtomicU32 = AtomicU32::new(0);
static SETTINGS: std::sync::Mutex<(String, bool)> = std::sync::Mutex::new((String::new(), false));
static EXIT: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();
/// Set when the hotkey could not be registered (usually taken by another program).
pub static HOTKEY_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Parses strings such as "Ctrl+Alt+N". At least one modifier and one letter, digit or F-key.
pub fn parse_hotkey(text: &str) -> Option<(u32, u32)> {
    let (mut modifiers, mut key) = (0u32, None);
    for part in text.split('+').map(|p| p.trim().to_ascii_uppercase()) {
        match part.as_str() {
            "CTRL" => modifiers |= MOD_CONTROL,
            "ALT" => modifiers |= MOD_ALT,
            "SHIFT" => modifiers |= MOD_SHIFT,
            "WIN" => modifiers |= MOD_WIN,
            p if p.len() == 1 && p.as_bytes()[0].is_ascii_alphanumeric() => key = Some(u32::from(p.as_bytes()[0])),
            p => {
                let n: u32 = p.strip_prefix('F')?.parse().ok()?;
                if !(1..=24).contains(&n) {
                    return None;
                }
                key = Some(u32::from(VK_F1) + n - 1);
            }
        }
    }
    (modifiers != 0).then_some(())?;
    Some((modifiers, key?))
}

/// Applies new hotkey and tray settings on the UI thread.
pub fn configure(hotkey: &str, tray: bool) {
    *SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = (hotkey.to_string(), tray);
    let thread = THREAD.load(Ordering::SeqCst);
    if thread != 0 {
        // SAFETY: posting a message with no pointers.
        unsafe { PostThreadMessageW(thread, WM_RECONFIGURE, 0, 0) };
    }
}

unsafe fn tray_data(window: HWND) -> NOTIFYICONDATAW {
    // SAFETY: zeroed NOTIFYICONDATAW is valid; size and ids are set.
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = window;
    data.uID = 1;
    data
}

unsafe fn apply(window: HWND) {
    let (hotkey, tray) = SETTINGS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // SAFETY: `window` belongs to this thread.
    unsafe {
        UnregisterHotKey(window, 1);
        let ok = parse_hotkey(&hotkey).is_some_and(|(m, k)| RegisterHotKey(window, 1, m | MOD_NOREPEAT, k) != 0);
        HOTKEY_FAILED.store(!ok, Ordering::SeqCst);
        let mut data = tray_data(window);
        Shell_NotifyIconW(NIM_DELETE, &data);
        if tray {
            data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            data.uCallbackMessage = WM_TRAY;
            // Resource 1 is the application icon embedded by build.rs.
            data.hIcon = LoadIconW(GetModuleHandleW(ptr::null()), 1 as *const u16);
            if data.hIcon.is_null() {
                data.hIcon = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
            }
            let tip = wide("ChanduNet is monitoring");
            data.szTip[..tip.len()].copy_from_slice(&tip);
            Shell_NotifyIconW(NIM_ADD, &data);
        }
    }
}

unsafe extern "system" fn window_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: called by the system for our own window.
    unsafe {
        match message {
            WM_HOTKEY => super::system::open_dashboard(),
            WM_TRAY if l as u32 == WM_LBUTTONUP => super::system::open_dashboard(),
            WM_TRAY if l as u32 == WM_RBUTTONUP => {
                let menu = CreatePopupMenu();
                AppendMenuW(menu, MF_STRING, 1, wide("Open dashboard").as_ptr());
                AppendMenuW(menu, MF_STRING, 2, wide("Exit ChanduNet").as_ptr());
                let mut point = POINT { x: 0, y: 0 };
                GetCursorPos(&mut point);
                SetForegroundWindow(window);
                let choice =
                    TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, point.x, point.y, 0, window, ptr::null());
                DestroyMenu(menu);
                match choice {
                    1 => super::system::open_dashboard(),
                    2 => {
                        Shell_NotifyIconW(NIM_DELETE, &tray_data(window));
                        if let Some(exit) = EXIT.get() {
                            exit();
                        }
                    }
                    _ => {}
                }
            }
            _ => return DefWindowProcW(window, message, w, l),
        }
        0
    }
}

pub fn start(exit: fn()) {
    let _ = EXIT.set(exit);
    let _ = std::thread::Builder::new().name("ui".into()).stack_size(256 * 1024).spawn(|| {
        // SAFETY: a standard hidden-window message loop confined to this thread.
        unsafe {
            let class_name = wide("ChanduNetHidden");
            let instance = GetModuleHandleW(ptr::null());
            let mut class: WNDCLASSW = std::mem::zeroed();
            class.lpfnWndProc = Some(window_proc);
            class.hInstance = instance;
            class.lpszClassName = class_name.as_ptr();
            RegisterClassW(&class);
            let window = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class_name.as_ptr(),
                class_name.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null(),
            );
            if window.is_null() {
                return;
            }
            THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
            apply(window);
            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
                if message.message == WM_RECONFIGURE && message.hwnd.is_null() {
                    apply(window);
                    continue;
                }
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    });
}
