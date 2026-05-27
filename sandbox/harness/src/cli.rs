//! # CLI Module
//!
//! Implementation logic for CLI commands.

use anyhow::Result;
use tracing::info;
use crate::config::AppConfig;
use crate::memory::{GlobalMemory, AgentMemory};

/// Handle the `init` command
pub async fn handle_init(name: Option<String>) -> Result<()> {
    let project_name = name.unwrap_or_else(|| "default".to_string());
    info!("Initializing sandbox project: {}", project_name);

    // 1. Create default config
    let mut config = AppConfig::default();
    // Adjust default database URL to match TiDB docker setup
    config.database_url = "mysql://root@localhost:4000/sandbox".to_string();
    
    let config_path = "sandbox.yaml";
    config.save(config_path).await?;
    info!("Created default configuration: {}", config_path);

    // 2. Initialize Databases (Run Migrations)
    info!("Running database migrations...");
    
    // Global Memory (TiDB)
    match GlobalMemory::new(&config.database_url).await {
        Ok(_) => info!("Global memory initialized successfully."),
        Err(e) => info!("Warning: Could not initialize global memory (TiDB might not be running): {}", e),
    }

    // Agent Memory (SQLite)
    let sqlite_url = format!("sqlite:{}", config.memory.local_db_path);
    // Ensure parent directory exists
    if let Some(parent) = std::path::Path::new(&config.memory.local_db_path).parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    
    AgentMemory::new(&sqlite_url).await?;
    info!("Local agent memory initialized successfully.");

    info!("🎉 Initialization complete for project: {}", project_name);
    Ok(())
}
