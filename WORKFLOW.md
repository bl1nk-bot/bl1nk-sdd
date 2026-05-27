# 🔄 WORKFLOW.md — Development Workflow

## §1. Task Workflow
ทุกงานย่อย (Task) ต้องผ่านกระบวนการดังนี้:

### 1. Research & Analysis
- ทำความเข้าใจ SPEC และผลกระทบที่มีต่อส่วนอื่น
- ตรวจสอบโค้ดปัจจุบันที่เกี่ยวข้อง

### 2. Test-Driven Development (TDD)
- เขียน Unit Test หรือ Integration Test เพื่อระบุพฤติกรรมที่ต้องการ
- รันเทสและยืนยันว่าเทสพัง (Red)

### 3. Implementation
- เขียนโค้ดเพื่อทำให้เทสผ่าน (Green)
- แก้ไขจนกว่าจะไม่มี Compiler Warnings หรือ Lint Errors

### 4. Verification & Refactoring
- รันเทสทั้งหมดเพื่อให้แน่ใจว่าไม่มี Regression
- ปรับปรุงโค้ดให้สะอาดและเป็นไปตาม STYLE.md (Refactor)

### 5. Finalizing & Commit
- อัปเดตสถานะใน `PLAN.md` และ `TODO.md`
- Commit งานด้วย Conventional Commits

## §2. Human-in-the-loop (HITL)
- หากพบปัญหาที่ซับซ้อน หรือต้องตัดสินใจเชิงสถาปัตยกรรม ต้องใช้ `ask_user` ทันที
- การเปลี่ยนแปลงที่กระทบต่อความปลอดภัย (Sandbox/Isolation) ต้องมีการยืนยันจากผู้ใช้

---
*Last Updated: {{today}}*
