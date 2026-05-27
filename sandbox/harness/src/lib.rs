//! # Sandbox Agent Harness
//!
//! Core runtime for multi-agent orchestration with memory management,
//! sandbox isolation, and MCP protocol support.
//!
//! ## Based on Chonost Framework
//!
//! Chonost is an integrated AI Development Sandbox designed to provide
//! transparent, multi-model AI assistance with provider-agnostic architecture.
//!
//! ### AI Principles (The Constitution)
//! - Transparent Agency: User retains full control
//! - Low Floor, High Ceiling: Accessible yet powerful
//! - Progressive Disclosure: Reveal complexity as needed
//! - Provider Agnosticism: No vendor lock-in

pub mod cli;
pub mod core;
pub mod memory;
pub mod orchestrator;
pub mod scheduler;
pub mod sandbox;
pub mod mcp;
pub mod config;

// Chonost principles and concepts
pub mod principles;
pub mod chonost_modules;

pub use core::Harness;
pub use memory::{GlobalMemory, AgentMemory, TopicMemory};
pub use orchestrator::Orchestrator;
pub use scheduler::Scheduler;
pub use sandbox::SandboxManager;
pub use mcp::McpServer;
pub use config::AppConfig;

// Re-export Chonost types
pub use principles::{AIPrinciple, Principle};
pub use chonost_modules::{CoreModule, AIModel, UserPersona};