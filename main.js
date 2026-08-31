const { app, BrowserWindow, ipcMain, globalShortcut, desktopCapturer, clipboard } = require("electron");
const Tesseract = require("tesseract.js");
const path = require("path");
const { keyboard, Key } = require("@nut-tree-fork/nut-js");
var ncp = require("copy-paste");
const fs = require("fs");
const { exec } = require('child_process');
const os = require("os");
const { spawn } = require("child_process");
const AHK_EXE = process.env.AHK_EXE || (app.isPackaged
  ? path.join(process.resourcesPath, "autohotkey", "AutoHotkey.exe")
  : "C:\\Program Files\\AutoHotkey\\AutoHotkey.exe");

const WINDOWS_KEY_CODES = {
  T: 0x54,
  V: 0x56,
  F1: 0x70,
  ENTER: 0x0D,
};

const sleep = milliseconds => new Promise(resolve => setTimeout(resolve, milliseconds));
const ahkSleep = milliseconds => sleep(milliseconds);
const screenshot = require('screenshot-desktop');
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
  const keybindPattern = /^((Ctrl|Alt|Shift)\+)?([A-Za-z0-9]|Up|Down|Left|Right|F[1-9]|F1[0-2]|Num[0-9]|NumDiv|NumMult|NumSub|NumAdd|NumEnter)$/;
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
    // alwaysOnTop: true,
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
    fs.writeFileSync(settingsPath, '{"badge": "0","radio": "916","active_callsign": "","traffic_stop_citation": "VC02 - Speeding 2nd Degree","traffic_stop_id": "","traffic_stop_demerits": "2","department_num_1015": 1,"department_eta_1015": 3,"trace": "","custom_unit_1_callsign": "","joining_callsign": "","traffic_stop_colour": "","traffic_stop_occupants": 2,"traffic_stop_location": "","impound_plate": "","impound_vehicle_colour": "","impound_location": "","impound_deputies": "","impound_image_url": "","impound_vehicle_condition": "Good","impound_reason": "","name": "","department": "SD","atc_departure_location": "Paleto","atc_departure_entity": "Helipad 2","atc_altitude": 2000,"atc_heading": "southbound","atc_arrival_entity": "Helipad 1","atc_arrival_location": "City Hall","traffic_stop_vehicle": "Issi Sport","traffic_stop_plate": "","traffic_stop_ro": "","impound_owner": "","impound_vehicle_model": "Elegy Retro Custom","impound_vehicle_plate": "","impound_vehicle_owner": "","callsign_1": "","callsign_2": "","callsign_4": "","traffic_stop_apply_demerit": false,"traffic_stop_reason": "","callsign_3": ""}');
  }

  console.log('userData: ', app.getPath('userData'));

  const windowPositionPath = path.join(app.getPath('userData'), "window-position.json");
  if (!fs.existsSync(windowPositionPath)) {
    fs.writeFileSync(windowPositionPath, '{"x":100,"y":100,"width":400,"height":900}');
  }

  const keybindsPath = path.join(app.getPath('userData'), "keybinds.json");
  if (!fs.existsSync(keybindsPath)) {
    fs.writeFileSync(keybindsPath, '{"up": "Ctrl+Shift+Up","down": "Ctrl+Shift+Down","back": "Ctrl+Shift+Left","enter": "Ctrl+Shift+Right", "cruise_80": "Ctrl+NumDiv", "cruise_145": "Alt+NumDiv", "cruise_120": "Shift+NumDiv", "gate": "Ctrl+NumSub", "setcall": "Alt+NumSub", "delcruiser": "Shift+NumSub", "paytoll": "Ctrl+NumAdd", "take_stinger": "Ctrl+NumMult", "copy_lp": "Ctrl+Num1"}');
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

        // Built-in optional keybinds
        if (keybinds.cruise_80) bindKey(win, keybinds.cruise_80, null, 'send', '/cruise 80');
        if (keybinds.cruise_145) bindKey(win, keybinds.cruise_145, null, 'send', '/cruise 145');
        if (keybinds.cruise_120) bindKey(win, keybinds.cruise_120, null, 'send', '/cruise 120');
        if (keybinds.gate) bindKey(win, keybinds.gate, null, 'send', '/gate');
        if (keybinds.setcall) bindKey(win, keybinds.setcall, null, 'send', '/setcall -1');
        if (keybinds.delcruiser) bindKey(win, keybinds.delcruiser, null, 'send', '/delcruiser');
        if (keybinds.paytoll) bindKey(win, keybinds.paytoll, null, 'send', '/paytoll');
        if (keybinds.remove_blockade) bindKey(win, keybinds.remove_blockade, null, 'send', '/removeblockade');
        if (keybinds.remove_all_blockades) bindKey(win, keybinds.remove_all_blockades, null, 'send', '/removeallblockades');
        if (keybinds.take_stinger) bindKey(win, keybinds.take_stinger, null, 'send', '/takestinger');
        if (keybinds.copy_lp) bindKey(win, keybinds.copy_lp, null, 'send', '/copy_lp');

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

  win.loadFile("index.html");

  win.on("closed", () => {
    app.quit();
  });

  // win.setAlwaysOnTop(true, 'floating', 1);
  // win.setIgnoreMouseEvents(true, { forward: true });

  const handleKeyPress = (key) => {
    win.webContents.send("key-press", key);
  };

  // Register global shortcuts for numpad keys

  keyboard.config.autoDelayMs = 5;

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

  ipcMain.on("blur", (event, data) => {
    if (win) win.blur();
  });

  ipcMain.on("send-key", (event, data) => {
    // Use the same AHK input path as pasted commands. It is more compatible
    // with FiveM than Electron/nut-js key events, especially for F1.
    if (data === 'F1') {
      void sendFiveMAhkKey("F1").catch(error => console.error("Failed to send key:", error));
    }
  });

  ipcMain.on("send-string", (event, data) => {
    void typeString(data).catch(error => console.error("Failed to type string:", error));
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

    if (func == 'handleKeyPress')
      globalShortcut.register(key, () => win.webContents.send("key-press", param));
    if (func == 'send')
      globalShortcut.register(key, () => { void send(param).catch(error => console.error("Failed to send command:", error)); });
    if (func == 'captureAndRecognizeScreen')
      globalShortcut.register(key, () => captureAndRecognizeScreen(win));

    console.log(`Bound ${key}`);
  } catch (e) {
    console.log(`Failed to bind ${key}. Error: ${e}`);
    if (func == 'handleKeyPress')
      globalShortcut.register(defaultKey, () => win.webContents.send("key-press", param));
    if (func == 'send')
      globalShortcut.register(defaultKey, () => { void send(param).catch(error => console.error("Failed to send command:", error)); });
    if (func == 'captureAndRecognizeScreen')
      globalShortcut.register(defaultKey, () => captureAndRecognizeScreen(win));
  }
}

let sendQueue = Promise.resolve();

function send(data) {
  const sanitized = sanitizeString(data, 10000);
  if (!sanitized) return Promise.resolve();

  // Serialize game input, but let each command start as soon as the previous
  // input sequence has completed. The renderer controls longer RP delays.
  sendQueue = sendQueue
    .catch(() => {})
    .then(async () => {
      clipboard.writeText(sanitized);
      await sendFiveMAhkSequence();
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
  await ahkSleep(50);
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
  await ahkSleep(50);
  await keyboard.releaseKey(nutKey);
}

async function typeString(data) {
  releaseModifierKeys();
  const sanitized = sanitizeString(data, 10000);
  if (sanitized) await keyboard.type(sanitized);
}

function sendFiveMAhkKey(key) {
  return new Promise((resolve, reject) => {
    const escapedKey = key.replace(/[^A-Za-z0-9]/g, '');
    const command = `#NoTrayIcon\nSendMode, Input\nSetKeyDelay, 1, 1\nSendInput, {${escapedKey} down}\nSleep, 50\nSendInput, {${escapedKey} up}\nSleep, 100\nExitApp`;
    const child = spawn(AHK_EXE, ["/ErrorStdOut", "*"], { windowsHide: true });
    let output = "";
    child.stdout?.on("data", data => { output += data; });
    child.stderr?.on("data", data => { output += data; });
    child.on("error", reject);
    child.on("close", code => code === 0 ? resolve() : reject(new Error(`AutoHotkey failed with code ${code}: ${output}`)));
    child.stdin.write(command);
    child.stdin.end();
  });
}

function sendFiveMAhkSequence() {
  return new Promise((resolve, reject) => {
    const command = `#NoTrayIcon\nSendMode, Input\nSetKeyDelay, 1, 1\nSetControlDelay, -1\nSetWinDelay, -1\nSendInput, {t down}\nSleep, 150\nSendInput, {t up}\nSleep, 250\nSendInput, {Ctrl down}\nSleep, 30\nSendInput, {v down}\nSleep, 30\nSendInput, {v up}\nSleep, 30\nSendInput, {Ctrl up}\nSleep, 250\nSendInput, {Enter down}\nSleep, 30\nSendInput, {Enter up}\nSleep, 100\nExitApp`;
    const child = spawn(AHK_EXE, ["/ErrorStdOut", "*"], { windowsHide: true });
    let output = "";
    child.stdout?.on("data", data => { output += data; });
    child.stderr?.on("data", data => { output += data; });
    child.on("error", reject);
    child.on("close", code => code === 0 ? resolve() : reject(new Error(`AutoHotkey failed with code ${code}: ${output}`)));
    child.stdin.write(command);
    child.stdin.end();
  });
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
  keyboard.releaseKey(Key.LeftControl);
  keyboard.releaseKey(Key.LeftAlt);
  keyboard.releaseKey(Key.LeftShift);
  keyboard.releaseKey(Key.RightControl);
  keyboard.releaseKey(Key.RightAlt);
  keyboard.releaseKey(Key.RightShift);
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
function loadWindowState() {
  const filePath = path.join(app.getPath('userData'), 'window-position.json');
  if (fs.existsSync(filePath)) {
    const state = JSON.parse(fs.readFileSync(filePath));
    return state;
  }
  return null;
}

// Function to capture the screen and perform OCR
async function captureAndRecognizeScreen(win) {

}