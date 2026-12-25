use crate::{
    distribution::{Server, checked_component},
    layout::{InstanceContent, Layout, is_link},
};
use serde::Serialize;
use std::{collections::HashSet, fs, io, path::Path};

const DISABLED: &str = ".disabled";

#[derive(Debug, Serialize)]
pub struct LocalMod {
    pub filename: String,
    pub name: String,
    pub enabled: bool,
}

fn parse(filename: String) -> Option<LocalMod> {
    checked_component(&filename).ok()?;
    let disabled = filename.strip_suffix(DISABLED);
    let name = disabled.unwrap_or(&filename);
    let (stem, extension) = name.rsplit_once('.')?;
    if stem.is_empty() || !extension.eq_ignore_ascii_case("jar") {
        return None;
    }
    Some(LocalMod {
        name: name.to_owned(),
        enabled: disabled.is_none(),
        filename,
    })
}

fn instance_mods(
    layout: &Layout,
    server: &Server,
) -> io::Result<(std::path::PathBuf, Vec<LocalMod>)> {
    let folder = layout.instance_content_dir(&server.id, InstanceContent::Mods)?;
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((folder, Vec::new())),
        Err(error) => return Err(error),
    };
    let managed = managed_names(layout, server, &folder)?;
    let mut mods = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Some(item) = entry.file_name().into_string().ok().and_then(parse) else {
            continue;
        };
        if item.managed_by(&managed) {
            continue;
        }
        let metadata = entry.metadata()?;
        if metadata.is_file() && !is_link(&metadata) {
            mods.push(item);
        }
    }
    mods.sort_unstable_by(|left, right| left.filename.cmp(&right.filename));
    Ok((folder, mods))
}

impl LocalMod {
    fn managed_by(&self, managed: &HashSet<String>) -> bool {
        let name = self.name.to_lowercase();
        managed.contains(&name) || managed.contains(&format!("{name}{DISABLED}"))
    }
}

fn managed_names(layout: &Layout, server: &Server, folder: &Path) -> io::Result<HashSet<String>> {
    let folder_key = folder.to_string_lossy().to_lowercase();
    let mut pending: Vec<_> = server.modules.iter().collect();
    let mut managed = HashSet::new();
    while let Some(module) = pending.pop() {
        let file = layout.artifact_file(&server.id, module).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid catalog artifact path")
        })?;
        if let Some(name) = file.file_name()
            && file
                .parent()
                .is_some_and(|parent| parent.to_string_lossy().to_lowercase() == folder_key)
        {
            managed.insert(name.to_string_lossy().to_lowercase());
        }
        pending.extend(&module.sub_modules);
    }
    Ok(managed)
}

#[cfg(windows)]
pub fn import_disabled(layout: &Layout, server: &Server, source: &Path) -> io::Result<()> {
    let item = source
        .file_name()
        .and_then(|s| s.to_str())
        .and_then(|s| parse(s.to_owned()))
        .filter(|item| item.enabled)
        .ok_or(io::ErrorKind::InvalidInput)?;
    let metadata = source.symlink_metadata()?;
    if !metadata.is_file() || is_link(&metadata) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let folder = layout.instance_content_dir(&server.id, InstanceContent::Mods)?;
    if item.managed_by(&managed_names(layout, server, &folder)?) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let folder = layout
        .create_instance_content_dir(&server.id, InstanceContent::Mods)?
        .canonicalize()?;
    let target = folder.join(format!("{}{DISABLED}", item.name));
    if folder.join(&item.name).try_exists()? || target.try_exists()? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let mut staged = tempfile::NamedTempFile::new_in(&folder)?;
    io::copy(&mut fs::File::open(source)?, &mut staged)?;
    let archive =
        zip::ZipArchive::new(staged.as_file_mut()).map_err(|_| io::ErrorKind::InvalidData)?;
    if !archive.file_names().any(|name| {
        matches!(
            name.as_deref(),
            Ok("META-INF/neoforge.mods.toml" | "META-INF/mods.toml")
        )
    }) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    drop(archive);
    staged
        .persist_noclobber(target)
        .map_err(|failure| failure.error)?;
    Ok(())
}

pub fn list(layout: &Layout, server: &Server) -> io::Result<Vec<LocalMod>> {
    instance_mods(layout, server).map(|(_, mods)| mods)
}

fn find_local(
    layout: &Layout,
    server: &Server,
    filename: &str,
) -> io::Result<(std::path::PathBuf, LocalMod)> {
    let (folder, files) = instance_mods(layout, server)?;
    let item = files
        .into_iter()
        .find(|item| item.filename == filename)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "local mod is not available"))?;
    Ok((folder, item))
}

#[cfg(windows)]
pub fn recycle(layout: &Layout, server: &Server, filename: &str) -> io::Result<()> {
    use windows::{
        Win32::{System::Com::*, UI::Shell::*},
        core::HSTRING,
    };

    let (folder, item) = find_local(layout, server, filename)?;
    let path = folder.join(item.filename);
    // Shell operations need their own STA, not the async worker's COM apartment.
    std::thread::Builder::new()
        .spawn(move || -> io::Result<()> {
            let run = || -> windows::core::Result<()> {
                unsafe {
                    let file: IShellItem =
                        SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None)?;
                    let bin: IShellItem =
                        SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None)?;
                    let source: ITransferSource =
                        file.GetParent()?.BindToHandler(None, &BHID_Transfer)?;
                    // DeleteItem can permanently delete when the volume cannot recycle.
                    source.RecycleItem(&file, &bin, TSF_NORMAL.0 as u32)?;
                    Ok(())
                }
            };
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
            let result = run();
            unsafe { CoUninitialize() };
            result.map_err(Into::into)
        })?
        .join()
        .map_err(|_| io::Error::other("shell operation failed"))?
}

