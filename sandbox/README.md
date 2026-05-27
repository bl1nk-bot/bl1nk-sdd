# Sandbox Multi-Agent Playground

ระบบ Multi-Agent Runtime ภายใน Sandbox พร้อมระบบจัดการ Memory, Worker, Orchestrator, Scheduler, MCP และ Frontend

## 🏗️ Project Structure

```
sandbox/
├── .claude/                 # Claude configuration
├── harness/                 # Rust CLI & Core (Agent Harness)
│   ├── src/
│   │   ├── cli/            # CLI commands
│   │   ├── core/           # Core harness logic
│   │   ├── orchestrator/   # Task orchestration
│   │   ├── scheduler/      # Cron scheduler
│   │   ├── memory/         # Global & Agent memory
│   │   ├── sandbox/        # Process isolation
│   │   └── mcp/            # MCP server
│   └── Cargo.toml
├── workers/                 # Python Worker Agents
│   ├── curator/            # Web research agent (Exa)
│   ├── dream/              # Creative ideation (Ollama)
│   ├── writer/             # Content writing (Ollama)
│   ├── editor/             # Grammar & consistency (Ollama)
│   └── code-agent/         # Rust code agent (Kilo Gateway)
├── frontend/
│   ├── lobe-chat/          # LobeChat integration
│   └── kanban/             # Kanban board UI
├── infrastructure/
│   ├── docker-compose.yml  # TiDB, R2, Ollama
│   └── scripts/            # Setup scripts
├── docs/                   # Documentation
├── tests/                  # Integration tests
└── CLAUDE.md              # Claude instructions
```

## 🚀 Quick Start

```bash
# Setup
./scripts/setup.sh

# Run harness
cargo run --bin harness -- start

# Run CLI
cargo run --bin sandbox-cli -- run "write a novel chapter"
```

## 📋 Phase 1 Todo List

### 1. 🏗️ Project Setup & Infrastructure
- [x] Git repository structure
- [ ] .gitignore, .editorconfig, rust-toolchain.toml
- [ ] Rust workspace setup
- [ ] Python venvs
- [ ] Docker Compose
- [ ] Unit tests

### 2. 🗄️ Database Schema
- [ ] TiDB Schema (tasks, agents, schedules)
- [ ] Local Rust DB (SQLite + FTS5)
- [ ] Migration scripts

### 3. 🦀 CLI Framework
- [ ] CLI argument parsing
- [ ] Commands: init, start, stop, status, run, schedule, worker

### 4. 🧠 Agent Harness Core
- [ ] ContextManager
- [ ] ToolRouter
- [ ] SafetyGuard
- [ ] Scheduler

### 5. 🧩 Orchestrator
- [ ] State machine
- [ ] TaskDecomposer
- [ ] WorkerRouter
- [ ] ResultAggregator

### 6. 🧪 Sandbox Manager
- [ ] Process isolation
- [ ] Resource limits
- [ ] File system isolation

### 7. 🌐 MCP Server
- [ ] JSON-RPC handlers
- [ ] Tool registration
- [ ] Webhook endpoints

### 8. 👷 Workers
- [ ] Curator (Python)
- [ ] Dream (Python)
- [ ] Writer (Python)
- [ ] Editor (Python)
- [ ] Code Agent (Rust)

## 📚 Documentation

- [CLAUDE.md](.claude/CLAUDE.md) - Claude configuration
- [docs/SETUP.md](docs/SETUP.md) - Setup instructions
- [docs/SCHEMA.md](docs/SCHEMA.md) - Database schema
- [docs/CLI.md](docs/CLI.md) - CLI reference
- [docs/HARNESS.md](docs/HARNESS.md) - Harness architecture
- [docs/ORCHESTRATOR.md](docs/ORCHESTRATOR.md) - Orchestrator design
- [docs/MEMORY.md](docs/MEMORY.md) - Memory system
- [docs/WORKERS.md](docs/WORKERS.md) - Worker agents
- [docs/MCP_SERVER.md](docs/MCP_SERVER.md) - MCP protocol

## 🔧 Tech Stack

- **Rust**: Harness, CLI, Code Agent
- **Python**: Curator, Dream, Writer, Editor
- **TiDB**: Global memory (tasks, agents, schedules)
- **SQLite + FTS5**: Local agent memory
- **Ollama**: Local LLM inference
- **Exa**: Web search
- **Kilo Gateway**: Code generation
- **LobeChat**: Frontend UI

## 📄 License

MIT