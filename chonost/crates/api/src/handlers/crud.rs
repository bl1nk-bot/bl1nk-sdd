//! CRUD handlers for core entities (Generated)
//! No Auth implemented as per user request.

use axum::{
    extract::{Path, State, Json},
    http::StatusCode,
    response::IntoResponse,
};
use crate::state::AppState;
use crate::models::*;
use serde_json::json;

// --- Workspace Handlers ---

pub async fn list_workspaces(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let result = sqlx::query_as::<_, Workspace>("SELECT * FROM workspaces WHERE deletedAt IS NULL")
        .fetch_all(&state.db)
        .await;

    match result {
        Ok(workspaces) => Json(workspaces).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub async fn create_workspace(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let name = payload["name"].as_str().unwrap_or("New Workspace");
    let slug = payload["slug"].as_str().unwrap_or("new-workspace");
    let owner_id = payload["ownerId"].as_i64().unwrap_or(1);

    let result = sqlx::query(
        "INSERT INTO workspaces (id, name, slug, ownerId) VALUES (UUID(), ?, ?, ?)"
    )
    .bind(name)
    .bind(slug)
    .bind(owner_id)
    .execute(&state.db)
    .await;

    match result {
        Ok(_) => StatusCode::CREATED.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

// --- Agent Handlers ---

pub async fn list_agents(
    State(state): State<AppState>,
    Path(workspace_id): Path<i32>,
) -> impl IntoResponse {
    let result = sqlx::query_as::<_, Agent>("SELECT * FROM agents WHERE workspaceId = ? AND deletedAt IS NULL")
        .bind(workspace_id)
        .fetch_all(&state.db)
        .await;

    match result {
        Ok(agents) => Json(agents).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

// --- Workflow Execution Handlers ---

pub async fn trigger_execution(
    State(state): State<AppState>,
    Path(workspace_id): Path<i32>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let prompt = payload["prompt"].as_str().unwrap_or("");
    let triggered_by = payload["triggeredBy"].as_str().unwrap_or("api");

    let result = sqlx::query(
        "INSERT INTO workflow_executions (id, workspaceId, workflowId, triggeredBy, prompt, status) VALUES (UUID(), ?, 1, ?, ?, 'pending')"
    )
    .bind(workspace_id)
    .bind(triggered_by)
    .bind(prompt)
    .execute(&state.db)
    .await;

    match result {
        Ok(_) => StatusCode::ACCEPTED.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}
