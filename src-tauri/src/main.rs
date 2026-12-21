#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account_commands;
mod detached;

use mcsquad_launcher::distribution::{
    Server,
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
#[serde(tag = "status", rename_all = "camelCase")]
enum StartupStatus {
    Ready { server: Option<ServerSummary> },
    DistributionUnavailable,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerSummary {
    name: String,
    description: String,
    version: String,
    minecraft_version: String,
}

impl From<&Server> for ServerSummary {
    fn from(server: &Server) -> Self {
        Self {
            name: server.name.clone(),
            description: server.description.clone(),
            version: server.version.clone(),
            minecraft_version: server.minecraft_version.clone(),
        }
    }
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
    let recovery_root = app_data.clone();
    let _ = tauri::async_runtime::spawn_blocking(move || {
        if let Ok(_game) = detached::reserve_game(&recovery_root) {
            let _ = mcsquad_launcher::launch::recover_launch_staging(&recovery_root);
        }
    })
    .await;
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
            let server = catalog
                .as_ref()
                .and_then(|loaded| {
                    loaded
                        .distribution
                        .selected_server(settings.selected_server.as_deref())
                })
                .map(ServerSummary::from);
            Ok(StartupStatus::Ready { server })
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
) -> Result<bool, String> {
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
        let settings = Settings::read(&Layout::settings_file(&app_data))
            .map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
        if store
            .read()
            .map_err(account_commands::account_error)?
            .active()
            .is_none()
        {
            return Err("Selecciona una cuenta antes de jugar.".into());
        }
        let distribution = &catalog
            .as_ref()
            .ok_or("El catálogo todavía no está disponible.")?
            .distribution;
        if settings.game.launch_detached {
            drop(catalog);
            detached::start(&app_data)?;
            return Ok(true);
        }
        run_launch(&app_data, &settings, distribution, &store, || {})?;
        Ok(false)
    })
    .await
    .map_err(|_| "No se pudo completar el lanzamiento de Minecraft.")?
}

fn run_launch(
    app_data: &std::path::Path,
    settings: &Settings,
    distribution: &mcsquad_launcher::distribution::Distribution,
    store: &mcsquad_launcher::auth::accounts::AccountStore,
    started: impl FnOnce(),
) -> Result<(), &'static str> {
    use mcsquad_launcher::{
        auth::MCSQUAD_CLIENT_ID,
        launch::{LaunchStaging, MinecraftIdentity, recover_launch_staging},
        prepare::{MissingCompatibleJava, prepare_neoforge_game},
    };
    let _game = detached::reserve_game(app_data)?;
    recover_launch_staging(app_data)
        .map_err(|_| "No se pudieron recuperar los archivos temporales de Minecraft.")?;
    let layout = Layout::new(app_data.to_path_buf(), settings)
        .map_err(|_| "Los ajustes del launcher no son válidos.")?;
    let server = distribution
        .selected_server(settings.selected_server.as_deref())
        .ok_or("El servidor seleccionado no está disponible.")?;
    let prepared =
        prepare_neoforge_game(&layout, server, None, &Default::default()).map_err(|error| {
            if error
                .get_ref()
                .is_some_and(|source| source.is::<MissingCompatibleJava>())
            {
                "No se encontró una instalación de Java compatible con este servidor."
            } else {
                "No se pudo preparar Minecraft."
            }
        })?;
    let staging = LaunchStaging::new(app_data)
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
    let status = prepared
        .launch
        .run_with_started(
            &prepared.game.java,
            &prepared.game.instance,
            &staging,
            &args,
            started,
        )
        .map_err(|_| "No se pudo iniciar Java.")?;
    if status.success() {
        Ok(())
    } else {
        Err("Minecraft se cerró con un error.")
    }
}

fn run_detached_worker(
    app_data: std::path::PathBuf,
    started: &mut dyn FnMut(),
) -> Result<(), &'static str> {
    use mcsquad_launcher::auth::{MCSQUAD_CLIENT_ID, accounts::AccountStore};
    let settings = Settings::read(&Layout::settings_file(&app_data))
        .map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
    let layout = Layout::new(app_data.clone(), &settings)
        .map_err(|_| "Los ajustes del launcher no son válidos.")?;
    let catalog = CatalogCache::new(layout.catalog_directory())
        .read()
        .map_err(|_| "No se pudo leer el catálogo para iniciar Minecraft.")?;
    let store =
        AccountStore::new(&app_data, MCSQUAD_CLIENT_ID).map_err(account_commands::account_error)?;
    run_launch(&app_data, &settings, &catalog, &store, started)
}

#[tauri::command]
fn close_launcher(window: tauri::WebviewWindow) -> Result<(), String> {
    window.close().map_err(|error| error.to_string())
}

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(detached::FLAG)) {
        detached::worker(
            std::io::stdin().lock(),
            std::io::stdout().lock(),
            run_detached_worker,
        );
        return;
    }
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
