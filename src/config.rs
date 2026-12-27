use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::logging;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub quiet: bool,
    pub sound: bool,
    pub volume: u8,
    pub always_on_top: bool,
    pub hide_on_fullscreen: bool,
    pub interactive: bool,
    pub onboarded: bool,
    pub check_updates_on_start: bool,
    pub notified_version: Option<String>,
    pub focus: bool,
    pub auto_focus: bool,
    pub last_x: Option<i32>,
    pub last_y: Option<i32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            quiet: false,
            sound: true,
            volume: 1,
            always_on_top: true,
            hide_on_fullscreen: false,
            interactive: true,
            onboarded: false,
            check_updates_on_start: true,
            notified_version: None,
            focus: false,
            auto_focus: false,
            last_x: None,
            last_y: None,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        Self::load_from(&config_path())
    }

    fn load_from(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => match toml::from_str::<Config>(&text) {
                Ok(mut config) => {
                    config.sanitize();
                    config
                }
                Err(err) => {
                    logging::error(&format!(
                        "failed to parse config {}: {err}; using defaults",
                        path.display()
                    ));
                    preserve_corrupt(path);
                    Config::default()
                }
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(err) => {
                logging::error(&format!(
                    "failed to read config {}: {err}; using defaults",
                    path.display()
                ));
                Config::default()
            }
        }
    }

    pub fn save(&self) {
        if let Err(err) = self.try_save(&config_path()) {
            logging::error(&format!("failed to save config: {err:#}"));
        }
    }

    fn try_save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("create config dir {}", parent.display()))?;
        }

        let text = toml::to_string(self).context("serialize config")?;
        let tmp = path.with_extension("toml.tmp");
        {
            let mut file =
                std::fs::File::create(&tmp).with_context(|| format!("create {}", tmp.display()))?;
            file.write_all(text.as_bytes())
                .with_context(|| format!("write {}", tmp.display()))?;
            file.sync_all()
                .with_context(|| format!("flush {}", tmp.display()))?;
        }
        std::fs::rename(&tmp, path)
            .with_context(|| format!("replace config {}", path.display()))?;
        Ok(())
    }

    fn sanitize(&mut self) {
        self.volume = self.volume.min(2);
    }
}

fn preserve_corrupt(path: &Path) {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let backup = path.with_extension(format!("toml.corrupt-{stamp}"));
    match std::fs::rename(path, &backup) {
        Ok(()) => logging::warn(&format!("preserved corrupt config as {}", backup.display())),
        Err(rename_err) => match std::fs::copy(path, &backup) {
            Ok(_) => match std::fs::remove_file(path) {
                Ok(()) => logging::warn(&format!(
                    "copied corrupt config to {} and removed the original",
                    backup.display()
                )),
                Err(remove_err) => logging::error(&format!(
                    "copied corrupt config to {} but could not remove {}: {remove_err}",
                    backup.display(),
                    path.display()
                )),
            },
            Err(copy_err) => logging::error(&format!(
                "failed to preserve corrupt config {}: rename: {rename_err}; copy: {copy_err}",
                path.display()
            )),
        },
    }
}

