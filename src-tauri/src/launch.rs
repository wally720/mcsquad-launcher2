use crate::{
    distribution::{Module, ModuleType, Server, checked_component},
    java::JavaRuntime,
    layout::Layout,
    mojang::{ArgumentValue, ManifestArgument, VersionMetadata, matches_host_rules, matches_rules},
    settings::{GameSettings, JavaG1, JavaMemory},
    storage::write_atomically,
};
use serde::Deserialize;
use std::io::Write as _;
use std::{
    collections::{BTreeMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
};

mod staging;
pub use staging::{LaunchStaging, recover_launch_staging};

const NEOFORGE_MAIN: &str = "cpw.mods.bootstraplauncher.BootstrapLauncher";

#[derive(Debug)]
pub struct NeoForgePaths {
    pub classpath: Vec<PathBuf>,
    pub module_path: Vec<PathBuf>,
    pub main_class: &'static str,
    loader_version: String,
    loader_jvm: Vec<serde_json::Value>,
    loader_game: Vec<ManifestArgument>,
}

pub struct NeoForgeLaunchPlan {
    pub paths: NeoForgePaths,
    pub jvm: Vec<String>,
    pub mods: Option<NeoForgeMods>,
    _natives: tempfile::TempDir,
}

#[derive(Debug)]
pub struct IncompatibleJavaG1;

impl std::fmt::Display for IncompatibleJavaG1 {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("G1 profile conflicts with the Java runtime or pack")
    }
}

impl std::error::Error for IncompatibleJavaG1 {}

impl NeoForgeLaunchPlan {
    /// Run on a worker that owns the plan until Java exits.
    /// The caller must provide an access-restricted staging directory for session arguments.
    pub fn run_supervised(
        &self,
        runtime: &JavaRuntime,
        instance: &Path,
        private_staging: &Path,
        game_args: &GameArguments,
    ) -> io::Result<ExitStatus> {
        JavaInvocation::new(
            &runtime.executable,
            instance,
            private_staging,
            &self.jvm,
            game_args,
        )?
        .wait()
    }

    /// When capture is enabled the callback must drain stdout concurrently until Java exits.
    pub fn run_with_started(
        &self,
        runtime: &JavaRuntime,
        instance: &Path,
        staging: &LaunchStaging,
        game_args: &GameArguments,
        capture_output: bool,
        started: impl FnOnce(Option<std::process::ChildStdout>),
    ) -> io::Result<ExitStatus> {
        JavaInvocation::new(
            &runtime.executable,
            instance,
            staging.path(),
            &self.jvm,
            game_args,
        )?
        .wait_with_started(staging.child_input()?, capture_output, started)
    }
}

/// Assemble the launch inputs after repair, before requesting an account session.
pub fn plan_neoforge_launch(
    layout: &Layout,
    server: &Server,
    vanilla: &VersionMetadata,
    optional_mods: &BTreeMap<String, bool>,
    memory: Option<JavaMemory>,
    g1: Option<JavaG1>,
) -> io::Result<NeoForgeLaunchPlan> {
    let paths = plan_neoforge_paths(layout, server, vanilla, optional_mods)?;
    // The modern native library JARs remain on the classpath.
    let natives = tempfile::tempdir()?;
    let mut jvm = paths.launch_args(layout, vanilla, natives.path())?;
    if let Some(memory) = memory {
        add_java_memory(&mut jvm, memory);
    }
    if let Some(g1) = g1 {
        add_java_g1(&mut jvm, g1)?;
    }
    let mods = write_neoforge_mods(layout, server, optional_mods)?;
    Ok(NeoForgeLaunchPlan {
        paths,
        jvm,
        mods,
        _natives: natives,
    })
}

fn add_java_memory(jvm: &mut Vec<String>, memory: JavaMemory) {
    // Keep heap flags before the main class and after any defaults supplied by the loader.
    let main_class = jvm.len() - 1;
    jvm.splice(
        main_class..main_class,
        [
            format!("-Xms{}m", memory.initial_mib),
            format!("-Xmx{}m", memory.maximum_mib),
        ],
    );
}

fn add_java_g1(jvm: &mut Vec<String>, g1: JavaG1) -> io::Result<()> {
    if !g1.is_valid() {
        return Err(invalid("G1 tuning is outside the supported limits"));
    }
    let main_class = jvm.len() - 1;
    if jvm[..main_class].iter().any(|arg| {
        matches!(
            arg.as_str(),
            "-XX:-UseG1GC"
                | "-XX:+UseSerialGC"
                | "-XX:+UseParallelGC"
                | "-XX:+UseParallelOldGC"
                | "-XX:+UseConcMarkSweepGC"
                | "-XX:+UseZGC"
                | "-XX:+UseShenandoahGC"
                | "-XX:+UseEpsilonGC"
        )
    }) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            IncompatibleJavaG1,
        ));
    }
    jvm.splice(
        main_class..main_class,
        [
            "-XX:+UseG1GC".to_owned(),
            format!("-XX:MaxGCPauseMillis={}", g1.pause_millis),
            format!("-XX:G1ReservePercent={}", g1.reserve_percent),
        ],
    );
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoaderManifest {
    id: String,
    inherits_from: String,
    main_class: String,
    arguments: LoaderArguments,
}

#[derive(Deserialize)]
struct LoaderArguments {
    jvm: Vec<serde_json::Value>,
    #[serde(default)]
    game: Vec<ManifestArgument>,
}

