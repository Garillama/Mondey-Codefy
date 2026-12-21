//! Transportes MCP: stdio (proceso hijo) y Streamable HTTP (bloqueante).

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use serde_json::Value;

use crate::error::AppError;
use crate::mcp::config::{McpServerConfig, McpTransportConfig};
use crate::mcp::protocol::{jsonrpc_request, parse_jsonrpc_response};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_ERROR_TEXT: usize = 300;

pub trait McpTransport {
    fn request(&mut self, method: &str, params: Value) -> Result<Value, AppError>;
}

fn truncate(text: &str) -> String {
    let t: String = text.chars().take(MAX_ERROR_TEXT).collect();
    if text.chars().count() > MAX_ERROR_TEXT {
        format!("{t}…")
    } else {
        t
    }
}

// ---------------------------------------------------------------- stdio

pub struct StdioTransport {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    next_id: u64,
}

impl StdioTransport {
    pub fn spawn(
        command: &str,
        args: &[String],
        env: &BTreeMap<String, String>,
    ) -> Result<Self, AppError> {
        let mut child = Command::new(command)
            .args(args)
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                AppError::mcp_connection(format!(
                    "No se pudo iniciar el servidor MCP \"{command}\": {e}"
                ))
            })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| AppError::mcp_connection("El proceso MCP no expone stdin."))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::mcp_connection("El proceso MCP no expone stdout."))?;
        if let Some(stderr) = child.stderr.take() {
            // Drena stderr para que el hijo nunca se bloquee escribiendo logs.
            thread::spawn(move || for _ in BufReader::new(stderr).lines() {});
        }
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(l) => {
                        if tx.send(l).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            child,
            stdin,
            lines: rx,
            next_id: 1,
        })
    }
}

impl McpTransport for StdioTransport {
    fn request(&mut self, method: &str, params: Value) -> Result<Value, AppError> {
        let id = self.next_id;
        self.next_id += 1;
        let payload = jsonrpc_request(id, method, params).to_string();
        self.stdin
            .write_all(payload.as_bytes())
            .and_then(|_| self.stdin.write_all(b"\n"))
            .and_then(|_| self.stdin.flush())
            .map_err(|e| {
                AppError::mcp_connection(format!("No se pudo escribir al servidor MCP: {e}"))
            })?;
        let deadline = std::time::Instant::now() + REQUEST_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            let line = match self.lines.recv_timeout(remaining) {
                Ok(l) => l,
                Err(RecvTimeoutError::Timeout) => {
                    return Err(AppError::mcp_connection(
                        "Tiempo de espera agotado esperando respuesta del servidor MCP.",
                    ))
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(AppError::mcp_connection(
                        "El servidor MCP cerró la salida (EOF) antes de responder.",
                    ))
                }
            };
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Ok(value) = serde_json::from_str::<Value>(trimmed) else {
                continue;
            };
            if value.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            return parse_jsonrpc_response(&value, id);
        }
    }
}

impl Drop for StdioTransport {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

// ----------------------------------------------------------------- http

pub struct HttpTransport {
    client: reqwest::blocking::Client,
    url: String,
    headers: BTreeMap<String, String>,
    next_id: u64,
    session_id: Option<String>,
}

impl HttpTransport {
    pub fn new(url: &str, headers: &BTreeMap<String, String>) -> Result<Self, AppError> {
        let client = reqwest::blocking::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|e| {
                AppError::mcp_connection(format!("No se pudo crear el cliente HTTP: {e}"))
            })?;
        Ok(Self {
            client,
            url: url.to_string(),
            headers: headers.clone(),
            next_id: 1,
            session_id: None,
        })
    }
}

/// Extrae de un cuerpo SSE el mensaje JSON con `id == expected_id`.
pub fn parse_sse_response(body: &str, expected_id: u64) -> Result<Value, AppError> {
    let mut data = String::new();
    let mut found: Option<Value> = None;
    let mut flush = |data: &mut String, found: &mut Option<Value>| {
        if !data.is_empty() {
            if let Ok(v) = serde_json::from_str::<Value>(data) {
                if v.get("id").and_then(Value::as_u64) == Some(expected_id) && found.is_none() {
                    *found = Some(v);
                }
            }
            data.clear();
        }
    };
    for line in body.lines() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            flush(&mut data, &mut found);
        } else if let Some(rest) = line.strip_prefix("data:") {
            if !data.is_empty() {
                data.push('\n');
            }
            data.push_str(rest.strip_prefix(' ').unwrap_or(rest));
        }
    }
    flush(&mut data, &mut found);
    found.ok_or_else(|| {
        AppError::mcp_protocol("La respuesta SSE no contiene un mensaje con el id esperado.")
    })
}

