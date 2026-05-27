📋 Phase 1: Todo List — Sandbox Multi-Agent Playground

🎯 เป้าหมาย

สร้าง CLI สำหรับใช้งานระบบ Agent Runtime ภายใน Sandbox พร้อมระบบจัดการ Memory, Worker, Orchestrator, Scheduler, MCP, Webhook และ Frontend (LobeChat + Kanban) โดยทุกฟีเจอร์ผ่านกระบวนการ Test-Driven Development และมีเอกสารสมบูรณ์

---

1. 🏗️ Project Setup & Infrastructure

· 1.1 สร้าง Git repository พร้อม structure ตาม CLAUDE.md
· 1.2 เพิ่ม .gitignore, .editorconfig, rust-toolchain.toml
· 1.3 ตั้งค่า Rust workspace (members: harness, workers/code-agent)
· 1.4 สร้าง Python virtual environments สำหรับ Curator, Dream, Writer, Editor
· 1.5 ตั้งค่า Docker Compose สำหรับ local dev (TiDB, R2 emulator, Ollama)
· 1.6 เขียน unit test สำหรับ healthcheck ของ services ทั้งหมด
· 1.7 อัปเดต README.md และ docs/SETUP.md

2. 🗄️ Database Schema & Migration (Draft 07)

· 2.1 ออกแบบ TiDB Schema สำหรับ tasks, agents, schedules, users (Global Memory)
· 2.2 ออกแบบ TiDB Schema สำหรับ story_bible, research_notes, code_reviews (Topic-Separated)
· 2.3 ออกแบบ Local Rust DB Schema (SQLite + FTS5) สำหรับ agent_sessions, context_cache
· 2.4 เขียน unit tests สำหรับ schema validation (Rust: cargo test, Python: pytest)
· 2.5 สร้าง Migration Scripts (TiDB: SQL files, Local DB: Rust embedded migrations)
· 2.6 Integrate sqlx หรือ diesel ใน Harness สำหรับ TiDB connection
· 2.7 Integrate rusqlite สำหรับ Local DB
· 2.8 อัปเดต docs/SCHEMA.md

3. 🦀 CLI Framework (Agent Harness CLI)

· 3.1 เขียน tests สำหรับ CLI argument parsing (clap derive)
· 3.2 Implement CLI commands: init, start, stop, status, run, schedule, worker
· 3.3 Implement init – สร้าง config file, initialize DB
· 3.4 Implement start – launch Harness, Orchestrator, MCP server
· 3.5 Implement stop – graceful shutdown
· 3.6 Implement status – query running agents, tasks, memory stats
· 3.7 Implement run – execute a task via Orchestrator (input prompt, output result)
· 3.8 Implement schedule – add/list/remove scheduled tasks
· 3.9 Implement worker – manage worker lifecycle (start/stop specific worker)
· 3.10 อัปเดต docs/CLI.md

4. 🧠 Agent Harness Core

· 4.1 เขียน unit tests สำหรับ Harness::new, start, stop
· 4.2 Implement ContextManager พร้อม Progressive Disclosure logic
· 4.3 Implement ToolRouter (register tools: Exa, Ollama, Kilo Gateway, Kunbun)
· 4.4 Implement SafetyGuard (permission checks, input sanitization)
· 4.5 Implement Scheduler พร้อม cron parser และ job queue (app-owned & user-owned)
· 4.6 เขียน integration tests สำหรับ Harness lifecycle
· 4.7 อัปเดต docs/HARNESS.md

5. 🧩 Orchestrator

· 5.1 เขียน unit tests สำหรับ state machine transitions
· 5.2 Implement Orchestrator state machine (Idle → Planning → Executing → Done)
· 5.3 Implement TaskDecomposer – แยก prompt เป็น subtasks ด้วย rule-based + LLM (Ollama)
· 5.4 Implement WorkerRouter – เลือก worker ตาม subtask type
· 5.5 Implement ResultAggregator – รวมผลลัพธ์จากหลาย worker
· 5.6 เชื่อมต่อ Orchestrator เข้ากับ CLI และ Scheduler
· 5.7 เขียน integration tests สำหรับ Orchestrator + Workers (mock)
· 5.8 อัปเดต docs/ORCHESTRATOR.md

