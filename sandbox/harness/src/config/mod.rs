//! # Configuration
//!
//! Application configuration management.

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Application configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppConfig {
    /// Database configuration
    pub database_url: String,
    /// MCP server configuration
    pub mcp_server: Option<McpServerConfig>,
    /// Worker configuration
    pub workers: WorkerConfig,
    /// Sandbox configuration
    pub sandbox: SandboxConfig,
    /// Memory configuration
    pub memory: MemoryConfig,
}

impl AppConfig {
    /// Load configuration from a YAML file
    pub async fn load(path: &str) -> Result<Self> {
        let content = tokio::fs::read_to_string(path).await?;
        let config: AppConfig = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    /// Save configuration to a YAML file
    pub async fn save(&self, path: &str) -> Result<()> {
        let content = serde_yaml::to_string(self)?;
        tokio::fs::write(path, content).await?;
        Ok(())
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            database_url: "postgres://localhost:4000/sandbox".to_string(),
            mcp_server: Some(McpServerConfig {
                port: 8080,
                max_connections: 100,
            }),
            workers: WorkerConfig::default(),
            sandbox: SandboxConfig::default(),
            memory: MemoryConfig::default(),
        }
    }
}

/// MCP server configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct McpServerConfig {
    pub port: u16,
    pub max_connections: usize,
}

/// Worker configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkerConfig {
    pub curator_url: String,
    pub dream_url: String,
    pub writer_url: String,
    pub editor_url: String,
    pub code_agent_url: String,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            curator_url: "http://localhost:8001".to_string(),
            dream_url: "http://localhost:8002".to_string(),
            writer_url: "http://localhost:8003".to_string(),
            editor_url: "http://localhost:8004".to_string(),
            code_agent_url: "http://localhost:8005".to_string(),
        }
    }
}

/// Sandbox configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SandboxConfig {
    pub max_cpu_time_secs: u64,
    pub max_memory_mb: u64,
    pub max_file_descriptors: u64,
    pub network_isolation: bool,
    pub allowed_domains: Vec<String>,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            max_cpu_time_secs: 60,
            max_memory_mb: 512,
            max_file_descriptors: 256,
            network_isolation: true,
            allowed_domains: vec![
                "api.exa.ai".to_string(),
                "localhost".to_string(),
            ],
        }
    }
}

/// Memory configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MemoryConfig {
    pub local_db_path: String,
    pub context_cache_size: usize,
    pub max_token_budget: usize,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            local_db_path: ".sandbox/memory.db".to_string(),
            context_cache_size: 1000,
            max_token_budget: 100000,
        }
    }
}