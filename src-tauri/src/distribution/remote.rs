use super::Distribution;
use super::cache::{CacheError, CatalogCache};

pub const PRODUCTION_URL: &str = "https://storage.googleapis.com/launcher-2f69b.firebasestorage.app/launcher/prod/distribution.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogSource {
    Remote,
    Cache,
    Memory,
}

#[derive(Debug)]
pub struct LoadedCatalog {
    pub distribution: Distribution,
    pub source: CatalogSource,
}

impl LoadedCatalog {
    pub async fn refresh(
        &mut self,
        client: &reqwest::Client,
        url: &str,
        cache: CatalogCache,
    ) -> Result<(), LoadError> {
        match load_catalog(client, url, cache).await {
            Ok(updated) => *self = updated,
            Err(LoadError::Unavailable { .. }) => self.source = CatalogSource::Memory,
            Err(error) => return Err(error),
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum RemoteError {
    Http(reqwest::Error),
    Catalog(CacheError),
}

#[derive(Debug)]
pub enum LoadError {
    Unavailable {
        remote: RemoteError,
        cache: CacheError,
    },
    CacheWrite(CacheError),
    Worker(tokio::task::JoinError),
}

pub async fn load_catalog(
    client: &reqwest::Client,
    url: &str,
    cache: CatalogCache,
) -> Result<LoadedCatalog, LoadError> {
    let response = request_catalog(client, url).await;
    tokio::task::spawn_blocking(move || {
        let remote = match response {
            Ok(bytes) => match cache.replace(&bytes) {
                Ok(distribution) => {
                    return Ok(LoadedCatalog {
                        distribution,
                        source: CatalogSource::Remote,
                    });
                }
                Err(error @ CacheError::Io(_)) => return Err(LoadError::CacheWrite(error)),
                Err(error) => RemoteError::Catalog(error),
            },
            Err(error) => RemoteError::Http(error),
        };
        match cache.read() {
            Ok(distribution) => Ok(LoadedCatalog {
                distribution,
                source: CatalogSource::Cache,
            }),
            Err(cache) => Err(LoadError::Unavailable { remote, cache }),
        }
    })
    .await
    .map_err(LoadError::Worker)?
}

async fn request_catalog(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, reqwest::Error> {
    let response = client
        .get(url)
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(reqwest::Error::without_url)?;
    response
        .bytes()
        .await
        .map(|body| body.to_vec())
        .map_err(reqwest::Error::without_url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    const FIXTURE: &[u8] =
        include_bytes!("../../../docs/fixtures/distribution-v1.0.116.sanitized.json");

    async fn load_response(
        cache_dir: &std::path::Path,
        status: &str,
        body: &[u8],
    ) -> Result<LoadedCatalog, LoadError> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/distribution.json",
            listener.local_addr().unwrap()
        );
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .into_bytes()
        .into_iter()
        .chain(body.iter().copied())
        .collect::<Vec<_>>();
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut request = BufReader::new(&socket);
            loop {
                let mut line = String::new();
                if request.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
            }
            socket.write_all(&response).unwrap();
        });
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let result = load_catalog(&client, &url, CatalogCache::new(cache_dir)).await;
        server.join().unwrap();
        result
    }

    #[tokio::test]
    async fn fetches_and_falls_back_to_last_valid_catalog() {
        let directory = tempfile::tempdir().unwrap();
        let location = directory.path();
        let remote = load_response(location, "200 OK", FIXTURE).await.unwrap();
        assert_eq!(remote.source, CatalogSource::Remote);
        let missing = load_response(location, "404 Not Found", b"{}")
            .await
            .unwrap();
        assert_eq!(missing.source, CatalogSource::Cache);
        let malformed = load_response(location, "200 OK", b"{").await.unwrap();
        assert_eq!(malformed.source, CatalogSource::Cache);
        assert_eq!(malformed.distribution.version, remote.distribution.version);
    }

    #[tokio::test]
    async fn refresh_keeps_in_memory_catalog_when_both_sources_fail() {
        let directory = tempfile::tempdir().unwrap();
        let cache_dir = directory.path();
        let mut loaded = load_response(cache_dir, "200 OK", FIXTURE).await.unwrap();
        std::fs::write(cache_dir.join("distribution.json"), b"{").unwrap();

        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        loaded
            .refresh(&client, "http://", CatalogCache::new(cache_dir))
            .await
            .unwrap();

        assert_eq!(loaded.source, CatalogSource::Memory);
        assert_eq!(loaded.distribution.version, "1.0.116");
    }

    #[tokio::test]
    async fn reports_both_failures_when_catalog_is_unavailable() {
        let directory = tempfile::tempdir().unwrap();
        let result = load_response(directory.path(), "404 Not Found", b"{}").await;
        assert!(matches!(
            result,
            Err(LoadError::Unavailable {
                remote: RemoteError::Http(_),
                cache: CacheError::Io(_)
            })
        ));
    }
}
