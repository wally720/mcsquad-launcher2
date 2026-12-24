use hickory_resolver::{
    TokioResolver,
    proto::rr::{RData, rdata::SRV},
};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Cursor, Read},
    net::{IpAddr, Ipv6Addr},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpStream, lookup_host},
    time::timeout,
};

const DEADLINE: Duration = Duration::from_secs(5);
const MAX_RESPONSE: usize = 128 * 1024 + 8;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Players {
    online: u32,
    max: u32,
}

fn endpoint(address: &str) -> Option<(&str, u16)> {
    let (host, port) = if let Some(address) = address.strip_prefix('[') {
        let (host, rest) = address.split_once(']')?;
        host.parse::<Ipv6Addr>().ok()?;
        (
            host,
            if rest.is_empty() {
                25565
            } else {
                rest.strip_prefix(':')?.parse().ok()?
            },
        )
    } else {
        let (host, port) = match address.split_once(':') {
            Some((host, port)) => (host, port.parse().ok()?),
            None => (address, 25565),
        };
        if host.len() > 253
            || !host
                .strip_suffix('.')
                .unwrap_or(host)
                .split('.')
                .all(|label| {
                    !label.is_empty()
                        && label.len() <= 63
                        && !label.starts_with('-')
                        && !label.ends_with('-')
                        && label
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                })
        {
            return None;
        }
        (host, port)
    };
    (port != 0).then_some((host, port))
}

fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            !ip.is_private()
                && !ip.is_loopback()
                && !ip.is_link_local()
                && !ip.is_documentation()
                && !matches!(
                    ip.octets(),
                    [0 | 224..=255, ..]
                        | [100, 64..=127, ..]
                        | [192, 0, 0, _]
                        | [192, 88, 99, _]
                        | [198, 18 | 19, ..]
                )
        }
        IpAddr::V6(ip) => {
            if let Some(ip) = ip.to_ipv4_mapped() {
                return public_ip(ip.into());
            }
            matches!(ip.segments()[0], 0x2000..=0x3fff)
                && !matches!(
                    ip.segments(),
                    [0x2001, 0..=0x1ff | 0xdb8, ..] | [0x2002 | 0x3fff, ..]
                )
        }
    }
}

fn write_varint(mut number: u32, bytes: &mut Vec<u8>) {
    while number >= 128 {
        bytes.push((number as u8 & 0x7f) | 0x80);
        number >>= 7;
    }
    bytes.push(number as u8);
}

fn length_byte(byte: u8, shift: u32, result: &mut u32) -> io::Result<bool> {
    if shift == 28 && byte > 0x07 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    *result |= u32::from(byte & 0x7f) << shift;
    Ok(byte < 128)
}

fn read_varint(input: &mut Cursor<&[u8]>) -> io::Result<u32> {
    let mut result = 0;
    for shift in (0..=28).step_by(7) {
        let mut byte = [0];
        Read::read_exact(input, &mut byte)?;
        if length_byte(byte[0], shift, &mut result)? {
            return Ok(result);
        }
    }
    Err(io::ErrorKind::InvalidData.into())
}

