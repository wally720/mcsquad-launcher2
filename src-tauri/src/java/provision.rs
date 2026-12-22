use super::{JavaRuntime, host_keys, invalid, java_filename};
use crate::{
    archive::stage_zip,
    downloads::{blocking_client, repair_sha256},
    mojang::origin,
};
use reqwest::{StatusCode, Url, blocking::Client, redirect::Policy};
use serde::Deserialize;
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::TempDir;

const MAX_METADATA: u64 = 512 * 1024;
const MAX_PACKAGE: u64 = 256 * 1024 * 1024;
const MAX_UNPACKED: u64 = 1024 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    binary: Binary,
}

#[derive(Deserialize)]
struct Binary {
    architecture: String,
    image_type: String,
    os: String,
    package: Package,
}

#[derive(Deserialize)]
struct Package {
    checksum: String,
    link: String,
    size: u64,
}

/// Provision a Temurin JRE only in the launcher's trusted runtime directory.
/// Call from a worker and serialize installs targeting the same root.
pub fn install_windows_temurin(root: &Path, major: u32) -> io::Result<JavaRuntime> {
    let (target, architecture) = install_target(root, major)?;
    if let Some(runtime) = installed_runtime(root, &target, major)? {
        return Ok(runtime);
    }
    fs::create_dir_all(root)?;

    let package = latest_windows_package(major, architecture)?;
    let url = package_url(&package.link, major)?;
    let client = Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .redirect(Policy::custom(|attempt| {
            if attempt.previous().len() == 1
                && origin(attempt.url(), "release-assets.githubusercontent.com")
                && attempt
                    .url()
                    .path()
                    .starts_with("/github-production-release-asset/")
            {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(|error| io::Error::other(error.without_url()))?;
    let download_dir = TempDir::new_in(root)?;
    let archive = download_dir.path().join("runtime.zip");
    repair_sha256(&client, &archive, package.size, &package.checksum, url)?;
    let staged = stage_zip(File::open(&archive)?, root, MAX_UNPACKED)?;
    let homes: Vec<PathBuf> = fs::read_dir(staged.path())?
        .collect::<io::Result<Vec<_>>>()?
        .into_iter()
        .map(|entry| entry.path())
        .filter(|path| path.join("bin").join(java_filename()).is_file())
        .collect();
    if homes.len() != 1 {
        return Err(invalid(
            "downloaded Java archive has no unique runtime home",
        ));
    }
    let runtime = JavaRuntime::probe(&homes[0].join("bin").join(java_filename()))?;
    if runtime.major != major {
        return Err(invalid(
            "downloaded Java does not match the requested major",
        ));
    }
    fs::rename(&homes[0], &target)?;
    probe_installed(root, &target, major)
}

pub(crate) fn installed_windows_temurin(
    root: &Path,
    major: u32,
) -> io::Result<Option<JavaRuntime>> {
    let (target, _) = install_target(root, major)?;
    installed_runtime(root, &target, major)
}

fn install_target(root: &Path, major: u32) -> io::Result<(PathBuf, &'static str)> {
    let architecture = match host_keys() {
        ("win32", "x64") => "x64",
        ("win32", "arm64") => "aarch64",
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "no automatic Java installer for this platform",
            ));
        }
    };
    if !root.is_absolute() || major == 0 {
        return Err(invalid("invalid Java install directory or version"));
    }
    Ok((
        root.join(format!("temurin-{major}-{architecture}")),
        architecture,
    ))
}

fn installed_runtime(root: &Path, target: &Path, major: u32) -> io::Result<Option<JavaRuntime>> {
    match fs::symlink_metadata(target) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {
            probe_installed(root, target, major).map(Some)
        }
        Ok(_) => Err(invalid("Java install location is not a regular directory")),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

fn probe_installed(root: &Path, target: &Path, major: u32) -> io::Result<JavaRuntime> {
    let runtime = JavaRuntime::probe(&target.join("bin").join(java_filename()))?;
    let canonical = target.canonicalize()?;
    if runtime.major != major
        || !canonical.starts_with(root.canonicalize()?)
        || !runtime.executable.starts_with(canonical)
    {
        return Err(invalid(
            "existing Java runtime does not match the expected installation",
        ));
    }
    Ok(runtime)
}

fn latest_windows_package(major: u32, architecture: &str) -> io::Result<Package> {
    let url = format!(
        "https://api.adoptium.net/v3/assets/latest/{major}/hotspot?architecture={architecture}&image_type=jre&os=windows&vendor=eclipse"
    );
    let response = blocking_client()?
        .get(url)
        .send()
        .map_err(|error| io::Error::other(error.without_url()))?;
    if response.status() != StatusCode::OK {
        return Err(io::Error::other(format!(
            "Java metadata HTTP {}",
            response.status()
        )));
    }
    let mut bytes = Vec::new();
    response
        .take(MAX_METADATA + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io::Error::new(error.kind(), "could not read Java metadata"))?;
    if bytes.len() as u64 > MAX_METADATA {
        return Err(invalid("Java metadata exceeds its size limit"));
    }
    let items: Vec<Release> =
        serde_json::from_slice(&bytes).map_err(|_| invalid("invalid Java metadata"))?;
    let package = items
        .into_iter()
        .find(|item| {
            item.binary.os == "windows"
                && item.binary.architecture == architecture
                && item.binary.image_type == "jre"
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no Temurin JRE for this target"))?
        .binary
        .package;
    if package.size == 0
        || package.size > MAX_PACKAGE
        || package.checksum.len() != 64
        || !package
            .checksum
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(invalid("invalid Java package size or checksum"));
    }
    Ok(package)
}

fn package_url(raw: &str, major: u32) -> io::Result<Url> {
    let url = Url::parse(raw).map_err(|_| invalid("invalid Java package URL"))?;
    if !origin(&url, "github.com")
        || !url.path().starts_with(&format!(
            "/adoptium/temurin{major}-binaries/releases/download/"
        ))
        || !url.path().ends_with(".zip")
    {
        return Err(invalid("untrusted Java package URL"));
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricts_runtime_packages_to_the_expected_release_repository() {
        assert!(
            package_url(
                "https://github.com/adoptium/temurin21-binaries/releases/download/jdk/archive.zip",
                21
            )
            .is_ok()
        );
        assert!(
            package_url(
                "https://github.com/adoptium/temurin25-binaries/releases/download/jdk/archive.zip",
                21
            )
            .is_err()
        );
        assert!(
            package_url(
                "https://github.com/other/temurin21-binaries/releases/download/jdk/archive.zip",
                21
            )
            .is_err()
        );
        assert!(
            package_url(
                "https://github.com/adoptium/temurin21-binaries/releases/download/jdk/archive.exe",
                21
            )
            .is_err()
        );
    }
}
