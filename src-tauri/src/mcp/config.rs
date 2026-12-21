//! Carga de configuración MCP y redacción de secretos.
//!
//! Decisiones: archivo inexistente -> sin servidores; `mcpServers` ausente ->
//! sin servidores; `mcpServers` presente pero que no es objeto -> `McpConfigError`.
//! Entradas sin `command` ni `url` http(s) se omiten.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value};

use crate::error::AppError;

const REDACTED: &str = "<REDACTED>";
const SENSITIVE_MARKERS: [&str; 5] = ["token", "key", "secret", "password", "auth"];

#[derive(Debug, Clone)]
pub enum McpTransportConfig {
    Stdio {
        command: String,
        args: Vec<String>,
        env: BTreeMap<String, String>,
    },
    Http {
        url: String,
        headers: BTreeMap<String, String>,
    },
}

#[derive(Debug, Clone)]
pub struct McpServerConfig {
    pub name: String,
    pub transport: McpTransportConfig,
    pub env_keys: Vec<String>,
    pub configured: bool,
}

#[derive(Debug, Clone, Default)]
pub struct McpConfig {
    pub servers: Vec<McpServerConfig>,
    pub redactor: SecretRedactor,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerSummaryDto {
    #[serde(rename = "serverName")]
    pub server_name: String,
    pub transport: String,
    pub configured: bool,
    pub command: Option<String>,
    pub url: Option<String>,
    pub env_keys: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SecretRedactor {
    secrets: Vec<String>,
}

impl SecretRedactor {
    pub fn from_servers(servers: &[McpServerConfig]) -> Self {
        let mut secrets: Vec<String> = Vec::new();
        for server in servers {
            let map = match &server.transport {
                McpTransportConfig::Stdio { env, .. } => env,
                McpTransportConfig::Http { headers, .. } => headers,
            };
            for (k, v) in map {
                let lk = k.to_lowercase();
                if !v.is_empty() && SENSITIVE_MARKERS.iter().any(|m| lk.contains(m)) {
                    secrets.push(v.clone());
                }
            }
        }
        secrets.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        secrets.dedup();
        Self { secrets }
    }

    pub fn redact(&self, text: &str) -> String {
        let mut out = text.to_string();
        for s in &self.secrets {
            out = out.replace(s.as_str(), REDACTED);
        }
        redact_bearer(&out)
    }

    pub fn redact_optional(&self, text: Option<&str>) -> Option<String> {
        text.map(|t| self.redact(t))
    }
}

/// Sustituye el token que sigue a `Bearer ` / `bearer ` (sin regex).
fn redact_bearer(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let pos = ["Bearer ", "bearer "]
            .iter()
            .filter_map(|p| rest.find(p))
            .min();
        let Some(pos) = pos else {
            out.push_str(rest);
            break;
        };
        let after = pos + "Bearer ".len();
        out.push_str(&rest[..after]);
        let tail = &rest[after..];
        let end = tail
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';' | ')'))
            .unwrap_or(tail.len());
        if end == 0 {
            rest = tail;
            continue;
        }
        out.push_str(REDACTED);
        rest = &tail[end..];
    }
    out
}

fn string_map(value: Option<&Value>) -> BTreeMap<String, String> {
    value
        .and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

fn parse_server(name: &str, entry: &Map<String, Value>) -> Option<McpServerConfig> {
    let command = entry
        .get("command")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|c| !c.is_empty());
    if let Some(command) = command {
        let args = entry
            .get("args")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let env = string_map(entry.get("env"));
        let env_keys: Vec<String> = env.keys().cloned().collect();
        return Some(McpServerConfig {
            name: name.to_string(),
            transport: McpTransportConfig::Stdio {
                command: command.to_string(),
                args,
                env,
            },
            env_keys,
            configured: true,
        });
    }
    let url = entry
        .get("url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|u| u.starts_with("http://") || u.starts_with("https://"))?;
    Some(McpServerConfig {
        name: name.to_string(),
        transport: McpTransportConfig::Http {
            url: url.to_string(),
            headers: string_map(entry.get("headers")),
        },
        env_keys: Vec::new(),
        configured: true,
    })
}

pub fn load_mcp_config_from_path(path: &Path) -> Result<McpConfig, AppError> {
    if !path.exists() {
        return Ok(McpConfig::default());
    }
    let raw = std::fs::read_to_string(path)
        .map_err(|_| AppError::mcp_config("No se pudo leer el archivo de configuración MCP."))?;
    let root: Value = serde_json::from_str(&raw).map_err(|_| {
        AppError::mcp_config("El archivo de configuración MCP no es un JSON válido.")
    })?;
    let root = root.as_object().ok_or_else(|| {
        AppError::mcp_config("El archivo de configuración MCP debe contener un objeto JSON.")
    })?;
    let servers_value = match root.get("mcpServers") {
        None => return Ok(McpConfig::default()),
        Some(v) => v,
    };
    let servers_obj = servers_value
        .as_object()
        .ok_or_else(|| AppError::mcp_config("La clave \"mcpServers\" debe ser un objeto."))?;
    let servers: Vec<McpServerConfig> = servers_obj
        .iter()
        .filter_map(|(name, v)| v.as_object().and_then(|o| parse_server(name, o)))
        .collect();
    let redactor = SecretRedactor::from_servers(&servers);
    Ok(McpConfig { servers, redactor })
}

pub fn load_mcp_config() -> Result<McpConfig, AppError> {
    let path = match std::env::var("MONDEY_MCP_CONFIG_PATH") {
        Ok(p) if !p.trim().is_empty() => PathBuf::from(p),
        _ => {
            let home = std::env::var("HOME")
                .ok()
                .filter(|h| !h.is_empty())
                .or_else(|| std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty()))
                .ok_or_else(|| {
                    AppError::mcp_config("No se pudo resolver el directorio home del usuario.")
                })?;
            PathBuf::from(home)
                .join(".gemini")
                .join("config")
                .join("mcp_config.json")
        }
    };
    load_mcp_config_from_path(&path)
}

