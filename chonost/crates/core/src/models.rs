//! Core data models for Project Chonost
//!
//! This module contains all the fundamental data structures used across
//! the Chonost ecosystem.

use serde::{Deserialize, Serialize};

/// Represents supported AI models in the Chonost ecosystem
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AIModel {
    /// OpenAI GPT-4 model
    Gpt4,
    /// OpenAI GPT-4 mini variant
    Gpt4Mini,
    /// Anthropic Claude model
    Claude,
    /// Meta Llama model (cloud variant)
    Llama4Scout,
    /// Microsoft Phi-4 multimodal model
    Phi4Multimodal,
    /// Local Phi-4 mini model
    Phi4Mini,
    /// Local Llama model
    Llama3Local,
    /// Router AI for intelligent orchestration
    RouterAI,
}

impl AIModel {
    /// Check if this is a cloud-based model
    pub fn is_cloud(&self) -> bool {
        matches!(
            self,
            AIModel::Gpt4 | AIModel::Gpt4Mini | AIModel::Claude | AIModel::Llama4Scout | AIModel::Phi4Multimodal
        )
    }

    /// Check if this is a local model
    pub fn is_local(&self) -> bool {
        matches!(self, AIModel::Phi4Mini | AIModel::Llama3Local)
    }

    /// Get model display name
    pub fn display_name(&self) -> &'static str {
        match self {
            AIModel::Gpt4 => "GPT-4",
            AIModel::Gpt4Mini => "GPT-4 Mini",
            AIModel::Claude => "Claude",
            AIModel::Llama4Scout => "Llama-4 Scout",
            AIModel::Phi4Multimodal => "Phi-4 Multimodal",
            AIModel::Phi4Mini => "Phi-4 Mini (Local)",
            AIModel::Llama3Local => "Llama 3 (Local)",
            AIModel::RouterAI => "Router AI",
        }
    }
}

impl std::fmt::Display for AIModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// User persona types in Chonost
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserPersona {
    /// The Novelist - creative writing focused
    Novelist,
    /// The Researcher - data analysis focused
    Researcher,
    /// The World-Builder - comprehensive project management
    WorldBuilder,
}

impl UserPersona {
    /// Get all available personas
    pub fn all() -> Vec<Self> {
        vec![
            UserPersona::Novelist,
            UserPersona::Researcher,
            UserPersona::WorldBuilder,
        ]
    }

    /// Get persona display name
    pub fn display_name(&self) -> &'static str {
        match self {
            UserPersona::Novelist => "The Novelist",
            UserPersona::Researcher => "The Researcher",
            UserPersona::WorldBuilder => "The World-Builder",
        }
    }

    /// Get persona description
    pub fn description(&self) -> &'static str {
        match self {
            UserPersona::Novelist => {
                "A creative writer who needs tools for plotting, character development, and long-form storytelling."
            }
            UserPersona::Researcher => {
                "An academic or data analyst who needs to manage large datasets, synthesize knowledge, and organize research materials."
            }
            UserPersona::WorldBuilder => {
                "A comprehensive user who needs both creative and logical tools for map creation, timeline management, and consistency checking."
            }
        }
    }

    /// Generate persona summary
    pub fn summary(&self) -> String {
        format!("- **{}**: {}", self.display_name(), self.description())
    }
}

impl std::fmt::Display for UserPersona {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// Core module types in Chonost
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoreModule {
    /// The All-Seeing Eye - file system watcher
    AllSeeingEye,
    /// The Forge - code interpreter
    Forge,
    /// The Living Dictionary - RAG service
    LivingDictionary,
}

impl CoreModule {
    /// Get all available modules
    pub fn all() -> Vec<Self> {
        vec![
            CoreModule::AllSeeingEye,
            CoreModule::Forge,
            CoreModule::LivingDictionary,
        ]
    }

    /// Get module display name
    pub fn display_name(&self) -> &'static str {
        match self {
            CoreModule::AllSeeingEye => "The All-Seeing Eye",
            CoreModule::Forge => "The Forge",
            CoreModule::LivingDictionary => "The Living Dictionary",
        }
    }

