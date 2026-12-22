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
    let mut mods = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Some(item) = entry.file_name().into_string().ok().and_then(parse) else {
            continue;
        };
        let disabled = format!("{}{DISABLED}", item.name);
        if managed.contains(&item.name.to_lowercase()) || managed.contains(&disabled.to_lowercase())
        {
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

pub fn list(layout: &Layout, server: &Server) -> io::Result<Vec<LocalMod>> {
    instance_mods(layout, server).map(|(_, mods)| mods)
}

pub fn toggle(
    layout: &Layout,
    server: &Server,
    filename: &str,
    enabled: bool,
) -> io::Result<LocalMod> {
    let (folder, files) = instance_mods(layout, server)?;
    let mut item = files
        .into_iter()
        .find(|item| item.filename == filename)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "local mod is not available"))?;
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
