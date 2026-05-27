//! # Chonost API
//!
//! REST API server for Project Chonost built with Axum.

pub mod handlers;
pub mod state;
pub mod models;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub use state::AppState;

/// Create the Axum router
pub fn create_router(app_state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/", get(root_handler))
        .route("/health", get(health_handler))
        // Static Info Routes
        .route("/api/summary", get(handlers::summary))
        .route("/api/architecture", get(handlers::architecture))
        .route("/api/modules", get(handlers::modules))
        .route("/api/personas", get(handlers::personas))
        .route("/api/principles", get(handlers::principles))
        .route("/api/competitors", get(handlers::competitors))
        .route("/api/all", get(handlers::all))
        // CRUD Routes (V1)
        .route("/api/v1/workspaces", get(handlers::crud::list_workspaces))
        .route("/api/v1/workspaces", post(handlers::crud::create_workspace))
        .route("/api/v1/workspaces/:workspace_id/agents", get(handlers::crud::list_agents))
        .route("/api/v1/workspaces/:workspace_id/execute", post(handlers::crud::trigger_execution))
        // Auth Routes (Redirects)
        .route("/api/v1/auth/login", get(handlers::auth::login))
        .route("/api/v1/auth/callback", get(handlers::auth::callback))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(app_state)
}

/// Root handler
async fn root_handler() -> &'static str {
    "Welcome to Chonost API - AI Development Sandbox"
}

/// Health check handler
async fn health_handler() -> impl IntoResponse {
    Response::builder()
        .status(StatusCode::OK)
        .body("OK".to_string())
        .unwrap()
}

/// Application error type
#[derive(Debug)]
pub struct AppError {
    pub message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error: {}", self.message),
        )
            .into_response()
    }
}

impl<E> From<E> for AppError
where
    E: std::error::Error,
{
    fn from(err: E) -> Self {
        Self {
            message: err.to_string(),
        }
    }
}
