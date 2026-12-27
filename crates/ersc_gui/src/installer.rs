use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ModInstallStatus {
    pub has_seamless_dir: bool,
    pub has_ersc_dll: bool,
    pub has_settings_ini: bool,
    pub has_locale_dir: bool,
    pub has_crashpad: bool,
    pub has_game_exe: bool,
}

impl ModInstallStatus {
    pub fn check(game_folder: &Path) -> Self {
        let sc = game_folder.join("SeamlessCoop");
        Self {
            has_seamless_dir: sc.is_dir(),
            has_ersc_dll: sc.join("ersc.dll").is_file(),
            has_settings_ini: sc.join("ersc_settings.ini").is_file(),
            has_locale_dir: sc.join("locale").is_dir(),
            has_crashpad: sc
                .join("crashpad")
                .join("crashpad_handler.exe")
                .is_file(),
            has_game_exe: game_folder.join("eldenring.exe").is_file(),
        }
    }
}

/// Scans common Windows Steam library paths for `ELDEN RING\Game`.
pub fn detect_elden_ring_folders() -> Vec<PathBuf> {
    let mut found = Vec::new();
    let suffix = Path::new("steamapps")
        .join("common")
        .join("ELDEN RING")
        .join("Game");

    let mut roots = vec![
        PathBuf::from(r"C:\Program Files (x86)\Steam"),
        PathBuf::from(r"C:\Program Files\Steam"),
        PathBuf::from(r"C:\SteamLibrary"),
        PathBuf::from(r"D:\SteamLibrary"),
        PathBuf::from(r"E:\SteamLibrary"),
        PathBuf::from(r"F:\SteamLibrary"),
        PathBuf::from(r"D:\Games\ELDEN RING\Game"),
        PathBuf::from(r"C:\Games\ELDEN RING\Game"),
    ];

    // Also parse Steam's libraryfolders.vdf if available.
    for steam_root in [
        r"C:\Program Files (x86)\Steam",
        r"C:\Program Files\Steam",
    ] {
        let vdf = Path::new(steam_root)
            .join("steamapps")
            .join("libraryfolders.vdf");
        if let Ok(content) = fs::read_to_string(vdf) {
            for line in content.lines() {
                if let Some((_, rest)) = line.split_once("\"path\"") {
                    let cleaned = rest.trim().trim_matches('"').replace("\\\\", "\\");
                    if !cleaned.is_empty() {
                        roots.push(PathBuf::from(cleaned));
                    }
                }
            }
        }
    }

    for root in roots {
        let candidate = if root.join("eldenring.exe").is_file() {
            root
        } else {
            root.join(&suffix)
        };
        if candidate.join("eldenring.exe").is_file() && !found.contains(&candidate) {
            found.push(candidate);
        }
    }

    found
}

/// Copies `SeamlessCoop/` files from `source_folder` into `<game_folder>/SeamlessCoop/`.
pub fn install_seamless_coop(
    source_folder: &Path,
    game_folder: &Path,
    overwrite_settings: bool,
) -> Result<usize, String> {
    let src_sc = if source_folder.join("SeamlessCoop").is_dir() {
        source_folder.join("SeamlessCoop")
    } else if source_folder.join("ersc.dll").is_file() {
        source_folder.to_path_buf()
    } else {
        return Err(format!(
            "Could not find SeamlessCoop/ersc.dll inside {}",
            source_folder.display()
        ));
    };

    if !game_folder.is_dir() {
        return Err(format!(
            "Target game folder does not exist: {}",
            game_folder.display()
        ));
    }

    let dst_sc = game_folder.join("SeamlessCoop");
    copy_dir_recursive(&src_sc, &dst_sc, overwrite_settings)
}

fn copy_dir_recursive(src: &Path, dst: &Path, overwrite_settings: bool) -> Result<usize, String> {
    fs::create_dir_all(dst).map_err(|e| format!("Failed to create {}: {e}", dst.display()))?;
    let mut copied = 0usize;

    for entry in fs::read_dir(src).map_err(|e| format!("Failed to read {}: {e}", src.display()))? {
        let entry = entry.map_err(|e| format!("Directory read error: {e}"))?;
        let file_type = entry
            .file_type()
            .map_err(|e| format!("Failed to inspect {}: {e}", entry.path().display()))?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if file_type.is_dir() {
            copied += copy_dir_recursive(&src_path, &dst_path, overwrite_settings)?;
        } else {
            let is_settings = entry.file_name() == "ersc_settings.ini";
            if is_settings && dst_path.is_file() && !overwrite_settings {
                continue;
            }
            fs::copy(&src_path, &dst_path).map_err(|e| {
                format!(
                    "Failed to copy {} -> {}: {e}",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
            copied += 1;
        }
    }

    Ok(copied)
}
