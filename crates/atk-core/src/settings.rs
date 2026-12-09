use atk_protocol::MouseSkin;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub skin: MouseSkin,
    #[serde(default = "default_wallpaper")]
    pub wallpaper_id: String,
    #[serde(default)]
    pub custom_wallpaper_path: Option<String>,
    pub minimize_to_tray: bool,
    pub auto_poll_battery: bool,
}

fn default_wallpaper() -> String {
    "leviatan_3".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            skin: MouseSkin::White,
            wallpaper_id: default_wallpaper(),
            custom_wallpaper_path: None,
            minimize_to_tray: true,
            auto_poll_battery: true,
        }
    }
}

impl AppSettings {
    pub fn config_path() -> PathBuf {
        let base = std::env::var("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());
        base.join("ATK-HUB-Reborn").join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(bytes) = std::fs::read(&path) {
            if let Ok(parsed) = serde_json::from_slice::<Self>(&bytes) {
                return parsed;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}
