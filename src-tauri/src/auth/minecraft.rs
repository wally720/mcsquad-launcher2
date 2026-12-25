use super::MicrosoftSession;
use crate::downloads::blocking_client;
use oauth2::AccessToken;
use reqwest::{StatusCode, blocking::Client, header::CONTENT_TYPE};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{io::Read, time::Duration};

const RESPONSE_LIMIT: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    XboxUser,
    XboxAuthorization,
    MinecraftLogin,
    MinecraftProfile,
}

impl Service {
    fn url(self) -> &'static str {
        match self {
            Self::XboxUser => "https://user.auth.xboxlive.com/user/authenticate",
            Self::XboxAuthorization => "https://xsts.auth.xboxlive.com/xsts/authorize",
            Self::MinecraftLogin => {
                "https://api.minecraftservices.com/authentication/login_with_xbox"
            }
            Self::MinecraftProfile => "https://api.minecraftservices.com/minecraft/profile",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum MinecraftAuthError {
    InvalidMicrosoftToken,
    Network(Service),
    Rejected(Service, u16),
    MissingProfile,
    InvalidResponse(Service),
}

#[derive(Clone, serde::Serialize, Deserialize)]
pub struct MinecraftProfile {
    pub id: String,
    pub name: String,
}

/// The Minecraft token is not serializable and never logged by this transport.
pub struct MinecraftSession {
    pub profile: MinecraftProfile,
    pub access_token: AccessToken,
    pub expires_in: Duration,
    pub xuid: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XboxToken {
    token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XstsToken {
    token: String,
    display_claims: Claims,
}

#[derive(Deserialize)]
struct Claims {
    xui: Vec<XboxUser>,
}

#[derive(Deserialize)]
struct XboxUser {
    uhs: String,
    xid: Option<String>,
}

#[derive(Deserialize)]
struct MinecraftToken {
    access_token: String,
    expires_in: u64,
}

pub fn login_minecraft(session: &MicrosoftSession) -> Result<MinecraftSession, MinecraftAuthError> {
    let client = blocking_client().map_err(|_| MinecraftAuthError::Network(Service::XboxUser))?;
    exchange(
        session.access_token.secret(),
        &mut |stage, payload, bearer| request(&client, stage, payload, bearer),
    )
}

fn exchange(
    microsoft_token: &str,
    request: &mut impl FnMut(Service, Option<Value>, Option<&str>) -> Result<Value, MinecraftAuthError>,
) -> Result<MinecraftSession, MinecraftAuthError> {
    if !valid_token(microsoft_token) {
        return Err(MinecraftAuthError::InvalidMicrosoftToken);
    }
    let xbox: XboxToken = parse(
        Service::XboxUser,
        request(
            Service::XboxUser,
            Some(json!({
                "RelyingParty": "http://auth.xboxlive.com",
                "TokenType": "JWT",
                "Properties": {
                    "AuthMethod": "RPS",
                    "SiteName": "user.auth.xboxlive.com",
                    "RpsTicket": format!("d={microsoft_token}"),
                },
            })),
            None,
        )?,
    )?;
    if !valid_token(&xbox.token) {
        return Err(MinecraftAuthError::InvalidResponse(Service::XboxUser));
    }

    let xsts: XstsToken = parse(
        Service::XboxAuthorization,
        request(
            Service::XboxAuthorization,
            Some(json!({
                "RelyingParty": "rp://api.minecraftservices.com/",
                "TokenType": "JWT",
                "Properties": { "SandboxId": "RETAIL", "UserTokens": [xbox.token] },
            })),
            None,
        )?,
    )?;
    let [user] = xsts.display_claims.xui.as_slice() else {
        return Err(MinecraftAuthError::InvalidResponse(
            Service::XboxAuthorization,
        ));
    };
    if !valid_token(&xsts.token)
        || !decimal(&user.uhs)
        || user.xid.as_deref().is_some_and(|xid| !decimal(xid))
    {
        return Err(MinecraftAuthError::InvalidResponse(
            Service::XboxAuthorization,
        ));
    }

    let token: MinecraftToken = parse(
        Service::MinecraftLogin,
        request(
            Service::MinecraftLogin,
            Some(json!({ "identityToken": format!("XBL3.0 x={};{}", user.uhs, xsts.token) })),
            None,
        )?,
    )?;
    if !valid_token(&token.access_token) || token.expires_in == 0 {
        return Err(MinecraftAuthError::InvalidResponse(Service::MinecraftLogin));
    }
    let mut profile: MinecraftProfile = parse(
        Service::MinecraftProfile,
        request(Service::MinecraftProfile, None, Some(&token.access_token))?,
    )?;
    if profile.id.len() != 32
        || !profile.id.bytes().all(|byte| byte.is_ascii_hexdigit())
        || !(3..=16).contains(&profile.name.len())
        || !profile
            .name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Err(MinecraftAuthError::InvalidResponse(
            Service::MinecraftProfile,
        ));
    }
    profile.id.make_ascii_lowercase();
    Ok(MinecraftSession {
        profile,
        access_token: AccessToken::new(token.access_token),
        expires_in: Duration::from_secs(token.expires_in),
        xuid: user.xid.clone(),
    })
}

fn request(
    client: &Client,
    stage: Service,
    payload: Option<Value>,
    bearer: Option<&str>,
) -> Result<Value, MinecraftAuthError> {
    let mut builder = if let Some(value) = payload {
        client
            .post(stage.url())
            .header(CONTENT_TYPE, "application/json")
            .body(value.to_string())
    } else {
        client.get(stage.url())
    };
    if matches!(stage, Service::XboxUser | Service::XboxAuthorization) {
        builder = builder.header("x-xbl-contract-version", "1");
    }
    if let Some(token) = bearer {
        builder = builder.bearer_auth(token);
    }
    let response = builder
        .timeout(Duration::from_secs(15))
        .send()
        .map_err(|_| MinecraftAuthError::Network(stage))?;
    if stage == Service::MinecraftProfile && response.status() == StatusCode::NOT_FOUND {
        return Err(MinecraftAuthError::MissingProfile);
    }
    if response.status() != StatusCode::OK {
        return Err(MinecraftAuthError::Rejected(
            stage,
            response.status().as_u16(),
        ));
    }
    let mut bytes = Vec::new();
    response
        .take(RESPONSE_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| MinecraftAuthError::Network(stage))?;
    if bytes.len() as u64 > RESPONSE_LIMIT {
        return Err(MinecraftAuthError::InvalidResponse(stage));
    }
    serde_json::from_slice(&bytes).map_err(|_| MinecraftAuthError::InvalidResponse(stage))
}

fn parse<T: DeserializeOwned>(stage: Service, value: Value) -> Result<T, MinecraftAuthError> {
    serde_json::from_value(value).map_err(|_| MinecraftAuthError::InvalidResponse(stage))
}

fn valid_token(token: &str) -> bool {
    !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_graphic())
}

fn decimal(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exchanges_tokens_in_order_and_loads_the_java_profile() {
        let mut calls = Vec::new();
        let session = exchange("synthetic-microsoft", &mut |step, body, bearer| {
            calls.push(step);
            Ok(match step {
                Service::XboxUser => {
                    assert_eq!(body.unwrap()["Properties"]["RpsTicket"], "d=synthetic-microsoft");
                    assert!(bearer.is_none());
                    json!({"Token":"synthetic-xbox"})
                }
                Service::XboxAuthorization => {
                    assert_eq!(body.unwrap()["Properties"]["UserTokens"][0], "synthetic-xbox");
                    json!({"Token":"synthetic-xsts","DisplayClaims":{"xui":[{"uhs":"4512","xid":"789"}]}})
                }
                Service::MinecraftLogin => {
                    assert_eq!(body.unwrap()["identityToken"], "XBL3.0 x=4512;synthetic-xsts");
                    json!({"access_token":"synthetic-minecraft","expires_in":3600})
                }
                Service::MinecraftProfile => {
                    assert!(body.is_none());
                    assert_eq!(bearer, Some("synthetic-minecraft"));
                    json!({"id":"aabbccddaabbccddaabbccddaabbccdd","name":"TestPlayer"})
                }
            })
        }).unwrap();
        assert_eq!(
            calls,
            [
                Service::XboxUser,
                Service::XboxAuthorization,
                Service::MinecraftLogin,
                Service::MinecraftProfile
            ]
        );
        assert_eq!(session.profile.name, "TestPlayer");
        assert_eq!(session.xuid.as_deref(), Some("789"));
    }

    #[test]
    fn rejects_authorization_failure_without_calling_later_services() {
        let result = exchange("synthetic-microsoft", &mut |step, _, _| match step {
            Service::XboxUser => Ok(json!({"Token":"synthetic-xbox"})),
            Service::XboxAuthorization => Err(MinecraftAuthError::Rejected(step, 403)),
            _ => panic!("no dependent service may run after rejection"),
        });
        assert!(matches!(
            result,
            Err(MinecraftAuthError::Rejected(
                Service::XboxAuthorization,
                403
            ))
        ));
    }
}
