use crate::{distribution::Server, storage::write_atomically};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

static SETTINGS_LOCK: Mutex<()> = Mutex::new(());

struct SettingsLock {
    _file: fs::File,
    _guard: MutexGuard<'static, ()>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SettingsRecovery {
    Ok,
    Restored,
    Damaged,
}

fn related_path(file: &Path, suffix: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn lock_settings(file: &Path) -> Result<SettingsLock, SettingsError> {
    let guard = SETTINGS_LOCK
        .lock()
        .map_err(|_| SettingsError::Io(io::Error::other("settings lock is poisoned")))?;
    if let Some(parent) = file.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(SettingsError::Io)?;
    }
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(related_path(file, ".lock"))
        .map_err(SettingsError::Io)?;
    lock.lock().map_err(SettingsError::Io)?;
    Ok(SettingsLock {
        _file: lock,
        _guard: guard,
    })
}

fn read_bytes(file: &Path) -> Result<Option<Vec<u8>>, SettingsError> {
    match fs::read(file) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(SettingsError::Io(error)),
    }
}

fn parse_settings(bytes: &[u8]) -> Result<Settings, SettingsError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(SettingsError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "empty settings file",
        )));
    }
    let contents = std::str::from_utf8(bytes)
        .map_err(|error| SettingsError::Io(io::Error::new(io::ErrorKind::InvalidData, error)))?;
    let settings = toml::from_str::<Settings>(contents).map_err(SettingsError::Parse)?;
    settings.validate()?;
    Ok(settings)
}

fn read_settings(file: &Path, current: Option<&[u8]>) -> Result<Settings, SettingsError> {
    match current {
        Some(bytes) => parse_settings(bytes),
        None if related_path(file, ".bak")
            .try_exists()
            .map_err(SettingsError::Io)? =>
        {
            Err(SettingsError::Io(io::Error::new(
                io::ErrorKind::NotFound,
                "settings are missing but a backup exists",
            )))
        }
        None => Ok(Settings::default()),
    }
}

