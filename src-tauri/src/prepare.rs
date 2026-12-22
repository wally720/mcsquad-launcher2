use crate::{
    distribution::Server,
    downloads::{ArtifactDownloader, RepairReport},
    java::{
        JavaRequirement, JavaRuntime,
        provision::{install_windows_temurin, installed_windows_temurin},
        select_runtime, system_candidates,
    },
    launch::{IncompatibleJavaG1, NeoForgeLaunchPlan, plan_neoforge_launch},
    layout::Layout,
    mojang::{VersionMetadata, fetch_metadata},
    settings::{JavaG1, JavaMemory},
};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub struct PreparedGame {
    pub java: JavaRuntime,
    pub instance: PathBuf,
    pub base_files: RepairReport,
    pub nebula_files: RepairReport,
}

pub struct PreparedNeoForge {
    pub game: PreparedGame,
    pub vanilla: VersionMetadata,
    pub launch: NeoForgeLaunchPlan,
}

#[derive(Debug)]
pub struct MissingCompatibleJava;

impl std::fmt::Display for MissingCompatibleJava {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("no compatible Java installation")
    }
}

impl std::error::Error for MissingCompatibleJava {}

#[derive(Debug)]
pub struct InvalidConfiguredJava;

impl std::fmt::Display for InvalidConfiguredJava {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("configured Java is missing or incompatible")
    }
}

impl std::error::Error for InvalidConfiguredJava {}

/// Repair and assemble launch inputs using the same validated version metadata.
pub fn prepare_neoforge_game(
    layout: &Layout,
    server: &Server,
    configured_java: Option<&Path>,
    optional_mods: &BTreeMap<String, bool>,
    memory: Option<JavaMemory>,
    g1: Option<JavaG1>,
) -> io::Result<PreparedNeoForge> {
    let (game, vanilla) = prepare_with_metadata(layout, server, configured_java, g1.is_some())?;
    let launch = plan_neoforge_launch(layout, server, &vanilla, optional_mods, memory, g1)?;
    Ok(PreparedNeoForge {
        game,
        vanilla,
        launch,
    })
}

/// Prepare a server in the launcher's own directories without signing in or starting Java.
/// This online operation runs synchronously; callers must use a worker and serialize per layout.
pub fn prepare_game(
    layout: &Layout,
    server: &Server,
    configured_java: Option<&Path>,
) -> io::Result<PreparedGame> {
    prepare_with_metadata(layout, server, configured_java, false).map(|(game, _)| game)
}

fn prepare_with_metadata(
    layout: &Layout,
    server: &Server,
    configured_java: Option<&Path>,
    requires_g1: bool,
) -> io::Result<(PreparedGame, VersionMetadata)> {
    let instance = layout
        .instance_directory(&server.id)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid instance identifier"))?;
    let metadata = fetch_metadata(&server.minecraft_version)?;
    let requirement = JavaRequirement::from_catalog(
        server.java_options.as_ref(),
        metadata.version.java_version.major_version,
    )?;
    let java = resolve_java(&requirement, configured_java, &layout.runtime_directory())?;
    if requires_g1 && !java.supports_g1() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            IncompatibleJavaG1,
        ));
    }
    let base_files = metadata.repair_base(layout)?;
    let nebula_files = ArtifactDownloader::new()?.repair_server(layout, server)?;
    Ok((
        PreparedGame {
            java,
            instance,
            base_files,
            nebula_files,
        },
        metadata.version,
    ))
}

fn resolve_java(
    requirement: &JavaRequirement,
    configured: Option<&Path>,
    runtime_directory: &Path,
) -> io::Result<JavaRuntime> {
    match plan_java(requirement, configured, runtime_directory)? {
        JavaSelection::Local(runtime) | JavaSelection::Managed(runtime) => Ok(runtime),
        JavaSelection::InstallTemurin(major) => install_windows_temurin(runtime_directory, major),
    }
}

#[derive(Debug)]
pub enum JavaSelection {
    Local(JavaRuntime),
    Managed(JavaRuntime),
    InstallTemurin(u32),
}

pub fn validate_configured_java(
    requirement: &JavaRequirement,
    executable: &Path,
) -> io::Result<JavaRuntime> {
    let runtime = JavaRuntime::probe_configured(executable)
        .map_err(|error| io::Error::new(error.kind(), InvalidConfiguredJava))?;
    if !requirement.matches(runtime.major)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            InvalidConfiguredJava,
        ));
    }
    Ok(runtime)
}

/// Plan the launch's Java selection without running Java, installing, or writing files.
pub fn plan_java(
    requirement: &JavaRequirement,
    configured: Option<&Path>,
    runtime_directory: &Path,
) -> io::Result<JavaSelection> {
    if let Some(executable) = configured {
        return validate_configured_java(requirement, executable).map(JavaSelection::Local);
    }
    if let Some(runtime) = select_runtime(system_candidates(), requirement)? {
        return Ok(JavaSelection::Local(runtime));
    }
    if !cfg!(windows) {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            MissingCompatibleJava,
        ));
    }
    let major = requirement.managed_temurin_major()?;
    Ok(match installed_windows_temurin(runtime_directory, major)? {
        Some(runtime) => JavaSelection::Managed(runtime),
        None => JavaSelection::InstallTemurin(major),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_an_explicit_incompatible_runtime_instead_of_provisioning() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("manual");
        let bin = home.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let (file, os) = match std::env::consts::OS {
            "windows" => ("java.exe", "Windows"),
            "macos" => ("java", "Darwin"),
            _ => ("java", "Linux"),
        };
        let executable = bin.join(file);
        std::fs::write(&executable, b"not executed").unwrap();
        std::fs::write(
            home.join("release"),
            format!(
                "JAVA_VERSION=\"25.0.5\"\nOS_NAME=\"{os}\"\nOS_ARCH=\"{}\"\n",
                std::env::consts::ARCH
            ),
        )
        .unwrap();
        let runtime_directory = tmp.path().join("managed");
        let required = JavaRequirement::from_catalog(None, 21).unwrap();
        assert_eq!(
            resolve_java(&required, Some(&executable), &runtime_directory)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        assert!(!runtime_directory.exists());
    }
}
