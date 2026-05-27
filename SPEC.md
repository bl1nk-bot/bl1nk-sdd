# 🏗️ SPEC.md — Technical Specification

## §G. Goals (เป้าหมาย)
ระบบ Agent Runtime ที่มีความปลอดภัยสูง (Sandbox), รองรับการทำงานแบบ Distributed (Workers), และมีระบบจัดการหน่วยความจำ (Memory Management) ที่ซับซ้อน

## §C. Components (ส่วนประกอบหลัก)

### 1. Agent Harness CLI (Rust)
- ทำหน้าที่เป็น Interface หลักในการควบคุมระบบ
- คำสั่ง: `init`, `start`, `stop`, `status`, `run`, `schedule`, `worker`
- ใช้ `clap` สำหรับ argument parsing

### 2. Orchestrator (Rust)
- State Machine: `Idle` → `Planning` → `Executing` → `Done`
- Task Decomposition: แยก Prompt เป็น Subtasks
- Worker Routing: เลือก Worker ตามความเหมาะสมของงาน

### 3. Sandbox Manager (Rust)
- การแยก Process (Isolation)
- จำกัดทรัพยากร (Resource Limits: CPU, Memory)
- File System & Network Isolation

### 4. Memory System (TiDB + SQLite)
- **Global Memory (TiDB)**: เก็บ Tasks, Agents, Schedules, Users
- **Topic-Separated (TiDB)**: Story Bible, Research Notes, Code Reviews
- **Local Memory (SQLite + FTS5)**: Session Cache, Context Cache

### 5. Workers (Python/Rust)
- **Curator**: Search & Research (Exa API)
- **Dream**: Creative Generation (Ollama/LLMs)
- **Code-Agent**: Code Implementation & Debugging

## §I. Invariants (กฎทางเทคนิคที่ห้ามละเมิด)
- [I.1] ทุก Worker ต้องรันภายใต้ Sandbox Isolation เสมอ
- [I.2] การเข้าถึงหน่วยความจำ (Memory Access) ต้องผ่าน SafetyGuard เสมอ
- [I.3] ข้อมูลความลับ (Secrets/API Keys) ต้องไม่ถูก Log หรือเก็บในฐานข้อมูลแบบ Plain Text
- [I.4] ทุกการทำงานของ Agent ต้องมี Trace Log เก็บไว้เสมอ

## §V. Verification (การตรวจสอบ)
- Unit Testing Coverage > 80%
- Integration Testing สำหรับ Orchestrator Flow
- Security Audit สำหรับ Sandbox Manager

---
*Last Updated: {{today}}*
