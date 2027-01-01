use crate::error::AppResult;
use crate::ffi::*;

// Standard PS/2 set-1 scan codes for keys the app sends to FiveM.
pub const SCAN_T: u16 = 0x14;
pub const SCAN_V: u16 = 0x2F;
pub const SCAN_ENTER: u16 = 0x1C;
pub const SCAN_LEFT_CTRL: u16 = 0x1D;
pub const SCAN_LEFT_SHIFT: u16 = 0x2A;
pub const SCAN_ALT: u16 = 0x38;
pub const SCAN_WIN: u16 = 0x5B;
pub const SCAN_F1: u16 = 0x3B;

const TEXT_SCAN: &[(char, u16, bool)] = &[
    ('1', 0x02, false), ('2', 0x03, false), ('3', 0x04, false), ('4', 0x05, false),
    ('5', 0x06, false), ('6', 0x07, false), ('7', 0x08, false), ('8', 0x09, false),
    ('9', 0x0A, false), ('0', 0x0B, false), ('-', 0x0C, false), ('=', 0x0D, false),
    ('q', 0x10, true), ('w', 0x11, true), ('e', 0x12, true), ('r', 0x13, true),
    ('t', 0x14, true), ('y', 0x15, true), ('u', 0x16, true), ('i', 0x17, true),
    ('o', 0x18, true), ('p', 0x19, true), ('[', 0x1A, false), (']', 0x1B, false),
    ('a', 0x1E, true), ('s', 0x1F, true), ('d', 0x20, true), ('f', 0x21, true),
    ('g', 0x22, true), ('h', 0x23, true), ('j', 0x24, true), ('k', 0x25, true),
    ('l', 0x26, true), (';', 0x27, false), ('\'', 0x28, false), ('`', 0x29, false),
    ('\\', 0x2B, false), ('z', 0x2C, true), ('x', 0x2D, true), ('c', 0x2E, true),
    ('v', 0x2F, true), ('b', 0x30, true), ('n', 0x31, true), ('m', 0x32, true),
    (',', 0x33, false), ('.', 0x34, false), ('/', 0x35, false),
    (' ', 0x39, false),
];

const TEXT_SCAN_SHIFTED: &[(char, u16)] = &[
    ('!', 0x02), ('@', 0x03), ('#', 0x04), ('$', 0x05), ('%', 0x06), ('^', 0x07),
    ('&', 0x08), ('*', 0x09), ('(', 0x0A), (')', 0x0B), ('_', 0x0C), ('+', 0x0D),
    ('{', 0x1A), ('}', 0x1B), (':', 0x27), ('"', 0x28), ('~', 0x29), ('|', 0x2B),
    ('<', 0x33), ('>', 0x34), ('?', 0x35),
];

fn input_event(scan: u16, down: bool) -> INPUT {
    let mut flags = KEYEVENTF_SCANCODE;
    if !down {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: std::mem::ManuallyDrop::new(KEYBDINPUT {
                wVk: 0,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            }),
        },
    }
}

pub fn send(events: &[(u16, bool)]) -> AppResult<bool> {
    if events.is_empty() {
        return Ok(true);
    }
    let mut inputs: Vec<INPUT> = events.iter().map(|(scan, down)| input_event(*scan, *down)).collect();
    let count = inputs.len() as u32;
    let size = std::mem::size_of::<INPUT>() as i32;
    unsafe {
        let accepted = SendInput(count, inputs.as_mut_ptr(), size);
        if accepted as usize != events.len() {
            return Ok(false);
        }
        Ok(true)
    }
}

pub fn key_tap(scan: u16) -> AppResult<bool> {
    let ok1 = send(&[(scan, true)])?;
    if !ok1 {
        return Ok(false);
    }
    send(&[(scan, false)])
}

pub fn release_modifiers() -> AppResult<bool> {
    let events = [
        (SCAN_LEFT_CTRL, false),
        (SCAN_ALT, false),
        (SCAN_LEFT_SHIFT, false),
        (SCAN_WIN, false),
    ];
    send(&events)
}

pub fn type_text(text: &str) -> AppResult<bool> {
    let mut accepted = true;
    for ch in text.chars() {
        let (scan, needs_shift) = match TEXT_SCAN.iter().find(|(c, _, _)| *c == ch.to_ascii_lowercase()) {
            Some((_, scan, shifted)) => (*scan, *shifted || ch.is_ascii_uppercase()),
            None => {
                match TEXT_SCAN_SHIFTED.iter().find(|(c, _)| *c == ch) {
                    Some((_, scan)) => (*scan, true),
                    None => continue,
                }
            }
        };
        if needs_shift {
            let r = send(&[(SCAN_LEFT_SHIFT, true)]);
            accepted = r.unwrap_or(false) && accepted;
            let r = key_tap(scan);
            accepted = r.unwrap_or(false) && accepted;
            let r = send(&[(SCAN_LEFT_SHIFT, false)]);
            accepted = r.unwrap_or(false) && accepted;
        } else {
            let r = key_tap(scan);
            accepted = r.unwrap_or(false) && accepted;
        }
    }
    Ok(accepted)
}

pub fn tap_f1() -> AppResult<bool> {
    key_tap(SCAN_F1)
}
