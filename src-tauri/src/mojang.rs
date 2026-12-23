use crate::{
    distribution::checked_component,
    downloads::{RepairReport, blocking_client, repair_sha1},
    layout::Layout,
    preparation_cancel::LaunchCancellation,
    storage::write_atomically,
};
use reqwest::{StatusCode, Url, blocking::Client};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha1::{Digest, Sha1};
use std::{
    collections::BTreeMap,
    fmt::Write,
    io::{self, Read},
};

const VERSION_INDEX: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const MAX_METADATA: u64 = 16 * 1024 * 1024;

#[derive(Debug)]
pub struct MojangMetadata {
    pub version: VersionMetadata,
    pub assets: BTreeMap<String, Asset>,
    version_json: Vec<u8>,
    asset_json: Vec<u8>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionMetadata {
    pub id: String,
    pub java_version: JavaMetadata,
    #[serde(rename = "type")]
    pub version_type: Option<String>,
    pub downloads: VersionDownloads,
    pub libraries: Vec<Library>,
    pub asset_index: AssetIndex,
    #[serde(default)]
    pub arguments: VersionArguments,
    pub logging: Option<Logging>,
}

#[derive(Debug, Default, Deserialize)]
pub struct VersionArguments {
    #[serde(default)]
    pub jvm: Vec<ManifestArgument>,
    #[serde(default)]
    pub game: Vec<ManifestArgument>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ManifestArgument {
    Literal(String),
    Conditional {
        rules: Vec<LibraryRule>,
        value: ArgumentValue,
    },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ArgumentValue {
    One(String),
    Many(Vec<String>),
}

#[derive(Debug, Deserialize)]
pub struct Logging {
    pub client: ClientLogging,
}

#[derive(Debug, Deserialize)]
pub struct ClientLogging {
    pub argument: String,
    pub file: LogDownload,
}

#[derive(Debug, Deserialize)]
pub struct LogDownload {
    pub id: String,
    #[serde(flatten)]
    pub download: Download,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaMetadata {
    pub component: String,
    pub major_version: u32,
}

#[derive(Debug, Deserialize)]
pub struct VersionDownloads {
    pub client: Download,
}

#[derive(Debug, Deserialize)]
pub struct Download {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct AssetIndex {
    pub id: String,
    #[serde(flatten)]
    pub download: Download,
}

#[derive(Debug, Deserialize)]
pub struct Library {
    pub name: String,
    pub downloads: LibraryDownloads,
    #[serde(default)]
    pub rules: Option<Vec<LibraryRule>>,
}

#[derive(Debug, Deserialize)]
pub struct LibraryDownloads {
    pub artifact: Option<LibraryArtifact>,
    #[serde(default)]
    classifiers: BTreeMap<String, LibraryArtifact>,
}

#[derive(Debug, Deserialize)]
pub struct LibraryArtifact {
    pub path: String,
    #[serde(flatten)]
    pub download: Download,
}

#[derive(Debug, Deserialize)]
pub struct Asset {
    pub hash: String,
    pub size: u64,
}

#[derive(Debug, Deserialize)]
pub struct LibraryRule {
    pub action: RuleAction,
    pub os: Option<RuleOs>,
    #[serde(default)]
    pub features: BTreeMap<String, bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Allow,
    Disallow,
}

#[derive(Debug, Deserialize)]
pub struct RuleOs {
    pub name: Option<String>,
    pub arch: Option<String>,
    pub version: Option<String>,
    #[serde(rename = "versionRange")]
    pub version_range: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct VersionIndex {
    versions: Vec<VersionEntry>,
}

#[derive(Deserialize)]
struct VersionEntry {
    id: String,
    url: String,
    sha1: String,
}

#[derive(Deserialize)]
struct AssetContents {
    objects: BTreeMap<String, Asset>,
    #[serde(default, rename = "virtual")]
    virtual_assets: bool,
    #[serde(default)]
    map_to_resources: bool,
}

/// Fetch Mojang's version and asset manifests, validating the published legacy SHA-1
/// checksums before parsing. Call from a worker; these requests are synchronous.
pub fn fetch_metadata(id: &str) -> io::Result<MojangMetadata> {
    let client = blocking_client()?;
    let (version, version_json) = fetch_version(&client, id)?;
    checked_component(&version.asset_index.id)
        .map_err(|_| invalid("invalid asset index identifier"))?;
    let asset = &version.asset_index.download;
    let asset_json = checked_bytes(
        get(&client, package_url(&asset.url)?, Some(asset.size))?,
        &asset.sha1,
    )?;
    let objects: AssetContents = parse(&asset_json)?;
    if objects.virtual_assets || objects.map_to_resources {
        return Err(invalid("legacy asset layouts are not yet supported"));
    }
    Ok(MojangMetadata {
        version,
        assets: objects.objects,
        version_json,
        asset_json,
    })
}

pub fn fetch_java_major(id: &str) -> io::Result<u32> {
    Ok(fetch_version(&blocking_client()?, id)?
        .0
        .java_version
        .major_version)
}

fn fetch_version(client: &Client, id: &str) -> io::Result<(VersionMetadata, Vec<u8>)> {
    checked_component(id).map_err(|_| invalid("invalid Minecraft version identifier"))?;
    let url = Url::parse(VERSION_INDEX).expect("fixed HTTPS URL");
    let index: VersionIndex = parse(&get(client, url, None)?)?;
    let entry = index
        .versions
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Minecraft version not listed"))?;

    let url = package_url(&entry.url)?;
    let version_json = checked_bytes(get(client, url, None)?, &entry.sha1)?;
    let version: VersionMetadata = parse(&version_json)?;
    if version.id != id || version.java_version.major_version == 0 {
        return Err(invalid(
            "Minecraft version metadata does not match the request",
        ));
    }
    Ok((version, version_json))
}

struct BaseArtifact<'a> {
    path: std::path::PathBuf,
    url: Url,
    sha1: &'a str,
    size: u64,
}

impl MojangMetadata {
    /// Install the client, applicable libraries and content-addressed assets. The caller
    /// runs this on a worker and serializes modifications to the trusted game directory.
    pub fn repair_base(&self, layout: &Layout) -> io::Result<RepairReport> {
        self.repair_base_with_progress(layout, &LaunchCancellation::default(), |_, _| {})
    }

    pub(crate) fn repair_base_with_progress(
        &self,
        layout: &Layout,
        cancel: &LaunchCancellation,
        mut progress: impl FnMut(usize, usize),
    ) -> io::Result<RepairReport> {
        let (version_path, assets_path) = (
            layout.common_file_for_write(&format!("versions/{0}/{0}.json", self.version.id))?,
            layout.common_file_for_write(&format!(
                "assets/indexes/{}.json",
                self.version.asset_index.id
            ))?,
        );
        let plan = self.base_plan(layout)?;
        let total = plan.len();
        progress(0, total);
        let client = blocking_client()?;
        let mut report = RepairReport::default();
        for file in plan {
            if repair_sha1(&client, &file.path, file.size, file.sha1, file.url, cancel)? {
                report.repaired += 1;
            } else {
                report.unchanged += 1;
            }
            progress(report.repaired + report.unchanged, total);
        }
        cancel.check()?;
        write_atomically(&version_path, &self.version_json)?;
        write_atomically(&assets_path, &self.asset_json)?;
        Ok(report)
    }

    fn base_plan(&self, layout: &Layout) -> io::Result<Vec<BaseArtifact<'_>>> {
        let mut plan = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut insert = |path: &str, host: &str, raw: &str, sha1, size| -> io::Result<()> {
            let url = Url::parse(raw).map_err(|_| invalid("invalid Minecraft artifact URL"))?;
            if !origin(&url, host) || !is_sha1(sha1) || !seen.insert(path.to_lowercase()) {
                return Err(invalid("untrusted or duplicate Minecraft artifact"));
            }
            plan.push(BaseArtifact {
                path: layout.common_file_for_write(path)?,
                url,
                sha1,
                size,
            });
            Ok(())
        };
        let client = &self.version.downloads.client;
        insert(
            &format!("versions/{0}/{0}.jar", self.version.id),
            "piston-data.mojang.com",
            &client.url,
            &client.sha1,
            client.size,
        )?;
        if let Some(logging) = &self.version.logging {
            let file = &logging.client.file;
            checked_component(&file.id)
                .map_err(|_| invalid("invalid logging configuration identifier"))?;
            insert(
                &format!("assets/log_configs/{}", file.id),
                "piston-data.mojang.com",
                &file.download.url,
                &file.download.sha1,
                file.download.size,
            )?;
        }
        for library in &self.version.libraries {
            if !matches_host_rules(library.rules.as_deref())? {
                continue;
            }
            if !library.downloads.classifiers.is_empty() {
                return Err(invalid("legacy library classifiers are not yet supported"));
            }
            if let Some(file) = &library.downloads.artifact {
                insert(
                    &format!("libraries/{}", file.path),
                    "libraries.minecraft.net",
                    &file.download.url,
                    &file.download.sha1,
                    file.download.size,
                )?;
            }
        }
        let mut objects = BTreeMap::new();
        for asset in self.assets.values() {
            if !is_sha1(&asset.hash) {
                return Err(invalid("invalid asset object SHA-1"));
            }
            let hash = asset.hash.to_ascii_lowercase();
            if let Some(previous) = objects.insert(hash, asset)
                && previous.size != asset.size
            {
                return Err(invalid("conflicting asset object sizes"));
            }
        }
        for (hash, asset) in objects {
            let object = format!("{}/{}", &hash[..2], hash);
            insert(
                &format!("assets/objects/{object}"),
                "resources.download.minecraft.net",
                &format!("https://resources.download.minecraft.net/{object}"),
                &asset.hash,
                asset.size,
            )?;
        }
        Ok(plan)
    }
}

fn is_sha1(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(crate) fn matches_host_rules(rules: Option<&[LibraryRule]>) -> io::Result<bool> {
    matches_rules(rules, &[])
}

pub(crate) fn matches_rules(
    rules: Option<&[LibraryRule]>,
    active_features: &[&str],
) -> io::Result<bool> {
    let Some(rules) = rules else {
        return Ok(true);
    };
    let host = match std::env::consts::OS {
        "macos" => "osx",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x86_64",
        "aarch64" => "arm64",
        other => other,
    };
    let mut allow = false;
    for rule in rules {
        if rule
            .os
            .as_ref()
            .and_then(|os| os.name.as_deref())
            .is_some_and(|name| name != host)
        {
            continue;
        }
        if let Some(os) = &rule.os {
            if let Some(wanted) = os.arch.as_deref() {
                let wanted = match wanted {
                    "amd64" | "x64" => "x86_64",
                    "aarch64" => "arm64",
                    value => value,
                };
                if wanted != arch {
                    continue;
                }
            }
            if os.version.is_some() || os.version_range.is_some() {
                return Err(invalid(
                    "OS version patterns in library rules are not yet supported",
                ));
            }
        }
        if rule
            .features
            .iter()
            .any(|(name, required)| active_features.contains(&name.as_str()) != *required)
        {
            continue;
        }
        allow = matches!(rule.action, RuleAction::Allow);
    }
    Ok(allow)
}

fn package_url(raw: &str) -> io::Result<Url> {
    let url = Url::parse(raw).map_err(|_| invalid("invalid Mojang package URL"))?;
    if !origin(&url, "piston-meta.mojang.com") || !url.path().starts_with("/v1/packages/") {
        return Err(invalid("untrusted Mojang package URL"));
    }
    Ok(url)
}

pub(crate) fn origin(url: &Url, host: &str) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some(host)
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
}

fn get(client: &Client, url: Url, size: Option<u64>) -> io::Result<Vec<u8>> {
    if size.is_some_and(|size| size > MAX_METADATA) {
        return Err(invalid("Mojang metadata exceeds the limit"));
    }
    let response = client
        .get(url)
        .send()
        .map_err(|error| io::Error::other(error.without_url()))?;
    if response.status() != StatusCode::OK {
        return Err(io::Error::other(format!(
            "Mojang metadata HTTP {}",
            response.status()
        )));
    }
    let mut bytes = Vec::new();
    response
        .take(size.unwrap_or(MAX_METADATA) + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io::Error::new(error.kind(), "could not read Mojang metadata"))?;
    if bytes.len() as u64 > MAX_METADATA || size.is_some_and(|size| size != bytes.len() as u64) {
        return Err(invalid("Mojang metadata size mismatch"));
    }
    Ok(bytes)
}

fn checked_bytes(bytes: Vec<u8>, expected: &str) -> io::Result<Vec<u8>> {
    let mut actual = String::with_capacity(40);
    for byte in Sha1::digest(&bytes) {
        write!(actual, "{byte:02x}").expect("formatting into a String does not fail");
    }
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(invalid("Mojang metadata checksum mismatch"));
    }
    Ok(bytes)
}

fn parse<T: DeserializeOwned>(bytes: &[u8]) -> io::Result<T> {
    serde_json::from_slice(bytes).map_err(|_| invalid("invalid Mojang metadata format"))
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_expected_origin_and_digest() {
        assert!(package_url("https://piston-meta.mojang.com/v1/packages/hash/data.json").is_ok());
        assert!(
            package_url("https://piston-meta.mojang.com:444/v1/packages/hash/data.json").is_err()
        );
        assert!(
            package_url("https://piston-meta.mojang.com.example/v1/packages/hash/data.json")
                .is_err()
        );
        assert!(package_url("https://piston-meta.mojang.com/other/data.json").is_err());
        let digest = "AAF4C61DDCC5E8A2DABEDE0F3B482CD9AEA9434D";
        assert_eq!(checked_bytes(b"hello".to_vec(), digest).unwrap(), b"hello");
        assert!(checked_bytes(b"other".to_vec(), digest).is_err());
    }

    #[test]
    fn plans_only_host_libraries_and_deduplicates_asset_objects() {
        let fixture = r#"{
          "id":"1.21.1","javaVersion":{"component":"java","majorVersion":21},
          "downloads":{"client":{"sha1":"aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d","size":5,"url":"https://piston-data.mojang.com/client.jar"}},
          "libraries":[
            {"name":"qa:always:1","downloads":{"artifact":{"path":"qa/always.jar","sha1":"aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d","size":5,"url":"https://libraries.minecraft.net/always.jar"}}},
            {"name":"qa:never:1","downloads":{},"rules":[{"action":"allow","os":{"name":"not-this-os"}}]}
          ],
          "assetIndex":{"id":"17","sha1":"aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d","size":5,"url":"https://piston-meta.mojang.com/v1/packages/assets.json"}
        }"#;
        let mut metadata = MojangMetadata {
            version: parse(fixture.as_bytes()).unwrap(),
            assets: parse::<AssetContents>(br#"{"objects":{"a":{"hash":"aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d","size":5},"b":{"hash":"aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d","size":5}}}"#).unwrap().objects,
            version_json: vec![],
            asset_json: vec![],
        };
        let temp = tempfile::tempdir().unwrap();
        let layout = Layout::new(
            temp.path().to_path_buf(),
            &crate::settings::Settings::default(),
        )
        .unwrap();
        let plan = metadata.base_plan(&layout).unwrap();
        assert_eq!(plan.len(), 3);
        assert!(plan[0].path.ends_with("common/versions/1.21.1/1.21.1.jar"));
        assert!(plan[1].path.ends_with("common/libraries/qa/always.jar"));
        assert!(
            plan[2]
                .path
                .ends_with("common/assets/objects/aa/aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d")
        );
        metadata.version.libraries[0]
            .downloads
            .artifact
            .as_mut()
            .unwrap()
            .path = "../outside.jar".into();
        assert!(metadata.base_plan(&layout).is_err());
        assert!(!temp.path().join("game").exists());
    }
}
