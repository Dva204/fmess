//! Pro #1: Multi-Account support with isolated webview data directories.
//!
//! Each account owns a separate webview window (`main` for the primary account,
//! `account-<id>` for additional accounts) with its own isolated storage:
//! - Windows (WebView2) & Linux (WebKitGTK): separate `data_directory` per account.
//! - macOS (WKWebView): separate 16-byte `data_store_identifier` (macOS 14+).

use std::{fs, path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};
#[cfg(target_os = "macos")]
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, Runtime};

use crate::{
    badge,
    features::{self, Feature},
    settings, webview, MAIN_WINDOW,
};

pub const DEFAULT_ACCOUNT_ID: &str = "default";
pub const ACCOUNT_WINDOW_PREFIX: &str = "account-";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub unread: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccountsStore {
    active_id: String,
    accounts: Vec<Account>,
}

impl Default for AccountsStore {
    fn default() -> Self {
        Self {
            active_id: DEFAULT_ACCOUNT_ID.to_string(),
            accounts: vec![Account {
                id: DEFAULT_ACCOUNT_ID.to_string(),
                name: "Primary".to_string(),
                unread: 0,
            }],
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountsView {
    pub active_id: String,
    pub accounts: Vec<Account>,
    pub enabled: bool,
}

pub struct AccountsState(Mutex<AccountsStore>);

pub fn init<R: Runtime>(app: &AppHandle<R>) {
    let store = store_path(app)
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<AccountsStore>(&b).ok())
        .filter(|s| !s.accounts.is_empty())
        .unwrap_or_default();
    app.manage(AccountsState(Mutex::new(store)));
}

pub fn window_label_for(account_id: &str) -> String {
    if account_id == DEFAULT_ACCOUNT_ID {
        MAIN_WINDOW.to_string()
    } else {
        format!("{ACCOUNT_WINDOW_PREFIX}{account_id}")
    }
}

pub fn account_id_from_label(label: &str) -> String {
    if label == MAIN_WINDOW {
        DEFAULT_ACCOUNT_ID.to_string()
    } else {
        label
            .strip_prefix(ACCOUNT_WINDOW_PREFIX)
            .unwrap_or(DEFAULT_ACCOUNT_ID)
            .to_string()
    }
}

pub fn data_dir_for<R: Runtime>(app: &AppHandle<R>, account_id: &str) -> Option<PathBuf> {
    if account_id == DEFAULT_ACCOUNT_ID {
        return None;
    }
    Some(app.path().app_data_dir().ok()?.join("accounts").join(account_id))
}

/// Deterministic 16-byte identifier for macOS 14+ WKWebsiteDataStore isolation.
#[cfg(target_os = "macos")]
pub fn data_store_id_for(account_id: &str) -> [u8; 16] {
    let hash = Sha256::digest(format!("io.github.dva204.amess.account.{account_id}").as_bytes());
    let mut id = [0u8; 16];
    id.copy_from_slice(&hash[..16]);
    id
}

fn slug_id(name: &str, existing: &[Account]) -> String {
    let base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let base = if base.is_empty() || base == DEFAULT_ACCOUNT_ID {
        "acct".to_string()
    } else {
        base.chars().take(20).collect()
    };
    let mut candidate = base.clone();
    let mut n = 2usize;
    while existing.iter().any(|a| a.id == candidate) {
        candidate = format!("{base}-{n}");
        n += 1;
    }
    candidate
}

fn save<R: Runtime>(app: &AppHandle<R>, store: &AccountsStore) -> Result<(), String> {
    let path = store_path(app).ok_or_else(|| "no config directory".to_string())?;
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let bytes = serde_json::to_vec_pretty(store).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn store_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("accounts.json"))
}

pub fn current_view<R: Runtime>(app: &AppHandle<R>) -> AccountsView {
    let enabled = features::is_enabled(app, Feature::MultiAccount);
    let store = app.state::<AccountsState>().0.lock().unwrap().clone();
    AccountsView {
        active_id: store.active_id,
        accounts: store.accounts,
        enabled,
    }
}

pub fn update_unread<R: Runtime>(app: &AppHandle<R>, label: &str, count: i64) -> i64 {
    let id = account_id_from_label(label);
    let state = app.state::<AccountsState>();
    let mut guard = state.0.lock().unwrap();
    if let Some(acct) = guard.accounts.iter_mut().find(|a| a.id == id) {
        acct.unread = count.max(0);
    }
    guard.accounts.iter().map(|a| a.unread.max(0)).sum()
}

#[tauri::command]
pub fn list_accounts<R: Runtime>(app: AppHandle<R>) -> AccountsView {
    current_view(&app)
}

#[tauri::command]
pub async fn add_account<R: Runtime>(app: AppHandle<R>, name: String) -> Result<AccountsView, String> {
    features::require(&app, Feature::MultiAccount)?;
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Account name cannot be empty".into());
    }
    let id = {
        let state = app.state::<AccountsState>();
        let mut guard = state.0.lock().unwrap();
        let id = slug_id(trimmed, &guard.accounts);
        guard.accounts.push(Account {
            id: id.clone(),
            name: trimmed.chars().take(40).collect(),
            unread: 0,
        });
        save(&app, &guard)?;
        id
    };
    let settings = settings::current(&app);
    webview::create_account_window(&app, &id, &settings).map_err(|e| e.to_string())?;
    switch_account(app.clone(), id).await
}

