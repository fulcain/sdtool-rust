const { app, BrowserWindow, ipcMain, globalShortcut, desktopCapturer, clipboard } = require("electron");
const Tesseract = require("tesseract.js");
const path = require("path");
const { keyboard, Key } = require("@nut-tree-fork/nut-js");
var ncp = require("copy-paste");
const fs = require("fs");
const { exec } = require('child_process');
const os = require("os");
const { spawn } = require("child_process");
const nativeInput = require('./native-input.js');
const windowFocus = require('./window-focus.js');

let mainWindow = null;

const WINDOWS_KEY_CODES = {
  T: 0x54,
  V: 0x56,
  F1: 0x70,
  ENTER: 0x0D,
};

const sleep = milliseconds => new Promise(resolve => setTimeout(resolve, milliseconds));
const sharp = require('sharp');
const activeWin = require('active-win');

// Load utilities for sanitization functions
// Note: In Node.js context, we need to define these functions here or load from a module
// Since utilities.js is for renderer, we'll define sanitization functions directly in main.js
function sanitizeString(str, maxLength = 10000) {
  if (typeof str !== 'string') return '';
  // Remove control characters except newline, tab, and carriage return
  let sanitized = str.replace(/[\x00-\x08\x0B-\x0C\x0E-\x1F\x7F]/g, '');
  // Limit length
  if (sanitized.length > maxLength) {
    sanitized = sanitized.substring(0, maxLength);
  }
  return sanitized.trim();
}

function sanitizeObject(obj, maxLength = 10000) {
  if (obj === null || obj === undefined) return obj;
  if (typeof obj === 'string') return sanitizeString(obj, maxLength);
  if (typeof obj === 'number' || typeof obj === 'boolean') return obj;
  if (Array.isArray(obj)) {
    return obj.map(item => sanitizeObject(item, maxLength));
  }
  if (typeof obj === 'object') {
    const sanitized = {};
    for (const key in obj) {
      if (obj.hasOwnProperty(key)) {
        const sanitizedKey = sanitizeString(key, 100);
        sanitized[sanitizedKey] = sanitizeObject(obj[key], maxLength);
      }
    }
    return sanitized;
  }
  return obj;
}

function validateKeybind(keybind) {
  if (typeof keybind !== 'string') return false;
  // Allow format: Modifier+Key or just Key, where modifiers may be combined
  // (Ctrl+Shift+Space) and the key may be a letter, number, arrow, function,
  // numpad or named key. Keep this in sync with validateKeybind in utilities.js.
  const modifierCombos = ['', 'Ctrl+', 'Alt+', 'Shift+', 'Ctrl+Shift+', 'Ctrl+Alt+', 'Alt+Shift+', 'Ctrl+Alt+Shift+'];
  const keyNames = '(?:[A-Za-z0-9]|Up|Down|Left|Right|F1[0-2]|F[1-9]|Num[0-9]|NumDiv|NumMult|NumSub|NumAdd|NumEnter|Space|Insert|Delete|Home|End|PageUp|PageDown|Backspace)';
  const keybindPattern = new RegExp('^(?:' + modifierCombos.map(combo => combo.replace(/\+/g, '\\+')).join('|') + ')' + keyNames + '$');
  return keybindPattern.test(keybind) && keybind.length <= 50;
}

function validateUrl(url) {
  if (typeof url !== 'string') return false;
  try {
    const urlObj = new URL(url);
    return ['http:', 'https:'].includes(urlObj.protocol);
  } catch {
    return false;
  }
}