fn players(packet: &[u8]) -> io::Result<Players> {
    #[derive(Deserialize)]
    struct Response {
        players: Players,
    }
    let mut cursor = Cursor::new(packet);
    if read_varint(&mut cursor)? != 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let length = read_varint(&mut cursor)? as usize;
    let json = &packet[cursor.position() as usize..];
    if json.len() != length {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let Response { players } = serde_json::from_slice(json).map_err(io::Error::other)?;
    if players.online > players.max {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(players)
}

async fn exchange(mut stream: TcpStream, host: &str, port: u16) -> io::Result<Players> {
    // Minecraft Java status handshake: legacy-compatible protocol 47, next state 1.
    let mut handshake = vec![0, 47];
    write_varint(host.len() as u32, &mut handshake);
    handshake.extend_from_slice(host.as_bytes());
    handshake.extend_from_slice(&port.to_be_bytes());
    handshake.push(1);
    let mut request = Vec::new();
    write_varint(handshake.len() as u32, &mut request);
    request.extend(handshake);
    request.extend([1, 0]); // Status request (frame length 1, packet ID 0).
    stream.write_all(&request).await?;
    let mut length = 0;
    for shift in (0..=28).step_by(7) {
        if length_byte(stream.read_u8().await?, shift, &mut length)? {
            break;
        }
    }
    let length = length as usize;
    if !(3..=MAX_RESPONSE).contains(&length) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut packet = vec![0; length];
    stream.read_exact(&mut packet).await?;
    players(&packet)
}

fn targets<'a>(
    host: &str,
    port: u16,
    records: impl Iterator<Item = &'a SRV>,
) -> Vec<(String, u16)> {
    let mut routes = Vec::new();
    for record in records {
        if record.target.is_root() {
            // A root target explicitly withdraws the service.
            return Vec::new();
        }
        let name = record.target.to_ascii();
        if record.port != 0 && endpoint(&name).is_some() {
            routes.push((
                record.priority,
                std::cmp::Reverse(record.weight),
                name,
                record.port,
            ));
        }
    }
    if routes.is_empty() {
        return vec![(host.to_owned(), port)];
    }
    routes.sort_by_key(|r| (r.0, r.1));
    routes
        .into_iter()
        .map(|(_, _, name, port)| (name, port))
        .collect()
}

async fn resolve(host: &str, port: u16) -> Vec<(String, u16)> {
    if host.parse::<IpAddr>().is_err() {
        let lookup = async {
            let resolver = TokioResolver::builder_tokio().ok()?.build().ok()?;
            let name = format!("_minecraft._tcp.{}.", host.trim_end_matches('.'));
            resolver.srv_lookup(name).await.ok()
        };
        if let Ok(Some(answer)) = timeout(Duration::from_millis(1500), lookup).await {
            return targets(
                host,
                port,
                answer.answers().iter().filter_map(|r| match &r.data {
                    RData::SRV(srv) => Some(srv),
                    _ => None,
                }),
            );
        }
    }
    vec![(host.to_owned(), port)]
}

async fn probe(target: (&str, u16), original: (&str, u16)) -> Option<Players> {
    for socket in lookup_host(target)
        .await
        .ok()?
        .filter(|socket| public_ip(socket.ip()))
    {
        if let Ok(Ok(stream)) = timeout(Duration::from_secs(2), TcpStream::connect(socket)).await
            && let Ok(status) = exchange(stream, original.0, original.1).await
        {
            return Some(status);
        }
    }
    None
}

async fn try_routes<F: Future<Output = Option<Players>>>(
    routes: Vec<(String, u16)>,
    mut attempt: impl FnMut(String, u16) -> F,
) -> Option<Players> {
    let mut routes = routes.into_iter();
    while let Some((host, port)) = routes.next() {
        // Reserve time for a backup if the first server accepts TCP but never replies.
        if routes.len() == 0 {
            return attempt(host, port).await;
        }
        if let Ok(Some(status)) = timeout(Duration::from_secs(2), attempt(host, port)).await {
            return Some(status);
        }
    }
    None
}

pub async fn query(address: &str) -> Option<Players> {
    let original = endpoint(address)?;
    timeout(DEADLINE, async {
        let routes = resolve(original.0, original.1).await;
        try_routes(routes, |host, port| async move {
            probe((&host, port), original).await
        })
        .await
    })
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[test]
    fn orders_srv_by_priority_then_descending_weight_and_respects_withdrawal() {
        let srv = |priority, weight, port, name: &str| {
            SRV::new(priority, weight, port, name.parse().unwrap())
        };
        let records = [
            srv(20, 100, 25562, "backup.example."),
            srv(10, 1, 25563, "first.example."),
            srv(10, 5, 25564, "preferred.example."),
            srv(0, 0, 0, "invalid.example."),
        ];
        assert_eq!(
            targets("play.example", 25580, records.iter()),
            [
                ("preferred.example.".into(), 25564),
                ("first.example.".into(), 25563),
                ("backup.example.".into(), 25562)
            ]
        );
        assert_eq!(
            targets("play.example", 25580, records[3..].iter()),
            [("play.example".into(), 25580)]
        );
        assert!(targets("play.example", 25580, [srv(0, 0, 0, ".")].iter()).is_empty());
    }

    #[tokio::test]
    async fn numeric_destinations_skip_srv_and_still_block_loopback() {
        assert_eq!(
            resolve("127.0.0.1", 25580).await,
            [("127.0.0.1".into(), 25580)]
        );
        assert_eq!(
            probe(("127.0.0.1", 25580), ("example.org", 25565)).await,
            None
        );
    }

    #[tokio::test]
    async fn fails_over_without_contacting_later_targets_after_success() {
        let routes = [25570, 25571, 25572].map(|port| ("test.example.".to_owned(), port));
        let mut ports = Vec::new();
        let status = Players { online: 2, max: 8 };
        let result = try_routes(routes.into(), |host, port| {
            assert_eq!(host, "test.example.");
            ports.push(port);
            std::future::ready((port == 25571).then_some(status))
        })
        .await;
        assert_eq!(ports, [25570, 25571]);
        assert_eq!(result, Some(status));
    }

    #[test]
    fn rejects_over_capacity_player_counts() {
        let json = br#"{"players":{"online":2,"max":1}}"#;
        let mut packet = vec![0, json.len() as u8];
        packet.extend(json);
        assert!(players(&packet).is_err());
    }

    #[test]
    fn accepts_status_endpoints_without_allowing_local_destinations() {
        assert_eq!(
            endpoint("play.example.org:25580"),
            Some(("play.example.org", 25580))
        );
        assert_eq!(endpoint("[2001:4860::1]"), Some(("2001:4860::1", 25565)));
        for value in [
            "https://a.example",
            "user@a.example",
            "a.example:0",
            "x\0.example",
            "a..example",
        ] {
            assert!(endpoint(value).is_none(), "{value:?}");
        }
        for ip in [
            "127.0.0.1",
            "10.0.0.1",
            "100.64.0.1",
            "169.254.169.254",
            "::1",
            "::ffff:192.168.1.1",
            "2002:c000:0204::",
        ] {
            assert!(!public_ip(ip.parse().unwrap()), "{ip}");
        }
        assert!(public_ip("8.8.8.8".parse().unwrap()));
        assert!(public_ip("2001:4860::1".parse().unwrap()));
    }

    #[tokio::test]
    async fn exchanges_status_only_and_accepts_a_fragmented_response() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut expected = vec![9, 0, 47, 3, b'q', b'a', b'x'];
            expected.extend_from_slice(&address.port().to_be_bytes());
            expected.extend([1, 1, 0]);
            let mut request = vec![0; expected.len()];
            socket.read_exact(&mut request).await.unwrap();
            assert_eq!(request, expected);
            let json = br#"{"players":{"online":0,"max":20,"sample":[{"name":"Synthetic"}]}}"#;
            let mut packet = vec![(json.len() + 2) as u8, 0, json.len() as u8];
            packet.extend(json);
            for chunk in packet.chunks(5) {
                socket.write_all(chunk).await.unwrap();
            }
        });
        let client = TcpStream::connect(address).await.unwrap();
        let result = timeout(DEADLINE, exchange(client, "qax", address.port()))
            .await
            .unwrap()
            .unwrap();
        server.await.unwrap();
        assert_eq!(result, Players { online: 0, max: 20 });
        assert_eq!(
            serde_json::to_value(result).unwrap(),
            serde_json::json!({"online":0,"max":20})
        );
        for packet in [&[1, 0, 0][..], &[0, 4, b'{', b'}'][..], &[0xff; 6][..]] {
            assert!(players(packet).is_err());
        }
    }
}