pub fn config_dir() -> PathBuf {
    ProjectDirs::from("", "", "desk-pet")
        .map(|dirs| dirs.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn config_path() -> PathBuf {
    let dir = config_dir();
    if dir.as_os_str().is_empty() {
        PathBuf::from("desk-pet.toml")
    } else {
        dir.join("config.toml")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(tag: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "desk-pet-config-{tag}-{}-{stamp}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample_config() -> Config {
        Config {
            quiet: true,
            sound: false,
            volume: 2,
            always_on_top: false,
            hide_on_fullscreen: false,
            interactive: false,
            onboarded: true,
            check_updates_on_start: false,
            notified_version: Some("0.1.9".into()),
            focus: true,
            auto_focus: true,
            last_x: Some(100),
            last_y: Some(200),
        }
    }

    #[test]
    fn config_roundtrip() {
        let config = sample_config();
        let text = toml::to_string(&config).unwrap();
        let parsed: Config = toml::from_str(&text).unwrap();
        assert!(parsed.quiet);
        assert!(!parsed.sound);
        assert_eq!(parsed.volume, 2);
        assert!(!parsed.always_on_top);
        assert!(!parsed.hide_on_fullscreen);
        assert!(!parsed.interactive);
        assert!(parsed.onboarded);
        assert!(!parsed.check_updates_on_start);
        assert_eq!(parsed.notified_version.as_deref(), Some("0.1.9"));
        assert!(parsed.focus);
        assert!(parsed.auto_focus);
        assert_eq!(parsed.last_x, Some(100));
        assert_eq!(parsed.last_y, Some(200));
    }

    #[test]
    fn upgrade_keeps_preferences_and_discards_retired_pet_options() {
        let old = r#"
            pet = "legacy"
            scale = 1.5
            base_dpi = 144
            volume = 2
            last_x = -640
            last_y = 1080
            sound = false
        "#;
        let config: Config = toml::from_str(old).unwrap();
        assert_eq!(config.last_x, Some(-640));
        assert_eq!(config.last_y, Some(1080));
        assert_eq!(config.volume, 2);
        assert!(!config.sound);
        assert!(config.check_updates_on_start);
        assert!(!config.focus && !config.auto_focus);
        let saved = toml::to_string(&config).unwrap();
        for key in ["pet", "scale", "base_dpi"] {
            assert!(!saved.contains(&format!("{key} =")));
        }
    }

    #[test]
    fn missing_fields_use_defaults() {
        let parsed: Config = toml::from_str("quiet = true\n").unwrap();
        assert!(parsed.quiet);
        assert!(parsed.sound);
        assert_eq!(parsed.volume, 1);
        assert!(parsed.always_on_top);
        assert!(!parsed.hide_on_fullscreen);
        assert!(parsed.interactive);
        assert!(!parsed.onboarded);
        assert!(parsed.check_updates_on_start);
        assert_eq!(parsed.notified_version, None);
        assert!(!parsed.focus);
        assert!(!parsed.auto_focus);
        assert_eq!(parsed.last_x, None);
    }

    #[test]
    fn old_behavior_switches_migrate_to_one_default_and_remember_disabling() {
        let dir = test_dir("interactive-migration");
        let path = dir.join("config.toml");
        let old = "mischief = false\nperch = false\nenv_aware = false\nkeyboard_interaction = false\nauto_focus = true\nsound = false\n";
        std::fs::write(&path, old).unwrap();

        let mut config = Config::load_from(&path);
        assert!(config.interactive);
        assert!(config.auto_focus);
        assert!(!config.sound);
        config.interactive = false;
        config.try_save(&path).unwrap();

        let saved = std::fs::read_to_string(&path).unwrap();
        for retired in ["mischief", "perch", "env_aware", "keyboard_interaction"] {
            assert!(!saved.contains(&format!("{retired} =")));
        }
        let reloaded = Config::load_from(&path);
        assert!(!reloaded.interactive);
        assert!(reloaded.auto_focus);
        assert!(!reloaded.sound);

        // A saved companion choice takes precedence when old keys coexist.
        let mixed: Config = toml::from_str(&format!("{old}interactive = false\n")).unwrap();
        assert!(!mixed.interactive);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn obsolete_settings_are_ignored() {
        let parsed: Config = toml::from_str(
            "quiet = true\nvolume = 2\nlast_x = -50\npet = \"legacy\"\n[affection]\npoints = 42\n[stats]\npokes = 9\nachievements = [\"x\"]\n",
        )
        .unwrap();
        assert!(parsed.quiet);
        assert_eq!(parsed.volume, 2);
        assert_eq!(parsed.last_x, Some(-50));
        assert!(!toml::to_string(&parsed).unwrap().contains("pet ="));
    }

    #[test]
    fn config_dir_and_path_are_consistent() {
        assert!(!config_dir().as_os_str().is_empty());
        assert!(config_path().ends_with("config.toml"));
    }

    #[test]
    fn save_replaces_atomically() {
        let dir = test_dir("atomic");
        let path = dir.join("config.toml");
        std::fs::write(&path, "quiet = false\n").unwrap();

        sample_config().try_save(&path).unwrap();

        let parsed = Config::load_from(&path);
        assert!(parsed.quiet);
        assert!(parsed.focus);
        assert!(!dir.join("config.toml.tmp").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_config_is_preserved() {
        let dir = test_dir("corrupt");
        let path = dir.join("config.toml");
        std::fs::write(&path, "quiet = definitely-not-a-bool\n").unwrap();

        let parsed = Config::load_from(&path);

        assert!(!parsed.quiet);
        assert!(!path.exists());
        let backup = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .find(|entry| entry.file_name().to_string_lossy().contains(".corrupt-"))
            .expect("corrupt config backup");
        assert_eq!(
            std::fs::read_to_string(backup.path()).unwrap(),
            "quiet = definitely-not-a-bool\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_ranges_are_sanitized() {
        let dir = test_dir("sanitize");
        let path = dir.join("config.toml");
        std::fs::write(&path, "volume = 9\nscale = 99\nbase_dpi = 0\nlast_x = 42\n").unwrap();

        let parsed = Config::load_from(&path);

        assert_eq!(parsed.volume, 2);
        let saved = toml::to_string(&parsed).unwrap();
        assert!(!saved.contains("scale ="));
        assert!(!saved.contains("base_dpi ="));
        assert_eq!(parsed.last_x, Some(42));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
