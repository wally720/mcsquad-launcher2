use crate::{Distribution, LauncherState, Layout, Server, Settings, detached};
#[cfg(windows)]
use mcsquad_launcher::language::native_text;
use mcsquad_launcher::settings::{GameSettings, JavaG1, JavaMemory, Theme, java_memory_limit_mib};
use mcsquad_launcher::{
    java::JavaRequirement,
    layout::InstanceContent,
    local_mods::{self, LocalMod},
    mojang::fetch_java_major,
    prepare::{JavaSelection, plan_java, validate_configured_java},
    shaders::{self, ShaderSelection},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArcadePreferences {
    data_directory_name: Option<String>,
    can_choose_directory: bool,
    theme: Theme,
    show_intro: bool,
    allow_prerelease: bool,
    game: GameSettings,
    java_memory: BTreeMap<String, JavaMemory>,
    java_memory_limit_mib: Option<u32>,
    java_g1: BTreeMap<String, JavaG1>,
}

impl From<&Settings> for ArcadePreferences {
    fn from(settings: &Settings) -> Self {
        Self {
            data_directory_name: settings.launcher.data_directory.as_ref().map(|path| {
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            }),
            can_choose_directory: cfg!(windows),
            theme: settings.launcher.theme,
            show_intro: settings.launcher.show_intro,
            allow_prerelease: settings.launcher.allow_prerelease,
            game: settings.game,
            java_memory: settings.java_memory.clone(),
            java_memory_limit_mib: java_memory_limit_mib(),
            java_g1: settings.java_g1.clone(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArcadeChange {
    theme: Option<Theme>,
    show_intro: Option<bool>,
    allow_prerelease: Option<bool>,
    width: Option<u32>,
    height: Option<u32>,
    fullscreen: Option<bool>,
    auto_connect: Option<bool>,
    launch_detached: Option<bool>,
    java_memory: Option<JavaMemoryChange>,
    java_g1: Option<JavaG1Change>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct JavaG1Change {
    server_id: String,
    preference: JavaG1Override,
}

#[derive(Deserialize)]
#[serde(
    tag = "mode",
    content = "settings",
    rename_all = "camelCase",
    deny_unknown_fields
)]
enum JavaG1Override {
    Automatic,
    G1(JavaG1),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct JavaMemoryChange {
    server_id: String,
    preference: JavaMemoryOverride,
}

#[derive(Deserialize)]
#[serde(
    tag = "mode",
    content = "limits",
    rename_all = "camelCase",
    deny_unknown_fields
)]
enum JavaMemoryOverride {
    Automatic,
    Manual(JavaMemory),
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

async fn with_selected_instance<T>(
    app: &tauri::AppHandle,
    state: &LauncherState,
    server_id: &str,
    mutate: bool,
    operation: impl FnOnce(&Path, &Layout, &Server, &Settings) -> Result<T, &'static str>,
) -> Result<T, &'static str> {
    let _playing = mutate
        .then(|| state.playing.try_lock())
        .transpose()
        .map_err(|_| "Espera a que termine la operación de Jugar.")?;
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    let catalog = state.catalog.lock().await;
    let settings = read(&Layout::settings_file(&root))?;
    let server = catalog
        .as_ref()
        .and_then(|loaded| {
            loaded
                .distribution
                .selected_server(settings.selected_server.as_deref())
        })
        .filter(|server| server.id == server_id)
        .ok_or("El servidor seleccionado no está disponible.")?;
    let layout = Layout::new(root.clone(), &settings)
        .map_err(|_| "Los ajustes del launcher no son válidos.")?;
    operation(&root, &layout, server, &settings)
}

#[tauri::command]
pub async fn open_arcade_content_folder(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
    content: InstanceContent,
) -> Result<(), &'static str> {
    with_selected_instance(&app, &state, &server_id, true, |_, layout, server, _| {
        let folder = layout
            .create_instance_content_dir(&server.id, content)
            .map_err(|_| "No se pudo preparar la carpeta del servidor.")?;
        app.opener()
            .open_path(
                folder
                    .to_str()
                    .ok_or("La carpeta del servidor no es válida.")?,
                None::<&str>,
            )
            .map_err(|_| "No se pudo abrir la carpeta del servidor.")
    })
    .await
}

#[tauri::command]
pub async fn list_arcade_local_mods(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
) -> Result<Vec<LocalMod>, &'static str> {
    with_selected_instance(&app, &state, &server_id, false, |_, layout, server, _| {
        local_mods::list(layout, server).map_err(|_| "No se pudieron leer los mods locales.")
    })
    .await
}

#[cfg(windows)]
#[tauri::command]
pub async fn import_arcade_local_mod(
    window: tauri::WebviewWindow,
    server_id: String,
    drop_id: Option<u32>,
) -> Result<bool, &'static str> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let app = window.app_handle();
        let source = if let Some(id) = drop_id {
            crate::mod_drop::take(&window, id)?
        } else {
            let Some(picked) = app.dialog().file().set_parent(&window)
                .set_title(native_text("Importar mod local", "Import local mod"))
                .add_filter(native_text("Mod de Minecraft", "Minecraft mod"), &["jar"])
                .blocking_pick_file() else { return Ok(false) };
            picked.into_path().map_err(|_| "Selecciona un archivo local.")?
        };
        let state = app.state::<LauncherState>();
        tauri::async_runtime::block_on(with_selected_instance(app, &state, &server_id, true, |root, layout, server, _| {
            let _game = detached::reserve_game(root)?;
            local_mods::import_disabled(layout, server, &source).map_err(|error| match error.kind() {
                std::io::ErrorKind::AlreadyExists => "Ya existe un mod con ese nombre; no se reemplazó.",
                std::io::ErrorKind::InvalidInput | std::io::ErrorKind::InvalidData => "Selecciona un JAR de NeoForge o Forge con descriptor de mod.",
                _ => "No se pudo importar el mod. Comprueba los permisos y que el archivo no pertenezca al pack.",
            })?;
            Ok(true)
        }))
    }).await.map_err(|_| "No se pudo importar el mod.")?
}

