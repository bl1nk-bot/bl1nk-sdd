//! Core modules for Project Chonost
//!
//! This module defines the three core AI modules:
//! - The All-Seeing Eye (file watcher)
//! - The Forge (code interpreter)
//! - The Living Dictionary (RAG service)

use serde::{Deserialize, Serialize};

/// Core module definitions with their specific capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleDefinition {
    /// Module identifier
    pub id: String,
    /// Module name
    pub name: String,
    /// Module description
    pub description: String,
    /// Technical implementation
    pub implementation: String,
    /// Key features
    pub features: Vec<String>,
    /// Safety mechanisms
    pub safety: Vec<String>,
}

impl ModuleDefinition {
    /// Create All-Seeing Eye module definition
    pub fn all_seeing_eye() -> Self {
        Self {
            id: "all-seeing-eye".to_string(),
            name: "The All-Seeing Eye".to_string(),
            description: "File system watcher with NER and embedding pipelines feeding a Qdrant vector database.".to_string(),
            implementation: "Watchdog + Transformers + Sentence-Transformers → Qdrant".to_string(),
            features: vec![
                "Real-time file system monitoring".to_string(),
                "Named Entity Recognition (NER)".to_string(),
                "Embedding generation with sentence-transformers".to_string(),
                "Vector indexing in Qdrant database".to_string(),
                "Comprehensive project context building".to_string(),
            ],
            safety: vec![
                "Read-only file access".to_string(),
                "No data modification".to_string(),
                "Local processing only".to_string(),
            ],
        }
    }

    /// Create The Forge module definition
    pub fn forge() -> Self {
        Self {
            id: "forge".to_string(),
            name: "The Forge".to_string(),
            description: "Sandboxed code interpreter using a custom Jupyter Docker image and Kernel Manager Service.".to_string(),
            implementation: "Custom Jupyter Docker Image + Kernel Manager Service".to_string(),
            features: vec![
                "Sandboxed code execution environment".to_string(),
                "Custom Jupyter Docker image".to_string(),
                "Kernel Manager Service for orchestration".to_string(),
                "Safe AI-generated code execution".to_string(),
                "Data analysis and automation".to_string(),
            ],
            safety: vec![
                "User approval required before execution".to_string(),
                "Display action plan for review".to_string(),
                "Emergency stop button available".to_string(),
                "Transparent execution with tracing".to_string(),
            ],
        }
    }

    /// Create The Living Dictionary module definition
    pub fn living_dictionary() -> Self {
        Self {
            id: "living-dictionary".to_string(),
            name: "The Living Dictionary".to_string(),
            description: "RAG service implementation with context search and answer generation.".to_string(),
            implementation: "RAG (Retrieval-Augmented Generation) with Qdrant".to_string(),
            features: vec![
                "Context search and answer generation".to_string(),
                "Interactive knowledge base".to_string(),
                "Project documentation queries".to_string(),
                "Semantic search capabilities".to_string(),
                "Self-explaining AI behavior".to_string(),
            ],
            safety: vec![
                "Source attribution in responses".to_string(),
                "Context-aware responses only".to_string(),
                "No hallucination of facts".to_string(),
            ],
        }
    }

    /// Get all module definitions
    pub fn all() -> Vec<Self> {
        vec![
            Self::all_seeing_eye(),
            Self::forge(),
            Self::living_dictionary(),
        ]
    }

    /// Generate module summary
    pub fn summary(&self) -> String {
        format!(
            r#"
## {}

**Description**: {}
**Implementation**: {}

**Features**:
{}

**Safety Mechanisms**:
{}
"#,
            self.name,
            self.description,
            self.implementation,
            self.features.iter().map(|f| format!("  - {}", f)).collect::<Vec<_>>().join("\n"),
            self.safety.iter().map(|s| format!("  - {}", s)).collect::<Vec<_>>().join("\n"),
        )
    }
}

impl std::fmt::Display for ModuleDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.name, self.id)
    }
}

/// UI Layout specification for Chonost
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UILayout {
    /// Layout name
    pub name: String,
    /// Layout description
    pub description: String,
    /// Layout components
    pub components: Vec<LayoutComponent>,
}

impl UILayout {
    /// Get the Trinity Layout (main UI structure)
    pub fn trinity() -> Self {
        Self {
            name: "The Trinity Layout".to_string(),
            description: "Three-panel layout with left sidebar, main content, and right sidebar.".to_string(),
            components: vec![
                LayoutComponent::new("Left Sidebar", "File and knowledge exploration", vec!["File browser".to_string(), "Knowledge graph".to_string(), "Context navigation".to_string()]),
                LayoutComponent::new("Main Content", "Primary workspace", vec!["Markdown Editor".to_string(), "Whiteboard (Excalidraw)".to_string(), "Dynamic view switching".to_string()]),
                LayoutComponent::new("Right Sidebar", "Tools and supplementary data", vec!["Context-specific tools (Left Palette)".to_string(), "Project-wide tools (Right Palette)".to_string()]),
            ],
        }
    }

    /// Generate layout summary
    pub fn summary(&self) -> String {
        format!(
            r#"
## {}

{}

### Components:
{}
"#,
            self.name,
            self.description,
            self.components.iter().map(|c| format!("- **{}**: {}\n  Features: {}", c.name, c.description, c.features.join(", "))).collect::<Vec<_>>().join("\n"),
        )
    }
}

/// Individual layout component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutComponent {
    /// Component name
    pub name: String,
    /// Component description
    pub description: String,
    /// Component features
    pub features: Vec<String>,
}

impl LayoutComponent {
    /// Create a new layout component
    pub fn new(name: impl Into<String>, description: impl Into<String>, features: Vec<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            features,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_modules() {
        let modules = ModuleDefinition::all();
        assert_eq!(modules.len(), 3);
    }

    #[test]
    fn test_trinity_layout() {
        let layout = UILayout::trinity();
        assert_eq!(layout.name, "The Trinity Layout");
        assert_eq!(layout.components.len(), 3);
    }
}