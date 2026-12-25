use crate::distribution::{Artifact, Module, Server};
use crate::layout::Layout;
use crate::preparation_cancel::LaunchCancellation;
use crate::storage::stage_file;
use md5::{Digest, Md5};
use reqwest::{StatusCode, Url, blocking::Client, redirect::Policy};
use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalArtifact {
    Missing,
    PresentWithoutChecksum,
    MatchesChecksum,
    ChecksumMismatch,
}

#[derive(Clone, Copy)]
enum Checksum<'a> {
    Md5(&'a str),
    Sha1(&'a str),
    Sha256(&'a str),
}

/// Inspect an existing file without changing it. MD5 is a legacy checksum,
/// not proof of authenticity. The caller resolves the path against a trusted game directory.
pub fn check_local_artifact(path: &Path, checksum: Option<&str>) -> io::Result<LocalArtifact> {
    check_file(path, checksum.map(Checksum::Md5))
}

fn check_file(path: &Path, checksum: Option<Checksum<'_>>) -> io::Result<LocalArtifact> {
    if let Some(checksum) = checksum {
        let (expected, length) = match checksum {
            Checksum::Md5(hash) => (hash, 32),
            Checksum::Sha1(hash) => (hash, 40),
            Checksum::Sha256(hash) => (hash, 64),
        };
        if expected.len() != length || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid artifact checksum",
            ));
        }
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(LocalArtifact::Missing),
        Err(error) => return Err(error),
    }
    let Some(checksum) = checksum else {
        return Ok(LocalArtifact::PresentWithoutChecksum);
    };
    let mut file = File::open(path)?;
    let matches = match checksum {
        Checksum::Md5(expected) => stream_matches::<Md5>(&mut file, expected)?,
        Checksum::Sha1(expected) => stream_matches::<sha1::Sha1>(&mut file, expected)?,
        Checksum::Sha256(expected) => stream_matches::<sha2::Sha256>(&mut file, expected)?,
    };
    Ok(if matches {
        LocalArtifact::MatchesChecksum
    } else {
        LocalArtifact::ChecksumMismatch
    })
}

fn stream_matches<D: Digest>(file: &mut File, expected: &str) -> io::Result<bool> {
    let mut hasher = D::new();
    let mut buffer = [0; 16 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let mut actual = String::with_capacity(expected.len());
    for byte in hasher.finalize() {
        write!(actual, "{byte:02x}").expect("formatting into a String does not fail");
    }
    Ok(actual.eq_ignore_ascii_case(expected))
}

/// Publish a completed download only after its size and optional Nebula checksum match.
/// The destination must be inside a trusted game directory with writes serialized by the caller.
pub fn install_artifact(path: &Path, artifact: &Artifact, source: impl Read) -> io::Result<()> {
    install_with_checksum(
        path,
        artifact.size,
        artifact.md5.as_deref().map(Checksum::Md5),
        source,
        &LaunchCancellation::default(),
    )
}

fn install_with_checksum(
    path: &Path,
    size: u64,
    checksum: Option<Checksum<'_>>,
    mut source: impl Read,
    cancel: &LaunchCancellation,
) -> io::Result<()> {
    cancel.check()?;
    match check_file(path, checksum)? {
        LocalArtifact::MatchesChecksum | LocalArtifact::PresentWithoutChecksum => return Ok(()),
        LocalArtifact::Missing | LocalArtifact::ChecksumMismatch => {}
    }

    let (mut staged, path) = stage_file(path)?;
    let guarded = |buffer: &mut [u8]| {
        cancel.check()?;
        source.read(buffer)
    };
    struct Reader<F>(F);
    impl<F: FnMut(&mut [u8]) -> io::Result<usize>> Read for Reader<F> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            (self.0)(buffer)
        }
    }
    let mut guarded = Reader(guarded);
    let written = io::copy(&mut guarded.by_ref().take(size), &mut staged)?;
    if written != size || guarded.read(&mut [0])? != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "artifact size mismatch",
        ));
    }
    staged.as_file().sync_all()?;
    if checksum.is_some() && check_file(staged.path(), checksum)? != LocalArtifact::MatchesChecksum
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "artifact MD5 mismatch",
        ));
    }

    // Without a checksum, never replace an existing file, even if it appeared during the write.
    cancel.check()?;
    let result = if checksum.is_some() {
        staged.persist(path)
    } else {
        staged.persist_noclobber(path)
    };
    result.map(|_| ()).map_err(|failure| failure.error)
}

/// Synchronous transport: call from a worker, never from the async runtime or UI thread.
pub struct ArtifactDownloader(Client);