#[cfg(not(windows))]
#[tauri::command]
pub fn import_arcade_local_mod() -> Result<bool, &'static str> {
    Err("La importación de mods está disponible en Windows.")
}

#[tauri::command]
pub async fn recycle_arcade_local_mod(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
    filename: String,
) -> Result<(), &'static str> {
    with_selected_instance(&app, &state, &server_id, true, |root, layout, server, _| {
        let _game = detached::reserve_game(root)?;
        #[cfg(windows)]
        return local_mods::recycle(layout, server, &filename)
            .map_err(|_| "No se pudo enviar el mod a la papelera.");
        #[cfg(not(windows))]
        {
            let _ = (layout, server, filename);
            Err("La papelera está disponible en Windows.")
        }
    })
    .await
}

#[tauri::command]
pub async fn toggle_arcade_local_mod(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
    filename: String,
    enabled: bool,
) -> Result<LocalMod, &'static str> {
    with_selected_instance(&app, &state, &server_id, true, |root, layout, server, _| {
        let _game = detached::reserve_game(root)?;
        local_mods::toggle(layout, server, &filename, enabled).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                "Ya existe un archivo con ese nombre; no se reemplazó."
            } else {
                "No se pudo cambiar el mod local."
            }
        })
    })
    .await
}

#[tauri::command]
pub async fn list_arcade_shaders(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
) -> Result<ShaderSelection, &'static str> {
    with_selected_instance(
        &app,
        &state,
        &server_id,
        false,
        |_, layout, server, settings| {
            shaders::list(layout, server, settings)
                .map_err(|_| "No se pudieron cargar los shaders de Iris.")
        },
    )
    .await
}

