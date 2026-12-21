use super::{Distribution, LocationError, Module, checked_component};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const CATALOG_FILE: &str = "distribution.json";

#[derive(Debug)]
pub struct CatalogCache {
    directory: PathBuf,
}

#[derive(Debug)]
pub enum CacheError {
    Io(io::Error),
    Json(serde_json::Error),
    Location(LocationError),
}

impl CatalogCache {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    pub fn read(&self) -> Result<Distribution, CacheError> {
        let bytes = fs::read(self.path()).map_err(CacheError::Io)?;
        validated_catalog(&bytes)
    }

    pub fn replace(&self, bytes: &[u8]) -> Result<Distribution, CacheError> {
        let catalog = validated_catalog(bytes)?;
        fs::create_dir_all(&self.directory).map_err(CacheError::Io)?;
        write_catalog(&self.directory, &self.path(), bytes).map_err(CacheError::Io)?;
        Ok(catalog)
    }

    fn path(&self) -> PathBuf {
        self.directory.join(CATALOG_FILE)
    }
}

fn validated_catalog(bytes: &[u8]) -> Result<Distribution, CacheError> {
    fn validate_modules(modules: &[Module]) -> Result<(), LocationError> {
        for module in modules {
            module.artifact_location()?;
            validate_modules(&module.sub_modules)?;
        }
        Ok(())
    }
    let catalog = Distribution::from_json(bytes).map_err(CacheError::Json)?;
    for server in &catalog.servers {
        checked_component(&server.id).map_err(CacheError::Location)?;
        validate_modules(&server.modules).map_err(CacheError::Location)?;
    }
    Ok(catalog)
}

fn write_catalog(directory: &Path, destination: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(destination)
        .map_err(|failure| failure.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &[u8] =
        include_bytes!("../../../docs/fixtures/distribution-v1.0.116.sanitized.json");

    #[test]
    fn cache_distinguishes_no_file_from_invalid_json() {
        let directory = tempfile::tempdir().unwrap();
        let cache = CatalogCache::new(directory.path());
        assert!(
            matches!(cache.read(), Err(CacheError::Io(error)) if error.kind() == io::ErrorKind::NotFound)
        );
        fs::write(cache.path(), b"{").unwrap();
        assert!(matches!(cache.read(), Err(CacheError::Json(_))));
    }

    #[test]
    fn replaces_cache_only_after_validating_new_catalog() {
        let directory = tempfile::tempdir().unwrap();
        let cache = CatalogCache::new(directory.path().join("catalog"));
        let loaded = cache.replace(FIXTURE).unwrap();
        assert_eq!(cache.read().unwrap().version, loaded.version);

        assert!(matches!(cache.replace(b"{"), Err(CacheError::Json(_))));
        let mut invalid: serde_json::Value = serde_json::from_slice(FIXTURE).unwrap();
        invalid["servers"][0]["modules"][0]["artifact"]["path"] = "../outside.jar".into();
        let bytes = serde_json::to_vec(&invalid).unwrap();
        assert!(matches!(
            cache.replace(&bytes),
            Err(CacheError::Location(LocationError::UnsafePath))
        ));
        assert_eq!(fs::read(cache.path()).unwrap(), FIXTURE);

        invalid["servers"][0]["modules"][0]["artifact"]
            .as_object_mut()
            .unwrap()
            .remove("path");
        invalid["version"] = "1.0.117".into();
        let updated = serde_json::to_vec(&invalid).unwrap();
        cache.replace(&updated).unwrap();
        assert_eq!(cache.read().unwrap().version, "1.0.117");
        assert_eq!(fs::read_dir(&cache.directory).unwrap().count(), 1);
    }
}