fn preserve(file: &Path, bytes: &[u8]) -> Result<(), SettingsError> {
    let (mut temporary, _) = crate::storage::stage_file(file).map_err(SettingsError::Io)?;
    temporary.write_all(bytes).map_err(SettingsError::Io)?;
    temporary.as_file().sync_all().map_err(SettingsError::Io)?;
    for index in 0u64.. {
        let destination = related_path(file, &format!(".damaged.{index}"));
        match temporary.persist_noclobber(destination) {
            Ok(_) => return Ok(()),
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {
                temporary = error.file;
            }
            Err(error) => return Err(SettingsError::Io(error.error)),
        }
    }
    unreachable!()
}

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
        let _lock = lock_settings(file)?;
        read_settings(file, read_bytes(file)?.as_deref())
    }

    pub fn write(&self, file: &Path) -> Result<(), SettingsError> {
        let _lock = lock_settings(file)?;
        let previous = read_bytes(file)?;
        read_settings(file, previous.as_deref())?;
        self.write_locked(file, previous.as_deref())
    }

    /// Keep the read and write under one lock so patches from other processes are not lost.
    pub fn update<T>(
        file: &Path,
        save_error: &'static str,
        change: impl FnOnce(&mut Self) -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        let _lock = lock_settings(file).map_err(|_| save_error)?;
        let previous =
            read_bytes(file).map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
        let mut settings = read_settings(file, previous.as_deref())
            .map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
        let result = change(&mut settings)?;
        settings
            .write_locked(file, previous.as_deref())
            .map_err(|_| save_error)?;
        Ok(result)
    }

    fn write_locked(&self, file: &Path, previous: Option<&[u8]>) -> Result<(), SettingsError> {
        self.validate()?;
        let contents = toml::to_string_pretty(self).map_err(SettingsError::Serialize)?;
        write_atomically(
            &related_path(file, ".bak"),
            previous.unwrap_or(contents.as_bytes()),
        )
        .map_err(SettingsError::Io)?;
        write_atomically(file, contents.as_bytes()).map_err(SettingsError::Io)
    }

    pub fn check_recovery(file: &Path) -> Result<SettingsRecovery, SettingsError> {
        let _lock = lock_settings(file)?;
        let current = read_bytes(file)?;
        let backup_path = related_path(file, ".bak");
        if let Some(bytes) = current
            .as_ref()
            .filter(|bytes| parse_settings(bytes).is_ok())
        {
            match read_bytes(&backup_path)? {
                Some(backup) if parse_settings(&backup).is_ok() => {}
                invalid => {
                    if let Some(backup) = invalid {
                        preserve(&backup_path, &backup)?;
                    }
                    write_atomically(&backup_path, bytes).map_err(SettingsError::Io)?;
                }
            }
            return Ok(SettingsRecovery::Ok);
        }
        let backup = read_bytes(&backup_path)?;
        if current.is_none() && backup.is_none() {
            return Ok(SettingsRecovery::Ok);
        }
        if let Some(backup) = backup.filter(|bytes| parse_settings(bytes).is_ok()) {
            if let Some(bytes) = current {
                preserve(file, &bytes)?;
            }
            write_atomically(file, &backup).map_err(SettingsError::Io)?;
            return Ok(SettingsRecovery::Restored);
        }
        Ok(SettingsRecovery::Damaged)
    }

    pub fn reset_damaged(file: &Path) -> Result<(), SettingsError> {
        let _lock = lock_settings(file)?;
        let current = read_bytes(file)?;
        let backup_path = related_path(file, ".bak");
        let backup = read_bytes(&backup_path)?;
        if current
            .as_ref()
            .is_some_and(|bytes| parse_settings(bytes).is_ok())
            || backup
                .as_ref()
                .is_some_and(|bytes| parse_settings(bytes).is_ok())
            || (current.is_none() && backup.is_none())
        {
            return Err(SettingsError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "settings do not require a reset",
            )));
        }
        if let Some(bytes) = current {
            preserve(file, &bytes)?;
        }
        if let Some(bytes) = backup {
            preserve(&backup_path, &bytes)?;
        }
        let defaults =
            toml::to_string_pretty(&Self::default()).map_err(SettingsError::Serialize)?;
        write_atomically(&backup_path, defaults.as_bytes()).map_err(SettingsError::Io)?;
        write_atomically(file, defaults.as_bytes()).map_err(SettingsError::Io)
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
    fn protects_existing_settings_before_a_truncated_write() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let original = b"[launcher]\nshow_intro = false\n";
        fs::write(&file, original).unwrap();
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Ok
        );
        fs::write(&file, b"").unwrap();
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Restored
        );
        assert_eq!(fs::read(&file).unwrap(), original);
        assert!(
            fs::read(related_path(&file, ".damaged.0"))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn recovery_restores_last_valid_backup_and_preserves_invalid_bytes() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let mut settings = Settings::default();
        settings.launcher.show_intro = false;
        settings.write(&file).unwrap();
        settings.launcher.show_intro = true;
        settings.write(&file).unwrap();
        let damaged = b"\xff[broken";
        fs::write(&file, damaged).unwrap();
        assert!(settings.write(&file).is_err());
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Restored
        );
        assert!(!Settings::read(&file).unwrap().launcher.show_intro);
        assert_eq!(
            fs::read(related_path(&file, ".damaged.0")).unwrap(),
            damaged
        );
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Ok
        );
        fs::write(&file, b"second damage").unwrap();
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Restored
        );
        assert_eq!(
            fs::read(related_path(&file, ".damaged.1")).unwrap(),
            b"second damage"
        );
    }

    #[test]
    fn damaged_settings_need_explicit_reset_and_preserve_both_files() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let backup = related_path(&file, ".bak");
        fs::write(&file, b"[game]\nwidth = 0").unwrap();
        fs::write(&backup, b"bad backup").unwrap();
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Damaged
        );
        assert!(Settings::read(&file).is_err());
        assert!(Settings::default().write(&file).is_err());
        Settings::reset_damaged(&file).unwrap();
        assert_eq!(
            fs::read(related_path(&file, ".damaged.0")).unwrap(),
            b"[game]\nwidth = 0"
        );
        assert_eq!(
            fs::read(related_path(&backup, ".damaged.0")).unwrap(),
            b"bad backup"
        );
        assert_eq!(Settings::read(&file).unwrap(), Settings::default());
        assert!(Settings::reset_damaged(&file).is_err());
    }

    #[test]
    fn recovery_distinguishes_missing_files_and_io_errors() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Ok
        );
        Settings::default().write(&file).unwrap();
        fs::remove_file(&file).unwrap();
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Restored
        );
        fs::remove_file(&file).unwrap();
        fs::create_dir(&file).unwrap();
        assert!(Settings::check_recovery(&file).is_err());
    }

    #[test]
    fn invalid_settings_without_a_backup_are_not_replaced_until_reset() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let original = b"[broken";
        fs::write(&file, original).unwrap();
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Damaged
        );
        assert_eq!(fs::read(&file).unwrap(), original);
        assert!(!related_path(&file, ".bak").exists());
        Settings::reset_damaged(&file).unwrap();
        assert_eq!(
            fs::read(related_path(&file, ".damaged.0")).unwrap(),
            original
        );
        assert_eq!(Settings::read(&file).unwrap(), Settings::default());
    }

    #[test]
    fn recovery_and_writes_are_serialized() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        Settings::default().write(&file).unwrap();
        std::thread::scope(|scope| {
            for _ in 0..8 {
                let file = &file;
                scope.spawn(move || {
                    for _ in 0..20 {
                        Settings::default().write(file).unwrap();
                        assert_eq!(
                            Settings::check_recovery(file).unwrap(),
                            SettingsRecovery::Ok
                        );
                    }
                });
            }
        });
        assert_eq!(Settings::read(&file).unwrap(), Settings::default());
    }

    #[test]
    fn concurrent_processes_keep_every_edit_and_the_previous_backup() {
        const PROFILE: &str = "MCSQUAD_TEST_SETTINGS_FILE";
        fn increment(file: &Path) {
            for _ in 0..20 {
                Settings::update(file, "write failed", |settings| {
                    settings.game.width += 1;
                    Ok(())
                })
                .unwrap();
            }
        }

        if let Some(file) = std::env::var_os(PROFILE) {
            increment(Path::new(&file));
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "settings::tests::concurrent_processes_keep_every_edit_and_the_previous_backup",
            ])
            .env(PROFILE, &file)
            .spawn()
            .unwrap();
        increment(&file);
        assert!(child.wait().unwrap().success());
        assert_eq!(Settings::read(&file).unwrap().game.width, 1320);
        assert_eq!(
            Settings::read(&related_path(&file, ".bak"))
                .unwrap()
                .game
                .width,
            1319
        );
    }

    #[test]
    fn a_valid_current_file_repairs_an_invalid_backup_without_discarding_it() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let backup = related_path(&file, ".bak");
        let original = b"[launcher]\nshow_intro = false\n";
        fs::write(&file, original).unwrap();
        fs::write(&backup, b"bad backup").unwrap();
        assert_eq!(
            Settings::check_recovery(&file).unwrap(),
            SettingsRecovery::Ok
        );
        assert_eq!(fs::read(&backup).unwrap(), original);
        assert_eq!(
            fs::read(related_path(&backup, ".damaged.0")).unwrap(),
            b"bad backup"
        );
    }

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
