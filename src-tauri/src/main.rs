#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account_commands;
mod account_skin;
mod arcade_preferences;
mod detached;
mod discord;
mod launcher_links;
mod launcher_updates;
mod mod_drop;

use mcsquad_launcher::distribution::{
    Distribution, Module, ModuleType, Server,
    cache::CatalogCache,
    remote::{LoadError, LoadedCatalog, PRODUCTION_URL, load_catalog},
};
use mcsquad_launcher::layout::Layout;
use mcsquad_launcher::preparation_cancel::LaunchCancellation;
use mcsquad_launcher::prepare::{LaunchPhase, LaunchProgress, PreparationControl};
use mcsquad_launcher::server_status::{Players, query};
use mcsquad_launcher::settings::{Settings, SettingsRecovery};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::Manager;
use tokio::sync::Mutex;

struct LauncherState {
    preview_error: bool,
    http: reqwest::Client,
    catalog: Arc<Mutex<Option<LoadedCatalog>>>,
    playing: Arc<Mutex<()>>,
    active_launch: detached::ActiveLaunch,
    server_status: Mutex<Option<StatusSample>>,
}

struct StatusSample {
    address: String,
    checked: Instant,
    players: Option<Players>,
}

#[tauri::command]
fn launcher_language() -> Option<&'static str> {
    mcsquad_launcher::language::system_language()
}

#[tauri::command]
fn check_arcade_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
) -> Result<SettingsRecovery, &'static str> {
    let _playing = state
        .playing
        .try_lock()
        .map_err(|_| "El launcher está ocupado.")?;
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    Settings::check_recovery(&Layout::settings_file(&root))
        .map_err(|_| "No se pudieron comprobar los ajustes del launcher.")
}

#[tauri::command]
fn reset_arcade_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
) -> Result<(), &'static str> {
    let _playing = state
        .playing
        .try_lock()
        .map_err(|_| "El launcher está ocupado.")?;
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    Settings::reset_damaged(&Layout::settings_file(&root))
        .map_err(|_| "No se pudieron restablecer los ajustes del launcher.")
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
enum StartupStatus {
    Ready {
        server: Option<ServerSummary>,
        servers: Vec<ServerChoice>,
    },
    DistributionUnavailable,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerSummary {
    id: String,
    name: String,
    description: String,
    icon: Option<String>,
    version: String,
    minecraft_version: String,
    mods: Vec<ModSummary>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModSummary {
    name: String,
    required: bool,
    enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
}

fn summarize_mods(
    modules: &[Module],
    optional: &BTreeMap<String, bool>,
    parent_required: bool,
    parent_enabled: bool,
    mods: &mut Vec<ModSummary>,
) {
    for module in modules {
        let required = parent_required && module.is_required();
        let enabled = parent_enabled
            && (module.is_required()
                || optional
                    .get(&module.id)
                    .copied()
                    .unwrap_or_else(|| module.is_enabled_by_default()));
        if matches!(
            module.kind,
            ModuleType::ForgeMod | ModuleType::FabricMod | ModuleType::LiteMod
        ) {
            mods.push(ModSummary {
                name: module.name.clone(),
                required,
                enabled,
                id: (parent_enabled
                    && !module.is_required()
                    && module.kind == ModuleType::ForgeMod)
                    .then(|| module.id.clone()),
            });
        }
        summarize_mods(&module.sub_modules, optional, required, enabled, mods);
    }
}

impl ServerSummary {
    fn new(server: &Server, settings: &Settings) -> Self {
        let mut mods = Vec::new();
        let defaults = BTreeMap::new();
        summarize_mods(
            &server.modules,
            settings.optional_mods.get(&server.id).unwrap_or(&defaults),
            true,
            true,
            &mut mods,
        );
        Self {
            id: server.id.clone(),
            name: server.name.clone(),
            description: server.description.clone(),
            icon: server_icon(&server.icon),
            version: server.version.clone(),
            minecraft_version: server.minecraft_version.clone(),
            mods,
        }
    }
}

#[derive(Serialize)]
struct ServerChoice {
    id: String,
    name: String,
    description: String,
    icon: Option<String>,
}

fn server_icon(icon: &str) -> Option<String> {
    let url = reqwest::Url::parse(icon).ok()?;
    let allowed = url.scheme() == "https"
        && url.host_str() == Some("storage.googleapis.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url
            .path()
            .starts_with("/launcher-2f69b.firebasestorage.app/launcher/prod/")
        && [".png", ".jpg", ".jpeg", ".webp"]
            .iter()
            .any(|extension| url.path().ends_with(extension));
    allowed.then(|| url.into())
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
            let loaded = catalog
                .as_ref()
                .ok_or("El catálogo todavía no está disponible.")?;
            #[cfg(debug_assertions)]
            eprintln!("Startup catalog: {:?}", loaded.source);
            let server = loaded
                .distribution
                .selected_server(settings.selected_server.as_deref())
                .map(|server| ServerSummary::new(server, &settings));
            let servers = loaded
                .distribution
                .servers
                .iter()
                .map(|server| ServerChoice {
                    id: server.id.clone(),
                    name: server.name.clone(),
                    description: server.description.clone(),
                    icon: server_icon(&server.icon),
                })
                .collect();
            Ok(StartupStatus::Ready { server, servers })
        }
        Err(LoadError::Unavailable { .. }) => Ok(StartupStatus::DistributionUnavailable),
        Err(LoadError::CacheWrite(_)) => Err("No se pudo guardar el índice de distribución."),
        Err(LoadError::Worker(_)) => Err("No se pudo cargar el índice de distribución."),
    }
}

#[tauri::command]
async fn select_server(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    id: String,
) -> Result<ServerSummary, &'static str> {
    let _playing = state
        .playing
        .try_lock()
        .map_err(|_| "Espera a que termine la operación de Jugar.")?;
    let app_data = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    let catalog = state.catalog.lock().await;
    let distribution = &catalog
        .as_ref()
        .ok_or("El catálogo todavía no está disponible.")?
        .distribution;
    save_server(&Layout::settings_file(&app_data), distribution, &id)
}

