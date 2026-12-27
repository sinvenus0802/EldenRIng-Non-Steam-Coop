use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct SaveFileEntry {
    pub path: PathBuf,
    pub name: String,
    pub size_bytes: u64,
}

/// Returns `%APPDATA%\EldenRing` if present on this machine.
pub fn elden_ring_saves_root() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    let path = PathBuf::from(appdata).join("EldenRing");
    if path.is_dir() {
        Some(path)
    } else {
        None
    }
}

/// Lists Elden Ring save files (`.co2`, `.sl2`, or the configured custom extension).
pub fn list_save_files(custom_ext: &str) -> Vec<SaveFileEntry> {
    let Some(root) = elden_ring_saves_root() else {
        return Vec::new();
    };
    let custom_lower = custom_ext.trim().trim_start_matches('.').to_ascii_lowercase();
    let mut results = Vec::new();

    if let Ok(profile_dirs) = fs::read_dir(&root) {
        for dir in profile_dirs.flatten() {
            let p = dir.path();
            if !p.is_dir() || p.file_name().map(|n| n == "backups").unwrap_or(false) {
                continue;
            }
            if let Ok(files) = fs::read_dir(&p) {
                for file in files.flatten() {
                    let fp = file.path();
                    if !fp.is_file() {
                        continue;
                    }
                    let ext = fp
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    if ext == "sl2" || ext == "co2" || (!custom_lower.is_empty() && ext == custom_lower)
                    {
                        if let Ok(meta) = fs::metadata(&fp) {
                            results.push(SaveFileEntry {
                                name: fp
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("unknown")
                                    .to_string(),
                                path: fp,
                                size_bytes: meta.len(),
                            });
                        }
                    }
                }
            }
        }
    }

    results.sort_by(|a, b| a.path.cmp(&b.path));
    results
}

/// Copies all detected save files into `%APPDATA%\EldenRing\backups\backup_<unix_ts>\`.
pub fn backup_save_files(saves: &[SaveFileEntry]) -> Result<(PathBuf, usize), String> {
    if saves.is_empty() {
        return Err("No save files found to back up.".to_string());
    }
    let root = elden_ring_saves_root()
        .ok_or_else(|| "Could not find %APPDATA%\\EldenRing directory.".to_string())?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup_dir = root.join("backups").join(format!("backup_{ts}"));
    fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("Failed to create backup dir {}: {e}", backup_dir.display()))?;

    let mut copied = 0usize;
    for save in saves {
        let profile_name = save
            .path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("profile");
        let target_dir = backup_dir.join(profile_name);
        fs::create_dir_all(&target_dir)
            .map_err(|e| format!("Failed to create {}: {e}", target_dir.display()))?;
        let target = target_dir.join(&save.name);
        fs::copy(&save.path, &target).map_err(|e| {
            format!(
                "Failed to copy {} -> {}: {e}",
                save.path.display(),
                target.display()
            )
        })?;
        copied += 1;
    }

    Ok((backup_dir, copied))
}

/// Opens a folder in Windows Explorer.
pub fn open_folder(path: &Path) -> Result<(), String> {
    std::process::Command::new("explorer")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open Explorer: {e}"))
}