impl ArtifactDownloader {
    pub fn new() -> io::Result<Self> {
        blocking_client().map(Self)
    }

    /// Install or repair all catalog artifacts (including optional mods kept in the shared store).
    /// Catalog paths are preflighted before the first transfer. Writes are atomic per artifact.
    pub fn repair_server(&self, layout: &Layout, server: &Server) -> io::Result<RepairReport> {
        self.repair_server_with_progress(layout, server, &LaunchCancellation::default(), |_, _| {})
    }

    pub(crate) fn repair_server_with_progress(
        &self,
        layout: &Layout,
        server: &Server,
        cancel: &LaunchCancellation,
        mut progress: impl FnMut(usize, usize),
    ) -> io::Result<RepairReport> {
        let artifacts = server_artifacts(layout, server)?;
        let total = artifacts.len();
        progress(0, total);
        let mut report = RepairReport::default();
        for (path, artifact, url) in artifacts {
            if repair_from_url(
                &self.0,
                &path,
                artifact.size,
                artifact.md5.as_deref().map(Checksum::Md5),
                url,
                cancel,
            )? {
                report.repaired += 1;
            } else {
                report.unchanged += 1;
            }
            progress(report.repaired + report.unchanged, total);
        }
        Ok(report)
    }

    /// Repair a file in a trusted game directory. Returns false when no transfer was needed.
    pub fn repair(&self, path: &Path, artifact: &Artifact) -> io::Result<bool> {
        let url = artifact_url(artifact)?;
        repair_from(&self.0, path, artifact, url)
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RepairReport {
    pub repaired: usize,
    pub unchanged: usize,
}

fn server_artifacts<'a>(
    layout: &Layout,
    server: &'a Server,
) -> io::Result<Vec<(std::path::PathBuf, &'a Artifact, Url)>> {
    let mut pending: Vec<&Module> = server.modules.iter().rev().collect();
    let mut paths = HashSet::new();
    let mut artifacts = Vec::new();
    while let Some(module) = pending.pop() {
        let path = layout.artifact_file_for_write(&server.id, module)?;
        if !paths.insert(path.to_string_lossy().to_lowercase()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "duplicate artifact destination",
            ));
        }
        artifacts.push((path, &module.artifact, artifact_url(&module.artifact)?));
        pending.extend(module.sub_modules.iter().rev());
    }
    Ok(artifacts)
}

fn artifact_url(artifact: &Artifact) -> io::Result<Url> {
    let url = Url::parse(&artifact.url)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid artifact URL"))?;
    if !trusted_artifact_url(&url) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "untrusted artifact URL",
        ));
    }
    Ok(url)
}

fn trusted_artifact_url(url: &Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some("storage.googleapis.com")
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
        && url
            .path()
            .starts_with("/launcher-2f69b.firebasestorage.app/launcher/")
}

pub(crate) fn blocking_client() -> io::Result<Client> {
    Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|error| io::Error::other(error.without_url()))
}

fn repair_from(client: &Client, path: &Path, artifact: &Artifact, url: Url) -> io::Result<bool> {
    repair_from_url(
        client,
        path,
        artifact.size,
        artifact.md5.as_deref().map(Checksum::Md5),
        url,
        &LaunchCancellation::default(),
    )
}

pub(crate) fn repair_sha1(
    client: &Client,
    path: &Path,
    size: u64,
    expected: &str,
    url: Url,
    cancel: &LaunchCancellation,
) -> io::Result<bool> {
    repair_from_url(
        client,
        path,
        size,
        Some(Checksum::Sha1(expected)),
        url,
        cancel,
    )
}

pub(crate) fn repair_sha256(
    client: &Client,
    path: &Path,
    size: u64,
    expected: &str,
    url: Url,
) -> io::Result<bool> {
    repair_from_url(
        client,
        path,
        size,
        Some(Checksum::Sha256(expected)),
        url,
        &LaunchCancellation::default(),
    )
}

