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
    preparation_cancel::LaunchCancellation,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LaunchPhase {
    Metadata,
    Java,
    Base,
    Pack,
    Arguments,
    Session,
    Starting,
    Running,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LaunchProgress {
    pub phase: LaunchPhase,
    pub percent: Option<u8>,
}

pub struct PreparationControl<'a> {
    pub cancel: &'a LaunchCancellation,
    pub progress: &'a mut dyn FnMut(LaunchProgress),
}

impl PreparationControl<'_> {
    fn stage(&mut self, phase: LaunchPhase) -> io::Result<()> {
        self.cancel.check()?;
        (self.progress)(phase.into());
        Ok(())
    }
}

impl From<LaunchPhase> for LaunchProgress {
    fn from(phase: LaunchPhase) -> Self {
        Self {
            phase,
            percent: None,
        }
    }
}

fn file_progress(
    phase: LaunchPhase,
    progress: &mut dyn FnMut(LaunchProgress),
) -> impl FnMut(usize, usize) + '_ {
    let mut previous = None;
    move |checked, total| {
        let percent = checked
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(100) as u8;
        if previous != Some(percent) {
            progress(LaunchProgress {
                phase,
                percent: Some(percent),
            });
            previous = Some(percent);
        }
    }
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
    mut control: PreparationControl<'_>,
) -> io::Result<PreparedNeoForge> {
    let (game, vanilla) =
        prepare_with_metadata(layout, server, configured_java, g1.is_some(), &mut control)?;
    control.stage(LaunchPhase::Arguments)?;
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
    prepare_with_metadata(
        layout,
        server,
        configured_java,
        false,
        &mut PreparationControl {
            cancel: &LaunchCancellation::default(),
            progress: &mut |_| {},
        },
    )
    .map(|(game, _)| game)
}

fn prepare_with_metadata(
    layout: &Layout,
    server: &Server,
    configured_java: Option<&Path>,
    requires_g1: bool,
    control: &mut PreparationControl<'_>,
) -> io::Result<(PreparedGame, VersionMetadata)> {
    let instance = layout
        .instance_directory(&server.id)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid instance identifier"))?;
    control.stage(LaunchPhase::Metadata)?;
    let metadata = fetch_metadata(&server.minecraft_version)?;
    let requirement = JavaRequirement::from_catalog(
        server.java_options.as_ref(),
        metadata.version.java_version.major_version,
    )?;
    control.stage(LaunchPhase::Java)?;
    let java = resolve_java(&requirement, configured_java, &layout.runtime_directory())?;
    if requires_g1 && !java.supports_g1() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            IncompatibleJavaG1,
        ));
    }
    control.stage(LaunchPhase::Base)?;
    let base_files = metadata.repair_base_with_progress(
        layout,
        control.cancel,
        file_progress(LaunchPhase::Base, control.progress),
    )?;
    control.stage(LaunchPhase::Pack)?;
    let nebula_files = ArtifactDownloader::new()?.repair_server_with_progress(
        layout,
        server,
        control.cancel,
        file_progress(LaunchPhase::Pack, control.progress),
    )?;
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
    fn reports_measured_file_progress_without_repeating_percentages() {
        let mut seen = Vec::new();
        {
            let mut record = |update| seen.push(update);
            let mut notify = file_progress(LaunchPhase::Pack, &mut record);
            for checked in 0..=200 {
                notify(checked, 200);
            }
        }
        assert_eq!(seen.len(), 101);
        assert_eq!(seen[0].percent, Some(0));
        assert_eq!(seen[50].percent, Some(50));
        assert_eq!(seen[100].percent, Some(100));
        assert!(seen.iter().all(|event| event.phase == LaunchPhase::Pack));
    }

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
