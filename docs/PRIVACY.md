# Privacy & Local-Only Guarantee

aMess is designed to be 100% local-first:

1. **No servers, no telemetry, no analytics:** aMess has no backend server and collects zero usage data, crash reports, or analytics. The only outbound network request aMess itself makes is checking the configured GitHub Releases endpoint for app updates.
2. **No message reading or scraping:** aMess never reads, indexes, exports, backs up, or transmits your chat message contents.
   - Privacy Blur operates purely via CSS filters on DOM marks.
   - Per-chat reminders and notes are keyed only by the opaque thread ID in the URL.
   - Quick Reply Snippets `{ten}` substitution reads only the visible chat header title and never auto-sends.
3. **Offline license verification:** Pro license keys are verified locally using an embedded Ed25519 public key.
4. **Local storage paths:**
   - Settings, license, accounts metadata, salted PIN hash, snippets, and reminders are stored in your OS application config directory (`<app_config_dir>`).
   - Webview session data and custom themes/fonts are stored in `<app_data_dir>`.
5. **Strict webview sandboxing:** Remote web pages loaded in chat windows can only call the explicit allow-listed commands in `src-tauri/capabilities/messenger-web.json` and cannot read arbitrary files or execute programs.
