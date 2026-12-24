use crate::{distribution::Server, storage::write_atomically};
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
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub java_memory: BTreeMap<String, JavaMemory>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub java_executable: BTreeMap<String, PathBuf>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub java_g1: BTreeMap<String, JavaG1>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JavaG1 {
    pub pause_millis: u16,
    pub reserve_percent: u8,
}

impl JavaG1 {
    pub fn is_valid(self) -> bool {
        (1..=1000).contains(&self.pause_millis) && (1..=50).contains(&self.reserve_percent)
    }
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JavaMemory {
    pub initial_mib: u32,
    pub maximum_mib: u32,
}

impl JavaMemory {
    pub const BASE_MIN_MIB: u32 = 512;

    pub fn minimum_for(server: &Server) -> u32 {
        server
            .java_options
            .as_ref()
            .and_then(|options| options.ram.as_ref())
            .map_or(Self::BASE_MIN_MIB, |ram| {
                ram.minimum.max(Self::BASE_MIN_MIB)
            })
    }

    pub fn validate_for(self, server: &Server, host_limit_mib: u32) -> Result<(), &'static str> {
        let minimum = Self::minimum_for(server);
        if self.initial_mib < minimum || self.initial_mib > self.maximum_mib {
            return Err(
                "La memoria inicial no puede ser menor al mínimo del servidor ni superar la máxima.",
            );
        }
        if self.maximum_mib > host_limit_mib {
            return Err("La memoria máxima supera el límite de este equipo.");
        }
        Ok(())
    }
}

#[cfg(windows)]
fn physical_memory_mib() -> Option<u32> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut memory = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the initialized buffer has the required size and is exclusively borrowed.
    if unsafe { GlobalMemoryStatusEx(&mut memory) } == 0 {
        return None;
    }
    u32::try_from(memory.ullTotalPhys / (1024 * 1024)).ok()
}

#[cfg(not(windows))]
fn physical_memory_mib() -> Option<u32> {
    None
}

fn heap_limit(total_mib: u32) -> u32 {
    // Keep at least 1 GiB, or a quarter of physical RAM, outside the Java heap.
    total_mib.saturating_sub((total_mib / 4).max(1024))
}

pub fn java_memory_limit_mib() -> Option<u32> {
    physical_memory_mib().map(heap_limit)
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
    InvalidJavaMemory,
    InvalidJavaG1,
    RelativeDataDirectory,
}

impl Settings {
    pub fn launch_memory(&self, server: &Server) -> Result<Option<JavaMemory>, &'static str> {
        let Some(total) = physical_memory_mib() else {
            if self.java_memory.contains_key(&server.id) {
                return Err("No se pudo verificar el límite de memoria de este equipo.");
            }
            return Ok(None);
        };
        self.resolve_memory(server, total).map(Some)
    }

    pub(crate) fn resolve_memory(
        &self,
        server: &Server,
        total_mib: u32,
    ) -> Result<JavaMemory, &'static str> {
        let limit = heap_limit(total_mib);
        if let Some(&manual) = self.java_memory.get(&server.id) {
            manual.validate_for(server, limit)?;
            return Ok(manual);
        }
        let minimum = JavaMemory::minimum_for(server);
        if minimum > limit {
            return Err("El mínimo de memoria del servidor supera el límite de este equipo.");
        }
        let recommended = server
            .java_options
            .as_ref()
            .and_then(|options| options.ram.as_ref())
            .and_then(|ram| ram.recommended)
            .unwrap_or(match total_mib {
                8192.. => 4096,
                6144.. => 3072,
                _ => 2048,
            });
        let heap = recommended.clamp(minimum, limit);
        Ok(JavaMemory {
            initial_mib: heap,
            maximum_mib: heap,
        })
    }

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
        if self.java_memory.values().any(|memory| {
            memory.initial_mib < JavaMemory::BASE_MIN_MIB || memory.initial_mib > memory.maximum_mib
        }) {
            return Err(SettingsError::InvalidJavaMemory);
        }
        if self.java_g1.values().any(|profile| !profile.is_valid()) {
            return Err(SettingsError::InvalidJavaG1);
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
    fn resolves_heap_per_server_without_saving_automatic_values() {
        let mut server = crate::distribution::Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap()
        .servers
        .remove(0);
        let mut settings = Settings::default();
        let fixed = |mib| JavaMemory {
            initial_mib: mib,
            maximum_mib: mib,
        };
        assert_eq!(settings.resolve_memory(&server, 6144), Ok(fixed(4096)));
        assert_eq!(settings.resolve_memory(&server, 4096), Ok(fixed(3072)));
        assert!(settings.resolve_memory(&server, 2048).is_err());

        server.java_options.as_mut().unwrap().ram =
            Some(serde_json::from_str(r#"{"minimum":3072,"recommended":null}"#).unwrap());
        assert_eq!(settings.resolve_memory(&server, 5120), Ok(fixed(3072)));
        server.java_options = None;
        for (total, expected) in [(6143, 2048), (6144, 3072), (8191, 3072), (8192, 4096)] {
            assert_eq!(settings.resolve_memory(&server, total), Ok(fixed(expected)));
        }
        assert!(settings.java_memory.is_empty());
        let manual = JavaMemory {
            initial_mib: 1024,
            maximum_mib: 3072,
        };
        settings.java_memory.insert(server.id.clone(), manual);
        assert_eq!(settings.resolve_memory(&server, 8192), Ok(manual));
        assert!(settings.resolve_memory(&server, 3072).is_err());
        server.id = "other".into();
        assert_eq!(settings.resolve_memory(&server, 8192), Ok(fixed(4096)));
    }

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
