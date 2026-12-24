use mcsquad_launcher::distribution::{Distribution, Server};
use serde_json::{Value, json};
use std::io::{self, ErrorKind};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::oneshot;

fn field<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    let text = data.get(key)?.as_str()?.trim();
    (!text.is_empty() && text.len() <= 128 && !text.contains(char::is_control)).then_some(text)
}

fn activity(global: &Value, server: &Value) -> Option<(String, Value)> {
    let id = field(global, "clientId")?;
    if !id.bytes().all(|b| b.is_ascii_digit()) || id.parse::<u64>().ok()? == 0 {
        return None;
    }
    let name = field(server, "shortId")?;
    let state = format!("Servidor: {name}");
    if state.len() > 128 {
        return None;
    }
    let start = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let activity = json!({
        "state": state,
        "timestamps": {"start": start},
        "assets": {
            "large_image": field(server, "largeImageKey")?,
            "large_text": field(server, "largeImageText")?,
            "small_image": field(global, "smallImageKey")?,
            "small_text": field(global, "smallImageText")?,
        }
    });
    Some((id.to_owned(), activity))
}

// The detached worker has no Tauri runtime. Dropping the sender closes the IPC
// connection even if Discord is still waiting for the handshake.
pub fn start(distribution: &Distribution, server: &Server) -> Option<oneshot::Sender<()>> {
    let (id, data) = activity(distribution.discord.as_ref()?, server.discord.as_ref()?)?;
    let (stop, stopped) = oneshot::channel();
    std::thread::Builder::new()
        .name("discord".into())
        .spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            let session = runtime.spawn(async move {
                for index in 0..10 {
                    if let Ok(stream) = connect(index).await {
                        let _ = publish(stream, &id, data).await;
                        break;
                    }
                }
            });
            let abort = session.abort_handle();
            runtime.spawn(async move {
                let _ = stopped.await;
                abort.abort();
            });
            let _ = runtime.block_on(session);
        })
        .ok()?;
    Some(stop)
}

#[cfg(windows)]
async fn connect(index: u8) -> io::Result<tokio::net::windows::named_pipe::NamedPipeClient> {
    tokio::net::windows::named_pipe::ClientOptions::new()
        .open(format!(r"\\.\pipe\discord-ipc-{index}"))
}

#[cfg(unix)]
async fn connect(index: u8) -> io::Result<tokio::net::UnixStream> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    tokio::net::UnixStream::connect(dir.join(format!("discord-ipc-{index}"))).await
}

async fn send(stream: &mut (impl AsyncWrite + Unpin), opcode: u32, bytes: &[u8]) -> io::Result<()> {
    stream.write_u32_le(opcode).await?;
    stream.write_u32_le(bytes.len() as u32).await?;
    stream.write_all(bytes).await
}

async fn receive(stream: &mut (impl AsyncRead + AsyncWrite + Unpin)) -> io::Result<Value> {
    loop {
        let opcode = stream.read_u32_le().await?;
        let size = stream.read_u32_le().await?;
        if size > 64 * 1024 {
            return Err(ErrorKind::InvalidData.into());
        }
        let mut bytes = vec![0; size as usize];
        stream.read_exact(&mut bytes).await?;
        match opcode {
            1 => return Ok(serde_json::from_slice(&bytes)?),
            3 => send(stream, 4, &bytes).await?,
            _ => return Err(ErrorKind::InvalidData.into()),
        }
    }
}

async fn publish(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    id: &str,
    data: Value,
) -> io::Result<()> {
    tokio::time::timeout(Duration::from_secs(5), async {
        let hello = json!({"v": 1, "client_id": id});
        send(&mut stream, 0, hello.to_string().as_bytes()).await?;
        if receive(&mut stream).await?["evt"] != "READY" {
            return Err(ErrorKind::InvalidData.into());
        }
        let command = json!({
            "cmd": "SET_ACTIVITY", "nonce": "1",
            "args": {"pid": std::process::id(), "activity": data}
        });
        send(&mut stream, 1, command.to_string().as_bytes()).await
    })
    .await??;
    while receive(&mut stream).await?["evt"] != "ERROR" {}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nebula_fields_only() {
        let mut global =
            json!({"clientId":"123", "smallImageKey":"icon", "smallImageText":"Squad"});
        let server = json!({"shortId":"QA", "largeImageKey":"world", "largeImageText":"Test", "address":"private"});
        let (id, data) = activity(&global, &server).unwrap();
        assert_eq!(id, "123");
        assert_eq!(data["state"], "Servidor: QA");
        assert_eq!(data["assets"]["large_image"], "world");
        assert!(!data.to_string().contains("private"));
        assert!(activity(&global, &Value::Null).is_none());
        for invalid in ["0", "not-an-id", "123\n456"] {
            global["clientId"] = json!(invalid);
            assert!(activity(&global, &server).is_none());
        }
    }

    #[tokio::test]
    async fn waits_for_ready_and_answers_ping_until_disconnect() {
        let (client, mut peer) = tokio::io::duplex(1024);
        let task = tokio::spawn(publish(client, "123", json!({"state":"QA"})));
        assert_eq!(peer.read_u32_le().await.unwrap(), 0);
        let mut hello = vec![0; peer.read_u32_le().await.unwrap() as usize];
        peer.read_exact(&mut hello).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&hello).unwrap(),
            json!({"v":1,"client_id":"123"})
        );
        send(&mut peer, 1, br#"{"evt":"READY"}"#).await.unwrap();
        let request = receive(&mut peer).await.unwrap();
        assert_eq!(request["cmd"], "SET_ACTIVITY");
        assert_eq!(request["args"]["activity"]["state"], "QA");
        send(&mut peer, 3, b"ping").await.unwrap();
        assert_eq!(peer.read_u32_le().await.unwrap(), 4);
        assert_eq!(peer.read_u32_le().await.unwrap(), 4);
        assert_eq!(
            peer.read_u32_le().await.unwrap(),
            u32::from_le_bytes(*b"ping")
        );
        drop(peer);
        assert_eq!(
            task.await.unwrap().unwrap_err().kind(),
            ErrorKind::UnexpectedEof
        );
    }

    #[tokio::test]
    async fn refuses_to_publish_without_ready() {
        let (client, mut peer) = tokio::io::duplex(256);
        send(&mut peer, 1, br#"{"evt":"ERROR"}"#).await.unwrap();
        let error = publish(client, "123", json!({})).await.unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        let mut sent = Vec::new();
        peer.read_to_end(&mut sent).await.unwrap();
        assert_eq!(
            sent.len(),
            8 + u32::from_le_bytes(sent[4..8].try_into().unwrap()) as usize
        );
    }

    #[tokio::test]
    async fn rejects_oversized_frames_before_allocating() {
        let (mut client, mut peer) = tokio::io::duplex(32);
        peer.write_u32_le(1).await.unwrap();
        peer.write_u32_le(u32::MAX).await.unwrap();
        assert_eq!(
            receive(&mut client).await.unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
}
