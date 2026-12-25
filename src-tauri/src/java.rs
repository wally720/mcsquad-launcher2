pub mod provision;

use crate::distribution::JavaOptions;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
pub struct JavaRuntime {
    pub executable: PathBuf,
    pub major: u32,
    pub(crate) hotspot: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaRequirement {
    range: String,
    suggested_major: u32,
    distribution: Option<String>,
}

impl JavaRequirement {
    /// Mojang's version manifest supplies the fallback when Nebula omits Java options.
    pub fn from_catalog(options: Option<&JavaOptions>, minecraft_major: u32) -> io::Result<Self> {
        Self::from_catalog_or(options, || Ok(minecraft_major))
    }

    /// Fetch the Minecraft fallback only if the effective catalog options need it.
    pub fn from_catalog_or(
        options: Option<&JavaOptions>,
        minecraft_major: impl FnOnce() -> io::Result<u32>,
    ) -> io::Result<Self> {
        let (platform, architecture) = host_keys();
        let matches_platform =
            |item: &&crate::distribution::JavaPlatformOptions| item.platform == platform;
        let platform_options = options
            .into_iter()
            .flat_map(|item| item.platform_options.iter());
        let exact = platform_options
            .clone()
            .filter(matches_platform)
            .rfind(|item| item.architecture.as_deref() == Some(architecture));
        let generic = platform_options
            .filter(matches_platform)
            .rfind(|item| item.architecture.is_none());
        let overrides = exact.into_iter().chain(generic);
        let suggested_major = overrides
            .clone()
            .find_map(|item| item.suggested_major)
            .or(options.and_then(|item| item.suggested_major));
        let range = overrides
            .filter_map(|item| item.supported.as_deref())
            .next()
            .or(options.and_then(|item| item.supported.as_deref()));
        let (range, suggested_major) = match (range, suggested_major) {
            (Some(range), Some(major)) => (range.to_owned(), major),
            (range, suggested) => {
                let fallback = minecraft_major()?;
                (
                    range.map_or_else(|| fallback.to_string(), str::to_owned),
                    suggested.unwrap_or(fallback),
                )
            }
        };
        if suggested_major == 0 {
            return Err(invalid("invalid recommended Java major"));
        }
        let distribution = exact
            .into_iter()
            .chain(generic)
            .find_map(|item| item.distribution.as_deref())
            .or(options.and_then(|item| item.distribution.as_deref()))
            .map(str::to_owned);
        let requirement = Self {
            range,
            suggested_major,
            distribution,
        };
        if !requirement.matches(suggested_major)? {
            return Err(invalid("recommended Java major outside supported range"));
        }
        Ok(requirement)
    }

    pub fn range(&self) -> &str {
        &self.range
    }

    pub fn suggested_major(&self) -> u32 {
        self.suggested_major
    }

    pub(crate) fn managed_temurin_major(&self) -> io::Result<u32> {
        if self.distribution.as_deref().is_some_and(|name| {
            !name.eq_ignore_ascii_case("temurin") && !name.eq_ignore_ascii_case("adoptium")
        }) {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "catalog requires a different Java distribution",
            ));
        }
        Ok(self.suggested_major)
    }

    pub fn matches(&self, major: u32) -> io::Result<bool> {
        // shortcut: Nebula's production range uses major comparisons; extend before accepting minor ranges.
        if self.range.trim() == "*" {
            return Ok(true);
        }
        let mut seen = false;
        let mut matches = true;
        for raw in self.range.split_whitespace() {
            seen = true;
            let raw = raw.trim_end_matches(',');
            let (operator, number) = [">=", "<=", ">", "<", "="]
                .into_iter()
                .find_map(|op| raw.strip_prefix(op).map(|value| (op, value)))
                .unwrap_or(("=", raw));
            let number = number.strip_suffix(".x").unwrap_or(number);
            let bound = number
                .parse::<u32>()
                .map_err(|_| invalid("unsupported Java major range"))?;
            matches &= match operator {
                ">=" => major >= bound,
                "<=" => major <= bound,
                ">" => major > bound,
                "<" => major < bound,
                _ => major == bound,
            };
        }
        if !seen {
            return Err(invalid("empty Java major range"));
        }
        Ok(matches)
    }
}

impl JavaRuntime {
    /// Read the runtime's release metadata without executing candidate binaries.
    pub fn probe(executable: &Path) -> io::Result<Self> {
        if !executable.is_absolute() {
            return Err(invalid("Java executable path must be absolute"));
        }
        Self::probe_canonical(executable.canonicalize()?)
    }

