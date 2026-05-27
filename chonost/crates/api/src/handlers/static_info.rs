//! API handlers for the Chonost REST API
//!
//! This module contains all HTTP request handlers.

use crate::state::AppState;
use axum::{extract::State, Json};
use chonost_core::{architecture::Architecture, modules::ModuleDefinition, principles::AIPrinciple, ProjectChonost};
use serde::Serialize;
use std::sync::Arc;

/// Summary response structure
#[derive(Serialize)]
pub struct SummaryResponse {
    pub name: String,
    pub description: String,
    pub version: String,
}

/// Architecture response structure
#[derive(Serialize)]
pub struct ArchitectureResponse {
    pub backend: String,
    pub frontend: String,
    pub database: String,
    pub container: String,
    pub additional: Vec<ComponentResponse>,
}

/// Architecture component response
#[derive(Serialize)]
pub struct ComponentResponse {
    pub name: String,
    pub technology: String,
    pub description: String,
}

/// Module response structure
#[derive(Serialize)]
pub struct ModuleResponse {
    pub id: String,
    pub name: String,
    pub description: String,
    pub implementation: String,
    pub features: Vec<String>,
    pub safety: Vec<String>,
}

/// Persona response structure
#[derive(Serialize)]
pub struct PersonaResponse {
    pub name: String,
    pub description: String,
}

/// Principle response structure
#[derive(Serialize)]
pub struct PrincipleResponse {
    pub name: String,
    pub definition: String,
    pub implementations: Vec<String>,
}

/// Competitor response structure
#[derive(Serialize)]
pub struct CompetitorResponse {
    pub name: String,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub positioning: String,
}

/// Complete summary response
#[derive(Serialize)]
pub struct AllResponse {
    pub project: ProjectResponse,
    pub modules: Vec<ModuleResponse>,
    pub personas: Vec<PersonaResponse>,
    pub principles: Vec<PrincipleResponse>,
    pub competitors: Vec<CompetitorResponse>,
}

/// Project response for all endpoint
#[derive(Serialize)]
pub struct ProjectResponse {
    pub name: String,
    pub description: String,
    pub architecture: ArchitectureResponse,
}

/// Get executive summary
pub async fn summary(State(state): State<Arc<AppState>>) -> Json<SummaryResponse> {
    Json(SummaryResponse {
        name: state.project.name.clone(),
        description: state.project.description.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Get architecture details
pub async fn architecture() -> Json<ArchitectureResponse> {
    let arch = Architecture::default();

    Json(ArchitectureResponse {
        backend: arch.backend.clone(),
        frontend: arch.frontend.clone(),
        database: arch.database.clone(),
        container: arch.container.clone(),
        additional: arch
            .additional
            .iter()
            .map(|c| ComponentResponse {
                name: c.name.clone(),
                technology: c.technology.clone(),
                description: c.description.clone(),
            })
            .collect(),
    })
}

/// Get core modules
pub async fn modules() -> Json<Vec<ModuleResponse>> {
    let module_definitions = ModuleDefinition::all();

    Json(
        module_definitions
            .into_iter()
            .map(|m| ModuleResponse {
                id: m.id,
                name: m.name,
                description: m.description,
                implementation: m.implementation,
                features: m.features,
                safety: m.safety,
            })
            .collect(),
    )
}

/// Get user personas
pub async fn personas() -> Json<Vec<PersonaResponse>> {
    let personas = chonost_core::UserPersona::all();

    Json(
        personas
            .into_iter()
            .map(|p| PersonaResponse {
                name: p.display_name().to_string(),
                description: p.description().to_string(),
            })
            .collect(),
    )
}

/// Get AI principles
pub async fn principles() -> Json<Vec<PrincipleResponse>> {
    let principles = AIPrinciple::all();

    Json(
        principles
            .into_iter()
            .map(|p| PrincipleResponse {
                name: p.name,
                definition: p.definition,
                implementations: p.implementations,
            })
            .collect(),
    )
}

/// Get competitor analysis
pub async fn competitors(State(state): State<Arc<AppState>>) -> Json<Vec<CompetitorResponse>> {
    Json(
        state
            .competitors
            .all()
            .iter()
            .map(|c| CompetitorResponse {
                name: c.name.clone(),
                strengths: c.strengths.clone(),
                weaknesses: c.weaknesses.clone(),
                positioning: c.positioning.clone(),
            })
            .collect(),
    )
}

/// Get complete summary
pub async fn all(State(state): State<Arc<AppState>>) -> Json<AllResponse> {
    let project = ProjectChonost::new();
    let arch = Architecture::default();
    let modules = ModuleDefinition::all();
    let personas = chonost_core::UserPersona::all();
    let principles = AIPrinciple::all();

    Json(AllResponse {
        project: ProjectResponse {
            name: project.name.clone(),
            description: project.description.clone(),
            architecture: ArchitectureResponse {
                backend: arch.backend.clone(),
                frontend: arch.frontend.clone(),
                database: arch.database.clone(),
                container: arch.container.clone(),
                additional: arch
                    .additional
                    .iter()
                    .map(|c| ComponentResponse {
                        name: c.name.clone(),
                        technology: c.technology.clone(),
                        description: c.description.clone(),
                    })
                    .collect(),
            },
        },
        modules: modules
            .into_iter()
            .map(|m| ModuleResponse {
                id: m.id,
                name: m.name,
                description: m.description,
                implementation: m.implementation,
                features: m.features,
                safety: m.safety,
            })
            .collect(),
        personas: personas
            .into_iter()
            .map(|p| PersonaResponse {
                name: p.display_name().to_string(),
                description: p.description().to_string(),
            })
            .collect(),
        principles: principles
            .into_iter()
            .map(|p| PrincipleResponse {
                name: p.name,
                definition: p.definition,
                implementations: p.implementations,
            })
            .collect(),
        competitors: state
            .competitors
            .all()
            .iter()
            .map(|c| CompetitorResponse {
                name: c.name.clone(),
                strengths: c.strengths.clone(),
                weaknesses: c.weaknesses.clone(),
                positioning: c.positioning.clone(),
            })
            .collect(),
    })
}