#[tauri::command]
pub async fn save_arcade_shader(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
    pack: Option<String>,
) -> Result<(), &'static str> {
    with_selected_instance(
        &app,
        &state,
        &server_id,
        true,
        |root, layout, server, settings| {
            let _game = detached::reserve_game(root)?;
            shaders::save(layout, server, settings, pack).map_err(|error| {
                use std::io::ErrorKind;
                match error.kind() {
                    ErrorKind::Unsupported => "Este servidor no tiene Iris activo.",
                    ErrorKind::NotFound => "Ese paquete de shaders no está disponible.",
                    ErrorKind::PermissionDenied => {
                        "No se puede modificar la configuración de Iris."
                    }
                    _ => "No se pudo guardar el shader de Iris.",
                }
            })
        },
    )
    .await
}

fn apply(
    file: &Path,
    change: ArcadeChange,
    catalog: Option<(&Distribution, Option<u32>)>,
) -> Result<ArcadePreferences, &'static str> {
    Settings::update(
        file,
        "No se pudieron guardar los ajustes del launcher.",
        |settings| {
            if let Some(change) = change.java_memory {
                let (catalog, limit) = catalog.ok_or("El catálogo todavía no está disponible.")?;
                let server = catalog
                    .selected_server(settings.selected_server.as_deref())
                    .filter(|server| server.id == change.server_id)
                    .ok_or("El servidor cambió antes de guardar la memoria de Java.")?;
                if let JavaMemoryOverride::Manual(memory) = change.preference {
                    memory.validate_for(
                        server,
                        limit.ok_or("No se pudo comprobar la memoria del equipo.")?,
                    )?;
                    settings.java_memory.insert(change.server_id, memory);
                } else {
                    settings.java_memory.remove(&change.server_id);
                }
            }
            if let Some(change) = change.java_g1 {
                let (catalog, _) = catalog.ok_or("El catálogo todavía no está disponible.")?;
                let server = catalog
                    .selected_server(settings.selected_server.as_deref())
                    .filter(|server| server.id == change.server_id)
                    .ok_or("El servidor cambió antes de guardar las opciones de Java.")?;
                if let JavaG1Override::G1(g1) = change.preference {
                    if !g1.is_valid() {
                        return Err(
                            "Usa una pausa entre 1 y 1000 ms y una reserva entre 1 y 50 %.",
                        );
                    }
                    settings.java_g1.insert(server.id.clone(), g1);
                } else {
                    settings.java_g1.remove(&server.id);
                }
            }
            if let Some(theme) = change.theme {
                settings.launcher.theme = theme;
            }
            if let Some(show_intro) = change.show_intro {
                settings.launcher.show_intro = show_intro;
            }
            if let Some(allow) = change.allow_prerelease {
                settings.launcher.allow_prerelease = allow;
            }
            settings.game.width = change.width.unwrap_or(settings.game.width);
            settings.game.height = change.height.unwrap_or(settings.game.height);
            settings.game.fullscreen = change.fullscreen.unwrap_or(settings.game.fullscreen);
            settings.game.auto_connect = change.auto_connect.unwrap_or(settings.game.auto_connect);
            settings.game.launch_detached = change
                .launch_detached
                .unwrap_or(settings.game.launch_detached);
            Ok((&*settings).into())
        },
    )
}

#[tauri::command]
pub fn get_arcade_preferences(app: tauri::AppHandle) -> Result<ArcadePreferences, &'static str> {
    Ok((&read(&settings_file(&app)?)?).into())
}

#[cfg(windows)]
fn save_game_directory(
    root: &Path,
    choice: Option<PathBuf>,
) -> Result<ArcadePreferences, &'static str> {
    let _game = detached::reserve_game(root)?;
    let file = Layout::settings_file(root);
    Settings::update(
        &file,
        "No se pudo guardar el directorio de datos.",
        |settings| {
            if let Some(path) = &choice {
                Layout::prepare_game_directory(path).map_err(|_| {
            "Elige una carpeta vacía con permiso de escritura en un disco local o una carpeta creada por este launcher."
        })?;
            }
            settings.launcher.data_directory = choice;
            Ok((&*settings).into())
        },
    )
}

