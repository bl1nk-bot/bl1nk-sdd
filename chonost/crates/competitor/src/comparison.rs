//! Comparison utilities for competitor analysis
//!
//! This module provides tools for comparing competitors and generating
//! comparison reports.

use chonost_core::UserPersona;
use serde::{Deserialize, Serialize};

/// Comparison result between Chonost and competitors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonResult {
    /// Feature name
    pub feature: String,
    /// Chonost status
    pub chonost: bool,
    /// Competitor statuses
    pub competitors: Vec<(String, bool)>,
}

impl ComparisonResult {
    /// Create a new comparison result
    pub fn new(feature: impl Into<String>, chonost: bool, competitors: Vec<(impl Into<String>, bool)>) -> Self {
        Self {
            feature: feature.into(),
            chonost,
            competitors: competitors.into_iter().map(|(n, s)| (n.into(), s)).collect(),
        }
    }

    /// Format as markdown row
    pub fn to_markdown_row(&self) -> String {
        let chonost_cell = if self.chonost { "✓" } else { "✗" };
        let competitor_cells = self.competitors
            .iter()
            .map(|(_, status)| if *status { "✓" } else { "✗" })
            .collect::<Vec<_>>()
            .join(" | ");

        format!("| {} | {} | {} |", self.feature, chonost_cell, competitor_cells)
    }
}

/// Chonost feature comparison generator
pub struct FeatureComparison;

impl FeatureComparison {
    /// Generate all feature comparisons
    pub fn all() -> Vec<ComparisonResult> {
        vec![
            Self::code_completion(),
            Self::code_execution(),
            Self::chat_interface(),
            Self::file_system(),
            Self::multi_model(),
            Self::transparent_ops(),
            Self::workspace_mgmt(),
            Self::rag_knowledge(),
            Self::local_models(),
            Self::user_control(),
        ]
    }

    /// Code completion feature
    pub fn code_completion() -> ComparisonResult {
        ComparisonResult::new(
            "Code Completion",
            true,
            vec![
                ("Copilot", true),
                ("Cursor", true),
                ("Replit", true),
                ("Claude", true),
            ],
        )
    }

    /// Code execution feature
    pub fn code_execution() -> ComparisonResult {
        ComparisonResult::new(
            "Code Execution",
            true,
            vec![
                ("Copilot", false),
                ("Cursor", false),
                ("Replit", true),
                ("Claude", false),
            ],
        )
    }

    /// Chat interface feature
    pub fn chat_interface() -> ComparisonResult {
        ComparisonResult::new(
            "Chat Interface",
            true,
            vec![
                ("Copilot", true),
                ("Cursor", true),
                ("Replit", true),
                ("Claude", true),
            ],
        )
    }

    /// File system access feature
    pub fn file_system() -> ComparisonResult {
        ComparisonResult::new(
            "File System Access",
            true,
            vec![
                ("Copilot", false),
                ("Cursor", true),
                ("Replit", true),
                ("Claude", false),
            ],
        )
    }

    /// Multi-model support feature
    pub fn multi_model() -> ComparisonResult {
        ComparisonResult::new(
            "Multi-Model Support",
            true,
            vec![
                ("Copilot", false),
                ("Cursor", false),
                ("Replit", false),
                ("Claude", false),
            ],
        )
    }

    /// Transparent AI operations feature
    pub fn transparent_ops() -> ComparisonResult {
        ComparisonResult::new(
            "Transparent AI Ops",
            true,
            vec![
                ("Copilot", false),
                ("Cursor", false),
                ("Replit", false),
                ("Claude", false),
            ],
        )
    }

    /// Workspace management feature
    pub fn workspace_mgmt() -> ComparisonResult {
        ComparisonResult::new(
            "Workspace Management",
            true,
            vec![
                ("Copilot", false),
                ("Cursor", true),
                ("Replit", true),
                ("Claude", false),
            ],
        )
    }