/// Resolve paths for the modern hosted NeoForge format used by the current catalog.
/// This does not execute Java, read account data or construct authentication arguments.
pub fn plan_neoforge_paths(
    layout: &Layout,
    server: &Server,
    vanilla: &VersionMetadata,
    optional_mods: &BTreeMap<String, bool>,
) -> io::Result<NeoForgePaths> {
    if vanilla.id != server.minecraft_version {
        return Err(invalid("base Minecraft metadata does not match the server"));
    }
    let mut hosted = server
        .modules
        .iter()
        .filter(|module| module.kind == ModuleType::ForgeHosted);
    let loader = hosted
        .next()
        .ok_or_else(|| invalid("server has no hosted loader"))?;
    if hosted.next().is_some() {
        return Err(invalid("server has more than one hosted loader"));
    }
    let mut manifests = loader
        .sub_modules
        .iter()
        .filter(|module| module.kind == ModuleType::VersionManifest);
    let manifest = manifests
        .next()
        .ok_or_else(|| invalid("hosted loader manifest missing"))?;
    if manifests.next().is_some() {
        return Err(invalid("ambiguous hosted loader manifest"));
    }
    let file = layout.artifact_file_for_write(&server.id, manifest)?;
    let metadata: LoaderManifest = serde_json::from_slice(&fs::read(file)?)
        .map_err(|_| invalid("invalid hosted loader manifest"))?;
    if metadata
        .id
        .strip_prefix("neoforge-")
        .unwrap_or(&metadata.id)
        != manifest.id
        || metadata.inherits_from != vanilla.id
        || metadata.main_class != NEOFORGE_MAIN
    {
        return Err(invalid("unsupported hosted loader identity"));
    }
    let module_path = neoforge_module_path(layout, &metadata.arguments.jvm)?;

    let mut paths = Vec::new();
    let mut excluded = HashSet::new();
    for library in &vanilla.libraries {
        if matches_host_rules(library.rules.as_deref())?
            && native_matches(&library.name)
            && let Some(file) = &library.downloads.artifact
        {
            let path = layout.common_file_for_write(&format!("libraries/{}", file.path))?;
            add_classpath(&mut paths, &library.name, path)?;
        }
    }
    for module in selected_modules(&server.modules, optional_mods) {
        if matches!(module.kind, ModuleType::ForgeHosted | ModuleType::Library) {
            let path = layout.artifact_file_for_write(&server.id, module)?;
            if module.includes_in_classpath() {
                add_classpath(&mut paths, &module.id, path)?;
            } else {
                excluded.insert(path);
            }
        }
    }
    // The vanilla client JAR is intentionally not included for modern NeoForge.
    let classpath: Vec<PathBuf> = paths
        .into_iter()
        .map(|(_, path)| path)
        .filter(|path| !excluded.contains(path) && !module_path.contains(path))
        .collect();
    for path in classpath.iter().chain(&module_path) {
        if !path.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "missing launch library; prepare the game first",
            ));
        }
    }
    Ok(NeoForgePaths {
        classpath,
        module_path,
        main_class: NEOFORGE_MAIN,
        loader_version: metadata.id,
        loader_jvm: metadata.arguments.jvm,
        loader_game: metadata.arguments.game,
    })
}

impl NeoForgePaths {
    /// Prepare JVM arguments for Java's --dry-run (loads the main class without running it).
    /// This intentionally provides no game arguments and has no authentication inputs.
    pub fn dry_run_args(
        &self,
        layout: &Layout,
        vanilla: &VersionMetadata,
        native_directory: &std::path::Path,
    ) -> io::Result<Vec<String>> {
        let mut args = self.launch_args(layout, vanilla, native_directory)?;
        args.insert(0, "--dry-run".into());
        Ok(args)
    }

    /// Build the JVM options and main class without game arguments or credentials.
    pub fn launch_args(
        &self,
        layout: &Layout,
        vanilla: &VersionMetadata,
        native_directory: &std::path::Path,
    ) -> io::Result<Vec<String>> {
        if !native_directory.is_absolute() || !native_directory.is_dir() {
            return Err(invalid(
                "native working directory must be an absolute directory",
            ));
        }
        let libraries = layout.common_file_for_write("libraries/placeholder.jar")?;
        let libraries = libraries
            .parent()
            .ok_or_else(|| invalid("invalid library directory"))?;
        let separator = if cfg!(windows) { ";" } else { ":" };
        let classpath = java_path_list(&self.classpath, separator)?;
        let module_path = java_path_list(&self.module_path, separator)?;
        let values = [
            ("natives_directory", utf8_path(native_directory)?),
            ("launcher_name", "MCSquad Launcher"),
            ("launcher_version", env!("CARGO_PKG_VERSION")),
            ("classpath", classpath.as_str()),
            ("classpath_separator", separator),
            ("version_name", self.loader_version.as_str()),
            ("library_directory", utf8_path(libraries)?),
        ];
        let mut args = Vec::new();
        for argument in &vanilla.arguments.jvm {
            match argument {
                ManifestArgument::Literal(value) => args.push(expand(value, &values)?),
                ManifestArgument::Conditional { rules, value }
                    if matches_host_rules(Some(rules))? =>
                {
                    match value {
                        ArgumentValue::One(value) => args.push(expand(value, &values)?),
                        ArgumentValue::Many(items) => {
                            for value in items {
                                args.push(expand(value, &values)?);
                            }
                        }
                    }
                }
                ManifestArgument::Conditional { .. } => {}
            }
        }
        if let Some(logging) = &vanilla.logging {
            crate::distribution::checked_component(&logging.client.file.id)
                .map_err(|_| invalid("invalid logging configuration identifier"))?;
            let path = layout
                .common_file_for_write(&format!("assets/log_configs/{}", logging.client.file.id))?;
            if !path.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "logging configuration was not prepared",
                ));
            }
            args.push(expand(
                &logging.client.argument,
                &[("path", utf8_path(&path)?)],
            )?);
        }
        let mut rest = self.loader_jvm.iter();
        while let Some(argument) = rest.next() {
            let text = argument
                .as_str()
                .ok_or_else(|| invalid("unsupported conditional loader JVM argument"))?;
            if matches!(text, "-p" | "--module-path") {
                rest.next()
                    .ok_or_else(|| invalid("loader module path value missing"))?;
                args.push("--module-path".into());
                args.push(module_path.clone());
            } else {
                args.push(expand(text, &values)?);
            }
        }
        args.push(self.main_class.into());
        Ok(args)
    }
}

