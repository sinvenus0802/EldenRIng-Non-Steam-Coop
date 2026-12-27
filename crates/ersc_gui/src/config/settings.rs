use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

/// Overhead display modes supported by Seamless Co-op.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverheadDisplay {
    Normal = 0,
    None = 1,
    Ping = 2,
    SoulLevel = 3,
    DeathCount = 4,
    SoulLevelAndPing = 5,
}

impl OverheadDisplay {
    pub const ALL: [OverheadDisplay; 6] = [
        Self::Normal,
        Self::None,
        Self::Ping,
        Self::SoulLevel,
        Self::DeathCount,
        Self::SoulLevelAndPing,
    ];

    pub fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::None,
            2 => Self::Ping,
            3 => Self::SoulLevel,
            4 => Self::DeathCount,
            5 => Self::SoulLevelAndPing,
            _ => Self::Normal,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "0 — Normal",
            Self::None => "1 — None",
            Self::Ping => "2 — Ping",
            Self::SoulLevel => "3 — Soul Level",
            Self::DeathCount => "4 — Death Count",
            Self::SoulLevelAndPing => "5 — Soul Level & Ping",
        }
    }
}

/// Strongly typed representation of `SeamlessCoop/ersc_settings.ini`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErscSettings {
    // [GAMEPLAY]
    pub allow_invaders: bool,
    pub death_debuffs: bool,
    pub allow_summons: bool,
    pub overhead_player_display: OverheadDisplay,
    pub skip_splash_screens: bool,
    pub append_steam_id_to_players: bool,
    pub always_spectate_on_death: bool,
    pub default_boot_master_volume: u8,

    // [SCALING]
    pub enemy_health_scaling: i32,
    pub enemy_damage_scaling: i32,
    pub enemy_posture_scaling: i32,
    pub boss_health_scaling: i32,
    pub boss_damage_scaling: i32,
    pub boss_posture_scaling: i32,

    // [PASSWORD]
    pub cooppassword: String,

    // [SAVE]
    pub save_file_extension: String,

    // [LANGUAGE]
    pub mod_language_override: String,
}

impl Default for ErscSettings {
    fn default() -> Self {
        Self {
            allow_invaders: true,
            death_debuffs: true,
            allow_summons: true,
            overhead_player_display: OverheadDisplay::Normal,
            skip_splash_screens: false,
            append_steam_id_to_players: false,
            always_spectate_on_death: false,
            default_boot_master_volume: 5,

            enemy_health_scaling: 35,
            enemy_damage_scaling: 0,
            enemy_posture_scaling: 15,
            boss_health_scaling: 100,
            boss_damage_scaling: 0,
            boss_posture_scaling: 20,

            cooppassword: "Sinvenus".to_string(),
            save_file_extension: "co2".to_string(),
            mod_language_override: String::new(),
        }
    }
}

impl ErscSettings {
    /// Load settings from `ersc_settings.ini`, falling back to defaults for missing keys.
    pub fn load(path: &Path) -> io::Result<Self> {
        let content = fs::read_to_string(path)?;
        Ok(Self::from_ini(&content))
    }

    /// Parse `ersc_settings.ini` text into `ErscSettings`.
    pub fn from_ini(content: &str) -> Self {
        let mut settings = Self::default();
        let mut section = String::new();

        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_uppercase();
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim().to_ascii_lowercase();
            let val = val.trim();

            match (section.as_str(), key.as_str()) {
                ("GAMEPLAY", "allow_invaders") => settings.allow_invaders = parse_bool(val, true),
                ("GAMEPLAY", "death_debuffs") => settings.death_debuffs = parse_bool(val, true),
                ("GAMEPLAY", "allow_summons") => settings.allow_summons = parse_bool(val, true),
                ("GAMEPLAY", "overhead_player_display") => {
                    settings.overhead_player_display =
                        OverheadDisplay::from_u8(val.parse().unwrap_or(0));
                }
                ("GAMEPLAY", "skip_splash_screens") => {
                    settings.skip_splash_screens = parse_bool(val, false);
                }
                ("GAMEPLAY", "append_steam_id_to_players") => {
                    settings.append_steam_id_to_players = parse_bool(val, false);
                }
                ("GAMEPLAY", "always_spectate_on_death") => {
                    settings.always_spectate_on_death = parse_bool(val, false);
                }
                ("GAMEPLAY", "default_boot_master_volume") => {
                    settings.default_boot_master_volume = val.parse().unwrap_or(5).clamp(0, 10);
                }
                ("SCALING", "enemy_health_scaling") => {
                    settings.enemy_health_scaling = val.parse().unwrap_or(35).max(0);
                }
                ("SCALING", "enemy_damage_scaling") => {
                    settings.enemy_damage_scaling = val.parse().unwrap_or(0).max(0);
                }
                ("SCALING", "enemy_posture_scaling") => {
                    settings.enemy_posture_scaling = val.parse().unwrap_or(15).max(0);
                }
                ("SCALING", "boss_health_scaling") => {
                    settings.boss_health_scaling = val.parse().unwrap_or(100).max(0);
                }
                ("SCALING", "boss_damage_scaling") => {
                    settings.boss_damage_scaling = val.parse().unwrap_or(0).max(0);
                }
                ("SCALING", "boss_posture_scaling") => {
                    settings.boss_posture_scaling = val.parse().unwrap_or(20).max(0);
                }
                ("PASSWORD", "cooppassword") => {
                    settings.cooppassword = val.to_string();
                }
                ("SAVE", "save_file_extension") => {
                    settings.save_file_extension = val.to_string();
                }
                ("LANGUAGE", "mod_language_override") => {
                    settings.mod_language_override = val.to_string();
                }
                _ => {}
            }
        }

