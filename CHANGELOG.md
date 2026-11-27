# Changelog

## 0.1.0 — 2026-11-28
Initial release of **aMess** (forked from fMess 0.1.37, MIT License).

### Rebrand & Foundation
- Full rebrand to **aMess** (`io.github.dva204.amess`), new icon set, removed site analytics (`GA_ID`), added MIT attribution & Open-source licenses section in About & Settings.
- Added centralized Free/Pro feature-flag gate (`features.rs` + `window.__amessHasFeature`).
- Added offline Ed25519 Pro license verification (`license.rs`), Settings › Plan UI, and local `amess-keygen` CLI tool.

### Free Features
- Window tools: Always on Top, global Show/Hide shortcut (`tauri-plugin-global-shortcut`), launch at login.
- Basic Do Not Disturb schedule by weekday/time with quick toggle in system tray (silences popups/sounds while keeping unread badge updated).

### Pro Features
1. **Multi-Account:** Isolated webview sessions per account, floating switcher bar, `Cmd/Ctrl+Alt+1..9`, aggregated + per-account unread badges.
2. **App Lock:** Salted 100k-round SHA-256 PIN lock, auto-lock inactivity timer, full-cover local lock window (`ui/lock.html`).
3. **Privacy Mode (Blur):** Pure CSS/marks blur for names, avatars, previews, and messages; reveal on hover or hold `Alt`; toggle `Cmd/Ctrl+Shift+B`.
4. **Quick Reply Snippets:** Local template library with `/trigger` + `Tab` and `{ten}` header variable (inserts only, never auto-sends).
5. **Per-Chat Reminders & Notes:** Local reminders and private notes keyed by URL thread ID, with OS notification delivery.
6. **Advanced Themes:** Added Telegram, Discord, and iMessage themes + CSS export and validated custom theme saving.
7. **Extended Command Palette:** `Cmd/Ctrl+Shift+P` to jump to chats, toggle blur/lock, or switch accounts.
8. **Image Annotator:** `Cmd/Ctrl+Shift+S` pen, arrow, and blur box annotation that pastes directly into the composer.