fn repair_from_url(
    client: &Client,
    path: &Path,
    size: u64,
    checksum: Option<Checksum<'_>>,
    url: Url,
    cancel: &LaunchCancellation,
) -> io::Result<bool> {
    cancel.check()?;
    match check_file(path, checksum)? {
        LocalArtifact::MatchesChecksum | LocalArtifact::PresentWithoutChecksum => return Ok(false),
        LocalArtifact::Missing | LocalArtifact::ChecksumMismatch => {}
    }
    let response = client
        .get(url)
        .send()
        .map_err(|error| io::Error::other(error.without_url()))?;
    if response.status() != StatusCode::OK {
        return Err(io::Error::other(format!(
            "artifact HTTP {}",
            response.status()
        )));
    }
    if response
        .content_length()
        .is_some_and(|length| length != size)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "artifact HTTP size mismatch",
        ));
    }

    install_with_checksum(path, size, checksum, response, cancel).map_err(|error| {
        io::Error::new(
            error.kind(),
            "artifact download could not be validated or installed",
        )
    })?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "local timing benchmark; run in release mode on an otherwise idle machine"]
    fn measures_local_artifact_repair() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("artifact.jar");
        let bytes = vec![b'Z'; 16 * 1024 * 1024];
        let mut expected = artifact(Some("3e493d69d6e62091a878ce6e7019c0b3"));
        expected.size = bytes.len() as u64;
        let mut samples = Vec::new();
        for _ in 0..6 {
            fs::write(&path, &bytes[..bytes.len() - 1]).unwrap();
            let started = std::time::Instant::now();
            install_artifact(&path, &expected, bytes.as_slice()).unwrap();
            samples.push(started.elapsed().as_micros());
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
        println!("local repair (microseconds): {samples:?}");
    }

    #[test]
    fn cancelling_an_active_transfer_keeps_previous_file_and_cleans_staging() {
        struct CancelsOnRead<'a>(&'a LaunchCancellation);
        impl Read for CancelsOnRead<'_> {
            fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
                self.0.cancel();
                output[0] = b'x';
                Ok(1)
            }
        }
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("artifact.jar");
        fs::write(&target, b"prior").unwrap();
        let cancel = LaunchCancellation::default();
        let result = install_with_checksum(
            &target,
            5,
            Some(Checksum::Md5("5D41402ABC4B2A76B9719D911017C592")),
            CancelsOnRead(&cancel),
            &cancel,
        );
        assert!(result.is_err());
        assert_eq!(fs::read(target).unwrap(), b"prior");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn distinguishes_absent_corrupt_and_unverified_files_without_modifying_them() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("artifact.jar");
        let checksum = "5D41402ABC4B2A76B9719D911017C592";
        assert_eq!(
            check_local_artifact(&path, Some(checksum)).unwrap(),
            LocalArtifact::Missing
        );
        fs::write(&path, b"hello").unwrap();
        assert_eq!(
            check_local_artifact(&path, Some(checksum)).unwrap(),
            LocalArtifact::MatchesChecksum
        );
        fs::write(&path, b"other").unwrap();
        assert_eq!(
            check_local_artifact(&path, Some(checksum)).unwrap(),
            LocalArtifact::ChecksumMismatch
        );
        assert_eq!(
            check_local_artifact(&path, None).unwrap(),
            LocalArtifact::PresentWithoutChecksum
        );
        assert_eq!(fs::read(&path).unwrap(), b"other");
    }

    #[test]
    fn refuses_invalid_metadata_and_non_file_targets() {
        let folder = tempfile::tempdir().unwrap();
        let absent = folder.path().join("absent");
        assert_eq!(
            check_local_artifact(&absent, Some("invalid"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            check_local_artifact(folder.path(), None)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
    }

    fn artifact(checksum: Option<&str>) -> Artifact {
        Artifact {
            size: 5,
            md5: checksum.map(str::to_owned),
            url: String::new(),
            path: None,
        }
    }

    #[test]
    fn installs_missing_files_and_replaces_corrupt_files_only_after_validation() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("artifact.jar");
        let expected = artifact(Some("5d41402abc4b2a76b9719d911017c592"));
        install_artifact(&path, &expected, &b"hello"[..]).unwrap();
        fs::write(&path, b"original").unwrap();
        for input in [&b"tiny"[..], &b"hello!"[..], &b"other"[..]] {
            let error = install_artifact(&path, &expected, input).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            assert_eq!(fs::read(&path).unwrap(), b"original");
            assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
        }
        let interrupted = (&b"he"[..]).chain(FailedRead);
        assert_eq!(
            install_artifact(&path, &expected, interrupted)
                .unwrap_err()
                .kind(),
            io::ErrorKind::ConnectionReset
        );
        assert_eq!(fs::read(&path).unwrap(), b"original");
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
        install_artifact(&path, &expected, &b"hello"[..]).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"hello");
    }

    struct FailedRead;

    impl Read for FailedRead {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::ConnectionReset.into())
        }
    }

    #[test]
    fn preserves_local_changes_for_files_without_checksum() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("options.txt");
        let expected = artifact(None);
        install_artifact(&path, &expected, &b"hello"[..]).unwrap();
        fs::write(&path, b"local preferences").unwrap();
        install_artifact(&path, &expected, FailedRead).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"local preferences");
    }

    #[cfg(windows)]
    #[test]
    fn publishes_download_to_a_windows_path_longer_than_max_path() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder
            .path()
            .join("nested-directory/".repeat(13))
            .join("listenablefuture-9999.0-empty-to-avoid-conflict-with-guava.jar");
        assert!(path.as_os_str().len() > 260);
        let expected = artifact(Some("5d41402abc4b2a76b9719d911017c592"));
        install_artifact(&path, &expected, &b"hello"[..]).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"hello");
    }

    #[test]
    fn refuses_to_clobber_a_hashless_file_created_during_staging() {
        struct ConcurrentWrite<'a>(&'a Path);

        impl Read for ConcurrentWrite<'_> {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                fs::write(self.0, b"local")?;
                Ok(0)
            }
        }

        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("options.txt");
        let mut expected = artifact(None);
        expected.size = 0;
        let error = install_artifact(&path, &expected, ConcurrentWrite(&path)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"local");
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    #[test]
    fn restricts_downloads_to_the_production_bucket() {
        for url in [
            "http://storage.googleapis.com/launcher-2f69b.firebasestorage.app/launcher/file",
            "https://storage.googleapis.com/launcher-2f69b.firebasestorage.app.evil/launcher/file",
            "https://storage.googleapis.com/launcher-2f69b.firebasestorage.app/other/file",
            "https://storage.googleapis.com:8443/launcher-2f69b.firebasestorage.app/launcher/file",
            "https://user:pass@storage.googleapis.com/launcher-2f69b.firebasestorage.app/launcher/file",
        ] {
            assert!(!trusted_artifact_url(&Url::parse(url).unwrap()));
        }
        assert!(trusted_artifact_url(
            &Url::parse(
                "https://storage.googleapis.com/launcher-2f69b.firebasestorage.app/launcher/file"
            )
            .unwrap()
        ));
    }

    #[test]
    fn repairs_through_http_and_preserves_bad_files_on_response_failure() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;

        let client = Client::builder()
            .no_proxy()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap();
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("artifact.jar");
        let expected = artifact(Some("5d41402abc4b2a76b9719d911017c592"));
        let serve = |status: &str, body: &[u8]| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = Url::parse(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
            let header =
                format!("HTTP/1.1 {status}\r\nContent-Length: 5\r\nConnection: close\r\n\r\n");
            let body = body.to_vec();
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut request = BufReader::new(&mut socket);
                let mut line = String::new();
                while request.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
                    line.clear();
                }
                socket.write_all(header.as_bytes()).unwrap();
                socket.write_all(&body).unwrap();
            });
            let result = repair_from(&client, &path, &expected, url);
            server.join().unwrap();
            result
        };
        assert!(serve("200 OK", b"hello").unwrap());
        assert_eq!(fs::read(&path).unwrap(), b"hello");
        fs::write(&path, b"bad").unwrap();
        assert!(serve("200 OK", b"tiny").is_err());
        assert!(serve("200 OK", b"other").is_err());
        assert!(serve("302 Found", b"hello").is_err());
        assert!(serve("404 Not Found", b"hello").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"bad");
        assert!(serve("200 OK", b"hello").unwrap());

        let offline = Url::parse("http://127.0.0.1:1").unwrap();
        assert!(!repair_from(&client, &path, &expected, offline).unwrap());
    }

    #[test]
    fn preflights_nested_paths_and_never_writes_through_an_unusable_directory() {
        use crate::{distribution::Distribution, settings::Settings};
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path().to_path_buf(), &Settings::default()).unwrap();
        let mut distribution = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap();
        let server = &mut distribution.servers[0];
        server.modules.truncate(1);
        server.modules[0].sub_modules.truncate(1);
        server.modules[0].sub_modules[0].sub_modules.clear();
        server.modules[0].artifact.url =
            "https://storage.googleapis.com/launcher-2f69b.firebasestorage.app/launcher/l.jar"
                .into();
        server.modules[0].sub_modules[0].artifact.url = server.modules[0].artifact.url.clone();
        let plan = server_artifacts(&layout, server).unwrap();
        assert_eq!(plan.len(), 2);
        assert!(
            plan[0]
                .0
                .starts_with(tmp.path().join("game/common/libraries"))
        );
        assert!(
            plan[1]
                .0
                .starts_with(tmp.path().join("game/common/versions"))
        );
        assert!(!tmp.path().join("game").exists());
        let root = tmp.path().join("game");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("common"), b"existing").unwrap();
        assert_eq!(
            server_artifacts(&layout, server).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(fs::read(root.join("common")).unwrap(), b"existing");
    }
}