/// Quita `user:pass@` de una URL.
fn sanitize_url(url: &str) -> String {
    let Some(scheme_end) = url.find("://") else {
        return url.to_string();
    };
    let (scheme, rest) = url.split_at(scheme_end + 3);
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    match authority.rfind('@') {
        Some(at) => format!("{scheme}{}{}", &authority[at + 1..], &rest[authority_end..]),
        None => url.to_string(),
    }
}

pub fn servers_summary(config: &McpConfig) -> Vec<McpServerSummaryDto> {
    config
        .servers
        .iter()
        .map(|s| {
            let (transport, command, url) = match &s.transport {
                McpTransportConfig::Stdio { command, .. } => ("stdio", Some(command.clone()), None),
                McpTransportConfig::Http { url, .. } => ("http", None, Some(sanitize_url(url))),
            };
            McpServerSummaryDto {
                server_name: s.name.clone(),
                transport: transport.to_string(),
                configured: s.configured,
                command,
                url,
                env_keys: s.env_keys.clone(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(dir: &tempfile::TempDir, body: &str) -> PathBuf {
        let p = dir.path().join("mcp_config.json");
        fs::write(&p, body).unwrap();
        p
    }

    const SAMPLE: &str = r#"{"mcpServers":{
        "teable":{"command":"npx","args":["-y","teable-mcp"],"env":{"TEABLE_API_KEY":"secret-value-xyz","MODE":"x"}},
        "remote":{"url":"https://user:pw123@example.com/mcp?x=1","headers":{"Authorization":"Bearer tok123"}},
        "vacio":{"foo":1}
    }}"#;

    #[test]
    fn parses_stdio_and_http() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = load_mcp_config_from_path(&write(&dir, SAMPLE)).unwrap();
        assert_eq!(cfg.servers.len(), 2);
        let s = cfg.servers.iter().find(|s| s.name == "teable").unwrap();
        match &s.transport {
            McpTransportConfig::Stdio { command, args, env } => {
                assert_eq!(command, "npx");
                assert_eq!(args, &vec!["-y".to_string(), "teable-mcp".to_string()]);
                assert_eq!(env["TEABLE_API_KEY"], "secret-value-xyz");
            }
            _ => panic!("esperaba stdio"),
        }
        assert_eq!(s.env_keys, vec!["MODE", "TEABLE_API_KEY"]);
        assert!(cfg
            .servers
            .iter()
            .any(|s| matches!(s.transport, McpTransportConfig::Http { .. })));
    }

    #[test]
    fn summary_hides_secrets_and_sanitizes_url() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = load_mcp_config_from_path(&write(&dir, SAMPLE)).unwrap();
        let sums = servers_summary(&cfg);
        let json = serde_json::to_string(&sums).unwrap();
        assert!(!json.contains("secret-value-xyz"));
        assert!(!json.contains("pw123"));
        assert!(!json.contains("tok123"));
        assert!(json.contains("serverName") && json.contains("envKeys"));
        let t = sums.iter().find(|s| s.server_name == "teable").unwrap();
        assert!(t.env_keys.contains(&"TEABLE_API_KEY".to_string()));
        assert_eq!(t.transport, "stdio");
        assert_eq!(t.command.as_deref(), Some("npx"));
        let r = sums.iter().find(|s| s.server_name == "remote").unwrap();
        assert_eq!(r.url.as_deref(), Some("https://example.com/mcp?x=1"));
    }

    #[test]
    fn missing_file_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = load_mcp_config_from_path(&dir.path().join("nope.json")).unwrap();
        assert!(cfg.servers.is_empty());
    }

    #[test]
    fn malformed_or_invalid_root_errors() {
        let dir = tempfile::tempdir().unwrap();
        let err = load_mcp_config_from_path(&write(&dir, "{ no json")).unwrap_err();
        assert!(matches!(err, AppError::McpConfig(_)));
        assert!(load_mcp_config_from_path(&write(&dir, "[1]")).is_err());
        assert!(load_mcp_config_from_path(&write(&dir, r#"{"mcpServers":[]}"#)).is_err());
        assert!(load_mcp_config_from_path(&write(&dir, "{}"))
            .unwrap()
            .servers
            .is_empty());
    }

    #[test]
    fn redactor_removes_literal_and_bearer() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = load_mcp_config_from_path(&write(&dir, SAMPLE)).unwrap();
        let out = cfg
            .redactor
            .redact("fallo con secret-value-xyz y Bearer tok123 fin");
        assert!(!out.contains("secret-value-xyz"));
        assert!(!out.contains("tok123"));
        assert!(out.contains("<REDACTED>"));
        let out = SecretRedactor::default().redact("h: bearer abc999, ok");
        assert_eq!(out, "h: bearer <REDACTED>, ok");
        assert_eq!(
            SecretRedactor::default()
                .redact_optional(Some("Bearer zzz"))
                .as_deref(),
            Some("Bearer <REDACTED>")
        );
        assert_eq!(SecretRedactor::default().redact_optional(None), None);
    }
}
