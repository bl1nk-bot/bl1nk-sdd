//! Competitor data for Project Chonost
//!
//! This module defines competitor information for market analysis.

use chonost_core::Competitor;

/// Competitor catalog
#[derive(Debug, Clone)]
pub struct CompetitorCatalog {
    /// List of competitors
    pub competitors: Vec<Competitor>,
}

impl CompetitorCatalog {
    /// Create a new competitor catalog with all known competitors
    pub fn new() -> Self {
        Self {
            competitors: vec![
                Self::cursor_ai(),
                Self::github_copilot(),
                Self::replit_agent(),
                Self::claude(),
                Self::chatgpt(),
            ],
        }
    }

    /// Get Cursor AI competitor
    pub fn cursor_ai() -> Competitor {
        Competitor::new("Cursor AI")
            .add_strength("First AI-native code editor")
            .add_strength("Real-time code completion")
            .add_strength("Chat-based code generation")
            .add_strength("Strong IDE integration")
            .add_weakness("Limited to code editing")
            .add_weakness("No multi-modal support")
            .add_weakness("Single-provider (OpenAI)")
            .add_weakness("No workspace management")
            .with_positioning("AI-first code editor for individual developers")
    }

    /// Get GitHub Copilot competitor
    pub fn github_copilot() -> Competitor {
        Competitor::new("GitHub Copilot")
            .add_strength("Deep IDE integration (VS Code, JetBrains)")
            .add_strength("Large user base (millions of users)")
            .add_strength("Contextual code suggestions")
            .add_strength("Multi-language support")
            .add_weakness("Proprietary model (limited transparency)")
            .add_weakness("Focus on code completion only")
            .add_weakness("No autonomous execution")
            .add_weakness("Microsoft ecosystem lock-in")
            .with_positioning("AI pair programmer for enterprise developers")
    }

    /// Get Replit Agent competitor
    pub fn replit_agent() -> Competitor {
        Competitor::new("Replit Agent")
            .add_strength("Cloud-based development environment")
            .add_strength("Autonomous code generation and deployment")
            .add_strength("Fast prototyping capabilities")
            .add_strength("Collaborative features")
            .add_weakness("Limited offline capability")
            .add_weakness("Vendor lock-in to Replit platform")
            .add_weakness("No transparent AI operations")
            .add_weakness("Limited customization")
            .with_positioning("Rapid prototyping and deployment platform")
    }

    /// Get Claude competitor
    pub fn claude() -> Competitor {
        Competitor::new("Claude (Anthropic)")
            .add_strength("Strong reasoning and analysis")
            .add_strength("Long context window")
            .add_strength("Ethical AI focus")
            .add_strength("Multi-modal capabilities")
            .add_weakness("Not a standalone development environment")
            .add_weakness("Requires integration with other tools")
            .add_weakness("No code execution capability built-in")
            .add_weakness("Limited to API-based interaction")
            .with_positioning("AI assistant for complex reasoning tasks")
    }

    /// Get ChatGPT competitor
    pub fn chatgpt() -> Competitor {
        Competitor::new("ChatGPT (OpenAI)")
            .add_strength("Massive user base")
            .add_strength("GPT Store with plugins")
            .add_strength("Code interpreter plugin available")
            .add_strength("Multi-modal (with Plus subscription)")
            .add_weakness("Not purpose-built for development")
            .add_weakness("Limited autonomous capabilities")
            .add_weakness("No workspace management")
            .add_weakness("Generic use case focus")
            .with_positioning("General-purpose AI assistant")
    }

    /// Get all competitors
    pub fn all(&self) -> &[Competitor] {
        &self.competitors
    }

    /// Find competitor by name
    pub fn find(&self, name: &str) -> Option<&Competitor> {
        self.competitors.iter().find(|c| c.name.to_lowercase() == name.to_lowercase())
    }

    /// Generate competitor summary
    pub fn summary(&self) -> String {
        self.competitors
            .iter()
            .map(|c| c.summary())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// Generate market analysis summary
    pub fn market_analysis(&self) -> String {
        r#"
## Market Analysis

### Positioning Overview

The AI development tools market can be segmented into:

1. **Code Completion Tools** (GitHub Copilot, Cursor)
   - Focus: Autocomplete and inline suggestions
   - Paradigm: Reactive assistance

2. **AI Assistants** (Claude, ChatGPT)
   - Focus: General conversation and reasoning
   - Paradigm: Interactive Q&A

3. **Autonomous Agents** (Replit Agent)
   - Focus: End-to-end project creation
   - Paradigm: Delegated execution

### Chonost's Position

**Project Chonost** positions itself as:
- **Transparent**: Users always know what AI is doing
- **Hybrid**: Combines code completion, assistance, and autonomous capabilities
- **Provider Agnostic**: Not locked to any single AI vendor
- **User-Centric**: Principles-first design with user control

### Competitive Advantages

| Advantage | Chonost | Copilot | Cursor | Replit |
|-----------|---------|---------|--------|--------|
| Transparent Agency | ✓ | ✗ | ✗ | ✗ |
| Provider Agnosticism | ✓ | ✗ | ✗ | ✗ |
| Multi-Modal Workspace | ✓ | ✗ | ✓ | ✓ |
| Code Execution | ✓ | ✗ | ✗ | ✓ |
| User Control | ✓ | Partial | Partial | Limited |
"#.to_string()
    }
}

impl Default for CompetitorCatalog {
    fn default() -> Self {
        Self::new()
    }
}

/// Comparison matrix for competitors
pub struct ComparisonMatrix;

impl ComparisonMatrix {
    /// Generate feature comparison table
    pub fn feature_comparison() -> String {
        r#"
## Feature Comparison Matrix

| Feature | Chonost | Copilot | Cursor | Replit | Claude |
|---------|---------|---------|--------|--------|--------|
| **Code Completion** | ✓ | ✓ | ✓ | ✓ | ✓ |
| **Code Execution** | ✓ | ✗ | ✗ | ✓ | ✗ |
| **Chat Interface** | ✓ | ✓ | ✓ | ✓ | ✓ |
| **File System** | ✓ | ✗ | ✓ | ✓ | ✗ |
| **Multi-Model** | ✓ | ✗ | ✗ | ✗ | ✗ |
| **Transparent Ops** | ✓ | ✗ | ✗ | ✗ | ✗ |
| **Workspace Mgmt** | ✓ | ✗ | ✓ | ✓ | ✗ |
| **RAG/Knowledge** | ✓ | ✗ | ✗ | ✗ | ✓ |
| **Local Models** | ✓ | ✗ | ✗ | ✗ | ✗ |
| **User Control** | High | Medium | Medium | Low | Medium |
"#.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_competitor_catalog() {
        let catalog = CompetitorCatalog::new();
        assert_eq!(catalog.competitors.len(), 5);
    }

    #[test]
    fn test_find_competitor() {
        let catalog = CompetitorCatalog::new();
        let cursor = catalog.find("Cursor AI");
        assert!(cursor.is_some());
        assert_eq!(cursor.unwrap().name, "Cursor AI");
    }

    #[test]
    fn test_cursor_ai_strengths() {
        let cursor = CompetitorCatalog::cursor_ai();
        assert!(cursor.strengths.len() >= 4);
        assert!(cursor.weaknesses.len() >= 4);
    }
}