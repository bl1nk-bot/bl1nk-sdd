//! # Orchestrator
//!
//! Task orchestration with state machine, task decomposition,
//! worker routing, and result aggregation.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use tracing::{info, debug};

use crate::memory::GlobalMemory;

/// Orchestrator states
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrchestratorState {
    Idle,
    Planning,
    Executing,
    Aggregating,
    Done,
    Error,
}

impl std::fmt::Display for OrchestratorState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrchestratorState::Idle => write!(f, "Idle"),
            OrchestratorState::Planning => write!(f, "Planning"),
            OrchestratorState::Executing => write!(f, "Executing"),
            OrchestratorState::Aggregating => write!(f, "Aggregating"),
            OrchestratorState::Done => write!(f, "Done"),
            OrchestratorState::Error => write!(f, "Error"),
        }
    }
}

/// Task representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub prompt: String,
    pub state: OrchestratorState,
    pub subtasks: Vec<SubTask>,
    pub results: Vec<TaskResult>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Task {
    /// Create a new task
    pub fn new(prompt: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            prompt,
            state: OrchestratorState::Idle,
            subtasks: vec![],
            results: vec![],
            created_at: chrono::Utc::now(),
        }
    }
}

/// Subtask representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubTask {
    pub id: String,
    pub task_id: String,
    pub worker_type: WorkerType,
    pub description: String,
    pub status: SubTaskStatus,
    pub result: Option<String>,
}

impl SubTask {
    /// Create a new subtask
    pub fn new(task_id: String, worker_type: WorkerType, description: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            task_id,
            worker_type,
            description,
            status: SubTaskStatus::Pending,
            result: None,
        }
    }
}

/// Subtask status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubTaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

/// Worker types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkerType {
    Curator,
    Dream,
    Writer,
    Editor,
    CodeAgent,
}

/// Task result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    pub subtask_id: String,
    pub content: String,
    pub worker_type: WorkerType,
    pub success: bool,
}

/// Main orchestrator
pub struct Orchestrator {
    /// Global memory reference
    global_memory: Arc<RwLock<GlobalMemory>>,
    /// Current state
    state: OrchestratorState,
    /// Active tasks
    tasks: Vec<Task>,
}

impl Orchestrator {
    /// Create a new orchestrator
    pub fn new(global_memory: Arc<RwLock<GlobalMemory>>) -> Self {
        Self {
            global_memory,
            state: OrchestratorState::Idle,
            tasks: vec![],
        }
    }

    /// Execute a task prompt
    pub async fn execute(&mut self, prompt: &str) -> Result<String> {
        info!("Orchestrating task: {}", prompt);

        // Create new task
        let mut task = Task::new(prompt.to_string());
        task.state = OrchestratorState::Planning;

        // Decompose task into subtasks
        self.decompose_task(&mut task).await?;

        // Execute subtasks
        task.state = OrchestratorState::Executing;
        self.execute_subtasks(&mut task).await?;

        // Aggregate results
        task.state = OrchestratorState::Aggregating;
        let result = self.aggregate_results(&task).await?;

        task.state = OrchestratorState::Done;
        self.tasks.push(task);

        Ok(result)
    }

    /// Decompose a task into subtasks
    async fn decompose_task(&self, task: &mut Task) -> Result<()> {
        debug!("Decomposing task into subtasks...");

        // Rule-based decomposition + LLM (Ollama) for complex tasks
        // TODO: Implement with Ollama

        // Simple rule-based decomposition for now
        let prompt_lower = task.prompt.to_lowercase();

        if prompt_lower.contains("research") || prompt_lower.contains("search") || prompt_lower.contains("ค้นคว้า") {
            task.subtasks.push(SubTask::new(
                task.id.clone(),
                WorkerType::Curator,
                "Research and web search".to_string(),
            ));
        }

        if prompt_lower.contains("idea") || prompt_lower.contains("creative") || prompt_lower.contains(" brainstorm") || prompt_lower.contains("ไอเดีย") {
            task.subtasks.push(SubTask::new(
                task.id.clone(),
                WorkerType::Dream,
                "Generate creative ideas".to_string(),
            ));
        }

        if prompt_lower.contains("write") || prompt_lower.contains("novel") || prompt_lower.contains("chapter") || prompt_lower.contains("เขียน") {
            task.subtasks.push(SubTask::new(
                task.id.clone(),
                WorkerType::Writer,
                "Write content".to_string(),
            ));
        }

        if prompt_lower.contains("edit") || prompt_lower.contains("review") || prompt_lower.contains("check") || prompt_lower.contains("แก้ไข") {
            task.subtasks.push(SubTask::new(
                task.id.clone(),
                WorkerType::Editor,
                "Edit and review content".to_string(),
            ));
        }

        if prompt_lower.contains("code") || prompt_lower.contains("programming") || prompt_lower.contains("develop") || prompt_lower.contains("เขียนโค้ด") {
            task.subtasks.push(SubTask::new(
                task.id.clone(),
                WorkerType::CodeAgent,
                "Generate and execute code".to_string(),
            ));
        }

        debug!("Created {} subtasks", task.subtasks.len());
        Ok(())
    }

