# sdtool (LEOverlay)

**Version:** 2.1.2  
**Author:** Xylum  
**License:** MIT

## Overview

sdtool (also known as LEOverlay) is an Electron-based desktop overlay application designed for law enforcement roleplay operations, specifically for the Los Santos County Sheriff's Department (LSSD). The application provides a keyboard-navigable menu system that automates various in-game commands and report generation tasks, streamlining gameplay activities such as traffic stops, impounds, citations, flight operations, and more.

## Features

- **Keyboard Navigation**: Navigate menus using global keyboard shortcuts (default: Ctrl+Shift+Arrow keys)
- **Mouse Support**: Left click any menu row to select it and open or run it, exactly like the select hotkey. A double click only fires once, and rows highlight while hovered
- **Focus Hotkey**: `Ctrl+Shift+Space` by default, pulls the overlay in front of FiveM from anywhere and sends focus straight back to the game when pressed again. Remappable under **Hotkeys > Focus SD Tool**
- **Pronoun Setting**: Set your pronoun under **Settings > Pronoun** (`she`, `he`, `xe/xem/xyr`, ...) and every roleplay command that says "they", "them" or "their" uses your pronoun instead
- **Commands Always Reach the Game**: Commands are always typed into the FiveM window, even when the overlay is the active window, and mouse-driven actions always hand focus back to the overlay afterwards so you can keep clicking
- **Traffic Stop Management**: Generate formatted traffic stop reports with citations, demerits, and vehicle details
- **Impound Operations**: Create impound reports with vehicle information and location details
- **Citation System**: Access a comprehensive database of traffic citations with fines and demerit information
- **Flight Operations (ATC)**: Manage air traffic control operations with departure/arrival locations and headings
- **DD Database**: Store and manage DD traces
- **BLS Operations**: Basic Life Support operations menu
- **Felony Stop Procedures**: Specialized menu for felony stop operations
- **Mechanic Operations**: Menu for vehicle mechanic-related tasks
- **Global Keybinds**: Customizable keyboard shortcuts for common commands (cruise control, gate access, toll payments, etc.)
- **Settings Persistence**: User settings, window position, and keybinds are saved between sessions
- **Report Generation**: Auto-generate forum-formatted reports that can be copied to clipboard and opened in browser
- **MDC Integration**: Parse MDC (Mobile Data Computer) information to extract vehicle and owner details

## Project Structure

```
leoverlay/
├── main.js                 # Electron main process - window management, IPC handlers, keyboard automation
├── preload.js              # Context bridge for secure IPC communication
├── native-input.js         # Native Windows scan-code keyboard input (SendInput)
├── window-focus.js         # Win32 helpers to find and focus the game / overlay windows
├── index.html              # Main application UI
├── index.js                # Renderer process logic - menu navigation, settings handling
├── menu.js                 # Main menu structure and generation logic
├── menu_felony_stop.js     # Felony stop menu definitions
├── menu_flight.js          # Flight/ATC operations menu
├── menu_sib.js             # DD menu
├── menu_bls.js             # Basic Life Support menu
├── menu_mechanic.js        # Mechanic operations menu
├── traffic_stop.js         # Traffic stop report generation
├── impound.js              # Impound report generation
├── citations.js            # Citation database
├── utilities.js            # Utility functions (date formatting, MDC parsing)
├── patrol.js               # Patrol-related functionality (if used)
├── settings.json           # Default settings template (created in userData at runtime)
├── window-position.json    # Window position template (created in userData at runtime)
├── LSSD.png                # Application icon
├── eng.traineddata         # Tesseract OCR training data (for future OCR features)
├── package.json            # Node.js dependencies and build configuration
└── LEOverlay.code-workspace # VS Code workspace configuration
```

## Technology Stack

### Core
- **Electron** (^44.0.0) - Desktop application framework
- **Node.js** - Runtime environment

### Dependencies
- **koffi** (^3.1.6) - FFI bindings to user32/kernel32, used for native input and window focus
- **bootstrap / jquery / sweetalert2 / @fortawesome/fontawesome-free** - UI libraries, loaded from `node_modules` so the overlay never waits on a CDN

### Frontend
- **Bootstrap 5.0.2** - CSS only (the JS bundle is not used and not shipped)
- **jQuery 3.7.1** - DOM manipulation
- **SweetAlert2 11.10.5** - Alert modals
- **Font Awesome 6.5.1** - Icons

All four are installed from npm and loaded from `node_modules`, so the overlay paints
without touching the network and keeps working offline.

