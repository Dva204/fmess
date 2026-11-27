# aMess Architecture

aMess is a Tauri 2 desktop shell (Rust + system webviews) forked from [fMess](https://github.com/toanbku/fmess) (MIT).

## High-Level Diagram

```text
+-----------------------------------------------------------------------+
|                       aMess (Tauri 2 / Rust)                          |
+-----------------------------------------------------------------------+
|  Core Modules (src-tauri/src/):                                       |
|  - main.rs         : Plugin init, IPC handlers, window lifecycle      |
|  - features.rs     : Single Free/Pro feature-flag gate                |
|  - license.rs      : Offline Ed25519 Pro license verification         |
|  - settings.rs     : Atomic JSON persistence + live page sync         |
|  - dnd.rs          : Free weekday/time quiet-hours schedule           |
|  - window_tools.rs : Free Always-on-Top & global Show/Hide shortcut   |
|  - accounts.rs     : Pro multi-account isolated webviews              |
|  - app_lock.rs     : Pro salted SHA-256 PIN lock + idle auto-lock     |
|  - snippets.rs     : Pro local quick-reply templates (no auto-send)   |
|  - reminders.rs    : Pro per-chat reminders & notes (by URL threadId) |
|  - themes.rs       : Built-in + Pro themes + cssparser sandbox        |
|  - notify.rs / badge.rs / menu.rs / webview.rs / update.rs            |
+-------------------------------+---------------------------------------+
                                | Strict Tauri Capabilities
       +------------------------+------------------------+
       v                                                 v
[Chat Webviews: main, account-*]            [Local Windows: settings, lock]
  capabilities/messenger-web.json            capabilities/settings-window.json
  Injected script: $OUT_DIR/inject.js        capabilities/lock-window.json
  (build.rs joins inject/01..21*.js)         ui/settings.html, ui/lock.html
```

## Inject Pipeline
1. `src-tauri/build.rs` reads `src-tauri/src/inject/*.js` in lexicographical order and joins them into `$OUT_DIR/inject.js`.
2. `01-start.js` through `20-theme.js` share one closure scope (handling splash, privacy, marks `data-fmess-ui`, notifications, unread badge, themes, recovery).
3. `21-pro-features.js` runs as a self-contained IIFE gated by `window.__amessHasFeature(id)` (account switcher, Privacy Blur CSS, `/trigger` snippets, reminder modal, command palette, image annotator).

## Local Storage Layout
- `<app_config_dir>/settings.json`: App settings, DND schedule, window tools, theme & font preferences.
- `<app_config_dir>/license.json`: Offline Pro license key string.
- `<app_config_dir>/accounts.json`: Multi-account metadata (labels & unread counts).
- `<app_config_dir>/lock.json`: Salted 100,000-round SHA-256 PIN hash & auto-lock minutes.
- `<app_config_dir>/snippets.json`: Local quick-reply snippet templates.
- `<app_config_dir>/reminders.json`: Per-chat reminders and private notes keyed by URL thread ID.
- `<app_data_dir>/accounts/<id>/`: Isolated WebView2/WebKitGTK storage per secondary account (macOS 14+ uses `data_store_identifier`).

## Feature Flag & Offline License Model
- **Single gate:** Every Pro feature checks `features::require(&app, Feature::...)` in Rust and `window.__amessHasFeature(id)` in JS.
- **Offline Ed25519 verification:** Keys have the format `AMESS-PRO-<base64url(payload)>.<base64url(sig)>` verified against `PRO_PUBLIC_KEY_B64` embedded in `license.rs` with zero network calls.
- **Note on open-source "soft" gating:** Because aMess is open-source (MIT), client-side license checks are intentionally soft and designed for honest offline activation without DRM or telemetry.
