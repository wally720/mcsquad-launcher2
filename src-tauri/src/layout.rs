use crate::distribution::{ArtifactRoot, LocationError, Module, checked_component};
use crate::settings::{Settings, SettingsError};
use std::path::{Path, PathBuf};
use std::{fs, io};

#[derive(Debug)]
pub struct Layout {
    app_data: PathBuf,
    game_data: PathBuf,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InstanceContent {
    Mods,
    Shaderpacks,
}

impl Layout {
    pub fn new(app_data: PathBuf, settings: &Settings) -> Result<Self, SettingsError> {
        settings.validate()?;
        let game_data = settings
            .launcher
            .data_directory
            .clone()
            .unwrap_or_else(|| app_data.join("game"));
        Ok(Self {
            app_data,
            game_data,
        })
    }

    pub fn settings_file(app_data: &Path) -> PathBuf {
        app_data.join("settings.toml")
    }

    /// Accept only an empty local directory or a game root initialized by this picker.
    #[cfg(windows)]
    pub fn prepare_game_directory(path: &Path) -> io::Result<()> {
        use std::path::{Component, Prefix};
        use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;

        let invalid = || io::Error::from(io::ErrorKind::InvalidInput);
        let Some(Component::Prefix(prefix)) = path.components().next() else {
            return Err(invalid());
        };
        let Prefix::Disk(letter) = prefix.kind() else {
            return Err(invalid());
        };
        if !path.is_absolute() || path.file_name().is_none() || path.to_str().is_none() {
            return Err(invalid());
        }
        let drive = [letter as u16, b':' as u16, b'\\' as u16, 0];
        // SAFETY: drive is a NUL-terminated UTF-16 drive root.
        let drive_type = unsafe { GetDriveTypeW(drive.as_ptr()) };
        const DRIVE_FIXED: u32 = 3;
        if drive_type != DRIVE_FIXED {
            return Err(invalid());
        }
        for directory in path.ancestors() {
            let metadata = fs::symlink_metadata(directory)?;
            if !metadata.is_dir() || is_link(&metadata) {
                return Err(invalid());
            }
        }
        let marker = path.join(".mcsquad-game");
        if fs::read_dir(path)?.next().transpose()?.is_none() {
            fs::File::create_new(marker)?;
        } else {
            let metadata = fs::symlink_metadata(marker)?;
            if !metadata.is_file() || is_link(&metadata) || metadata.len() != 0 {
                return Err(invalid());
            }
            tempfile::tempfile_in(path)?;
        }
        Ok(())
    }

    pub fn catalog_directory(&self) -> PathBuf {
        self.app_data.join("catalog")
    }

    pub fn runtime_directory(&self) -> PathBuf {
        self.app_data.join("runtimes")
    }

    pub fn instance_directory(&self, server: &str) -> Result<PathBuf, LocationError> {
        Ok(self
            .game_data
            .join("instances")
            .join(checked_component(server)?))
    }

    pub fn create_instance_content_dir(
        &self,
        server: &str,
        content: InstanceContent,
    ) -> io::Result<PathBuf> {
        let directory = self.instance_content_dir(server, content)?;
        fs::create_dir_all(&directory)?;
        self.check_game_directories(&directory)?;
        Ok(directory)
    }