    /// Validate an explicit runtime selected on the local machine, without executing it.
    pub(crate) fn probe_configured(executable: &Path) -> io::Result<Self> {
        #[cfg(windows)]
        {
            use std::path::{Component, Prefix};
            let disk_path = |path: &Path| {
                path.is_absolute()
                    && matches!(
                        path.components().next(),
                        Some(Component::Prefix(prefix))
                            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
                    )
            };
            if !disk_path(executable) {
                return Err(invalid("Java executable must be on a local disk path"));
            }
            let mut resolved = executable.canonicalize()?;
            if !disk_path(&resolved) {
                return Err(invalid(
                    "Java executable resolved outside a local disk path",
                ));
            }
            if resolves_name(&resolved, "javaw.exe") {
                resolved.set_file_name("java.exe");
                resolved = resolved.canonicalize()?;
            }
            if !disk_path(&resolved)
                || !resolved
                    .parent()
                    .is_some_and(|parent| resolves_name(parent, "bin"))
            {
                return Err(invalid(
                    "Java executable must be in a local Java bin directory",
                ));
            }
            Self::probe_canonical(resolved)
        }
        #[cfg(not(windows))]
        Self::probe(executable)
    }

    fn probe_canonical(executable: PathBuf) -> io::Result<Self> {
        if !executable.is_file() || !resolves_name(&executable, java_filename()) {
            return Err(invalid("not a Java executable"));
        }
        let home = executable
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| invalid("no Java home"))?;
        let release = fs::read_to_string(home.join("release"))?;
        let major = compatible_release(&release)?;
        let hotspot = release_value(&release, "JVM_VARIANT")
            .is_some_and(|variant| variant.eq_ignore_ascii_case("hotspot"));
        Ok(Self {
            executable,
            major,
            hotspot,
        })
    }

    pub fn supports_g1(&self) -> bool {
        self.major >= 21 && self.hotspot
    }
}

fn resolves_name(path: &Path, expected: &str) -> bool {
    path.file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(expected))
}

pub fn system_candidates() -> impl Iterator<Item = PathBuf> {
    let home =
        env::var_os("JAVA_HOME").map(|home| PathBuf::from(home).join("bin").join(java_filename()));
    let path = env::var_os("PATH").unwrap_or_default();
    home.into_iter()
        .chain(
            env::split_paths(&path)
                .map(|dir| dir.join(java_filename()))
                .collect::<Vec<_>>(),
        )
        .chain(installed_candidates(
            env::consts::OS,
            env::var_os("HOME").map(PathBuf::from).as_deref(),
        ))
        .filter(|path| path.is_absolute())
}

fn installed_candidates(os: &str, home: Option<&Path>) -> Vec<PathBuf> {
    let (roots, executable): (Vec<PathBuf>, _) = match os {
        "macos" => (
            home.into_iter()
                .map(|home| home.join("Library/Java/JavaVirtualMachines"))
                .chain([PathBuf::from("/Library/Java/JavaVirtualMachines")])
                .collect(),
            "Contents/Home/bin/java",
        ),
        "linux" => (
            ["/usr/lib/jvm", "/usr/lib64/jvm"].map(PathBuf::from).into(),
            "bin/java",
        ),
        _ => return Vec::new(),
    };
    roots
        .into_iter()
        .flat_map(|root| java_installations(&root, executable))
        .collect()
}

fn java_installations(root: &Path, executable: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut candidates: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path().join(executable))
        .filter(|path| path.is_file())
        .collect();
    candidates.sort_unstable();
    candidates
}

pub fn select_runtime(
    candidates: impl IntoIterator<Item = PathBuf>,
    requirement: &JavaRequirement,
) -> io::Result<Option<JavaRuntime>> {
    let mut fallback = None;
    for candidate in candidates {
        let Ok(runtime) = JavaRuntime::probe(&candidate) else {
            continue;
        };
        if requirement.matches(runtime.major)? {
            if runtime.major == requirement.suggested_major {
                return Ok(Some(runtime));
            }
            if fallback.is_none() {
                fallback = Some(runtime);
            }
        }
    }
    Ok(fallback)
}

fn java_filename() -> &'static str {
    if cfg!(windows) { "java.exe" } else { "java" }
}

fn host_keys() -> (&'static str, &'static str) {
    let platform = match env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    };
    let architecture = match env::consts::ARCH {
        "x86_64" => "x64",
        "x86" => "ia32",
        "aarch64" => "arm64",
        other => other,
    };
    (platform, architecture)
}

fn release_value<'a>(release: &'a str, name: &str) -> Option<&'a str> {
    release
        .lines()
        .filter_map(|line| line.split_once('='))
        .find_map(|(field, value)| (field == name).then(|| value.trim().trim_matches('"')))
}