6. 🧪 Sandbox Manager

· 6.1 เขียน unit tests สำหรับ Sandbox creation/teardown
· 6.2 Implement SandboxManager สำหรับสร้าง isolated process (Rust std::process::Command)
· 6.3 เพิ่ม Resource Limits (CPU time, memory, file descriptors) ด้วย cgroups หรือ rlimit
· 6.4 Implement File System Isolation (chroot หรือ temp dir per worker)
· 6.5 Implement Network Isolation (optional, allowlist โดเมนที่จำเป็น)
· 6.6 เขียน integration tests – worker crash ต้องไม่กระทบ Harness
· 6.7 อัปเดต docs/SANDBOX.md

7. 🌐 MCP Server & Webhook

· 7.1 เขียน unit tests สำหรับ MCP JSON-RPC handlers
· 7.2 Implement MCP server ด้วย axum (Rust) รองรับ tools/list, tools/call
· 7.3 Implement Tool registration API (ลงทะเบียน tools จาก workers)
· 7.4 Implement Webhook endpoint (POST /webhook/:source) สำหรับ external triggers
· 7.5 เชื่อมต่อ Webhook → Orchestrator (สร้าง task จาก payload)
· 7.6 เขียน integration tests สำหรับ MCP server + Worker invocation
· 7.7 อัปเดต docs/MCP_SERVER.md

8. 👷 Worker Implementation

8.1 Curator (Python)

· 8.1.1 เขียน unit tests สำหรับ Curator logic (mocked Exa)
· 8.1.2 Implement MCP client listener (รับ request จาก Harness)
· 8.1.3 Implement Exa API client (search, summarize)
· 8.1.4 Implement result formatting และ response กลับ Harness
· 8.1.5 Integrate กับ Local DB (เก็บประวัติการค้นคว้า)

8.2 Dream (Python)

· 8.2.1 เขียน unit tests สำหรับ Dream logic (mocked Ollama)
· 8.2.2 Implement MCP client listener
· 8.2.3 Implement Ollama API client (generate creative text)
· 8.2.4 Implement prompt templates สำหรับ ideation
· 8.2.5 Integrate กับ R2 (บันทึก generated assets)

8.3 Writer (Python)

· 8.3.1 เขียน unit tests สำหรับ Writer logic
· 8.3.2 Implement MCP client listener
· 8.3.3 Implement Ollama API client พร้อม controlled generation parameters
· 8.3.4 Implement Lobe Editor bridge (ส่ง content กลับไปยัง frontend)
· 8.3.5 Integrate กับ TiDB (อ่าน Story Bible) และ R2 (บันทึก drafts)

8.4 Editor (Python)

· 8.4.1 เขียน unit tests สำหรับ Editor logic
· 8.4.2 Implement MCP client listener
· 8.4.3 Implement Ollama API client สำหรับ grammar/style checking
· 8.4.4 Implement consistency checker (เทียบกับ Story Bible ใน TiDB)
· 8.4.5 Integrate กับ Lobe Editor bridge (ส่ง suggestions)

8.5 Code Agent (Rust)

· 8.5.1 เขียน unit tests สำหรับ Code Agent
· 8.5.2 Implement MCP client listener ใน Rust
· 8.5.3 Implement Kilo Gateway client (code generation/refactoring)
· 8.5.4 Implement Sandbox execution wrapper (รันโค้ดที่สร้างใน isolation)
· 8.5.5 Integrate กับ TiDB (track code changes)
· 8.6 อัปเดต docs/WORKERS.md

9. 🧠 Memory & Context Integration

