//! Offline Ed25519 license verification for aMess Pro.
//!
//! Keys are strings of the form:
//!   `AMESS-PRO-<base64url(payload_json)>.<base64url(ed25519_sig)>`
//!
//! Because aMess is open-source (MIT), this is intentionally a "soft" client-side
//! license check with zero network calls and zero telemetry.

use std::{fs, path::PathBuf, sync::Mutex};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

use crate::{
    features,
    i18n::{self, pick, Lang},
    settings,
};

const KEY_PREFIX: &str = "AMESS-PRO-";

/// Embedded 32-byte Ed25519 public key (URL-safe base64, no padding).
/// Replace this with your own public key generated via:
///   `cargo run --manifest-path src-tauri/Cargo.toml --bin amess-keygen -- genkey`
pub const PRO_PUBLIC_KEY_B64: &str = "Ga0pSwSPxKj6eFMaluIHw-S1IMIHbLgPKMNL4VckF4k";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Free,
    Pro,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LicensePayload {
    pub tier: Tier,
    pub email: String,
    pub issued_at: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredLicense {
    key: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanStatus {
    pub tier: Tier,
    pub licensed_to: Option<String>,
    pub features: std::collections::BTreeMap<String, bool>,
}

pub struct LicenseState(Mutex<Option<LicensePayload>>);

pub fn init<R: Runtime>(app: &AppHandle<R>) {
    let loaded = license_path(app)
        .and_then(|path| fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<StoredLicense>(&bytes).ok())
        .and_then(|stored| verify_key_with_pubkey(&stored.key, PRO_PUBLIC_KEY_B64).ok());
    app.manage(LicenseState(Mutex::new(loaded)));
}

pub fn current_tier<R: Runtime>(app: &AppHandle<R>) -> Tier {
    app.try_state::<LicenseState>()
        .and_then(|state| state.0.lock().ok().and_then(|guard| guard.as_ref().map(|p| p.tier)))
        .unwrap_or(Tier::Free)
}

pub fn current_payload<R: Runtime>(app: &AppHandle<R>) -> Option<LicensePayload> {
    app.try_state::<LicenseState>()
        .and_then(|state| state.0.lock().ok().and_then(|guard| guard.clone()))
}

pub fn status<R: Runtime>(app: &AppHandle<R>) -> PlanStatus {
    let payload = current_payload(app);
    let tier = payload.as_ref().map_or(Tier::Free, |p| p.tier);
    PlanStatus {
        tier,
        licensed_to: payload.map(|p| p.email),
        features: features::feature_map_for_tier(tier),
    }
}

pub fn verify_key_with_pubkey(raw_key: &str, pubkey_b64: &str) -> Result<LicensePayload, String> {
    let trimmed = raw_key.trim();
    let body = trimmed
        .strip_prefix(KEY_PREFIX)
        .ok_or_else(|| "Invalid key prefix (expected AMESS-PRO-...)".to_string())?;
    let (payload_b64, sig_b64) = body
        .split_once('.')
        .ok_or_else(|| "Invalid key format".to_string())?;

    let pub_bytes = URL_SAFE_NO_PAD
        .decode(pubkey_b64.trim())
        .map_err(|_| "Invalid embedded public key".to_string())?;
    let pub_arr: [u8; 32] = pub_bytes
        .try_into()
        .map_err(|_| "Invalid embedded public key length".to_string())?;
    let verifying_key =
        VerifyingKey::from_bytes(&pub_arr).map_err(|_| "Invalid embedded Ed25519 key".to_string())?;

    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| "Invalid license payload encoding".to_string())?;
    let sig_bytes = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| "Invalid license signature encoding".to_string())?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "Invalid signature length".to_string())?;
    let signature = Signature::from_bytes(&sig_arr);

    verifying_key
        .verify(&payload_bytes, &signature)
        .map_err(|_| "Invalid license signature".to_string())?;

    let payload: LicensePayload = serde_json::from_slice(&payload_bytes)
        .map_err(|_| "Malformed license payload".to_string())?;
    if payload.tier != Tier::Pro {
        return Err("License key is not a Pro tier key".to_string());
    }
    Ok(payload)
}

