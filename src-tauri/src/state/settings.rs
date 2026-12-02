use std::path::PathBuf;
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

use super::atomic::write_atomic;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Light,
    Dark,
    Oled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Blue,
    Teal,
    Green,
    Orange,
    Rose,
    Violet,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BatchDefaults {
    pub connections_per_download: u8,
    pub concurrent_downloads: u8,
    pub speed_limit_bytes_per_sec: u64,
}

impl Default for BatchDefaults {
    fn default() -> Self {
        Self {
            connections_per_download: 4,
            concurrent_downloads: 3,
            speed_limit_bytes_per_sec: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: Theme,
    pub accent: Accent,
    pub download_dir: PathBuf,
    pub defaults: BatchDefaults,
    pub aria2_path: Option<PathBuf>,
    pub updates_enabled: bool,
    pub delete_partial_on_cancel: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self::default_for(fallback_download_dir())
    }
}

impl Settings {
    pub fn default_for(download_dir: PathBuf) -> Self {
        Self {
            theme: Theme::Light,
            accent: Accent::Blue,
            download_dir,
            defaults: BatchDefaults::default(),
            aria2_path: None,
            updates_enabled: true,
            delete_partial_on_cancel: true,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(1..=16).contains(&self.defaults.connections_per_download) {
            return Err("connections per download must be between 1 and 16".into());
        }
        if !(1..=10).contains(&self.defaults.concurrent_downloads) {
            return Err("concurrent downloads must be between 1 and 10".into());
        }
        let speed = self.defaults.speed_limit_bytes_per_sec;
        if speed != 0 && !(16 * 1024..=1024 * 1024 * 1024).contains(&speed) {
            return Err("speed limit must be 0 or between 16 KiB/s and 1 GiB/s".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct SettingsStore {
    path: PathBuf,
    fallback_download_dir: PathBuf,
}

impl SettingsStore {
    pub fn new(path: PathBuf, fallback_download_dir: PathBuf) -> Self {
        Self {
            path,
            fallback_download_dir,
        }
    }

    pub fn load(&self) -> Settings {
        let fallback = || Settings::default_for(self.fallback_download_dir.clone());

        match std::fs::read_to_string(&self.path) {
            Ok(text) => match serde_json::from_str::<Settings>(&text) {
                Ok(settings) => settings,
                Err(error) => {
                    tracing::warn!(
                        path = %self.path.display(),
                        %error,
                        "settings file is invalid; using defaults"
                    );
                    fallback()
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => fallback(),
            Err(error) => {
                tracing::warn!(
                    path = %self.path.display(),
                    %error,
                    "settings file could not be read; using defaults"
                );
                fallback()
            }
        }
    }

    pub fn save(&self, settings: &Settings) -> AppResult<()> {
        settings.validate().map_err(AppError::Invalid)?;
        let bytes = serde_json::to_vec_pretty(settings)?;
        write_atomic(&self.path, &bytes)
    }
}

pub struct SettingsState {
    store: SettingsStore,
    current: RwLock<Settings>,
}

impl SettingsState {
    pub fn new(store: SettingsStore) -> Self {
        let current = store.load();
        Self {
            store,
            current: RwLock::new(current),
        }
    }

    pub fn get(&self) -> Settings {
        self.current
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn update(&self, settings: Settings) -> AppResult<Settings> {
        self.store.save(&settings)?;
        *self
            .current
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = settings.clone();
        Ok(settings)
    }
}

pub fn fallback_download_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);

    match home {
        Some(home) => {
            let downloads = home.join("Downloads");
            if downloads.exists() {
                downloads
            } else {
                home
            }
        }
        None => PathBuf::from("."),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::*;

    fn store(dir: &std::path::Path) -> SettingsStore {
        SettingsStore::new(dir.join("settings.json"), dir.join("Downloads"))
    }

    #[test]
    fn defaults_match_the_spec() {
        let settings = Settings::default_for(PathBuf::from("/downloads"));

        assert_eq!(settings.theme, Theme::Light);
        assert_eq!(settings.accent, Accent::Blue);
        assert_eq!(settings.defaults.connections_per_download, 4);
        assert_eq!(settings.defaults.concurrent_downloads, 3);
        assert_eq!(settings.defaults.speed_limit_bytes_per_sec, 0);
        assert_eq!(settings.aria2_path, None);
        assert!(settings.updates_enabled);
        assert!(settings.delete_partial_on_cancel);
    }

    #[test]
    fn older_settings_enable_partial_cleanup() {
        let settings: Settings = serde_json::from_str("{}").unwrap();

        assert!(settings.delete_partial_on_cancel);
    }

    #[test]
    fn missing_file_returns_defaults() {
        let dir = tempdir().unwrap();
        let settings = store(dir.path()).load();

        assert_eq!(settings.download_dir, dir.path().join("Downloads"));
        assert_eq!(settings.defaults, BatchDefaults::default());
    }

    #[test]
    fn round_trips_settings() {
        let dir = tempdir().unwrap();
        let store = store(dir.path());
        let mut settings = Settings::default_for(dir.path().join("Downloads"));
        settings.theme = Theme::Oled;
        settings.accent = Accent::Rose;
        settings.aria2_path = Some(PathBuf::from("/usr/bin/aria2c"));
        settings.updates_enabled = false;
        settings.delete_partial_on_cancel = false;

        store.save(&settings).unwrap();

        assert_eq!(store.load(), settings);
    }

    #[test]
    fn corrupt_file_returns_defaults() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("settings.json"), "{nope").unwrap();

        let settings = store(dir.path()).load();

        assert_eq!(settings.download_dir, dir.path().join("Downloads"));
        assert_eq!(settings.theme, Theme::Light);
    }

    #[test]
    fn rejects_out_of_range_defaults() {
        let dir = tempdir().unwrap();
        let mut settings = Settings::default_for(dir.path().join("Downloads"));
        settings.defaults.connections_per_download = 17;

        assert!(settings.validate().is_err());
        assert!(store(dir.path()).save(&settings).is_err());
    }
}
