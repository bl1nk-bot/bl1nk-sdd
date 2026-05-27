//! Architecture components for Project Chonost
//!
//! This module defines the technical architecture including
//! backend, frontend, database, and container technologies.

use serde::{Deserialize, Serialize};

/// Technical architecture specification
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Architecture {
    /// Backend technology
    pub backend: String,
    /// Frontend technology
    pub frontend: String,
    /// Database technology
    pub database: String,
    /// Container technology
    pub container: String,
    /// Additional components
    pub additional: Vec<ArchitectureComponent>,
}

impl Architecture {
    /// Get default Chonost architecture
    pub fn default() -> Self {
        Self {
            backend: "FastAPI (Python)".to_string(),
            frontend: "React (TypeScript)".to_string(),
            database: "PostgreSQL".to_string(),
            container: "Docker".to_string(),
            additional: vec![
                ArchitectureComponent::new("Vector Database", "Qdrant", "Semantic search and embeddings"),
                ArchitectureComponent::new("AI Orchestration", "Router AI", "Intelligent model selection"),
                ArchitectureComponent::new("Code Execution", "Jupyter Docker", "Sandboxed code interpreter"),
            ],
        }
    }

    /// Generate architecture summary
    pub fn summary(&self) -> String {
        let mut output = format!(
            r#"
## Technical Architecture

| Component | Technology |
|-----------|------------|
| Backend   | {} |
| Frontend  | {} |
| Database  | {} |
| Container | {} |
"#,
            self.backend, self.frontend, self.database, self.container
        );

        if !self.additional.is_empty() {
            output.push_str("\n### Additional Components\n\n");
            for component in &self.additional {
                output.push_str(&format!("- **{}**: {} - {}\n", component.name, component.technology, component.description));
            }
        }

        output
    }
}

impl Default for Architecture {
    fn default() -> Self {
        Self::default()
    }
}

/// Individual architecture component
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectureComponent {
    /// Component name
    pub name: String,
    /// Technology used
    pub technology: String,
    /// Component description
    pub description: String,
}

impl ArchitectureComponent {
    /// Create a new architecture component
    pub fn new(name: impl Into<String>, technology: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            technology: technology.into(),
            description: description.into(),
        }
    }
}

impl std::fmt::Display for ArchitectureComponent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.name, self.technology)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_architecture() {
        let arch = Architecture::default();
        assert_eq!(arch.backend, "FastAPI (Python)");
        assert_eq!(arch.frontend, "React (TypeScript)");
        assert_eq!(arch.database, "PostgreSQL");
        assert_eq!(arch.container, "Docker");
    }

    #[test]
    fn test_architecture_component() {
        let component = ArchitectureComponent::new("Test", "Tech", "Description");
        assert_eq!(component.name, "Test");
        assert_eq!(component.technology, "Tech");
        assert_eq!(component.description, "Description");
    }
}