# 2.1.2 Changelog

- Performance has been boosted throughout the app. It uses far less CPU and memory while FiveM is running, starts faster, and responds faster to every hotkey and click.
- The UI libraries (jQuery, Bootstrap CSS, SweetAlert2, Font Awesome) now ship inside the app instead of being downloaded from CDNs, so the overlay paints immediately and keeps working offline. Bootstrap's unused JavaScript is no longer shipped at all.
- The tool no longer loads image, OCR, screen capture and third-party keyboard libraries it never used.
- The menu is rendered once per update instead of once per file the app loads, and the table is built in a single pass with one click handler. Hover highlighting is now pure CSS, so keyboard navigation and clicks no longer rework the whole table.
- Settings are cached in memory, so sending a command no longer re-reads and re-parses settings.json on every hotkey press.
- Key sending and text typing use the same in-process native input as the hotkeys, so no PowerShell process is started per keystroke or per click.
- Saving the window position is throttled and no longer blocks the app while the window is dragged or resized, and the game window is found once and remembered instead of scanning every open window on every command.
- The window is created hidden and shown on its first painted frame (no white flash), the spell checker is off, and no application menu is built.
- The installer is much smaller: the unused OCR training data, the legacy main.html prototype, patrol.js and package.json.bak are gone, and only the used parts of the bundled icon library are packaged.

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