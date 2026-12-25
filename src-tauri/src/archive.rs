use crate::distribution::checked_component;
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, Read, Seek},
    path::{Path, PathBuf},
};
use tempfile::TempDir;

const MAX_ENTRIES: usize = 50_000;

/// Extract into a new private staging directory, never into an existing installation.
/// The returned directory is cleaned up on drop unless the caller explicitly retains it.
pub fn stage_zip(
    source: impl Read + Seek,
    parent: &Path,
    max_unpacked_bytes: u64,
) -> io::Result<TempDir> {
    let mut archive = zip::ZipArchive::new(source)?;
    if archive.len() > MAX_ENTRIES {
        return Err(invalid("ZIP has too many entries"));
    }
    let staged = TempDir::new_in(parent)?;
    let mut names = HashSet::new();
    let mut remaining = max_unpacked_bytes;
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let directory = file.is_dir();
        let relative = entry_path(file.name()?.as_ref(), directory)?;
        if file.is_symlink() || (!directory && !file.is_file()) {
            return Err(invalid("ZIP contains a link or unsupported file type"));
        }
        if !names.insert(relative.to_string_lossy().to_lowercase()) {
            return Err(invalid("ZIP contains a duplicate path"));
        }

        let target = staged.path().join(relative);
        if directory {
            fs::create_dir_all(&target)?;
            continue;
        }
        let length = file.size();
        if length > remaining || length == u64::MAX {
            return Err(invalid("ZIP exceeds its unpacked-size limit"));
        }
        fs::create_dir_all(target.parent().expect("validated staged path has a parent"))?;
        let mut destination = File::create_new(&target)?;
        let written = io::copy(&mut file.by_ref().take(length + 1), &mut destination)?;
        if written != length {
            return Err(invalid("ZIP entry size mismatch"));
        }
        remaining -= written;

        // Retain executable permission for runtime binaries, not special or writable archive modes.
        #[cfg(unix)]
        if file.unix_mode().is_some_and(|mode| mode & 0o111 != 0) {
            use std::os::unix::fs::PermissionsExt;
            destination.set_permissions(fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(staged)
}

fn entry_path(name: &str, directory: bool) -> io::Result<PathBuf> {
    let name = if directory {
        name.strip_suffix('/').unwrap_or(name)
    } else {
        name
    };
    name.split('/')
        .map(checked_component)
        .collect::<Result<PathBuf, _>>()
        .map_err(|_| invalid("ZIP contains an unsafe path"))
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;

    fn package(link: bool) -> Cursor<Vec<u8>> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        writer.start_file("runtime/bin/java", opts).unwrap();
        writer.write_all(b"example").unwrap();
        if link {
            writer
                .add_symlink("runtime/link", "bin/java", opts)
                .unwrap();
        }
        writer.finish().unwrap()
    }

    #[test]
    fn stages_files_and_never_leaves_partial_extraction() {
        let root = TempDir::new().unwrap();
        let staged = stage_zip(package(false), root.path(), 7).unwrap();
        assert_eq!(
            fs::read(staged.path().join("runtime/bin/java")).unwrap(),
            b"example"
        );
        drop(staged);
        assert!(stage_zip(package(false), root.path(), 6).is_err());
        assert!(stage_zip(package(true), root.path(), 32).is_err());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn refuses_paths_that_are_not_portable_components() {
        for invalid in ["../outside", "/absolute", "project/NUL.txt", "a\\b", "a//b"] {
            assert!(entry_path(invalid, false).is_err());
        }
        assert_eq!(entry_path("a/b/", true).unwrap(), PathBuf::from("a/b"));
    }
}
