pub mod accounts;
pub mod minecraft;
pub mod vault;

use crate::downloads::blocking_client;
use oauth2::{
    AuthType, AuthUrl, AuthorizationCode, ClientId, CsrfToken, HttpRequest, HttpResponse,
    PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse, TokenUrl,
    basic::BasicClient,
};
use reqwest::{Url, blocking::Client};
use std::{
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

const AUTHORIZE: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize";
const TOKEN: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
pub const MCSQUAD_CLIENT_ID: &str = "c758efe5-f006-4e45-9d7c-ace227457a97";
const CALLBACK: &str = "/oauth/microsoft/callback";
const MAX_CALLBACK_HEADERS: usize = 32 * 1024;
const RESPONSE_LIMIT: u64 = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum MicrosoftAuthError {
    InvalidConfiguration,
    Cancelled,
    CallbackTimeout,
    Listener(io::ErrorKind),
    TokenExchange,
    AuthorizationRejected,
}

/// Microsoft tokens never implement Debug or serialization at the launcher boundary.
pub struct MicrosoftSession {
    pub access_token: oauth2::AccessToken,
    pub refresh_token: Option<oauth2::RefreshToken>,
    pub expires_in: Option<Duration>,
}

pub struct MicrosoftLogin {
    listener: TcpListener,
    client_id: ClientId,
    redirect: RedirectUrl,
    authorize: Url,
    state: CsrfToken,
    verifier: PkceCodeVerifier,
}

impl MicrosoftLogin {
    /// Bind before opening the user's external browser. The launcher never collects passwords
    /// or embeds the Microsoft login page. Requires a registered native public client.
    pub fn begin(client_id: &str) -> Result<Self, MicrosoftAuthError> {
        if !valid_client_id(client_id) {
            return Err(MicrosoftAuthError::InvalidConfiguration);
        }
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(listener_error)?;
        listener.set_nonblocking(true).map_err(listener_error)?;
        let port = listener.local_addr().map_err(listener_error)?.port();
        // Entra applies its dynamic-port exception to a registered localhost desktop URI.
        let redirect = RedirectUrl::new(format!("http://localhost:{port}{CALLBACK}"))
            .map_err(|_| MicrosoftAuthError::InvalidConfiguration)?;
        let client_id = ClientId::new(client_id.to_owned());
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let (authorize, state) = BasicClient::new(client_id.clone())
            .set_auth_uri(AuthUrl::new(AUTHORIZE.into()).expect("fixed authorization endpoint"))
            .set_redirect_uri(redirect.clone())
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new("XboxLive.signin".into()))
            .add_scope(Scope::new("offline_access".into()))
            .set_pkce_challenge(challenge)
            .url();
        Ok(Self {
            listener,
            client_id,
            redirect,
            authorize,
            state,
            verifier,
        })
    }

    pub fn authorization_url(&self) -> &Url {
        &self.authorize
    }

    /// Wait on a worker for the local callback; the attempt is consumed after one exchange.
    pub fn finish(
        self,
        cancelled: &AtomicBool,
        timeout: Duration,
    ) -> Result<MicrosoftSession, MicrosoftAuthError> {
        let code = self.wait_for_callback(cancelled, timeout)?;
        if cancelled.load(Ordering::Acquire) {
            return Err(MicrosoftAuthError::Cancelled);
        }
        let transport = blocking_client().map_err(|_| MicrosoftAuthError::TokenExchange)?;
        self.exchange(code, &|request| oauth_http(&transport, request))
    }

    fn exchange(
        self,
        code: AuthorizationCode,
        http: &impl oauth2::SyncHttpClient<Error = io::Error>,
    ) -> Result<MicrosoftSession, MicrosoftAuthError> {
        let response = BasicClient::new(self.client_id)
            .set_auth_type(AuthType::RequestBody)
            .set_token_uri(TokenUrl::new(TOKEN.into()).expect("fixed token endpoint"))
            .set_redirect_uri(self.redirect)
            .exchange_code(code)
            .set_pkce_verifier(self.verifier)
            .request(http)
            .map_err(|_| MicrosoftAuthError::TokenExchange)?;
        Ok(MicrosoftSession {
            access_token: response.access_token().clone(),
            refresh_token: response.refresh_token().cloned(),
            expires_in: response.expires_in(),
        })
    }

    fn wait_for_callback(
        &self,
        cancelled: &AtomicBool,
        timeout: Duration,
    ) -> Result<AuthorizationCode, MicrosoftAuthError> {
        let start = Instant::now();
        while start.elapsed() < timeout {
            if cancelled.load(Ordering::Acquire) {
                return Err(MicrosoftAuthError::Cancelled);
            }
            let (mut socket, _) = match self.listener.accept() {
                Ok(pair) => pair,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(25));
                    continue;
                }
                Err(error) => return Err(listener_error(error)),
            };
            // Ignore malformed requests without terminating the legitimate sign-in attempt.
            let limit = Duration::from_millis(500).min(timeout.saturating_sub(start.elapsed()));
            if limit.is_zero() {
                break;
            }
            socket
                .set_write_timeout(Some(limit))
                .map_err(listener_error)?;
            let outcome = read_callback_request_line(&mut socket, limit)
                .map(|line| callback(&line, self.redirect.url(), &self.state))
                .unwrap_or(Callback::Ignore);
            use crate::language::native_text;
            let (status, body) = match outcome {
                Callback::Code(_) => (
                    "200 OK",
                    native_text(
                        "¡Ya casi estás en MCSquad Arcade!\n\nRecibimos la respuesta de Microsoft. Podés cerrar esta pestaña y volver al launcher para terminar de iniciar sesión.",
                        "You're almost in MCSquad Arcade!\n\nWe received Microsoft's response. Close this tab and return to the launcher to finish signing in.",
                    ),
                ),
                Callback::Denied => (
                    "200 OK",
                    native_text(
                        "Se canceló el inicio de sesión. Podés cerrar esta pestaña y volver a MCSquad Arcade cuando quieras intentarlo de nuevo.",
                        "Sign-in was canceled. Close this tab and return to MCSquad Arcade when you're ready to try again.",
                    ),
                ),
                Callback::Failed => (
                    "400 Bad Request",
                    native_text(
                        "Microsoft no concedió acceso. Volvé a MCSquad Arcade para intentarlo de nuevo.",
                        "Microsoft did not grant access. Return to MCSquad Arcade to try again.",
                    ),
                ),
                Callback::Ignore => (
                    "400 Bad Request",
                    native_text(
                        "No pudimos reconocer esta respuesta. Volvé a MCSquad Arcade para iniciar sesión.",
                        "Unrecognized response. Return to MCSquad Arcade to sign in.",
                    ),
                ),
            };
            let _ = write!(
                socket,
                "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Language: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                native_text("es", "en"),
                body.len()
            );
            match outcome {
                Callback::Code(code) => return Ok(code),
                Callback::Denied => return Err(MicrosoftAuthError::Cancelled),
                Callback::Failed => return Err(MicrosoftAuthError::AuthorizationRejected),
                Callback::Ignore => {}
            }
        }
        Err(MicrosoftAuthError::CallbackTimeout)
    }
}

