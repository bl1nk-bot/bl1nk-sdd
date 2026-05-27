//! AI Principles for Project Chonost
//!
//! This module defines the governing rules, principles, and ethical guardrails
//! that control the behavior of AI within the Chonost ecosystem.

use serde::{Deserialize, Serialize};

/// AI Principles that govern Chonost's behavior
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AIPrinciple {
    /// Principle name
    pub name: String,
    /// Principle definition
    pub definition: String,
    /// Key implementations
    pub implementations: Vec<String>,
}

impl AIPrinciple {
    /// Get all AI principles
    pub fn all() -> Vec<Self> {
        vec![
            Self::transparent_agency(),
            Self::low_floor_high_ceiling(),
            Self::progressive_disclosure(),
            Self::provider_agnosticism(),
        ]
    }

    /// Transparent Agency principle
    ///
    /// Ensures the user retains full control by requiring their explicit
    /// review and approval before the AI performs any significant,
    /// irreversible, or complex action.
    pub fn transparent_agency() -> Self {
        Self {
            name: "Transparent Agency".to_string(),
            definition: "Ensures the user retains full control by requiring their explicit review and approval before the AI performs any significant, irreversible, or complex action.".to_string(),
            implementations: vec![
                "Phase 2.2: Before running complex code, show action plan for user review".to_string(),
                "Display planning in multiple formats (To-do, Mind Map, Flowchart)".to_string(),
                "Show anticipatory code snippets for user understanding".to_string(),
                "Require explicit user approval before AI actions".to_string(),
            ],
        }
    }

    /// Low Floor, High Ceiling principle
    ///
    /// The platform must be immediately accessible to novices ("Low Floor")
    /// while offering the depth and customizability required by experts ("High Ceiling").
    pub fn low_floor_high_ceiling() -> Self {
        Self {
            name: "Low Floor, High Ceiling".to_string(),
            definition: "The platform must be immediately accessible to novices ('Low Floor') while offering the depth and customizability required by experts ('High Ceiling').".to_string(),
            implementations: vec![
                "Phase 1.2: Design simple default UI, hide advanced features".to_string(),
                "Beginner/Pro Mode toggle for different user levels".to_string(),
                "Progressive Disclosure pattern for complexity management".to_string(),
                "Phase 6.1: User Journey Testing for 'new users' and 'advanced users'".to_string(),
            ],
        }
    }

    /// Progressive Disclosure principle
    ///
    /// The UI should only reveal advanced or context-specific features
    /// as the user needs them, preventing initial cognitive overload.
    pub fn progressive_disclosure() -> Self {
        Self {
            name: "Progressive Disclosure".to_string(),
            definition: "The UI should only reveal advanced or context-specific features as the user needs them, preventing initial cognitive overload.".to_string(),
            implementations: vec![
                "Phase 1.2: Hide advanced functions until needed".to_string(),
                "Phase 3.4: Layout hides unnecessary sections".to_string(),
                "Context-aware tool palettes (Left/Right)".to_string(),
                "Dynamic view switching (Editor ↔ Whiteboard)".to_string(),
            ],
        }
    }

    /// Provider Agnosticism principle
    ///
    /// The core architecture must be independent of any single AI model
    /// provider, allowing for flexible integration and future-proofing.
    pub fn provider_agnosticism() -> Self {
        Self {
            name: "Provider Agnosticism".to_string(),
            definition: "The core architecture must be independent of any single AI model provider, allowing for flexible integration and future-proofing.".to_string(),
            implementations: vec![
                "Phase 5.3: Design neutral architecture for LLM/Embedding/Vector Store".to_string(),
                "Easy switching between models (GPT-4, Claude, Llama, etc.)".to_string(),
                "Router AI for intelligent model selection".to_string(),
                "Reduce technical debt and vendor lock-in risk".to_string(),
            ],
        }
    }

    /// Generate principle summary
    pub fn summary(&self) -> String {
        format!(
            "- **{}**: {}\n  Implementations: {}",
            self.name,
            self.definition,
            self.implementations.join("; ")
        )
    }

    /// Get principle by name
    pub fn by_name(name: &str) -> Option<Self> {
        match name.to_lowercase().as_str() {
            "transparent agency" | "transparent_agency" => Some(Self::transparent_agency()),
            "low floor, high ceiling" | "low_floor_high_ceiling" => Some(Self::low_floor_high_ceiling()),
            "progressive disclosure" | "progressive_disclosure" => Some(Self::progressive_disclosure()),
            "provider agnosticism" | "provider_agnosticism" => Some(Self::provider_agnosticism()),
            _ => None,
        }
    }
}

impl std::fmt::Display for AIPrinciple {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.name, self.definition)
    }
}

/// Helper function to get all principles
pub fn all_principles() -> Vec<AIPrinciple> {
    AIPrinciple::all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_principles() {
        let principles = AIPrinciple::all();
        assert_eq!(principles.len(), 4);
    }

    #[test]
    fn test_principle_by_name() {
        let principle = AIPrinciple::by_name("transparent_agency");
        assert!(principle.is_some());
        assert_eq!(principle.unwrap().name, "Transparent Agency");
    }

    #[test]
    fn test_principle_by_name_case_insensitive() {
        let principle = AIPrinciple::by_name("PROGRESSIVE DISCLOSURE");
        assert!(principle.is_some());
        assert_eq!(principle.unwrap().name, "Progressive Disclosure");
    }

    #[test]
    fn test_unknown_principle() {
        let principle = AIPrinciple::by_name("unknown");
        assert!(principle.is_none());
    }
}