fn save_server(
    settings_file: &Path,
    distribution: &Distribution,
    id: &str,
) -> Result<ServerSummary, &'static str> {
    let server = distribution
        .selected_server(Some(id))
        .ok_or("El servidor seleccionado no está disponible.")?;
    let mut settings = Settings::read(settings_file)
        .map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
    settings.selected_server = Some(server.id.clone());
    settings
        .write(settings_file)
        .map_err(|_| "No se pudo guardar el servidor seleccionado.")?;
    Ok(ServerSummary::new(server, &settings))
}

#[tauri::command]
async fn get_server_status(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
) -> Result<Option<Players>, &'static str> {
    let address = {
        let catalog = state.catalog.lock().await;
        let root = app
            .path()
            .app_local_data_dir()
            .map_err(|_| "No se encontró el perfil del launcher.")?;
        let settings = Settings::read(&Layout::settings_file(&root))
            .map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
        catalog
            .as_ref()
            .and_then(|loaded| {
                loaded
                    .distribution
                    .selected_server(settings.selected_server.as_deref())
            })
            .filter(|server| server.id == server_id)
            .ok_or("El servidor seleccionado no está disponible.")?
            .address
            .clone()
    };
    let mut last = state.server_status.lock().await;
    if let Some(sample) = last.as_ref()
        && sample.address == address
        && sample.checked.elapsed() < Duration::from_secs(30)
    {
        return Ok(sample.players);
    }
    let players = query(&address).await;
    *last = Some(StatusSample {
        address,
        checked: Instant::now(),
        players,
    });
    Ok(players)
}

#[tauri::command]
async fn save_arcade_mod(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
    module_id: String,
    enabled: bool,
) -> Result<ServerSummary, &'static str> {
    let _playing = state
        .playing
        .try_lock()
        .map_err(|_| "Espera a que termine la operación de Jugar.")?;
    let app_data = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    let catalog = state.catalog.lock().await;
    let distribution = &catalog
        .as_ref()
        .ok_or("El catálogo todavía no está disponible.")?
        .distribution;
    save_mod(
        &Layout::settings_file(&app_data),
        distribution,
        &server_id,
        &module_id,
        enabled,
    )
}

fn save_mod(
    file: &Path,
    distribution: &Distribution,
    server_id: &str,
    module_id: &str,
    enabled: bool,
) -> Result<ServerSummary, &'static str> {
    let mut settings =
        Settings::read(file).map_err(|_| "No se pudieron cargar los ajustes del launcher.")?;
    let server = distribution
        .selected_server(settings.selected_server.as_deref())
        .filter(|server| server.id == server_id)
        .ok_or("El servidor seleccionado no está disponible.")?;
    if !ServerSummary::new(server, &settings)
        .mods
        .iter()
        .any(|module| module.id.as_deref() == Some(module_id))
    {
        return Err("Ese mod no se puede cambiar para el servidor seleccionado.");
    }
    settings
        .optional_mods
        .entry(server.id.clone())
        .or_default()
        .insert(module_id.to_owned(), enabled);
    settings
        .write(file)
        .map_err(|_| "No se pudieron guardar los mods seleccionados.")?;
    Ok(ServerSummary::new(server, &settings))
}

