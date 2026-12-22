use crate::storage::write_atomically;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct Settings {
    pub game: GameSettings,
    pub launcher: LauncherSettings,
    pub selected_server: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub optional_mods: BTreeMap<String, BTreeMap<String, bool>>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct GameSettings {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub auto_connect: bool,
    pub launch_detached: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            fullscreen: false,
            auto_connect: true,
            launch_detached: true,
        }
    }
}

#[derive(Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct LauncherSettings {
    pub allow_prerelease: bool,
    pub data_directory: Option<PathBuf>,
    pub theme: Theme,
    pub show_intro: bool,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            allow_prerelease: false,
            data_directory: None,
            theme: Theme::Overworld,
            show_intro: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Overworld,
    Creeper,
    Nether,
    Ender,
}

#[derive(Debug)]
pub enum SettingsError {
    Io(io::Error),
    Parse(toml::de::Error),
    Serialize(toml::ser::Error),
    InvalidResolution,
    RelativeDataDirectory,
}

impl Settings {
    pub fn read(file: &Path) -> Result<Self, SettingsError> {
        let settings = match fs::read_to_string(file) {
            Ok(contents) => toml::from_str::<Self>(&contents).map_err(SettingsError::Parse)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(SettingsError::Io(error)),
        };
        settings.validate()?;
        Ok(settings)
    }

    pub fn write(&self, file: &Path) -> Result<(), SettingsError> {
        self.validate()?;
        let contents = toml::to_string_pretty(self).map_err(SettingsError::Serialize)?;
        write_atomically(file, contents.as_bytes()).map_err(SettingsError::Io)
    }

    pub(crate) fn validate(&self) -> Result<(), SettingsError> {
        if self.game.width == 0 || self.game.height == 0 {
            return Err(SettingsError::InvalidResolution);
        }
        if self
            .launcher
            .data_directory
            .as_ref()
            .is_some_and(|path| !path.is_absolute())
        {
            return Err(SettingsError::RelativeDataDirectory);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_settings_use_original_defaults_and_partial_settings_are_readable() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let defaults = Settings::read(&file).unwrap();
        assert_eq!((defaults.game.width, defaults.game.height), (1280, 720));
        assert!(defaults.game.auto_connect && defaults.launcher.show_intro);
        fs::write(&file, "[launcher]\nshow_intro = false\n").unwrap();
        let partial = Settings::read(&file).unwrap();
        assert!(!partial.launcher.show_intro);
        assert_eq!(partial.game, defaults.game);
    }

    #[test]
    fn settings_round_trip_and_invalid_changes_preserve_previous_values() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let mut settings = Settings::default();
        settings.launcher.theme = Theme::Nether;
        settings.selected_server = Some("test-server".into());
        settings.write(&file).unwrap();
        assert_eq!(Settings::read(&file).unwrap(), settings);
        settings.game.height = 0;
        assert!(matches!(
            settings.write(&file),
            Err(SettingsError::InvalidResolution)
        ));
        assert_eq!(Settings::read(&file).unwrap().game.height, 720);
    }
}
