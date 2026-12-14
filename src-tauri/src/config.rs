use std::fs;
use std::path::{Path, PathBuf};

use crate::types::FullAppConfig;

const CONFIG_FILENAME: &str = "config.json";

pub fn resolve_config_path(app_config_dir: &Path) -> PathBuf {
    app_config_dir.join(CONFIG_FILENAME)
}

pub fn load_config(app_config_dir: &Path) -> FullAppConfig {
    let path = resolve_config_path(app_config_dir);

    if path.exists() {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(mut parsed) = serde_json::from_str::<FullAppConfig>(&raw) {
                parsed.desktop.sanitize();
                return parsed;
            }
        }
    }

    FullAppConfig::default()
}

pub fn save_config(app_config_dir: &Path, config: &FullAppConfig) {
    let path = resolve_config_path(app_config_dir);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(config) {
        let _ = fs::write(path, json);
    }
}
