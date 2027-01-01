# SD Tool

SD Tool is a Windows desktop helper for LSSD roleplay. This repository contains the native Rust application.

## Rust v3 vs. Electron v2.1.2

The Rust rewrite keeps SD Tool's core roleplay tools while removing the Electron browser runtime from the app.

| | Rust v3 | Electron v2.1.2 |
|---|---|---|
| App runtime | Native Windows app built in Rust | Electron app using Chromium and Node.js |
| Storage | Standalone `sdtool.exe`: 5.62 MiB | Installer: 107.64 MiB; extracted app folder: 376.22 MiB |
| Startup and memory | Avoids starting Chromium, so it has less runtime overhead and is designed to start quickly and use less idle memory | Starts an Electron/Chromium runtime alongside the app |
| Controls | Native global hotkeys, keyboard input, and window focus handling | Electron UI with native input support |
| User data | Reuses the existing `%APPDATA%\sdtool` settings and supports JSON backup import/export | Stores settings in the same user profile |

These sizes come from the current Rust release executable and the archived Electron v2.1.2 build in `old-sd-tool/dist`. The standalone Rust executable is about 67× smaller than the extracted Electron app folder. The Electron installer and Rust executable are different artifact types, so their sizes are listed separately. Startup and memory comparisons are architectural expectations; no controlled side-by-side benchmark has been run.

## Credits

The original SD Tool and its Electron application were developed by **Xylum**. The Rust version is maintained and updated by **[@fulcain](https://github.com/fulcain)**. This version continues the original project and preserves credit to its original developer.

## Build and run

Install the Rust toolchain, then run:

```powershell
cargo build --release
./target/release/sdtool.exe
```

The release executable is written to `target\release\sdtool.exe`.

## GitHub Releases

Pushing a version tag that starts with `v` starts the Windows x64 release workflow. It builds the standalone `.exe` and a per-user Windows installer, then creates or updates a GitHub Release with both files and their SHA-256 checksums. The installer adds a Start Menu shortcut and offers an optional desktop shortcut. For example, after the workflow is on GitHub, push a tag such as `v3.0.0` to publish that version.

To release from Windows PowerShell, first commit your app changes and make sure the working tree is clean, then run:

```powershell
.\release.ps1
```

This increments the patch version, builds the app, commits the version update, and pushes `main` with the matching `vX.Y.Z` tag. Use `-Bump minor` or `-Bump major` for those version increments. If a push fails after the local tag is created, rerun the script to resume pushing that pending release.

## Features

- Native menu UI with the LSSD color theme and department logo
- Mouse and keyboard menu navigation, including a visible Back button
- Configurable global hotkeys and command shortcuts
- Checks GitHub Releases at startup and shows an in-app link when a newer version is available
- Saved settings and window position under `%APPDATA%\sdtool`
- Native Windows keyboard input for in-game commands

The Rust app reuses the old app's `%USERPROFILE%\AppData\Roaming\sdtool` profile when it exists, including `settings.json`, `keybinds.json`, and `sib.json`. Under **Settings > Import / Export Settings**, you can save or load a JSON backup containing those same three files.

The previous Electron app and the earlier Rust attempt are kept locally in `backup/`. That folder is ignored by Git and is not part of the repository.

## License

MIT
