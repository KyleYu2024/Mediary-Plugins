use serde_json::{Value, json};

use crate::client::MediaryClient;
use crate::tools;

const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &["2024-11-05", "2025-03-26", "2025-06-18"];

pub struct McpServer {
    client: MediaryClient,
}

impl McpServer {
    pub fn new(client: MediaryClient) -> Self {
        Self { client }
    }

    pub async fn handle_raw_message(&self, raw: &str) -> Option<Value> {
        let message: Value = match serde_json::from_str(raw) {
            Ok(value) => value,
            Err(err) => {
                return Some(json_rpc_error(
                    Value::Null,
                    -32700,
                    format!("Parse error: {err}"),
                ));
            }
        };
        self.handle_message(message).await
    }

    pub async fn handle_message(&self, message: Value) -> Option<Value> {
        let Some(obj) = message.as_object() else {
            return Some(json_rpc_error(
                Value::Null,
                -32600,
                "Invalid Request: expected JSON object".to_string(),
            ));
        };

        let id = obj.get("id").cloned();
        let Some(method) = obj.get("method").and_then(Value::as_str) else {
            return id.map(|req_id| {
                json_rpc_error(req_id, -32600, "Invalid Request: missing method".to_string())
            });
        };

        // Notifications have no "id" and MUST NOT receive a JSON-RPC response.
        let Some(req_id) = id else {
            return None;
        };

        let params = obj.get("params").cloned().unwrap_or_else(|| json!({}));

        let response = match method {
            "initialize" => {
                let requested = params
                    .get("protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or(DEFAULT_PROTOCOL_VERSION);
                let negotiated = if SUPPORTED_PROTOCOL_VERSIONS.contains(&requested) {
                    requested
                } else {
                    DEFAULT_PROTOCOL_VERSION
                };
                json_rpc_result(
                    req_id,
                    json!({
                        "protocolVersion": negotiated,
                        "capabilities": {
                            "tools": {
                                "listChanged": false
                            }
                        },
                        "serverInfo": {
                            "name": crate::SERVER_NAME,
                            "version": crate::SERVER_VERSION
                        },
                        "instructions": "Manage a Mediary instance via its existing API: inspect subscriptions, trigger subscription search, write back episode schedules or confirmed total episodes, inspect patrol logs, and check active downloads / transfer history."
                    }),
                )
            }
            "ping" => json_rpc_result(req_id, json!({})),
            "tools/list" => json_rpc_result(
                req_id,
                json!({
                    "tools": tools::tool_definitions()
                }),
            ),
            "tools/call" => {
                let Some(tool_name) = params.get("name").and_then(Value::as_str) else {
                    return Some(json_rpc_error(
                        req_id,
                        -32602,
                        "Invalid params: missing tool name".to_string(),
                    ));
                };
                let arguments = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let outcome = tools::call_tool(&self.client, tool_name, &arguments).await;
                let text = serde_json::to_string_pretty(&outcome.payload)
                    .unwrap_or_else(|_| outcome.payload.to_string());
                json_rpc_result(
                    req_id,
                    json!({
                        "content": [
                            {
                                "type": "text",
                                "text": text
                            }
                        ],
                        "isError": outcome.is_error
                    }),
                )
            }
            other => json_rpc_error(req_id, -32601, format!("Method not found: {other}")),
        };

        Some(response)
    }
}

fn json_rpc_result(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })
}

fn json_rpc_error(id: Value, code: i64, message: String) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::MediaryConfig;

    fn test_server() -> McpServer {
        let cfg = MediaryConfig::from_parts("http://127.0.0.1:9", Some("test-token"), Some("5"))
            .expect("config");
        McpServer::new(MediaryClient::new(cfg).expect("client"))
    }

    #[tokio::test]
    async fn initialize_and_tools_list_follow_mcp_contract() {
        let server = test_server();
        let init_resp = server
            .handle_message(json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": { "name": "test", "version": "1.0" }
                }
            }))
            .await
            .expect("initialize response");
        assert_eq!(init_resp["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init_resp["result"]["serverInfo"]["name"], "mediary-mcp");

        // Notification must produce no response.
        let notif_resp = server
            .handle_message(json!({
                "jsonrpc": "2.0",
                "method": "notifications/initialized"
            }))
            .await;
        assert!(notif_resp.is_none());

        let list_resp = server
            .handle_message(json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/list"
            }))
            .await
            .expect("tools/list response");
        let tools = list_resp["result"]["tools"]
            .as_array()
            .expect("tools array");
        assert_eq!(tools.len(), 14);
        assert!(tools.iter().any(|t| t["name"] == "mediary_list_subscriptions"));
        assert!(tools.iter().any(|t| t["name"] == "mediary_writeback_schedule"));
        assert!(tools.iter().any(|t| t["name"] == "mediary_writeback_total_episodes"));
        assert!(tools.iter().any(|t| t["name"] == "mediary_get_logs"));
        assert!(tools.iter().any(|t| t["name"] == "mediary_list_downloads"));
    }

    #[tokio::test]
    async fn parse_error_and_unknown_method_return_json_rpc_errors() {
        let server = test_server();
        let parse_err = server
            .handle_raw_message("{bad json")
            .await
            .expect("parse error");
        assert_eq!(parse_err["error"]["code"], -32700);

        let method_err = server
            .handle_message(json!({
                "jsonrpc": "2.0",
                "id": "abc",
                "method": "resources/list"
            }))
            .await
            .expect("method error");
        assert_eq!(method_err["id"], "abc");
        assert_eq!(method_err["error"]["code"], -32601);
    }
}
