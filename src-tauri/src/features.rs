//! Single feature-flag gate for aMess Free and Pro tiers.
//!
//! Every Pro feature check in Rust and JS goes through this module so tier
//! gating is never scattered across the codebase.

use std::collections::BTreeMap;

use tauri::{AppHandle, Runtime};

use crate::{
    i18n::{self, pick},
    license::{self, Tier},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    // Free tier
    WindowTools,
    DndSchedule,
    // Pro tier
    MultiAccount,
    AppLock,
    PrivacyBlur,
    Snippets,
    Reminders,
    AdvancedThemes,
    CommandPalette,
    ScreenCapture,
}

impl Feature {
    pub const ALL: &'static [Feature] = &[
        Feature::WindowTools,
        Feature::DndSchedule,
        Feature::MultiAccount,
        Feature::AppLock,
        Feature::PrivacyBlur,
        Feature::Snippets,
        Feature::Reminders,
        Feature::AdvancedThemes,
        Feature::CommandPalette,
        Feature::ScreenCapture,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Feature::WindowTools => "window_tools",
            Feature::DndSchedule => "dnd_schedule",
            Feature::MultiAccount => "multi_account",
            Feature::AppLock => "app_lock",
            Feature::PrivacyBlur => "privacy_blur",
            Feature::Snippets => "snippets",
            Feature::Reminders => "reminders",
            Feature::AdvancedThemes => "advanced_themes",
            Feature::CommandPalette => "command_palette",
            Feature::ScreenCapture => "screen_capture",
        }
    }

    pub fn from_id(id: &str) -> Option<Feature> {
        Self::ALL.iter().copied().find(|f| f.id() == id)
    }

    pub fn required_tier(self) -> Tier {
        match self {
            Feature::WindowTools | Feature::DndSchedule => Tier::Free,
            Feature::MultiAccount
            | Feature::AppLock
            | Feature::PrivacyBlur
            | Feature::Snippets
            | Feature::Reminders
            | Feature::AdvancedThemes
            | Feature::CommandPalette
            | Feature::ScreenCapture => Tier::Pro,
        }
    }

    pub fn is_allowed_in(self, tier: Tier) -> bool {
        match self.required_tier() {
            Tier::Free => true,
            Tier::Pro => tier == Tier::Pro,
        }
    }
}

/// Single authoritative check for whether `feature` is enabled for the running app.
pub fn is_enabled<R: Runtime>(app: &AppHandle<R>, feature: Feature) -> bool {
    feature.is_allowed_in(license::current_tier(app))
}

/// Guard used at the entry of every Pro Tauri command.
pub fn require<R: Runtime>(app: &AppHandle<R>, feature: Feature) -> Result<(), String> {
    if is_enabled(app, feature) {
        return Ok(());
    }
    let lang = i18n::current(app);
    Err(pick(
        lang,
        "This feature requires aMess Pro. Activate a license in Settings › Plan.",
        "Tính năng này yêu cầu aMess Pro. Hãy kích hoạt khóa giấy phép trong Cài đặt › Gói dịch vụ.",
    )
    .to_string())
}

pub fn feature_map_for_tier(tier: Tier) -> BTreeMap<String, bool> {
    Feature::ALL
        .iter()
        .map(|&f| (f.id().to_string(), f.is_allowed_in(tier)))
        .collect()
}

pub fn feature_map<R: Runtime>(app: &AppHandle<R>) -> BTreeMap<String, bool> {
    feature_map_for_tier(license::current_tier(app))
}

/// Single JS/IPC entry point to query whether a feature flag is enabled.
#[tauri::command]
pub fn check_feature<R: Runtime>(app: AppHandle<R>, feature: String) -> bool {
    Feature::from_id(&feature).is_some_and(|f| is_enabled(&app, f))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_tier_allows_free_and_blocks_pro() {
        let map = feature_map_for_tier(Tier::Free);
        assert_eq!(map.get("window_tools"), Some(&true));
        assert_eq!(map.get("dnd_schedule"), Some(&true));
        assert_eq!(map.get("multi_account"), Some(&false));
        assert_eq!(map.get("app_lock"), Some(&false));
        assert_eq!(map.get("privacy_blur"), Some(&false));
        assert_eq!(map.get("snippets"), Some(&false));
        assert_eq!(map.get("reminders"), Some(&false));
        assert_eq!(map.get("advanced_themes"), Some(&false));
        assert_eq!(map.get("command_palette"), Some(&false));
        assert_eq!(map.get("screen_capture"), Some(&false));
    }

    #[test]
    fn pro_tier_allows_all_features() {
        let map = feature_map_for_tier(Tier::Pro);
        assert!(map.values().all(|&enabled| enabled));
    }
}