fn utf8_path(path: &std::path::Path) -> io::Result<&str> {
    path.to_str()
        .ok_or_else(|| invalid("Java path is not UTF-8"))
}

fn java_path_list(paths: &[PathBuf], separator: &str) -> io::Result<String> {
    let values: Vec<_> = paths
        .iter()
        .map(|path| {
            utf8_path(path).and_then(|value| {
                if value.contains(separator) {
                    Err(invalid("Java path contains the list separator"))
                } else {
                    Ok(value)
                }
            })
        })
        .collect::<io::Result<_>>()?;
    Ok(values.join(separator))
}

fn expand(mut raw: &str, values: &[(&str, &str)]) -> io::Result<String> {
    let mut expanded = String::new();
    while let Some((literal, variable)) = raw.split_once("${") {
        expanded.push_str(literal);
        let (key, rest) = variable
            .split_once('}')
            .ok_or_else(|| invalid("unterminated Java argument placeholder"))?;
        let value = values
            .iter()
            .find_map(|(name, value)| (*name == key).then_some(*value))
            .ok_or_else(|| invalid("unknown Java argument placeholder"))?;
        expanded.push_str(value);
        raw = rest;
    }
    expanded.push_str(raw);
    Ok(expanded)
}

/// Authenticated Minecraft profile supplied by the account subsystem. Not Debug or Serializable.
pub struct MinecraftIdentity<'a> {
    pub username: &'a str,
    pub uuid: &'a str,
    pub access_token: &'a str,
    pub client_id: &'a str,
    pub xuid: Option<&'a str>,
}

/// Game arguments contain credentials; do not expose or log them.
pub struct GameArguments(Vec<String>);

impl GameArguments {
    pub fn count(&self) -> usize {
        self.0.len()
    }
}

impl NeoForgePaths {
    pub fn game_arguments(
        &self,
        layout: &Layout,
        server: &Server,
        vanilla: &VersionMetadata,
        settings: &GameSettings,
        identity: &MinecraftIdentity<'_>,
        mods: Option<&NeoForgeMods>,
    ) -> io::Result<GameArguments> {
        if !(3..=16).contains(&identity.username.len())
            || !identity
                .username
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(invalid("invalid Minecraft profile name"));
        }
        let uuid = identity.uuid.replace('-', "");
        if uuid.len() != 32
            || !uuid.bytes().all(|b| b.is_ascii_hexdigit())
            || identity
                .xuid
                .is_some_and(|id| id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()))
            || ![identity.access_token, identity.client_id]
                .iter()
                .all(|value| valid_launch_value(value))
        {
            return Err(invalid("invalid Minecraft account fields"));
        }
        let instance = layout
            .instance_directory(&server.id)
            .map_err(|_| invalid("invalid instance identifier"))?;
        let assets_marker = layout.common_file_for_write("assets/indexes/placeholder.json")?;
        let assets = assets_marker
            .parent()
            .and_then(std::path::Path::parent)
            .ok_or_else(|| invalid("invalid assets directory"))?;
        let width = settings.width.to_string();
        let height = settings.height.to_string();
        let values = [
            ("auth_player_name", identity.username),
            ("auth_uuid", uuid.as_str()),
            ("auth_access_token", identity.access_token),
            ("clientid", identity.client_id),
            ("auth_xuid", identity.xuid.unwrap_or_default()),
            ("version_name", server.id.as_str()),
            (
                "version_type",
                vanilla.version_type.as_deref().unwrap_or("release"),
            ),
            ("user_type", "msa"),
            ("game_directory", utf8_path(&instance)?),
            ("assets_root", utf8_path(assets)?),
            ("assets_index_name", vanilla.asset_index.id.as_str()),
            ("resolution_width", width.as_str()),
            ("resolution_height", height.as_str()),
        ];
        let features: &[&str] = if settings.fullscreen {
            &[]
        } else {
            &["has_custom_resolution"]
        };
        let mut args = Vec::new();
        for value in &vanilla.arguments.game {
            append_game_argument(&mut args, value, features, &values)?;
        }
        if settings.fullscreen {
            args.extend(["--fullscreen".into(), "true".into()]);
        }
        if settings.auto_connect && server.autoconnect {
            if !valid_launch_value(&server.address)
                || server
                    .address
                    .bytes()
                    .any(|byte| byte.is_ascii_whitespace())
            {
                return Err(invalid("invalid server address"));
            }
            args.extend(["--quickPlayMultiplayer".into(), server.address.clone()]);
        }
        for value in &self.loader_game {
            append_game_argument(&mut args, value, features, &values)?;
        }
        if let Some(mods) = mods {
            args.extend([
                "--fml.mavenRoots".into(),
                utf8_path(&mods.maven_root)?.into(),
                "--fml.modLists".into(),
                utf8_path(&mods.list)?.into(),
            ]);
        }
        Ok(GameArguments(args))
    }
}

