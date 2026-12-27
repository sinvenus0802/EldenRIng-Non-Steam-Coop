# ersc-gui

Modern Rust GUI launcher, settings editor, mod installer, and Steam achievement bridge for **Elden Ring Seamless Co-op** (`v0.2.0`).

## Features
- **Play Vanilla & Seamless Co-op buttons** on the Overview tab:
  - **Play Vanilla**: removes any leftover `steam_appid.txt` and launches plain Elden Ring natively via `steam://rungameid/1245620`.
  - **Seamless Co-op**: launches `ersc_launcher.exe` (AppID `480`), auto-starts `ersc_ach_bridge.exe` on AppID `1245620`, and injects `sinvenus_coop.dll` so Steam achievements unlock natively.
- **Reliable Achievement Bridge (`ersc_ach_bridge.exe`)**:
  - Multi-instance named pipe (`\\.\pipe\sinvenus_ach_bridge`) to avoid `ERROR_PIPE_BUSY`.
  - Isolated `%APPDATA%\ersc-ach-bridge` working directory with its own `steam_appid.txt` (`1245620`).
  - `WATCH <eldenring_pid>` auto-exit so Steam clears **Playing** the instant Elden Ring closes.
- **Full Settings Editor**: Gameplay, Enemy/Boss Scaling, Session/Password, Locale, and Mod Files installer tabs.

## Release Package (`dist/SeamlessCoop-Pack`)
- `ersc-gui.exe` — GUI launcher, settings editor & mod installer
- `ersc_ach_bridge.exe` — Companion Steam achievement bridge (`1245620`)
- `sinvenus_coop.dll` — `ISteamUserStats_v012` achievement forwarding hook
- `ersc_launcher.exe`, `steam_api64.dll`, `SeamlessCoop\` — Seamless Co-op runtime files

## Building from Source
```powershell
cargo build --release --workspace
```

## Releases
- **`v0.2.0`**: Play Vanilla / Seamless Co-op dual launch buttons, multi-instance achievement bridge pipe, isolated `steam_appid.txt` directory, and `WATCH <pid>` auto-exit.