#[tauri::command]
pub async fn set_arcade_data_directory(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, LauncherState>,
    reset: bool,
) -> Result<Option<ArcadePreferences>, &'static str> {
    #[cfg(not(windows))]
    {
        let _ = (window, state, reset);
        Err("La selección de carpeta está disponible en Windows.")
    }
    #[cfg(windows)]
    {
        use tauri_plugin_dialog::DialogExt;
        let root = window
            .app_handle()
            .path()
            .app_local_data_dir()
            .map_err(|_| "No se encontró el directorio del launcher.")?;
        let playing = state.playing.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let _playing = playing
                .try_lock()
                .map_err(|_| "Espera a que termine la operación de Jugar.")?;
            let choice = if reset {
                None
            } else {
                let Some(folder) = window
                    .app_handle()
                    .dialog()
                    .file()
                    .set_parent(&window)
                    .set_title(native_text(
                        "Seleccionar directorio de datos",
                        "Select data directory",
                    ))
                    .blocking_pick_folder()
                else {
                    return Ok(None);
                };
                Some(
                    folder
                        .into_path()
                        .map_err(|_| "La carpeta seleccionada no es local.")?,
                )
            };
            save_game_directory(&root, choice).map(Some)
        })
        .await
        .map_err(|_| "No se pudo cambiar el directorio de datos.")?
    }
}

#[tauri::command]
pub async fn save_arcade_preferences(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
    change: ArcadeChange,
) -> Result<ArcadePreferences, &'static str> {
    // Share selection's lock so an overlapping settings write cannot discard this patch.
    let _playing = state
        .playing
        .try_lock()
        .map_err(|_| "Espera a que termine la operación de Jugar.")?;
    let file = settings_file(&app)?;
    if change.java_memory.is_none() && change.java_g1.is_none() {
        return apply(&file, change, None);
    }
    let catalog = state.catalog.lock().await;
    let distribution = &catalog
        .as_ref()
        .ok_or("El catálogo todavía no está disponible.")?
        .distribution;
    apply(&file, change, Some((distribution, java_memory_limit_mib())))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArcadeJava {
    server_id: String,
    range: String,
    suggested_major: u32,
    runtime: JavaStatus,
    configured: bool,
    supports_g1: bool,
    minimum_mib: Option<u32>,
    recommended_mib: Option<u32>,
}

#[derive(Serialize)]
#[serde(tag = "kind", content = "major", rename_all = "camelCase")]
enum JavaStatus {
    Local(u32),
    Managed(u32),
    InstallTemurin(u32),
    Unavailable,
}

