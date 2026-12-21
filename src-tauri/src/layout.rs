use crate::distribution::{ArtifactRoot, LocationError, Module, checked_component};
use crate::settings::{Settings, SettingsError};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Layout {
    app_data: PathBuf,
    game_data: PathBuf,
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

    pub fn catalog_directory(&self) -> PathBuf {
        self.app_data.join("catalog")
    }

    pub fn instance_directory(&self, server: &str) -> Result<PathBuf, LocationError> {
        Ok(self
            .game_data
            .join("instances")
            .join(checked_component(server)?))
    }

    pub fn artifact_file(&self, server: &str, module: &Module) -> Result<PathBuf, LocationError> {
        let artifact = module.artifact_location()?;
        let base = match artifact.root {
            ArtifactRoot::Common => self.game_data.join("common"),
            ArtifactRoot::Instance => self.instance_directory(server)?,
        };
        Ok(base.join(artifact.relative_path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distribution::Distribution;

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
}
