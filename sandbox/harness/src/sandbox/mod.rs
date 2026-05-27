//! # Sandbox Manager
//!
//! Process isolation and resource management for worker execution.

use anyhow::Result;
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use tokio::process::Command;
use tokio::sync::RwLock;
use tracing::{info, debug, warn, error};

/// Sandbox configuration
#[derive(Debug, Clone)]
pub struct SandboxConfig {
    pub max_cpu_time_secs: u64,
    pub max_memory_mb: u64,
    pub max_file_descriptors: u64,
    pub temp_dir: String,
    pub network_isolation: bool,
    pub allowed_domains: Vec<String>,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            max_cpu_time_secs: 60,
            max_memory_mb: 512,
            max_file_descriptors: 256,
            temp_dir: ".sandbox/tmp".to_string(),
            network_isolation: true,
            allowed_domains: vec![],
        }
    }
}

/// Sandbox instance
#[derive(Clone)]
pub struct Sandbox {
    pub id: String,
    pub worker_id: String,
    pub temp_path: String,
    pub is_active: bool,
}

impl Sandbox {
    /// Create a new sandbox
    pub fn new(id: String, worker_id: String, temp_path: String) -> Self {
        Self {
            id,
            worker_id,
            temp_path,
            is_active: true,
        }
    }
}

/// Sandbox manager
pub struct SandboxManager {
    /// Sandbox configuration
    config: SandboxConfig,
    /// Active sandboxes
    sandboxes: Arc<RwLock<HashMap<String, Sandbox>>>,
}

impl SandboxManager {
    /// Create a new sandbox manager
    pub fn new(config: SandboxConfig) -> Self {
        Self {
            config,
            sandboxes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new sandbox for a worker
    pub async fn create_sandbox(&self, worker_id: &str) -> Result<String> {
        let sandbox_id = uuid::Uuid::new_v4().to_string();
        let temp_path = format!("{}/{}", self.config.temp_dir, sandbox_id);

        // Create temp directory
        tokio::fs::create_dir_all(&temp_path).await?;

        // Apply resource limits (cgroups or rlimit)
        self.apply_resource_limits().await?;

        let sandbox = Sandbox::new(
            sandbox_id.clone(),
            worker_id.to_string(),
            temp_path.clone(),
        );

        // Store sandbox
        let mut sandboxes = self.sandboxes.write().await;
        sandboxes.insert(sandbox_id.clone(), sandbox);

        info!("Created sandbox {} for worker {}", sandbox_id, worker_id);
        Ok(sandbox_id)
    }

    /// Execute code in a sandbox
    pub async fn execute_in_sandbox(
        &self,
        sandbox_id: &str,
        command: &str,
        args: &[String],
    ) -> Result<String> {
        let sandbox = {
            let sandboxes = self.sandboxes.read().await;
            sandboxes.get(sandbox_id).cloned()
        };

        let sandbox = sandbox.ok_or_else(|| anyhow::anyhow!("Sandbox not found: {}", sandbox_id))?;

        if !sandbox.is_active {
            return Err(anyhow::anyhow!("Sandbox is not active: {}", sandbox_id));
        }

        debug!("Executing in sandbox {}: {} {:?}", sandbox_id, command, args);

        // Set up process
        let mut cmd = Command::new(command);
        cmd.args(args)
            .current_dir(&sandbox.temp_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        // Set up environment
        cmd.env("SANDBOX_ID", sandbox_id);
        cmd.env("SANDBOX_TEMP", &sandbox.temp_path);

        // Execute with timeout
        let output = tokio::time::timeout(
            std::time::Duration::from_secs(self.config.max_cpu_time_secs),
            cmd.output(),
        )
        .await
        .map_err(|_| anyhow::anyhow!("Execution timeout"))??;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        if !output.status.success() {
            error!("Sandbox execution failed: {}", stderr);
            return Err(anyhow::anyhow!("Execution failed: {}", stderr));
        }

        Ok(stdout)
    }

    /// Destroy a sandbox
    pub async fn destroy_sandbox(&self, sandbox_id: &str) -> Result<()> {
        let sandbox = {
            let mut sandboxes = self.sandboxes.write().await;
            sandboxes.remove(sandbox_id)
        };

        if let Some(sandbox) = sandbox {
            // Clean up temp directory
            if tokio::fs::try_exists(&sandbox.temp_path).await.unwrap_or(false) {
                tokio::fs::remove_dir_all(&sandbox.temp_path).await.ok();
            }

            info!("Destroyed sandbox {}", sandbox_id);
        }

        Ok(())
    }

    /// Apply resource limits (using rlimit)
    async fn apply_resource_limits(&self) -> Result<()> {
        // Set memory limit
        #[cfg(unix)]
        {
            use std::process;

            // Set max memory (soft limit)
            let rlimit = libc::rlimit {
                rlim_cur: self.config.max_memory_mb as u64 * 1024 * 1024,
                rlim_max: self.config.max_memory_mb as u64 * 1024 * 1024,
            };

            unsafe {
                libc::setrlimit(libc::RLIMIT_AS, &rlimit);
            }

            // Set max file descriptors
            let fd_rlimit = libc::rlimit {
                rlim_cur: self.config.max_file_descriptors,
                rlim_max: self.config.max_file_descriptors,
            };

            unsafe {
                libc::setrlimit(libc::RLIMIT_NOFILE, &fd_rlimit);
            }
        }

        Ok(())
    }

    /// Get sandbox status
    pub async fn get_status(&self) -> SandboxStatus {
        let sandboxes = self.sandboxes.read().await;

        SandboxStatus {
            active_count: sandboxes.values().filter(|s| s.is_active).count(),
            total_count: sandboxes.len(),
        }
    }
}

/// Sandbox status
#[derive(Debug, Clone, serde::Serialize)]
pub struct SandboxStatus {
    pub active_count: usize,
    pub total_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_sandbox_manager() {
        let config = SandboxConfig::default();
        let manager = SandboxManager::new(config);

        let sandbox_id = manager.create_sandbox("test-worker").await;
        assert!(sandbox_id.is_ok());

        let status = manager.get_status().await;
        assert_eq!(status.total_count, 1);
    }

    #[tokio::test]
    async fn test_sandbox_creation() {
        let config = SandboxConfig::default();
        let manager = SandboxManager::new(config);

        let sandbox_id = manager.create_sandbox("curator").await.unwrap();
        assert!(!sandbox_id.is_empty());

        manager.destroy_sandbox(&sandbox_id).await.unwrap();

        let status = manager.get_status().await;
        assert_eq!(status.total_count, 0);
    }
}