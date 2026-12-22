use serde::Deserialize;
use tauri_plugin_opener::OpenerExt;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LauncherLink {
    NetworkGithub,
    Discord,
    Instagram,
    X,
    Youtube,
    Source,
    Support,
}

impl LauncherLink {
    fn url(self) -> &'static str {
        match self {
            Self::NetworkGithub => "https://github.com/wally720/mcsquad",
            Self::Discord => "https://discord.gg/rGk6Q2dsDN",
            Self::Instagram => "https://instagram.com/mcsquadof/",
            Self::X => "https://x.com/mcsquadof",
            Self::Youtube => "https://www.youtube.com/@WallyenTeras",
            Self::Source => "https://github.com/wally720/mcsquad-launcher2",
            Self::Support => "https://github.com/wally720/mcsquad-launcher2/issues",
        }
    }
}

#[tauri::command]
pub fn open_launcher_link(app: tauri::AppHandle, link: LauncherLink) -> Result<(), &'static str> {
    app.opener()
        .open_url(link.url(), None::<&str>)
        .map_err(|_| "No se pudo abrir el enlace en el navegador.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_only_the_known_external_destinations() {
        let read = |key| serde_json::from_value::<LauncherLink>(serde_json::Value::String(key));
        assert_eq!(
            read("source".into()).unwrap().url(),
            "https://github.com/wally720/mcsquad-launcher2"
        );
        assert_eq!(
            read("support".into()).unwrap().url(),
            "https://github.com/wally720/mcsquad-launcher2/issues"
        );
        for name in ["networkGithub", "discord", "instagram", "x", "youtube"] {
            assert!(read(name.into()).unwrap().url().starts_with("https://"));
        }
        assert!(read("https://example.invalid".into()).is_err());
        assert!(read("file:///anything".into()).is_err());
    }
}
