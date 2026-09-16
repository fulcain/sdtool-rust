// Win32 window focus helpers (Windows only).
//
// The overlay can be the foreground window (the user clicked a menu row or
// pressed the focus hotkey), but every command still has to be typed into
// FiveM. These helpers find the game's window from a title/class fragment, hand
// it the foreground, and hand it back to the overlay afterwards.
//
// Built on koffi (already a dependency for native-input) so there is no
// PowerShell spawn and no extra runtime. Off Windows every call is a safe
// no-op and reports "not found" instead of throwing.

const koffi = require("koffi");

const SW_RESTORE = 9;
const GW_HWNDNEXT = 2;
const MAX_WINDOWS = 4000;

let api = null;
let initTried = false;

function init() {
  if (api || initTried) return api;
  initTried = true;
  if (process.platform !== "win32") return null;
  try {
    const user32 = koffi.load("user32.dll");
    const kernel32 = koffi.load("kernel32.dll");
    api = {
      GetTopWindow: user32.func("GetTopWindow", "intptr_t", ["intptr_t"]),
      GetWindow: user32.func("GetWindow", "intptr_t", ["intptr_t", "uint"]),
      GetWindowTextW: user32.func("GetWindowTextW", "int", ["intptr_t", "void *", "int"]),
      GetClassNameW: user32.func("GetClassNameW", "int", ["intptr_t", "void *", "int"]),
      IsWindowVisible: user32.func("IsWindowVisible", "bool", ["intptr_t"]),
      IsIconic: user32.func("IsIconic", "bool", ["intptr_t"]),
      ShowWindowAsync: user32.func("ShowWindowAsync", "bool", ["intptr_t", "int"]),
      SetForegroundWindow: user32.func("SetForegroundWindow", "bool", ["intptr_t"]),
      SwitchToThisWindow: user32.func("SwitchToThisWindow", "void", ["intptr_t", "bool"]),
      GetForegroundWindow: user32.func("GetForegroundWindow", "intptr_t", []),
      GetWindowThreadProcessId: user32.func("GetWindowThreadProcessId", "uint", ["intptr_t", "void *"]),
      AttachThreadInput: user32.func("AttachThreadInput", "bool", ["uint", "uint", "bool"]),
      GetCurrentThreadId: kernel32.func("GetCurrentThreadId", "uint", []),
    };
  } catch (error) {
    console.error("window-focus: failed to load user32:", error);
    api = null;
  }
  return api;
}

function isAvailable() {
  return init() !== null;
}

// Window titles are UTF-16; read them ourselves so no string marshalling is
// involved (and a window without a title just reads as an empty string).
function readWide(fn, hwnd, maxChars = 512) {
  const buffer = Buffer.alloc(maxChars * 2);
  const length = fn(hwnd, buffer, maxChars);
  if (!length || length < 0) return "";
  return buffer.toString("utf16le", 0, Math.min(length, maxChars) * 2);
}

function windowTitle(hwnd) {
  const a = init();
  if (!a || !hwnd) return "";
  return readWide(a.GetWindowTextW, hwnd);
}

function windowClass(hwnd) {
  const a = init();
  if (!a || !hwnd) return "";
  return readWide(a.GetClassNameW, hwnd);
}

function windowPid(hwnd) {
  const a = init();
  if (!a || !hwnd) return 0;
  const buffer = Buffer.alloc(4);
  a.GetWindowThreadProcessId(hwnd, buffer);
  return buffer.readUInt32LE(0);
}

// The setting accepts a window title or class fragment ("FiveM" by default).
// The old AutoHotkey-style "ahk_exe FiveM.exe" spelling is accepted too and
// treated as the same fragment.
function normaliseSpec(spec) {
  let value = typeof spec === "string" ? spec.trim() : "";
  if (!value) value = "FiveM";
  const exeForm = /^ahk_exe\s+(.+)$/i.exec(value);
  if (exeForm) value = exeForm[1].trim();
  return value.toLowerCase();
}

// Top-level windows whose title or class contains the fragment. The overlay
// itself is always skipped so the tool can never "focus the game" onto itself.
function findWindows(spec, { ownPid = process.pid } = {}) {
  const a = init();
  if (!a) return [];
  const needle = normaliseSpec(spec);
  const matches = [];
  let hwnd = Number(a.GetTopWindow(0));
  let guard = 0;
  while (hwnd && guard++ < MAX_WINDOWS) {
    const next = Number(a.GetWindow(hwnd, GW_HWNDNEXT));
    try {
      if (a.IsWindowVisible(hwnd) && windowPid(hwnd) !== ownPid) {
        const title = windowTitle(hwnd).toLowerCase();
        const className = windowClass(hwnd).toLowerCase();
        if (title.includes(needle) || className.includes(needle)) {
          matches.push({
            hwnd,
            title: windowTitle(hwnd),
            className: windowClass(hwnd),
            minimized: !!a.IsIconic(hwnd),
          });
        }
      }
    } catch (error) {
      console.error("window-focus: skipping window while enumerating:", error);
    }
    hwnd = next;
  }
  // Prefer a window the user can actually see right now (not minimised).
  matches.sort((left, right) => Number(left.minimized) - Number(right.minimized));
  return matches;
}

// Handle of the best match, or 0 when the game is not running / not configured.
function findWindow(spec) {
  const matches = findWindows(spec);
  return matches.length > 0 ? matches[0].hwnd : 0;
}

function foregroundWindow() {
  const a = init();
  return a ? Number(a.GetForegroundWindow()) : 0;
}

function isForeground(hwnd) {
  return !!hwnd && foregroundWindow() === Number(hwnd);
}

async function waitForForeground(hwnd, timeoutMs = 500) {
  const deadline = Date.now() + timeoutMs;
  do {
    if (isForeground(hwnd)) return true;
    await new Promise(resolve => setTimeout(resolve, 40));
  } while (Date.now() < deadline);
  return isForeground(hwnd);
}

// Bring a window to the foreground. Windows only lets the foreground process
// change the foreground window, so a background overlay needs the classic
// AttachThreadInput workaround first; SwitchToThisWindow is the fallback.
async function focusWindow(hwnd) {
  const a = init();
  if (!a || !hwnd) return false;
  hwnd = Number(hwnd);
  try {
    if (a.IsIconic(hwnd)) a.ShowWindowAsync(hwnd, SW_RESTORE);
    if (isForeground(hwnd)) return true;

    const foreground = foregroundWindow();
    const myThread = a.GetCurrentThreadId();
    let foregroundThread = 0;
    let attached = false;
    if (foreground) {
      foregroundThread = a.GetWindowThreadProcessId(foreground, Buffer.alloc(4));
      if (foregroundThread && foregroundThread !== myThread) {
        attached = !!a.AttachThreadInput(myThread, foregroundThread, true);
      }
    }

    a.SetForegroundWindow(hwnd);
    if (attached) a.AttachThreadInput(myThread, foregroundThread, false);
    if (await waitForForeground(hwnd, 400)) return true;

    a.SwitchToThisWindow(hwnd, true);
    return await waitForForeground(hwnd, 500);
  } catch (error) {
    console.error("window-focus: failed to focus window:", error);
    return false;
  }
}

module.exports = {
  isAvailable,
  normaliseSpec,
  findWindows,
  findWindow,
  focusWindow,
  isForeground,
  foregroundWindow,
  windowTitle,
  windowPid,
};
