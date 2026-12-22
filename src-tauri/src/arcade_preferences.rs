use crate::{LauncherState, Layout, Settings};
use mcsquad_launcher::settings::{GameSettings, Theme};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::Manager;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArcadePreferences {
    theme: Theme,
    show_intro: bool,
    game: GameSettings,
}

impl From<&Settings> for ArcadePreferences {
    fn from(settings: &Settings) -> Self {
        Self {
            theme: settings.launcher.theme,
            show_intro: settings.launcher.show_intro,
            game: settings.game,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArcadeChange {
    theme: Option<Theme>,
    show_intro: Option<bool>,
    width: Option<u32>,
    height: Option<u32>,
    fullscreen: Option<bool>,
    auto_connect: Option<bool>,
    launch_detached: Option<bool>,
}

fn settings_file(app: &tauri::AppHandle) -> Result<PathBuf, &'static str> {
    app.path()
        .app_local_data_dir()
        .map(|root| Layout::settings_file(&root))
        .map_err(|_| "No se encontró el directorio de datos del launcher.")
}

fn read(file: &Path) -> Result<Settings, &'static str> {
    Settings::read(file).map_err(|_| "No se pudieron cargar los ajustes del launcher.")
}

fn apply(file: &Path, change: ArcadeChange) -> Result<ArcadePreferences, &'static str> {
    let mut settings = read(file)?;
    if let Some(theme) = change.theme {
        settings.launcher.theme = theme;
    }
    if let Some(show_intro) = change.show_intro {
        settings.launcher.show_intro = show_intro;
    }
    settings.game.width = change.width.unwrap_or(settings.game.width);
    settings.game.height = change.height.unwrap_or(settings.game.height);
    settings.game.fullscreen = change.fullscreen.unwrap_or(settings.game.fullscreen);
    settings.game.auto_connect = change.auto_connect.unwrap_or(settings.game.auto_connect);
    settings.game.launch_detached = change
        .launch_detached
        .unwrap_or(settings.game.launch_detached);
    settings
        .write(file)
        .map_err(|_| "No se pudieron guardar los ajustes del launcher.")?;
    Ok((&settings).into())
}

#[tauri::command]
pub fn get_arcade_preferences(app: tauri::AppHandle) -> Result<ArcadePreferences, &'static str> {
    Ok((&read(&settings_file(&app)?)?).into())
}

#[tauri::command]
pub fn save_arcade_preferences(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    change: ArcadeChange,
) -> Result<ArcadePreferences, &'static str> {
    // Share selection's lock so an overlapping settings write cannot discard this patch.
    let _playing = state
        .playing
        .try_lock()
        .map_err(|_| "Espera a que termine la operación de Jugar.")?;
    apply(&settings_file(&app)?, change)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_arcade_patch_without_touching_other_settings() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let mut expected = Settings::default();
        expected.selected_server = Some("qa".into());
        expected.game.auto_connect = false;
        expected.write(&file).unwrap();
        for theme in ["creeper", "nether", "ender", "overworld"] {
            let change: ArcadeChange =
                serde_json::from_value(serde_json::json!({ "theme": theme })).unwrap();
            expected.launcher.theme = change.theme.unwrap();
            apply(&file, change).unwrap();
            assert_eq!(read(&file).unwrap(), expected);
        }
        let change = serde_json::from_str(r#"{"showIntro":false}"#).unwrap();
        apply(&file, change).unwrap();
        expected.launcher.show_intro = false;
        assert_eq!(read(&file).unwrap(), expected);
        let change = serde_json::from_str(r#"{"width":1440,"fullscreen":true}"#).unwrap();
        apply(&file, change).unwrap();
        expected.game.width = 1440;
        expected.game.fullscreen = true;
        assert_eq!(read(&file).unwrap(), expected);
        assert!(apply(&file, serde_json::from_str(r#"{"height":0}"#).unwrap()).is_err());
        assert_eq!(read(&file).unwrap(), expected);
        assert!(serde_json::from_str::<ArcadeChange>(r#"{"theme":"missing"}"#).is_err());
        assert!(serde_json::from_str::<ArcadeChange>(r#"{"path":"external"}"#).is_err());
        std::fs::write(&file, "invalid").unwrap();
        assert!(
            apply(
                &file,
                serde_json::from_str(r#"{"showIntro":true}"#).unwrap()
            )
            .is_err()
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "invalid");
    }
}
