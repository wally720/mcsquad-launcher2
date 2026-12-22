use crate::{
    distribution::{ModuleType, Server, checked_component},
    launch::selected_modules,
    layout::{InstanceContent, Layout, is_link},
    settings::Settings,
    storage::write_atomically,
};
use serde::Serialize;
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

const CONFIG: &str = "config/iris.properties";
const CONFIG_LIMIT: u64 = 64 * 1024;

#[derive(Serialize)]
pub struct ShaderSelection {
    supported: bool,
    packs: Vec<String>,
    selected: Option<String>,
}

fn supports_iris(server: &Server, settings: &Settings) -> bool {
    let defaults = Default::default();
    selected_modules(
        &server.modules,
        settings.optional_mods.get(&server.id).unwrap_or(&defaults),
    )
    .iter()
    .any(|module| {
        module.kind == ModuleType::ForgeMod && module.id.split(':').nth(1) == Some("iris")
    })
}

fn candidates(layout: &Layout, server: &Server) -> io::Result<Vec<String>> {
    let directory = layout.instance_content_dir(&server.id, InstanceContent::Shaderpacks)?;
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if checked_component(&name).is_err() {
            continue;
        }
        let metadata = entry.metadata()?;
        if !is_link(&metadata)
            && ((metadata.is_file() && name.ends_with(".zip"))
                || (metadata.is_dir()
                    && fs::symlink_metadata(entry.path().join("shaders"))
                        .is_ok_and(|child| child.is_dir() && !is_link(&child))))
        {
            names.push(name);
        }
    }
    names.sort_unstable();
    Ok(names)
}

fn read_config(path: &Path) -> io::Result<Vec<(String, String)>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.take(CONFIG_LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > CONFIG_LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Iris configuration exceeds the limit",
        ));
    }
    javaproperties::parse(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn selected(properties: &[(String, String)]) -> Option<String> {
    let last = |key| {
        properties
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    };
    if last("enableShaders").is_some_and(|value| value == "false") {
        return None;
    }
    last("shaderPack")
        .filter(|name| checked_component(name).is_ok() && name.as_str() != "(internal)")
        .cloned()
}

pub fn list(layout: &Layout, server: &Server, settings: &Settings) -> io::Result<ShaderSelection> {
    let supported = supports_iris(server, settings);
    let (packs, selected) = if supported {
        let config = layout.instance_file_for_write(&server.id, CONFIG)?;
        (
            candidates(layout, server)?,
            selected(&read_config(&config)?),
        )
    } else {
        (Vec::new(), None)
    };
    Ok(ShaderSelection {
        supported,
        packs,
        selected,
    })
}

pub fn save(
    layout: &Layout,
    server: &Server,
    settings: &Settings,
    pack: Option<String>,
) -> io::Result<()> {
    if !supports_iris(server, settings) {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Iris is not enabled for this server",
        ));
    }
    if let Some(name) = &pack
        && !candidates(layout, server)?.contains(name)
    {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "shader pack is not available",
        ));
    }
    let config = layout.instance_file_for_write(&server.id, CONFIG)?;
    let key = config.to_string_lossy().to_lowercase();
    let mut modules: Vec<_> = server.modules.iter().collect();
    while let Some(module) = modules.pop() {
        let artifact: PathBuf = layout.artifact_file(&server.id, module).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid catalog artifact path")
        })?;
        if artifact.to_string_lossy().to_lowercase() == key {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Iris configuration is managed by the catalog",
            ));
        }
        modules.extend(&module.sub_modules);
    }
    let mut properties = read_config(&config)?;
    properties.retain(|(key, _)| key != "enableShaders" && (pack.is_none() || key != "shaderPack"));
    properties.push(("enableShaders".into(), pack.is_some().to_string()));
    if let Some(pack) = pack {
        properties.push(("shaderPack".into(), pack));
    }
    let bytes = javaproperties::Properties::from_pairs(properties).store_bytes(None);
    if bytes.len() as u64 > CONFIG_LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Iris configuration exceeds the limit",
        ));
    }
    write_atomically(&config, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distribution::Distribution;

    #[test]
    fn persists_only_the_iris_selection_for_a_valid_instance_pack() {
        let tmp = tempfile::tempdir().unwrap();
        let settings = Settings::default();
        let layout = Layout::new(tmp.path().to_path_buf(), &settings).unwrap();
        let mut server = Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap()
        .servers
        .remove(0);
        server
            .modules
            .retain(|module| module.id.split(':').nth(1) != Some("iris"));
        assert!(!list(&layout, &server, &settings).unwrap().supported);
        server.modules.push(
            serde_json::from_value(serde_json::json!({
                "id": "generated.forgemod:iris:1.8.14@jar", "name": "Iris", "type": "ForgeMod",
                "artifact": {"size": 1, "url": "https://example.invalid"}
            }))
            .unwrap(),
        );
        let folder = layout
            .create_instance_content_dir(&server.id, InstanceContent::Shaderpacks)
            .unwrap();
        let pack = "Café.zip";
        fs::write(folder.join(pack), b"test only").unwrap();
        fs::write(folder.join("ignored.txt"), b"ignore").unwrap();
        fs::create_dir_all(folder.join("unpacked/shaders")).unwrap();
        let config = layout.instance_file_for_write(&server.id, CONFIG).unwrap();
        write_atomically(
            &config,
            b"colorSpace=SRGB\r\ncustom=uno\\\r\n  dos\r\nshaderPack=previous.zip\r\n",
        )
        .unwrap();

        let initial = list(&layout, &server, &settings).unwrap();
        assert_eq!(initial.packs, [pack, "unpacked"]);
        assert_eq!(initial.selected.as_deref(), Some("previous.zip"));
        assert!(save(&layout, &server, &settings, Some("../Café.zip".into())).is_err());
        save(&layout, &server, &settings, Some(pack.into())).unwrap();
        assert_eq!(
            list(&layout, &server, &settings)
                .unwrap()
                .selected
                .as_deref(),
            Some(pack)
        );
        save(&layout, &server, &settings, None).unwrap();
        assert!(
            list(&layout, &server, &settings)
                .unwrap()
                .selected
                .is_none()
        );
        let parsed = read_config(&config).unwrap();
        for (key, value) in [
            ("colorSpace", "SRGB"),
            ("custom", "unodos"),
            ("shaderPack", pack),
        ] {
            assert!(parsed.contains(&(key.to_owned(), value.to_owned())));
        }
        assert!(folder.join(pack).is_file());
        let before = fs::read(&config).unwrap();
        server.modules.push(
            serde_json::from_value(serde_json::json!({
                "id": "iris.properties", "name": "Config", "type": "File",
                "artifact": {"size": 1, "url": "https://example.invalid", "path": "CONFIG/IRIS.properties"}
            })).unwrap(),
        );
        assert_eq!(
            save(&layout, &server, &settings, Some(pack.into()))
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(fs::read(config).unwrap(), before);
    }
}
