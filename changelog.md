# 2.1.2 Changelog

- Performance: the UI libraries (jQuery, Bootstrap CSS, SweetAlert2, Font Awesome) now ship inside the app instead of being downloaded from CDNs. The overlay paints immediately and works offline; the unused Bootstrap JavaScript is no longer shipped at all.
- Performance: the menu is rendered once per update instead of once per file the app loads, so startup no longer rebuilds the same menu three times.
- Performance: the menu table is built in one pass and driven by a single delegated click handler. Hover highlighting is now CSS, and the selection highlight only touches the rows that change, so keyboard navigation and clicks no longer rework the whole table.
- Performance: settings are cached in memory. The command path no longer re-reads and re-parses settings.json on every hotkey press.
- Performance: the window is created hidden and shown on first paint (no white flash), the spell checker is off, and no application menu is built.
- The installer no longer carries the unused OCR training data, the legacy main.html prototype, patrol.js or package.json.bak, and only the used parts of the bundled icon library are packaged.
- Performance: the tool no longer loads image, OCR, screen capture and third-party keyboard libraries it never used. The install is much smaller and far less memory is in use while FiveM is running.
- Performance: key sending and text typing use the same in-process native input as the hotkeys, so no PowerShell process is started per keystroke or per click.
- Performance: saving the window position is throttled and no longer blocks the app while the window is dragged or resized.
- Performance: the game window is found once and remembered instead of scanning every open window on every command.

# 2.1.1 Changelog

- Removed the 20 second trace cooldown. Traces can now be run back to back.
- Added a Pronoun setting. Set it under Settings > Pronoun (she, he, xe/xem/xyr, ...) and every roleplay command that says "they", "them" or "their" uses your pronoun instead.
- Added a back button next to the breadcrumb. It goes back one menu level, the same as the back hotkey, and only shows inside a submenu.
- The menu can now be driven with the mouse: a left click on a row selects it and opens or runs it, exactly like the select hotkey. Double clicks only fire once.
- Added a Focus SD Tool hotkey (default Ctrl+Shift+Space) that pulls the window in front of FiveM, and sends focus back to the game when pressed again. It can be changed under Hotkeys > Focus SD Tool.
- Commands are now always typed into the game window. If the SD Tool has focus (for example after clicking a menu row) focus is handed to FiveM first, and mouse driven actions bring the tool back to the front afterwards.
- Added a Game Window setting so the tool knows which window to send commands to and focus (default FiveM).
- Added a Focus Tool After Clicking setting to keep the game focused after a clicked command instead of returning to the tool. (Later made permanent: the tool always comes back to the front after a clicked command.)
- Keybind dialogs now keep every modifier when saving (Ctrl+Shift is no longer dropped), and offer Space, Insert, Delete, Home, End, PageUp, PageDown and Backspace as keys.

# 2.1.0 Changelog

- Fixed commands not being sent to FiveM.
- Added the ability to import and export settings in case they are needed after reinstalling Windows.
- Added the ability to enable or disable menu items in the main section.
- Changed the default F8 screenshot hotkey to F1.
- Changed the DD department radio to have two default options. You can also add, edit, and delete radio options as needed.
- Added a new department radio option for vehicle repairs.
- Added an option to keep the app always on top of other windows. This can be toggled in the settings.
- Added breadcrumb navigation to make it easier to understand which section of the app you are currently in. This can be enabled or disabled in the settings.