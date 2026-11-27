//! Free window utilities: Always on Top and global Show/Hide shortcut.

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::{settings::Settings, show_main_window, MAIN_WINDOW};

/// Apply Always-on-Top state to the main chat window (and active account windows).
pub fn apply_always_on_top<R: Runtime>(app: &AppHandle<R>, on: bool) {
    for (label, window) in app.webview_windows() {
        if label == MAIN_WINDOW || label.starts_with("account-") {
            let _ = window.set_always_on_top(on);
        }
    }
}

/// Toggle visibility of the active chat window.
pub fn toggle_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let visible = window.is_visible().unwrap_or(false);
        let focused = window.is_focused().unwrap_or(false);
        if visible && focused {
            let _ = window.hide();
        } else {
            show_main_window(app);
        }
    }
}

/// Register (or clear) the global Show/Hide shortcut from Settings.
pub fn apply_global_shortcut<R: Runtime>(app: &AppHandle<R>, shortcut_str: Option<&str>) -> Result<(), String> {
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();
    let Some(raw) = shortcut_str.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    let parsed: Shortcut = raw
        .parse()
        .map_err(|err| format!("Invalid shortcut '{raw}': {err}"))?;
    manager
        .on_shortcut(parsed, |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                toggle_main_window(app);
            }
        })
        .map_err(|err| format!("Could not register shortcut '{raw}': {err}"))
}

pub fn init<R: Runtime>(app: &AppHandle<R>, settings: &Settings) {
    apply_always_on_top(app, settings.always_on_top);
    if let Err(err) = apply_global_shortcut(app, settings.toggle_shortcut.as_deref()) {
        eprintln!("[amess] global shortcut init failed: {err}");
    }
}