fn valid_launch_value(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with(['-', '@'])
        && value.bytes().all(|byte| byte.is_ascii_graphic())
}

fn append_game_argument(
    args: &mut Vec<String>,
    argument: &ManifestArgument,
    features: &[&str],
    values: &[(&str, &str)],
) -> io::Result<()> {
    match argument {
        ManifestArgument::Literal(text) => args.push(expand(text, values)?),
        ManifestArgument::Conditional { rules, value } if matches_rules(Some(rules), features)? => {
            match value {
                ArgumentValue::One(text) => args.push(expand(text, values)?),
                ArgumentValue::Many(items) => {
                    for item in items {
                        args.push(expand(item, values)?);
                    }
                }
            }
        }
        ManifestArgument::Conditional { .. } => {}
    }
    Ok(())
}

/// Verify the complete argument file without executing the game. A private temporary
/// file prevents game credentials from appearing in the process command line.
pub fn verify_java_arguments(
    runtime: &JavaRuntime,
    instance: &std::path::Path,
    private_staging: &std::path::Path,
    probe_args: &[String],
    game_args: &GameArguments,
) -> io::Result<std::process::ExitStatus> {
    if probe_args.first().map(String::as_str) != Some("--dry-run") {
        return Err(invalid("argument verification requires Java dry-run"));
    }
    JavaInvocation::new(
        &runtime.executable,
        instance,
        private_staging,
        probe_args,
        game_args,
    )?
    .wait()
}

struct JavaInvocation {
    command: Command,
    _args: tempfile::NamedTempFile,
}

impl JavaInvocation {
    fn new(
        executable: &Path,
        instance: &Path,
        private_staging: &Path,
        jvm: &[String],
        game: &GameArguments,
    ) -> io::Result<Self> {
        let args = argument_file(private_staging, jvm.iter().chain(&game.0))?;
        let mut reference = std::ffi::OsString::from("@");
        reference.push(args.path());
        let mut command = Command::new(executable);
        command
            .current_dir(instance)
            .env_remove("JDK_JAVA_OPTIONS")
            .env_remove("JAVA_TOOL_OPTIONS")
            .env_remove("_JAVA_OPTIONS")
            .arg(reference)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        Ok(Self {
            command,
            _args: args,
        })
    }

    fn wait(mut self) -> io::Result<ExitStatus> {
        self.command.status()
    }

    fn wait_with_started(
        mut self,
        lease: fs::File,
        capture_output: bool,
        started: impl FnOnce(Option<std::process::ChildStdout>),
    ) -> io::Result<ExitStatus> {
        self.command.stdin(Stdio::from(lease));
        if capture_output {
            self.command.stdout(Stdio::piped());
        }
        let mut child = self.command.spawn()?;
        started(child.stdout.take());
        child.wait()
    }
}

fn argument_file<'a>(
    directory: &std::path::Path,
    values: impl IntoIterator<Item = &'a String>,
) -> io::Result<tempfile::NamedTempFile> {
    let mut file = tempfile::Builder::new()
        .prefix(staging::ARGS_PREFIX)
        .tempfile_in(directory)?;
    for value in values {
        if value.chars().any(char::is_control) {
            return Err(invalid("control character in Java argument"));
        }
        file.write_all(b"\"")?;
        for char in value.chars() {
            if matches!(char, '\\' | '"') {
                file.write_all(b"\\")?;
            }
            write!(file, "{char}")?;
        }
        file.write_all(b"\"\n")?;
    }
    file.flush()?;
    Ok(file)
}

pub(crate) fn selected_modules<'a>(
    modules: &'a [Module],
    optional: &BTreeMap<String, bool>,
) -> Vec<&'a Module> {
    let mut pending: Vec<_> = modules.iter().rev().collect();
    let mut selected = Vec::new();
    while let Some(module) = pending.pop() {
        if module.is_required()
            || optional
                .get(&module.id)
                .copied()
                .unwrap_or_else(|| module.is_enabled_by_default())
        {
            selected.push(module);
            pending.extend(module.sub_modules.iter().rev());
        }
    }
    selected
}

pub struct NeoForgeMods {
    pub maven_root: PathBuf,
    pub list: PathBuf,
    pub count: usize,
}

/// Materialize the selected shared Forge mods without modifying user mods or config files.
pub fn write_neoforge_mods(
    layout: &Layout,
    server: &Server,
    optional: &BTreeMap<String, bool>,
) -> io::Result<Option<NeoForgeMods>> {
    let mut coordinates = Vec::new();
    let mut unique = HashSet::new();
    for module in selected_modules(&server.modules, optional) {
        if module.kind != ModuleType::ForgeMod {
            continue;
        }
        let file = layout.artifact_file_for_write(&server.id, module)?;
        if !file.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "selected mod has not been installed",
            ));
        }
        let coordinate = module.id.strip_suffix("@jar").unwrap_or(&module.id);
        let parts = coordinate.split(':').collect::<Vec<_>>();
        if !(3..=4).contains(&parts.len())
            || parts
                .iter()
                .any(|value| value.contains('@') || checked_component(value).is_err())
            || !unique.insert(coordinate)
        {
            return Err(invalid("invalid or duplicate NeoForge mod coordinate"));
        }
        coordinates.push(coordinate);
    }
    if coordinates.is_empty() {
        return Ok(None);
    }
    let list = layout.instance_file_for_write(&server.id, ".mcsquad-neoforge-mods.list")?;
    let placeholder = layout.common_file_for_write("modstore/placeholder.jar")?;
    let maven_root = placeholder
        .parent()
        .ok_or_else(|| invalid("invalid modstore root"))?
        .to_path_buf();
    write_atomically(&list, coordinates.join("\n").as_bytes())?;
    Ok(Some(NeoForgeMods {
        maven_root,
        list,
        count: coordinates.len(),
    }))
}

