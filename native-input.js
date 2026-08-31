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

module.exports = {
  init,
  send,
  keyTap,
  releaseModifiers,
  tapKey,
  isAvailable: () => ready,
  stats: () => ({ attempts: sendAttempts, failures: sendFailures }),
};