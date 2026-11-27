# aMess Features (Free vs Pro)

| Feature | Free | Pro | Notes / Platform Limits |
|---|:---:|:---:|---|
| Clean desktop chat window (no feed/reels), Block Typing, clean links | Yes | Yes | macOS, Windows, Linux |
| Native notifications, unread badge, tray icon, close-to-tray | Yes | Yes | Quick reply & sender photo require signed macOS build |
| Built-in themes (Zalo, WhatsApp, Teams) + custom CSS & fonts | Yes | Yes | Validated by `cssparser` (no external URLs or `@import`) |
| **Window tools:** Always on Top, global Show/Hide shortcut, launch at login | Yes | Yes | Configurable in Settings › General |
| **Do Not Disturb schedule:** Quiet hours by weekday/time + tray quick toggle | Yes | Yes | Silences popups/sounds while still updating badge |
| **Multi-Account:** Isolated sessions, switcher bar, per-account unread | — | Yes | Windows/Linux: separate `data_directory`. macOS: requires macOS 14+ (`data_store_identifier`) |
| **App Lock:** Salted PIN hash, auto-lock idle timer, full-cover lock screen | — | Yes | Biometric flag available on Windows/macOS; Linux is PIN-only |
| **Privacy Mode (Blur):** Blur names, avatars, previews, chat; hover or hold `Alt` | — | Yes | Pure CSS/marks, never reads message text |
| **Quick Reply Snippets:** `/trigger` + `Tab`, `{ten}` from chat header | — | Yes | Inserts into composer only; **never auto-sends** |
| **Per-Chat Reminders & Notes:** Keyed by URL thread ID, OS notification | — | Yes | Stored locally; never reads message content |
| **Advanced Themes:** Telegram, Discord, iMessage + CSS export/editor | — | Yes | Built-in Pro themes + validated custom CSS saving |
| **Extended Command Palette:** Jump to chat, toggle blur/lock, switch account | — | Yes | `Cmd/Ctrl+Shift+P` |
| **Screenshot / Image Annotator:** Pen, arrow, blur box, paste to composer | — | Yes | `Cmd/Ctrl+Shift+S` |

## Keyboard Shortcuts

*(Use `Ctrl` on Windows/Linux and `Cmd` on macOS.)*

| Shortcut | Action | Tier |
|---|---|---|
| `Cmd/Ctrl+K` | Search chats | Free |
| `Cmd/Ctrl+N` | New message | Free |
| `Cmd/Ctrl+1..9` | Open 1st..9th chat | Free |
| `Cmd/Ctrl+Shift+]` / `[` | Next / previous chat | Free |
| `Cmd/Ctrl+,` | Open Settings | Free |
| Custom (Settings) | Global Show/Hide window | Free |
| `Cmd/Ctrl+Alt+1..9` | Switch account | Pro |
| `Cmd/Ctrl+Shift+B` | Toggle Privacy Blur (hold `Alt` to peek) | Pro |
| `/trigger` + `Tab` | Expand Quick Reply Snippet in composer | Pro |
| `Cmd/Ctrl+Shift+R` | Open Per-Chat Reminder & Note | Pro |
| `Cmd/Ctrl+Shift+P` | Open Extended Command Palette | Pro |
| `Cmd/Ctrl+Shift+S` | Open Image Annotator & Paste | Pro |
