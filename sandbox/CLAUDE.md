# Sandbox Multi-Agent Playground - Claude Configuration

## Project Overview

Sandbox is a multi-agent runtime system with CLI for managing agents, memory, orchestrator, scheduler, MCP server, and frontend integration.

## Tech Stack

- **Rust**: Harness CLI, Core runtime, Code Agent
- **Python**: Worker agents (Curator, Dream, Writer, Editor)
- **TiDB**: Global memory (tasks, agents, schedules)
- **SQLite + FTS5**: Local agent memory
- **Ollama**: Local LLM inference
- **Exa**: Web search
- **Kilo Gateway**: Code generation
- **LobeChat**: Frontend UI

## Directory Structure

```
sandbox/
├── harness/              # Rust CLI & Core
│   └── src/
│       ├── bin/          # Binary entry points
│       │   ├── harness.rs   # Harness runtime
│       │   └── cli.rs       # CLI commands
│       ├── core/         # Harness core
│       ├── memory/        # Global & Agent memory
│       ├── orchestrator/ # Task orchestration
│       ├── scheduler/    # Cron scheduler
│       ├── sandbox/       # Process isolation
│       └── mcp/          # MCP server
├── workers/              # Python Workers
│   ├── curator/          # Web research (Exa)
│   ├── dream/            # Creative ideation (Ollama)
│   ├── writer/           # Content writing (Ollama)
│   ├── editor/           # Grammar & consistency (Ollama)
│   └── code-agent/       # Rust code agent
├── infrastructure/       # Docker, scripts
├── docs/                 # Documentation
└── frontend/             # LobeChat, Kanban
```

## Coding Standards

### Rust

- Use `anyhow` for error handling
- Use `serde` for serialization
- Use `tokio` for async runtime
- Follow Rust idioms and best practices
- Add doc comments for public API
- Implement Debug and Display for data structures

### Python

- Use type hints
- Follow PEP 8
- Use async/await for I/O operations
- Add docstrings for functions
- Use FastAPI for API servers

### Testing

- Unit tests for core logic
- Integration tests for workflows
- Use `cargo test` for Rust
- Use `pytest` for Python

## Commands

```bash
# Build
cargo build

# Test
cargo test

# Run harness
cargo run --bin harness -- start

# Run CLI
cargo run --bin sandbox-cli -- run "write a novel chapter"

# Docker Compose
docker-compose -f infrastructure/docker-compose.yml up -d
```

## Environment Variables

```bash
# Database
DATABASE_URL=tidb://root:@tidb:4000/sandbox

# Ollama
OLLAMA_BASE_URL=http://localhost:11434

# Exa
EXA_API_KEY=your_key_here

# R2/MinIO
R2_ENDPOINT=http://localhost:9000
R2_ACCESS_KEY=sandbox
R2_SECRET_KEY=sandbox123

# Kilo Gateway
KILO_GATEWAY_URL=http://localhost:8081
```

## Key Files

- `CLAUDE.md` - This file
- `Cargo.toml` - Rust workspace
- `infrastructure/docker-compose.yml` - Services
- `docs/SCHEMA.md` - Database schema