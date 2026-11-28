//! Pro #2: App Lock with salted PIN hash, auto-lock idle timer, and full-cover lock window.
//!
//! - PIN is NEVER stored in plaintext; stored as 100,000-round iterated SHA-256
//!   with a random 16-byte salt in `<app_config_dir>/lock.json`.
//! - When locked, all chat windows are hidden and a dedicated local `lock` window
//!   (`ui/lock.html`) covers the app until unlocked.
//! - Biometric option (Windows Hello / Touch ID) is flagged per-platform; Linux
//!   cleanly falls back to PIN-only.

use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::{engine::general_purpose::STANDARD, Engine};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

use crate::{
    accounts::ACCOUNT_WINDOW_PREFIX,
    features::{self, Feature},
    i18n::{self, pick},
    MAIN_WINDOW,
};

pub const LOCK_WINDOW: &str = "lock";
const HASH_ROUNDS: u32 = 100_000;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct LockConfig {
    enabled: bool,
    salt_b64: String,
    pin_hash_b64: String,
    auto_lock_minutes: u32,
    biometric_enabled: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LockStatus {
    pub enabled: bool,
    pub locked: bool,
    pub auto_lock_minutes: u32,
    pub biometric_enabled: bool,
    pub biometric_supported: bool,
}

pub struct LockState {
    config: Mutex<LockConfig>,
    locked: AtomicBool,
    last_activity: AtomicU64,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn biometric_supported() -> bool {
    cfg!(any(target_os = "windows", target_os = "macos"))
}

pub fn hash_pin(pin: &str, salt: &[u8]) -> [u8; 32] {
    let mut buf = [0u8; 32];
    let mut hasher = Sha256::new();
    hasher.update(salt);
    hasher.update(pin.as_bytes());
    buf.copy_from_slice(&hasher.finalize());
    for _ in 1..HASH_ROUNDS {
        let mut next = Sha256::new();
        next.update(salt);
        next.update(buf);
        buf.copy_from_slice(&next.finalize());
    }
    buf
}

pub fn verify_pin(pin: &str, salt_b64: &str, expected_b64: &str) -> bool {
    let Ok(salt) = STANDARD.decode(salt_b64) else {
        return false;
    };
    let Ok(expected) = STANDARD.decode(expected_b64) else {
        return false;
    };
    if expected.len() != 32 {
        return false;
    }
    let computed = hash_pin(pin, &salt);
    // Constant-time comparison
    let mut diff = 0u8;
    for (a, b) in computed.iter().zip(expected.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

pub fn init<R: Runtime>(app: &AppHandle<R>) {
    let config = lock_path(app)
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<LockConfig>(&b).ok())
        .unwrap_or_default();
    let start_locked = config.enabled && features::is_enabled(app, Feature::AppLock);
    app.manage(LockState {
        config: Mutex::new(config),
        locked: AtomicBool::new(start_locked),
        last_activity: AtomicU64::new(now_secs()),
    });
    if start_locked {
        show_lock_screen(app);
    }
    spawn_idle_watcher(app.clone());
}

pub fn is_locked<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<LockState>()
        .is_some_and(|s| s.locked.load(Ordering::Relaxed))
}

pub fn touch_activity<R: Runtime>(app: &AppHandle<R>) {
    if let Some(state) = app.try_state::<LockState>() {
        state.last_activity.store(now_secs(), Ordering::Relaxed);
    }
}

fn spawn_idle_watcher<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(30));
        loop {
            ticker.tick().await;
            if !features::is_enabled(&app, Feature::AppLock) {
                continue;
            }
            let Some(state) = app.try_state::<LockState>() else {
                continue;
            };
            if state.locked.load(Ordering::Relaxed) {
                continue;
            }
            let (enabled, mins) = {
                let cfg = state.config.lock().unwrap();
                (cfg.enabled, cfg.auto_lock_minutes)
            };
            if enabled && mins > 0 {
                let idle = now_secs().saturating_sub(state.last_activity.load(Ordering::Relaxed));
                if idle >= (mins as u64) * 60 {
                    state.locked.store(true, Ordering::Relaxed);
                    show_lock_screen(&app);
                }
            }
        }
    });
}

fn show_lock_screen<R: Runtime>(app: &AppHandle<R>) {
    for (label, win) in app.webview_windows() {
        if label == MAIN_WINDOW || label.starts_with(ACCOUNT_WINDOW_PREFIX) {
            let _ = win.hide();
        }
    }
    if let Some(win) = app.get_webview_window(LOCK_WINDOW) {
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let lang = i18n::current(&handle);
        let _ = WebviewWindowBuilder::new(&handle, LOCK_WINDOW, WebviewUrl::App("lock.html".into()))
            .title(pick(lang, "aMess Locked", "aMess đang khóa"))
            .initialization_script(format!("window.__fmessLang = {};", serde_json::json!(lang)))
            .inner_size(420.0, 360.0)
            .resizable(false)
            .always_on_top(true)
            .center()
            .build();
    });
}

fn hide_lock_screen<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window(LOCK_WINDOW) {
        let _ = win.close();
    }
    crate::show_main_window(app);
}

