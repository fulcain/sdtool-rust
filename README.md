# SD Tool

SD Tool is a Windows desktop helper for LSSD roleplay. This repository contains the native Rust application.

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

## Features

- Native menu UI with the LSSD color theme and department logo
- Mouse and keyboard menu navigation, including a visible Back button
- Configurable global hotkeys and command shortcuts
- Saved settings and window position under `%APPDATA%\sdtool`
- Native Windows keyboard input for in-game commands

The Rust app reuses the old app's `%USERPROFILE%\AppData\Roaming\sdtool` profile when it exists, including `settings.json`, `keybinds.json`, and `sib.json`. Under **Settings > Import / Export Settings**, you can save or load a JSON backup containing those same three files.

The previous Electron app and the earlier Rust attempt are kept locally in `backup/`. That folder is ignored by Git and is not part of the repository.

## License

MIT
