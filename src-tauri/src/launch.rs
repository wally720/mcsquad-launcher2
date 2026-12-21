use crate::{
    distribution::{Module, ModuleType, Server},
    layout::Layout,
    mojang::{ArgumentValue, ManifestArgument, VersionMetadata, matches_host_rules},
};
use serde::Deserialize;
use std::{collections::HashSet, fs, io, path::PathBuf};

const NEOFORGE_MAIN: &str = "cpw.mods.bootstraplauncher.BootstrapLauncher";

#[derive(Debug)]
pub struct NeoForgePaths {
    pub classpath: Vec<PathBuf>,
    pub module_path: Vec<PathBuf>,
    pub main_class: &'static str,
    loader_version: String,
    loader_jvm: Vec<serde_json::Value>,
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
}

/// Resolve paths for the modern hosted NeoForge format used by the current catalog.
/// This does not execute Java, read account data or construct authentication arguments.
pub fn plan_neoforge_paths(
    layout: &Layout,
    server: &Server,
    vanilla: &VersionMetadata,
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
    let mut pending: Vec<&Module> = server.modules.iter().rev().collect();
    while let Some(module) = pending.pop() {
        if !module.is_enabled_by_default() {
            continue;
        }
        if matches!(module.kind, ModuleType::ForgeHosted | ModuleType::Library) {
            let path = layout.artifact_file_for_write(&server.id, module)?;
            if module.includes_in_classpath() {
                add_classpath(&mut paths, &module.id, path)?;
            } else {
                excluded.insert(path);
            }
        }
        pending.extend(module.sub_modules.iter().rev());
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
        let mut args = vec!["--dry-run".into()];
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
}
