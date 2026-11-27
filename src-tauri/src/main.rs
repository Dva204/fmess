// fMess: an unofficial desktop shell for Messenger on the web.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod accounts;
mod app_lock;
mod badge;
mod dnd;
mod downloads;
mod features;
mod fonts;
mod i18n;
mod icon;
mod license;
mod links;
mod menu;
mod notify;
mod recover;
mod reminders;
#[cfg(debug_assertions)]
mod probe;
mod settings;
mod snippets;
mod themes;
mod update;
mod webview;
#[cfg(windows)]
mod webview2;
mod window_tools;

use tauri::{AppHandle, Manager, Runtime, WindowEvent};
use tauri_plugin_window_state::StateFlags;

pub const MAIN_WINDOW: &str = "main";

/// Passed by the login item, so fMess can start hidden when the user asked.
pub const AUTOSTART_ARG: &str = "--autostart";

fn main() {
    // Without WebView2 no window can open (Windows).
    #[cfg(windows)]
    if !webview2::check() {
        return;
    }
    // Before any web view exists: WebKit asks AppKit once, when it starts.
    #[cfg(target_os = "macos")]
    webview::prefer_overlay_scrollbars();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_main_window(app)
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                // Closing only hides the window, so never restore it hidden.
                .with_state_flags(StateFlags::all() & !StateFlags::VISIBLE)
                // Not popups: they open centred on fMess's window anyway. On
                // Windows restoring one froze fMess. A popup is built on the
                // main thread, inside WebView2's new-window callback, and this
                // plugin moved it while Tauri held its plugin lock; the move's
                // own window events then waited for that lock forever. Labels
                // start again at popup-1 each run, so every call after the
                // first one closed hung.
                .with_filter(|label| !label.starts_with(webview::POPUP_PREFIX))
                .build(),
        )
        .plugin(tauri_plugin_autostart::Builder::new().arg(AUTOSTART_ARG).build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            notify::notify,
            notify::clear_notifications,
            notify::test_notification,
            badge::set_unread_count,
            downloads::show_download,
            settings::get_settings,
            settings::update_settings,
            settings::sync_messenger_prefs,
            settings::set_pane_widths,
            settings::set_messenger_pref,
            settings::open_messenger_preferences,
            webview::open_settings,
            themes::list_themes,
            themes::add_theme,
            themes::remove_theme,
            themes::export_theme,
            themes::save_custom_theme,
            fonts::list_fonts,
            fonts::add_font,
            fonts::remove_font,
            icon::choose_app_icon,
            icon::reset_app_icon,
            update::check_for_updates,
            webview::set_viewer_open,
            menu::show_account_menu,
            menu::menu_shortcut,
            recover::restart_for_stuck_chats,
            license::get_plan_status,
            license::activate_license,
            license::deactivate_license,
            features::check_feature,
            accounts::list_accounts,
            accounts::add_account,
            accounts::rename_account,
            accounts::remove_account,
            accounts::switch_account,
            app_lock::get_lock_status,
            app_lock::set_lock_pin,
            app_lock::disable_lock,
            app_lock::lock_now,
            app_lock::unlock_with_pin,
            snippets::list_snippets,
            snippets::save_snippet,
            snippets::delete_snippet,
            reminders::list_reminders,
            reminders::add_reminder,
            reminders::delete_reminder,
            reminders::get_chat_note,
            reminders::set_chat_note,
        ])
        .on_menu_event(menu::handle)
        .setup(|app| {
            let handle = app.handle();
            license::init(handle);
            accounts::init(handle);
            snippets::init(handle);
            reminders::init(handle);
            let settings = settings::init(handle);
            #[cfg(windows)]
            notify::register_app_id(handle, settings.app_name());
            handle.set_theme(settings::messenger_theme(settings.messenger_dark_mode.as_deref()));
            webview::create_main_window(handle, &settings)?;
            window_tools::init(handle, &settings);
            app_lock::init(handle);
            menu::install(handle)?;
            icon::apply(handle);
            notify::route_clicks(handle)?;
            update::check_in_background(handle);
            #[cfg(debug_assertions)]
            probe::run(handle.clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(true) = event {
                app_lock::touch_activity(window.app_handle());
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() != MAIN_WINDOW && !window.label().starts_with(accounts::ACCOUNT_WINDOW_PREFIX) {
                    return;
                }
                if settings::current(window.app_handle()).close_to_tray {
                    // Keep running in the tray and Dock so messages keep arriving.
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    window.app_handle().exit(0);
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to build fMess")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                show_main_window(_app);
            }
        });
}

pub fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
    if app_lock::is_locked(app) {
        if let Some(lock) = app.get_webview_window(app_lock::LOCK_WINDOW) {
            let _ = lock.show();
            let _ = lock.set_focus();
        }
        return;
    }
    let active_label = app
        .try_state::<accounts::AccountsState>()
        .map(|_| accounts::window_label_for(&accounts::current_view(app).active_id))
        .unwrap_or_else(|| MAIN_WINDOW.to_string());
    if let Some(window) = app.get_webview_window(&active_label).or_else(|| app.get_webview_window(MAIN_WINDOW)) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}
