use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(crate) fn stage_file(destination: &Path) -> io::Result<(tempfile::NamedTempFile, PathBuf)> {
    let directory = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty());
    let directory = directory.unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(directory)?;
    // The native rename needs an extended-length path even when Rust file I/O succeeds.
    #[cfg(windows)]
    let parent = directory.canonicalize()?;
    #[cfg(windows)]
    let directory = parent.as_path();
    let filename = destination.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    Ok((
        tempfile::NamedTempFile::new_in(directory)?,
        directory.join(filename),
    ))
}

pub(crate) fn write_atomically(destination: &Path, bytes: &[u8]) -> io::Result<()> {
    let (mut temporary, destination) = stage_file(destination)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    // Windows can briefly deny replacement even while we hold the settings lock.
    #[cfg(windows)]
    for _ in 0..4 {
        match temporary.persist(&destination) {
            Ok(_) => return Ok(()),
            Err(failure) if failure.error.raw_os_error() == Some(5) => {
                temporary = failure.file;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(failure) => return Err(failure.error),
        }
    }
    temporary
        .persist(destination)
        .map_err(|failure| failure.error)?;
    Ok(())
}

#[cfg(all(test, windows))]
#[test]
fn denied_replacement_preserves_the_previous_file() {
    use std::os::windows::fs::OpenOptionsExt;

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.toml");
    fs::write(&path, b"original").unwrap();
    let guard = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&path)
        .unwrap();
    assert!(write_atomically(&path, b"replacement").is_err());
    drop(guard);
    assert_eq!(fs::read(&path).unwrap(), b"original");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}