fn status_of<R: Runtime>(app: &AppHandle<R>) -> LockStatus {
    let state = app.state::<LockState>();
    let cfg = state.config.lock().unwrap();
    LockStatus {
        enabled: cfg.enabled,
        locked: state.locked.load(Ordering::Relaxed),
        auto_lock_minutes: cfg.auto_lock_minutes,
        biometric_enabled: cfg.biometric_enabled && biometric_supported(),
        biometric_supported: biometric_supported(),
    }
}

fn save<R: Runtime>(app: &AppHandle<R>, cfg: &LockConfig) -> Result<(), String> {
    let path = lock_path(app).ok_or_else(|| "no config directory".to_string())?;
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let bytes = serde_json::to_vec_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn lock_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("lock.json"))
}

#[tauri::command]
pub fn get_lock_status<R: Runtime>(app: AppHandle<R>) -> LockStatus {
    status_of(&app)
}

#[tauri::command]
pub fn set_lock_pin<R: Runtime>(
    app: AppHandle<R>,
    current_pin: Option<String>,
    pin: String,
    auto_lock_minutes: u32,
    biometric_enabled: bool,
) -> Result<LockStatus, String> {
    features::require(&app, Feature::AppLock)?;
    let lang = i18n::current(&app);
    let state = app.state::<LockState>();
    let existing = state.config.lock().unwrap().clone();

    if existing.enabled {
        let cur = current_pin.as_deref().map(str::trim).unwrap_or("");
        if cur.is_empty() || !verify_pin(cur, &existing.salt_b64, &existing.pin_hash_b64) {
            return Err(pick(
                lang,
                "Current PIN is incorrect.",
                "Mã PIN hiện tại không đúng.",
            )
            .into());
        }
    }

    let trimmed = pin.trim();
    let (salt_b64, pin_hash_b64) = if existing.enabled && trimmed.is_empty() {
        // Keep existing PIN, only update auto-lock / biometric settings.
        (existing.salt_b64, existing.pin_hash_b64)
    } else {
        if trimmed.len() < 4 || trimmed.len() > 32 {
            return Err(pick(
                lang,
                "PIN must be between 4 and 32 characters.",
                "Mã PIN phải có từ 4 đến 32 ký tự.",
            )
            .into());
        }
        let mut salt = [0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut salt);
        let digest = hash_pin(trimmed, &salt);
        (STANDARD.encode(salt), STANDARD.encode(digest))
    };

    let next = LockConfig {
        enabled: true,
        salt_b64,
        pin_hash_b64,
        auto_lock_minutes,
        biometric_enabled: biometric_enabled && biometric_supported(),
    };
    save(&app, &next)?;
    *state.config.lock().unwrap() = next;
    state.last_activity.store(now_secs(), Ordering::Relaxed);
    Ok(status_of(&app))
}

#[tauri::command]
pub fn disable_lock<R: Runtime>(app: AppHandle<R>, pin: String) -> Result<LockStatus, String> {
    features::require(&app, Feature::AppLock)?;
    let lang = i18n::current(&app);
    let state = app.state::<LockState>();
    {
        let cfg = state.config.lock().unwrap();
        if cfg.enabled && !verify_pin(pin.trim(), &cfg.salt_b64, &cfg.pin_hash_b64) {
            return Err(pick(
                lang,
                "Current PIN is incorrect.",
                "Mã PIN hiện tại không đúng.",
            )
            .into());
        }
    }
    let cleared = LockConfig::default();
    save(&app, &cleared)?;
    *state.config.lock().unwrap() = cleared;
    state.locked.store(false, Ordering::Relaxed);
    hide_lock_screen(&app);
    Ok(status_of(&app))
}

#[tauri::command]
pub fn lock_now<R: Runtime>(app: AppHandle<R>) -> Result<LockStatus, String> {
    features::require(&app, Feature::AppLock)?;
    let state = app.state::<LockState>();
    if !state.config.lock().unwrap().enabled {
        return Err("Set a PIN first in Settings › App Lock".into());
    }
    state.locked.store(true, Ordering::Relaxed);
    show_lock_screen(&app);
    Ok(status_of(&app))
}

#[tauri::command]
pub fn unlock_with_pin<R: Runtime>(app: AppHandle<R>, pin: String) -> Result<LockStatus, String> {
    let state = app.state::<LockState>();
    let ok = {
        let cfg = state.config.lock().unwrap();
        !cfg.enabled || verify_pin(pin.trim(), &cfg.salt_b64, &cfg.pin_hash_b64)
    };
    if !ok {
        let lang = i18n::current(&app);
        return Err(pick(lang, "Incorrect PIN.", "Mã PIN không đúng.").into());
    }
    state.locked.store(false, Ordering::Relaxed);
    state.last_activity.store(now_secs(), Ordering::Relaxed);
    hide_lock_screen(&app);
    Ok(status_of(&app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salted_pin_hash_verifies_and_rejects_wrong_pin() {
        let salt = [7u8; 16];
        let hash = hash_pin("2468", &salt);
        let salt_b64 = STANDARD.encode(salt);
        let hash_b64 = STANDARD.encode(hash);
        assert!(verify_pin("2468", &salt_b64, &hash_b64));
        assert!(!verify_pin("1234", &salt_b64, &hash_b64));
        assert!(!verify_pin("2468 ", &salt_b64, &hash_b64));
    }

    #[test]
    fn different_salts_produce_different_hashes() {
        let h1 = hash_pin("9999", &[1u8; 16]);
        let h2 = hash_pin("9999", &[2u8; 16]);
        assert_ne!(h1, h2);
    }
}
