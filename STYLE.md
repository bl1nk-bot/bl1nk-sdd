# 🎨 STYLE.md — Code Style Guide

## §1. Programming Languages

### Rust (Core Engine)
- **Indentation**: 4 spaces
- **Line Length**: 100 characters
- **Naming**:
    - Variables/Functions: `snake_case`
    - Types/Structs/Enums: `PascalCase`
    - Constants: `SCREAMING_SNAKE_CASE`
- **Safety**: `unsafe` code must be justified with a `// SAFETY:` comment.
- **Tools**: Must pass `cargo fmt` and `cargo clippy`.

### Python (Workers)
- **Indentation**: 4 spaces
- **Formatting**: Use `black` and `isort`.
- **Typing**: Use Type Hints for all function signatures.

## §2. Documentation Standards
- **Language**: ใช้ภาษาไทยในการอธิบาย "ทำไม (Why)" และ logic ที่ซับซ้อนใน doc comments
- **Format**:
    - Rust: ใช้ `///` สำหรับ doc comments
    - Python: ใช้ Google-style docstrings
- **Clarity**: อธิบาย Error cases และ Invariants ให้ชัดเจน

## §3. Git & Commits
ใช้ [Conventional Commits](https://www.conventionalcommits.org/):
- `feat`: ฟีเจอร์ใหม่
- `fix`: แก้ไขบั๊ก
- `docs`: แก้ไขเอกสาร
- `test`: เพิ่มหรือแก้ไขเทส
- `refactor`: แก้ไขโค้ดโดยไม่เปลี่ยนพฤติกรรม

## §4. Technical Guardrails (บทเรียนทางเทคนิค)

### 4.1 Async & Lifecycle
- **Futurity Check**: ห้ามใช้ `.await` หรือ `?` กับฟังก์ชันที่ส่งคืน `()` หรือไม่ใช่ `Future/Result`
- **Spawn Safety**: การรัน Long-running service (เช่น MCP) ต้องใช้ `tokio::spawn` และจัดการ error ภายใน task เสมอ

### 4.2 Mutability & Locking
- **Lock Precision**: เมื่อใช้ `RwLock` ต้องใช้ `.write().await` เฉพาะเมื่อต้องการแก้ไขข้อมูล (`&mut self`) เท่านั้น หากอ่านอย่างเดียวให้ใช้ `.read().await`
- **Deadlock Prevention**: หลีกเลี่ยงการถือ Lock ค้างไว้ระหว่างรอ I/O หรือการรอ Lock ตัวอื่น

### 4.3 Database Best Practices
- **Runtime Queries**: แนะนำให้ใช้ `sqlx::query` และ `sqlx::query_scalar` (Runtime) แทนแบบ `!` (Macro) เพื่อป้องกันปัญหา `DATABASE_URL` ขาดหายระหว่าง Build ในสภาพแวดล้อมจำกัด
- **Feature Alignment**: ตรวจสอบว่า `Cargo.toml` มีฟีเจอร์ที่จำเป็นครบถ้วน (เช่น `chrono`, `runtime-tokio-rustls`)

## §5. Operational Constraints
- **Zero Warnings**: ห้ามปล่อยให้มี warnings ในตอนท้ายของแต่ละเซสชัน
- **Secrets**: ห้าม Commit secrets หรือ API keys โดยเด็ดขาด (ใช้ `.env` และ `.gitignore`)

---
*Last Updated: {{today}}*
