use std::time::{Duration, Instant};
use crate::ffi::*;

const MAX_WINDOWS: usize = 4000;

fn window_text(hwnd: HWND) -> String {
    let mut buffer = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buffer[..len as usize])
}

fn window_class(hwnd: HWND) -> String {
    let mut buffer = [0u16; 512];
    let len = unsafe { GetClassNameW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buffer[..len as usize])
}

fn window_pid(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    pid
}

fn normalise_spec(spec: &str) -> String {
    let value = spec.trim();
    if value.is_empty() {
        return "fivem".to_string();
    }
    let v = value.strip_prefix("ahk_exe ").unwrap_or(value);
    v.to_lowercase()
}

struct WindowMatch {
    hwnd: HWND,
    minimized: bool,
}

fn find_windows(needle: &str, own_pid: u32) -> Vec<WindowMatch> {
    let mut matches = Vec::new();
    let mut hwnd: HWND = 0;
    let mut guard = 0;
    while hwnd != 0 && guard < MAX_WINDOWS {
        guard += 1;
        let next = unsafe { GetWindow(hwnd, GW_HWNDNEXT) };
        if unsafe { IsWindowVisible(hwnd) != 0 } && window_pid(hwnd) != own_pid {
            let title = window_text(hwnd);
            let class_name = window_class(hwnd);
            if title.to_lowercase().contains(needle) || class_name.to_lowercase().contains(needle) {
                let minimized = unsafe { IsIconic(hwnd) != 0 };
                matches.push(WindowMatch {
                    hwnd,
                    minimized,
                });
            }
        }
        hwnd = next;
    }
    matches.sort_by_key(|m| m.minimized);
    matches
}

static mut CACHED_HWND: HWND = 0;
static mut CACHED_NEEDLE: String = String::new();

fn cache_is_valid(needle: &str) -> bool {
    unsafe {
        if CACHED_HWND == 0 {
            return false;
        }
        if IsWindow(CACHED_HWND) == 0 {
            return false;
        }
        if IsWindowVisible(CACHED_HWND) == 0 {
            return false;
        }
        if window_pid(CACHED_HWND) == GetCurrentProcessId() {
            return false;
        }
        let title = window_text(CACHED_HWND).to_lowercase();
        let class_name = window_class(CACHED_HWND).to_lowercase();
        title.contains(needle) || class_name.contains(needle)
    }
}

pub fn find_window(spec: &str) -> HWND {
    let needle = normalise_spec(spec);
    unsafe {
        if CACHED_NEEDLE == needle && cache_is_valid(&needle) {
            return CACHED_HWND;
        }
    }
    let matches = find_windows(&needle, unsafe { GetCurrentProcessId() });
    let hwnd = matches.first().map(|m| m.hwnd).unwrap_or(0);
    unsafe {
        CACHED_HWND = hwnd;
        CACHED_NEEDLE = needle;
    }
    hwnd
}

pub fn foreground_window() -> HWND {
    unsafe { GetForegroundWindow() }
}

pub fn is_foreground(hwnd: HWND) -> bool {
    hwnd != 0 && foreground_window() == hwnd
}

pub fn wait_for_foreground(hwnd: HWND, timeout_ms: u64) -> bool {
    if hwnd == 0 {
        return false;
    }
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        if is_foreground(hwnd) {
            return true;
        }
        if Instant::now() >= deadline {
            return is_foreground(hwnd);
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}

pub fn focus_window(hwnd: HWND) -> bool {
    if hwnd == 0 {
        return false;
    }

    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindowAsync(hwnd, SW_RESTORE);
        }
        if GetForegroundWindow() == hwnd {
            return true;
        }

        let foreground = GetForegroundWindow();
        let my_thread = GetCurrentThreadId() as DWORD;
        let mut foreground_thread = 0u32;
        let mut attached = false;

        if foreground != 0 {
            foreground_thread = GetWindowThreadProcessId(foreground, &mut foreground_thread);
            if foreground_thread != 0 && foreground_thread != my_thread {
                attached = AttachThreadInput(my_thread, foreground_thread, 1) != 0;
            }
        }

        let _ = SetForegroundWindow(hwnd);
        if attached {
            let _ = AttachThreadInput(my_thread, foreground_thread, 0);
        }
        if wait_for_foreground(hwnd, 400) {
            return true;
        }

        SwitchToThisWindow(hwnd, 1);
        wait_for_foreground(hwnd, 500)
    }
}

fn own_window() -> HWND {
    let own_pid = unsafe { GetCurrentProcessId() };
    let mut hwnd = unsafe { GetTopWindow(0) };
    let mut guard = 0;
    while hwnd != 0 && guard < MAX_WINDOWS {
        guard += 1;
        let next = unsafe { GetWindow(hwnd, GW_HWNDNEXT) };
        if unsafe { IsWindowVisible(hwnd) != 0 }
            && window_pid(hwnd) == own_pid
            && window_text(hwnd) == "SD Tool"
        {
            return hwnd;
        }
        hwnd = next;
    }
    0
}

pub fn apply_taskbar_icon() {
    let hwnd = own_window();
    if hwnd == 0 {
        return;
    }
    unsafe {
        let hicon = LoadImageW(
            GetModuleHandleW(std::ptr::null()),
            1 as *const u16,
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        );
        if hicon != 0 {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG, hicon);
        }
    }
}

pub fn bring_own_window_to_front() -> bool {
    let hwnd = own_window();
    if hwnd == 0 {
        return false;
    }
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        // Match Electron's `show(); focus(); moveTop()` behavior. HWND_TOP only
        // raises within the current z-order band, while HWND_TOPMOST puts the
        // overlay above normal windows across every monitor.
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
        BringWindowToTop(hwnd);
    }
    let _ = focus_window(hwnd);
    unsafe {
        // Reassert the topmost band after foreground activation; Windows may
        // reorder windows while the minimized window is being restored.
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
        BringWindowToTop(hwnd);
    }
    true
}

pub fn ensure_game_focus() -> bool {
    let hwnd = find_window(game_window_spec());
    if hwnd == 0 {
        return false;
    }
    focus_window(hwnd)
}

pub fn game_window_spec() -> &'static str {
    "FiveM"
}
