//! # Chonost CLI Entry Point
//!
//! Main entry point for the Chonost CLI application.
//! Provides both CLI and API server functionality.

use clap::{Parser, Subcommand};
use tracing::{info, error};
use sqlx::mysql::MySqlPoolOptions;
use std::env;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the CLI interface
    Cli,
    /// Run the API server
    Server {
        /// Port to listen on
        #[arg(short, long, default_value = "8080")]
        port: u16,

        /// Host to bind to
        #[arg(short, long, default_value = "127.0.0.1")]
        host: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if it exists
    dotenvy::dotenv().ok();

    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Cli => {
            info!("Starting Chonost CLI");
            chonost_cli::Cli::parse().run()?;
        }
        Commands::Server { port, host } => {
            info!("Starting Chonost API Server on {}:{}", host, port);

            // Database connection
            let database_url = env::var("DATABASE_URL")
                .expect("DATABASE_URL must be set for the server");
            
            info!("Connecting to database...");
            let pool = MySqlPoolOptions::new()
                .max_connections(5)
                .connect(&database_url)
                .await?;
            
            info!("Database connected successfully");

            let app_state = chonost_api::state::AppState::new(pool);
            let router = chonost_api::create_router(std::sync::Arc::new(app_state));

            let addr = format!("{}:{}", host, port);
            let listener = tokio::net::TcpListener::bind(&addr).await?;

            info!("Server listening on {}", addr);
            axum::serve(listener, router).await?;
        }
    }

    Ok(())
}