function createWindow() {
  // Use the original sdtool profile so this FiveM-compatible build shares all settings.
  app.setPath('userData', path.join(os.homedir(), 'AppData', 'Roaming', 'sdtool'));
  const lastState = loadWindowState();

  const win = new BrowserWindow({
    width: lastState ? lastState.width : 400,
    height: lastState ? lastState.height : 900,
    icon: path.join(__dirname, 'LSSD.png'),
    fullscreenable: false,
    maximizable: false,
    autoHideMenuBar: true,
    alwaysOnTop: loadAlwaysOnTopSetting(),
    skipTaskbar: false,
    // Uncomment below for framed
    // focusable: true,
    // frame: true,
    // transparent: true,

    // Uncomment below for frameless
    // focusable: false,
    // frame: false,
    // transparent: true,

    x: lastState ? lastState.x : 100,
    y: lastState ? lastState.y : 100,

    resizable: true,
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
      enableRemoteModule: false,
      preload: path.join(__dirname, "preload.js"),
    },
  });

  const settingsPath = path.join(app.getPath("userData"), "settings.json");
  if (!fs.existsSync(settingsPath)) {
    fs.writeFileSync(settingsPath, '{"badge": "0","radio": "916","active_callsign": "","pronoun": "they","traffic_stop_citation": "VC02 - Speeding 2nd Degree","traffic_stop_id": "","traffic_stop_demerits": "2","department_num_1015": 1,"department_eta_1015": 3,"trace": "","custom_unit_1_callsign": "","joining_callsign": "","traffic_stop_colour": "","traffic_stop_occupants": 2,"traffic_stop_location": "","impound_plate": "","impound_vehicle_colour": "","impound_location": "","impound_deputies": "","impound_image_url": "","impound_vehicle_condition": "Good","impound_reason": "","name": "","department": "SD","atc_departure_location": "Paleto","atc_departure_entity": "Helipad 2","atc_altitude": 2000,"atc_heading": "southbound","atc_arrival_entity": "Helipad 1","atc_arrival_location": "City Hall","traffic_stop_vehicle": "Issi Sport","traffic_stop_plate": "","traffic_stop_ro": "","impound_owner": "","impound_vehicle_model": "Elegy Retro Custom","impound_vehicle_plate": "","impound_vehicle_owner": "","callsign_1": "","callsign_2": "","callsign_4": "","traffic_stop_apply_demerit": false,"traffic_stop_reason": "","callsign_3": ""}');
  }

  console.log('userData: ', app.getPath('userData'));

  const windowPositionPath = path.join(app.getPath('userData'), "window-position.json");
  if (!fs.existsSync(windowPositionPath)) {
    fs.writeFileSync(windowPositionPath, '{"x":100,"y":100,"width":400,"height":900}');
  }

  const keybindsPath = path.join(app.getPath('userData'), "keybinds.json");
  if (!fs.existsSync(keybindsPath)) {
    fs.writeFileSync(keybindsPath, '{"up": "Ctrl+Shift+Up","down": "Ctrl+Shift+Down","back": "Ctrl+Shift+Left","enter": "Ctrl+Shift+Right", "focus_app": "Ctrl+Shift+Space", "cruise_80": "Ctrl+NumDiv", "cruise_145": "Alt+NumDiv", "cruise_120": "Shift+NumDiv", "gate": "Ctrl+NumSub", "setcall": "Alt+NumSub", "delcruiser": "Shift+NumSub", "paytoll": "Ctrl+NumAdd", "take_stinger": "Ctrl+NumMult", "copy_lp": "Ctrl+Num1"}');
  }

  const sibPath = path.join(app.getPath('userData'), "sib.json");
  if (!fs.existsSync(sibPath)) {
    fs.writeFileSync(sibPath, '{"traces": []}');
  }

  fs.readFile(settingsPath, (err, data) => {
    if (err) throw err;
    const jsonData = JSON.parse(data);
    // Send the JSON data to the renderer process
    win.webContents.on("did-finish-load", () => {
      win.webContents.send("settings", jsonData);
    });
  });

  let keybinds = {};
  fs.readFile(keybindsPath, (err, data) => {
    if (err) throw err;
    const keybinds = JSON.parse(data);
    
    // Load settings to get custom keybinds metadata
    fs.readFile(settingsPath, (err, settingsData) => {
      if (err) throw err;
      const settings = JSON.parse(settingsData);
      
      // Send the JSON data to the renderer process
      win.webContents.on("did-finish-load", () => {
        win.webContents.send("keybinds", keybinds);

        // Navigation keybinds (required)
        bindKey(win, keybinds.up ?? null, 'Ctrl+Shift+Up', 'handleKeyPress', 'Up');
        bindKey(win, keybinds.down ?? null, 'Ctrl+Shift+Down', 'handleKeyPress', 'Down');
        bindKey(win, keybinds.back ?? null, 'Ctrl+Shift+Left', 'handleKeyPress', 'Back');
        bindKey(win, keybinds.enter ?? null, 'Ctrl+Shift+Right', 'handleKeyPress', 'Enter');

        // Focus hotkey: pull this window in front of the game, or send focus
        // back to the game when the window already has it.
        bindKey(win, keybinds.focus_app ?? null, 'Ctrl+Shift+Space', 'focusToggle', null);

        // Built-in optional keybinds
        if (keybinds.cruise_80) bindKey(win, keybinds.cruise_80, null, 'sendFast', '/cruise 80');
        if (keybinds.cruise_145) bindKey(win, keybinds.cruise_145, null, 'sendFast', '/cruise 145');
        if (keybinds.cruise_120) bindKey(win, keybinds.cruise_120, null, 'sendFast', '/cruise 120');
        if (keybinds.gate) bindKey(win, keybinds.gate, null, 'sendFast', '/gate');
        if (keybinds.setcall) bindKey(win, keybinds.setcall, null, 'sendFast', '/setcall -1');
        if (keybinds.delcruiser) bindKey(win, keybinds.delcruiser, null, 'sendFast', '/delcruiser');
        if (keybinds.paytoll) bindKey(win, keybinds.paytoll, null, 'sendFast', '/paytoll');
        if (keybinds.remove_blockade) bindKey(win, keybinds.remove_blockade, null, 'sendFast', '/removeblockade');
        if (keybinds.remove_all_blockades) bindKey(win, keybinds.remove_all_blockades, null, 'sendFast', '/removeallblockades');
        if (keybinds.take_stinger) bindKey(win, keybinds.take_stinger, null, 'sendFast', '/takestinger');
        if (keybinds.copy_lp) bindKey(win, keybinds.copy_lp, null, 'sendFast', '/copy_lp');

        // Custom keybinds
        if (settings.custom_keybinds && Array.isArray(settings.custom_keybinds)) {
          settings.custom_keybinds.forEach(custom => {
            if (keybinds[custom.id] && custom.command) {
              bindKey(win, keybinds[custom.id], null, 'send', custom.command);
            }
          });
        }
      });
    });
  });

  fs.readFile(sibPath, (err, data) => {
    if (err) throw err;
    const jsonData = JSON.parse(data);
    // Send the JSON data to the renderer process
    win.webContents.on("did-finish-load", () => {
      win.webContents.send("sib", jsonData);
    });
  });

  // Event: Emitted when the window is moved
  win.on('move', () => {
    const position = win.getPosition();
    const size = win.getSize();
    saveWindowState({ 
      x: position[0], 
      y: position[1],
      width: size[0],
      height: size[1]
    });
  });

  // Event: Emitted when the window is resized
  win.on('resize', () => {
    const position = win.getPosition();
    const size = win.getSize();
    saveWindowState({ 
      x: position[0], 
      y: position[1],
      width: size[0],
      height: size[1]
    });
  });

  mainWindow = win;
  win.loadFile("index.html");

  win.on("closed", () => {
    if (mainWindow === win) mainWindow = null;
    app.quit();
  });

  // win.setAlwaysOnTop(true, 'floating', 1);
  // win.setIgnoreMouseEvents(true, { forward: true });

  const handleKeyPress = (key) => {
    win.webContents.send("key-press", key);
  };

  // Register global shortcuts for numpad keys

  keyboard.config.autoDelayMs = 5;

  ipcMain.on("window-setting", (_event, data) => {
    if (data?.setting === "always_on_top") {
      const enabled = data.value === true;
      applyAlwaysOnTop(enabled);
    }
  });

  // Reapply the saved state after creation and page load. Windows 11 can
  // otherwise reset the z-order while Electron is loading the renderer.
  applyAlwaysOnTop(loadAlwaysOnTopSetting());
  win.webContents.once("did-finish-load", () => applyAlwaysOnTop(loadAlwaysOnTopSetting()));

  ipcMain.on("settings", (event, data) => {
    // Sanitize all input data before saving
    const sanitizedData = sanitizeObject(data, 10000);
    const jsonData = JSON.stringify(sanitizedData, null, 2);
    const filePath = path.join(app.getPath("userData"), "settings.json");
    fs.writeFile(filePath, jsonData, (err) => {
      if (err) {
        event.reply("settings-save-error", "Failed to save settings.");
        throw err;
      }
      event.reply("settings-save-success", "Settings saved successfully.");
    });
  });

  ipcMain.on("keybinds", (event, data) => {
    // Sanitize and validate keybinds before saving
    const sanitizedData = {};
    for (const [key, value] of Object.entries(data)) {
      const sanitizedKey = sanitizeString(key, 100);
      if (value === null || value === undefined) {
        sanitizedData[sanitizedKey] = value;
      } else if (typeof value === 'string') {
        // Validate keybind format
        if (validateKeybind(value)) {
          sanitizedData[sanitizedKey] = sanitizeString(value, 50);
        } else {
          console.warn(`Invalid keybind format ignored: ${key} = ${value}`);
        }
      } else {
        sanitizedData[sanitizedKey] = value;
      }
    }
    const jsonData = JSON.stringify(sanitizedData, null, 2);
    const filePath = path.join(app.getPath("userData"), "keybinds.json");
    fs.writeFile(filePath, jsonData, (err) => {
      if (err) {
        event.reply("keybinds-save-error", "Failed to save keybinds.");
        throw err;
      }
      event.reply("keybinds-save-success", "Keybinds saved successfully.");
    });
  });

  ipcMain.on("sib", (event, data) => {
    // Sanitize SIB data before saving
    const sanitizedData = sanitizeObject(data, 10000);
    const jsonData = JSON.stringify(sanitizedData, null, 2);
    const filePath = path.join(app.getPath("userData"), "sib.json");
    fs.writeFile(filePath, jsonData, (err) => {
      if (err) {
        event.reply("sib-save-error", "Failed to save DD data.");
        throw err;
      }
      event.reply("sib-save-success", "DD data saved successfully.");
    });
  });

  ipcMain.handle("settings-import-export", async (_event, action) => {
    const { dialog } = require("electron");
    const userData = app.getPath("userData");
    const files = ["settings.json", "keybinds.json", "sib.json"];

    if (action === "export") {
      const result = await dialog.showSaveDialog(win, {
        title: "Export sdtool settings",
        defaultPath: "sdtool settings.json",
        filters: [{ name: "JSON files", extensions: ["json"] }]
      });
      if (result.canceled || !result.filePath) return { canceled: true };
      const bundle = {};
      for (const file of files) {
        const filePath = path.join(userData, file);
        bundle[file] = fs.existsSync(filePath) ? JSON.parse(fs.readFileSync(filePath, "utf8")) : {};
      }
      fs.writeFileSync(result.filePath, JSON.stringify(bundle, null, 2));
      return { success: true };
    }

    if (action === "import") {
      const result = await dialog.showOpenDialog(win, {
        title: "Import sdtool settings",
        properties: ["openFile"],
        filters: [{ name: "JSON files", extensions: ["json"] }]
      });
      if (result.canceled || !result.filePaths[0]) return { canceled: true };
      const imported = JSON.parse(fs.readFileSync(result.filePaths[0], "utf8"));
      for (const file of files) {
        if (imported[file] !== undefined) {
          fs.writeFileSync(path.join(userData, file), JSON.stringify(imported[file], null, 2));
        }
      }
      return { success: true, restartRequired: true };
    }
    return { success: false, error: "Unknown settings action" };
  });

  ipcMain.handle("get-app-version", () => {
    const pkg = require(path.join(__dirname, "package.json"));
    return pkg.version;
  });

  ipcMain.on("focus", (event, data) => {
    if (win) win.focus();
  });

  // Tells the main process that the action being run came from a click, so the
  // command is aimed at the game and focus returns here afterwards.
  ipcMain.on("mouse-action", (_event, data) => {
    setMouseAction(data?.fromMouse === true);
  });

  ipcMain.on("blur", (event, data) => {
    if (win) win.blur();
  });

  ipcMain.on("send-key", (event, data) => {
    // Send the key via native scancode input so it registers in FiveM.
    if (data === 'F1') {
      void (async () => {
        await ensureGameFocus();
        nativeInput.tapKey(data);
      })().catch(error => console.error("Failed to send key:", error));
    }
  });

  ipcMain.on("send-string", (event, data) => {
    void (async () => {
      await ensureGameFocus();
      await typeString(applyPronouns(data));
    })().catch(error => console.error("Failed to type string:", error));
  });

  ipcMain.on("send", (event, data) => {
    // Sanitize command data before sending
    const sanitized = sanitizeString(data, 10000);
    void send(sanitized).catch(error => console.error("Failed to send command:", error));
  });

  ipcMain.on("copy-open", (event, data) => {
    // Sanitize clipboard content
    const sanitizedCopy = sanitizeString(data.copy, 100000);
    
    // Validate and sanitize URL
    if (!data.open || typeof data.open !== 'string') {
      event.reply("copy-open-error", "Invalid URL provided.");
      return;
    }
    
    // Validate URL format
    if (!validateUrl(data.open)) {
      event.reply("copy-open-error", "Invalid URL format.");
      return;
    }
    
    const sanitizedUrl = sanitizeString(data.open, 2048);
    
    ncp.copy(sanitizedCopy, function () {
      // Determine the command based on the operating system
      let command;

      if (process.platform === 'win32') {
        // For Windows, using 'start' command without an extra CMD window popping up
        // Escape double quotes in the path by doubling them
        const escapedPath = sanitizedUrl.replace(/"/g, '""');
        command = `start "" "${escapedPath}"`;
      } else if (process.platform === 'darwin') {
        // For macOS, using 'open'
        // Escape double quotes and backslashes for shell
        const escapedPath = sanitizedUrl.replace(/\\/g, '\\\\').replace(/"/g, '\\"');
        command = `open "${escapedPath}"`;
      } else {
        // For Linux, using 'xdg-open'
        // Escape double quotes and backslashes for shell
        const escapedPath = sanitizedUrl.replace(/\\/g, '\\\\').replace(/"/g, '\\"');
        command = `xdg-open "${escapedPath}"`;
      }

      exec(command);
    });
  });


  // win.webContents.openDevTools();
}

function bindKey(win, key, defaultKey, func, param) {
  try {
    if (key == null) key = defaultKey;
    if (!key) return;

    if (func == 'sendFast')
      globalShortcut.register(key, () => { sendFast(param); });
    if (func == 'handleKeyPress')
      globalShortcut.register(key, () => win.webContents.send("key-press", param));
    if (func == 'send')
      globalShortcut.register(key, () => { send(param); });
    if (func == 'focusToggle')
      globalShortcut.register(key, () => { void toggleAppFocus(); });

    console.log(`Bound ${key}`);
  } catch (e) {
    console.log(`Failed to bind ${key}. Error: ${e}`);
    if (!defaultKey) return;
    if (func == 'sendFast')
      globalShortcut.register(defaultKey, () => { sendFast(param); });
    if (func == 'handleKeyPress')
      globalShortcut.register(defaultKey, () => win.webContents.send("key-press", param));
    if (func == 'send')
      globalShortcut.register(defaultKey, () => { send(param); });
    if (func == 'focusToggle')
      globalShortcut.register(defaultKey, () => { void toggleAppFocus(); });
  }
}

let sendQueue = Promise.resolve();

// Native paste: use in-process scancode SendInput (a Windows feature that works
// with FiveM — virtual-key emulation is ignored by the game, scan codes are not).
// Mirrors the key sequence and timing that previously worked: T down, brief gap,
// T up, wait for chat, Ctrl+V, wait, Enter. Returns true if the OS accepted every
// key event. Logs acceptance so failures are visible in the main-process console.
async function nativePaste(sanitized, fast = false) {
  const ok = (label, r) => {
    if (!r) console.error(`native-paste: ${label} rejected by Windows (0 events injected)`);
    return r;
  };

  // Timings confirmed to work reliably with FiveM (separate key events).
  const chatOpen = 60;
  const preEnter = 70;

  // 0) The overlay can own focus while a command runs (a menu row was clicked).
  //    Hand the keyboard to the game first, or every key below lands in the
  //    SD Tool window instead of FiveM chat.
  await ensureGameFocus();

  // 1) Release any stuck modifiers (Alt/Ctrl etc. from the hotkey combo).
  nativeInput.releaseModifiers();
  await sleep(5);

  // 2) Send T FIRST so chat opens the instant the hotkey fires — this avoids
  //    any clipboard work delaying the very first keypress. Each key is sent
  //    as its OWN SendInput call (down and up separated) because GTA V / FiveM
  //    ignores keys whose down/up arrive coalesced in a single call.
  if (!ok('T down', nativeInput.send([{ scan: 0x14, vk: 0x54, down: true }]))) return false;
  await sleep(20);
  if (!ok('T up', nativeInput.send([{ scan: 0x14, vk: 0x54, down: false }]))) return false;

  // 3) Now set the command on the clipboard while the chat box is opening, so
  //    its (potential) blocking never delays the T keypress.
  try {
    clipboard.writeText(sanitized);
  } catch (error) {
    console.error("native-paste: clipboard failed:", error);
    return false;
  }
  await sleep(chatOpen);           // let FiveM open the chat box

  // 4) Ctrl+V (paste).
  if (!ok('Ctrl down', nativeInput.send([{ scan: 0x1D, vk: 0x11, down: true }]))) return false;
  await sleep(10);
  if (!ok('V down', nativeInput.send([{ scan: 0x2F, vk: 0x56, down: true }]))) return false;
  await sleep(10);
  if (!ok('V up', nativeInput.send([{ scan: 0x2F, vk: 0x56, down: false }]))) return false;
  await sleep(10);
  if (!ok('Ctrl up', nativeInput.send([{ scan: 0x1D, vk: 0x11, down: false }]))) return false;
  await sleep(preEnter);

  // 5) Enter (send the command).
  if (!ok('Enter down', nativeInput.send([{ scan: 0x1C, vk: 0x0D, down: true }]))) return false;
  await sleep(20);
  const done = ok('Enter up', nativeInput.send([{ scan: 0x1C, vk: 0x0D, down: false }]));
  return done;
}

// Hotkey send: fire nativePaste directly with a simple busy guard so two rapid
// hotkeys can't overlap — but WITHOUT a promise queue (the promise chain sat
// between the hotkey callback and nativePaste and could stall subsequent presses).
let fastBusy = false;
function sendFast(data) {
  const sanitized = sanitizeString(applyPronouns(data), 10000);
  if (!sanitized || fastBusy) return;
  fastBusy = true;
  // A hotkey press means the user is driving from the keyboard, so any click
  // that never produced a command must not bring focus back later.
  clearMouseAction();
  nativePaste(sanitized, true)
    .catch(error => console.error("Failed to send command:", error))
    .finally(() => {
      fastBusy = false;
    });
}

function send(data) {
  const sanitized = sanitizeString(applyPronouns(data), 10000);
  // A clicked row means this window owns focus: the command goes to the game
  // first, then focus comes back here so the user can keep clicking.
  const fromMouse = pendingMouseAction;
  sendQueue = sendQueue
    .catch(() => {})
    .then(() => (sanitized ? nativePaste(sanitized) : Promise.resolve()))
    .catch(error => console.error("Failed to send command:", error))
    .finally(() => {
      if (fromMouse) {
        clearMouseAction();
        refocusToolWindow();
      }
    });
  return sendQueue;
}

async function sendKey(key) {
  if (process.platform === "win32" && WINDOWS_KEY_CODES[key]) {
    await sendWindowsKey(key);
    return;
  }

  const nutKey = Key[key];
  if (!nutKey) throw new Error(`Unsupported key: ${key}`);
  await keyboard.pressKey(nutKey);
  await sleep(50);
  await keyboard.releaseKey(nutKey);
}

async function sendFiveMKey(key) {
  const virtualKey = WINDOWS_KEY_CODES[key];
  if (process.platform === "win32" && virtualKey) {
    await sendWindowsKey(key);
    return;
  }

  const nutKey = Key[key];
  if (!nutKey) throw new Error(`Unsupported FiveM key: ${key}`);

  await keyboard.pressKey(nutKey);
  await sleep(50);
  await keyboard.releaseKey(nutKey);
}

async function typeString(data) {
  releaseModifierKeys();
  const sanitized = sanitizeString(data, 10000);
  if (sanitized) await keyboard.type(sanitized);
}

function sendWindowsKey(key) {
  const isCtrlDown = key === "CTRL_DOWN";
  const isCtrlUp = key === "CTRL_UP";
  const actualKey = isCtrlDown || isCtrlUp ? "CTRL" : key;
  const virtualKey = actualKey === "CTRL" ? 0x11 : WINDOWS_KEY_CODES[actualKey];

  if (process.platform !== "win32") {
    const nutKey = actualKey === "ENTER" ? Key.Enter : actualKey === "V" ? Key.V : actualKey === "T" ? Key.T : Key.LeftControl;
    return isCtrlUp ? keyboard.releaseKey(nutKey) : keyboard.pressKey(nutKey);
  }

  return new Promise((resolve, reject) => {
    if (!virtualKey) {
      reject(new Error(`Unsupported key: ${key}`));
      return;
    }

    const script = [
      "$signature = @'",
      "using System; using System.Runtime.InteropServices;",
      "public static class NativeInput {",
      "[StructLayout(LayoutKind.Sequential)] public struct INPUT { public uint type; public ushort wVk; public ushort wScan; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; public uint padding; }",
      "[DllImport(\"user32.dll\", SetLastError=true)] public static extern uint SendInput(uint nInputs, INPUT[] pInputs, int cbSize);",
      "}",
      "'@",
      "Add-Type $signature",
      "$vk = [int]$args[0]",
      "$down = New-Object NativeInput+INPUT; $down.type = 1; $down.wVk = $vk; $up = New-Object NativeInput+INPUT; $up.type = 1; $up.wVk = $vk; $up.dwFlags = 2",
      isCtrlDown ? "$size = [Runtime.InteropServices.Marshal]::SizeOf([Type][NativeInput+INPUT]); $result = [NativeInput]::SendInput(1, @($down), $size); if ($result -ne 1) { exit 1 }" : isCtrlUp ? "$size = [Runtime.InteropServices.Marshal]::SizeOf([Type][NativeInput+INPUT]); $result = [NativeInput]::SendInput(1, @($up), $size); if ($result -ne 1) { exit 1 }" : "$size = [Runtime.InteropServices.Marshal]::SizeOf([Type][NativeInput+INPUT]); $result = [NativeInput]::SendInput(2, @($down, $up), $size); if ($result -ne 2) { exit 1 }"
    ].join(";");
    const child = spawn("powershell.exe", ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script, String(virtualKey)], { windowsHide: true });
    child.on("error", reject);
    child.on("close", code => code === 0 ? resolve() : reject(new Error(`SendInput failed with code ${code}`)));
  });
}

function releaseModifierKeys() {
  try {
    keyboard.releaseKey(Key.LeftControl);
    keyboard.releaseKey(Key.LeftAlt);
    keyboard.releaseKey(Key.LeftShift);
    keyboard.releaseKey(Key.RightControl);
    keyboard.releaseKey(Key.RightAlt);
    keyboard.releaseKey(Key.RightShift);
  } catch (error) {
    console.error("releaseModifierKeys failed:", error);
  }
}

app.on("ready", () => {
  createWindow();
});

app.on("window-all-closed", () => {
  if (process.platform !== "darwin") {
    app.quit();
  }
});

app.on("activate", () => {
  if (BrowserWindow.getAllWindows().length === 0) {
    createWindow();
  }
});

app.on("will-quit", () => {
  globalShortcut.unregisterAll();
});

// Function to save window state (position and size) to a file
function saveWindowState(state) {
  const filePath = path.join(app.getPath('userData'), 'window-position.json');
  fs.writeFileSync(filePath, JSON.stringify(state));
}

// Function to load window state (position and size) from a file
function applyAlwaysOnTop(enabled) {
  if (!mainWindow || mainWindow.isDestroyed()) return;
  mainWindow.setAlwaysOnTop(enabled === true, 'screen-saver');
  if (enabled === true) mainWindow.moveTop();
}

function loadAlwaysOnTopSetting() {
  try {
    const settingsPath = path.join(app.getPath('userData'), 'settings.json');
    if (!fs.existsSync(settingsPath)) return true;
    const settings = JSON.parse(fs.readFileSync(settingsPath, 'utf8'));
    return settings.always_on_top !== false;
  } catch (error) {
    console.error('Failed to load always-on-top setting:', error);
    return true;
  }
}

function loadWindowState() {
  const filePath = path.join(app.getPath('userData'), 'window-position.json');
  if (fs.existsSync(filePath)) {
    const state = JSON.parse(fs.readFileSync(filePath));
    return state;
  }
  return null;
}

// ---------------------------------------------------------------------------
//  Window focus
//  The overlay is clickable, so it can be the foreground window while a command
//  runs. Every keystroke still has to land in FiveM: focus is handed to the
//  game before typing and (for mouse-driven actions) handed back afterwards.
// ---------------------------------------------------------------------------

// Settings live in the renderer, so the two values the main process needs are
// read straight from disk when they are used.
function readSettingsFile() {
  try {
    const settingsPath = path.join(app.getPath('userData'), 'settings.json');
    if (!fs.existsSync(settingsPath)) return {};
    return JSON.parse(fs.readFileSync(settingsPath, 'utf8'));
  } catch (error) {
    console.error('Failed to read settings for window focus:', error);
    return {};
  }
}

// The game window is always FiveM; a leftover game_window value in old
// settings files is ignored on purpose.
function gameWindowSpec() {
  return 'FiveM';
}

// Word boundaries so "their" never matches inside "theysomething". The
// setting may be a single subject pronoun ("she"), a subject/object pair
// ("he/him"), or all three forms ("xe/xem/xyr") for neopronouns.
function pronounForms() {
  const raw = readSettingsFile().pronoun;
  const value = typeof raw === 'string' ? raw.trim().toLowerCase() : '';
  if (!value || value === 'they') {
    return { subject: 'they', object: 'them', possessive: 'their' };
  }
  const parts = value.split(/[\/\s,]+/).filter(Boolean);
  const subject = parts[0] || 'they';
  const object = parts[1] || subject;
  let possessive;
  if (parts[2]) {
    possessive = parts[2];
  } else if (subject === 'she') {
    possessive = 'her';
  } else if (subject === 'he') {
    possessive = 'his';
  } else {
    possessive = `${subject}s`;
  }
  return { subject, object, possessive };
}

// Only explicit placeholders are rewritten, so lines where "them" refers to
// things (barriers, gloves, keys, ...) keep their wording. Roleplay lines that
// talk about the user write {they}, {them}, {their} or {theirs} instead.
function applyPronouns(text) {
  if (typeof text !== 'string' || !text) return text;
  const { subject, object, possessive } = pronounForms();
  return text
    .replace(/\{theirs\}/gi, possessive)
    .replace(/\{their\}/gi, possessive)
    .replace(/\{them\}/gi, object)
    .replace(/\{they\}/gi, subject);
}

// The tool always comes back to the front after a mouse-driven command so the
// user can keep clicking through the menu; this is not configurable.
function refocusToolAfterClick() {
  return true;
}

// Set by the renderer when the action being run came from a mouse click.
let pendingMouseAction = false;
let pendingMouseActionTimer = null;

function setMouseAction(fromMouse) {
  pendingMouseAction = fromMouse === true;
  if (pendingMouseActionTimer) clearTimeout(pendingMouseActionTimer);
  pendingMouseActionTimer = null;
  if (pendingMouseAction) {
    // Never leave a stale click marked as mouse-driven: if the action never
    // reaches a send, the next hotkey press must behave normally.
    pendingMouseActionTimer = setTimeout(() => { pendingMouseAction = false; }, 15000);
  }
}

function clearMouseAction() {
  pendingMouseAction = false;
  if (pendingMouseActionTimer) clearTimeout(pendingMouseActionTimer);
  pendingMouseActionTimer = null;
}

function toolIsFocused() {
  return !!mainWindow && !mainWindow.isDestroyed() && mainWindow.isFocused();
}

function focusTool() {
  if (!mainWindow || mainWindow.isDestroyed()) return false;
  mainWindow.show();
  mainWindow.focus();
  if (mainWindow.isAlwaysOnTop()) mainWindow.moveTop();
  if (!mainWindow.isFocused() && process.platform === 'win32') {
    // Electron's focus() can be ignored while a fullscreen game holds the
    // foreground, so fall back to the same Win32 path used for the game.
    const hwnd = toolWindowHandle();
    if (hwnd) void windowFocus.focusWindow(hwnd);
  }
  return mainWindow.isFocused();
}

// The overlay's own window handle, for the native focus fallback above.
function toolWindowHandle() {
  if (!mainWindow || mainWindow.isDestroyed()) return 0;
  try {
    const handle = mainWindow.getNativeWindowHandle();
    return handle.length >= 8 ? Number(handle.readBigUInt64LE(0)) : handle.readUInt32LE(0);
  } catch (error) {
    console.error('Failed to read the window handle:', error);
    return 0;
  }
}

// Aim keystrokes at the game when the overlay owns focus. Returns true when
// focus was handed over; false simply means nothing had to change (or no game
// window was found), and the caller carries on either way.
async function ensureGameFocus() {
  if (process.platform !== 'win32' || !toolIsFocused()) return false;
  const spec = gameWindowSpec();
  const hwnd = windowFocus.findWindow(spec);
  if (!hwnd) {
    console.error(`window-focus: no window matches "${spec}" - is FiveM running?`);
    return false;
  }
  const focused = await windowFocus.focusWindow(hwnd);
  if (focused) await sleep(80);
  else console.error(`window-focus: Windows refused to focus "${spec}"`);
  return focused;
}

// Come back to the overlay after a mouse-driven command, but only while the game
// still owns the foreground (the user may have switched somewhere else).
function refocusToolWindow() {
  if (!refocusToolAfterClick()) return;
  const game = windowFocus.findWindow(gameWindowSpec());
  if (game && !windowFocus.isForeground(game)) return;
  if (!toolIsFocused()) focusTool();
}

// Focus hotkey: pull the overlay in front of FiveM from anywhere, or send focus
// straight back to the game when the overlay already has it.
async function toggleAppFocus() {
  if (!mainWindow || mainWindow.isDestroyed()) return;
  if (!toolIsFocused()) {
    focusTool();
    return;
  }
  const hwnd = windowFocus.findWindow(gameWindowSpec());
  if (hwnd && await windowFocus.focusWindow(hwnd)) return;
  mainWindow.minimize();
}
