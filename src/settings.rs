use crate::i18n::Lang;
use crate::theme::ThemePreset;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Persistent user settings matching the defaults documented in MECHANICS.md.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub language: Lang,
    pub theme: ThemePreset,
    pub validate_write_on_success: bool,
    pub auto_unmount: bool,
    pub auto_blockmapping: bool,
    pub decompress_first: bool,
    pub desktop_notifications: bool,
    pub trim_ext_partitions: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: Lang::Es,
            theme: ThemePreset::FerriDark,
            validate_write_on_success: true,
            auto_unmount: true,
            auto_blockmapping: true,
            decompress_first: true,
            desktop_notifications: true,
            trim_ext_partitions: false,
        }
    }
}

impl AppSettings {
    fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("dev", "ferritools", "FerriFlash")
            .map(|dirs| dirs.config_dir().join("settings.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}
