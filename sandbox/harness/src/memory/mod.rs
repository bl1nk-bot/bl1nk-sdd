//! # Memory System
//!
//! Multi-tier memory management for agents:
//! - GlobalMemory: TiDB-backed shared memory
//! - AgentMemory: Local SQLite + FTS5
//! - TopicMemory: Topic-separated contexts

use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::{mysql::MySqlPool, sqlite::SqlitePool};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Memory entry types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub entry_type: MemoryEntryType,
    pub topic: Option<String>,
    pub content: String,
    pub metadata: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MemoryEntryType {
    Task,
    Agent,
    Schedule,
    StoryBible,
    ResearchNote,
    CodeReview,
    Session,
    Context,
}

/// Global memory backed by TiDB
pub struct GlobalMemory {
    pool: MySqlPool,
}

impl GlobalMemory {
    /// Create a new global memory instance and run migrations
    pub async fn new(db_url: &str) -> Result<Self> {
        let pool = MySqlPool::connect(db_url).await?;
        
        // Run migrations
        sqlx::migrate!("migrations/tidb")
            .run(&pool)
            .await?;

        Ok(Self { pool })
    }

    /// Get task count
    pub async fn get_task_count(&self) -> u64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM tasks")
            .fetch_one(&self.pool)
            .await
            .unwrap_or(0) as u64
    }

    /// Store a task
    pub async fn store_task(&self, task: &MemoryEntry) -> Result<()> {
        sqlx::query(
            "INSERT INTO tasks (id, prompt, metadata) VALUES (?, ?, ?)"
        )
        .bind(&task.id)
        .bind(&task.content)
        .bind(&task.metadata)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

/// Agent memory backed by local SQLite
pub struct AgentMemory {
    pool: SqlitePool,
}

impl AgentMemory {
    /// Create a new agent memory instance and run migrations
    pub async fn new(db_url: &str) -> Result<Self> {
        let pool = SqlitePool::connect(db_url).await?;

        // Run migrations
        sqlx::migrate!("migrations/sqlite")
            .run(&pool)
            .await?;

        Ok(Self { pool })
    }

    /// Store session data
    pub async fn store_session(&self, session: &MemoryEntry) -> Result<()> {
        sqlx::query(
            "INSERT INTO agent_sessions (id, agent_type, started_at, context) VALUES (?, ?, ?, ?)"
        )
        .bind(&session.id)
        .bind("TODO") // Map from session metadata
        .bind(session.created_at)
        .bind(&session.metadata)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

/// Topic-separated memory
pub struct TopicMemory {
    global: Arc<RwLock<GlobalMemory>>,
    local: Arc<RwLock<AgentMemory>>,
}

impl TopicMemory {
    /// Create a new topic memory instance
    pub async fn new(
        global: Arc<RwLock<GlobalMemory>>,
        local: Arc<RwLock<AgentMemory>>,
    ) -> Self {
        Self { global, local }
    }

    /// Get context with progressive disclosure
    pub async fn get_context(&self, topic: &str, depth: usize) -> Result<Vec<MemoryEntry>> {
        // TODO: Implement progressive disclosure
        Ok(vec![])
    }

    /// Compress context to fit token budget
    pub async fn compress_context(&self, entries: Vec<MemoryEntry>, max_tokens: usize) -> Result<Vec<MemoryEntry>> {
        // TODO: Implement compression
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_global_memory() {
        let memory = GlobalMemory::new("postgres://localhost:4000/sandbox").await;
        assert!(memory.is_ok());
    }

    #[tokio::test]
    async fn test_agent_memory() {
        let memory = AgentMemory::new(".sandbox/memory.db").await;
        assert!(memory.is_ok());
    }
}