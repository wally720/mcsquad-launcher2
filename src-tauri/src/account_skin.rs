use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::blocking::Client;
use serde_json::Value;
use std::{io::Read, time::Duration};

fn fetch(client: &Client, url: &str) -> Option<Vec<u8>> {
    const LIMIT: u64 = 64 * 1024;
    let response = client.get(url).send().ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mut data = Vec::new();
    response.take(LIMIT + 1).read_to_end(&mut data).ok()?;
    (data.len() <= LIMIT as usize).then_some(data)
}

fn texture_url(profile: &Value, id: &str) -> Option<String> {
    if profile["id"] != id {
        return None;
    }
    let property = profile["properties"]
        .as_array()?
        .iter()
        .find(|p| p["name"] == "textures")?;
    let decoded = STANDARD.decode(property["value"].as_str()?).ok()?;
    let textures: Value = serde_json::from_slice(&decoded).ok()?;
    let url = textures["textures"]["SKIN"]["url"].as_str()?;
    let hash = url
        .strip_prefix("http://textures.minecraft.net/texture/")
        .or_else(|| url.strip_prefix("https://textures.minecraft.net/texture/"))?;
    if !(32..=64).contains(&hash.len()) || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("https://textures.minecraft.net/texture/{hash}"))
}

fn valid_png(data: &[u8]) -> bool {
    data.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x40")
        && matches!(data.get(20..24), Some([0, 0, 0, 32 | 64]))
}

#[tauri::command]
pub async fn active_skin(app: tauri::AppHandle, account: String) -> Option<Vec<u8>> {
    let store = crate::account_commands::store(&app).ok()?;
    tauri::async_runtime::spawn_blocking(move || {
        let index = store.read().ok()?;
        let id = &index.active()?.id;
        if id != &account {
            return None;
        }
        let client = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(6))
            .build()
            .ok()?;
        let url = format!("https://sessionserver.mojang.com/session/minecraft/profile/{id}");
        let profile = serde_json::from_slice(&fetch(&client, &url)?).ok()?;
        let bytes = fetch(&client, &texture_url(&profile, id)?)?;
        valid_png(&bytes).then_some(bytes)
    })
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn binds_texture_to_profile_and_official_https_origin() {
        let profile = |url: &str| {
            json!({"id":"qa", "properties":[{
                "name":"textures", "value": STANDARD.encode(json!({"textures":{"SKIN":{"url":url}}}).to_string())
            }]})
        };
        let path = format!("textures.minecraft.net/texture/{}", "a".repeat(64));
        let good = profile(&format!("http://{path}"));
        assert_eq!(texture_url(&good, "qa"), Some(format!("https://{path}")));
        assert!(texture_url(&good, "other").is_none());
        for url in [
            format!("https://{path}/../other"),
            format!("https://evil.test/{path}"),
        ] {
            assert!(texture_url(&profile(&url), "qa").is_none());
        }
    }

    #[test]
    fn accepts_only_normal_and_legacy_skin_dimensions() {
        for height in [32u8, 64, 128] {
            let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x40\0\0\0".to_vec();
            bytes.push(height);
            assert_eq!(valid_png(&bytes), height != 128);
        }
        assert!(!valid_png(b"not png"));
    }
}
