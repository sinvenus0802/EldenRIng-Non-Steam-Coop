use serde_json::{Map, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Editable representation of a Seamless Co-op locale JSON file (e.g. `english.json`).
#[derive(Debug, Clone, Default)]
pub struct LocaleData {
    pub path: Option<PathBuf>,
    pub entries: Vec<(String, String)>,
    pub dirty: bool,
}

impl LocaleData {
    /// Discover all `.json` files in `SeamlessCoop/locale`.
    pub fn list_files(mod_root: &Path) -> Vec<PathBuf> {
        let locale_dir = mod_root.join("SeamlessCoop").join("locale");
        let Ok(read_dir) = fs::read_dir(locale_dir) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = read_dir
            .filter_map(|e| e.ok().map(|entry| entry.path()))
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("json"))
                        .unwrap_or(false)
            })
            .collect();
        files.sort();
        files
    }

    /// Load a flat string-map JSON locale file while preserving entry order.
    pub fn load(path: &Path) -> io::Result<Self> {
        let raw = fs::read_to_string(path)?;
        let value: Value = serde_json::from_str(&raw)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let obj = value.as_object().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "Expected a JSON object.")
        })?;

        let entries = obj
            .iter()
            .map(|(k, v)| {
                let text = match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                (k.clone(), text)
            })
            .collect();

        Ok(Self {
            path: Some(path.to_path_buf()),
            entries,
            dirty: false,
        })
    }

    /// Save the edited key-value entries back to disk with pretty formatting.
    pub fn save(&mut self) -> io::Result<()> {
        let Some(path) = self.path.as_ref() else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "No locale file selected.",
            ));
        };
        let mut map = Map::with_capacity(self.entries.len());
        for (k, v) in &self.entries {
            map.insert(k.clone(), Value::String(v.clone()));
        }
        let serialized = serde_json::to_string_pretty(&Value::Object(map))
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, serialized)?;
        self.dirty = false;
        Ok(())
    }

    /// Return the display file name (e.g. `english.json`).
    pub fn file_name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("None")
            .to_string()
    }
}
