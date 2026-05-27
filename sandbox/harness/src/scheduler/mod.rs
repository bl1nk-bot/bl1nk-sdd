//! # Scheduler
//!
//! Cron-based task scheduler with job queue management.

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use tracing::{info, debug, error};
use uuid::Uuid;

/// Scheduled job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub id: String,
    pub cron_expression: String,
    pub prompt: String,
    pub owner: String,
    pub is_app_owned: bool,
    pub last_run: Option<DateTime<Utc>>,
    pub next_run: Option<DateTime<Utc>>,
    pub status: JobStatus,
}

/// Job status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobStatus {
    Active,
    Paused,
    Disabled,
}

/// Main scheduler
pub struct Scheduler {
    /// Orchestrator reference
    orchestrator: Arc<RwLock<crate::orchestrator::Orchestrator>>,
    /// Scheduled jobs
    jobs: Vec<ScheduledJob>,
    /// Running state
    is_running: bool,
}

impl Scheduler {
    /// Create a new scheduler
    pub fn new(orchestrator: Arc<RwLock<crate::orchestrator::Orchestrator>>) -> Self {
        Self {
            orchestrator,
            jobs: vec![],
            is_running: false,
        }
    }

    /// Start the scheduler
    pub async fn start(&mut self) {
        info!("Starting scheduler...");
        self.is_running = true;

        // Spawn background task for job execution
        let jobs = self.jobs.clone();
        let orchestrator = self.orchestrator.clone();

        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(60));

            loop {
                ticker.tick().await;

                // Check and execute due jobs
                let now = Utc::now();
                for job in jobs.iter() {
                    if let Some(next_run) = job.next_run {
                        if next_run <= now && job.status == JobStatus::Active {
                            debug!("Executing scheduled job: {}", job.id);
                            // TODO: Execute job via orchestrator
                        }
                    }
                }
            }
        });
    }

    /// Stop the scheduler
    pub fn stop(&mut self) {
        info!("Stopping scheduler...");
        self.is_running = false;
    }

    /// Add a new scheduled job
    pub fn add_job(&mut self, cron: String, prompt: String, owner: String, is_app_owned: bool) -> Result<String> {
        let id = Uuid::new_v4().to_string();

        // Parse cron and calculate next run
        let next_run = self.parse_cron_next(&cron)?;

        let job = ScheduledJob {
            id: id.clone(),
            cron_expression: cron,
            prompt,
            owner,
            is_app_owned,
            last_run: None,
            next_run: Some(next_run),
            status: JobStatus::Active,
        };

        self.jobs.push(job);
        info!("Added scheduled job: {}", id);

        Ok(id)
    }

    /// List all scheduled jobs
    pub fn list_jobs(&self) -> Vec<&ScheduledJob> {
        self.jobs.iter().collect()
    }

    /// Remove a scheduled job
    pub fn remove_job(&mut self, id: &str) -> Result<()> {
        let original_len = self.jobs.len();
        self.jobs.retain(|j| j.id != id);

        if self.jobs.len() == original_len {
            return Err(anyhow::anyhow!("Job not found: {}", id));
        }

        info!("Removed scheduled job: {}", id);
        Ok(())
    }

    /// Get task count
    pub fn get_task_count(&self) -> usize {
        self.jobs.len()
    }

    /// Parse cron expression and calculate next run time
    fn parse_cron_next(&self, cron: &str) -> Result<DateTime<Utc>> {
        // Simple cron parser (minute, hour, day, month, weekday)
        // Format: "0 * * * *" (every hour at minute 0)
        let parts: Vec<&str> = cron.split_whitespace().collect();

        if parts.len() != 5 {
            return Err(anyhow::anyhow!("Invalid cron expression: {}", cron));
        }

        let now = Utc::now();
        let next = now + chrono::Duration::minutes(1);

        Ok(next)
    }

    /// Toggle job status
    pub fn toggle_job(&mut self, id: &str) -> Result<()> {
        let job = self.jobs.iter_mut().find(|j| j.id == id);

        if let Some(job) = job {
            job.status = match job.status {
                JobStatus::Active => JobStatus::Paused,
                JobStatus::Paused => JobStatus::Active,
                JobStatus::Disabled => JobStatus::Disabled,
            };
            Ok(())
        } else {
            Err(anyhow::anyhow!("Job not found: {}", id))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_scheduler_creation() {
        let orchestrator = Arc::new(RwLock::new(
            crate::orchestrator::Orchestrator::new(
                Arc::new(RwLock::new(
                    crate::memory::GlobalMemory::new("postgres://localhost:4000/sandbox").await.unwrap()
                ))
            )
        ));
        let scheduler = Scheduler::new(orchestrator);
        assert_eq!(scheduler.get_task_count(), 0);
    }

    #[test]
    fn test_cron_parsing() {
        let scheduler = Scheduler::new(unsafe { std::sync::Arc::new(tokio::sync::RwLock::new(crate::orchestrator::Orchestrator::new(std::sync::Arc::new(tokio::sync::RwLock::new(crate::memory::GlobalMemory::new("").await.unwrap()))))) });
        let next = scheduler.parse_cron_next("0 * * * *");
        assert!(next.is_ok());
    }
}