#[tauri::command]
async fn launch_game(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    accounts: tauri::State<'_, account_commands::AccountOperations>,
    progress: tauri::ipc::Channel<LaunchProgress>,
) -> Result<bool, String> {
    let playing = state
        .playing
        .clone()
        .try_lock_owned()
        .map_err(|_| "Minecraft ya se está preparando o ejecutando.")?;
    let account = accounts.reserve()?;
    let active = state.active_launch.start(progress.id());
    let store = account_commands::store(&app)?;
    let app_data = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    let catalog = state.catalog.clone().lock_owned().await;
    tauri::async_runtime::spawn_blocking(move || {
        let _playing = playing;
        let _account = account;
        let active = active;
        let mut report = |update| {
            let _ = progress.send(update);
        };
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
            detached::start(&app_data, &active.attempt, report)?;
            return Ok(true);
        }
        let control = &active.attempt.control;
        let outcome = run_launch(
            &app_data,
            &settings,
            distribution,
            &store,
            control,
            &mut report,
        );
        if control.is_cancelled() {
            return Err(detached::CANCELLED.into());
        }
        outcome?;
        Ok(false)
    })
    .await
    .map_err(|_| "No se pudo completar el lanzamiento de Minecraft.")?
}

#[tauri::command]
fn cancel_game_preparation(state: tauri::State<'_, LauncherState>, progress_id: u32) -> bool {
    state.active_launch.cancel(progress_id)
}

fn prepare_selected_launch<'a>(
    layout: &Layout,
    settings: &Settings,
    distribution: &'a Distribution,
    control: PreparationControl<'_>,
) -> Result<(&'a Server, mcsquad_launcher::prepare::PreparedNeoForge), &'static str> {
    use mcsquad_launcher::{
        launch::IncompatibleJavaG1,
        prepare::{InvalidConfiguredJava, MissingCompatibleJava, prepare_neoforge_game},
    };
    let server = distribution
        .selected_server(settings.selected_server.as_deref())
        .ok_or("El servidor seleccionado no está disponible.")?;
    let defaults = BTreeMap::new();
    let optional_mods = settings.optional_mods.get(&server.id).unwrap_or(&defaults);
    let memory = settings.launch_memory(server)?;
    let configured_java = settings
        .java_executable
        .get(&server.id)
        .map(|path| path.as_path());
    let g1 = settings.java_g1.get(&server.id).copied();
    let prepared =
        prepare_neoforge_game(layout, server, configured_java, optional_mods, memory, g1, control).map_err(|error| {
            #[cfg(test)]
            eprintln!("QA: preparation failed ({:?}): {error}", error.kind());
            match error.get_ref() {
                Some(source) if source.is::<InvalidConfiguredJava>() =>
                    "El Java elegido no está disponible o no es compatible. Elige otro en Ajustes o vuelve a automático.",
                Some(source) if source.is::<MissingCompatibleJava>() =>
                    "No se encontró una instalación de Java compatible con este servidor.",
                Some(source) if source.is::<IncompatibleJavaG1>() =>
                    "El perfil G1 requiere HotSpot 21 o posterior y un pack compatible. Prueba el modo automático.",
                _ => "No se pudo preparar Minecraft.",
            }
        })?;
    Ok((server, prepared))
}

fn run_launch(
    app_data: &Path,
    settings: &Settings,
    distribution: &Distribution,
    store: &mcsquad_launcher::auth::accounts::AccountStore,
    cancel: &LaunchCancellation,
    progress: &mut dyn FnMut(LaunchProgress),
) -> Result<(), &'static str> {
    use mcsquad_launcher::{
        auth::MCSQUAD_CLIENT_ID,
        launch::{LaunchStaging, MinecraftIdentity, recover_launch_staging},
    };
    let _game = detached::reserve_game(app_data)?;
    recover_launch_staging(app_data)
        .map_err(|_| "No se pudieron recuperar los archivos temporales de Minecraft.")?;
    let layout = Layout::new(app_data.to_path_buf(), settings)
        .map_err(|_| "Los ajustes del launcher no son válidos.")?;
    let (server, prepared) = prepare_selected_launch(
        &layout,
        settings,
        distribution,
        PreparationControl { cancel, progress },
    )?;
    cancel.check().map_err(|_| detached::CANCELLED)?;
    let staging = LaunchStaging::new(app_data)
        .map_err(|_| "No se pudo preparar el directorio temporal de la sesión.")?;
    progress(LaunchPhase::Session.into());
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
    let discord = discord::configure(distribution, server, identity.username);
    drop(session);
    if !cancel.begin_start() {
        return Err(detached::CANCELLED);
    }
    progress(LaunchPhase::Starting.into());
    let mut presence = None;
    let status = prepared
        .launch
        .run_with_started(
            &prepared.game.java,
            &prepared.game.instance,
            &staging,
            &args,
            discord.is_some(),
            |output| {
                progress(LaunchPhase::Running.into());
                if let (Some(config), Some(output)) = (discord, output) {
                    presence = config.start(output);
                }
            },
        )
        .map_err(|_| "No se pudo iniciar Java.")?;
    drop(presence);
    if status.success() {
        Ok(())
    } else {
        Err("Minecraft se cerró con un error.")
    }
}

