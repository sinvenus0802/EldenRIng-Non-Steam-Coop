use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

/// Lightweight persisted GUI preferences stored in `%APPDATA%\ersc-gui\config.json`.
#[derive(Debug, Clone, Default)]
pub struct AppPrefs {
    pub mod_dir: Option<PathBuf>,
    pub game_dir: Option<PathBuf>,
    pub app_id: Option<String>,
    pub pipe_name: Option<String>,
}

impl AppPrefs {
    pub fn file_path() -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(appdata).join("ersc-gui").join("config.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::file_path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(val) = serde_json::from_str::<Value>(&raw) else {
            return Self::default();
        };

        Self {
            mod_dir: val.get("mod_dir").and_then(|v| v.as_str()).map(PathBuf::from),
            game_dir: val.get("game_dir").and_then(|v| v.as_str()).map(PathBuf::from),
            app_id: val.get("app_id").and_then(|v| v.as_str()).map(String::from),
            pipe_name: val.get("pipe_name").and_then(|v| v.as_str()).map(String::from),
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let doc = json!({
            "mod_dir": self.mod_dir.as_ref().map(|p| p.to_string_lossy().into_owned()),
            "game_dir": self.game_dir.as_ref().map(|p| p.to_string_lossy().into_owned()),
            "app_id": self.app_id,
            "pipe_name": self.pipe_name,
        });
        if let Ok(text) = serde_json::to_string_pretty(&doc) {
            let _ = fs::write(path, text);
        }
    }
}
