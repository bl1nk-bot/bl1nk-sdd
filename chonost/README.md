# Project Chonost

A comprehensive Rust implementation summarizing Project Chonost - an integrated AI Development Sandbox.

## Overview

Project Chonost is an AI Development Sandbox designed to provide transparent, multi-model AI assistance with provider-agnostic architecture. This Rust implementation provides both CLI and API interfaces to explore and understand the project.

## Architecture

The project follows a monorepo structure with the following crates:

```
chonost/
├── Cargo.toml (workspace)
├── crates/
│   ├── chonost-core/        # Data structures and business logic
│   ├── chonost-cli/         # CLI application using clap
│   ├── chonost-api/         # Axum web server
│   └── chonost-competitor/  # Competitor analysis module
└── src/
    └── main.rs              # Entry point
```

## Key Components

### Core Data Structures

- **AIModel**: Support for multiple AI models (GPT-4, Claude, Llama, Phi, Router AI)
- **CoreModule**: Three core modules (All-Seeing Eye, Forge, Living Dictionary)
- **UserPersona**: Three user types (Novelist, Researcher, World-Builder)
- **AIPrinciple**: Four governing principles

### AI Principles

1. **Transparent Agency**: User retains full control with explicit approval requirements
2. **Low Floor, High Ceiling**: Accessible to novices, powerful for experts
3. **Progressive Disclosure**: Complexity revealed as needed
4. **Provider Agnosticism**: No vendor lock-in

## Building

### Prerequisites

- Rust 1.75 or later
- Cargo

### Build Commands

```bash
# Build all crates
cargo build

# Build release version
cargo build --release

# Run tests
cargo test

# Run clippy for linting
cargo clippy
```

## Usage

### CLI

```bash
# Show executive summary
cargo run -- summary

# Show architecture
cargo run -- architecture

# Show core modules
cargo run -- modules

# Show user personas
cargo run -- personas

# Show AI principles
cargo run -- principles

# Show competitor analysis
cargo run -- competitors

# Generate complete report
cargo run -- all

# Export as JSON
cargo run -- export

# Help
cargo run -- --help
```

### API Server

```bash
# Run the API server (default port 8080)
cargo run -- server

# Run on custom port
cargo run -- server --port 3000

# Run on custom host
cargo run -- server --host 0.0.0.0
```

### API Endpoints

| Endpoint | Description |
|----------|-------------|
| `GET /` | Health check |
| `GET /api/summary` | Executive summary |
| `GET /api/architecture` | Architecture details |
| `GET /api/modules` | Core modules |
| `GET /api/personas` | User personas |
| `GET /api/principles` | AI principles |
| `GET /api/competitors` | Competitor analysis |
| `GET /api/all` | Complete summary |
| `GET /health` | Server health |

## Project Structure

### chonost-core

Core data structures and business logic:

- `lib.rs` - Main library entry point
- `models.rs` - AI models, personas, modules, competitors
- `principles.rs` - AI governing principles
- `architecture.rs` - Technical architecture
- `modules.rs` - Module definitions

### chonost-cli

Command-line interface:

- `main.rs` - CLI argument parsing
- `commands.rs` - Command implementations
- `output.rs` - Output formatting

### chonost-api

REST API server:

- `lib.rs` - Router and server setup
- `handlers.rs` - HTTP request handlers
- `state.rs` - Application state management

### chonost-competitor

Competitor analysis:

- `lib.rs` - Main entry point
- `competitors.rs` - Competitor catalog
- `comparison.rs` - Feature comparison utilities

## Testing

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p chonost-core

# Run with output
cargo test -- --nocapture
```

## License

MIT OR Apache-2.0