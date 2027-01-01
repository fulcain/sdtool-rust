use crate::commands::{self, CommandStatus, execute_actions_async};
use crate::focus::{self, find_window, focus_window, foreground_window, game_window_spec};
use crate::hotkeys::{self, HotkeyManager};
use crate::menu_model::{self, MenuItem, MenuItemKind};
use crate::settings::{self, Keybinds, Settings, Sib, WindowState};
use crate::ui_dialogs::{show_input_dialog, show_keybind_dialog, show_confirm_dialog, show_message_dialog};
use crate::error::AppResult;
use crate::ffi::*;
use std::sync::mpsc;

const APP_CLASS: &str = "SDToolWindowClass";
const APP_TITLE: &str = "SD Tool";

const IDC_LIST: isize = 100;
const IDC_BACK_BUTTON: isize = 101;
const IDC_CLOSE_BUTTON: isize = 102;
const IDC_FOOTER: isize = 103;

const WM_CMD_STATUS: u32 = 0x8001;
const WM_CMD_KEYPRESS: u32 = 0x800A;
const WM_CMD_COMMAND: u32 = 0x8014;
const NM_CUSTOMDRAW_CODE: i32 = -12;
const CDDS_PREPAINT: u32 = 0x00000001;
const CDDS_ITEMPREPAINT: u32 = 0x00010001;
const CDDS_SUBITEM: u32 = 0x00020000;
const CDRF_DODEFAULT: isize = 0x00000000;
const CDRF_NEWFONT: isize = 0x00000002;
const CDRF_NOTIFYITEMDRAW: isize = 0x00000020;
const CDRF_NOTIFYSUBITEMDRAW: isize = 0x00000020;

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

pub struct UiState {
    pub hwnd: HWND,
    pub hwnd_list: HWND,
    pub hwnd_back: HWND,
    pub hwnd_close: HWND,
    pub hwnd_footer: HWND,
    pub settings: Settings,
    pub keybinds: Keybinds,
    pub sib: Sib,
    pub menu_model: menu_model::MenuModel,
    pub menu_stack: Vec<Vec<MenuItem>>,
    pub index_stack: Vec<usize>,
    pub current_index: usize,
    pub in_progress: bool,
    pub status_tx: Option<mpsc::Sender<CommandStatus>>,
    pub hotkey_manager: Option<HotkeyManager>,
    pub window_state: WindowState,
    pub always_on_top: bool,
}

impl UiState {
    pub fn new() -> Self {
        Self {
            hwnd: 0,
            hwnd_list: 0,
            hwnd_back: 0,
            hwnd_close: 0,
            hwnd_footer: 0,
            settings: Settings::default(),
            keybinds: Keybinds::default(),
            sib: Sib::default(),
            menu_model: menu_model::MenuModel::default(),
            menu_stack: Vec::new(),
            index_stack: Vec::new(),
            current_index: 0,
            in_progress: false,
            status_tx: None,
            hotkey_manager: None,
            window_state: WindowState::default(),
            always_on_top: true,
        }
    }
}

