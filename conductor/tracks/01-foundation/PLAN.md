# 🗺️ PLAN.md — Track 1: Implementation Plan

## §T. Tasks

### 1. Database Migrations
- [ ] Create SQL migration files for TiDB (Global Memory)
- [ ] Create SQLite initialization logic for Local Memory
- [ ] Implement `sqlx` or `rusqlite` setup in Harness
- [ ] Verify schema against `docs/SCHEMA.md`

### 2. Infrastructure Setup
- [ ] Create `docker-compose.yml` for TiDB, R2 emulator, and Ollama
- [ ] Set up Python virtual environments for workers
- [ ] Implement healthcheck unit tests for all services

### 3. Core Initialization
- [ ] Fix missing `chonost_modules` error in `harness/src/lib.rs`
- [ ] Implement `init` command in CLI to initialize DB and config
- [ ] Verify Phase 1 completion via integration tests
