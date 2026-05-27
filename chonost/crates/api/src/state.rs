//! Application state for the Chonost API
//!
//! This module provides shared state management for the API server.

use chonost_core::ProjectChonost;
use chonost_competitor::competitors::CompetitorCatalog;
use sqlx::MySqlPool;
use std::sync::Arc;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    /// Project Chonost instance
    pub project: Arc<ProjectChonost>,
    /// Competitor catalog
    pub competitors: Arc<CompetitorCatalog>,
    /// Database connection pool
    pub db: MySqlPool,
}

impl AppState {
    /// Create a new application state
    pub fn new(db: MySqlPool) -> Self {
        Self {
            project: Arc::new(ProjectChonost::new()),
            competitors: Arc::new(CompetitorCatalog::new()),
            db,
        }
    }
...
    /// Get a reference to the project
    pub fn project(&self) -> &ProjectChonost {
        &self.project
    }

    /// Get a reference to the competitors
    pub fn competitors(&self) -> &CompetitorCatalog {
        &self.competitors
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}