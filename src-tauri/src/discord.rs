use mcsquad_launcher::distribution::{Distribution, Server};
use serde_json::{Value, json};
use std::io::{self, BufRead, ErrorKind, Read};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{oneshot, watch};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Phase {
    Waiting,
    Loading,
    Exploring,
    Joined,
}

impl Phase {
    fn details(self) -> &'static str {
        use mcsquad_launcher::language::native_text;
        match self {
            Self::Waiting => native_text("Esperando al Cliente...", "Waiting for the client..."),
            Self::Loading => native_text("Cargando el juego...", "Loading the game..."),
            Self::Exploring => native_text(
                "¡Explorando un mundo sin fin de posibilidades!",
                "Exploring a world of endless possibilities!",
            ),
            Self::Joined => native_text(
                "¡En una aventura inolvidable!",
                "On an unforgettable adventure!",
            ),
        }
    }
}

fn observe(
    mut output: impl BufRead,
    joined: &str,
    updates: watch::Sender<Phase>,
) -> io::Result<()> {
    let mut line = Vec::new();
    let mut phase = Phase::Waiting;
    while !updates.is_closed() && phase != Phase::Joined {
        line.clear();
        if output.by_ref().take(8192).read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        if !line.ends_with(b"\n") {
            output.skip_until(b'\n')?;
            continue;
        }
        let Ok(text) = std::str::from_utf8(&line) else {
            continue;
        };
        let Some((_, message)) = text
            .trim()
            .strip_prefix('[')
            .and_then(|s| s.split_once("]: "))
        else {
            continue;
        };
        let next = if message == joined {
            Phase::Joined
        } else if message == "Sound engine started" {
            Phase::Exploring
        } else if message.starts_with("Starting FancyModLoader version ")
            || (message.starts_with("ModLauncher ") && message.contains(" starting: "))
            || (message.starts_with("MinecraftForge ") && message.ends_with(" Initialized"))
            || (message.starts_with("Loading Minecraft ")
                && message.contains(" with Fabric Loader "))
        {
            Phase::Loading
        } else {
            continue;
        };
        if next > phase {
            phase = next;
            let _ = updates.send(phase);
        }
    }
    drop(line);
    // Java must never block on a full pipe after Discord exits.
    io::copy(&mut output, &mut io::sink())?;
    Ok(())
}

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

pub struct Presence {
    id: String,
    data: Value,
    joined: String,
}

pub fn configure(distribution: &Distribution, server: &Server, player: &str) -> Option<Presence> {
    let (id, data) = activity(distribution.discord.as_ref()?, server.discord.as_ref()?)?;
    Some(Presence {
        id,
        data,
        joined: format!("[CHAT] {player} joined the game"),
    })
}

impl Presence {
    pub fn start(self, output: std::process::ChildStdout) -> Option<oneshot::Sender<()>> {
        let Self { id, data, joined } = self;
        let (updates, phases) = watch::channel(Phase::Waiting);
        std::thread::Builder::new()
            .name("game-status".into())
            .spawn(move || {
                let _ = observe(io::BufReader::new(output), &joined, updates);
            })
            .ok()?;
        // The detached worker has no Tauri runtime.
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
                let session = async move {
                    for index in 0..10 {
                        if let Ok(stream) = connect(index).await {
                            let _ = publish(stream, &id, data, phases).await;
                            break;
                        }
                    }
                };
                runtime.block_on(async {
                    tokio::select! {
                        _ = stopped => (),
                        _ = session => (),
                    }
                });
            })
            .ok()?;
        Some(stop)
    }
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
    let opcode = stream.read_u32_le().await?;
    let size = stream.read_u32_le().await?;
    if size > 64 * 1024 {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut bytes = vec![0; size as usize];
    stream.read_exact(&mut bytes).await?;
    match opcode {
        1 => Ok(serde_json::from_slice(&bytes)?),
        3 => {
            send(stream, 4, &bytes).await?;
            Ok(Value::Null)
        }
        _ => Err(ErrorKind::InvalidData.into()),
    }
}

