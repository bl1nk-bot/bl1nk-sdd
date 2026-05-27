//! # MCP Server
//!
//! Model Context Protocol server with JSON-RPC handlers.

use anyhow::Result;
use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::{info, debug, error};

/// MCP server configuration
#[derive(Debug, Clone)]
pub struct McpServerConfig {
    pub port: u16,
    pub max_connections: usize,
}

/// MCP JSON-RPC request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRequest {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    pub method: String,
    pub params: Option<serde_json::Value>,
}

/// MCP JSON-RPC response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResponse {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    pub result: Option<serde_json::Value>,
    pub error: Option<McpError>,
}

/// MCP error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpError {
    pub code: i32,
    pub message: String,
}

/// MCP tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// MCP server state
#[derive(Clone)]
pub struct McpServerState {
    pub orchestrator: Arc<RwLock<crate::orchestrator::Orchestrator>>,
    pub tools: Arc<RwLock<Vec<McpTool>>>,
}

/// Main MCP server
pub struct McpServer {
    port: u16,
    orchestrator: Arc<RwLock<crate::orchestrator::Orchestrator>>,
    tools: Arc<RwLock<Vec<McpTool>>>,
}

impl McpServer {
    /// Create a new MCP server
    pub async fn new(
        port: u16,
        orchestrator: Arc<RwLock<crate::orchestrator::Orchestrator>>,
    ) -> Result<Self> {
        Ok(Self {
            port,
            orchestrator,
            tools: Arc::new(RwLock::new(Vec::new())),
        })
    }

    /// Register a tool
    pub async fn register_tool(&self, tool: McpTool) {
        let mut tools = self.tools.write().await;
        let name = tool.name.clone();
        tools.push(tool);
        info!("Registered MCP tool: {}", name);
    }

    /// Start the MCP server
    pub async fn start(&self) -> Result<()> {
        info!("Starting MCP server on port {}", self.port);

        let state = McpServerState {
            orchestrator: self.orchestrator.clone(),
            tools: self.tools.clone(),
        };

        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);

        let app = Router::new()
            .route("/health", get(health_handler))
            .route("/mcp/tools/list", post(list_tools_handler))
            .route("/mcp/tools/call", post(call_tool_handler))
            .route("/mcp/execute", post(execute_handler))
            .layer(cors)
            .layer(TraceLayer::new_for_http())
            .with_state(state);

        let addr = format!("127.0.0.1:{}", self.port);
        let listener = tokio::net::TcpListener::bind(&addr).await?;

        info!("MCP server listening on {}", addr);
        axum::serve(listener, app).await?;

        Ok(())
    }

    /// Stop the MCP server
    pub async fn stop(&self) {
        info!("Stopping MCP server...");
    }
}

/// Health check handler
async fn health_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

/// List tools handler
async fn list_tools_handler(
    State(state): State<McpServerState>,
) -> impl IntoResponse {
    let tools = state.tools.read().await;

    Json(McpResponse {
        jsonrpc: "2.0".to_string(),
        id: None,
        result: Some(serde_json::json!({
            "tools": tools.clone()
        })),
        error: None,
    })
}

/// Call tool handler
async fn call_tool_handler(
    State(state): State<McpServerState>,
    Json(request): Json<McpRequest>,
) -> impl IntoResponse {
    debug!("MCP call_tool: {}", request.method);

    let params = request.params.unwrap_or(serde_json::Value::Null);

    match request.method.as_str() {
        "tools/call" => {
            let tool_name = params.get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");

            let args = params.get("arguments")
                .cloned()
                .unwrap_or(serde_json::Value::Null);

            // Find and execute tool
            let tools = state.tools.read().await;
            let tool = tools.iter().find(|t| t.name == tool_name);

            match tool {
                Some(_) => {
                    // Execute via orchestrator
                    let mut orchestrator = state.orchestrator.write().await;
                    let result = orchestrator.execute(&format!("{}: {:?}", tool_name, args)).await;

                    Json(McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id: request.id,
                        result: Some(serde_json::json!({
                            "output": result.unwrap_or_default()
                        })),
                        error: None,
                    })
                }
                None => {
                    Json(McpResponse {
                        jsonrpc: "2.0".to_string(),
                        id: request.id,
                        result: None,
                        error: Some(McpError {
                            code: -32601,
                            message: format!("Tool not found: {}", tool_name),
                        }),
                    })
                }
            }
        }
        _ => {
            Json(McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(McpError {
                    code: -32601,
                    message: format!("Method not found: {}", request.method),
                }),
            })
        }
    }
}

/// Execute handler
async fn execute_handler(
    State(state): State<McpServerState>,
    Json(request): Json<McpRequest>,
) -> impl IntoResponse {
    info!("MCP execute: {:?}", request.id);

    let params = request.params.unwrap_or(serde_json::Value::Null);
    let prompt = params.get("prompt")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let mut orchestrator = state.orchestrator.write().await;
    let result = orchestrator.execute(prompt).await;

    match result {
        Ok(output) => {
            Json(McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: Some(serde_json::json!({
                    "output": output
                })),
                error: None,
            })
        }
        Err(e) => {
            error!("Execution error: {}", e);
            Json(McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: e.to_string(),
                }),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_request_serialization() {
        let request = McpRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::json!(1)),
            method: "tools/list".to_string(),
            params: None,
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("2.0"));
        assert!(json.contains("tools/list"));
    }

    #[test]
    fn test_mcp_response_serialization() {
        let response = McpResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::json!(1)),
            result: Some(serde_json::json!({"status": "ok"})),
            error: None,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("2.0"));
        assert!(json.contains("ok"));
    }
}