pub fn toggle(
    layout: &Layout,
    server: &Server,
    filename: &str,
    enabled: bool,
) -> io::Result<LocalMod> {
    let (folder, mut item) = find_local(layout, server, filename)?;
    if item.enabled != enabled {
        let destination = if enabled {
            item.name.clone()
        } else {
            format!("{}{DISABLED}", item.name)
        };
        let folder = folder.canonicalize()?;
        rename_without_replacing(&folder.join(filename), &folder.join(&destination))?;
        item.filename = destination;
        item.enabled = enabled;
    }
    Ok(item)
}

#[cfg(windows)]
fn rename_without_replacing(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::MoveFileW;
    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain([0])
            .collect::<Vec<_>>()
    };
    let (source, destination) = (wide(source), wide(destination));
    // Both paths are validated children of the same folder and NUL terminated.
    if unsafe { MoveFileW(source.as_ptr(), destination.as_ptr()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn rename_without_replacing(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "local mod toggles are only supported on Windows",
    ))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::{distribution::Distribution, settings::Settings};

    #[test]
    fn imports_a_disabled_copy_only_for_unmanaged_mod_archives() {
        use std::io::Write;
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path().to_path_buf(), &Settings::default()).unwrap();
        let mut server = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap()
        .servers
        .remove(0);
        let source = tmp.path().join("Extra.JAR");
        fs::write(&source, b"not a jar").unwrap();
        assert!(import_disabled(&layout, &server, &source).is_err());
        let folder = layout
            .instance_content_dir(&server.id, InstanceContent::Mods)
            .unwrap();
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
        let mut jar = zip::ZipWriter::new(fs::File::create(&source).unwrap());
        jar.start_file(
            "META-INF/neoforge.mods.toml",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        jar.write_all(b"fixture").unwrap();
        drop(jar.finish().unwrap());
        let original = fs::read(&source).unwrap();
        import_disabled(&layout, &server, &source).unwrap();
        assert_eq!(fs::read(&source).unwrap(), original);
        assert_eq!(
            fs::read(folder.join("Extra.JAR.disabled")).unwrap(),
            original
        );
        assert!(import_disabled(&layout, &server, &source).is_err());
        toggle(&layout, &server, "Extra.JAR.disabled", true).unwrap();
        assert!(import_disabled(&layout, &server, &source).is_err());
        assert_eq!(fs::read(folder.join("Extra.JAR")).unwrap(), original);
        server.modules.push(
            serde_json::from_value(serde_json::json!({
                "id": "owned.jar", "name": "managed", "type": "File",
                "artifact": {"size": 1, "path": "MODS/Owned.jar", "url": "https://example.invalid"}
            }))
            .unwrap(),
        );
        let owned = tmp.path().join("owned.jar");
        fs::copy(&source, &owned).unwrap();
        assert_eq!(
            import_disabled(&layout, &server, &owned)
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
    }

    #[test]
    fn lists_only_local_jars_and_toggles_without_overwriting() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path().to_path_buf(), &Settings::default()).unwrap();
        let mut server = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap()
        .servers
        .remove(0);
        server.modules.push(serde_json::from_value(serde_json::json!({
            "id": "managed.jar", "name": "managed", "type": "File",
            "artifact": {"size": 1, "path": "MODS/Managed.jar", "url": "https://example.invalid"}
        })).unwrap());
        assert!(list(&layout, &server).unwrap().is_empty());
        let folder = layout
            .create_instance_content_dir(&server.id, InstanceContent::Mods)
            .unwrap();
        fs::write(folder.join("local.jar"), b"one").unwrap();
        fs::write(folder.join("managed.jar"), b"managed").unwrap();
        fs::write(folder.join("notes.txt"), b"notes").unwrap();
        fs::create_dir(folder.join("directory.jar")).unwrap();

        let entries = list(&layout, &server).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].filename, "local.jar");
        assert!(entries[0].enabled);
        assert!(toggle(&layout, &server, "managed.jar", false).is_err());
        assert!(toggle(&layout, &server, "../local.jar", false).is_err());
        #[cfg(windows)]
        for invalid in [
            "managed.jar",
            "../local.jar",
            "notes.txt",
            "directory.jar",
            "missing.jar",
        ] {
            assert_eq!(
                recycle(&layout, &server, invalid).unwrap_err().kind(),
                io::ErrorKind::NotFound
            );
        }
        let new = toggle(&layout, &server, "local.jar", false).unwrap();
        assert_eq!(new.filename, "local.jar.disabled");
        assert!(!new.enabled && !folder.join("local.jar").exists());
        fs::write(folder.join("local.jar"), b"two").unwrap();
        assert_eq!(
            toggle(&layout, &server, &new.filename, true)
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(folder.join(new.filename)).unwrap(), b"one");
        assert_eq!(fs::read(folder.join("local.jar")).unwrap(), b"two");
    }
}
