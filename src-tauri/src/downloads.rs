use crate::distribution::Artifact;
use md5::{Digest, Md5};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalArtifact {
    Missing,
    PresentWithoutChecksum,
    MatchesChecksum,
    ChecksumMismatch,
}

/// Inspect an existing file without changing it. MD5 is only the legacy Nebula checksum,
/// not proof of authenticity. The caller resolves the path against a trusted game directory.
pub fn check_local_artifact(path: &Path, checksum: Option<&str>) -> io::Result<LocalArtifact> {
    if checksum.is_some_and(|value| {
        value.len() != 32 || !value.bytes().all(|byte| byte.is_ascii_hexdigit())
    }) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid catalog MD5",
        ));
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

    let Some(expected) = checksum else {
        return Ok(LocalArtifact::PresentWithoutChecksum);
    };
    let mut file = File::open(path)?;
    let mut hasher = Md5::new();
    let mut buffer = [0; 16 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let actual = format!("{:032x}", u128::from_be_bytes(hasher.finalize().into()));
    Ok(if actual.eq_ignore_ascii_case(expected) {
        LocalArtifact::MatchesChecksum
    } else {
        LocalArtifact::ChecksumMismatch
    })
}

/// Publish a completed download only after its size and optional Nebula checksum match.
/// The destination must be inside a trusted game directory with writes serialized by the caller.
pub fn install_artifact(path: &Path, artifact: &Artifact, mut source: impl Read) -> io::Result<()> {
    let checksum = artifact.md5.as_deref();
    match check_local_artifact(path, checksum)? {
        LocalArtifact::MatchesChecksum | LocalArtifact::PresentWithoutChecksum => return Ok(()),
        LocalArtifact::Missing | LocalArtifact::ChecksumMismatch => {}
    }

    let directory = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(directory)?;
    let mut staged = tempfile::NamedTempFile::new_in(directory)?;
    let written = io::copy(&mut source.by_ref().take(artifact.size), &mut staged)?;
    if written != artifact.size || source.read(&mut [0])? != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "artifact size mismatch",
        ));
    }
    staged.as_file().sync_all()?;
    if checksum.is_some()
        && check_local_artifact(staged.path(), checksum)? != LocalArtifact::MatchesChecksum
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "artifact MD5 mismatch",
        ));
    }

    // Without a checksum, never replace an existing file, even if it appeared during the write.
    let result = if checksum.is_some() {
        staged.persist(path)
    } else {
        staged.persist_noclobber(path)
    };
    result.map(|_| ()).map_err(|failure| failure.error)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