        settings
    }

    /// Validate fields before writing to disk. Returns human-readable errors if invalid.
    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        let ext = self.save_file_extension.trim();

        if ext.is_empty() {
            errors.push("Save file extension cannot be empty (default is 'co2').".to_string());
        } else if ext.len() > 120 {
            errors.push("Save file extension must be 120 characters or fewer.".to_string());
        } else if !ext.chars().all(|c| c.is_ascii_alphanumeric()) {
            errors.push(
                "Save file extension must contain only ASCII alphanumeric characters.".to_string(),
            );
        }

        if self.default_boot_master_volume > 10 {
            errors.push("Default boot master volume must be between 0 and 10.".to_string());
        }

        errors
    }

    /// Save settings back to `path`, preserving existing comments and unknown keys when present.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let errors = self.validate();
        if !errors.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                errors.join(" "),
            ));
        }

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let output = if path.exists() {
            let existing = fs::read_to_string(path)?;
            self.patch_ini(&existing)
        } else {
            self.to_ini()
        };

        fs::write(path, output)
    }

    fn key_value_map(&self) -> HashMap<(&'static str, &'static str), String> {
        let mut map = HashMap::new();
        map.insert(("GAMEPLAY", "allow_invaders"), bool_str(self.allow_invaders));
        map.insert(("GAMEPLAY", "death_debuffs"), bool_str(self.death_debuffs));
        map.insert(("GAMEPLAY", "allow_summons"), bool_str(self.allow_summons));
        map.insert(
            ("GAMEPLAY", "overhead_player_display"),
            self.overhead_player_display.as_u8().to_string(),
        );
        map.insert(
            ("GAMEPLAY", "skip_splash_screens"),
            bool_str(self.skip_splash_screens),
        );
        map.insert(
            ("GAMEPLAY", "append_steam_id_to_players"),
            bool_str(self.append_steam_id_to_players),
        );
        map.insert(
            ("GAMEPLAY", "always_spectate_on_death"),
            bool_str(self.always_spectate_on_death),
        );
        map.insert(
            ("GAMEPLAY", "default_boot_master_volume"),
            self.default_boot_master_volume.to_string(),
        );
        map.insert(
            ("SCALING", "enemy_health_scaling"),
            self.enemy_health_scaling.to_string(),
        );
        map.insert(
            ("SCALING", "enemy_damage_scaling"),
            self.enemy_damage_scaling.to_string(),
        );
        map.insert(
            ("SCALING", "enemy_posture_scaling"),
            self.enemy_posture_scaling.to_string(),
        );
        map.insert(
            ("SCALING", "boss_health_scaling"),
            self.boss_health_scaling.to_string(),
        );
        map.insert(
            ("SCALING", "boss_damage_scaling"),
            self.boss_damage_scaling.to_string(),
        );
        map.insert(
            ("SCALING", "boss_posture_scaling"),
            self.boss_posture_scaling.to_string(),
        );
        map.insert(
            ("PASSWORD", "cooppassword"),
            self.cooppassword.trim().to_string(),
        );
        map.insert(
            ("SAVE", "save_file_extension"),
            self.save_file_extension.trim().to_string(),
        );
        map.insert(
            ("LANGUAGE", "mod_language_override"),
            self.mod_language_override.trim().to_string(),
        );
        map
    }

    /// Update values in-place inside an existing INI document, keeping comments and formatting.
    pub fn patch_ini(&self, existing: &str) -> String {
        let line_ending = if existing.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let values = self.key_value_map();
        let mut section = String::new();
        let mut updated_keys: std::collections::HashSet<(String, String)> =
            std::collections::HashSet::new();
        let mut lines: Vec<String> = Vec::new();

        for raw_line in existing.lines() {
            let trimmed = raw_line.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                section = trimmed[1..trimmed.len() - 1].trim().to_ascii_uppercase();
                lines.push(raw_line.to_string());
                continue;
            }
            if !trimmed.is_empty()
                && !trimmed.starts_with(';')
                && !trimmed.starts_with('#')
                && trimmed.contains('=')
            {
                if let Some((key, _)) = raw_line.split_once('=') {
                    let key_norm = key.trim().to_ascii_lowercase();
                    if let Some(new_val) = values.get(&(section.as_str(), key_norm.as_str())) {
                        updated_keys.insert((section.clone(), key_norm.clone()));
                        lines.push(format!("{key_norm} = {new_val}"));
                        continue;
                    }
                }
            }
            lines.push(raw_line.to_string());
        }

        // Append any missing known keys under their respective sections.
        let ordered_sections = ["GAMEPLAY", "SCALING", "PASSWORD", "SAVE", "LANGUAGE"];
        for target_sec in ordered_sections {
            let missing: Vec<_> = values
                .iter()
                .filter(|((sec, k), _)| {
                    *sec == target_sec
                        && !updated_keys.contains(&((*sec).to_string(), (*k).to_string()))
                })
                .collect();
            if missing.is_empty() {
                continue;
            }
            if !lines.last().map(|l| l.is_empty()).unwrap_or(true) {
                lines.push(String::new());
            }
            lines.push(format!("[{target_sec}]"));
            for ((_, k), v) in missing {
                lines.push(format!("{k} = {v}"));
            }
        }

        lines.join(line_ending)
    }

    /// Generate a fresh, documented `ersc_settings.ini`.
    pub fn to_ini(&self) -> String {
        format!(
            "[GAMEPLAY]\r\n\
\r\n\
; Invaders are other players that will join your world uninvited. 0=FALSE 1=TRUE\r\n\
allow_invaders = {}\r\n\
\r\n\
; Debuffs (Rot Essence) acquired on death until resting at a Site of Grace. 0=FALSE 1=TRUE\r\n\
death_debuffs = {}\r\n\
\r\n\
; Spirit summons can aid you in multiplayer. 0=FALSE 1=TRUE\r\n\
allow_summons = {}\r\n\
\r\n\
; 0 = Normal | 1 = None | 2 = Ping | 3 = Soul level | 4 = Death count | 5 = Soul level AND ping\r\n\
overhead_player_display = {}\r\n\
\r\n\
; Whether to skip the intro logos when booting the game. 0=FALSE 1=TRUE\r\n\
skip_splash_screens = {}\r\n\
\r\n\
; Append player's Steam ID to overhead display. 0=FALSE 1=TRUE\r\n\
append_steam_id_to_players = {}\r\n\
\r\n\
; Always spectate other players on death until wipeout or bonfire rest. 0=FALSE 1=TRUE\r\n\
always_spectate_on_death = {}\r\n\
\r\n\
; Game volume before initial save load. 0=MUTE 10=MAX\r\n\
default_boot_master_volume = {}\r\n\
\r\n\
[SCALING]\r\n\
\r\n\
enemy_health_scaling = {}\r\n\
enemy_damage_scaling = {}\r\n\
enemy_posture_scaling = {}\r\n\
boss_health_scaling = {}\r\n\
boss_damage_scaling = {}\r\n\
boss_posture_scaling = {}\r\n\
\r\n\
[PASSWORD]\r\n\
\r\n\
cooppassword = {}\r\n\
\r\n\
[SAVE]\r\n\
\r\n\
save_file_extension = {}\r\n\
\r\n\
[LANGUAGE]\r\n\
\r\n\
mod_language_override = {}\r\n",
            bool_str(self.allow_invaders),
            bool_str(self.death_debuffs),
            bool_str(self.allow_summons),
            self.overhead_player_display.as_u8(),
            bool_str(self.skip_splash_screens),
            bool_str(self.append_steam_id_to_players),
            bool_str(self.always_spectate_on_death),
            self.default_boot_master_volume,
            self.enemy_health_scaling,
            self.enemy_damage_scaling,
            self.enemy_posture_scaling,
            self.boss_health_scaling,
            self.boss_damage_scaling,
            self.boss_posture_scaling,
            self.cooppassword.trim(),
            self.save_file_extension.trim(),
            self.mod_language_override.trim(),
        )
    }
}

