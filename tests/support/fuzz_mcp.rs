use airust::mcp::{McpError, McpLimits, McpServer};
use airust::KnowledgeEntry;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, ReadHalf, WriteHalf};

const RECORDS: [(&str, &str); 2] = [("a", "Alpha Grüße"), ("b", "Beta 東京")];
const RAW_FRAME_BYTES: usize = 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RawReply {
    Silent,
    InvalidRequest,
    Request,
    Ping,
    Optional,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlainPing {
    jsonrpc: String,
    method: String,
    id: Value,
}

struct RawLine {
    bytes: Vec<u8>,
    expected: RawReply,
    id: Option<Value>,
    progress_token: Option<Value>,
    answered: bool,
}

impl RawLine {
    fn protocol_id(value: &Value) -> Option<Value> {
        if value.is_string() || value.is_i64() {
            return Some(value.clone());
        }
        let number = value.as_f64()?;
        (number.fract() == 0.0 && number.abs() < (1u64 << 53) as f64).then(|| json!(number as i64))
    }

    fn new(payload: &[u8]) -> Self {
        let bytes: Vec<_> = payload.iter().copied().filter(|&b| b != b'\n').collect();
        let json = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
        let parsed = serde_json::from_slice::<Value>(json);
        let msg = parsed.as_ref().ok();
        let method = msg.and_then(|m| m["method"].as_str());
        let request = msg.filter(|m| {
            m["jsonrpc"] == "2.0"
                && method.is_some()
                && m.get("result").is_none()
                && m.get("error").is_none()
        });
        let id = request
            .and_then(|m| m.get("id"))
            .and_then(Self::protocol_id);
        let progress_token = request
            .filter(|_| {
                method == Some("tools/call") && id.is_some() && bytes.len() < RAW_FRAME_BYTES
            })
            .and_then(|m| m.pointer("/params/_meta/progressToken"))
            .and_then(Self::protocol_id);
        let expected = if bytes.len() + 1 > RAW_FRAME_BYTES {
            RawReply::Silent
        } else if let Some(msg) = msg {
            if msg.get("result").is_some() || msg.get("error").is_some() {
                RawReply::Optional
            } else if let Some(method) = method {
                if method == "ping"
                    && id.is_some()
                    && serde_json::from_slice::<PlainPing>(json).is_ok_and(|ping| {
                        ping.jsonrpc == "2.0"
                            && ping.method == "ping"
                            && Self::protocol_id(&ping.id) == id
                    })
                {
                    RawReply::Ping
                } else if msg.get("id").is_none() || method.starts_with("notifications/") {
                    RawReply::Optional
                } else {
                    RawReply::Request
                }
            } else {
                RawReply::InvalidRequest
            }
        } else if serde_json::Deserializer::from_slice(json)
            .into_iter::<Value>()
            .next()
            .is_some_and(|first| first.is_ok())
        {
            RawReply::Optional
        } else {
            RawReply::Silent
        };
        Self {
            bytes,
            expected,
            id,
            progress_token,
            answered: false,
        }
    }

    fn needs_reply(&self) -> bool {
        !self.answered
            && matches!(
                self.expected,
                RawReply::InvalidRequest | RawReply::Request | RawReply::Ping
            )
    }

    fn observe(&mut self, message: &Value) {
        if message.get("method").is_some() {
            assert_eq!(message["method"], "notifications/progress");
            let token = self
                .progress_token
                .as_ref()
                .expect("unsolicited progress notification");
            assert_eq!(message.pointer("/params/progressToken"), Some(token));
            assert!(
                message.get("id").is_none()
                    && message.get("result").is_none()
                    && message.get("error").is_none()
            );
            return;
        }
        assert!(
            self.expected != RawReply::Silent,
            "reply to a discarded raw line: {message}"
        );
        assert!(!self.answered, "duplicate raw reply: {message}");
        self.answered = true;
        assert_ne!(
            message.get("result").is_some(),
            message.get("error").is_some()
        );
        if message["id"].is_null() {
            assert!(self.expected != RawReply::Ping);
            assert_eq!(message["error"]["code"], -32600);
            if self.expected == RawReply::InvalidRequest {
                assert!(message.get("id").is_none(), "rmcp omits an unreadable ID");
            }
        } else {
            assert!(self.expected != RawReply::InvalidRequest);
            assert_eq!(
                message.get("id"),
                self.id.as_ref(),
                "uncorrelated raw reply"
            );
            if self.expected == RawReply::Ping {
                assert_eq!(message.get("result"), Some(&json!({})));
            }
        }
    }
}

struct Client {
    reader: BufReader<ReadHalf<DuplexStream>>,
    writer: WriteHalf<DuplexStream>,
    chunk: usize,
    raw: Option<RawLine>,
}

impl Client {
    async fn send(&mut self, message: Value) {
        let mut bytes = serde_json::to_vec(&message).unwrap();
        bytes.push(b'\n');
        for (i, part) in bytes.chunks(self.chunk).enumerate() {
            self.writer.write_all(part).await.unwrap();
            if i == 0 && part.len() < bytes.len() {
                tokio::task::yield_now().await;
            }
        }
    }

    async fn read_message(&mut self) -> Option<Value> {
        let mut line = String::new();
        if self.reader.read_line(&mut line).await.unwrap() == 0 {
            return None;
        }
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["jsonrpc"], "2.0");
        Some(reply)
    }

    async fn receive(&mut self) -> Value {
        let reply = self
            .read_message()
            .await
            .expect("expected a response before EOF");
        assert_ne!(reply.get("result").is_some(), reply.get("error").is_some());
        reply
    }

    async fn response(&mut self, id: &Value) -> Value {
        loop {
            let reply = self
                .read_message()
                .await
                .expect("expected a response before EOF");
            if reply.get("id") == Some(id) {
                assert_ne!(reply.get("result").is_some(), reply.get("error").is_some());
                return reply;
            }
            self.raw
                .as_mut()
                .expect("unexpected reply ID")
                .observe(&reply);
        }
    }

    async fn raw_action(&mut self, mut line: RawLine, ping_id: u64) {
        line.bytes.push(b'\n');
        self.writer.write_all(&line.bytes).await.unwrap();
        while line.needs_reply() {
            let reply = self
                .read_message()
                .await
                .expect("missing response to the raw request");
            line.observe(&reply);
        }
        self.raw = Some(line);
        self.send(json!({"jsonrpc":"2.0","id":ping_id,"method":"ping"}))
            .await;
        assert_eq!(
            self.response(&json!(ping_id)).await.get("result"),
            Some(&json!({}))
        );
    }

    async fn pipeline(&mut self) {
        let mut pending = vec![json!(90), json!("91")];
        for id in &pending {
            self.send(json!({"jsonrpc":"2.0","id":id,"method":"ping"}))
                .await;
        }
        while !pending.is_empty() {
            let reply = self.receive().await;
            let position = pending
                .iter()
                .position(|id| Some(id) == reply.get("id"))
                .expect("reply ID must belong to one unanswered ping");
            pending.swap_remove(position);
            assert!(reply["result"].is_object());
        }
    }

    async fn call(&mut self, id: Value, name: &str, arguments: Value) -> Value {
        self.send(json!({"jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name, "arguments":arguments}}))
            .await;
        self.response(&id).await
    }

    async fn check_records(&mut self, base: u64) {
        let r = self.call(json!(base), "airust_status", json!({})).await;
        assert_eq!(
            r["result"]["structuredContent"]["data"]["stats"]["entries"],
            2
        );
        for (i, (id, text)) in RECORDS.iter().enumerate() {
            let r = self
                .call(
                    json!(base + i as u64 + 1),
                    "airust_find_matches",
                    json!({"strategy":"exact","text":text}),
                )
                .await;
            let hits = r["result"]["structuredContent"]["data"]["matches"]
                .as_array()
                .unwrap();
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0]["id"].as_str(), Some(*id));
            assert_eq!(hits[0]["excerpt"].as_str(), Some(*text));
        }
    }

    async fn action(&mut self, number: usize, bytes: &[u8]) {
        let op = bytes[0];
        let field = String::from_utf8_lossy(&bytes[1..bytes.len().min(17)]);
        let id = if op & 8 == 0 {
            json!(number)
        } else {
            json!(format!("item-{number}"))
        };
        let (tool, args, expected) = match op % 8 {
            0 => ("airust_status", json!({}), None),
            1 => ("airust_search", json!({"query":"Alpha"}), None),
            2 => (
                "airust_search",
                json!({"query":[field]}),
                Some("invalid_arguments"),
            ),
            3 => (
                "airust_status",
                json!({format!("extra-{field}"):true}),
                Some("invalid_arguments"),
            ),
            4 => (
                "airust_search",
                json!({"query":"x".repeat(65)}),
                Some("invalid_arguments"),
            ),
            5 => {
                let r = self.call(id, &format!("unknown-{field}"), json!({})).await;
                assert_eq!(r["error"]["code"], -32602);
                return;
            }
            6 => {
                // Incomplete JSON on its own line cannot be an answerable request.
                self.writer.write_all(b"{\n").await.unwrap();
                self.send(json!({"jsonrpc":"2.0","id":id,"method":"ping"}))
                    .await;
                let r = self.response(&id).await;
                assert!(r["result"].is_object());
                return;
            }
            _ => (
                "airust_search",
                json!({"query":"x".repeat(1200)}),
                Some("argument_budget"),
            ),
        };
        let r = self.call(id, tool, args).await;
        let result = &r["result"];
        assert_eq!(
            result["isError"].as_bool().unwrap_or(false),
            expected.is_some()
        );
        match expected {
            Some(code) => assert_eq!(result["structuredContent"]["error"]["code"], code),
            None => assert!(result["structuredContent"]["data"].is_object()),
        }
    }
}

pub struct McpCampaign;

impl McpCampaign {
    pub fn exercise(input: &[u8]) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        runtime.block_on(async {
            tokio::time::timeout(Duration::from_secs(5), Self::session(input))
                .await
                .expect("bounded in-memory MCP session must finish");
        });
    }

    async fn session(input: &[u8]) {
        let input = &input[..input.len().min(4096)];
        let (&control, payload) = input.split_first().unwrap_or((&0, &[]));
        let raw = (control & 0x80 != 0).then(|| RawLine::new(payload));
        let base = if raw
            .as_ref()
            .and_then(|line| line.id.as_ref())
            .and_then(Value::as_u64)
            .is_some_and(|id| id <= 102)
        {
            1000
        } else {
            0
        };
        let server = McpServer::from_entries(
            RECORDS.map(|(id, text)| KnowledgeEntry::new(id, text)),
            McpLimits {
                max_query_bytes: 64,
                max_frame_bytes: if raw.is_some() { RAW_FRAME_BYTES } else { 2048 },
                max_request_id_bytes: if raw.is_some() {
                    RAW_FRAME_BYTES
                } else {
                    McpLimits::default().max_request_id_bytes
                },
                ..Default::default()
            },
        )
        .unwrap();
        let (peer, server_io) = tokio::io::duplex(8192);
        let (reader, writer) = tokio::io::split(server_io);
        let task = tokio::spawn(server.serve(reader, writer));
        let (reader, writer) = tokio::io::split(peer);
        let mut client = Client {
            reader: BufReader::new(reader),
            writer,
            chunk: 1 + usize::from(control >> 2),
            raw: None,
        };
        client.send(json!({"jsonrpc":"2.0","id":base,"method":"initialize","params":{
            "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"fuzz","version":"1"}}})).await;
        assert_eq!(
            client.response(&json!(base)).await["result"]["serverInfo"]["name"],
            "airust"
        );
        client
            .send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
            .await;
        client.check_records(base + 1).await;
        let ending = if let Some(raw) = raw {
            client.raw_action(raw, base + 50).await;
            0
        } else {
            for (i, bytes) in payload.chunks(payload.len().div_ceil(8).max(1)).enumerate() {
                client.action(i + 10, bytes).await;
            }
            if control % 3 == 0 {
                client.pipeline().await;
            }
            control % 3
        };
        client.check_records(base + 100).await;
        match ending {
            0 => {}
            1 => {
                let bytes =
                    serde_json::to_vec(&json!({"jsonrpc":"2.0","id":99,"method":"ping"})).unwrap();
                let n = 1 + usize::from(payload.first().copied().unwrap_or(0)) % (bytes.len() - 1);
                client.writer.write_all(&bytes[..n]).await.unwrap();
            }
            _ => {
                client
                    .send(json!({"jsonrpc":"2.0","id":"i".repeat(129),"method":"ping"}))
                    .await;
            }
        }
        client.writer.shutdown().await.unwrap();
        while let Some(extra) = client.read_message().await {
            client
                .raw
                .as_mut()
                .expect("unexpected response after final checks")
                .observe(&extra);
        }
        let result = task.await.expect("MCP server task panicked");
        match ending {
            0 => result.unwrap(),
            1 => assert!(matches!(result, Ok(()) | Err(McpError::Transport(_)))),
            _ => assert!(matches!(result, Err(McpError::Transport(_)))),
        }
    }
}
