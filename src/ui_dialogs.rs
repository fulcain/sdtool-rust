use crate::error::AppResult;
use crate::hotkeys::{self, validate_keybind};
use crate::ffi::*;

const IDC_DIALOG_EDIT: isize = 200;
const IDC_DIALOG_OK: isize = 201;
const IDC_DIALOG_CANCEL: isize = 202;
const IDC_DIALOG_MODIFIER: isize = 203;
const IDC_DIALOG_KEY: isize = 204;

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

macro_rules! sty {
    ($($e:expr),*) => {
        {
            let mut v: u32 = 0;
            $(
                v |= $e as u32;
            )*
            v
        }
    };
}

pub fn show_input_dialog(parent: HWND, title: &str, current: &str) -> Option<String> {
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };

    let class_name = wide("SDToolInputDialog");
    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();

    let dlg = unsafe {
        CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE,
            class_name.as_ptr(),
            title_w.as_ptr(),
            sty!(WS_POPUP, WS_CAPTION, WS_SYSMENU, DS_MODALFRAME, WS_VISIBLE),
            100, 100, 320, 160,
            parent,
            0 as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    if dlg == 0 {
        return None;
    }

    let title_text_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let _ = unsafe {
        CreateWindowExW(
            0,
            wide("STATIC").as_ptr(),
            title_text_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE),
            15, 15, 290, 20,
            dlg,
            0 as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let current_w: Vec<u16> = current.encode_utf16().chain(std::iter::once(0)).collect();
    let edit = unsafe {
        CreateWindowExW(
            WS_EX_CLIENTEDGE,
            wide("EDIT").as_ptr(),
            current_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE, ES_AUTOHSCROLL, WS_BORDER),
            15, 45, 290, 24,
            dlg,
            IDC_DIALOG_EDIT as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let _ = unsafe {
        CreateWindowExW(
            0,
            wide("BUTTON").as_ptr(),
            "OK\0".as_ptr() as *const u16,
            sty!(WS_CHILD, WS_VISIBLE, BS_DEFPUSHBUTTON),
            75, 85, 80, 28,
            dlg,
            IDC_DIALOG_OK as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let _ = unsafe {
        CreateWindowExW(
            0,
            wide("BUTTON").as_ptr(),
            "Cancel\0".as_ptr() as *const u16,
            sty!(WS_CHILD, WS_VISIBLE),
            165, 85, 80, 28,
            dlg,
            IDC_DIALOG_CANCEL as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    unsafe {
        SetFocus(edit);
        SendMessageW(edit, EM_SETSEL, 0, -1isize as LPARAM);
    }

    let result = run_dialog_loop(dlg);

    if !result {
        unsafe { DestroyWindow(dlg); }
        return None;
    }

    let text = unsafe {
        let len = GetWindowTextLengthW(edit) as usize;
        let mut buffer = vec![0u16; len + 1];
        GetWindowTextW(edit, buffer.as_mut_ptr(), buffer.len() as i32);
        String::from_utf16_lossy(&buffer[..len])
    };

    unsafe { DestroyWindow(dlg); }

    if text.trim().is_empty() {
        None
    } else {
        Some(text.trim().to_string())
    }
}

pub fn show_keybind_dialog(parent: HWND, title: &str, current_mod: &str, current_key: &str) -> Option<String> {
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };

    let class_name = wide("SDToolKeybindDialog");
    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();

    let dlg = unsafe {
        CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE,
            class_name.as_ptr(),
            title_w.as_ptr(),
            sty!(WS_POPUP, WS_CAPTION, WS_SYSMENU, DS_MODALFRAME, WS_VISIBLE),
            100, 100, 340, 200,
            parent,
            0 as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    if dlg == 0 {
        return None;
    }

    let title_text_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let _ = unsafe {
        CreateWindowExW(
            0,
            wide("STATIC").as_ptr(),
            title_text_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE),
            15, 15, 310, 20,
            dlg,
            0 as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let mod_label_w: Vec<u16> = "Modifier:".encode_utf16().chain(std::iter::once(0)).collect();
    let _ = unsafe {
        CreateWindowExW(
            0,
            wide("STATIC").as_ptr(),
            mod_label_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE),
            15, 50, 70, 16,
            dlg,
            0 as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let mod_default = if current_mod.is_empty() { "(blank)" } else { current_mod };
    let mod_w: Vec<u16> = mod_default.encode_utf16().chain(std::iter::once(0)).collect();
    let modifier = unsafe {
        CreateWindowExW(
            WS_EX_CLIENTEDGE,
            wide("COMBOBOX").as_ptr(),
            mod_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE, CBS_DROPDOWNLIST, WS_VSCROLL),
            90, 46, 220, 120,
            dlg,
            IDC_DIALOG_MODIFIER as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let modifiers = ["(blank)", "Ctrl", "Alt", "Shift", "Ctrl+Shift", "Ctrl+Alt", "Alt+Shift", "Ctrl+Alt+Shift"];
    for m in &modifiers {
        let mw: Vec<u16> = m.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { SendMessageW(modifier, CB_ADDSTRING, 0, mw.as_ptr() as LPARAM); }
    }
    let mod_default_index = modifiers.iter().position(|m| *m == mod_default).unwrap_or(0);
    unsafe { SendMessageW(modifier, CB_SETCURSEL, mod_default_index, 0); }

    let key_label_w: Vec<u16> = "Key:".encode_utf16().chain(std::iter::once(0)).collect();
    let _ = unsafe {
        CreateWindowExW(
            0,
            wide("STATIC").as_ptr(),
            key_label_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE),
            15, 85, 40, 16,
            dlg,
            0 as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let key_w: Vec<u16> = current_key.encode_utf16().chain(std::iter::once(0)).collect();
    let key = unsafe {
        CreateWindowExW(
            WS_EX_CLIENTEDGE,
            wide("COMBOBOX").as_ptr(),
            key_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE, CBS_DROPDOWNLIST, WS_VSCROLL),
            90, 81, 220, 200,
            dlg,
            IDC_DIALOG_KEY as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let key_options = hotkey_key_options();
    for k in &key_options {
        let kw: Vec<u16> = k.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { SendMessageW(key, CB_ADDSTRING, 0, kw.as_ptr() as LPARAM); }
    }
    let key_default_index = key_options.iter().position(|k| k.eq_ignore_ascii_case(current_key)).unwrap_or(0);
    unsafe { SendMessageW(key, CB_SETCURSEL, key_default_index, 0); }

    let ok_w: Vec<u16> = "Save\0".encode_utf16().chain(std::iter::once(0)).collect();
    let _ = unsafe {
        CreateWindowExW(
            0,
            wide("BUTTON").as_ptr(),
            ok_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE, BS_DEFPUSHBUTTON),
            75, 130, 80, 28,
            dlg,
            IDC_DIALOG_OK as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    let cancel_w: Vec<u16> = "Cancel\0".encode_utf16().chain(std::iter::once(0)).collect();
    let _ = unsafe {
        CreateWindowExW(
            0,
            wide("BUTTON").as_ptr(),
            cancel_w.as_ptr(),
            sty!(WS_CHILD, WS_VISIBLE),
            185, 130, 80, 28,
            dlg,
            IDC_DIALOG_CANCEL as HMENU,
            hinst,
            std::ptr::null_mut(),
        )
    };

    unsafe { SetFocus(key); }

    let result = run_dialog_loop(dlg);

    if !result {
        unsafe { DestroyWindow(dlg); }
        return None;
    }

    let mod_idx = unsafe { SendMessageW(modifier, CB_GETCURSEL, 0, 0 as LPARAM) } as i32;
    let key_idx = unsafe { SendMessageW(key, CB_GETCURSEL, 0, 0 as LPARAM) } as i32;

    unsafe { DestroyWindow(dlg); }

    if key_idx < 0 {
        return None;
    }

    let mod_str = modifiers.get(mod_idx as usize).copied().unwrap_or("");
    let key_str = key_options.get(key_idx as usize).cloned().unwrap_or_default();

    if key_str.is_empty() {
        return None;
    }

    let combined = if mod_str.is_empty() || mod_str == "(blank)" {
        key_str
    } else {
        format!("{}+{}", mod_str, key_str)
    };

    if validate_keybind(&combined) {
        Some(combined)
    } else {
        None
    }
}

pub fn show_message_dialog(parent: HWND, title: &str, message: &str) {
    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let msg_w: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(
            parent,
            msg_w.as_ptr(),
            title_w.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

pub fn show_warning_dialog(parent: HWND, title: &str, message: &str) {
    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let msg_w: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(
            parent,
            msg_w.as_ptr(),
            title_w.as_ptr(),
            MB_OK | MB_ICONWARNING,
        );
    }
}

pub fn show_confirm_dialog(parent: HWND, title: &str, message: &str) -> bool {
    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let msg_w: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let result = MessageBoxW(
            parent,
            msg_w.as_ptr(),
            title_w.as_ptr(),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        );
        result == IDYES as i32
    }
}

fn run_dialog_loop(dlg: HWND) -> bool {
    unsafe {
        let mut msg = std::mem::MaybeUninit::<MSG>::uninit();
        loop {
            let b = GetMessageW(msg.as_mut_ptr(), 0 as HWND, 0, 0);
            if b == 0 || b == -1 {
                break;
            }
            if IsWindow(dlg) == 0 || IsWindowVisible(dlg) == 0 {
                break;
            }
            if IsDialogMessageW(dlg, msg.as_mut_ptr()) != 0 {
                continue;
            }
            TranslateMessage(msg.as_ptr());
            DispatchMessageW(msg.as_ptr());
            if IsWindow(dlg) == 0 || IsWindowVisible(dlg) == 0 {
                break;
            }
        }
        let result = GetPropW(dlg, wide("DialogResult").as_ptr()) == 1;
        RemovePropW(dlg, wide("DialogResult").as_ptr());
        result
    }
}

unsafe extern "system" fn dialog_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = LOWORD(wparam as isize) as u16;
            match id {
                id if id == IDC_DIALOG_OK as u16 => {
                    SetPropW(hwnd, wide("DialogResult").as_ptr(), 1);
                    PostMessageW(hwnd, WM_CLOSE, 0, 0 as LPARAM);
                    0
                }
                id if id == IDC_DIALOG_CANCEL as u16 => {
                    SetPropW(hwnd, wide("DialogResult").as_ptr(), 2);
                    PostMessageW(hwnd, WM_CLOSE, 0, 0 as LPARAM);
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
        WM_CLOSE => {
            if GetPropW(hwnd, wide("DialogResult").as_ptr()) == 0 {
                SetPropW(hwnd, wide("DialogResult").as_ptr(), 2);
            }
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn keybind_dialog_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = LOWORD(wparam as isize) as u16;
            let notify = HIWORD(wparam as isize) as u16;
            match id {
                id if id == IDC_DIALOG_OK as u16 => {
                    if notify == BN_CLICKED as u16 {
                        SetPropW(hwnd, wide("DialogResult").as_ptr(), 1);
                        PostMessageW(hwnd, WM_CLOSE, 0, 0 as LPARAM);
                    }
                    0
                }
                id if id == IDC_DIALOG_CANCEL as u16 => {
                    if notify == BN_CLICKED as u16 {
                        SetPropW(hwnd, wide("DialogResult").as_ptr(), 2);
                        PostMessageW(hwnd, WM_CLOSE, 0, 0 as LPARAM);
                    }
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
        WM_CLOSE => {
            if GetPropW(hwnd, wide("DialogResult").as_ptr()) == 0 {
                SetPropW(hwnd, wide("DialogResult").as_ptr(), 2);
            }
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn hotkey_key_options() -> Vec<String> {
    let mut opts = Vec::new();
    for i in 0..=9 { opts.push(i.to_string()); }
    for c in b'a'..=b'z' { opts.push(char::from(c).to_uppercase().to_string()); }
    opts.extend(["Up", "Down", "Left", "Right"].iter().map(|s| s.to_string()));
    for i in 1..=12 { opts.push(format!("F{}", i)); }
    for i in 0..=9 { opts.push(format!("Num{}", i)); }
    opts.extend(["NumDiv", "NumMult", "NumSub", "NumAdd", "NumEnter"].iter().map(|s| s.to_string()));
    opts.extend(["Space", "Insert", "Delete", "Home", "End", "PageUp", "PageDown", "Backspace"].iter().map(|s| s.to_string()));
    opts
}

pub fn register_dialog_classes() {
    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };
    let input_class_name = wide("SDToolInputDialog");
    let keybind_class_name = wide("SDToolKeybindDialog");

    let wnd_class = WNDCLASSW {
        lpfnWndProc: Some(dialog_proc),
        hInstance: hinst,
        lpszClassName: input_class_name.as_ptr(),
        hIcon: 0,
        hCursor: 0,
        hbrBackground: 0,
        lpszMenuName: std::ptr::null(),
        cbClsExtra: 0,
        cbWndExtra: 0,
        style: 0,
    };
    unsafe { RegisterClassW(&wnd_class); }

    let wnd_class2 = WNDCLASSW {
        lpfnWndProc: Some(keybind_dialog_proc),
        hInstance: hinst,
        lpszClassName: keybind_class_name.as_ptr(),
        hIcon: 0,
        hCursor: 0,
        hbrBackground: 0,
        lpszMenuName: std::ptr::null(),
        cbClsExtra: 0,
        cbWndExtra: 0,
        style: 0,
    };
    unsafe { RegisterClassW(&wnd_class2); }
}