fn neoforge_module_path(
    layout: &Layout,
    arguments: &[serde_json::Value],
) -> io::Result<Vec<PathBuf>> {
    let mut lists = arguments
        .windows(2)
        .filter(|items| matches!(items[0].as_str(), Some("-p" | "--module-path")));
    let list = lists
        .next()
        .and_then(|items| items[1].as_str())
        .ok_or_else(|| invalid("loader module path missing"))?;
    if lists.next().is_some() {
        return Err(invalid("duplicate loader module path"));
    }
    list.split("${classpath_separator}")
        .map(|token| {
            let relative = token
                .strip_prefix("${library_directory}/")
                .filter(|path| path.ends_with(".jar") && !path.contains('$'))
                .ok_or_else(|| invalid("invalid module path entry"))?;
            layout.common_file_for_write(&format!("libraries/{relative}"))
        })
        .collect()
}

fn add_classpath(paths: &mut Vec<(String, PathBuf)>, id: &str, path: PathBuf) -> io::Result<()> {
    if path.extension().and_then(|extension| extension.to_str()) != Some("jar") {
        return Ok(());
    }
    let raw = id.split_once('@').map_or(id, |(coordinate, _)| coordinate);
    let parts: Vec<_> = raw.split(':').collect();
    let key = match parts.as_slice() {
        [group, artifact, _] => format!("{group}:{artifact}"),
        [group, artifact, _, classifier] => format!("{group}:{artifact}:{classifier}"),
        _ => return Err(invalid("unsupported classpath coordinate")),
    };
    if let Some((_, existing)) = paths.iter_mut().find(|(candidate, _)| *candidate == key) {
        *existing = path;
    } else {
        paths.push((key, path));
    }
    Ok(())
}