enum Callback {
    Code(AuthorizationCode),
    Denied,
    Failed,
    Ignore,
}

fn read_callback_request_line(socket: &mut TcpStream, timeout: Duration) -> Option<String> {
    let start = Instant::now();
    let mut headers = Vec::new();
    let mut buffer = [0; 1024];
    while headers.len() < MAX_CALLBACK_HEADERS {
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return None;
        }
        socket.set_read_timeout(Some(remaining)).ok()?;
        let capacity = buffer.len().min(MAX_CALLBACK_HEADERS - headers.len());
        let count = socket.read(&mut buffer[..capacity]).ok()?;
        if count == 0 {
            return None;
        }
        // Closing with unread browser headers can reset the connection before the reply arrives.
        let search_from = headers.len().saturating_sub(3);
        headers.extend_from_slice(&buffer[..count]);
        if headers[search_from..]
            .windows(4)
            .any(|part| part == b"\r\n\r\n")
        {
            let end = headers.iter().position(|&byte| byte == b'\n')? + 1;
            let line = &headers[..end];
            return (line.len() <= 8192 && line.ends_with(b"\r\n"))
                .then(|| std::str::from_utf8(line).ok().map(str::to_owned))
                .flatten();
        }
    }
    None
}

fn callback(line: &str, redirect: &Url, expected: &CsrfToken) -> Callback {
    let mut fields = line.split_whitespace();
    let (Some("GET"), Some(target), Some("HTTP/1.1" | "HTTP/1.0"), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Callback::Ignore;
    };
    if !target.starts_with('/') || target.starts_with("//") {
        return Callback::Ignore;
    }
    let Ok(url) = redirect.join(target) else {
        return Callback::Ignore;
    };
    if url.origin() != redirect.origin()
        || url.path() != redirect.path()
        || url.fragment().is_some()
    {
        return Callback::Ignore;
    }
    let mut code = None;
    let mut state = None;
    let mut error = None;
    for (key, value) in url.query_pairs() {
        let slot = match key.as_ref() {
            "state" => &mut state,
            "code" => &mut code,
            "error" => &mut error,
            _ => continue,
        };
        if slot.replace(value.into_owned()).is_some() {
            return Callback::Ignore;
        }
    }
    if !state.is_some_and(|value| &CsrfToken::new(value) == expected) {
        return Callback::Ignore;
    }
    match (code, error.as_deref()) {
        (Some(code), None) if !code.is_empty() && !code.chars().any(char::is_control) => {
            Callback::Code(AuthorizationCode::new(code))
        }
        (None, Some("access_denied")) => Callback::Denied,
        (None, Some(_)) => Callback::Failed,
        _ => Callback::Ignore,
    }
}