· 9.1 เขียน unit tests สำหรับ GlobalMemory trait
· 9.2 Implement GlobalMemory สำหรับ TiDB (read/write tasks, agents)
· 9.3 Implement AgentMemory สำหรับ Local Rust DB (session, context cache)
· 9.4 Implement TopicMemory สำหรับแยก context ตาม topic (novel, research, coding)
· 9.5 Implement Progressive Disclosure ใน ContextManager (ดึงข้อมูลตามลำดับ)
· 9.6 Implement context compression (token reduction) สำหรับ Local DB
· 9.7 เขียน integration tests สำหรับ Memory + Workers
· 9.8 อัปเดต docs/MEMORY.md

10. 🔧 Tools Integration

· 10.1 ตั้งค่า Exa API key และเขียน client wrapper (Rust + Python)
· 10.2 ตั้งค่า Ollama instance และเขียน client wrapper
· 10.3 ตั้งค่า Kilo Gateway และเขียน client wrapper
· 10.4 ตั้งค่า R2 bucket และเขียน S3-compatible client
· 10.5 เขียน integration tests สำหรับ tool connectivity
· 10.6 อัปเดต docs/TOOLS.md

11. 🎨 Frontend (LobeChat + Kanban)

· 11.1 Clone และตั้งค่า LobeChat ใน frontend/lobe-chat/
· 11.2 Integrate Lobe UI, Lobe Editor, Lobe Icon, shadcn ตามธีมของแบรนด์
· 11.3 Implement Kanban Board UI (frontend/kanban/) สำหรับจัดการ Wave/Tasks
· 11.4 Implement User-owned Schedule UI (frontend/schedules/) สำหรับตั้งเวลา
· 11.5 เชื่อมต่อ LobeChat กับ Harness MCP server (WebSocket/HTTP)
· 11.6 Implement LobeChat plugin หรือ custom action เพื่อส่ง prompt ไปยัง Orchestrator
· 11.7 Implement real-time task status update ใน Kanban ผ่าน MCP events
· 11.8 Implement Lobe Editor integration: แสดงผล content จาก Writer/Editor
· 11.9 เขียน unit tests สำหรับ React components (vitest)
· 11.10 เขียน E2E tests สำหรับ user workflow (playwright)
· 11.11 อัปเดต docs/FRONTEND.md

12. 🚀 Integration & E2E Testing

· 12.1 สร้าง integration test scenario: CLI run "write a novel chapter" → full pipeline
· 12.2 สร้าง E2E test scenario: LobeChat → Kanban → task complete → review
· 12.3 สร้าง E2E test scenario: User-owned schedule → trigger → result notification
· 12.4 สร้าง stress test: รันหลาย worker พร้อมกัน (Swarming)
· 12.5 วัด performance metrics (task throughput, latency, memory usage)
· 12.6 อัปเดต docs/E2E_GUIDE.md

13. ⚙️ CI/CD Pipeline

· 13.1 สร้าง GitHub Actions workflow สำหรับ Rust (build, test, lint)
· 13.2 สร้าง workflow สำหรับ Python workers (pytest, lint)
· 13.3 สร้าง workflow สำหรับ Frontend (vitest, eslint, build)
· 13.4 เพิ่ม Coverage report (codecov)
· 13.5 เพิ่ม Docker build และ push to registry
· 13.6 อัปเดต docs/CI_CD.md

14. 📚 Documentation & Release

· 14.1 Review และปรับปรุง CLAUDE.md, STYLE.md, AGENT_SURFACE.md ให้ตรงกับ implementation
· 14.2 เขียน CONTRIBUTING.md
· 14.3 เขียน CHANGELOG.md สำหรับ Draft 07
· 14.4 สร้าง API reference จาก doc comments (cargo doc, sphinx)
· 14.5 Tag release v0.7.0-draft และ push to main branch
· 14.6 Deploy staging environment บน Modal.com (หรือ local server)