// Native Windows keyboard input via user32 SendInput using hardware scan codes
// (KEYEVENTF_SCANCODE). DirectInput/Raw-Input games like GTA V / FiveM only
// reliably register scan-code input, which is why virtual-key emulation fails
// there but AutoHotkey (which sends scan codes) works. This module lets the
// Electron main process send input in-process — no AutoHotkey, no PowerShell
// spawn — so hotkeys paste almost instantly.

const koffi = require('koffi');

const INPUT_KEYBOARD = 1;
const KEYEVENTF_KEYUP = 0x0002;
const KEYEVENTF_SCANCODE = 0x0008;

// Standard PS/2 set-1 scan codes for the keys this app sends.
const SCAN = {
  T: 0x14,
  V: 0x2F,
  Enter: 0x1C,
  LeftCtrl: 0x1D,
  LeftShift: 0x2A,
  Alt: 0x38,
  Win: 0x5B,
  F1: 0x3B,
};

// US-layout scan codes for every printable character, so text can be typed with
// the same native path as the named keys above (no nut-js, no virtual keys).
const TEXT_SCAN = {
  '1': 0x02, '2': 0x03, '3': 0x04, '4': 0x05, '5': 0x06, '6': 0x07, '7': 0x08,
  '8': 0x09, '9': 0x0A, '0': 0x0B, '-': 0x0C, '=': 0x0D,
  q: 0x10, w: 0x11, e: 0x12, r: 0x13, t: 0x14, y: 0x15, u: 0x16, i: 0x17,
  o: 0x18, p: 0x19, '[': 0x1A, ']': 0x1B,
  a: 0x1E, s: 0x1F, d: 0x20, f: 0x21, g: 0x22, h: 0x23, j: 0x24, k: 0x25,
  l: 0x26, ';': 0x27, "'": 0x28, '`': 0x29, '\\': 0x2B,
  z: 0x2C, x: 0x2D, c: 0x2E, v: 0x2F, b: 0x30, n: 0x31, m: 0x32,
  ',': 0x33, '.': 0x34, '/': 0x35,
  ' ': 0x39, '\n': 0x1C,
};

// Characters that need Shift held while their scan code is sent.
const TEXT_SCAN_SHIFTED = {
  '!': 0x02, '@': 0x03, '#': 0x04, '$': 0x05, '%': 0x06, '^': 0x07, '&': 0x08,
  '*': 0x09, '(': 0x0A, ')': 0x0B, _: 0x0C, '+': 0x0D,
  '{': 0x1A, '}': 0x1B, ':': 0x27, '"': 0x28, '~': 0x29, '|': 0x2B,
  '<': 0x33, '>': 0x34, '?': 0x35,
};

let ready = false;
let SendInput = null;
let InputType = null;
let sendAttempts = 0;
let sendFailures = 0;

function init() {
  if (SendInput) return true;
  try {
    const user32 = koffi.load('user32.dll');
    InputType = koffi.struct('SdtoolInput', {
      type: 'uint32',
      _pad: 'uint32',
      wVk: 'uint16',
      wScan: 'uint16',
      dwFlags: 'uint32',
      time: 'uint32',
      dwExtraInfo: 'uint64',
    });
    SendInput = user32.func('SendInput', 'uint', ['uint', 'void *', 'int']);
    ready = true;
    return true;
  } catch (error) {
    console.error('native-input: failed to initialize SendInput:', error);
    ready = false;
    return false;
  }
}

// sizeof struct INPUT on x64 = 40 bytes: the union inside it is 32 bytes
// (MOUSEINPUT is its largest member) plus the 8-byte type field. Windows
// REJECTS SendInput calls whose cbSize doesn't match this exactly (returns 0).
//  0  type        u32
//  4  _pad        u32
//  8  wVk         u16
// 10  wScan       u16
// 12  dwFlags     u32
// 16  time        u32
// 20  _pad        u32 (align dwExtraInfo to 8)
// 24  dwExtraInfo u64
// 32  _pad        u64 (union tail — MOUSEINPUT makes the union 32 bytes)
const INPUT_SIZE = 40;

// Build one or more INPUT events and send them in a single atomic call.
// Returns true if the OS accepted every event.
function send(events) {
  if (!events || events.length === 0) return true;
  if (!init()) return false;

  const buf = Buffer.alloc(INPUT_SIZE * events.length);
  events.forEach((ev, i) => {
    const o = i * INPUT_SIZE;
    buf.writeUInt32LE(INPUT_KEYBOARD, o + 0); // type
    buf.writeUInt16LE((ev.vk || 0) & 0xffff, o + 8); // wVk (provided as well for compat)
    buf.writeUInt16LE(ev.scan & 0xffff, o + 10); // wScan
    buf.writeUInt32LE((ev.down ? 0 : KEYEVENTF_KEYUP) | KEYEVENTF_SCANCODE, o + 12); // dwFlags
    // o+16 time = 0, o+20 pad = 0, o+24 dwExtraInfo = 0
  });

  sendAttempts++;
  const accepted = SendInput(events.length, buf, INPUT_SIZE);
  if (accepted !== events.length) {
    sendFailures++;
    console.error(`native-input: SendInput accepted ${accepted} of ${events.length}`);
    return false;
  }
  return true;
}

function keyTap(scan) {
  return send([{ scan, down: true }, { scan, down: false }]);
}

// Release any held modifiers so T opens chat instead of Alt+T / Ctrl+T etc.
function releaseModifiers() {
  return send([
    { scan: SCAN.LeftCtrl, down: false },
    { scan: SCAN.Alt, down: false },
    { scan: SCAN.LeftShift, down: false },
    { scan: SCAN.Win, down: false },
  ]);
}

// Tap a single F key (used for ending On Duty RP / taking a picture).
function tapKey(name) {
  const scan = SCAN[name];
  if (!scan) return false;
  return keyTap(scan);
}

// Type a string with hardware scan codes, one character per SendInput call.
// Characters that a US layout cannot produce are skipped. Returns true if the
// OS accepted every event.
function typeText(text) {
  if (typeof text !== 'string' || !text) return true;
  let accepted = true;
  for (const char of text) {
    const scan = TEXT_SCAN[char.toLowerCase()];
    const shiftedScan = TEXT_SCAN_SHIFTED[char];
    const code = scan !== undefined ? scan : shiftedScan;
    if (code === undefined) continue;
    const shifted = scan === undefined || (char >= 'A' && char <= 'Z');
    if (shifted) {
      accepted = send([{ scan: SCAN.LeftShift, down: true }]) && accepted;
      accepted = keyTap(code) && accepted;
      accepted = send([{ scan: SCAN.LeftShift, down: false }]) && accepted;
    } else {
      accepted = keyTap(code) && accepted;
    }
  }
  return accepted;
}

module.exports = {
  init,
  send,
  keyTap,
  releaseModifiers,
  tapKey,
  typeText,
  isAvailable: () => ready,
  stats: () => ({ attempts: sendAttempts, failures: sendFailures }),
};