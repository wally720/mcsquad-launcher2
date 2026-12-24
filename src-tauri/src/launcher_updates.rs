#[cfg(windows)]
use crate::{LauncherState, account_commands::AccountOperations, detached::reserve_game};
#[cfg(windows)]
use mcsquad_launcher::{layout::Layout, settings::Settings};
use serde::Serialize;
#[cfg(windows)]
use std::time::Duration;
#[cfg(windows)]
use tauri::{AppHandle, Manager, State};
#[cfg(windows)]
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub(crate) struct PendingUpdate(#[cfg(windows)] tokio::sync::Mutex<Option<(Update, bool)>>);

#[cfg(windows)]
fn allows_prereleases(app: &AppHandle) -> Result<bool, &'static str> {
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el perfil del launcher.")?;
    let settings = Settings::read(&Layout::settings_file(&root))
        .map_err(|_| "No se pudieron leer las preferencias de actualización.")?;
    Ok(settings.launcher.allow_prerelease || !app.package_info().version.pre.is_empty())
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub(crate) enum UpdateStatus {
    Disabled,
    #[cfg(windows)]
    Current,
    #[cfg(windows)]
    Available {
        version: String,
        notes: String,
    },
}

#[cfg(windows)]
#[tauri::command]
pub(crate) async fn check_launcher_update(
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
) -> Result<UpdateStatus, &'static str> {
    if !app.config().plugins.0.contains_key("updater") {
        return Ok(UpdateStatus::Disabled);
    }
    let mut pending = pending.0.lock().await;
    *pending = None;
    let allow = allows_prereleases(&app)?;
    let mut candidate = app
        .updater_builder()
        .timeout(Duration::from_secs(20))
        .version_comparator(move |current, release| {
            (allow || release.version.pre.is_empty())
                && release.version.cmp_precedence(&current).is_gt()
        })
        .build()
        .map_err(|_| "El canal de actualizaciones no está configurado correctamente.")?
        .check()
        .await
        .map_err(|_| "No se pudo consultar el canal de actualizaciones.")?;
    // An optional second manifest must never displace a newer stable release.
    if allow
        && let Some(endpoint) = app
            .config()
            .plugins
            .0
            .get("mcsquadUpdates")
            .and_then(|config| config.get("prereleaseEndpoint"))
    {
        let invalid = "El canal de versiones preliminares no está configurado correctamente.";
        let url = endpoint
            .as_str()
            .ok_or(invalid)?
            .parse()
            .map_err(|_| invalid)?;
        let mut minimum = app.package_info().version.clone();
        if let Some(stable) = &candidate {
            minimum = stable.version.parse().map_err(|_| invalid)?;
        }
        let preview = app
            .updater_builder()
            .endpoints(vec![url])
            .map_err(|_| invalid)?
            .timeout(Duration::from_secs(20))
            .version_comparator(move |_, release| release.version.cmp_precedence(&minimum).is_gt())
            .build()
            .map_err(|_| invalid)?
            .check()
            .await;
        match preview {
            Ok(Some(update)) => candidate = Some(update),
            Err(_) if candidate.is_none() => {
                return Err("No se pudo consultar el canal de versiones preliminares.");
            }
            _ => {}
        }
    }
    let Some(candidate) = candidate else {
        return Ok(UpdateStatus::Current);
    };
    let status = UpdateStatus::Available {
        version: candidate.version.clone(),
        notes: candidate
            .body
            .as_deref()
            .unwrap_or("")
            .chars()
            .take(4000)
            .collect(),
    };
    *pending = Some((candidate, allow));
    Ok(status)
}

#[cfg(windows)]
#[tauri::command]
pub(crate) async fn install_launcher_update(
    app: AppHandle,
    state: State<'_, LauncherState>,
    accounts: State<'_, AccountOperations>,
    pending: State<'_, PendingUpdate>,
    version: String,
) -> Result<(), &'static str> {
    let _playing = state
        .playing
        .try_lock()
        .map_err(|_| "Cierra Minecraft antes de actualizar el launcher.")?;
    let _account_operation = accounts.reserve()?;
    let app_data = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el perfil del launcher.")?;
    let _game =
        reserve_game(&app_data).map_err(|_| "Cierra Minecraft antes de actualizar el launcher.")?;
    let mut pending = pending.0.lock().await;
    let allow = allows_prereleases(&app)?;
    let (mut candidate, _) = pending
        .take()
        .filter(|(update, checked_allow)| update.version == version && *checked_allow == allow)
        .ok_or("Vuelve a buscar actualizaciones antes de instalar.")?;
    candidate.timeout = Some(Duration::from_secs(300));
    candidate
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|_| "No se pudo verificar o instalar la actualización.")
}

#[cfg(not(windows))]
#[tauri::command]
pub(crate) fn check_launcher_update() -> UpdateStatus {
    UpdateStatus::Disabled
}

#[cfg(not(windows))]
#[tauri::command]
pub(crate) fn install_launcher_update() -> Result<(), &'static str> {
    Err("La actualización no está habilitada en esta compilación.")
}