#[tauri::command]
pub fn get_plan_status<R: Runtime>(app: AppHandle<R>) -> PlanStatus {
    status(&app)
}

#[tauri::command]
pub fn activate_license<R: Runtime>(app: AppHandle<R>, key: String) -> Result<PlanStatus, String> {
    let lang = i18n::current(&app);
    let payload = verify_key_with_pubkey(&key, PRO_PUBLIC_KEY_B64).map_err(|_| {
        pick(
            lang,
            "That license key is not valid. Check for typos and try again.",
            "Khóa giấy phép không hợp lệ. Vui lòng kiểm tra lại và thử lại.",
        )
        .to_string()
    })?;

    let path = license_path(&app).ok_or_else(|| {
        pick(lang, "no config directory", "Không tìm thấy thư mục cài đặt").to_string()
    })?;
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let stored = StoredLicense {
        key: key.trim().to_string(),
    };
    let bytes = serde_json::to_vec_pretty(&stored).map_err(|e| e.to_string())?;
    fs::write(&path, bytes).map_err(|e| match lang {
        Lang::En => format!("Could not save license: {e}"),
        Lang::Vi => format!("Không lưu được giấy phép: {e}"),
    })?;

    *app.state::<LicenseState>().0.lock().unwrap() = Some(payload);
    settings::broadcast_page_settings(&app);
    Ok(status(&app))
}

#[tauri::command]
pub fn deactivate_license<R: Runtime>(app: AppHandle<R>) -> Result<PlanStatus, String> {
    if let Some(path) = license_path(&app) {
        let _ = fs::remove_file(path);
    }
    *app.state::<LicenseState>().0.lock().unwrap() = None;
    settings::broadcast_page_settings(&app);
    Ok(status(&app))
}

fn license_path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("license.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn make_keypair() -> (SigningKey, String) {
        let secret = [42u8; 32];
        let signing = SigningKey::from_bytes(&secret);
        let pub_b64 = URL_SAFE_NO_PAD.encode(signing.verifying_key().to_bytes());
        (signing, pub_b64)
    }

    fn sign_payload(signing: &SigningKey, payload: &LicensePayload) -> String {
        let bytes = serde_json::to_vec(payload).unwrap();
        let sig = signing.sign(&bytes);
        format!(
            "{KEY_PREFIX}{}.{}",
            URL_SAFE_NO_PAD.encode(&bytes),
            URL_SAFE_NO_PAD.encode(sig.to_bytes())
        )
    }

    #[test]
    fn valid_pro_key_verifies() {
        let (signing, pub_b64) = make_keypair();
        let payload = LicensePayload {
            tier: Tier::Pro,
            email: "an@example.com".into(),
            issued_at: 1764280000,
        };
        let key = sign_payload(&signing, &payload);
        let verified = verify_key_with_pubkey(&key, &pub_b64).unwrap();
        assert_eq!(verified, payload);
    }

    #[test]
    fn tampered_payload_fails() {
        let (signing, pub_b64) = make_keypair();
        let payload = LicensePayload {
            tier: Tier::Pro,
            email: "an@example.com".into(),
            issued_at: 1764280000,
        };
        let key = sign_payload(&signing, &payload);
        let (_, sig_part) = key.strip_prefix(KEY_PREFIX).unwrap().split_once('.').unwrap();
        let forged = serde_json::to_vec(&LicensePayload {
            tier: Tier::Pro,
            email: "hacker@example.com".into(),
            issued_at: 1764280000,
        })
        .unwrap();
        let bad_key = format!("{KEY_PREFIX}{}.{sig_part}", URL_SAFE_NO_PAD.encode(&forged));
        assert!(verify_key_with_pubkey(&bad_key, &pub_b64).is_err());
    }

    #[test]
    fn wrong_tier_rejected() {
        let (signing, pub_b64) = make_keypair();
        let payload = LicensePayload {
            tier: Tier::Free,
            email: "an@example.com".into(),
            issued_at: 1764280000,
        };
        let key = sign_payload(&signing, &payload);
        assert!(verify_key_with_pubkey(&key, &pub_b64).is_err());
    }
}
