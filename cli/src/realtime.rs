//! WebSocket messages invalidate the HTTP cache only. Never transmit game data.
use super::cloud::{sha256_hex, token_hex, Cloud};
use serde_json::{json, Value};
use std::{
    io,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc,
    },
    time::{Duration, Instant},
};
use tungstenite::{stream::MaybeTlsStream, Message};

#[derive(Default)]
pub struct Live {
    pub wake: AtomicBool,
    pub changed: AtomicBool,
    pub connected: AtomicBool,
}
impl Live {
    pub fn start(remote: &Cloud) -> Arc<Self> {
        let live = Arc::new(Self::default());
        if std::env::var("AFK_CLOUD_ENDPOINT").is_ok_and(|s| !s.is_empty()) {
            return live;
        }
        let topic = format!(
            "realtime:afk-{}",
            sha256_hex(&format!("notify:{}", remote.secret))
        );
        let key: String = remote
            .key
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        let url = format!(
            "wss://{}/realtime/v1/websocket?apikey={key}&vsn=1.0.0",
            &remote.url[8..]
        );
        let worker = live.clone();
        std::thread::spawn(move || {
            let mut delay = 2;
            loop {
                let _ = worker.listen(&url, &topic);
                if worker.connected.swap(false, Relaxed) {
                    delay = 2
                }
                std::thread::sleep(Duration::from_secs(delay));
                delay = (delay * 2).min(60);
            }
        });
        live
    }
    fn listen(&self, url: &str, topic: &str) -> Result<(), Box<dyn std::error::Error>> {
        let (mut ws, _) = tungstenite::client::connect_with_config(url, None, 0)?;
        let tcp = match ws.get_mut() {
            MaybeTlsStream::Plain(s) => s,
            MaybeTlsStream::Rustls(s) => &mut s.sock,
            _ => return Err(io::Error::from(io::ErrorKind::Unsupported).into()),
        };
        tcp.set_read_timeout(Some(Duration::from_millis(250)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(1)))?;
        let send = |topic: &str, event: &str, payload: Value| -> io::Result<(Message, String)> {
            let id = token_hex(6).map_err(|_| io::Error::other("random"))?;
            Ok((
                Message::text(
                    json!({"topic":topic,"event":event,"payload":payload,"ref":id}).to_string(),
                ),
                id,
            ))
        };
        let (join, id) = send(
            topic,
            "phx_join",
            json!({"config":{"broadcast":{"ack":false,"self":false},"presence":{"enabled":false},"postgres_changes":[],"private":false}}),
        )?;
        ws.send(join)?;
        let mut beat = Instant::now();
        let mut heartbeat = None;
        loop {
            if !self.connected.load(Relaxed) && beat.elapsed().as_secs() >= 8 {
                return Ok(());
            }
            if beat.elapsed().as_secs() >= 20 {
                if heartbeat.is_some() {
                    return Ok(());
                }
                let (msg, id) = send("phoenix", "heartbeat", json!({}))?;
                ws.send(msg)?;
                heartbeat = Some(id);
                beat = Instant::now();
            }
            if self.connected.load(Relaxed) && self.changed.swap(false, Relaxed) {
                ws.send(
                    send(
                        topic,
                        "broadcast",
                        json!({"type":"broadcast","event":"changed","payload":{}}),
                    )?
                    .0,
                )?;
            }
            let msg = match ws.read() {
                Ok(Message::Text(t)) => serde_json::from_str::<Value>(&t)?,
                Ok(Message::Close(_)) => return Ok(()),
                Ok(_) => continue,
                Err(tungstenite::Error::Io(e))
                    if matches!(
                        e.kind(),
                        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                    ) =>
                {
                    continue
                }
                Err(e) => return Err(e.into()),
            };
            match msg["event"].as_str() {
                Some("phx_reply") if msg["ref"] == id => {
                    if msg["payload"]["status"] != "ok" {
                        return Ok(());
                    }
                    self.connected.store(true, Relaxed);
                    self.wake.store(true, Relaxed);
                }
                Some("phx_reply") if heartbeat.as_deref() == msg["ref"].as_str() => {
                    heartbeat = None
                }
                Some("broadcast") if msg["topic"] == topic => self.wake.store(true, Relaxed),
                Some("phx_error" | "phx_close") => return Ok(()),
                _ => (),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_broadcast_only_invalidates() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let live = Arc::new(Live::default());
        let worker = live.clone();
        let server = std::thread::spawn(move || {
            let stream = listener.accept().unwrap().0;
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            let join: Value = serde_json::from_str(ws.read().unwrap().to_text().unwrap()).unwrap();
            assert_eq!(join["event"], "phx_join");
            assert_eq!(join["topic"], "test");
            ws.send(Message::text(
                json!({"event":"phx_reply","ref":join["ref"],"payload":{"status":"ok"}})
                    .to_string(),
            ))
            .unwrap();
            let notice: Value =
                serde_json::from_str(ws.read().unwrap().to_text().unwrap()).unwrap();
            assert_eq!(
                notice["payload"],
                json!({"type":"broadcast","event":"changed","payload":{}})
            );
            assert!(worker.wake.swap(false, Relaxed));
            ws.send(Message::text(
                json!({"event":"broadcast","topic":"test","payload":{"game":"ignored"}})
                    .to_string(),
            ))
            .unwrap();
            ws.close(None).unwrap();
        });
        live.changed.store(true, Relaxed);
        live.listen(&url, "test").unwrap();
        server.join().unwrap();
        assert!(live.wake.load(Relaxed));
    }
}