    /// Get module description
    pub fn description(&self) -> &'static str {
        match self {
            CoreModule::AllSeeingEye => {
                "File system watcher with NER and embedding pipelines feeding a Qdrant vector database."
            }
            CoreModule::Forge => {
                "Sandboxed code interpreter using a custom Jupyter Docker image and Kernel Manager Service."
            }
            CoreModule::LivingDictionary => {
                "RAG service implementation with context search and answer generation."
            }
        }
    }

    /// Get module capabilities
    pub fn capabilities(&self) -> Vec<&'static str> {
        match self {
            CoreModule::AllSeeingEye => vec![
                "Real-time file watching (watchdog)",
                "Named Entity Recognition (NER)",
                "Embedding generation (sentence-transformers)",
                "Vector indexing (Qdrant)",
                "Contextual understanding building",
            ],
            CoreModule::Forge => vec![
                "Sandboxed code execution",
                "Jupyter Docker environment",
                "Kernel Manager Service",
                "Safe AI-generated code running",
                "Data analysis automation",
            ],
            CoreModule::LivingDictionary => vec![
                "Retrieval-Augmented Generation (RAG)",
                "Semantic search",
                "Context-aware responses",
                "Project documentation queries",
                "Interactive knowledge base",
            ],
        }
    }

    /// Generate module summary
    pub fn summary(&self) -> String {
        format!(
            "- **{}**: {}\n  Capabilities: {}",
            self.display_name(),
            self.description(),
            self.capabilities().join(", ")
        )
    }
}

impl std::fmt::Display for CoreModule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// Competitor information for market analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Competitor {
    /// Competitor name
    pub name: String,
    /// Competitor strengths
    pub strengths: Vec<String>,
    /// Competitor weaknesses
    pub weaknesses: Vec<String>,
    /// Market positioning
    pub positioning: String,
}

impl Competitor {
    /// Create a new competitor entry
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            strengths: Vec::new(),
            weaknesses: Vec::new(),
            positioning: String::new(),
        }
    }

    /// Add a strength
    pub fn add_strength(mut self, strength: impl Into<String>) -> Self {
        self.strengths.push(strength.into());
        self
    }

    /// Add a weakness
    pub fn add_weakness(mut self, weakness: impl Into<String>) -> Self {
        self.weaknesses.push(weakness.into());
        self
    }

    /// Set positioning
    pub fn with_positioning(mut self, positioning: impl Into<String>) -> Self {
        self.positioning = positioning.into();
        self
    }

    /// Generate competitor summary
    pub fn summary(&self) -> String {
        format!(
            "## {}\n**Positioning**: {}\n**Strengths**: {}\n**Weaknesses**: {}",
            self.name,
            self.positioning,
            self.strengths.join(", "),
            self.weaknesses.join(", ")
        )
    }
}

impl std::fmt::Display for Competitor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.name, self.positioning)
    }
}

/// Helper function to get all personas
pub fn all_personas() -> Vec<UserPersona> {
    UserPersona::all()
}

/// Helper function to get all modules
pub fn all_modules() -> Vec<CoreModule> {
    CoreModule::all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ai_model_cloud() {
        assert!(AIModel::Gpt4.is_cloud());
        assert!(AIModel::Claude.is_cloud());
        assert!(!AIModel::Phi4Mini.is_cloud());
    }

    #[test]
    fn test_ai_model_local() {
        assert!(AIModel::Phi4Mini.is_local());
        assert!(AIModel::Llama3Local.is_local());
        assert!(!AIModel::Gpt4.is_local());
    }

    #[test]
    fn test_user_persona_all() {
        let personas = UserPersona::all();
        assert_eq!(personas.len(), 3);
    }

    #[test]
    fn test_core_module_all() {
        let modules = CoreModule::all();
        assert_eq!(modules.len(), 3);
    }

    #[test]
    fn test_competitor_builder() {
        let competitor = Competitor::new("TestAI")
            .add_strength("Fast")
            .add_weakness("Expensive")
            .with_positioning("Premium");

        assert_eq!(competitor.name, "TestAI");
        assert_eq!(competitor.strengths.len(), 1);
        assert_eq!(competitor.weaknesses.len(), 1);
        assert_eq!(competitor.positioning, "Premium");
    }
}