#[tauri::command]
pub async fn get_arcade_java(
    app: tauri::AppHandle,
    state: tauri::State<'_, LauncherState>,
) -> Result<ArcadeJava, &'static str> {
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "No se encontró el directorio de datos del launcher.")?;
    let catalog = state.catalog.clone().lock_owned().await;
    tauri::async_runtime::spawn_blocking(move || {
        let settings = read(&Layout::settings_file(&root))?;
        let layout =
            Layout::new(root, &settings).map_err(|_| "Los ajustes del launcher no son válidos.")?;
        let (server_id, version, options) = {
            let server = catalog
                .as_ref()
                .and_then(|loaded| {
                    loaded
                        .distribution
                        .selected_server(settings.selected_server.as_deref())
                })
                .ok_or("El servidor seleccionado no está disponible.")?;
            (
                server.id.clone(),
                server.minecraft_version.clone(),
                server.java_options.clone(),
            )
        };

        drop(catalog);
        let requirement =
            JavaRequirement::from_catalog_or(options.as_ref(), || fetch_java_major(&version))
                .map_err(|_| "No se pudo determinar el requisito de Java del servidor.")?;
        let chosen = settings
            .java_executable
            .get(&server_id)
            .map(PathBuf::as_path);
        let (runtime, supports_g1) =
            match plan_java(&requirement, chosen, &layout.runtime_directory()) {
                Ok(JavaSelection::Local(runtime)) => {
                    (JavaStatus::Local(runtime.major), runtime.supports_g1())
                }
                Ok(JavaSelection::Managed(runtime)) => {
                    (JavaStatus::Managed(runtime.major), runtime.supports_g1())
                }
                Ok(JavaSelection::InstallTemurin(major)) => {
                    (JavaStatus::InstallTemurin(major), major >= 21)
                }
                Err(_) => (JavaStatus::Unavailable, false),
            };
        let ram = options
            .and_then(|options| options.ram)
            .filter(|ram| ram.minimum > 0);
        Ok(ArcadeJava {
            server_id,
            range: requirement.range().to_owned(),
            suggested_major: requirement.suggested_major(),
            runtime,
            configured: chosen.is_some(),
            supports_g1,
            minimum_mib: ram.as_ref().map(|ram| ram.minimum),
            recommended_mib: ram.and_then(|ram| ram.recommended.filter(|&mib| mib >= ram.minimum)),
        })
    })
    .await
    .map_err(|_| "No se pudo comprobar Java para este servidor.")?
}

