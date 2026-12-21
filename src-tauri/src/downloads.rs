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
}
