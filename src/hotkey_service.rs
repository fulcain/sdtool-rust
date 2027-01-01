use crate::ffi::*;
use crate::hotkeys::{self, HotkeyManager};
use crate::settings::{Keybinds, Settings};
use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread::{self, JoinHandle};

const WM_HOTKEY: u32 = 0x0312;
const PM_NOREMOVE: u32 = 0x0000;

#[derive(Debug, Clone)]
pub enum HotkeyEvent {
    Navigate(String),
    Command(String),
    Focus,
}

pub struct HotkeyService {
    thread_id: DWORD,
    thread: Option<JoinHandle<()>>,
}

impl HotkeyService {
    pub fn start(
        keybinds: Keybinds,
        settings: Settings,
        events: Sender<HotkeyEvent>,
    ) -> (Self, String) {
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let thread = thread::spawn(move || hotkey_thread(keybinds, settings, events, ready_tx));
        let (thread_id, summary) = ready_rx.recv().unwrap_or((0, "Hotkeys unavailable".to_string()));
        (Self { thread_id, thread: Some(thread) }, summary)
    }

    pub fn restart(&mut self, keybinds: Keybinds, settings: Settings, events: Sender<HotkeyEvent>) -> String {
        self.stop();
        let (new_service, summary) = Self::start(keybinds, settings, events);
        *self = new_service;
        summary
    }

    fn stop(&mut self) {
        if self.thread_id != 0 {
            unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0); }
            self.thread_id = 0;
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for HotkeyService {
    fn drop(&mut self) { self.stop(); }
}

fn hotkey_thread(
    keybinds: Keybinds,
    settings: Settings,
    events: Sender<HotkeyEvent>,
    ready: SyncSender<(DWORD, String)>,
) {
    let thread_id = unsafe { GetCurrentThreadId() };
    // Create this thread's message queue before reporting readiness, so the
    // owner can always wake it with WM_QUIT during a rebind or shutdown.
    unsafe {
        let mut msg = std::mem::MaybeUninit::<MSG>::uninit();
        PeekMessageW(msg.as_mut_ptr(), 0, 0, 0, PM_NOREMOVE);
    }

    let mut manager = HotkeyManager::new(0);
    register_all(&mut manager, &keybinds, &settings, events);
    let (registered, attempted, failures) = manager.registration_summary();
    let summary = if failures.is_empty() {
        format!("Hotkeys active: {}/{}", registered, attempted)
    } else {
        format!("Hotkeys active: {}/{} · unavailable: {}", registered, attempted, failures.join(", "))
    };
    let _ = ready.send((thread_id, summary));

    unsafe {
        let mut msg = std::mem::MaybeUninit::<MSG>::uninit();
        loop {
            let result = GetMessageW(msg.as_mut_ptr(), 0, 0, 0);
            if result <= 0 { break; }
            let message = msg.assume_init_ref();
            if message.message == WM_HOTKEY {
                manager.on_hotkey(message.wParam as i32);
            }
        }
    }
    manager.unregister_all();
}

fn register_all(manager: &mut HotkeyManager, keybinds: &Keybinds, settings: &Settings, events: Sender<HotkeyEvent>) {
    let nav_defaults = [
        ("up", "Ctrl+Shift+Up", "Up"),
        ("down", "Ctrl+Shift+Down", "Down"),
        ("back", "Ctrl+Shift+Left", "Back"),
        ("enter", "Ctrl+Shift+Right", "Enter"),
    ];
    for (id, default, key) in nav_defaults {
        if settings.keybind_deleted(id) { continue; }
        let binding = keybinds.get(id).and_then(|v| v.as_deref()).filter(|s| !s.is_empty()).unwrap_or(default);
        if hotkeys::validate_keybind(binding) {
            let tx = events.clone();
            let key = key.to_string();
            let _ = manager.register(binding, move || { let _ = tx.send(HotkeyEvent::Navigate(key.clone())); });
        }
    }

    if !settings.keybind_deleted("focus_app") {
        let binding = keybinds.get("focus_app").and_then(|v| v.as_deref()).filter(|s| !s.is_empty()).unwrap_or("Ctrl+Shift+Space");
        if hotkeys::validate_keybind(binding) {
            let tx = events.clone();
            let _ = manager.register(binding, move || {
                // Restore and raise immediately on the hotkey thread. A minimized
                // egui viewport may not repaint to drain the event channel yet.
                crate::focus::bring_own_window_to_front();
                let _ = tx.send(HotkeyEvent::Focus);
            });
        }
    }

    let commands = [
        ("cruise_80", "/cruise 80"), ("cruise_145", "/cruise 145"),
        ("cruise_120", "/cruise 120"), ("gate", "/gate"),
        ("setcall", "/setcall -1"), ("delcruiser", "/delcruiser"),
        ("paytoll", "/paytoll"), ("take_stinger", "/takestinger"),
        ("copy_lp", "/copy_lp"),
    ];
    for (id, command) in commands {
        if settings.keybind_deleted(id) { continue; }
        let Some(binding) = keybinds.get(id).and_then(|v| v.as_deref()).filter(|s| !s.is_empty()) else { continue; };
        if hotkeys::validate_keybind(binding) {
            let tx = events.clone();
            let command = command.to_string();
            let _ = manager.register(binding, move || { let _ = tx.send(HotkeyEvent::Command(command.clone())); });
        }
    }

    if let Some(custom) = settings.get("custom_keybinds").and_then(|v| v.as_array()) {
        for item in custom {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let command = item.get("command").and_then(|v| v.as_str()).unwrap_or("");
            if id.is_empty() || command.is_empty() || settings.keybind_deleted(id) { continue; }
            let Some(binding) = keybinds.get(id).and_then(|v| v.as_deref()).filter(|s| !s.is_empty()) else { continue; };
            if hotkeys::validate_keybind(binding) {
                let tx = events.clone();
                let command = command.to_string();
                let _ = manager.register(binding, move || { let _ = tx.send(HotkeyEvent::Command(command.clone())); });
            }
        }
    }
}