    pub(crate) fn instance_content_dir(
        &self,
        server: &str,
        content: InstanceContent,
    ) -> io::Result<PathBuf> {
        let instance = self.instance_directory(server).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid instance identifier")
        })?;
        let directory = instance.join(match content {
            InstanceContent::Mods => "mods",
            InstanceContent::Shaderpacks => "shaderpacks",
        });
        self.check_game_directories(&directory)?;
        Ok(directory)
    }

    pub fn artifact_file(&self, server: &str, module: &Module) -> Result<PathBuf, LocationError> {
        let artifact = module.artifact_location()?;
        let base = match artifact.root {
            ArtifactRoot::Common => self.game_data.join("common"),
            ArtifactRoot::Instance => self.instance_directory(server)?,
        };
        Ok(base.join(artifact.relative_path))
    }
    /// Resolve a remote artifact under the chosen game root without traversing existing links.
    pub(crate) fn artifact_file_for_write(
        &self,
        server: &str,
        module: &Module,
    ) -> io::Result<PathBuf> {
        let file = self.artifact_file(server, module).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid catalog artifact path")
        })?;
        self.checked_destination(file)
    }

    pub(crate) fn instance_file_for_write(
        &self,
        server: &str,
        relative: &str,
    ) -> io::Result<PathBuf> {
        let instance = self.instance_directory(server).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid instance identifier")
        })?;
        let relative = relative
            .split('/')
            .map(checked_component)
            .collect::<Result<PathBuf, _>>()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid instance filename"))?;
        self.checked_destination(instance.join(relative))
    }

    pub(crate) fn common_file_for_write(&self, relative: &str) -> io::Result<PathBuf> {
        let relative = relative
            .split('/')
            .map(checked_component)
            .collect::<Result<PathBuf, _>>()
            .map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "invalid common artifact path")
            })?;
        self.checked_destination(self.game_data.join("common").join(relative))
    }

    fn checked_destination(&self, file: PathBuf) -> io::Result<PathBuf> {
        let parent = file.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "artifact is outside the game directory",
            )
        })?;
        self.check_game_directories(parent)?;
        match fs::symlink_metadata(&file) {
            Ok(metadata) if metadata.is_file() && !is_link(&metadata) => {}
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "artifact destination is not a regular file",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        Ok(file)
    }

    fn check_game_directories(&self, directory: &Path) -> io::Result<()> {
        let relative = directory.strip_prefix(&self.game_data).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "artifact is outside the game directory",
            )
        })?;
        let mut components = relative.components();
        let mut ancestor = self.game_data.clone();
        loop {
            match fs::symlink_metadata(&ancestor) {
                Ok(metadata) if metadata.is_dir() && !is_link(&metadata) => {}
                Ok(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "artifact parent is not a regular directory",
                    ));
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            let Some(part) = components.next() else { break };
            ancestor.push(part.as_os_str());
        }
        Ok(())
    }
}

#[cfg(windows)]
pub(crate) fn is_link(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
pub(crate) fn is_link(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distribution::Distribution;

    #[test]
    fn content_directories_are_isolated_and_do_not_replace_files() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path().to_path_buf(), &Settings::default()).unwrap();
        let mods = layout
            .create_instance_content_dir("one", InstanceContent::Mods)
            .unwrap();
        let shaders = layout
            .create_instance_content_dir("two", InstanceContent::Shaderpacks)
            .unwrap();
        assert_eq!(mods, tmp.path().join("game/instances/one/mods"));
        assert_eq!(shaders, tmp.path().join("game/instances/two/shaderpacks"));
        assert!(mods.is_dir() && shaders.is_dir());
        let file = mods.with_file_name("shaderpacks");
        fs::write(&file, b"keep").unwrap();
        assert!(
            layout
                .create_instance_content_dir("one", InstanceContent::Shaderpacks)
                .is_err()
        );
        assert!(
            layout
                .create_instance_content_dir("../outside", InstanceContent::Mods)
                .is_err()
        );
        assert_eq!(fs::read(file).unwrap(), b"keep");
    }

    #[test]
    fn common_and_instance_paths_follow_the_selected_game_directory() {
        let folder = tempfile::tempdir().unwrap();
        let app_data = folder.path().join("application");
        let game_data = folder.path().join("games");
        let mut settings = Settings::default();
        settings.launcher.data_directory = Some(game_data.clone());
        let layout = Layout::new(app_data.clone(), &settings).unwrap();
        let catalog = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let server = catalog.main_server().unwrap();
        let module = &server.modules[0];
        assert_eq!(
            Layout::settings_file(&app_data),
            app_data.join("settings.toml")
        );
        assert_eq!(layout.catalog_directory(), app_data.join("catalog"));
        assert!(
            layout
                .artifact_file(&server.id, module)
                .unwrap()
                .starts_with(game_data.join("common/libraries"))
        );
        let file = server
            .modules
            .iter()
            .find(|module| module.artifact.path.is_some())
            .unwrap();
        assert!(
            layout
                .artifact_file(&server.id, file)
                .unwrap()
                .starts_with(game_data.join("instances").join(&server.id))
        );
        assert_eq!(
            layout.instance_directory("../outside"),
            Err(LocationError::UnsafePath)
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_existing_link_before_inspecting_child_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path().join("app"), &Settings::default()).unwrap();
        fs::create_dir_all(tmp.path().join("app/game")).unwrap();
        fs::create_dir(tmp.path().join("unused")).unwrap();
        std::os::unix::fs::symlink(
            tmp.path().join("unused"),
            tmp.path().join("app/game/common"),
        )
        .unwrap();
        let error = layout
            .common_file_for_write("versions/qa/qa.json")
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(fs::read_dir(tmp.path().join("unused")).unwrap().count(), 0);
    }
}
