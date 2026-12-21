#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account_commands;

use mcsquad_launcher::distribution::{
    cache::CatalogCache,
    remote::{LoadError, LoadedCatalog, PRODUCTION_URL, load_catalog},
};
use mcsquad_launcher::layout::Layout;
use mcsquad_launcher::settings::Settings;
use serde::Serialize;
use tauri::Manager;
use tokio::sync::Mutex;

struct LauncherState {
    preview_error: bool,
    http: reqwest::Client,
    catalog: Mutex<Option<LoadedCatalog>>,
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
fn close_launcher(window: tauri::WebviewWindow) -> Result<(), String> {
    window.close().map_err(|error| error.to_string())
}

fn main() {
    let state = LauncherState {
        preview_error: std::env::args_os().any(|arg| arg == "--preview-startup-error"),
        http: reqwest::Client::new(),
        catalog: Mutex::new(None),
    };
    tauri::Builder::default()
        .manage(state)
        .manage(account_commands::AccountOperations::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            initialize_launcher,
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
