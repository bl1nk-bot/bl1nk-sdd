//! # Chonost Core Library
//!
//! Core data structures and business logic for Project Chonost.
//!
//! ## Overview
//!
//! Project Chonost is an integrated AI Development Sandbox designed to provide
//! transparent, multi-model AI assistance with provider-agnostic architecture.
//!
//! ## Key Components
//!
//! - **AI Models**: Support for Claude, GPT-4, local models, and Router AI
//! - **Core Modules**: All-Seeing Eye, The Forge, The Living Dictionary
//! - **User Personas**: The Novelist, The Researcher, The World-Builder
//! - **AI Principles**: Transparent Agency, Low Floor High Ceiling, etc.

pub mod models;
pub mod principles;
pub mod architecture;
pub mod modules;

pub use models::*;
pub use principles::*;
pub use architecture::*;
pub use modules::*;

/// Project Chonost main container
#[derive(Debug, Clone)]
pub struct ProjectChonost {
    /// Project name
    pub name: String,
    /// Project description
    pub description: String,
    /// Technical architecture components
    pub architecture: Architecture,
    /// Core AI modules
    pub modules: Vec<CoreModule>,
    /// Supported user personas
    pub personas: Vec<UserPersona>,
    /// AI governing principles
    pub principles: Vec<AIPrinciple>,
}

impl ProjectChonost {
    /// Create a new Project Chonost instance
    pub fn new() -> Self {
        Self {
            name: "Chonost".to_string(),
            description: "Integrated AI Development Sandbox".to_string(),
            architecture: Architecture::default(),
            modules: all_modules(),
            personas: all_personas(),
            principles: all_principles(),
        }
    }

    /// Generate executive summary
    pub fn summary(&self) -> String {
        format!(
            r#"
Project Chonost: {}
{}

## Description
{}

## Architecture Components
- Backend: {}
- Frontend: {}
- Database: {}
- Container: {}

## Core Modules
{}

## User Personas
{}

## AI Principles
{}
"#,
            self.name,
            "=".repeat(self.name.len()),
            self.description,
            self.architecture.backend,
            self.architecture.frontend,
            self.architecture.database,
            self.architecture.container,
            self.modules.iter().map(|m| m.summary()).collect::<Vec<_>>().join("\n"),
            self.personas.iter().map(|p| p.summary()).collect::<Vec<_>>().join("\n"),
            self.principles.iter().map(|p| p.summary()).collect::<Vec<_>>().join("\n"),
        )
    }
}

impl Default for ProjectChonost {
    fn default() -> Self {
        Self::new()
    }
}