fn oauth_http(client: &Client, request: HttpRequest) -> io::Result<HttpResponse> {
    let (parts, body) = request.into_parts();
    let response = client
        .request(parts.method, parts.uri.to_string())
        .timeout(Duration::from_secs(15))
        .headers(parts.headers)
        .body(body)
        .send()
        .map_err(|_| io::Error::other("Microsoft token request failed"))?;
    let mut builder = oauth2::http::Response::builder().status(response.status());
    if let Some(kind) = response.headers().get(reqwest::header::CONTENT_TYPE) {
        builder = builder.header(reqwest::header::CONTENT_TYPE, kind);
    }
    let mut bytes = Vec::new();
    response.take(RESPONSE_LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > RESPONSE_LIMIT {
        return Err(io::Error::other(
            "Microsoft token response exceeds size limit",
        ));
    }
    builder.body(bytes).map_err(io::Error::other)
}

/// Renew using only the registered application's refresh token, without opening a browser.
pub fn refresh_microsoft(
    client_id: &str,
    refresh_token: &oauth2::RefreshToken,
) -> Result<MicrosoftSession, MicrosoftAuthError> {
    if !valid_client_id(client_id) {
        return Err(MicrosoftAuthError::InvalidConfiguration);
    }
    let http = blocking_client().map_err(|_| MicrosoftAuthError::TokenExchange)?;
    let response = BasicClient::new(ClientId::new(client_id.to_owned()))
        .set_auth_type(AuthType::RequestBody)
        .set_token_uri(TokenUrl::new(TOKEN.into()).expect("fixed token endpoint"))
        .exchange_refresh_token(refresh_token)
        .add_scope(Scope::new("XboxLive.signin".into()))
        .add_scope(Scope::new("offline_access".into()))
        .request(&|request| oauth_http(&http, request))
        .map_err(|_| MicrosoftAuthError::TokenExchange)?;
    Ok(MicrosoftSession {
        access_token: response.access_token().clone(),
        refresh_token: Some(response.refresh_token().unwrap_or(refresh_token).clone()),
        expires_in: response.expires_in(),
    })
}

fn valid_client_id(value: &str) -> bool {
    let pieces: Vec<_> = value.split('-').collect();
    pieces.len() == 5
        && pieces
            .into_iter()
            .zip([8, 4, 4, 4, 12])
            .all(|(part, expected)| {
                part.len() == expected && part.bytes().all(|b| b.is_ascii_hexdigit())
            })
}

fn listener_error(error: io::Error) -> MicrosoftAuthError {
    MicrosoftAuthError::Listener(error.kind())
}

#[cfg(test)]
mod tests {
    use super::*;
    const CLIENT: &str = "a1234567-0000-0000-0000-000000000123";

    #[test]
    fn creates_pkce_and_rejects_mismatched_duplicate_and_cross_origin_callbacks() {
        let login = MicrosoftLogin::begin(CLIENT).unwrap();
        let params: std::collections::BTreeMap<_, _> =
            login.authorization_url().query_pairs().collect();
        assert_eq!(params["code_challenge_method"], "S256");
        assert_eq!(params["client_id"], CLIENT);
        assert!(params["redirect_uri"].starts_with("http://localhost:"));
        let state = &params["state"];
        let valid = format!("GET {CALLBACK}?code=stub&state={state} HTTP/1.1\r\n");
        assert!(matches!(
            callback(&valid, login.redirect.url(), &login.state),
            Callback::Code(_)
        ));
        for bad in [
            format!("GET {CALLBACK}?code=stub&state=wrong HTTP/1.1\r\n"),
            format!("GET {CALLBACK}?code=stub&state={state}&state={state} HTTP/1.1\r\n"),
            format!("GET //elsewhere.test{CALLBACK}?code=stub&state={state} HTTP/1.1\r\n"),
        ] {
            assert!(matches!(
                callback(&bad, login.redirect.url(), &login.state),
                Callback::Ignore
            ));
        }
    }

    #[test]
    fn accepts_only_the_bound_loopback_callback_and_cancels_without_authentication() {
        let login = MicrosoftLogin::begin(CLIENT).unwrap();
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            login.wait_for_callback(&cancelled, Duration::from_secs(1)),
            Err(MicrosoftAuthError::Cancelled)
        ));
        cancelled.store(false, Ordering::Release);
        let mut stream = TcpStream::connect(login.listener.local_addr().unwrap()).unwrap();
        let state = login.state.secret();
        write!(
            stream,
            "GET {CALLBACK}?error=access_denied&state={state} HTTP/1.1\r\n\r\n"
        )
        .unwrap();
        assert!(matches!(
            login.wait_for_callback(&cancelled, Duration::from_secs(1)),
            Err(MicrosoftAuthError::Cancelled)
        ));
    }

    #[test]
    fn callback_ignores_incomplete_headers_and_delivers_the_full_response() {
        let login = MicrosoftLogin::begin(CLIENT).unwrap();
        let address = login.listener.local_addr().unwrap();
        let state = login.state.secret().to_owned();
        thread::scope(|scope| {
            let server = scope
                .spawn(|| login.wait_for_callback(&AtomicBool::new(false), Duration::from_secs(2)));
            let mut incomplete = TcpStream::connect(address).unwrap();
            incomplete
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            write!(
                incomplete,
                "GET {CALLBACK}?code=synthetic&state={state} HTTP/1.1\r\n"
            )
            .unwrap();
            incomplete.shutdown(std::net::Shutdown::Write).unwrap();
            let mut rejection = String::new();
            incomplete.read_to_string(&mut rejection).unwrap();
            assert!(rejection.starts_with("HTTP/1.1 400 Bad Request\r\n"));

            let mut client = TcpStream::connect(address).unwrap();
            write!(
                client,
                "GET {CALLBACK}?code=synthetic&state={state} HTTP/1.1\r\nHost: {address}\r\nUser-Agent: {}\r\n\r\n",
                "a".repeat(2048)
            )
            .unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut response = String::new();
            client.read_to_string(&mut response).unwrap();
            assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
            let (headers, body) = response.split_once("\r\n\r\n").unwrap();
            assert!(headers.contains("Content-Type: text/plain; charset=utf-8"));
            assert!(
                headers
                    .lines()
                    .any(|line| line == format!("Content-Length: {}", body.len()))
            );
            if crate::language::system_language() == Some("en") {
                assert!(headers.contains("Content-Language: en"));
                assert!(body.starts_with("You're almost in MCSquad Arcade!"));
                assert!(body.contains("finish signing in."));
            } else {
                assert!(headers.contains("Content-Language: es"));
                assert!(body.starts_with("¡Ya casi estás en MCSquad Arcade!"));
                assert!(body.contains("terminar de iniciar sesión."));
            }
            assert_eq!(server.join().unwrap().unwrap().secret(), "synthetic");
        });
    }

    #[test]
    fn sends_code_and_pkce_verifier_only_to_the_registered_token_endpoint() {
        let login = MicrosoftLogin::begin(CLIENT).unwrap();
        let redirect = login.redirect.as_str().to_owned();
        let session = login.exchange(AuthorizationCode::new("synthetic-code".into()), &|request: HttpRequest| {
            assert_eq!(request.method(), "POST");
            assert_eq!(request.uri().to_string(), TOKEN);
            let bytes = request.body();
            let body = oauth2::url::form_urlencoded::parse(bytes).collect::<std::collections::BTreeMap<_,_>>();
            assert_eq!(body["client_id"], CLIENT);
            assert_eq!(body["code"], "synthetic-code");
            assert_eq!(body["redirect_uri"], redirect);
            assert!(body["code_verifier"].len() >= 43);
            assert!(!body.contains_key("client_secret"));
            oauth2::http::Response::builder()
                .header("content-type", "application/json")
                .body(br#"{"token_type":"Bearer","access_token":"fixture-access","refresh_token":"fixture-refresh","expires_in":3600}"#.to_vec())
                .map_err(io::Error::other)
        }).unwrap();
        assert!(session.refresh_token.is_some());
        assert_eq!(session.expires_in, Some(Duration::from_secs(3600)));
    }
}