pub unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Windows sends WM_CREATE before GWLP_USERDATA is populated. Install the
    // state supplied through CREATESTRUCT before looking it up below.
    if msg == WM_CREATE {
        let cs = lparam as *const CREATESTRUCTW;
        if cs.is_null() {
            return -1;
        }
        let state_ptr = (*cs).lpCreateParams as *mut UiState;
        if state_ptr.is_null() {
            return -1;
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA.try_into().unwrap(), state_ptr as isize);
        let state = &mut *state_ptr;
        state.hwnd = hwnd;
        if ui_create_controls(state).is_err() || ui_render_menu(state).is_err() {
            return -1;
        }
        return 0;
    }

    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA.try_into().unwrap()) as *mut UiState;
    if state_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *state_ptr;

    match msg {
        WM_SIZE => {
            let _ = ui_layout(state);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_COMMAND => {
            let notify_code = HIWORD(wparam as isize) as u16;
            let ctrl_id = LOWORD(wparam as isize) as u16;
            if ctrl_id == IDC_BACK_BUTTON as u16 && notify_code == BN_CLICKED as u16 {
                ui_go_back(state);
            }
            if ctrl_id == IDC_CLOSE_BUTTON as u16 && notify_code == BN_CLICKED as u16 {
                PostQuitMessage(0);
            }
            0
        }
        WM_NOTIFY => {
            let nmhdr = &*(lparam as *const NMHDR);
            if nmhdr.hwndFrom == state.hwnd_list {
                if nmhdr.code == NM_CUSTOMDRAW_CODE {
                    let draw = &mut *(lparam as *mut NMLVCUSTOMDRAW);
                    if draw.dwDrawStage == CDDS_PREPAINT {
                        return CDRF_NOTIFYITEMDRAW;
                    }
                    if draw.dwDrawStage == CDDS_ITEMPREPAINT {
                        return CDRF_NOTIFYSUBITEMDRAW;
                    }
                    if draw.dwDrawStage == (CDDS_ITEMPREPAINT | CDDS_SUBITEM) {
                        let is_current = draw.dwItemSpec == state.current_index;
                        draw.clrText = if is_current {
                            color_ref(255, 255, 255)
                        } else {
                            color_ref(235, 240, 248)
                        };
                        draw.clrTextBk = if is_current {
                            color_ref(24, 105, 137)
                        } else {
                            color_ref(25, 30, 40)
                        };
                        return CDRF_NEWFONT;
                    }
                    return CDRF_DODEFAULT;
                }
                match nmhdr.code {
                    NM_CLICK => {
                        let click = &*(lparam as *const NMLISTVIEW);
                        if click.iItem >= 0 {
                            state.current_index = click.iItem as usize;
                            ui_select_row(state);
                            // Defer activation briefly so a double-click can
                            // cancel the pending single-click activation.
                            SetTimer(hwnd, 3, 250, std::ptr::null_mut());
                        }
                    }
                    NM_DBLCLK => {
                        KillTimer(hwnd, 3);
                        ui_activate_current(state, true);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_KEYDOWN => {
            let vk = wparam as usize;
            if vk == VK_UP as usize {
                ui_handle_keypress(state, "Up");
                0
            } else if vk == VK_DOWN as usize {
                ui_handle_keypress(state, "Down");
                0
            } else if vk == VK_RETURN as usize {
                ui_activate_current(state, false);
                0
            } else if vk == VK_BACK as usize {
                ui_go_back(state);
                0
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_HOTKEY => {
            let id = HotkeyManager::id_from_wparam(wparam as usize);
            if let Some(hm) = state.hotkey_manager.as_mut() {
                hm.on_hotkey(id);
            }
            0
        }
        WM_CMD_STATUS => {
            let status = Box::from_raw(lparam as *mut CommandStatus);
            match status.as_ref() {
                CommandStatus::InProgress => {
                    state.in_progress = true;
                    ui_update_footer(state, "In Progress");
                }
                CommandStatus::Completed => {
                    state.in_progress = false;
                    ui_update_footer(state, "Completed");
                    SetTimer(hwnd, 1, 750, std::ptr::null_mut());
                }
                CommandStatus::Failed(msg) => {
                    state.in_progress = false;
                    ui_update_footer(state, &format!("Failed: {}", msg));
                    SetTimer(hwnd, 1, 750, std::ptr::null_mut());
                }
            }
            drop(status);
            0
        }
        WM_CMD_KEYPRESS => {
            let key_ptr = wparam as *const u16;
            if !key_ptr.is_null() {
                let key = read_wide_ptr(key_ptr);
                ui_handle_keypress(state, &key);
            }
            0
        }
        WM_CMD_COMMAND => {
            let cmd_ptr = wparam as *const u16;
            if !cmd_ptr.is_null() {
                let cmd = read_wide_ptr(cmd_ptr);
                ui_handle_command(state, &cmd);
            }
            0
        }
        WM_TIMER => {
            if wparam == 1 {
                KillTimer(hwnd, 1);
                if !state.in_progress {
                    ui_update_footer(state, "");
                }
            } else if wparam == 3 {
                KillTimer(hwnd, 3);
                ui_activate_current(state, true);
            }
            0
        }
        WM_DESTROY => {
            if let Some(hm) = state.hotkey_manager.as_mut() {
                hm.unregister_all();
            }
            let _ = state.window_state.save();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn read_wide_ptr(ptr: *const u16) -> String {
    let mut len = 0;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
}

unsafe fn ui_create_controls(state: &mut UiState) -> AppResult<()> {
    let hinst = GetModuleHandleW(std::ptr::null());

    let list_class: Vec<u16> = WC_LISTVIEW.encode_utf16().chain(std::iter::once(0)).collect();
    state.hwnd_list = CreateWindowExW(
        WS_EX_CLIENTEDGE,
        list_class.as_ptr(),
        "".encode_utf16().chain(std::iter::once(0)).collect::<Vec<_>>().as_ptr(),
        sty!(WS_CHILD, WS_VISIBLE, LVS_REPORT, LVS_SHOWSELALWAYS, LVS_NOCOLUMNHEADER, WS_VSCROLL, WS_BORDER),
        0, 40, 0, 0,
        state.hwnd,
        IDC_LIST as HMENU,
        hinst,
        std::ptr::null_mut(),
    );
    SendMessageW(state.hwnd_list, LVM_SETBKCOLOR, 0, color_ref(25, 30, 40) as LPARAM);
    SendMessageW(state.hwnd_list, LVM_SETTEXTCOLOR, 0, color_ref(235, 240, 248) as LPARAM);
    SendMessageW(state.hwnd_list, LVM_SETTEXTBKCOLOR, 0, u32::MAX as LPARAM);
    SendMessageW(
        state.hwnd_list,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as WPARAM,
        (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as LPARAM,
    );

    let add_col = |sub_item: i32, text: &str, width: i32| {
        let mut buf: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let col = LVCOLUMNW {
            mask: LVCF_TEXT | LVCF_FMT | LVCF_WIDTH,
            fmt: LVCFMT_LEFT as i32,
            cx: width,
            pszText: buf.as_mut_ptr(),
            cchTextMax: text.len() as i32,
            iSubItem: sub_item,
            iImage: 0,
            lParam: 0,
        };
        SendMessageW(state.hwnd_list, LVM_INSERTCOLUMNW, sub_item as WPARAM, &col as *const _ as LPARAM);
    };
    add_col(0, "Menu Item", 290);
    add_col(1, "", 36);

    state.hwnd_back = CreateWindowExW(
        0,
        "BUTTON\0".as_ptr() as *const u16,
        "Back\0".as_ptr() as *const u16,
        sty!(WS_CHILD, WS_VISIBLE, BS_PUSHBUTTON),
        5, 5, 70, 28,
        state.hwnd,
        IDC_BACK_BUTTON as HMENU,
        hinst,
        std::ptr::null_mut(),
    );

    state.hwnd_close = CreateWindowExW(
        0,
        "BUTTON\0".as_ptr() as *const u16,
        "Close\0".as_ptr() as *const u16,
        sty!(WS_CHILD, WS_VISIBLE, BS_PUSHBUTTON),
        80, 5, 70, 28,
        state.hwnd,
        IDC_CLOSE_BUTTON as HMENU,
        hinst,
        std::ptr::null_mut(),
    );

    state.hwnd_footer = CreateWindowExW(
        0,
        "STATIC\0".as_ptr() as *const u16,
        "".encode_utf16().chain(std::iter::once(0)).collect::<Vec<_>>().as_ptr(),
        sty!(WS_CHILD, WS_VISIBLE, SS_CENTER, SS_SUNKEN),
        0, 0, 0, 20,
        state.hwnd,
        IDC_FOOTER as HMENU,
        hinst,
        std::ptr::null_mut(),
    );

    Ok(())
}

pub unsafe fn ui_layout(state: &UiState) -> AppResult<()> {
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetClientRect(state.hwnd, &mut rect);
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;

    MoveWindow(state.hwnd_back, 5, 5, 70, 28, 1);
    MoveWindow(state.hwnd_close, 80, 5, 70, 28, 1);
    MoveWindow(state.hwnd_list, 0, 40, width, height.saturating_sub(60), 1);
    MoveWindow(state.hwnd_footer, 0, height.saturating_sub(20), width, 20, 1);
    Ok(())
}

pub fn ui_render_menu(state: &mut UiState) -> AppResult<()> {
    unsafe {
        SendMessageW(state.hwnd_list, LVM_DELETEALLITEMS, 0, 0 as LPARAM);

        let menu = current_menu(state);

        for (i, item) in menu.iter().enumerate() {
            let marker = match &item.kind {
                MenuItemKind::Submenu(_) => "▶",
                MenuItemKind::Action(_) => "⚡",
                _ => "",
            };

            let display_name = if i == state.current_index {
                format!("▶  {}", item.name)
            } else {
                format!("   {}", item.name)
            };
            let name_w: Vec<u16> = display_name.encode_utf16().chain(std::iter::once(0)).collect();
            let marker_w: Vec<u16> = marker.encode_utf16().chain(std::iter::once(0)).collect();
            let name_len = name_w.len().saturating_sub(1) as i32;

            let mut lvitem = LVITEMW {
                mask: LVIF_TEXT,
                iItem: i as i32,
                iSubItem: 0,
                state: 0,
                stateMask: 0,
                pszText: name_w.as_ptr() as *mut u16,
                cchTextMax: name_len,
                iImage: 0,
                lParam: 0,
            };
            SendMessageW(state.hwnd_list, LVM_INSERTITEMW, 0, &lvitem as *const _ as LPARAM);

            lvitem.iSubItem = 1;
            lvitem.pszText = marker_w.as_ptr() as *mut u16;
            lvitem.cchTextMax = marker.len() as i32;
            SendMessageW(state.hwnd_list, LVM_SETITEMW, 0, &lvitem as *const _ as LPARAM);
        }

        let count = SendMessageW(state.hwnd_list, LVM_GETITEMCOUNT, 0, 0 as LPARAM) as usize;
        if count > 0 {
            let idx = state.current_index.min(count.saturating_sub(1));
            set_list_item_state(state.hwnd_list, idx, LVIS_SELECTED | LVIS_FOCUSED);
            SendMessageW(state.hwnd_list, LVM_ENSUREVISIBLE, idx as WPARAM, 0);
        }
        SetFocus(state.hwnd_list);

        let can_go_back = !state.menu_stack.is_empty();
        ShowWindow(state.hwnd_back, if can_go_back { SW_SHOW } else { SW_HIDE });
    }
    Ok(())
}

pub fn ui_activate_current(state: &mut UiState, _from_mouse: bool) {
    if state.in_progress {
        return;
    }

    let menu = current_menu(state);
    let item = match menu.get(state.current_index) {
        Some(i) => i.clone(),
        None => return,
    };

    match item.kind {
        MenuItemKind::Submenu(children) => {
            state.menu_stack.push(children);
            state.index_stack.push(state.current_index);
            state.current_index = 0;
            let _ = ui_render_menu(state);
        }
        MenuItemKind::Action(actions) => {
            let mut cmd_actions = Vec::new();
            let mut settings_changed = false;
            let mut navigate_back = false;
            for action in actions {
                match action {
                    menu_model::Action::Send(s) => cmd_actions.push(commands::Action::Send(s)),
                    menu_model::Action::SendKey(s) => cmd_actions.push(commands::Action::SendKey(s)),
                    menu_model::Action::SendString(s) => cmd_actions.push(commands::Action::SendString(s)),
                    menu_model::Action::Delay(ms) => cmd_actions.push(commands::Action::Delay(ms)),
                    menu_model::Action::Required(v) => cmd_actions.push(commands::Action::Required(v)),
                    menu_model::Action::SetSetting { setting, value } => {
                        state.settings.insert(setting, serde_json::Value::String(value));
                        settings_changed = true;
                    }
                    menu_model::Action::NavigateBack => navigate_back = true,
                    menu_model::Action::Keybind { keybind_id } => {
                        let current = state.keybinds.get(&keybind_id).and_then(|v| v.as_deref()).unwrap_or("");
                        let (modifier, key) = current.rsplit_once('+').map(|(m, k)| (m, k)).unwrap_or(("", current));
                        if let Some(binding) = show_keybind_dialog(state.hwnd, &format!("Assign key: {}", keybind_id), modifier, key) {
                            state.keybinds.insert(keybind_id, Some(binding));
                            match state.keybinds.save() {
                                Ok(()) => {
                                    let _ = register_hotkeys(state);
                                    ui_refresh_menu(state);
                                }
                                Err(e) => show_message_dialog(state.hwnd, "Could not save keybind", &e.to_string()),
                            }
                        }
                    }
                    menu_model::Action::DeleteKeybind { keybind_id, .. } => {
                        if show_confirm_dialog(state.hwnd, "Delete keybind", &format!("Remove the keybind for {}?", keybind_id)) {
                            state.keybinds.remove(&keybind_id);
                            state.settings.insert(format!("deleted_keybinds_{}", keybind_id), serde_json::Value::Bool(true));
                            let _ = state.keybinds.save();
                            let _ = state.settings.save();
                            let _ = register_hotkeys(state);
                            ui_refresh_menu(state);
                        }
                    }
                    _ => {}
                }
            }
            if settings_changed {
                let _ = state.settings.save();
            }
            if navigate_back {
                ui_go_back(state);
            }
            if cmd_actions.is_empty() {
                let _ = ui_render_menu(state);
                return;
            }
            let settings = state.settings.clone();
            let tx = state.status_tx.take().unwrap();
            state.in_progress = true;
            ui_update_footer(state, "In Progress");
            state.status_tx = Some(tx.clone());
            execute_actions_async(cmd_actions, settings, tx);
        }
        MenuItemKind::Setting { setting } => {
            let current = state.settings.get_str(&setting);
            if let Some(value) = show_input_dialog(state.hwnd, &format!("Set {}", setting), &current) {
                let sanitized = sanitize_input(&value, 10000);
                state.settings.insert(&setting, serde_json::Value::String(sanitized));
                let _ = state.settings.save();
                let _ = ui_render_menu(state);
            }
        }
        MenuItemKind::Toggle { setting } => {
            let current = state.settings.get_bool(&setting);
            state.settings.insert(&setting, serde_json::Value::Bool(!current));
            let _ = state.settings.save();
            let _ = ui_render_menu(state);
        }
        MenuItemKind::Colours { setting } => {
            let children = colours_menu(&setting);
            state.menu_stack.push(children.clone());
            state.index_stack.push(state.current_index);
            state.current_index = 0;
            let _ = ui_render_menu(state);
        }
        MenuItemKind::Locations { setting } => {
            let children = locations_menu(&setting);
            state.menu_stack.push(children.clone());
            state.index_stack.push(state.current_index);
            state.current_index = 0;
            let _ = ui_render_menu(state);
        }
    }
}

fn current_menu(state: &UiState) -> Vec<MenuItem> {
    let mut menu = state
        .menu_stack
        .last()
        .cloned()
        .unwrap_or_else(|| state.menu_model.top_level.clone());
    if !state.menu_stack.is_empty() {
        menu.insert(
            0,
            MenuItem::action(
                "",
                "‹ Back",
                vec![menu_model::Action::NavigateBack],
            ),
        );
    }
    menu
}

pub fn ui_go_back(state: &mut UiState) {
    if !state.menu_stack.is_empty() {
        state.current_index = state.index_stack.pop().unwrap_or(0);
        state.menu_stack.pop();
        let _ = ui_render_menu(state);
    }
}

pub fn ui_refresh_menu(state: &mut UiState) {
    state.menu_model = menu_model::MenuModel::generate(&state.settings, &state.keybinds);
    state.menu_stack.clear();
    state.index_stack.clear();
    state.current_index = 0;
    let _ = ui_render_menu(state);
}

pub fn ui_update_footer(state: &mut UiState, text: &str) {
    unsafe {
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        SetWindowTextW(state.hwnd_footer, wide.as_ptr());
    }
}

fn ui_render_dynamic(state: &mut UiState, children: Vec<MenuItem>) {
    unsafe {
        SendMessageW(state.hwnd_list, LVM_DELETEALLITEMS, 0, 0 as LPARAM);
        for (i, item) in children.iter().enumerate() {
            let marker = match &item.kind {
                MenuItemKind::Submenu(_) => "▶",
                MenuItemKind::Action(_) => "⚡",
                _ => "",
            };
            let display_name = if i == state.current_index {
                format!("▶  {}", item.name)
            } else {
                format!("   {}", item.name)
            };
            let name_w: Vec<u16> = display_name.encode_utf16().chain(std::iter::once(0)).collect();
            let marker_w: Vec<u16> = marker.encode_utf16().chain(std::iter::once(0)).collect();
            let name_len = name_w.len().saturating_sub(1) as i32;
            let mut lvitem = LVITEMW {
                mask: LVIF_TEXT,
                iItem: i as i32,
                iSubItem: 0,
                state: 0,
                stateMask: 0,
                pszText: name_w.as_ptr() as *mut u16,
                cchTextMax: name_len,
                iImage: 0,
                lParam: 0,
            };
            SendMessageW(state.hwnd_list, LVM_INSERTITEMW, 0, &lvitem as *const _ as LPARAM);
            lvitem.iSubItem = 1;
            lvitem.pszText = marker_w.as_ptr() as *mut u16;
            lvitem.cchTextMax = marker.len() as i32;
            SendMessageW(state.hwnd_list, LVM_SETITEMW, 0, &lvitem as *const _ as LPARAM);
        }
    }
}

pub fn ui_handle_keypress(state: &mut UiState, key: &str) {
    if state.in_progress {
        return;
    }
    let count = unsafe { SendMessageW(state.hwnd_list, LVM_GETITEMCOUNT, 0, 0 as LPARAM) as usize };
    if count == 0 {
        return;
    }
    match key {
        "Up" => {
            state.current_index = state.current_index.saturating_sub(1);
            if state.current_index >= count {
                state.current_index = count - 1;
            }
        }
        "Down" => {
            state.current_index += 1;
            if state.current_index >= count {
                state.current_index = 0;
            }
        }
        "Back" => {
            ui_go_back(state);
            return;
        }
        "Enter" => {
            ui_activate_current(state, false);
            return;
        }
        _ => return,
    }
    ui_select_row(state);
}

fn ui_select_row(state: &mut UiState) {
    let _ = ui_render_menu(state);
}

unsafe fn set_list_item_state(hwnd: HWND, index: usize, state: u32) {
    let item = LVITEMW {
        mask: LVIF_STATE,
        iItem: if index == usize::MAX { -1 } else { index as i32 },
        iSubItem: 0,
        state,
        stateMask: LVIS_SELECTED | LVIS_FOCUSED,
        pszText: std::ptr::null_mut(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
    };
    let item_index = if index == usize::MAX { -1 } else { index as i32 };
    let _ = SendMessageW(hwnd, LVM_SETITEMSTATE, item_index as WPARAM, &item as *const _ as LPARAM);
}

fn color_ref(red: u8, green: u8, blue: u8) -> u32 {
    red as u32 | ((green as u32) << 8) | ((blue as u32) << 16)
}

pub fn ui_handle_command(state: &mut UiState, command: &str) {
    if state.in_progress {
        return;
    }
    let cmd_actions = vec![commands::Action::Send(command.to_string())];
    let settings = state.settings.clone();
    let tx = state.status_tx.take().unwrap();
    state.in_progress = true;
    ui_update_footer(state, "In Progress");
    state.status_tx = Some(tx.clone());
    execute_actions_async(cmd_actions, settings, tx);
}

pub fn forward_status_messages(hwnd: HWND, rx: mpsc::Receiver<CommandStatus>) {
    std::thread::spawn(move || {
        while let Ok(status) = rx.recv() {
            let status_ptr = Box::into_raw(Box::new(status));
            let posted = unsafe { PostMessageW(hwnd, WM_CMD_STATUS, 0, status_ptr as LPARAM) };
            if posted == 0 {
                unsafe { drop(Box::from_raw(status_ptr)); }
                break;
            }
        }
    });
}

pub fn ui_apply_window_state(state: &mut UiState) {
    unsafe {
        MoveWindow(
            state.hwnd,
            state.window_state.x,
            state.window_state.y,
            state.window_state.width,
            state.window_state.height,
            1,
        );
        SetWindowPos(
            state.hwnd,
            if state.always_on_top { HWND_TOPMOST } else { HWND_NOTOPMOST },
            0, 0, 0, 0,
            SWP_NOMOVE | SWP_NOSIZE,
        );
        ShowWindow(state.hwnd, SW_SHOW);
    }
}

pub fn ui_save_window_state(state: &mut UiState) {
    unsafe {
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(state.hwnd, &mut rect);
        state.window_state.x = rect.left;
        state.window_state.y = rect.top;
        state.window_state.width = rect.right - rect.left;
        state.window_state.height = rect.bottom - rect.top;
        SetTimer(state.hwnd, 2, 400, std::ptr::null_mut());
    }
}

pub fn register_hotkeys(state: &mut UiState) -> AppResult<()> {
    if let Some(mut old) = state.hotkey_manager.take() {
        old.unregister_all();
    }
    let mut hm = HotkeyManager::new(state.hwnd);

    let nav_defaults = [
        ("up", "Ctrl+Shift+Up", "Up"),
        ("down", "Ctrl+Shift+Down", "Down"),
        ("back", "Ctrl+Shift+Left", "Back"),
        ("enter", "Ctrl+Shift+Right", "Enter"),
    ];
    for (key_id, default, param) in nav_defaults {
        let kb = state.keybinds.get(key_id).and_then(|v| v.as_deref()).unwrap_or("");
        let kb = if kb.is_empty() { default } else { kb };
        if !kb.is_empty() && hotkeys::validate_keybind(kb) {
            let hwnd = state.hwnd;
            let param = param.to_string();
            let _ = hm.register(kb, move || {
                let mut buf: Vec<u16> = param.encode_utf16().chain(std::iter::once(0)).collect();
                let ptr = buf.as_mut_ptr();
                std::mem::forget(buf);
                unsafe {
                    let _ = PostMessageW(hwnd, WM_CMD_KEYPRESS, ptr as WPARAM, 0 as LPARAM);
                }
            });
        }
    }

    let focus_kb = state.keybinds.get("focus_app").and_then(|v| v.as_deref()).unwrap_or("Ctrl+Shift+Space");
    if !focus_kb.is_empty() && hotkeys::validate_keybind(focus_kb) {
        let hwnd = state.hwnd;
        let _ = hm.register(focus_kb, move || {
            let game = find_window(game_window_spec());
            if game == 0 {
                let foreground = foreground_window();
                if foreground == hwnd {
                    unsafe { ShowWindow(hwnd, SW_MINIMIZE); }
                } else {
                    unsafe { ShowWindow(hwnd, SW_SHOW); }
                    let _ = unsafe { SetForegroundWindow(hwnd) };
                }
            } else if !focus_window(game) {
                let foreground = foreground_window();
                if foreground == hwnd {
                    unsafe { ShowWindow(hwnd, SW_MINIMIZE); }
                } else {
                    unsafe { ShowWindow(hwnd, SW_SHOW); }
                    let _ = unsafe { SetForegroundWindow(hwnd) };
                }
            }
        });
    }

    let cmd_hotkeys = [
        ("cruise_80", "/cruise 80"),
        ("cruise_145", "/cruise 145"),
        ("cruise_120", "/cruise 120"),
        ("gate", "/gate"),
        ("setcall", "/setcall -1"),
        ("delcruiser", "/delcruiser"),
        ("paytoll", "/paytoll"),
        ("take_stinger", "/takestinger"),
        ("copy_lp", "/copy_lp"),
    ];
    for (key_id, command) in cmd_hotkeys {
        let kb = state.keybinds.get(key_id).and_then(|v| v.as_deref()).unwrap_or("");
        if kb.is_empty() || !hotkeys::validate_keybind(kb) {
            continue;
        }
        let hwnd = state.hwnd;
        let command = command.to_string();
        let _ = hm.register(kb, move || {
            let mut buf: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
            let ptr = buf.as_mut_ptr();
            std::mem::forget(buf);
            unsafe {
                let _ = PostMessageW(hwnd, WM_CMD_COMMAND, ptr as WPARAM, 0 as LPARAM);
            }
        });
    }

    if let Some(custom) = state.settings.get("custom_keybinds").and_then(|v| v.as_array()) {
        for item in custom {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let command = item.get("command").and_then(|v| v.as_str()).unwrap_or("");
            let kb = state.keybinds.get(id).and_then(|v| v.as_deref()).unwrap_or("");
            if kb.is_empty() || command.is_empty() || !hotkeys::validate_keybind(kb) {
                continue;
            }
            let hwnd = state.hwnd;
            let command = command.to_string();
            let _ = hm.register(kb, move || {
                let mut buf: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
                let ptr = buf.as_mut_ptr();
                std::mem::forget(buf);
                unsafe {
                    let _ = PostMessageW(hwnd, WM_CMD_COMMAND, ptr as WPARAM, 0 as LPARAM);
                }
            });
        }
    }

    state.hotkey_manager = Some(hm);
    if let Some(manager) = state.hotkey_manager.as_ref() {
        let (registered, attempted, failures) = manager.registration_summary();
        let status = if failures.is_empty() {
            format!("Hotkeys active: {}/{}", registered, attempted)
        } else {
            format!("Hotkeys active: {}/{}; unavailable: {}", registered, attempted, failures.join(", "))
        };
        ui_update_footer(state, &status);
    }
    Ok(())
}

fn sanitize_input(s: &str, max_len: usize) -> String {
    let s: String = s.chars().filter(|c| {
        matches!(c, '\n' | '\t' | '\r') || !c.is_control()
    }).collect();
    let s = s.trim();
    if s.len() > max_len {
        s[..max_len].to_string()
    } else {
        s.to_string()
    }
}

fn colours_menu(setting: &str) -> Vec<MenuItem> {
    let colours = [
        "Black", "White", "Grey", "Red", "Blue", "Green", "Orange", "Yellow",
        "Purple", "Pink", "Chrome",
    ];
    colours
        .iter()
        .map(|c| {
            MenuItem::action(
                "fa-solid fa-spray-can",
                (*c).to_string(),
                vec![
                    menu_model::Action::SetSetting { setting: setting.to_string(), value: c.to_string() },
                    menu_model::Action::NavigateBack,
                ],
            )
        })
        .collect()
}

fn locations_menu(setting: &str) -> Vec<MenuItem> {
    let locations = [
        "Senora Freeway", "Great Ocean Highway", "Los Santos Freeway", "Route 68",
        "Union Road", "East Joshua Road", "Joshua Road", "Senora Way", "Senora Road",
    ];
    locations
        .iter()
        .map(|l| {
            MenuItem::action(
                "fa-solid fa-location-crosshairs",
                (*l).to_string(),
                vec![
                    menu_model::Action::SetSetting { setting: setting.to_string(), value: l.to_string() },
                    menu_model::Action::NavigateBack,
                ],
            )
        })
        .collect()
}
