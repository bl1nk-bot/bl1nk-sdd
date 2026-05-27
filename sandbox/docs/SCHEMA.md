# Sandbox Database Schema (Draft 10.1)

## TiDB Schema (Global Memory)

### Overview
ระบบใช้ TiDB สำหรับเก็บข้อมูลส่วนกลาง (User Work Layer) และการจัดการแพลตฟอร์ม (Platform Layer)

### I. USER LAYER (สิ่งที่ผู้ใช้เป็นเจ้าของ)

#### 1. users & user_accounts
เก็บข้อมูลตัวตนและสิทธิ์การเข้าถึง (API Keys)

#### 2. workspaces
Logical grouping ของงาน (เดิมคือ Projects)

#### 3. agents (User Agents)
บอทที่ผู้ใช้สร้าง/ปรับแต่ง (Persona, Prompt)

#### 4. workflow_executions (Tasks)
ประวัติและผลลัพธ์ของงานที่เอเจนต์ทำ

#### 5. conversations & messages
ประวัติการสื่อสารระหว่างผู้ใช้และเอเจนต์

### II. PLATFORM LAYER (ระบบเบื้องหลังของเรา)

#### 6. platform_workers
ทะเบียนพนักงานหลังบ้าน (Curator, Dream, Orchestrator) สำหรับจัดการ Engine

#### 7. sandbox_instances
การจัดการทรัพยากร (Resource Management) สำหรับแต่ละ Workspace

#### 8. audit_logs
การตรวจสอบย้อนกลับ (System Integrity)

---

## Local Rust DB (SQLite + FTS5)
ใช้สำหรับ Transient State และประสิทธิภาพการค้นหา Context ในระดับเครื่องลูกข่าย (Node)


---

## Local Rust DB (SQLite + FTS5)

### context_entries (External Content)
ใช้สำหรับเก็บข้อมูล Context แยกตาม Project พร้อมระบบค้นหา FTS5

---
*Reference: SQL Migrations for full constraints*