fn native_matches(name: &str) -> bool {
    let arch = std::env::consts::ARCH;
    let Some(classifier) = name.split(':').nth(3) else {
        return true;
    };
    if classifier.ends_with("-arm64") || classifier.ends_with("-aarch_64") {
        return arch == "aarch64";
    }
    if classifier.ends_with("-x86") {
        return arch == "x86";
    }
    if classifier.starts_with("natives-") || matches!(classifier, "linux-x86_64" | "osx-x86_64") {
        return arch == "x86_64";
    }
    true
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classpath_keeps_loader_override_order_and_separates_native_classifiers() {
        let mut paths = Vec::new();
        add_classpath(&mut paths, "qa:shared:1", PathBuf::from("old.jar")).unwrap();
        add_classpath(&mut paths, "qa:other:1", PathBuf::from("other.jar")).unwrap();
        add_classpath(&mut paths, "qa:shared:2", PathBuf::from("new.jar")).unwrap();
        add_classpath(
            &mut paths,
            "qa:shared:2:natives-windows",
            PathBuf::from("native.jar"),
        )
        .unwrap();
        assert_eq!(
            paths
                .iter()
                .map(|(_, path)| path.to_str().unwrap())
                .collect::<Vec<_>>(),
            ["new.jar", "other.jar", "native.jar"]
        );
    }

    #[test]
    fn module_paths_only_expand_the_library_placeholder_inside_common_data() {
        let root = tempfile::tempdir().unwrap();
        let layout = Layout::new(
            root.path().to_path_buf(),
            &crate::settings::Settings::default(),
        )
        .unwrap();
        let valid = serde_json::json!([
            "-p",
            "${library_directory}/a.jar${classpath_separator}${library_directory}/b.jar"
        ]);
        let resolved = neoforge_module_path(&layout, valid.as_array().unwrap()).unwrap();
        assert!(resolved[0].ends_with("common/libraries/a.jar"));
        assert!(resolved[1].ends_with("common/libraries/b.jar"));
        let invalid_args = serde_json::json!(["-p", "${library_directory}/../other.jar"]);
        assert!(neoforge_module_path(&layout, invalid_args.as_array().unwrap()).is_err());
    }

    #[test]
    fn stages_a_credential_free_neoforge_launch_plan() {
        let root = tempfile::tempdir().unwrap();
        let layout = Layout::new(root.path().to_path_buf(), &Default::default()).unwrap();
        let mut distro = crate::distribution::Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let server = distro.servers.first_mut().unwrap();
        server
            .modules
            .retain(|module| module.kind == ModuleType::ForgeHosted);
        let loader = &mut server.modules[0];
        loader
            .sub_modules
            .retain(|module| module.kind == ModuleType::VersionManifest);
        let manifest = &loader.sub_modules[0];
        for module in [&*loader, manifest] {
            let path = layout.artifact_file(&server.id, module).unwrap();
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"fixture").unwrap();
        }
        let library = layout
            .common_file_for_write("libraries/qa-module.jar")
            .unwrap();
        fs::create_dir_all(library.parent().unwrap()).unwrap();
        fs::write(&library, b"fixture").unwrap();
        fs::write(
            layout.artifact_file(&server.id, manifest).unwrap(),
            serde_json::to_vec(&serde_json::json!({
                "id": format!("neoforge-{}",manifest.id),
                "inheritsFrom": server.minecraft_version,
                "mainClass": NEOFORGE_MAIN,
                "arguments": { "jvm": ["-p", "${library_directory}/qa-module.jar"], "game": [] }
            }))
            .unwrap(),
        )
        .unwrap();
        let vanilla = serde_json::from_value(serde_json::json!({
            "id": server.minecraft_version,
            "javaVersion": { "component": "java", "majorVersion": 21 },
            "downloads": { "client": { "sha1": "", "size": 0, "url": "" } },
            "libraries": [],
            "assetIndex": { "id": "17", "sha1": "", "size": 0, "url": "" },
            "arguments": { "jvm": ["-Djava.library.path=${natives_directory}"] }
        }))
        .unwrap();
        let unmanaged =
            plan_neoforge_launch(&layout, server, &vanilla, &BTreeMap::new(), None, None).unwrap();
        assert!(
            !unmanaged
                .jvm
                .iter()
                .any(|arg| arg.starts_with("-Xms") || arg.starts_with("-Xmx"))
        );
        drop(unmanaged);
        let heap = crate::settings::Settings::default()
            .resolve_memory(server, 6144)
            .unwrap();
        let automatic = plan_neoforge_launch(
            &layout,
            server,
            &vanilla,
            &BTreeMap::new(),
            Some(heap),
            None,
        )
        .unwrap();
        assert_eq!(
            &automatic.jvm[automatic.jvm.len() - 3..],
            ["-Xms4096m", "-Xmx4096m", NEOFORGE_MAIN]
        );
        drop(automatic);
        let plan = plan_neoforge_launch(
            &layout,
            server,
            &vanilla,
            &BTreeMap::new(),
            Some(JavaMemory {
                initial_mib: 2048,
                maximum_mib: 4096,
            }),
            None,
        )
        .unwrap();
        assert_eq!(
            &plan.jvm[plan.jvm.len() - 3..],
            ["-Xms2048m", "-Xmx4096m", NEOFORGE_MAIN]
        );
        assert_eq!(plan.jvm.last().map(String::as_str), Some(NEOFORGE_MAIN));
        assert_eq!(plan.paths.module_path, [library]);
        assert!(!plan.jvm.iter().any(|arg| arg == "--dry-run"));
        let native = plan._natives.path().to_path_buf();
        assert!(native.is_dir());
        assert!(
            plan.jvm
                .iter()
                .any(|arg| arg.ends_with(native.to_str().unwrap()))
        );
        assert!(plan.mods.is_none());
        drop(plan);
        assert!(!native.exists());
    }

    #[test]
    fn replaces_only_known_placeholders_without_resplitting_arguments() {
        let value = expand(
            "-Ddir=${library_directory}",
            &[("library_directory", "/path with space")],
        )
        .unwrap();
        assert_eq!(value, "-Ddir=/path with space");
        assert!(expand("${auth_access_token}", &[]).is_err());
        assert!(expand("${unclosed", &[]).is_err());
    }

    #[test]
    fn launch_arguments_preserve_dry_run_order_without_the_probe_flag() {
        let root = tempfile::tempdir().unwrap();
        let layout = Layout::new(
            root.path().to_path_buf(),
            &crate::settings::Settings::default(),
        )
        .unwrap();
        let vanilla: VersionMetadata = serde_json::from_value(serde_json::json!({
            "id": "1.21.1", "type": "release",
            "javaVersion": { "component": "java", "majorVersion": 21 },
            "downloads": { "client": { "sha1": "", "size": 0, "url": "" } },
            "libraries": [],
            "assetIndex": { "id": "17", "sha1": "", "size": 0, "url": "" },
            "arguments": { "jvm": ["-Djava.library.path=${natives_directory}"] }
        }))
        .unwrap();
        let plan = NeoForgePaths {
            classpath: vec![],
            module_path: vec![root.path().join("loader module.jar")],
            main_class: NEOFORGE_MAIN,
            loader_version: "test".into(),
            loader_jvm: vec![serde_json::json!("-p"), serde_json::json!("ignored")],
            loader_game: vec![],
        };
        let args = plan.launch_args(&layout, &vanilla, root.path()).unwrap();
        assert_eq!(
            args,
            [
                format!("-Djava.library.path={}", root.path().display()),
                "--module-path".into(),
                root.path().join("loader module.jar").display().to_string(),
                NEOFORGE_MAIN.into(),
            ]
        );
        let dry_run = plan.dry_run_args(&layout, &vanilla, root.path()).unwrap();
        assert_eq!(dry_run[0], "--dry-run");
        assert_eq!(dry_run[1..], args);
    }

    #[test]
    fn creates_a_mod_list_for_required_and_selected_optional_mods_only() {
        let folder = tempfile::tempdir().unwrap();
        let layout = Layout::new(
            folder.path().to_path_buf(),
            &crate::settings::Settings::default(),
        )
        .unwrap();
        let distro = crate::distribution::Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let server = distro.main_server().unwrap();
        let mods: Vec<_> = server
            .modules
            .iter()
            .filter(|item| item.kind == ModuleType::ForgeMod)
            .collect();
        let optional = mods.iter().find(|item| !item.is_required()).unwrap();
        let required = mods.iter().find(|item| item.is_required()).unwrap();
        let preferences =
            BTreeMap::from([(optional.id.clone(), false), (required.id.clone(), false)]);
        for module in &mods {
            if module.id != optional.id {
                let path = layout.artifact_file_for_write(&server.id, module).unwrap();
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, b"qa").unwrap();
            }
        }
        let list = write_neoforge_mods(&layout, server, &preferences)
            .unwrap()
            .unwrap();
        assert_eq!(list.count, mods.len() - 1);
        let contents = fs::read_to_string(list.list).unwrap();
        assert!(
            !contents
                .lines()
                .any(|line| line == optional.id.trim_end_matches("@jar"))
        );
        assert!(
            contents
                .lines()
                .any(|line| line == required.id.trim_end_matches("@jar"))
        );
    }

    #[test]
    fn game_arguments_use_profile_fields_without_enabling_quick_play_by_default() {
        let fixture = r#"{
          "id":"1.21.1","type":"release","javaVersion":{"component":"java","majorVersion":21},
          "downloads":{"client":{"sha1":"","size":0,"url":""}},
          "libraries":[],"assetIndex":{"id":"17","sha1":"","size":0,"url":""},
          "arguments":{"game":["--username","${auth_player_name}","--uuid","${auth_uuid}","--accessToken","${auth_access_token}",
            {"rules":[{"action":"allow","features":{"has_custom_resolution":true}}],"value":["--width","${resolution_width}"]},
            {"rules":[{"action":"allow","features":{"is_quick_play_multiplayer":true}}],"value":["--quickPlayMultiplayer","bad.example"]}]}
        }"#;
        let vanilla: VersionMetadata = serde_json::from_str(fixture).unwrap();
        let root = tempfile::tempdir().unwrap();
        let layout = Layout::new(
            root.path().to_path_buf(),
            &crate::settings::Settings::default(),
        )
        .unwrap();
        let distro = crate::distribution::Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let server = distro.main_server().unwrap();
        let plan = NeoForgePaths {
            classpath: vec![],
            module_path: vec![],
            main_class: NEOFORGE_MAIN,
            loader_version: "test".into(),
            loader_jvm: vec![],
            loader_game: vec![
                ManifestArgument::Literal("--launchTarget".into()),
                ManifestArgument::Literal("forgeclient".into()),
            ],
        };
        let profile = MinecraftIdentity {
            username: "QaTest",
            uuid: "01234567-0123-0123-0123-0123456789ab",
            access_token: "synthetic-test",
            client_id: "qa-client",
            xuid: Some("1234"),
        };
        let settings = GameSettings {
            auto_connect: false,
            ..GameSettings::default()
        };
        let args = plan
            .game_arguments(&layout, server, &vanilla, &settings, &profile, None)
            .unwrap();
        assert_eq!(args.count(), 10);
        assert!(args.0.windows(2).any(|pair| pair == ["--width", "1280"]));
        assert!(
            args.0
                .windows(2)
                .any(|pair| pair == ["--uuid", "012345670123012301230123456789ab"])
        );
        assert!(!args.0.iter().any(|arg| arg == "--quickPlayMultiplayer"));
        assert_eq!(&args.0[8..], &["--launchTarget", "forgeclient"]);

        let mut vanilla = vanilla;
        vanilla.arguments.game.extend([
            ManifestArgument::Literal("--xuid".into()),
            ManifestArgument::Literal("${auth_xuid}".into()),
        ]);
        let absent = MinecraftIdentity {
            xuid: None,
            ..profile
        };
        let args = plan
            .game_arguments(&layout, server, &vanilla, &settings, &absent, None)
            .unwrap();
        assert!(args.0.windows(2).any(|pair| pair == ["--xuid", ""]));
    }

    #[test]
    fn writes_java_argfile_quotes_and_removes_temporary_credentials() {
        let root = tempfile::tempdir().unwrap();
        let a = r#"C:\path with space\value "quoted""#.to_string();
        let file = argument_file(root.path(), [&a]).unwrap();
        let expected = r#""C:\\path with space\\value \"quoted\"""#;
        assert_eq!(
            fs::read_to_string(file.path()).unwrap().trim_end(),
            expected
        );
        drop(file);
        assert!(argument_file(root.path(), [&"embedded\nnewline".to_string()]).is_err());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    #[ignore = "requires MCSQUAD_TEST_JAVA pointing to an installed JDK"]
    fn forwards_java_output_only_when_requested() {
        let root = tempfile::tempdir().unwrap();
        let java = std::env::var_os("MCSQUAD_TEST_JAVA").unwrap();
        fs::write(
            root.path().join("Output.java"),
            r#"class Output {
                public static void main(String[] args) {
                    System.out.print("x".repeat(262144));
                    System.out.println("[INFO]: Sound engine started");
                }
            }"#,
        )
        .unwrap();
        for capture in [false, true] {
            let staging = LaunchStaging::new(root.path()).unwrap();
            let invocation = JavaInvocation::new(
                Path::new(&java),
                root.path(),
                staging.path(),
                &["Output.java".into()],
                &GameArguments(vec![]),
            )
            .unwrap();
            let mut reader = None;
            let status = invocation
                .wait_with_started(staging.child_input().unwrap(), capture, |output| {
                    assert_eq!(output.is_some(), capture);
                    reader = output
                        .map(|pipe| std::thread::spawn(move || io::read_to_string(pipe).unwrap()));
                })
                .unwrap();
            assert!(status.success());
            if let Some(reader) = reader {
                let text = reader.join().unwrap();
                assert!(text.len() > 262144 && text.trim_end().ends_with("Sound engine started"));
            }
        }
    }

    #[test]
    #[ignore = "requires MCSQUAD_TEST_JAVA pointing to an installed HotSpot 21 or later JDK"]
    fn launches_java_with_the_configured_heap_and_g1() {
        let root = tempfile::tempdir().unwrap();
        let java = std::env::var_os("MCSQUAD_TEST_JAVA").expect("set the Java 21 executable");
        let runtime = JavaRuntime::probe(Path::new(&java)).unwrap();
        assert!(runtime.supports_g1());
        fs::write(
            root.path().join("Heap.java"),
            r#"
import com.sun.management.HotSpotDiagnosticMXBean;
import java.lang.management.ManagementFactory;
class Heap {
    public static void main(String[] args) {
        var vm = ManagementFactory.getPlatformMXBean(HotSpotDiagnosticMXBean.class);
        if (!"536870912".equals(vm.getVMOption("InitialHeapSize").getValue())
            || !"805306368".equals(vm.getVMOption("MaxHeapSize").getValue())
            || !"true".equals(vm.getVMOption("UseG1GC").getValue())
            || !"75".equals(vm.getVMOption("MaxGCPauseMillis").getValue())
            || !"15".equals(vm.getVMOption("G1ReservePercent").getValue())) System.exit(3);
    }
}
"#,
        )
        .unwrap();
        let mut jvm = vec!["Heap.java".into()];
        add_java_memory(
            &mut jvm,
            JavaMemory {
                initial_mib: 512,
                maximum_mib: 768,
            },
        );
        add_java_g1(
            &mut jvm,
            JavaG1 {
                pause_millis: 75,
                reserve_percent: 15,
            },
        )
        .unwrap();
        let invocation = JavaInvocation::new(
            &runtime.executable,
            root.path(),
            root.path(),
            &jvm,
            &GameArguments(vec![]),
        )
        .unwrap();
        let staged = invocation._args.path().to_path_buf();
        assert!(invocation.wait().unwrap().success());
        assert!(!staged.exists());
    }

    #[test]
    fn g1_emits_only_fixed_flags_and_refuses_an_incompatible_collector() {
        let tuning = JavaG1 {
            pause_millis: 50,
            reserve_percent: 20,
        };
        let mut jvm = vec![
            "-XX:MaxGCPauseMillis=200".to_owned(),
            "example.Main".to_owned(),
        ];
        add_java_g1(&mut jvm, tuning).unwrap();
        assert_eq!(
            jvm,
            [
                "-XX:MaxGCPauseMillis=200",
                "-XX:+UseG1GC",
                "-XX:MaxGCPauseMillis=50",
                "-XX:G1ReservePercent=20",
                "example.Main"
            ]
        );
        let mut incompatible = vec!["-XX:+UseZGC".to_owned(), "example.Main".to_owned()];
        let before = incompatible.clone();
        assert!(add_java_g1(&mut incompatible, tuning).is_err());
        assert_eq!(incompatible, before);
        assert!(
            add_java_g1(
                &mut jvm,
                JavaG1 {
                    pause_millis: 0,
                    ..tuning
                }
            )
            .is_err()
        );
    }

    #[test]
    fn supervised_java_keeps_credentials_out_of_the_command_and_cleans_up_on_spawn_error() {
        let root = tempfile::tempdir().unwrap();
        let missing_java = root.path().join("missing-java");
        let jvm = vec!["example.Main".to_string()];
        let game = GameArguments(vec!["--accessToken".into(), "synthetic-token".into()]);
        let invocation =
            JavaInvocation::new(&missing_java, root.path(), root.path(), &jvm, &game).unwrap();
        let args: Vec<_> = invocation.command.get_args().collect();
        assert_eq!(args.len(), 1);
        assert!(args[0].to_str().unwrap().starts_with('@'));
        assert!(!args[0].to_str().unwrap().contains("synthetic-token"));
        assert_eq!(invocation.command.get_current_dir(), Some(root.path()));
        for key in ["JDK_JAVA_OPTIONS", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS"] {
            assert!(
                invocation
                    .command
                    .get_envs()
                    .any(|(var, value)| var == key && value.is_none())
            );
        }
        let staged = invocation._args.path().to_path_buf();
        assert!(staged.is_file());
        assert_eq!(
            invocation.wait().unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert!(!staged.exists());

        // The test harness treats the opaque @path as a filter, so it exits without recursing.
        let executable = std::env::current_exe().unwrap();
        let invocation =
            JavaInvocation::new(&executable, root.path(), root.path(), &jvm, &game).unwrap();
        let staged = invocation._args.path().to_path_buf();
        assert!(invocation.wait().unwrap().success());
        assert!(!staged.exists());
    }

    #[test]
    fn dry_run_verification_rejects_a_missing_probe_flag_before_staging() {
        let root = tempfile::tempdir().unwrap();
        let sentinel = root.path().join("sentinel");
        fs::write(&sentinel, b"keep").unwrap();
        let runtime = JavaRuntime {
            executable: root.path().join("missing-java"),
            major: 21,
            hotspot: false,
        };
        let game = GameArguments(vec!["--accessToken".into(), "synthetic-token".into()]);
        let err = verify_java_arguments(
            &runtime,
            root.path(),
            root.path(),
            &["--not-dry-run".into()],
            &game,
        )
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            err.to_string(),
            "argument verification requires Java dry-run"
        );
        assert_eq!(fs::read(&sentinel).unwrap(), b"keep");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
