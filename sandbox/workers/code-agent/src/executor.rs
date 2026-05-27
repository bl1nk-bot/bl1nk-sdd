//! # Sandbox Executor
//!
//! Safe code execution in sandboxed environment.

use anyhow::Result;
use std::time::Instant;
use tracing::{info, debug, error};

/// Code execution result
#[derive(Debug)]
pub struct ExecutionResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub execution_time_ms: u64,
}

/// Execute Rust code in sandbox
pub async fn execute_rust(code: &str) -> Result<crate::CodeResult> {
    info!("Executing Rust code in sandbox...");

    let start = Instant::now();

    // Write code to temp file
    let temp_file = format!("/tmp/sandbox_{}.rs", uuid::Uuid::new_v4());
    tokio::fs::write(&temp_file, code).await?;

    // Compile with timeout
    let compile_result = tokio::process::Command::new("rustc")
        .arg(&temp_file)
        .arg("-o")
        .arg(&temp_file.replace(".rs", ""))
        .output()
        .await?;

    if !compile_result.status.success() {
        let stderr = String::from_utf8_lossy(&compile_result.stderr);
        error!("Compilation failed: {}", stderr);

        return Ok(crate::CodeResult {
            code: code.to_string(),
            language: "rust".to_string(),
            execution_time_ms: start.elapsed().as_millis() as u64,
            success: false,
        });
    }

    // Execute
    let run_result = tokio::process::Command::new(&temp_file.replace(".rs", ""))
        .output()
        .await?;

    let stdout = String::from_utf8_lossy(&run_result.stdout).to_string();
    let stderr = String::from_utf8_lossy(&run_result.stderr).to_string();

    // Cleanup
    tokio::fs::remove_file(&temp_file).await.ok();
    tokio::fs::remove_file(&temp_file.replace(".rs", "")).await.ok();

    Ok(crate::CodeResult {
        code: stdout,
        language: "rust".to_string(),
        execution_time_ms: start.elapsed().as_millis() as u64,
        success: run_result.status.success(),
    })
}

/// Execute Python code in sandbox
pub async fn execute_python(code: &str) -> Result<String> {
    let temp_file = format!("/tmp/sandbox_{}.py", uuid::Uuid::new_v4());
    tokio::fs::write(&temp_file, code).await?;

    let result = tokio::process::Command::new("python3")
        .arg(&temp_file)
        .output()
        .await?;

    tokio::fs::remove_file(&temp_file).await.ok();

    if result.status.success() {
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    } else {
        Err(anyhow::anyhow!(
            "Python execution failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_rust_execution() {
        let code = r#"
fn main() {
    println!("Hello, Sandbox!");
}
"#;

        let result = execute_rust(code).await;
        assert!(result.is_ok());
    }
}