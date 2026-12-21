#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account_commands;

use mcsquad_launcher::distribution::{
    cache::CatalogCache,
    remote::{LoadError, LoadedCatalog, PRODUCTION_URL, load_catalog},
};
use mcsquad_launcher::layout::Layout;
use mcsquad_launcher::settings::Settings;
use serde::Serialize;
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;

struct LauncherState {
    preview_error: bool,
    http: reqwest::Client,
    catalog: Arc<Mutex<Option<LoadedCatalog>>>,
    playing: Arc<Mutex<()>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum StartupStatus {
    Ready,
    DistributionUnavailable,
}

#[tauri::command]
async fn initialize_launcher(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
) -> Result<StartupStatus, &'static str> {
    if state.preview_error {
        return Ok(StartupStatus::DistributionUnavailable);
    }
    let app_data = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    let settings = Settings::read(&Layout::settings_file(&app_data))
        .map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
    let layout =
        Layout::new(app_data, &settings).map_err(|_| "Los ajustes del launcher no son válidos.")?;
    let cache = CatalogCache::new(layout.catalog_directory());
    let mut catalog = state.catalog.lock().await;
    let result = match catalog.as_mut() {
        Some(current) => current.refresh(&state.http, PRODUCTION_URL, cache).await,
        None => load_catalog(&state.http, PRODUCTION_URL, cache)
            .await
            .map(|loaded| *catalog = Some(loaded)),
    };
    match result {
        Ok(()) => {
            #[cfg(debug_assertions)]
            if let Some(loaded) = catalog.as_ref() {
                eprintln!("Startup catalog: {:?}", loaded.source);
            }
            Ok(StartupStatus::Ready)
        }
        Err(LoadError::Unavailable { .. }) => Ok(StartupStatus::DistributionUnavailable),
        Err(LoadError::CacheWrite(_)) => Err("No se pudo guardar el índice de distribución."),
        Err(LoadError::Worker(_)) => Err("No se pudo cargar el índice de distribución."),
    }
}

#[tauri::command]
async fn launch_game(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    accounts: tauri::State<'_, account_commands::AccountOperations>,
) -> Result<(), &'static str> {
    use mcsquad_launcher::{
        auth::MCSQUAD_CLIENT_ID, launch::MinecraftIdentity, prepare::prepare_neoforge_game,
    };

    let playing = state
        .playing
        .clone()
        .try_lock_owned()
        .map_err(|_| "Minecraft ya se está preparando o ejecutando.")?;
    let account = accounts.reserve()?;
    let store = account_commands::store(&app)?;
    let app_data = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    let catalog = state.catalog.clone().lock_owned().await;
    tauri::async_runtime::spawn_blocking(move || {
        let _playing = playing;
        let _account = account;
        if store
            .read()
            .map_err(account_commands::account_error)?
            .active()
            .is_none()
        {
            return Err("Selecciona una cuenta antes de jugar.");
        }
        let settings = Settings::read(&Layout::settings_file(&app_data))
            .map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
        let layout = Layout::new(app_data.clone(), &settings)
            .map_err(|_| "Los ajustes del launcher no son válidos.")?;
        let distribution = &catalog
            .as_ref()
            .ok_or("El catálogo todavía no está disponible.")?
            .distribution;
        let server = match settings.selected_server.as_deref() {
            Some(id) => distribution.servers.iter().find(|server| server.id == id),
            None => distribution.main_server(),
        }
        .ok_or("El servidor seleccionado no está disponible.")?;
        let prepared = prepare_neoforge_game(&layout, server, None, &Default::default())
            .map_err(|_| "No se pudo preparar Minecraft.")?;
        let staging = tempfile::tempdir_in(app_data)
            .map_err(|_| "No se pudo preparar el directorio temporal de la sesión.")?;
        let session = store
            .renew_selected()
            .map_err(account_commands::account_error)?;
        let identity = MinecraftIdentity {
            username: &session.profile.name,
            uuid: &session.profile.id,
            access_token: session.access_token.secret(),
            client_id: MCSQUAD_CLIENT_ID,
            xuid: session.xuid.as_deref(),
        };
        let args = prepared
            .launch
            .paths
            .game_arguments(
                &layout,
                server,
                &prepared.vanilla,
                &settings.game,
                &identity,
                prepared.launch.mods.as_ref(),
            )
            .map_err(|_| "No se pudieron preparar los argumentos de Minecraft.")?;
        drop(session);
        drop(catalog);
        let status = prepared
            .launch
            .run_supervised(
                &prepared.game.java,
                &prepared.game.instance,
                staging.path(),
                &args,
            )
            .map_err(|_| "No se pudo iniciar Java.")?;
        if status.success() {
            Ok(())
        } else {
            Err("Minecraft se cerró con un error.")
        }
    })
    .await
    .map_err(|_| "No se pudo completar el lanzamiento de Minecraft.")?
}

#[tauri::command]
fn close_launcher(window: tauri::WebviewWindow) -> Result<(), String> {
    window.close().map_err(|error| error.to_string())
}

fn main() {
    let state = LauncherState {
        preview_error: std::env::args_os().any(|arg| arg == "--preview-startup-error"),
        http: reqwest::Client::new(),
        catalog: Arc::new(Mutex::new(None)),
        playing: Arc::new(Mutex::new(())),
    };
    tauri::Builder::default()
        .manage(state)
        .manage(account_commands::AccountOperations::default())
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && window.state::<LauncherState>().playing.try_lock().is_err()
            {
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            initialize_launcher,
            launch_game,
            close_launcher,
            account_commands::list_accounts,
            account_commands::sign_in_microsoft,
            account_commands::cancel_account_operation,
            account_commands::select_account,
            account_commands::forget_account
        ])
        .run(tauri::generate_context!())
        .expect("MCSquad Launcher could not start");
}
