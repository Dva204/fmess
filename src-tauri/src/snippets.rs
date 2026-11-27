//! Pro #4: Local Quick Reply Snippets library.
//!
//! Snippets are stored locally at `<app_config_dir>/snippets.json`.
//! The page script inserts the snippet text into the composer when triggered by
//! `/name` or the snippet picker; it NEVER auto-sends messages.

use std::{fs, path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

use crate::features::{self, Feature};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snippet {
    pub id: String,
    /// Short trigger word without leading slash, e.g. "hi" -> typed as `/hi`.
    pub trigger: String,
    /// Template body; may include `{ten}` for chat header name substitution.
    pub content: String,
}

pub struct SnippetsState(Mutex<Vec<Snippet>>);

pub fn init<R: Runtime>(app: &AppHandle<R>) {
    let items = store_path(app)
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Vec<Snippet>>(&b).ok())
        .unwrap_or_default();
    app.manage(SnippetsState(Mutex::new(items)));
}

pub fn normalize_trigger(raw: &str) -> String {
    raw.trim()
        .trim_start_matches('/')
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .take(32)
        .collect()
}

#[cfg(test)]
pub fn render_template(content: &str, chat_name: Option<&str>) -> String {
    let name = chat_name.map(str::trim).unwrap_or("");
    content.replace("{ten}", name)
}

fn save<R: Runtime>(app: &AppHandle<R>, items: &[Snippet]) -> Result<(), String> {
    let path = store_path(app).ok_or_else(|| "no config directory".to_string())?;
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let bytes = serde_json::to_vec_pretty(items).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn store_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("snippets.json"))
}

#[tauri::command]
pub fn list_snippets<R: Runtime>(app: AppHandle<R>) -> Result<Vec<Snippet>, String> {
    features::require(&app, Feature::Snippets)?;
    let state = app.state::<SnippetsState>();
    let items = state.0.lock().unwrap().clone();
    Ok(items)
}

#[tauri::command]
pub fn save_snippet<R: Runtime>(
    app: AppHandle<R>,
    id: Option<String>,
    trigger: String,
    content: String,
) -> Result<Vec<Snippet>, String> {
    features::require(&app, Feature::Snippets)?;
    let trig = normalize_trigger(&trigger);
    if trig.is_empty() {
        return Err("Snippet trigger cannot be empty".into());
    }
    if content.trim().is_empty() {
        return Err("Snippet content cannot be empty".into());
    }
    let state = app.state::<SnippetsState>();
    let mut guard = state.0.lock().unwrap();
    if let Some(existing_id) = id {
        if let Some(item) = guard.iter_mut().find(|s| s.id == existing_id) {
            item.trigger = trig;
            item.content = content;
        } else {
            guard.push(Snippet {
                id: existing_id,
                trigger: trig,
                content,
            });
        }
    } else {
        let new_id = format!("snip-{}", trig);
        guard.retain(|s| s.id != new_id && s.trigger != trig);
        guard.push(Snippet {
            id: new_id,
            trigger: trig,
            content,
        });
    }
    save(&app, &guard)?;
    Ok(guard.clone())
}

#[tauri::command]
pub fn delete_snippet<R: Runtime>(app: AppHandle<R>, id: String) -> Result<Vec<Snippet>, String> {
    features::require(&app, Feature::Snippets)?;
    let state = app.state::<SnippetsState>();
    let mut guard = state.0.lock().unwrap();
    guard.retain(|s| s.id != id);
    save(&app, &guard)?;
    Ok(guard.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigger_normalization_strips_slash_and_spaces() {
        assert_eq!(normalize_trigger(" /Hello_1! "), "hello_1");
        assert_eq!(normalize_trigger("///"), "");
    }

    #[test]
    fn template_substitutes_ten_without_touching_other_text() {
        assert_eq!(render_template("Chào {ten}, mình sẽ phản hồi sớm!", Some("An")), "Chào An, mình sẽ phản hồi sớm!");
        assert_eq!(render_template("Chào {ten}!", None), "Chào !");
    }
}