fn compatible_release(release: &str) -> io::Result<u32> {
    let value = |name| {
        release_value(release, name).ok_or_else(|| invalid("Java release metadata incomplete"))
    };
    let version = value("JAVA_VERSION")?;
    let version = version.strip_prefix("1.").unwrap_or(version);
    let major = version
        .split(['.', '+', '-'])
        .next()
        .unwrap_or_default()
        .parse::<u32>()
        .ok()
        .filter(|major| *major > 0)
        .ok_or_else(|| invalid("invalid Java release version"))?;
    if version.contains("-ea") {
        return Err(invalid("early-access Java is not supported"));
    }
    let os = match value("OS_NAME")? {
        "Windows" => "win32",
        "Darwin" | "Mac OS X" => "darwin",
        "Linux" => "linux",
        _ => return Err(invalid("unsupported Java operating system")),
    };
    let arch = match value("OS_ARCH")? {
        "amd64" | "x86_64" => "x64",
        "i386" | "i686" | "x86" => "ia32",
        "aarch64" | "arm64" => "arm64",
        _ => return Err(invalid("unsupported Java architecture")),
    };
    if (os, arch) != host_keys() {
        return Err(invalid(
            "Java release targets a different operating system or architecture",
        ));
    }
    Ok(major)
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distribution::{Distribution, JavaPlatformOptions};

    #[test]
    fn discovers_java_in_macos_bundles_and_linux_installations_without_path() {
        let root = tempfile::tempdir().unwrap();
        let mac_root = root.path().join("Library/Java/JavaVirtualMachines");
        let mac_java = mac_root.join("temurin-21.jdk/Contents/Home/bin/java");
        let linux_root = root.path().join("usr/lib/jvm");
        let linux_java = linux_root.join("java-21-openjdk/bin/java");
        for binary in [&mac_java, &linux_java] {
            fs::create_dir_all(binary.parent().unwrap()).unwrap();
            fs::write(binary, b"not executed").unwrap();
        }
        fs::create_dir_all(mac_root.join("incomplete.jdk")).unwrap();
        let mac = installed_candidates("macos", Some(root.path()));
        assert_eq!(mac.first(), Some(&mac_java));
        assert!(
            !mac.iter()
                .any(|path| path.starts_with(mac_root.join("incomplete.jdk")))
        );
        assert_eq!(java_installations(&linux_root, "bin/java"), [linux_java]);
        assert!(java_installations(&root.path().join("missing"), "bin/java").is_empty());
        assert!(installed_candidates("windows", Some(root.path())).is_empty());
    }

    #[test]
    fn uses_catalog_range_and_only_matching_platform_overrides() {
        let distribution = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let mut options = distribution
            .servers
            .into_iter()
            .next()
            .unwrap()
            .java_options
            .unwrap();
        let base = JavaRequirement::from_catalog(Some(&options), 21).unwrap();
        assert!(base.matches(21).unwrap());
        assert!(!base.matches(25).unwrap());
        assert_eq!(
            JavaRequirement::from_catalog_or(Some(&options), || panic!(
                "complete catalog is offline"
            ))
            .unwrap(),
            base
        );
        let (platform, architecture) = host_keys();
        options.platform_options.push(JavaPlatformOptions {
            platform: platform.into(),
            architecture: Some("unrelated-cpu".into()),
            distribution: None,
            supported: Some(">=99".into()),
            suggested_major: Some(99),
        });
        assert_eq!(
            JavaRequirement::from_catalog(Some(&options), 21).unwrap(),
            base
        );
        options.platform_options.push(JavaPlatformOptions {
            platform: platform.into(),
            architecture: Some(architecture.into()),
            distribution: None,
            supported: Some(">=25 <26".into()),
            suggested_major: Some(25),
        });
        let exact = JavaRequirement::from_catalog(Some(&options), 21).unwrap();
        assert!(exact.matches(25).unwrap());
        assert!(!exact.matches(21).unwrap());
        options.platform_options.clear();
        options.suggested_major = None;
        assert_eq!(
            JavaRequirement::from_catalog_or(Some(&options), || Ok(21)).unwrap(),
            base
        );
        assert!(
            JavaRequirement::from_catalog(None, 25)
                .unwrap()
                .matches(25)
                .unwrap()
        );
    }

    #[test]
    fn reads_metadata_and_selects_preferred_major_without_running_programs() {
        let tmp = tempfile::tempdir().unwrap();
        let make_java = |version: &str, arch: &str| {
            let home = tmp.path().join(format!("{version}-{arch}"));
            fs::create_dir_all(home.join("bin")).unwrap();
            let binary = home.join("bin").join(java_filename());
            fs::write(&binary, b"this is not executable").unwrap();
            let os = match env::consts::OS {
                "windows" => "Windows",
                "macos" => "Darwin",
                _ => "Linux",
            };
            fs::write(
                home.join("release"),
                format!("JAVA_VERSION=\"{version}\"\nOS_NAME=\"{os}\"\nOS_ARCH=\"{arch}\"\n"),
            )
            .unwrap();
            binary
        };
        let wrong_arch = make_java("21.0.12.1", "unsupported-arch");
        let compatible = make_java("21.0.12.1", env::consts::ARCH);
        let newer = make_java("25.0.1", env::consts::ARCH);
        assert!(JavaRuntime::probe(&wrong_arch).is_err());
        let requirement = JavaRequirement {
            range: ">=21.x".into(),
            suggested_major: 21,
            distribution: None,
        };
        let runtime = select_runtime([wrong_arch, newer, compatible.clone()], &requirement)
            .unwrap()
            .unwrap();
        assert_eq!(runtime.major, 21);
        assert_eq!(runtime.executable, compatible.canonicalize().unwrap());
        assert!(
            JavaRequirement {
                range: ">=21.1".into(),
                distribution: None,
                suggested_major: 21
            }
            .matches(21)
            .is_err()
        );
    }
}