fn parse_bool(value: &str, default: bool) -> bool {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" => true,
        "0" | "false" | "no" => false,
        _ => default,
    }
}

fn bool_str(v: bool) -> String {
    if v { "1" } else { "0" }.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_generated_ini() {
        let mut s = ErscSettings::default();
        s.allow_invaders = false;
        s.overhead_player_display = OverheadDisplay::SoulLevelAndPing;
        s.boss_health_scaling = 150;
        s.cooppassword = "tarnished".to_string();
        s.save_file_extension = "co2test".to_string();
        s.mod_language_override = "english".to_string();

        let ini = s.to_ini();
        let parsed = ErscSettings::from_ini(&ini);
        assert_eq!(s, parsed);
    }

    #[test]
    fn patch_preserves_comments() {
        let raw = "[GAMEPLAY]\n; Custom user note\nallow_invaders = 1\n[SAVE]\nsave_file_extension = co2\n";
        let mut s = ErscSettings::from_ini(raw);
        s.allow_invaders = false;
        s.save_file_extension = "coop".to_string();

        let patched = s.patch_ini(raw);
        assert!(patched.contains("; Custom user note"));
        assert!(patched.contains("allow_invaders = 0"));
        assert!(patched.contains("save_file_extension = coop"));
    }

    #[test]
    fn validate_save_extension() {
        let mut s = ErscSettings::default();
        assert!(s.validate().is_empty());

        s.save_file_extension = "bad-ext!".to_string();
        assert!(!s.validate().is_empty());

        s.save_file_extension = "".to_string();
        assert!(!s.validate().is_empty());
    }
}
