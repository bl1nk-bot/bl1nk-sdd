//! # Code Agent
//!
//! Rust code generation agent with Kilo Gateway integration
//! and sandbox execution wrapper.

pub mod client;
pub mod executor;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::process::Command;
use tracing::{info, debug, error};

/// Code generation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeRequest {
    pub task: String,
    pub language: String,
    pub context: Option<String>,
}

/// Code generation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeResult {
    pub code: String,
    pub language: String,
    pub execution_time_ms: u64,
    pub success: bool,
}

/// Code agent main entry
pub async fn run(request: CodeRequest) -> Result<CodeResult> {
    info!("Code Agent processing request: {}", request.task);

    // Generate code using Kilo Gateway
    let client = client::KiloClient::new();
    let generated_code = client.generate_code(&request.task, &request.language, request.context.as_deref()).await?;

    // Execute in sandbox if Rust
    if request.language == "rust" {
        let output = executor::execute_rust(&generated_code).await?;
        return Ok(output);
    }

    Ok(CodeResult {
        code: generated_code,
        language: request.language,
        execution_time_ms: 0,
        success: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_request_serialization() {
        let request = CodeRequest {
            task: "Create a simple HTTP server".to_string(),
            language: "rust".to_string(),
            context: None,
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("rust"));
    }

    #[test]
    fn test_code_result_serialization() {
        let result = CodeResult {
            code: "fn main() {}".to_string(),
            language: "rust".to_string(),
            execution_time_ms: 100,
            success: true,
        };

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("fn main()"));
    }
}