fn run_detached_worker(
    app_data: std::path::PathBuf,
    cancel: &LaunchCancellation,
    progress: &mut dyn FnMut(LaunchProgress),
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
    let outcome = run_launch(&app_data, &settings, &catalog, &store, cancel, progress);
    if cancel.is_cancelled() {
        Err(detached::CANCELLED)
    } else {
        outcome
    }
}

#[tauri::command]
fn close_launcher(window: tauri::WebviewWindow) -> Result<(), String> {
    window.close().map_err(|error| error.to_string())
}

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(detached::FLAG)) {
        detached::worker(
            std::io::stdin(),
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
        active_launch: detached::ActiveLaunch::default(),
        server_status: Mutex::new(None),
    };
    let context = tauri::generate_context!();
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_dialog::init());
    #[cfg(windows)]
    let builder = if context.config().plugins.0.contains_key("updater") {
        builder.plugin(tauri_plugin_updater::Builder::new().build())
    } else {
        builder
    };
    builder
        .manage(state)
        .manage(account_commands::AccountOperations::default())
        .manage(launcher_updates::PendingUpdate::default())
        .manage(std::sync::Mutex::new(mod_drop::ModDrops::default()))
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(event) = event
                && window.label() == "main"
            {
                mod_drop::handle(window, event);
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && window.state::<LauncherState>().playing.try_lock().is_err()
            {
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            launcher_language,
            check_arcade_settings,
            reset_arcade_settings,
            initialize_launcher,
            select_server,
            get_server_status,
            save_arcade_mod,
            launch_game,
            cancel_game_preparation,
            close_launcher,
            launcher_links::open_launcher_link,
            launcher_updates::check_launcher_update,
            launcher_updates::install_launcher_update,
            arcade_preferences::open_arcade_content_folder,
            arcade_preferences::list_arcade_local_mods,
            arcade_preferences::import_arcade_local_mod,
            mod_drop::watch_mod_drops,
            arcade_preferences::toggle_arcade_local_mod,
            arcade_preferences::recycle_arcade_local_mod,
            arcade_preferences::list_arcade_shaders,
            arcade_preferences::save_arcade_shader,
            arcade_preferences::get_arcade_preferences,
            arcade_preferences::set_arcade_data_directory,
            arcade_preferences::get_arcade_java,
            arcade_preferences::set_arcade_java_executable,
            arcade_preferences::save_arcade_preferences,
            account_commands::list_accounts,
            account_skin::active_skin,
            account_commands::sign_in_microsoft,
            account_commands::cancel_account_operation,
            account_commands::select_account,
            account_commands::forget_account
        ])
        .run(context)
        .expect("MCSquad Launcher could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishes_only_public_raster_icons_from_the_catalog_bucket() {
        let root =
            "https://storage.googleapis.com/launcher-2f69b.firebasestorage.app/launcher/prod";
        let good = format!("{root}/server.png");
        assert_eq!(server_icon(&good), Some(good));
        for bad in [
            format!("{root}/server.svg"),
            format!("{root}/server.png?token=unused"),
            format!("{root}/server.png#fragment"),
            format!("{root}/%2e%2e/server.png"),
            "http://storage.googleapis.com/launcher-2f69b.firebasestorage.app/launcher/prod/server.png".into(),
            "https://storage.googleapis.com/other-bucket/launcher/prod/server.png".into(),
            "https://example.invalid/server.png".into(),
            String::new(),
        ] {
            assert_eq!(server_icon(&bad), None);
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "downloads the current catalog and game files into an isolated cache under target; requires MCSQUAD_TEST_JAVA"]
    fn neoforge_dry_run_uses_the_selected_servers_java_settings() {
        use mcsquad_launcher::{
            launch::{MinecraftIdentity, verify_java_arguments},
            settings::{GameSettings, JavaG1, JavaMemory},
        };
        use std::{fs, path::PathBuf};

        let java =
            PathBuf::from(std::env::var_os("MCSQUAD_TEST_JAVA").expect("set a HotSpot 21 JDK"));
        let cache = std::env::current_dir()
            .unwrap()
            .join("target/neoforge-dry-run-cache");
        let root = cache.as_path();
        fs::create_dir_all(root).unwrap();
        let _game = detached::reserve_game(root).unwrap();
        let loaded = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                load_catalog(
                    &reqwest::Client::new(),
                    PRODUCTION_URL,
                    CatalogCache::new(root.join("catalog")),
                )
                .await
                .unwrap()
            });
        let id = "AxiosMC-1.21.1";
        let server = loaded
            .distribution
            .selected_server(Some(id))
            .expect("required Windows QA pack not in catalog");
        assert_eq!(server.minecraft_version, "1.21.1");
        let memory = JavaMemory {
            initial_mib: 2048,
            maximum_mib: 4096,
        };
        let g1 = JavaG1 {
            pause_millis: 75,
            reserve_percent: 15,
        };
        let settings = Settings {
            selected_server: Some(id.into()),
            game: GameSettings {
                auto_connect: false,
                ..Default::default()
            },
            java_executable: BTreeMap::from([(id.into(), java.clone())]),
            java_memory: BTreeMap::from([(id.into(), memory)]),
            java_g1: BTreeMap::from([(id.into(), g1)]),
            ..Default::default()
        };
        let file = Layout::settings_file(root);
        settings.write(&file).unwrap();
        let settings = Settings::read(&file).unwrap();
        let layout = Layout::new(root.to_path_buf(), &settings).unwrap();
        println!(
            "QA: catalog {} loaded; preparing isolated Minecraft {}",
            loaded.distribution.version, server.minecraft_version
        );
        let mut reported = Vec::new();
        let (server, prepared) = prepare_selected_launch(
            &layout,
            &settings,
            &loaded.distribution,
            PreparationControl {
                cancel: &LaunchCancellation::default(),
                progress: &mut |event| reported.push(event),
            },
        )
        .expect("prepare the real QA pack");
        assert_eq!(reported.first(), Some(&LaunchPhase::Metadata.into()));
        assert_eq!(reported.last(), Some(&LaunchPhase::Arguments.into()));
        for phase in [LaunchPhase::Base, LaunchPhase::Pack] {
            let measured: Vec<_> = reported
                .iter()
                .filter(|update| update.phase == phase)
                .filter_map(|update| update.percent)
                .collect();
            assert_eq!(measured.first(), Some(&0));
            assert_eq!(measured.last(), Some(&100));
            assert!(measured.windows(2).all(|pair| pair[0] < pair[1]));
        }
        assert_eq!(server.id, id);
        assert_eq!(prepared.game.java.executable, java.canonicalize().unwrap());
        assert!(
            prepared
                .launch
                .mods
                .as_ref()
                .is_some_and(|mods| mods.count > 0)
        );
        assert!(!prepared.launch.paths.module_path.is_empty());
        assert_eq!(
            &prepared.launch.jvm[prepared.launch.jvm.len() - 6..],
            [
                "-Xms2048m",
                "-Xmx4096m",
                "-XX:+UseG1GC",
                "-XX:MaxGCPauseMillis=75",
                "-XX:G1ReservePercent=15",
                "cpw.mods.bootstraplauncher.BootstrapLauncher"
            ]
        );
        // Do not load agents or invoke JVM callbacks in this credential-free probe.
        assert!(!prepared.launch.jvm.iter().any(|arg| {
            [
                "-agent",
                "-javaagent",
                "-Xrun",
                "@",
                "-XX:OnError",
                "-XX:OnOutOfMemoryError",
            ]
            .iter()
            .any(|prefix| arg.starts_with(prefix))
        }));
        let args = prepared
            .launch
            .paths
            .game_arguments(
                &layout,
                server,
                &prepared.vanilla,
                &settings.game,
                &MinecraftIdentity {
                    username: "ArcadeQA",
                    uuid: "012345670123012301230123456789ab",
                    access_token: "not-a-session",
                    client_id: "test-client",
                    xuid: None,
                },
                prepared.launch.mods.as_ref(),
            )
            .unwrap();
        let staging = tempfile::tempdir_in(root).unwrap();
        let jvm: Vec<_> = std::iter::once("--dry-run".to_owned())
            .chain(prepared.launch.jvm.iter().cloned())
            .collect();
        assert!(
            verify_java_arguments(
                &prepared.game.java,
                &prepared.game.instance,
                staging.path(),
                &jvm,
                &args
            )
            .unwrap()
            .success(),
            "Java rejected the actual NeoForge launch plan"
        );
        assert_eq!(fs::read_dir(staging.path()).unwrap().count(), 0);
        println!(
            "PASS QA: HotSpot {}, {} classpath entries, {} module path entries, {} mods; dry-run and staging cleanup.",
            prepared.game.java.major,
            prepared.launch.paths.classpath.len(),
            prepared.launch.paths.module_path.len(),
            prepared.launch.mods.as_ref().unwrap().count
        );
    }

    #[test]
    fn projects_mods_without_paths_and_preserves_effective_defaults() {
        let modules = serde_json::from_value::<Vec<Module>>(serde_json::json!([{
            "id": "qa:root:1",
            "name": "Optional parent",
            "type": "ForgeMod",
            "required": { "value": false, "def": false },
            "artifact": { "size": 0, "url": "https://example.invalid" },
            "subModules": [{
                "id": "qa:child:1",
                "name": "Conditional child",
                "type": "ForgeMod",
                "artifact": { "size": 0, "url": "https://example.invalid" }
            }]
        }]))
        .unwrap();
        let mut mods = Vec::new();
        summarize_mods(&modules, &BTreeMap::new(), true, true, &mut mods);
        assert_eq!(mods.len(), 2);
        assert!(mods.iter().all(|item| !item.required && !item.enabled));
        assert_eq!(
            serde_json::to_value(&mods[1]).unwrap(),
            serde_json::json!({"name":"Conditional child","required":false,"enabled":false})
        );
        mods.clear();
        let optional = BTreeMap::from([("qa:root:1".to_owned(), true)]);
        summarize_mods(&modules, &optional, true, true, &mut mods);
        assert!(mods.iter().all(|item| item.enabled));
        assert_eq!(mods[0].id.as_deref(), Some("qa:root:1"));
        assert!(mods[1].id.is_none());
    }

    #[test]
    fn saves_only_catalog_members_and_preserves_other_settings() {
        let catalog = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let file = Layout::settings_file(tmp.path());
        let mut settings = Settings::default();
        settings.game.auto_connect = false;
        settings.write(&file).unwrap();

        let id = &catalog.main_server().unwrap().id;
        assert_eq!(save_server(&file, &catalog, id).unwrap().id, *id);
        settings.selected_server = Some(id.clone());
        assert_eq!(Settings::read(&file).unwrap(), settings);
        let before = std::fs::read(&file).unwrap();
        assert!(save_server(&file, &catalog, "missing").is_err());
        assert_eq!(std::fs::read(&file).unwrap(), before);
    }

    #[test]
    fn saves_optional_mods_for_the_active_server_only() {
        let catalog = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let file = Layout::settings_file(tmp.path());
        let server = catalog.main_server().unwrap();
        let summary = ServerSummary::new(server, &Settings::default());
        let optional = summary
            .mods
            .iter()
            .find_map(|module| module.id.as_deref())
            .unwrap();
        let required = server
            .modules
            .iter()
            .find(|module| module.kind == ModuleType::ForgeMod && module.is_required())
            .unwrap();
        assert!(save_mod(&file, &catalog, "wrong", optional, true).is_err());
        assert!(save_mod(&file, &catalog, &server.id, &required.id, false).is_err());
        assert!(!file.exists());
        for enabled in [true, false] {
            let updated = save_mod(&file, &catalog, &server.id, optional, enabled).unwrap();
            assert!(updated.mods.iter().any(|module| {
                module.id.as_deref() == Some(optional) && module.enabled == enabled
            }));
            let saved = Settings::read(&file).unwrap();
            assert_eq!(saved.optional_mods[&server.id][optional], enabled);
            assert!(saved.selected_server.is_none());
            assert_eq!(saved.game, Settings::default().game);
        }
    }
}
