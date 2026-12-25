use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Distribution {
    pub version: String,
    pub rss: String,
    pub discord: Option<serde_json::Value>,
    pub servers: Vec<Server>,
}

impl Distribution {
    pub fn from_json(bytes: &[u8]) -> serde_json::Result<Self> {
        serde_json::from_slice(bytes)
    }

    pub fn main_server(&self) -> Option<&Server> {
        self.servers
            .iter()
            .find(|server| server.main_server)
            .or_else(|| self.servers.first())
    }

    pub fn selected_server(&self, id: Option<&str>) -> Option<&Server> {
        match id {
            Some(id) => self.servers.iter().find(|server| server.id == id),
            None => self.main_server(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub icon: String,
    pub version: String,
    pub address: String,
    pub minecraft_version: String,
    pub discord: Option<serde_json::Value>,
    pub java_options: Option<JavaOptions>,
    #[serde(default)]
    pub main_server: bool,
    pub autoconnect: bool,
    pub modules: Vec<Module>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaOptions {
    pub distribution: Option<String>,
    pub supported: Option<String>,
    pub suggested_major: Option<u32>,
    #[serde(default)]
    pub platform_options: Vec<JavaPlatformOptions>,
    pub ram: Option<Ram>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaPlatformOptions {
    pub platform: String,
    pub architecture: Option<String>,
    pub distribution: Option<String>,
    pub supported: Option<String>,
    pub suggested_major: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Ram {
    pub recommended: Option<u32>,
    pub minimum: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum ModuleType {
    Library,
    ForgeHosted,
    Forge,
    Fabric,
    LiteLoader,
    ForgeMod,
    FabricMod,
    LiteMod,
    File,
    VersionManifest,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Module {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ModuleType,
    pub classpath: Option<bool>,
    pub required: Option<Required>,
    pub artifact: Artifact,
    #[serde(default)]
    pub sub_modules: Vec<Module>,
}

#[derive(Debug, Deserialize)]
pub struct Required {
    pub value: Option<bool>,
    #[serde(rename = "def")]
    pub enabled_by_default: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct Artifact {
    pub size: u64,
    #[serde(rename = "MD5")]
    pub md5: Option<String>,
    pub url: String,
    pub path: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactRoot {
    Common,
    Instance,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ArtifactLocation {
    pub root: ArtifactRoot,
    pub relative_path: PathBuf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocationError {
    InvalidCoordinate,
    UnsafePath,
}

impl Module {
    pub fn includes_in_classpath(&self) -> bool {
        self.classpath.unwrap_or(true)
    }

    pub fn is_required(&self) -> bool {
        self.required
            .as_ref()
            .and_then(|required| required.value)
            .unwrap_or(true)
    }

    pub fn is_enabled_by_default(&self) -> bool {
        self.is_required()
            || self
                .required
                .as_ref()
                .and_then(|required| required.enabled_by_default)
                .unwrap_or(true)
    }

    pub fn artifact_location(&self) -> Result<ArtifactLocation, LocationError> {
        use ModuleType::*;
        let (root, directory) = match self.kind {
            VersionManifest => {
                let version = checked_component(&self.id)?;
                return Ok(ArtifactLocation {
                    root: ArtifactRoot::Common,
                    relative_path: PathBuf::from("versions")
                        .join(version)
                        .join(format!("{version}.json")),
                });
            }
            Library | Forge | ForgeHosted | Fabric | LiteLoader => {
                (ArtifactRoot::Common, "libraries")
            }
            ForgeMod | LiteMod => (ArtifactRoot::Common, "modstore"),
            FabricMod => (ArtifactRoot::Common, "mods/fabric"),
            File => (ArtifactRoot::Instance, ""),
        };
        let relative = match self.artifact.path.as_deref() {
            Some(path) => path
                .split('/')
                .map(checked_component)
                .collect::<Result<PathBuf, _>>()?,
            None => maven_path(&self.id)?,
        };
        Ok(ArtifactLocation {
            root,
            relative_path: PathBuf::from(directory).join(relative),
        })
    }
}

fn maven_path(id: &str) -> Result<PathBuf, LocationError> {
    let (coordinates, extension) = id.split_once('@').unwrap_or((id, "jar"));
    if extension.contains('@') {
        return Err(LocationError::InvalidCoordinate);
    }
    let parts: Vec<_> = coordinates.split(':').collect();
    let (group, artifact, version, classifier) = match parts.as_slice() {
        [group, artifact, version] => (*group, *artifact, *version, None),
        [group, artifact, version, classifier] => (*group, *artifact, *version, Some(*classifier)),
        _ => return Err(LocationError::InvalidCoordinate),
    };
    let mut dir = group
        .split('.')
        .map(checked_component)
        .collect::<Result<PathBuf, _>>()?;
    dir.push(checked_component(artifact)?);
    dir.push(checked_component(version)?);
    let extension = checked_component(extension)?;
    let filename = match classifier {
        Some(classifier) => format!(
            "{artifact}-{version}-{}.{extension}",
            checked_component(classifier)?
        ),
        None => format!("{artifact}-{version}.{extension}"),
    };
    dir.push(checked_component(&filename)?);
    Ok(dir)
}

// Catalog paths use forward slashes and must map to a single safe component on all target OSes.
pub(crate) fn checked_component(component: &str) -> Result<&str, LocationError> {
    let stem = component
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let device = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        .is_some_and(|number| {
            matches!(
                number,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        });
    if component.is_empty()
        || component.ends_with(['.', ' '])
        || component.contains(['/', '\\', ':', '"', '*', '?', '<', '>', '|'])
        || component.chars().any(char::is_control)
        || device
    {
        return Err(LocationError::UnsafePath);
    }
    Ok(component)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Distribution {
        Distribution::from_json(include_bytes!(
            "../../docs/fixtures/distribution-v1.0.116.sanitized.json"
        ))
        .unwrap()
    }

    #[test]
    fn selected_server_uses_default_only_without_a_saved_id() {
        let mut distribution = fixture();
        let mut alternative = fixture().servers.remove(0);
        alternative.id = "alternative".into();
        alternative.main_server = false;
        distribution.servers.push(alternative);

        assert!(distribution.selected_server(None).unwrap().main_server);
        assert_eq!(
            distribution
                .selected_server(Some("alternative"))
                .unwrap()
                .id,
            "alternative"
        );
        assert!(distribution.selected_server(Some("missing")).is_none());
        distribution.servers.clear();
        assert!(distribution.selected_server(None).is_none());
    }

    #[test]
    fn reads_catalog_and_preserves_module_defaults() {
        let distribution = fixture();
        let server = distribution.main_server().unwrap();
        assert_eq!(server.minecraft_version, "1.21.1");
        assert_eq!(
            server.java_options.as_ref().unwrap().suggested_major,
            Some(21)
        );
        assert_eq!(server.modules.len(), 118);

        fn modules(items: &[Module]) -> Box<dyn Iterator<Item = &Module> + '_> {
            Box::new(
                items
                    .iter()
                    .flat_map(|item| std::iter::once(item).chain(modules(&item.sub_modules))),
            )
        }

        let all: Vec<_> = modules(&server.modules).collect();
        assert_eq!(all.len(), 170);
        assert_eq!(
            all.iter()
                .filter(|module| !module.includes_in_classpath())
                .count(),
            5
        );
        assert_eq!(all.iter().filter(|module| !module.is_required()).count(), 4);
        assert!(all.iter().all(|module| module.is_enabled_by_default()));
        assert!(all.iter().all(|module| module.artifact_location().is_ok()));
    }

    #[test]
    fn resolves_coordinates_and_non_maven_version_manifests() {
        let distribution = fixture();
        let loader = &distribution.main_server().unwrap().modules[0];
        assert_eq!(
            loader.artifact_location().unwrap(),
            ArtifactLocation {
                root: ArtifactRoot::Common,
                relative_path: PathBuf::from(
                    "libraries/fixture/example/artefacto-1/21.1.248/artefacto-1-21.1.248-universal.jar"
                )
            }
        );
        let manifest = &loader.sub_modules[0];
        assert_eq!(
            manifest.artifact_location().unwrap().relative_path,
            PathBuf::from("versions/21.1.248/21.1.248.json")
        );
    }

    #[test]
    fn rejects_non_portable_artifact_paths() {
        let mut distribution = fixture();
        let module = &mut distribution.servers[0].modules[0];
        for path in [
            "../outside.jar",
            "/tmp/file.jar",
            "C:/unsafe.jar",
            "bad\\dir/file",
            "dir/NUL.txt",
        ] {
            module.artifact.path = Some(path.into());
            assert_eq!(module.artifact_location(), Err(LocationError::UnsafePath));
        }
    }

    #[test]
    fn main_server_falls_back_to_first() {
        let mut distribution = fixture();
        distribution.servers[0].main_server = false;
        assert!(std::ptr::eq(
            distribution.main_server().unwrap(),
            &distribution.servers[0]
        ));
        distribution.servers.clear();
        assert!(distribution.main_server().is_none());
    }
}

pub mod cache;
pub mod remote;
