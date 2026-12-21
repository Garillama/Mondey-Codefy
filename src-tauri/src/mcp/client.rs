//! Cliente MCP de alto nivel sobre un `McpTransport`, con redacción de secretos.

use serde_json::{json, Value};

use crate::error::AppError;
use crate::mcp::config::{McpServerConfig, SecretRedactor};
use crate::mcp::protocol::{parse_tool_call_result, parse_tools_list, McpToolSummaryDto};
use crate::mcp::transport::{create_transport, McpTransport};

pub struct McpClient {
    transport: Box<dyn McpTransport>,
    redactor: SecretRedactor,
}

impl McpClient {
    pub fn new(transport: Box<dyn McpTransport>, redactor: SecretRedactor) -> Self {
        Self {
            transport,
            redactor,
        }
    }

    pub fn from_server(
        server: &McpServerConfig,
        redactor: SecretRedactor,
    ) -> Result<Self, AppError> {
        match create_transport(server) {
            Ok(t) => Ok(Self::new(t, redactor)),
            Err(e) => Err(redact_error(&redactor, e)),
        }
    }

    pub fn redact(&self, text: &str) -> String {
        self.redactor.redact(text)
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, AppError> {
        match self.transport.request(method, params) {
            Ok(v) => Ok(v),
            Err(e) => Err(redact_error(&self.redactor, e)),
        }
    }

    pub fn initialize(&mut self) -> Result<Value, AppError> {
        self.request(
            "initialize",
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "mondey-codefy", "version": "0.1.0" }
            }),
        )
    }

    pub fn ping(&mut self) -> Result<Value, AppError> {
        self.request("ping", json!({}))
    }

    pub fn list_tools(&mut self) -> Result<Vec<McpToolSummaryDto>, AppError> {
        let result = self.request("tools/list", json!({}))?;
        Ok(parse_tools_list(&result))
    }

    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<Value, AppError> {
        let result = self.request(
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        )?;
        parse_tool_call_result(&result).map_err(|e| redact_error(&self.redactor, e))
    }
}

fn redact_error(redactor: &SecretRedactor, err: AppError) -> AppError {
    match err {
        AppError::McpConnection(m) => AppError::mcp_connection(redactor.redact(&m)),
        AppError::McpProtocol(m) => AppError::mcp_protocol(redactor.redact(&m)),
        AppError::McpConfig(m) => AppError::mcp_config(redactor.redact(&m)),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::config::McpTransportConfig;
    use std::cell::RefCell;
    use std::collections::{BTreeMap, VecDeque};
    use std::rc::Rc;

    type Calls = Rc<RefCell<Vec<(String, Value)>>>;

    struct MockTransport {
        responses: VecDeque<Result<Value, AppError>>,
        calls: Calls,
    }

    impl McpTransport for MockTransport {
        fn request(&mut self, method: &str, params: Value) -> Result<Value, AppError> {
            self.calls.borrow_mut().push((method.to_string(), params));
            self.responses.pop_front().expect("sin respuesta en cola")
        }
    }

    const SECRET: &str = "sk-ficticio-12345";

    fn redactor() -> SecretRedactor {
        let mut env = BTreeMap::new();
        env.insert("API_TOKEN".to_string(), SECRET.to_string());
        SecretRedactor::from_servers(&[McpServerConfig {
            name: "s".into(),
            transport: McpTransportConfig::Stdio {
                command: "x".into(),
                args: vec![],
                env,
            },
            env_keys: vec![],
            configured: true,
        }])
    }

    fn client(responses: Vec<Result<Value, AppError>>) -> (McpClient, Calls) {
        let calls: Calls = Rc::new(RefCell::new(vec![]));
        let t = MockTransport {
            responses: responses.into(),
            calls: calls.clone(),
        };
        (McpClient::new(Box::new(t), redactor()), calls)
    }

    #[test]
    fn initialize_ping_list_and_call_succeed_with_right_params() {
        let (mut c, calls) = client(vec![
            Ok(json!({"protocolVersion":"2024-11-05"})),
            Ok(json!({})),
            Ok(json!({"tools":[{"name":"t1","description":"d"}]})),
            Ok(json!({"content":[{"type":"text","text":"{\"x\":1}"}]})),
        ]);
        assert_eq!(c.initialize().unwrap()["protocolVersion"], "2024-11-05");
        c.ping().unwrap();
        let tools = c.list_tools().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "t1");
        assert_eq!(c.call_tool("t1", json!({"a":2})).unwrap(), json!({"x":1}));

        let calls = calls.borrow();
        assert_eq!(calls[0].0, "initialize");
        assert_eq!(calls[0].1["protocolVersion"], "2024-11-05");
        assert_eq!(calls[0].1["capabilities"], json!({}));
        assert_eq!(calls[0].1["clientInfo"]["name"], "mondey-codefy");
        assert_eq!(calls[0].1["clientInfo"]["version"], "0.1.0");
        assert_eq!(calls[1].0, "ping");
        assert_eq!(calls[2], ("tools/list".to_string(), json!({})));
        assert_eq!(
            calls[3],
            (
                "tools/call".to_string(),
                json!({"name":"t1","arguments":{"a":2}})
            )
        );
    }

    #[test]
    fn jsonrpc_error_is_redacted() {
        let (mut c, _) = client(vec![Err(AppError::mcp_protocol(format!(
            "El servidor MCP devolvió un error (código -1): bad {SECRET}"
        )))]);
        let err = c.ping().unwrap_err();
        match err {
            AppError::McpProtocol(m) => {
                assert!(m.contains("<REDACTED>"));
                assert!(!m.contains(SECRET));
            }
            other => panic!("variante inesperada: {other:?}"),
        }
    }

    #[test]
    fn tool_is_error_is_redacted_protocol_error() {
        let (mut c, _) = client(vec![Ok(json!({
            "isError": true,
            "content": [{"type":"text","text": format!("fallo con {SECRET}")}]
        }))]);
        match c.call_tool("t", json!({})).unwrap_err() {
            AppError::McpProtocol(m) => {
                assert!(m.contains("<REDACTED>"));
                assert!(!m.contains(SECRET));
            }
            other => panic!("variante inesperada: {other:?}"),
        }
    }

    #[test]
    fn transport_error_is_redacted() {
        let (mut c, _) = client(vec![Err(AppError::mcp_connection(format!(
            "fallo conectando con {SECRET}"
        )))]);
        match c.initialize().unwrap_err() {
            AppError::McpConnection(m) => {
                assert!(m.contains("<REDACTED>"));
                assert!(!m.contains(SECRET));
            }
            other => panic!("variante inesperada: {other:?}"),
        }
        assert_eq!(c.redact(SECRET), "<REDACTED>");
    }
}