impl McpTransport for HttpTransport {
    fn request(&mut self, method: &str, params: Value) -> Result<Value, AppError> {
        let id = self.next_id;
        self.next_id += 1;
        let mut req = self
            .client
            .post(&self.url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json, text/event-stream");
        for (k, v) in &self.headers {
            req = req.header(k.as_str(), v.as_str());
        }
        if let Some(sid) = &self.session_id {
            req = req.header("Mcp-Session-Id", sid.as_str());
        }
        let resp = req
            .body(jsonrpc_request(id, method, params).to_string())
            .send()
            .map_err(|e| {
                AppError::mcp_connection(format!(
                    "Fallo de conexión con el servidor MCP: {}",
                    truncate(&e.to_string())
                ))
            })?;
        let status = resp.status();
        if let Some(sid) = resp
            .headers()
            .get("mcp-session-id")
            .and_then(|v| v.to_str().ok())
        {
            self.session_id = Some(sid.to_string());
        }
        let is_sse = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .map(|c| c.contains("text/event-stream"))
            .unwrap_or(false);
        let body = resp.text().map_err(|e| {
            AppError::mcp_connection(format!(
                "No se pudo leer la respuesta MCP: {}",
                truncate(&e.to_string())
            ))
        })?;
        if !status.is_success() {
            return Err(AppError::mcp_connection(format!(
                "El servidor MCP respondió HTTP {}: {}",
                status.as_u16(),
                truncate(&body)
            )));
        }
        let value = if is_sse {
            parse_sse_response(&body, id)?
        } else {
            serde_json::from_str::<Value>(&body)
                .map_err(|_| AppError::mcp_protocol("La respuesta HTTP MCP no es JSON válido."))?
        };
        parse_jsonrpc_response(&value, id)
    }
}

pub fn create_transport(server: &McpServerConfig) -> Result<Box<dyn McpTransport>, AppError> {
    match &server.transport {
        McpTransportConfig::Stdio { command, args, env } => {
            Ok(Box::new(StdioTransport::spawn(command, args, env)?))
        }
        McpTransportConfig::Http { url, headers } => {
            Ok(Box::new(HttpTransport::new(url, headers)?))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sse_picks_matching_id_and_joins_data_lines() {
        let body = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":9,\"result\":{}}\n\n\
event: message\ndata: {\"jsonrpc\":\"2.0\",\n data:\"id\":2,\"result\":{\"ok\":true}}\n\n";
        // el segundo evento usa "data:" sin espacio en la continuación
        let body = body.replace(" data:\"id\"", "data: \"id\"");
        let v = parse_sse_response(&body, 2).unwrap();
        assert_eq!(v["result"]["ok"], json!(true));
        assert!(parse_sse_response(&body, 5).is_err());
    }

    #[test]
    fn spawn_missing_command_is_connection_error() {
        let err = StdioTransport::spawn("definitely-not-a-real-cmd-xyz", &[], &BTreeMap::new())
            .err()
            .unwrap();
        assert!(matches!(err, AppError::McpConnection(_)));
    }

    #[test]
    fn stdio_roundtrip_with_node_script() {
        if Command::new("node").arg("--version").output().is_err() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("server.js");
        std::fs::write(
            &script,
            r#"
const rl = require('readline').createInterface({ input: process.stdin });
rl.on('line', (line) => {
  let msg; try { msg = JSON.parse(line); } catch { return; }
  console.log('log noise');
  console.log(JSON.stringify({ jsonrpc: '2.0', id: 999, result: {} }));
  let result = {};
  if (msg.method === 'initialize') result = { protocolVersion: '2024-11-05', serverInfo: { name: 'fake' } };
  else if (msg.method === 'tools/list') result = { tools: [{ name: 'echo', description: 'Echo' }] };
  else if (msg.method === 'tools/call') result = { content: [{ type: 'text', text: JSON.stringify(msg.params.arguments) }] };
  console.log(JSON.stringify({ jsonrpc: '2.0', id: msg.id, result }));
});
"#,
        )
        .unwrap();
        let mut t = StdioTransport::spawn(
            "node",
            &[script.to_string_lossy().to_string()],
            &BTreeMap::new(),
        )
        .unwrap();
        let init = t.request("initialize", json!({})).unwrap();
        assert_eq!(init["serverInfo"]["name"], "fake");
        let tools = t.request("tools/list", json!({})).unwrap();
        assert_eq!(tools["tools"][0]["name"], "echo");
        let call = t
            .request("tools/call", json!({"name":"echo","arguments":{"a":1}}))
            .unwrap();
        assert_eq!(call["content"][0]["text"], "{\"a\":1}");
    }
}