    /// RAG/Knowledge base feature
    pub fn rag_knowledge() -> ComparisonResult {
        ComparisonResult::new(
            "RAG / Knowledge Base",
            true,
            vec![
                ("Copilot", false),
                ("Cursor", false),
                ("Replit", false),
                ("Claude", true),
            ],
        )
    }

    /// Local models support feature
    pub fn local_models() -> ComparisonResult {
        ComparisonResult::new(
            "Local Models",
            true,
            vec![
                ("Copilot", false),
                ("Cursor", false),
                ("Replit", false),
                ("Claude", false),
            ],
        )
    }

    /// User control level feature
    pub fn user_control() -> ComparisonResult {
        ComparisonResult::new(
            "User Control",
            true,
            vec![
                ("Copilot", false),
                ("Cursor", false),
                ("Replit", false),
                ("Claude", false),
            ],
        )
    }

    /// Generate markdown table header
    pub fn markdown_header() -> String {
        r#"| Feature | Chonost | Copilot | Cursor | Replit | Claude |
|---------|---------|---------|--------|--------|--------|"#.to_string()
    }

    /// Generate full markdown table
    pub fn markdown_table() -> String {
        let header = Self::markdown_header();
        let rows = Self::all()
            .iter()
            .map(|r| r.to_markdown_row())
            .collect::<Vec<_>>()
            .join("\n");

        format!("{}\n{}", header, rows)
    }
}

/// Persona-based feature requirements
pub struct PersonaRequirements;

impl PersonaRequirements {
    /// Get features required for The Novelist
    pub fn novelist() -> Vec<&'static str> {
        vec![
            "Creative writing tools",
            "Long-form text editing",
            "Plot visualization",
            "Character management",
            "Markdown support",
        ]
    }

    /// Get features required for The Researcher
    pub fn researcher() -> Vec<&'static str> {
        vec![
            "Data import capabilities",
            "Knowledge synthesis",
            "RAG/Knowledge base",
            "Citation management",
            "Large file handling",
        ]
    }

    /// Get features required for The World-Builder
    pub fn world_builder() -> Vec<&'static str> {
        vec![
            "Visual mapping (Whiteboard)",
            "Timeline management",
            "Relationship mapping",
            "Consistency checking",
            "Multi-format support",
        ]
    }

    /// Check if Chonost supports a persona
    pub fn supports_persona(persona: &UserPersona) -> bool {
        matches!(
            persona,
            UserPersona::Novelist | UserPersona::Researcher | UserPersona::WorldBuilder
        )
    }

    /// Generate persona requirements summary
    pub fn summary() -> String {
        format!(
            r#"
## Persona Requirements Analysis

### The Novelist
Required Features:
{}

### The Researcher
Required Features:
{}

### The World-Builder
Required Features:
{}

### Chonost Coverage

| Persona | Chonost Support | Key Features |
|---------|----------------|--------------|
| The Novelist | ✓ | Editor, Markdown, Whiteboard |
| The Researcher | ✓ | RAG, File System, Data Import |
| The World-Builder | ✓ | All modules, Visualization |
"#,
            Self::novelist().iter().map(|f| format!("- {}", f)).collect::<Vec<_>>().join("\n"),
            Self::researcher().iter().map(|f| format!("- {}", f)).collect::<Vec<_>>().join("\n"),
            Self::world_builder().iter().map(|f| format!("- {}", f)).collect::<Vec<_>>().join("\n"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_features() {
        let features = FeatureComparison::all();
        assert_eq!(features.len(), 10);
    }

    #[test]
    fn test_markdown_table() {
        let table = FeatureComparison::markdown_table();
        assert!(table.contains("Feature"));
        assert!(table.contains("Chonost"));
        assert!(table.contains("✓"));
    }

    #[test]
    fn test_persona_support() {
        assert!(PersonaRequirements::supports_persona(&UserPersona::Novelist));
        assert!(PersonaRequirements::supports_persona(&UserPersona::Researcher));
        assert!(PersonaRequirements::supports_persona(&UserPersona::WorldBuilder));
    }
}