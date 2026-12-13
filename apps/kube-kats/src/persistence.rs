use crate::ai::AiConfig;
use crate::model::StudyProgress;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedAppData {
    pub progress: StudyProgress,
    pub ai: AiConfig,
    pub dark_mode: Option<bool>,
    pub dismissed_update_version: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::SavedAppData;
    use std::fs;
    use std::path::{Path, PathBuf};

    const DATA_DIR: &str = "kube-kats";
    /// Directory used before the app was renamed from "KCSA Field Manual".
    const LEGACY_DATA_DIR: &str = "kcsa-workbench";

    fn base_dir() -> Option<PathBuf> {
        dirs::config_dir().or_else(dirs::home_dir)
    }

    fn state_file(base: &Path, dir: &str) -> PathBuf {
        base.join(dir).join("state.json")
    }

    fn read(path: &Path) -> Option<SavedAppData> {
        let raw = fs::read_to_string(path).ok()?;
        serde_json::from_str::<SavedAppData>(&raw).ok()
    }

    /// Falls back to the pre-rename location so existing progress carries over;
    /// the next save writes it to the new directory.
    pub(super) fn load_from(base: &Path) -> SavedAppData {
        read(&state_file(base, DATA_DIR))
            .or_else(|| read(&state_file(base, LEGACY_DATA_DIR)))
            .unwrap_or_default()
    }

    pub(super) fn save_to(base: &Path, data: &SavedAppData) {
        let path = state_file(base, DATA_DIR);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(data) {
            let _ = fs::write(path, json);
        }
    }

    pub fn load() -> SavedAppData {
        let mut data = base_dir().map(|b| load_from(&b)).unwrap_or_default();

        if data.ai.api_key.trim().is_empty() {
            data.ai.hydrate_from_env();
        }
        data
    }

    pub fn save(data: &SavedAppData) {
        if let Some(base) = base_dir() {
            save_to(&base, data);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::SavedAppData;

    const STORAGE_KEY: &str = "kube_kats_state_v1";
    /// Key used before the app was renamed from "KCSA Field Manual".
    const LEGACY_STORAGE_KEY: &str = "kcsa_field_manual_state_v1";

    pub fn load() -> SavedAppData {
        let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
            return SavedAppData::default();
        };
        let read = |key: &str| {
            storage
                .get_item(key)
                .ok()
                .flatten()
                .and_then(|raw| serde_json::from_str::<SavedAppData>(&raw).ok())
        };
        // Fall back to the pre-rename key so existing progress carries over;
        // the next save writes it under the new key.
        read(STORAGE_KEY)
            .or_else(|| read(LEGACY_STORAGE_KEY))
            .unwrap_or_default()
    }

    pub fn save(data: &SavedAppData) {
        let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
            return;
        };
        if let Ok(json) = serde_json::to_string(data) {
            let _ = storage.set_item(STORAGE_KEY, &json);
        }
    }
}

pub fn load_saved_data() -> SavedAppData {
    platform::load()
}

pub fn save_app_data(data: &SavedAppData) {
    platform::save(data);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::fs;

    fn temp_base(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("kube-kats-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn progress_saved_before_the_rename_is_still_loaded() {
        let base = temp_base("legacy");
        let mut old = SavedAppData::default();
        old.progress.best_streak = 9;
        old.dark_mode = Some(true);
        fs::create_dir_all(base.join("kcsa-workbench")).unwrap();
        fs::write(
            base.join("kcsa-workbench").join("state.json"),
            serde_json::to_string(&old).unwrap(),
        )
        .unwrap();

        let loaded = platform::load_from(&base);
        assert_eq!(loaded.progress.best_streak, 9);
        assert_eq!(loaded.dark_mode, Some(true));

        // Once saved under the new name, the new file wins over the old one.
        let mut newer = loaded.clone();
        newer.progress.best_streak = 12;
        platform::save_to(&base, &newer);
        assert!(base.join("kube-kats").join("state.json").exists());
        assert_eq!(platform::load_from(&base).progress.best_streak, 12);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn state_carried_over_from_the_old_web_address_parses_without_ai_settings() {
        // The old-domain redirect forwards only progress and theme (never AI settings).
        let raw = r#"{"progress":{"stats":{},"total_answered":41,"total_correct":33,"current_streak":7,"best_streak":9,"exams_completed":1},"dark_mode":true}"#;
        let data: SavedAppData = serde_json::from_str(raw).unwrap();
        assert_eq!(data.progress.total_answered, 41);
        assert_eq!(data.dark_mode, Some(true));
        assert!(data.ai.custom_endpoint.is_empty());
    }
}
