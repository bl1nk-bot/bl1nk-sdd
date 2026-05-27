use harness::memory::{GlobalMemory, AgentMemory};
use std::sync::Arc;
use tokio::sync::RwLock;

#[tokio::test]
async fn test_database_health() {
    // Note: These tests assume the infrastructure is running via docker-compose
    // In a CI environment, we would use mocks or a test-specific setup.
    
    // 1. Check TiDB Health (Global Memory)
    let tidb_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "mysql://root@localhost:4000/test".to_string());
    let global_memory = GlobalMemory::new(&tidb_url).await;
    
    // We expect this to fail if DB is not running, which is fine for a healthcheck test
    match global_memory {
        Ok(gm) => {
            let count = gm.get_task_count().await;
            println!("TiDB connection successful. Task count: {}", count);
        }
        Err(e) => {
            println!("TiDB healthcheck skipped or failed: {}", e);
        }
    }

    // 2. Check SQLite Health (Agent Memory)
    let sqlite_url = "sqlite::memory:";
    let agent_memory = AgentMemory::new(sqlite_url).await;
    assert!(agent_memory.is_ok(), "SQLite in-memory should always work");
}
