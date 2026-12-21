//! Estructuras y utilidades JSON-RPC 2.0 para el cliente MCP.
//!
//! Decisión: la respuesta se valida con `parse_jsonrpc_response` (devuelve el
//! `result` o un `AppError::McpProtocol`), en lugar de un enum `RpcOutcome`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::AppError;

#[derive(Debug, Clone, Deserialize)]
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
    pub data: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolSummaryDto {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerCheckDto {
    pub server_name: String,
    pub connected: bool,
    pub protocol_version: Option<String>,
    pub server_info_name: Option<String>,
    pub tool_count: usize,
    pub tools: Vec<McpToolSummaryDto>,
    pub message: Option<String>,
}

pub fn jsonrpc_request(id: u64, method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

/// Valida una respuesta JSON-RPC 2.0 y devuelve su `result`.
pub fn parse_jsonrpc_response(raw: &Value, expected_id: u64) -> Result<Value, AppError> {
    let obj = raw
        .as_object()
        .ok_or_else(|| AppError::mcp_protocol("La respuesta MCP no es un objeto JSON-RPC."))?;
    if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(AppError::mcp_protocol(
            "La respuesta MCP no declara jsonrpc \"2.0\".",
        ));
    }
    if obj.get("id").and_then(Value::as_u64) != Some(expected_id) {
        return Err(AppError::mcp_protocol(
            "El id de la respuesta MCP no coincide con la solicitud.",
        ));
    }
    if let Some(err) = obj.get("error") {
        return Err(match serde_json::from_value::<JsonRpcError>(err.clone()) {
            Ok(e) => AppError::mcp_protocol(format!(
                "El servidor MCP devolvió un error (código {}): {}",
                e.code, e.message
            )),
            Err(_) => AppError::mcp_protocol("El servidor MCP devolvió un error malformado."),
        });
    }
    obj.get("result")
        .cloned()
        .ok_or_else(|| AppError::mcp_protocol("La respuesta MCP no contiene \"result\"."))
}

pub fn parse_initialize_result(result: &Value) -> (Option<String>, Option<String>) {
    let version = result
        .get("protocolVersion")
        .and_then(Value::as_str)
        .map(str::to_string);
    let name = result
        .get("serverInfo")
        .and_then(|s| s.get("name"))
        .and_then(Value::as_str)
        .map(str::to_string);
    (version, name)
}

pub fn parse_tools_list(result: &Value) -> Vec<McpToolSummaryDto> {
    result
        .get("tools")
        .and_then(Value::as_array)
        .map(|tools| {
            tools
                .iter()
                .filter_map(|t| {
                    let name = t.get("name")?.as_str()?.to_string();
                    let description = t
                        .get("description")
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    Some(McpToolSummaryDto { name, description })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse_tool_call_result(result: &Value) -> Result<Value, AppError> {
    let text = result
        .get("content")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .and_then(|c| c.get("text"))
        .and_then(Value::as_str);
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(AppError::mcp_protocol(
            text.unwrap_or("La herramienta MCP reportó un error."),
        ));
    }
    match text {
        Some(t) => {
            Ok(serde_json::from_str::<Value>(t).unwrap_or_else(|_| Value::String(t.to_string())))
        }
        None => Ok(result.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_has_jsonrpc_fields() {
        let r = jsonrpc_request(7, "tools/list", json!({}));
        assert_eq!(r["jsonrpc"], "2.0");
        assert_eq!(r["id"], 7);
        assert_eq!(r["method"], "tools/list");
        assert_eq!(r["params"], json!({}));
    }

    #[test]
    fn response_result_ok() {
        let raw = json!({"jsonrpc":"2.0","id":1,"result":{"a":1}});
        assert_eq!(parse_jsonrpc_response(&raw, 1).unwrap()["a"], 1);
    }

    #[test]
    fn response_error_includes_code_and_message() {
        let raw = json!({"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"no method"}});
        let msg = parse_jsonrpc_response(&raw, 1).unwrap_err().to_string();
        assert!(msg.contains("-32601") && msg.contains("no method"));
    }

    #[test]
    fn response_id_mismatch_is_protocol_error() {
        let raw = json!({"jsonrpc":"2.0","id":2,"result":{}});
        assert!(matches!(
            parse_jsonrpc_response(&raw, 1),
            Err(AppError::McpProtocol(_))
        ));
    }

    #[test]
    fn response_bad_version_or_missing_result() {
        assert!(parse_jsonrpc_response(&json!({"jsonrpc":"1.0","id":1,"result":{}}), 1).is_err());
        assert!(parse_jsonrpc_response(&json!({"jsonrpc":"2.0","id":1}), 1).is_err());
        assert!(parse_jsonrpc_response(&json!([1]), 1).is_err());
    }

    #[test]
    fn initialize_result_extracts_fields() {
        let r = json!({"protocolVersion":"2024-11-05","serverInfo":{"name":"srv"}});
        assert_eq!(
            parse_initialize_result(&r),
            (Some("2024-11-05".into()), Some("srv".into()))
        );
        assert_eq!(parse_initialize_result(&json!({})), (None, None));
    }

    #[test]
    fn tools_list_skips_invalid() {
        let r = json!({"tools":[{"name":"a","description":"d"},{"description":"x"},{"name":5},{"name":"b"}]});
        let t = parse_tools_list(&r);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].description.as_deref(), Some("d"));
        assert_eq!(t[1].name, "b");
        assert!(parse_tools_list(&json!({})).is_empty());
    }

    #[test]
    fn tool_call_is_error() {
        let r = json!({"isError":true,"content":[{"type":"text","text":"falló"}]});
        assert!(parse_tool_call_result(&r)
            .unwrap_err()
            .to_string()
            .contains("falló"));
        let r = json!({"isError":true});
        assert!(parse_tool_call_result(&r)
            .unwrap_err()
            .to_string()
            .contains("reportó un error"));
    }

    #[test]
    fn tool_call_content_text() {
        let r = json!({"content":[{"type":"text","text":"{\"x\":1}"}]});
        assert_eq!(parse_tool_call_result(&r).unwrap()["x"], 1);
        let r = json!({"content":[{"type":"text","text":"hola"}]});
        assert_eq!(parse_tool_call_result(&r).unwrap(), json!("hola"));
        let r = json!({"other":1});
        assert_eq!(parse_tool_call_result(&r).unwrap(), r);
    }
}