    /// Execute subtasks through workers
    async fn execute_subtasks(&self, task: &mut Task) -> Result<()> {
        debug!("Executing {} subtasks...", task.subtasks.len());

        for subtask in &mut task.subtasks {
            subtask.status = SubTaskStatus::Running;

            // Route to appropriate worker
            let result = self.route_to_worker(subtask).await;

            match result {
                Ok(content) => {
                    subtask.status = SubTaskStatus::Completed;
                    subtask.result = Some(content.clone());
                    task.results.push(TaskResult {
                        subtask_id: subtask.id.clone(),
                        content,
                        worker_type: subtask.worker_type,
                        success: true,
                    });
                }
                Err(e) => {
                    subtask.status = SubTaskStatus::Failed;
                    task.results.push(TaskResult {
                        subtask_id: subtask.id.clone(),
                        content: e.to_string(),
                        worker_type: subtask.worker_type,
                        success: false,
                    });
                }
            }
        }

        Ok(())
    }

    /// Route subtask to appropriate worker
    async fn route_to_worker(&self, subtask: &SubTask) -> Result<String> {
        debug!("Routing to worker: {:?}", subtask.worker_type);

        // TODO: Implement actual worker invocation via MCP
        // For now, return placeholder
        Ok(format!(
            "[{}] Completed: {}",
            subtask.worker_type,
            subtask.description
        ))
    }

    /// Aggregate results from all subtasks
    async fn aggregate_results(&self, task: &Task) -> Result<String> {
        debug!("Aggregating {} results...", task.results.len());

        let mut output = String::new();
        output.push_str("# Task Results\n\n");

        for result in &task.results {
            output.push_str(&format!(
                "## {} ({}):\n{}\n\n",
                result.subtask_id,
                result.worker_type,
                result.content
            ));
        }

        Ok(output)
    }

    /// Get worker count
    pub fn get_worker_count(&self) -> usize {
        5 // Curator, Dream, Writer, Editor, CodeAgent
    }

    /// Get current state
    pub fn get_state(&self) -> OrchestratorState {
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_task_creation() {
        let task = Task::new("Test task".to_string());
        assert_eq!(task.state, OrchestratorState::Idle);
    }

    #[tokio::test]
    async fn test_subtask_creation() {
        let subtask = SubTask::new(
            "task-1".to_string(),
            WorkerType::Curator,
            "Search for info".to_string(),
        );
        assert_eq!(subtask.worker_type, WorkerType::Curator);
        assert_eq!(subtask.status, SubTaskStatus::Pending);
    }

    #[tokio::test]
    async fn test_worker_types() {
        assert_eq!(WorkerType::Curator.to_string(), "Curator");
        assert_eq!(WorkerType::Dream.to_string(), "Dream");
        assert_eq!(WorkerType::Writer.to_string(), "Writer");
        assert_eq!(WorkerType::Editor.to_string(), "Editor");
        assert_eq!(WorkerType::CodeAgent.to_string(), "CodeAgent");
    }
}

impl std::fmt::Display for WorkerType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkerType::Curator => write!(f, "Curator"),
            WorkerType::Dream => write!(f, "Dream"),
            WorkerType::Writer => write!(f, "Writer"),
            WorkerType::Editor => write!(f, "Editor"),
            WorkerType::CodeAgent => write!(f, "CodeAgent"),
        }
    }
}