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
    temporary
        .persist(destination)
        .map_err(|failure| failure.error)?;
    Ok(())
}
