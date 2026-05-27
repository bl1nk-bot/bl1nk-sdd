//! # Chonost CLI
//!
//! Command-line interface for Project Chonost.

mod commands;
mod output;

use anyhow::Result;
use clap::Parser;

/// CLI argument parser
#[derive(Debug, Parser)]
#[command(
    name = "chonost",
    about = "Project Chonost - AI Development Sandbox",
    long_about = "An integrated AI Development Sandbox that provides transparent, multi-model AI assistance with provider-agnostic architecture.",
    version,
    author
)]
pub struct Cli {
    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Command to execute
    #[command(subcommand)]
    pub command: Commands,
}

/// Available CLI commands
#[derive(Debug, Parser)]
pub enum Commands {
    /// Display executive summary of Project Chonost
    Summary,
    /// Show technical architecture overview
    Architecture,
    /// Detail the three core modules
    Modules,
    /// Explain user personas and use cases
    Personas,
    /// List AI principles and design philosophy
    Principles,
    /// Show competitor landscape analysis
    Competitors,
    /// Generate complete Project Chonost summary report
    All,
    /// Export data as JSON
    Export {
        /// Output file path (stdout if not specified)
        #[arg(short, long)]
        output: Option<String>,
    },
}

impl Cli {
    /// Execute the CLI command
    pub fn run(&self) -> Result<()> {
        match &self.command {
            Commands::Summary => commands::summary(),
            Commands::Architecture => commands::architecture(),
            Commands::Modules => commands::modules(),
            Commands::Personas => commands::personas(),
            Commands::Principles => commands::principles(),
            Commands::Competitors => commands::competitors(),
            Commands::All => commands::all(),
            Commands::Export { output } => commands::export(output.as_deref()),
        }
    }
}

/// Initialize logging for the CLI
pub fn init_logging(verbose: bool) {
    use tracing_subscriber::{fmt, EnvFilter};

    let filter = if verbose {
        EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("debug"))
    } else {
        EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info"))
    };

    fmt()
        .with_env_filter(filter)
        .with_target(true)
        .init();
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    init_logging(cli.verbose);
    cli.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_creation() {
        let cli = Cli::parse_from(["chonost", "summary"]);
        assert!(matches!(cli.command, Commands::Summary));
    }

    #[test]
    fn test_verbose_flag() {
        let cli = Cli::parse_from(["chonost", "-v", "summary"]);
        assert!(cli.verbose);
    }
}
