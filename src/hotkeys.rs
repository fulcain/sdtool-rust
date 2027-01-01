use crate::error::{AppError, AppResult};
use crate::ffi::*;
use std::collections::HashMap;

// Modifier flags (raw values)
const MOD_ALT: UINT = 0x0001;
const MOD_CONTROL: UINT = 0x0002;
const MOD_SHIFT: UINT = 0x0004;
const MOD_WIN: UINT = 0x0008;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    None,
    Alt,
    Ctrl,
    Shift,
    Win,
    AltCtrl,
    AltShift,
    CtrlShift,
    AltCtrlShift,
}

impl Modifier {
    pub fn fs_modifiers(self) -> UINT {
        match self {
            Modifier::None => 0,
            Modifier::Alt => MOD_ALT,
            Modifier::Ctrl => MOD_CONTROL,
            Modifier::Shift => MOD_SHIFT,
            Modifier::Win => MOD_WIN,
            Modifier::AltCtrl => MOD_ALT | MOD_CONTROL,
            Modifier::AltShift => MOD_ALT | MOD_SHIFT,
            Modifier::CtrlShift => MOD_CONTROL | MOD_SHIFT,
            Modifier::AltCtrlShift => MOD_ALT | MOD_CONTROL | MOD_SHIFT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keybind {
    pub modifier: Modifier,
    pub vk: u16,
    pub scan: u16,
}

pub fn parse_keybind(s: &str) -> Option<Keybind> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    let parts: Vec<&str> = s.split('+').collect();
    let last = *parts.last()?;
    let modifier_parts = &parts[..parts.len() - 1];

    let modifier = match modifier_parts {
        [] => Modifier::None,
        ["Ctrl"] => Modifier::Ctrl,
        ["Alt"] => Modifier::Alt,
        ["Shift"] => Modifier::Shift,
        ["Win"] => Modifier::Win,
        ["Ctrl", "Shift"] | ["Shift", "Ctrl"] => Modifier::CtrlShift,
        ["Ctrl", "Alt"] | ["Alt", "Ctrl"] => Modifier::AltCtrl,
        ["Alt", "Shift"] | ["Shift", "Alt"] => Modifier::AltShift,
        ["Ctrl", "Alt", "Shift"] | ["Ctrl", "Shift", "Alt"]
        | ["Alt", "Ctrl", "Shift"] | ["Alt", "Shift", "Ctrl"]
        | ["Shift", "Ctrl", "Alt"] | ["Shift", "Alt", "Ctrl"] => Modifier::AltCtrlShift,
        _ => return None,
    };

    let (vk, scan) = key_name_to_vk(last)?;
    Some(Keybind { modifier, vk, scan })
}

fn key_name_to_vk(name: &str) -> Option<(u16, u16)> {
    let upper = name.to_uppercase();
    match upper.as_str() {
        "A" => Some((0x41, 0x1E)), "B" => Some((0x42, 0x2E)), "C" => Some((0x43, 0x26)),
        "D" => Some((0x44, 0x20)), "E" => Some((0x45, 0x12)), "F" => Some((0x46, 0x21)),
        "G" => Some((0x47, 0x22)), "H" => Some((0x48, 0x23)), "I" => Some((0x49, 0x17)),
        "J" => Some((0x4A, 0x24)), "K" => Some((0x4B, 0x25)), "L" => Some((0x4C, 0x26)),
        "M" => Some((0x4D, 0x32)), "N" => Some((0x4E, 0x31)), "O" => Some((0x4F, 0x18)),
        "P" => Some((0x50, 0x19)), "Q" => Some((0x51, 0x10)), "R" => Some((0x52, 0x13)),
        "S" => Some((0x53, 0x1F)), "T" => Some((0x54, 0x14)), "U" => Some((0x55, 0x16)),
        "V" => Some((0x56, 0x2F)), "W" => Some((0x57, 0x11)), "X" => Some((0x58, 0x2D)),
        "Y" => Some((0x59, 0x15)), "Z" => Some((0x5A, 0x2C)),
        "0" => Some((0x30, 0x0B)), "1" => Some((0x31, 0x02)), "2" => Some((0x32, 0x03)),
        "3" => Some((0x33, 0x04)), "4" => Some((0x34, 0x05)), "5" => Some((0x35, 0x06)),
        "6" => Some((0x36, 0x07)), "7" => Some((0x37, 0x08)), "8" => Some((0x38, 0x09)),
        "9" => Some((0x39, 0x0A)),
        "UP" => Some((0x26, 0x148 | 0x100)), "DOWN" => Some((0x28, 0x150 | 0x100)),
        "LEFT" => Some((0x25, 0x14B | 0x100)), "RIGHT" => Some((0x27, 0x14D | 0x100)),
        "F1" => Some((0x70, 0x3B)), "F2" => Some((0x71, 0x3C)), "F3" => Some((0x72, 0x3D)),
        "F4" => Some((0x73, 0x3E)), "F5" => Some((0x74, 0x3F)), "F6" => Some((0x75, 0x40)),
        "F7" => Some((0x76, 0x41)), "F8" => Some((0x77, 0x42)), "F9" => Some((0x78, 0x43)),
        "F10" => Some((0x79, 0x44)), "F11" => Some((0x7A, 0x57)), "F12" => Some((0x7B, 0x58)),
        "NUM0" => Some((0x60, 0x52)), "NUM1" => Some((0x61, 0x4F)), "NUM2" => Some((0x62, 0x50)),
        "NUM3" => Some((0x63, 0x51)), "NUM4" => Some((0x64, 0x4B)), "NUM5" => Some((0x65, 0x4C)),
        "NUM6" => Some((0x66, 0x4D)), "NUM7" => Some((0x67, 0x47)), "NUM8" => Some((0x68, 0x48)),
        "NUM9" => Some((0x69, 0x49)), "NUMDIV" => Some((0x6F, 0x35 | 0x100)),
        "NUMMULT" => Some((0x6A, 0x37)), "NUMSUB" => Some((0x6D, 0x4A)),
        "NUMADD" => Some((0x6B, 0x4E)), "NUMPADENTER" | "NUMENTER" => Some((0x0D, 0x11C | 0x100)),
        "SPACE" => Some((0x20, 0x39)), "INSERT" => Some((0x2D, 0x152 | 0x100)),
        "DELETE" => Some((0x2E, 0x153 | 0x100)), "HOME" => Some((0x24, 0x147 | 0x100)),
        "END" => Some((0x23, 0x14F | 0x100)), "PAGEUP" => Some((0x21, 0x149 | 0x100)),
        "PAGEDOWN" => Some((0x22, 0x151 | 0x100)), "BACKSPACE" => Some((0x08, 0x0E)),
        _ => None,
    }
}

pub fn validate_keybind(s: &str) -> bool {
    parse_keybind(s).is_some() && s.len() <= 50
}

pub struct HotkeyManager {
    hwnd: HWND,
    next_id: i32,
    callbacks: HashMap<i32, Box<dyn FnMut()>>,
    attempts: usize,
    failures: Vec<String>,
}

impl HotkeyManager {
    pub fn new(hwnd: HWND) -> Self {
        Self { hwnd, next_id: 1, callbacks: HashMap::new(), attempts: 0, failures: Vec::new() }
    }

    pub fn register(&mut self, keybind: &str, callback: impl FnMut() + 'static) -> AppResult<i32> {
        self.attempts += 1;
        let kb = parse_keybind(keybind).ok_or_else(|| {
            AppError::other(format!("Invalid keybind: {}", keybind))
        })?;
        let id = self.next_id;
        self.next_id += 1;
        unsafe {
            let registered = RegisterHotKey(self.hwnd, id, kb.modifier.fs_modifiers(), kb.vk as UINT);
            if registered == 0 {
                self.failures.push(keybind.to_string());
                return Err(AppError::other(format!("RegisterHotKey failed for {}", keybind)));
            }
        }
        self.callbacks.insert(id, Box::new(callback));
        Ok(id)
    }

    pub fn unregister(&mut self, id: i32) {
        unsafe { UnregisterHotKey(self.hwnd, id); }
        self.callbacks.remove(&id);
    }

    pub fn unregister_all(&mut self) {
        let ids: Vec<i32> = self.callbacks.keys().copied().collect();
        for id in ids { self.unregister(id); }
    }

    pub fn on_hotkey(&mut self, id: i32) {
        if let Some(callback) = self.callbacks.get_mut(&id) {
            callback();
        }
    }

    pub fn registration_summary(&self) -> (usize, usize, Vec<String>) {
        (self.callbacks.len(), self.attempts, self.failures.clone())
    }

}

pub fn key_options() -> Vec<String> {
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

pub fn modifier_options() -> Vec<&'static str> {
    vec!["", "Ctrl", "Alt", "Shift", "Ctrl+Shift", "Ctrl+Alt", "Alt+Shift", "Ctrl+Alt+Shift"]
}
