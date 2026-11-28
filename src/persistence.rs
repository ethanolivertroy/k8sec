use crate::ai::AiConfig;
use crate::model::StudyProgress;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SavedAppData {
    pub progress: StudyProgress,
    pub ai: AiConfig,
    pub dark_mode: Option<bool>,
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::SavedAppData;
    use std::fs;
    use std::path::PathBuf;

    fn data_file_path() -> Option<PathBuf> {
        let base = dirs::config_dir().or_else(dirs::home_dir)?;
        Some(base.join("kcsa-workbench").join("state.json"))
    }

    pub fn load() -> SavedAppData {
        let mut data = data_file_path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<SavedAppData>(&raw).ok())
            .unwrap_or_default();

        if data.ai.api_key.trim().is_empty() {
            data.ai.hydrate_from_env();
        }
        data
    }

    pub fn save(data: &SavedAppData) {
        let Some(path) = data_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(data) {
            let _ = fs::write(path, json);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::SavedAppData;

    const STORAGE_KEY: &str = "kcsa_field_manual_state_v1";

    pub fn load() -> SavedAppData {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
            .and_then(|raw| serde_json::from_str::<SavedAppData>(&raw).ok())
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
