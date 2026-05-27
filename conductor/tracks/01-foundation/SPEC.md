# 🏗️ SPEC.md — Track 1: Foundation

## §G. Goals
สร้างรากฐานของระบบ Sandbox Multi-Agent Playground รวมถึง Database Schema, Workspace Structure และ Infrastructure เบื้องต้น

## §C. Scope
- **Database**: TiDB (Global) และ SQLite (Local)
- **Migrations**: SQL Scripts และ Rust Integration
- **Infrastructure**: Docker Compose สำหรับ Local Development
- **CI/CD**: Basic Healthcheck tests

## §I. Invariants
- Schema ต้องตรงตาม Draft 07 ใน `docs/SCHEMA.md`
- การเชื่อมต่อฐานข้อมูลต้องรองรับ Connection Pooling
- ต้องมี Unit Tests สำหรับทุก Migration script
