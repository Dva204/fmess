//! Pro #5: Per-chat Reminders and private Notes stored locally by URL thread ID.
//!
//! Never reads message contents: keyed strictly by the opaque thread ID in
//! `/messages/(e2ee/)?t/<thread_id>`. Fires native OS notifications when due.

use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_notification::NotificationExt;

use crate::{
    features::{self, Feature},
    i18n::{self, pick},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    pub id: String,
    pub thread_id: String,
    pub label: String,
    pub note: String,
    pub due_at_secs: u64,
    #[serde(default)]
    pub fired: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RemindersStore {
    reminders: Vec<Reminder>,
    notes: BTreeMap<String, String>,
}

pub struct RemindersState(Mutex<RemindersStore>);

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Extract thread ID from a `/messages/t/<id>` or `/messages/e2ee/t/<id>` path.
pub fn parse_thread_id(path_or_url: &str) -> Option<String> {
    let idx = path_or_url.find("/t/")?;
    let rest = &path_or_url[idx + 3..];
    let id = rest.split(['/', '?', '#']).next()?.trim();
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

pub fn init<R: Runtime>(app: &AppHandle<R>) {
    let store = store_path(app)
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<RemindersStore>(&b).ok())
        .unwrap_or_default();
    app.manage(RemindersState(Mutex::new(store)));
    spawn_watcher(app.clone());
}

fn spawn_watcher<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(15));
        loop {
            ticker.tick().await;
            if !features::is_enabled(&app, Feature::Reminders) {
                continue;
            }
            let due = take_due_reminders(&app, now_secs());
            let lang = i18n::current(&app);
            for item in due {
                let title = if item.label.is_empty() {
                    pick(lang, "aMess Reminder", "Nhắc việc aMess").to_string()
                } else {
                    format!("aMess — {}", item.label)
                };
                let body = if item.note.is_empty() {
                    pick(lang, "Time to reply to this chat.", "Đến giờ trả lời đoạn chat này.").to_string()
                } else {
                    item.note
                };
                let _ = app.notification().builder().title(title).body(body).show();
            }
        }
    });
}

fn take_due_reminders<R: Runtime>(app: &AppHandle<R>, now: u64) -> Vec<Reminder> {
    let Some(state) = app.try_state::<RemindersState>() else {
        return Vec::new();
    };
    let mut guard = state.0.lock().unwrap();
    let mut fired_now = Vec::new();
    for r in &mut guard.reminders {
        if !r.fired && r.due_at_secs <= now {
            r.fired = true;
            fired_now.push(r.clone());
        }
    }
    if !fired_now.is_empty() {
        let _ = save(app, &guard);
    }
    fired_now
}

fn save<R: Runtime>(app: &AppHandle<R>, store: &RemindersStore) -> Result<(), String> {
    let path = store_path(app).ok_or_else(|| "no config directory".to_string())?;
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let bytes = serde_json::to_vec_pretty(store).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn store_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("reminders.json"))
}

#[tauri::command]
pub fn list_reminders<R: Runtime>(app: AppHandle<R>, thread_id: Option<String>) -> Result<Vec<Reminder>, String> {
    features::require(&app, Feature::Reminders)?;
    let state = app.state::<RemindersState>();
    let guard = state.0.lock().unwrap();
    let list = match thread_id {
        Some(tid) => guard
            .reminders
            .iter()
            .filter(|r| r.thread_id == tid && !r.fired)
            .cloned()
            .collect(),
        None => guard.reminders.iter().filter(|r| !r.fired).cloned().collect(),
    };
    Ok(list)
}

#[tauri::command]
pub fn add_reminder<R: Runtime>(
    app: AppHandle<R>,
    thread_id: String,
    label: String,
    note: String,
    delay_minutes: u64,
) -> Result<Reminder, String> {
    features::require(&app, Feature::Reminders)?;
    let parsed = parse_thread_id(&thread_id).unwrap_or_else(|| thread_id.trim().to_string());
    let tid = parsed.as_str();
    if tid.is_empty() {
        return Err("Open a chat first to add a reminder".into());
    }
    let delay = delay_minutes.clamp(1, 60 * 24 * 30);
    let now = now_secs();
    let reminder = Reminder {
        id: format!("rem-{now}-{}", tid.chars().take(8).collect::<String>()),
        thread_id: tid.to_string(),
        label: label.trim().chars().take(80).collect(),
        note: note.trim().chars().take(240).collect(),
        due_at_secs: now + delay * 60,
        fired: false,
    };
    let state = app.state::<RemindersState>();
    let mut guard = state.0.lock().unwrap();
    guard.reminders.push(reminder.clone());
    save(&app, &guard)?;
    Ok(reminder)
}

#[tauri::command]
pub fn delete_reminder<R: Runtime>(app: AppHandle<R>, id: String) -> Result<(), String> {
    features::require(&app, Feature::Reminders)?;
    let state = app.state::<RemindersState>();
    let mut guard = state.0.lock().unwrap();
    guard.reminders.retain(|r| r.id != id);
    save(&app, &guard)
}

#[tauri::command]
pub fn get_chat_note<R: Runtime>(app: AppHandle<R>, thread_id: String) -> Result<String, String> {
    features::require(&app, Feature::Reminders)?;
    let state = app.state::<RemindersState>();
    let guard = state.0.lock().unwrap();
    Ok(guard.notes.get(thread_id.trim()).cloned().unwrap_or_default())
}

#[tauri::command]
pub fn set_chat_note<R: Runtime>(app: AppHandle<R>, thread_id: String, note: String) -> Result<(), String> {
    features::require(&app, Feature::Reminders)?;
    let parsed = parse_thread_id(&thread_id).unwrap_or_else(|| thread_id.trim().to_string());
    let tid = parsed.as_str();
    if tid.is_empty() {
        return Err("Invalid thread ID".into());
    }
    let state = app.state::<RemindersState>();
    let mut guard = state.0.lock().unwrap();
    if note.trim().is_empty() {
        guard.notes.remove(tid);
    } else {
        guard.notes.insert(tid.to_string(), note);
    }
    save(&app, &guard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_thread_id_from_plain_and_e2ee_urls() {
        assert_eq!(parse_thread_id("https://www.facebook.com/messages/t/123456789/"), Some("123456789".into()));
        assert_eq!(parse_thread_id("/messages/e2ee/t/987654321?foo=bar"), Some("987654321".into()));
        assert_eq!(parse_thread_id("/messages/"), None);
    }
}