async fn publish(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    id: &str,
    mut data: Value,
    mut phases: watch::Receiver<Phase>,
) -> io::Result<()> {
    let mut stream = BufReader::new(&mut stream);
    tokio::time::timeout(Duration::from_secs(5), async {
        let hello = json!({"v": 1, "client_id": id});
        send(&mut stream, 0, hello.to_string().as_bytes()).await?;
        loop {
            let event = receive(&mut stream).await?;
            if !event.is_null() {
                return if event["evt"] == "READY" {
                    Ok(())
                } else {
                    Err(io::Error::from(ErrorKind::InvalidData))
                };
            }
        }
    })
    .await??;
    let mut nonce = 0;
    loop {
        nonce += 1;
        data["details"] = json!(phases.borrow_and_update().details());
        let command = json!({
            "cmd": "SET_ACTIVITY", "nonce": nonce.to_string(),
            "args": {"pid": std::process::id(), "activity": data}
        });
        send(&mut stream, 1, command.to_string().as_bytes()).await?;
        loop {
            tokio::select! {
                Ok(()) = phases.changed() => break,
                // Do not cancel a partially consumed frame when a phase arrives.
                ready = stream.fill_buf() => {
                    ready?;
                    if receive(&mut stream).await?["evt"] == "ERROR" {
                        return Err(ErrorKind::InvalidData.into());
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_recognizes_local_join_and_never_regresses() {
        let joined = "[CHAT] PlayerQA joined the game";
        let loading = "[main/INFO]: ModLauncher 11 starting: java\r\n";
        let sound = "[Render thread/INFO]: Sound engine started\n";
        let other = "[Render thread/INFO]: [CHAT] OtherQA joined the game\n";
        let local = format!("[Render thread/INFO]: {joined}\n");
        for (input, expected) in [
            (
                format!("{other}[INFO]: [CHAT] <OtherQA> {joined}\n"),
                Phase::Waiting,
            ),
            (format!("{}{}", "a".repeat(8192), local), Phase::Waiting),
            (loading.to_owned(), Phase::Loading),
            (format!("{sound}{loading}{other}"), Phase::Exploring),
            (format!("{loading}{sound}{local}{sound}"), Phase::Joined),
        ] {
            let (tx, rx) = watch::channel(Phase::Waiting);
            let mut reader = io::BufReader::with_capacity(3, input.as_bytes());
            observe(&mut reader, joined, tx).unwrap();
            assert_eq!(*rx.borrow(), expected);
            assert!(reader.fill_buf().unwrap().is_empty());
        }
    }

    #[test]
    fn drains_output_when_discord_is_unavailable() {
        let (tx, rx) = watch::channel(Phase::Waiting);
        drop(rx);
        let data = vec![0; 256 * 1024];
        let mut input = data.as_slice();
        observe(&mut input, "", tx).unwrap();
        assert!(input.is_empty());
    }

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
        let (updates, phases) = watch::channel(Phase::Waiting);
        let task = tokio::spawn(publish(client, "123", json!({"state":"QA"}), phases));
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
        assert_eq!(
            request["args"]["activity"]["details"],
            Phase::Waiting.details()
        );
        send(&mut peer, 3, b"ping").await.unwrap();
        assert_eq!(peer.read_u32_le().await.unwrap(), 4);
        assert_eq!(peer.read_u32_le().await.unwrap(), 4);
        assert_eq!(
            peer.read_u32_le().await.unwrap(),
            u32::from_le_bytes(*b"ping")
        );
        for phase in [Phase::Loading, Phase::Exploring, Phase::Joined] {
            updates.send(phase).unwrap();
            let update = receive(&mut peer).await.unwrap();
            assert_eq!(update["args"]["activity"]["details"], phase.details());
            assert_ne!(update["nonce"], request["nonce"]);
        }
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
        let error = publish(client, "123", json!({}), watch::channel(Phase::Waiting).1)
            .await
            .unwrap_err();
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
