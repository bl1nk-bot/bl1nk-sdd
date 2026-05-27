//! # Harness Core
//!
//! Core implementation of the Agent Harness.

use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error};

use crate::config::AppConfig;
use crate::orchestrator::Orchestrator;
use crate::scheduler::Scheduler;
use crate::memory::GlobalMemory;
use crate::mcp::McpServer;

/// Main Harness structure
pub struct Harness {
    /// Application configuration
    config: AppConfig,
    /// Global memory store
    global_memory: Arc<RwLock<GlobalMemory>>,
    /// Task orchestrator
    orchestrator: Arc<RwLock<Orchestrator>>,
    /// Task scheduler
    scheduler: Arc<RwLock<Scheduler>>,
    /// MCP server
    mcp_server: Option<Arc<RwLock<McpServer>>>,
    /// Running state
    is_running: bool,
}

impl Harness {
    /// Create a new Harness instance
    pub async fn new(config: AppConfig) -> Result<Self> {
        info!("Creating Agent Harness...");

        // Initialize global memory
        let global_memory = Arc::new(RwLock::new(
            GlobalMemory::new(&config.database_url).await?
        ));

        // Initialize orchestrator
        let orchestrator = Arc::new(RwLock::new(
            Orchestrator::new(global_memory.clone())
        ));

        // Initialize scheduler
        let scheduler = Arc::new(RwLock::new(
            Scheduler::new(orchestrator.clone())
        ));

        Ok(Self {
            config,
            global_memory,
            orchestrator,
            scheduler,
            mcp_server: None,
            is_running: false,
        })
    }

    /// Start the harness runtime
    pub async fn start(&mut self) -> Result<()> {
        if self.is_running {
            error!("Harness is already running");
            return Ok(());
        }

        info!("Starting Agent Harness...");

        // Start scheduler
        {
            let mut scheduler = self.scheduler.write().await;
            scheduler.start();
        }

        // Start MCP server if configured
        if let Some(mcp_config) = &self.config.mcp_server {
            let mcp_server = Arc::new(RwLock::new(
                McpServer::new(mcp_config.port, self.orchestrator.clone())
                    .await?
            ));

            let mcp_clone = mcp_server.clone();
            tokio::spawn(async move {
                if let Err(e) = mcp_clone.read().await.start().await {
                    error!("MCP server failed to start: {}", e);
                }
            });
            self.mcp_server = Some(mcp_server);
        }

        self.is_running = true;
        info!("Agent Harness started successfully");

        Ok(())
    }

    /// Stop the harness runtime
    pub async fn stop(&mut self) -> Result<()> {
        if !self.is_running {
            return Ok(());
        }

        info!("Stopping Agent Harness...");

        // Stop MCP server
        if let Some(mcp_server) = &self.mcp_server {
            mcp_server.read().await.stop();
        }

        // Stop scheduler
        {
            let mut scheduler = self.scheduler.write().await;
            scheduler.stop();
        }

        self.is_running = false;
        info!("Agent Harness stopped");

        Ok(())
    }

    /// Execute a task through the orchestrator
    pub async fn execute_task(&self, prompt: &str) -> Result<String> {
        let mut orchestrator = self.orchestrator.write().await;
        orchestrator.execute(prompt).await
    }

    /// Get current status
    pub async fn status(&self) -> HarnessStatus {
        HarnessStatus {
            is_running: self.is_running,
            task_count: self.global_memory.read().await.get_task_count().await,
            worker_count: self.orchestrator.read().await.get_worker_count(),
            scheduled_task_count: self.scheduler.read().await.get_task_count(),
        }
    }
}

/// Harness runtime status
#[derive(Debug, Clone, serde::Serialize)]
pub struct HarnessStatus {
    pub is_running: bool,
    pub task_count: u64,
    pub worker_count: usize,
    pub scheduled_task_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_harness_creation() {
        let config = AppConfig::default();
        let harness = Harness::new(config).await;
        assert!(harness.is_ok());
    }
}