fn save_java_executable(
    file: &Path,
    distribution: &Distribution,
    server_id: &str,
    choice: Option<&Path>,
) -> Result<(), &'static str> {
    let changed = "El servidor cambió antes de guardar la instalación de Java.";
    let selected = |settings: &Settings| {
        distribution
            .selected_server(settings.selected_server.as_deref())
            .filter(|server| server.id == server_id)
            .ok_or(changed)
    };
    let server = selected(&read(file)?)?;
    let executable = if let Some(path) = choice {
        let requirement = JavaRequirement::from_catalog_or(server.java_options.as_ref(), || {
            fetch_java_major(&server.minecraft_version)
        })
        .map_err(|_| "No se pudo determinar el requisito de Java del servidor.")?;
        let runtime = validate_configured_java(&requirement, path).map_err(
            |_| "Elige java.exe o javaw.exe de una instalación compatible en un disco local.",
        )?;
        Some(runtime.executable)
    } else {
        None
    };
    Settings::update(
        file,
        "No se pudo guardar la instalación de Java.",
        |settings| {
            let id = &selected(settings)?.id;
            if let Some(executable) = executable {
                settings.java_executable.insert(id.clone(), executable);
            } else {
                settings.java_executable.remove(id);
            }
            Ok(())
        },
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JavaExecutableAction {
    Choose,
    Automatic,
}

#[tauri::command]
pub async fn set_arcade_java_executable(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, LauncherState>,
    server_id: String,
    action: JavaExecutableAction,
) -> Result<bool, &'static str> {
    let file = settings_file(window.app_handle())?;
    let playing = state.playing.clone();
    let catalog = state.catalog.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _playing = playing
            .try_lock()
            .map_err(|_| "Espera a que termine la operación de Jugar.")?;
        let choice: Option<PathBuf> = match action {
            JavaExecutableAction::Automatic => None,
            JavaExecutableAction::Choose => {
                #[cfg(not(windows))]
                return Err("La selección de ejecutable está disponible en Windows.");
                #[cfg(windows)]
                {
                    use tauri_plugin_dialog::DialogExt;
                    let picked = window
                        .app_handle()
                        .dialog()
                        .file()
                        .set_parent(&window)
                        .set_title(native_text(
                            "Elegir ejecutable de Java",
                            "Choose Java executable",
                        ))
                        .add_filter(
                            native_text("Ejecutable de Java", "Java executable"),
                            &["exe"],
                        )
                        .blocking_pick_file();
                    let Some(picked) = picked else {
                        return Ok(false);
                    };
                    Some(
                        picked
                            .into_path()
                            .map_err(|_| "El archivo seleccionado no es local.")?,
                    )
                }
            }
        };
        let catalog = catalog.blocking_lock();
        let distribution = &catalog
            .as_ref()
            .ok_or("El catálogo todavía no está disponible.")?
            .distribution;
        save_java_executable(&file, distribution, &server_id, choice.as_deref())?;
        Ok(true)
    })
    .await
    .map_err(|_| "No se pudo cambiar la instalación de Java.")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn game_directory_switch_preserves_files_and_respects_detached_game_lock() {
        use std::fs;
        let profile = tempfile::tempdir().unwrap();
        let root = profile.path();
        let file = Layout::settings_file(root);
        let data = root.join("Juego QA");
        fs::create_dir(&data).unwrap();
        let original = root.join("game/instances/test/saves");
        fs::create_dir_all(&original).unwrap();
        fs::write(original.join("world"), b"keep").unwrap();
        let mut settings = Settings::default();
        settings.game.width = 1440;
        settings.write(&file).unwrap();
        let before = fs::read(&file).unwrap();
        for invalid in [
            PathBuf::from("relative"),
            file.clone(),
            original.clone(),
            root.join("missing"),
        ] {
            assert!(save_game_directory(root, Some(invalid)).is_err());
        }
        let game = detached::reserve_game(root).unwrap();
        assert!(save_game_directory(root, Some(data.clone())).is_err());
        assert!(fs::read_dir(&data).unwrap().next().is_none());
        drop(game);
        assert_eq!(fs::read(&file).unwrap(), before);
        let saved = save_game_directory(root, Some(data.clone())).unwrap();
        assert_eq!(saved.data_directory_name.as_deref(), Some("Juego QA"));
        assert_eq!(saved.game.width, 1440);
        let layout = Layout::new(root.to_owned(), &read(&file).unwrap()).unwrap();
        assert_eq!(layout.runtime_directory(), root.join("runtimes"));
        let mods = layout
            .create_instance_content_dir("test", InstanceContent::Mods)
            .unwrap();
        assert_eq!(mods, data.join("instances/test/mods"));
        fs::write(mods.join("test.jar"), b"mod").unwrap();
        assert!(
            save_game_directory(root, None)
                .unwrap()
                .data_directory_name
                .is_none()
        );
        assert_eq!(fs::read(&file).unwrap(), before);
        save_game_directory(root, Some(data)).unwrap();
        assert_eq!(fs::read(original.join("world")).unwrap(), b"keep");
        assert_eq!(fs::read(mods.join("test.jar")).unwrap(), b"mod");
    }

    #[test]
    fn g1_patch_rejects_arbitrary_arguments_and_preserves_other_servers() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let distribution = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let server = &distribution.servers[0].id;
        let baseline = Settings {
            java_g1: BTreeMap::from([(
                "other".into(),
                JavaG1 {
                    pause_millis: 100,
                    reserve_percent: 10,
                },
            )]),
            ..Default::default()
        };
        baseline.write(&file).unwrap();
        let original = std::fs::read(&file).unwrap();
        let patch = |id: &str, values| {
            serde_json::json!({
                "width": 1800,
                "javaG1": { "serverId": id, "preference": values }
            })
        };
        let manual = |pause, reserve| {
            serde_json::json!({
                "mode": "g1", "settings": { "pause_millis": pause, "reserve_percent": reserve }
            })
        };
        for (id, values) in [
            ("other", manual(50, 20)),
            (server.as_str(), manual(0, 20)),
            (server.as_str(), manual(50, 51)),
        ] {
            let change = serde_json::from_value(patch(id, values)).unwrap();
            assert!(apply(&file, change, Some((&distribution, None))).is_err());
            assert_eq!(std::fs::read(&file).unwrap(), original);
        }
        let mut unsupported = manual(50, 20);
        unsupported["settings"]["arguments"] = serde_json::json!(["unexpected"]);
        assert!(serde_json::from_value::<ArcadeChange>(patch(server, unsupported)).is_err());
        let change = serde_json::from_value(patch(server, manual(50, 20))).unwrap();
        apply(&file, change, Some((&distribution, None))).unwrap();
        let saved = read(&file).unwrap();
        assert_eq!(saved.game.width, 1800);
        assert_eq!(
            saved.java_g1[server],
            JavaG1 {
                pause_millis: 50,
                reserve_percent: 20
            }
        );
        let reset = serde_json::from_value(patch(server, serde_json::json!({"mode": "automatic"})))
            .unwrap();
        apply(&file, reset, Some((&distribution, None))).unwrap();
        assert_eq!(read(&file).unwrap().java_g1, baseline.java_g1);
    }

    #[cfg(windows)]
    #[test]
    fn java_executable_override_is_local_compatible_and_bound_to_selected_server() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let make_java = |version, arch: &str| {
            let home = folder.path().join(format!("jdk-{version}-{arch}"));
            std::fs::create_dir_all(home.join("bin")).unwrap();
            std::fs::write(
                home.join("release"),
                format!(
                    "JAVA_VERSION=\"{version}.0.1\"\nOS_NAME=\"Windows\"\nOS_ARCH=\"{arch}\"\n"
                ),
            )
            .unwrap();
            for name in ["java.exe", "javaw.exe", "other.exe"] {
                std::fs::write(home.join("bin").join(name), b"must not execute").unwrap();
            }
            home.join("bin")
        };
        let matching = make_java(21, std::env::consts::ARCH);
        let incompatible = make_java(25, std::env::consts::ARCH);
        let wrong_arch = make_java(21, "invalid-target");
        let distribution = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let id = &distribution.servers[0].id;
        let before = Settings {
            java_executable: BTreeMap::from([("otro".into(), incompatible.join("java.exe"))]),
            ..Default::default()
        };
        before.write(&file).unwrap();
        let original = std::fs::read(&file).unwrap();
        for (id, input) in [
            ("otro", matching.join("javaw.exe")),
            (id.as_str(), matching.join("other.exe")),
            (id.as_str(), incompatible.join("java.exe")),
            (id.as_str(), wrong_arch.join("java.exe")),
            (
                id.as_str(),
                PathBuf::from(r"\offline.invalidjreinjava.exe"),
            ),
        ] {
            assert!(save_java_executable(&file, &distribution, id, Some(&input)).is_err());
            assert_eq!(std::fs::read(&file).unwrap(), original);
        }
        save_java_executable(&file, &distribution, id, Some(&matching.join("javaw.exe"))).unwrap();
        let after = read(&file).unwrap();
        assert_eq!(
            after.java_executable[id],
            matching.join("java.exe").canonicalize().unwrap()
        );
        assert_eq!(
            after.java_executable["otro"],
            before.java_executable["otro"]
        );
        std::fs::remove_file(matching.join("java.exe")).unwrap();
        let requirement =
            JavaRequirement::from_catalog(distribution.servers[0].java_options.as_ref(), 21)
                .unwrap();
        assert!(
            plan_java(
                &requirement,
                Some(&after.java_executable[id]),
                folder.path()
            )
            .is_err()
        );
        save_java_executable(&file, &distribution, id, None).unwrap();
        assert_eq!(read(&file).unwrap(), before);
    }

    #[test]
    fn persists_arcade_patch_without_touching_other_settings() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let mut expected = Settings {
            selected_server: Some("qa".into()),
            game: GameSettings {
                auto_connect: false,
                ..Default::default()
            },
            ..Default::default()
        };
        expected.write(&file).unwrap();
        for theme in ["creeper", "nether", "ender", "overworld"] {
            let change: ArcadeChange =
                serde_json::from_value(serde_json::json!({ "theme": theme })).unwrap();
            expected.launcher.theme = change.theme.unwrap();
            apply(&file, change, None).unwrap();
            assert_eq!(read(&file).unwrap(), expected);
        }
        assert!(!expected.launcher.allow_prerelease);
        let change = serde_json::from_str(r#"{"allowPrerelease":true}"#).unwrap();
        assert!(apply(&file, change, None).unwrap().allow_prerelease);
        expected.launcher.allow_prerelease = true;
        let change = serde_json::from_str(r#"{"showIntro":false}"#).unwrap();
        apply(&file, change, None).unwrap();
        expected.launcher.show_intro = false;
        assert_eq!(read(&file).unwrap(), expected);
        let change = serde_json::from_str(r#"{"width":1440,"fullscreen":true}"#).unwrap();
        apply(&file, change, None).unwrap();
        expected.game.width = 1440;
        expected.game.fullscreen = true;
        assert_eq!(read(&file).unwrap(), expected);
        assert!(
            apply(
                &file,
                serde_json::from_str(r#"{"height":0}"#).unwrap(),
                None
            )
            .is_err()
        );
        assert_eq!(read(&file).unwrap(), expected);
        assert!(serde_json::from_str::<ArcadeChange>(r#"{"theme":"missing"}"#).is_err());
        assert!(serde_json::from_str::<ArcadeChange>(r#"{"path":"external"}"#).is_err());
        std::fs::write(&file, "invalid").unwrap();
        assert!(
            apply(
                &file,
                serde_json::from_str(r#"{"showIntro":true}"#).unwrap(),
                None
            )
            .is_err()
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "invalid");
    }

    #[test]
    fn heap_patch_is_atomic_and_bound_to_the_selected_server() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let mut distribution = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let mut secondary = serde_json::from_slice::<serde_json::Value>(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap()["servers"][0]
            .clone();
        secondary["id"] = "secondary".into();
        secondary["mainServer"] = false.into();
        distribution
            .servers
            .push(serde_json::from_value(secondary).unwrap());
        let primary = &distribution.servers[0].id;
        let settings = Settings {
            java_memory: BTreeMap::from([(
                "secondary".into(),
                JavaMemory {
                    initial_mib: 2048,
                    maximum_mib: 3072,
                },
            )]),
            ..Default::default()
        };
        settings.write(&file).unwrap();
        let catalog = Some((&distribution, Some(8192)));
        let patch = |id: &str, preference: serde_json::Value| {
            serde_json::from_value(serde_json::json!({
                "width": 1600,
                "javaMemory": { "serverId": id, "preference": preference }
            }))
            .unwrap()
        };
        let manual = |initial, maximum| {
            serde_json::json!({
                "mode": "manual", "limits": {"initial_mib": initial, "maximum_mib": maximum}
            })
        };
        let before = std::fs::read(&file).unwrap();
        for (id, change) in [
            ("secondary", manual(2048, 4096)),
            (primary.as_str(), manual(1024, 4096)),
            (primary.as_str(), manual(4096, 2048)),
            (primary.as_str(), manual(2048, 8193)),
        ] {
            assert!(apply(&file, patch(id, change), catalog).is_err());
            assert_eq!(std::fs::read(&file).unwrap(), before);
        }
        apply(&file, patch(primary, manual(2048, 4096)), catalog).unwrap();
        let saved = read(&file).unwrap();
        assert_eq!(saved.game.width, 1600);
        assert_eq!(saved.java_memory[primary].maximum_mib, 4096);
        assert_eq!(
            saved.java_memory["secondary"],
            settings.java_memory["secondary"]
        );
        apply(
            &file,
            patch(primary, serde_json::json!({"mode":"automatic"})),
            catalog,
        )
        .unwrap();
        assert_eq!(read(&file).unwrap().java_memory, settings.java_memory);
    }
}
