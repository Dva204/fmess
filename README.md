<p align="center">
  <img src="app-icon.png" width="128" alt="aMess">
</p>

<h1 align="center">aMess</h1>

<p align="center">
  <b>A lightweight, privacy-first desktop chat client with productivity tools.</b><br>
  Built with Tauri 2 (Rust + system webviews) for macOS, Windows, and Linux.
</p>

<p align="center">
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="docs/FEATURES.md">Features (Free &amp; Pro)</a> ·
  <a href="docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="docs/PRIVACY.md">Privacy</a> ·
  <a href="docs/RELEASE.md">Release Guide</a>
</p>

## Overview

**aMess** wraps web chats (`facebook.com/messages`) in a small native desktop window with native notifications, customizable themes, window utilities, and optional offline-unlocked **Pro** productivity tools.

- **100% local & private:** No external servers, no telemetry, no analytics, never reads or stores message content. See [docs/PRIVACY.md](docs/PRIVACY.md).
- **Free tier:** Clean chat window, Block Typing, clean links, native notifications & unread badge, built-in themes (Zalo, WhatsApp, Teams), Always on Top, global Show/Hide shortcut, launch at login, and Do Not Disturb quiet-hours schedule with tray toggle.
- **Pro tier (offline Ed25519 license):** Multi-Account isolated sessions, App Lock (salted PIN + auto-lock), Privacy Blur (hover/`Alt` reveal), Quick Reply Snippets (`/trigger`, never auto-sends), Per-Chat Reminders & Notes, Advanced Themes (Telegram, Discord, iMessage + CSS export), Extended Command Palette, and Image Annotator.

See the full comparison and shortcuts in [docs/FEATURES.md](docs/FEATURES.md).

## Build & Test from Source

```sh
npm install
npm run tauri dev
cargo test --manifest-path src-tauri/Cargo.toml --bin amess
node tests/pro-features.mjs
```

## Credits & Licenses

- **aMess** is created by [Đỗ Văn An (Dva204)](https://github.com/Dva204) and licensed under the [MIT License](LICENSE).
- Forked from [fMess](https://github.com/toanbku/fmess) (MIT License, © 2026 fMess contributors).
- Built with [Tauri](https://tauri.app/), Rust, `cssparser`, `fontdb`, `ed25519-dalek`, and open-source crates.

> **Disclaimer:** aMess is an independent open-source project and is **not affiliated with, endorsed by, or sponsored by Meta Platforms, Inc.**
