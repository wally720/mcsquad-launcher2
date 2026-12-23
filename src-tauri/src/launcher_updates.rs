#[cfg(windows)]
use crate::{LauncherState, account_commands::AccountOperations, detached::reserve_game};
use serde::Serialize;
#[cfg(windows)]
use std::time::Duration;
#[cfg(windows)]
use tauri::{AppHandle, Manager, State};
#[cfg(windows)]
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub(crate) struct PendingUpdate(#[cfg(windows)] tokio::sync::Mutex<Option<Update>>);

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
    let candidate = app
        .updater_builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| "El canal de actualizaciones no está configurado correctamente.")?
        .check()
        .await
        .map_err(|_| "No se pudo consultar el canal de actualizaciones.")?;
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
    *pending = Some(candidate);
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
    let mut candidate = pending
        .take()
        .filter(|update| update.version == version)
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