### Build Tools
- **electron-builder** (^26.15.3) - Package and build executables

## Setup Instructions

### Prerequisites

1. **Node.js**: Install Node.js (version 14 or higher recommended)
   - Download from [nodejs.org](https://nodejs.org/)
   - Verify installation: `node --version`

2. **npm**: Comes with Node.js
   - Verify installation: `npm --version`

### Installation

1. **Clone or download the repository**
   ```bash
   cd leoverlay
   ```

2. **Install dependencies**
   ```bash
   npm install
   ```

   This will install all dependencies listed in `package.json`, including Electron and electron-builder.

3. **Verify installation**
   - Ensure `node_modules` folder is created
   - Check that Electron is installed: `npx electron --version`

## Running Locally

### Development Mode

To run the application in development mode:

```bash
npm start
```

This command executes `electron main.js` and launches the application window.

**Note:** The first time you run the application, it will create configuration files in the Electron userData directory:
- `settings.json` - User settings and preferences
- `keybinds.json` - Custom keyboard shortcuts
- `window-position.json` - Window position and size
- `sib.json` - DD trace database

On Windows, these files are typically located at:
```
%APPDATA%\sdtool\
```

### Application Controls

**Default Keyboard Shortcuts:**
- `Ctrl+Shift+Up` - Navigate menu up
- `Ctrl+Shift+Down` - Navigate menu down
- `Ctrl+Shift+Left` - Navigate back/go to previous menu
- `Ctrl+Shift+Right` - Select/enter menu item
- `Ctrl+Shift+Space` - Focus the SD Tool window (press again to hand focus back to FiveM)

All of these can be changed under **Hotkeys** in the app, which also offers Space, Insert,
Delete, Home, End, PageUp, PageDown and Backspace as keys, and keeps every modifier of a
combination (so re-saving `Ctrl+Shift+Up` no longer drops the Shift).

**Mouse:**
- Left click a row to select it and open or run it, the same as pressing the select hotkey.
- A double click only fires the row once, so a fast double click can never open a menu and
  then immediately run whatever lands under the cursor.
- Clicking a command row types it into FiveM and then brings the overlay back to the front,
  so you can keep clicking.

**Additional Keybinds (configurable):**
- `Ctrl+NumDiv` - Cruise control 80
- `Alt+NumDiv` - Cruise control 145
- `Shift+NumDiv` - Cruise control 120
- `Ctrl+NumSub` - Gate command
- `Alt+NumSub` - Set callsign -1
- `Shift+NumSub` - Delete cruiser
- `Ctrl+NumAdd` - Pay toll
- `Ctrl+NumMult` - Random plates/take stinger

## Building and Packaging

### Create Distributable Executable

To build a Windows executable installer:

```bash
npm run dist
```

This command uses `electron-builder` to:
1. Package the application with all dependencies
2. Create an NSIS installer (Windows)
3. Include the application icon (`LSSD.png`)
4. Output the installer to the `dist/` directory

**Build Configuration:**
- **Target**: NSIS installer for Windows
- **App ID**: `com.xylum.sdtool`
- **Icon**: `LSSD.png`

### Build Output

After running `npm run dist`, the installer will be located in:
```
dist/
└── SD Tool Setup X.X.X.exe  (where X.X.X is the version number)
```

**Default Installation Directory:**
- Per-user install (default): `%LOCALAPPDATA%\Programs\sdtool` (e.g. `C:\Users\<you>\AppData\Local\Programs\sdtool`)
- All-users install (selected in the installer wizard): `C:\Program Files\sdtool`

The application name is `sdtool`, so the install folder (`...\sdtool`), executable (`sdtool.exe`), and app shortcuts all use the `sdtool` name. The installer wizard still lets users change the directory during setup.

### Package Without Installer

To create an unpacked directory (for testing or manual distribution):

```bash
npm run pack
```

This creates a directory with the packaged application but does not create an installer. Useful for testing the packaged version before creating the installer.

### Troubleshooting Build Issues

#### Symbolic Link Permission Error

If you encounter an error like:
```
ERROR: Cannot create symbolic link : A required privilege is not held by the client.
```

This happens because electron-builder needs to create symbolic links but Windows requires special privileges. Here are solutions:

**Option 1: Enable Windows Developer Mode (Recommended)**
1. Open Windows Settings (Win + I)
2. Go to "Update & Security" → "For developers"
3. Enable "Developer Mode"
4. Restart your terminal and try building again

**Option 2: Run Terminal as Administrator**
1. Right-click on your terminal (Git Bash, Command Prompt, etc.)
2. Select "Run as administrator"
3. Navigate to your project directory
4. Run `npm run dist` again

**Option 3: Clear electron-builder Cache**
If the above don't work, clear the cache and rebuild:
```bash
# Clear electron-builder cache
rm -rf ~/AppData/Local/electron-builder/Cache
# Or on Windows Command Prompt:
# rmdir /s /q %LOCALAPPDATA%\electron-builder\Cache

# Then try building again
npm run dist
```

**Option 4: Skip Code Signing (Development Only)**
If you don't need code signing for development builds, you can skip it by adding this to your `package.json` build configuration:
```json
"build": {
  "appId": "com.xylum.sdtool",
  "win": {
    "target": "nsis",
    "icon": "LSSD.png",
    "sign": false
  }
}
```

## Architecture and Key Concepts

### Process Architecture

The application follows Electron's multi-process architecture:

1. **Main Process** (`main.js`):
   - Manages application lifecycle
   - Creates and controls BrowserWindow
   - Handles IPC (Inter-Process Communication)
   - Manages global keyboard shortcuts
   - Handles file system operations (settings, keybinds)
   - Keyboard automation using native SendInput (koffi)

2. **Renderer Process** (`index.js`, `index.html`):
   - UI rendering and user interaction
   - Menu navigation logic
   - Settings management
   - Communicates with main process via IPC

3. **Preload Script** (`preload.js`):
   - Security bridge between main and renderer
   - Exposes safe IPC methods to renderer
   - Implements context isolation

### Menu System

The menu system uses a hierarchical structure:
- Menus are defined in `menu.js` and specialized menu files
- Menu items can have:
  - `name`: Display name
  - `icon`: Font Awesome icon
  - `description`: Optional description text
  - `menu`: Submenu array (for navigation)
  - `actions`: Array of action objects (for execution)

### Settings Management

Settings are stored in JSON format in the Electron userData directory. The application:
- Loads settings on startup
- Saves settings when modified
- Validates required settings before executing actions
- Supports default values for missing settings

### Keyboard Automation

The application uses Windows `SendInput` through `koffi` (`native-input.js`):
- Hardware scan codes, which DirectInput/Raw-Input games like FiveM register (virtual keys are ignored by the game)
- In-process, so no PowerShell or AutoHotkey process is spawned per keystroke
- Clipboard paste for command text (copy + paste), which is faster and more reliable than emulating every character
- Handles modifier key releases to prevent stuck keys
- Sends keystrokes like F1 for in-game commands

### Report Generation

Reports are generated in forum BBCode format and can:
- Include formatted vehicle and citation information
- Calculate demerits and license suspension status
- Copy to clipboard automatically
- Open browser to forum posting page

## Configuration Files

### settings.json

Stored in userData directory. Contains:
- User preferences (badge number, radio frequency, callsigns)
- Traffic stop defaults (citation type, demerits, location)
- Vehicle information (from MDC imports)
- Flight operation defaults
- Department information

### keybinds.json

Stored in userData directory. Contains:
- Custom keyboard shortcuts for navigation
- Command shortcuts (cruise control, gate, toll, etc.)
- Format: `"key_name": "KeyCombo"` (e.g., `"up": "Ctrl+Shift+Up"`)

### sib.json

Stored in userData directory. Contains:
- DD traces array
- Suspect information database

## Development Notes

### Code Standards

- JavaScript ES6+ syntax
- PSR-12 coding standards (where applicable to JavaScript)
- Uses SweetAlert2 for alerts (not `alert()`)
- No nested Bootstrap cards in views
- Markdown files (except README.md) should be placed in `md/` folder

### Security Considerations

- Context isolation enabled
- Node integration disabled in renderer
- Remote module disabled
- IPC communication through preload script only
- No direct access to Node.js APIs from renderer

## Troubleshooting

### Application won't start
- Ensure Node.js is installed correctly
- Run `npm install` to ensure dependencies are installed
- Check for error messages in the terminal

### Keyboard shortcuts not working
- Ensure no other application is using the same shortcuts
- Check `keybinds.json` in userData directory
- Restart the application after modifying keybinds

### Settings not saving
- Check file permissions for userData directory
- Ensure the directory is writable
- Check console for error messages

### Build fails
- Ensure all dependencies are installed (`npm install`)
- Check that `LSSD.png` exists in the root directory
- Verify Node.js and npm versions are compatible

## License

MIT License - See LICENSE file for details

## Support

For issues, questions, or contributions, please refer to the project repository or contact the author (Xylum).

