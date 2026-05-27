//! # Chonost AI Principles
//!
//! The "Constitution" that governs all AI behavior in the Sandbox.
//!
//! These principles ensure:
//! - User agency and control
//! - Transparent AI operations
//! - Accessible yet powerful interfaces
//! - Vendor independence

use serde::{Deserialize, Serialize};
use std::fmt;

/// AI Principles that govern the Sandbox's behavior
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Principle {
    /// Ensures user retains full control
    TransparentAgency,
    /// Accessible to novices, powerful for experts
    LowFloorHighCeiling,
    /// UI reveals complexity as needed
    ProgressiveDisclosure,
    /// No vendor lock-in, flexible integration
    ProviderAgnosticism,
}

impl Principle {
    /// Get all principles
    pub fn all() -> Vec<Self> {
        vec![
            Principle::TransparentAgency,
            Principle::LowFloorHighCeiling,
            Principle::ProgressiveDisclosure,
            Principle::ProviderAgnosticism,
        ]
    }

    /// Get principle name
    pub fn name(&self) -> &'static str {
        match self {
            Principle::TransparentAgency => "Transparent Agency",
            Principle::LowFloorHighCeiling => "Low Floor, High Ceiling",
            Principle::ProgressiveDisclosure => "Progressive Disclosure",
            Principle::ProviderAgnosticism => "Provider Agnosticism",
        }
    }

    /// Get principle description
    pub fn description(&self) -> &'static str {
        match self {
            Principle::TransparentAgency => {
                "Ensures the user retains full control by requiring explicit review and approval before AI performs any significant, irreversible, or complex action."
            }
            Principle::LowFloorHighCeiling => {
                "The platform must be immediately accessible to novices ('Low Floor') while offering the depth and customizability required by experts ('High Ceiling')."
            }
            Principle::ProgressiveDisclosure => {
                "The UI should only reveal advanced or context-specific features as the user needs them, preventing initial cognitive overload."
            }
            Principle::ProviderAgnosticism => {
                "The core architecture must be independent of any single AI model provider, allowing for flexible integration and future-proofing."
            }
        }
    }

    /// Get key implementations
    pub fn implementations(&self) -> Vec<&'static str> {
        match self {
            Principle::TransparentAgency => vec![
                "Before running complex code, show action plan for user review",
                "Display planning in multiple formats (To-do, Mind Map, Flowchart)",
                "Require explicit user approval before AI actions",
                "Show anticipatory code snippets for user understanding",
            ],
            Principle::LowFloorHighCeiling => vec![
                "Design simple default UI, hide advanced features",
                "Beginner/Pro Mode toggle for different user levels",
                "Progressive Disclosure pattern for complexity management",
                "User Journey Testing for 'new users' and 'advanced users'",
            ],
            Principle::ProgressiveDisclosure => vec![
                "Hide advanced functions until needed",
                "Context-aware tool palettes (Left/Right)",
                "Dynamic view switching (Editor ↔ Whiteboard)",
            ],
            Principle::ProviderAgnosticism => vec![
                "Design neutral architecture for LLM/Embedding/Vector Store",
                "Easy switching between models (GPT-4, Claude, Llama, etc.)",
                "Router AI for intelligent model selection",
            ],
        }
    }
}

impl fmt::Display for Principle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.name(), self.description())
    }
}

/// AI Principle container with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIPrinciple {
    pub principle: Principle,
    pub enabled: bool,
    pub strict_mode: bool,
}

impl AIPrinciple {
    /// Create a new AI principle
    pub fn new(principle: Principle, enabled: bool, strict_mode: bool) -> Self {
        Self {
            principle,
            enabled,
            strict_mode,
        }
    }

    /// Create with defaults (enabled, non-strict)
    pub fn default(principle: Principle) -> Self {
        Self {
            principle,
            enabled: true,
            strict_mode: false,
        }
    }

    /// Get all default principles
    pub fn all_with_defaults() -> Vec<Self> {
        Principle::all()
            .into_iter()
            .map(Self::default)
            .collect()
    }

    /// Get name
    pub fn name(&self) -> &'static str {
        self.principle.name()
    }

    /// Get description
    pub fn description(&self) -> &'static str {
        self.principle.description()
    }

    /// Generate summary
    pub fn summary(&self) -> String {
        format!(
            "- **{}**{}: {}\n  Implementations: {}",
            self.name(),
            if self.strict_mode { " [STRICT]" } else { "" },
            self.description(),
            self.principle.implementations().join("; ")
        )
    }
}

impl fmt::Display for AIPrinciple {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Safety guard configuration based on principles
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyConfig {
    /// Require approval before code execution
    pub require_approval_before_execution: bool,
    /// Show action plan before execution
    pub show_action_plan: bool,
    /// Enable strict mode for high-risk operations
    pub strict_high_risk_mode: bool,
    /// Maximum retry attempts
    pub max_retry_attempts: usize,
}

impl Default for SafetyConfig {
    fn default() -> Self {
        Self {
            require_approval_before_execution: true,
            show_action_plan: true,
            strict_high_risk_mode: false,
            max_retry_attempts: 3,
        }
    }
}

/// User control level based on principles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserControlLevel {
    /// Beginner - minimal complexity
    Beginner,
    /// Intermediate - balanced
    Intermediate,
    /// Expert - full access
    Expert,
}

impl Default for UserControlLevel {
    fn default() -> Self {
        Self::Intermediate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_principles() {
        let principles = Principle::all();
        assert_eq!(principles.len(), 4);
    }

    #[test]
    fn test_principle_display() {
        let p = Principle::TransparentAgency;
        assert!(p.name() == "Transparent Agency");
    }

    #[test]
    fn test_ai_principle_default() {
        let ap = AIPrinciple::default(Principle::ProgressiveDisclosure);
        assert!(ap.enabled);
        assert!(!ap.strict_mode);
    }

    #[test]
    fn test_ai_principle_all() {
        let all = AIPrinciple::all_with_defaults();
        assert_eq!(all.len(), 4);
    }

    #[test]
    fn test_user_control_level() {
        let level = UserControlLevel::default();
        assert_eq!(level, UserControlLevel::Intermediate);
    }
}