#[tauri::command]
pub fn rename_account<R: Runtime>(app: AppHandle<R>, id: String, name: String) -> Result<AccountsView, String> {
    features::require(&app, Feature::MultiAccount)?;
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Account name cannot be empty".into());
    }
    {
        let state = app.state::<AccountsState>();
        let mut guard = state.0.lock().unwrap();
        let acct = guard
            .accounts
            .iter_mut()
            .find(|a| a.id == id)
            .ok_or_else(|| "Account not found".to_string())?;
        acct.name = trimmed.chars().take(40).collect();
        save(&app, &guard)?;
    }
    settings::broadcast_page_settings(&app);
    Ok(current_view(&app))
}

#[tauri::command]
pub async fn remove_account<R: Runtime>(app: AppHandle<R>, id: String) -> Result<AccountsView, String> {
    features::require(&app, Feature::MultiAccount)?;
    if id == DEFAULT_ACCOUNT_ID {
        return Err("Primary account cannot be removed".into());
    }
    let label = window_label_for(&id);
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.close();
    }
    if let Some(dir) = data_dir_for(&app, &id) {
        let _ = fs::remove_dir_all(dir);
    }
    {
        let state = app.state::<AccountsState>();
        let mut guard = state.0.lock().unwrap();
        guard.accounts.retain(|a| a.id != id);
        if guard.active_id == id {
            guard.active_id = DEFAULT_ACCOUNT_ID.to_string();
        }
        save(&app, &guard)?;
    }
    let _ = switch_account(app.clone(), DEFAULT_ACCOUNT_ID.to_string()).await;
    let total = update_unread(&app, MAIN_WINDOW, 0);
    if let Some(win) = app.get_webview_window(MAIN_WINDOW) {
        badge::apply_count(&win, total);
    }
    Ok(current_view(&app))
}

#[tauri::command]
pub async fn switch_account<R: Runtime>(app: AppHandle<R>, id: String) -> Result<AccountsView, String> {
    features::require(&app, Feature::MultiAccount)?;
    let exists = {
        let state = app.state::<AccountsState>();
        let mut guard = state.0.lock().unwrap();
        let found = guard.accounts.iter().any(|a| a.id == id);
        if found {
            guard.active_id = id.clone();
            let _ = save(&app, &guard);
        }
        found
    };
    if !exists {
        return Err("Account not found".into());
    }
    let target_label = window_label_for(&id);
    if app.get_webview_window(&target_label).is_none() && id != DEFAULT_ACCOUNT_ID {
        let settings = settings::current(&app);
        webview::create_account_window(&app, &id, &settings).map_err(|e| e.to_string())?;
    }
    for (label, win) in app.webview_windows() {
        if label == MAIN_WINDOW || label.starts_with(ACCOUNT_WINDOW_PREFIX) {
            if label == target_label {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            } else {
                let _ = win.hide();
            }
        }
    }
    settings::broadcast_page_settings(&app);
    Ok(current_view(&app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_generates_unique_non_default_ids() {
        let mut accounts = vec![Account {
            id: DEFAULT_ACCOUNT_ID.into(),
            name: "Primary".into(),
            unread: 0,
        }];
        let first = slug_id("Work", &accounts);
        assert_eq!(first, "work");
        accounts.push(Account {
            id: first,
            name: "Work".into(),
            unread: 0,
        });
        assert_eq!(slug_id("Work", &accounts), "work-2");
        assert_eq!(slug_id("default", &accounts), "acct");
    }

    #[test]
    fn label_roundtrip_preserves_account_id() {
        assert_eq!(window_label_for(DEFAULT_ACCOUNT_ID), MAIN_WINDOW);
        assert_eq!(account_id_from_label(MAIN_WINDOW), DEFAULT_ACCOUNT_ID);
        assert_eq!(window_label_for("work"), "account-work");
        assert_eq!(account_id_from_label("account-work"), "work");
    }
}
