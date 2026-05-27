# 🤖 AGENTS.md — Central AI Instruction Hub

## §1. Mission & Context
โปรเจกต์ **Sandbox Multi-Agent Playground** คือระบบ Agent Runtime ที่เน้นความปลอดภัย (Isolated Sandbox), ความยืดหยุ่น (Multi-Worker), และความแม่นยำ (Test-Driven Development) โดยมีเป้าหมายเพื่อสร้างสภาพแวดล้อมที่ AI Agents สามารถทำงานร่วมกัน วางแผน และดำเนินงานได้อย่างมีประสิทธิภาพ

## §2. Context Management & Navigation
| File | Role | Read Frequency | Write Frequency |
| :--- | :--- | :--- | :--- |
| **AGENTS.md** | Central Hub / Operational Rules | Every Session Start | Rarely (Policy changes) |
| **SPEC.md** | Technical Architecture / Invariants | When Designing/Implementing | When Architecture changes |
| **PLAN.md** | Roadmap / Phase Milestones | Phase Transitions | When Planning |
| **TODO.md** | Active Tasks / Progress | Every Turn Start | Every Task Completion |
| **STYLE.md** | Coding Standards / Formatting | During Code Generation | Rarely |
| **WORKFLOW.md** | Development Workflow | Every Task Start | Rarely |
| **REVIEW.md** | Quality Gates / Severity | Before PR/Finalizing | Rarely |

## §3. Operational Mandates
1. **Zero Warnings Policy**: ทุกการเปลี่ยนแปลงต้องไม่มี Rust warnings หรือ Lint errors
2. **TDD (Test-Driven Development)**: ต้องเขียน Test ก่อน Implementation เสมอ
3. **Hub-and-Stub**: เอเจนต์ต้องอ้างอิงไฟล์คำสั่งผ่าน `AGENTS.md` เท่านั้น
4. **Thai Language**: การสื่อสารและการอธิบายโค้ดที่สำคัญให้ใช้ภาษาไทย

## §4. Links to Domain Instructions
- 🏗️ [Technical Specification](@SPEC.md)
- 🗺️ [Development Plan](@PLAN.md)
- 🔄 [Development Workflow](@WORKFLOW.md)
- 📝 [Current Tasks](@TODO.md)
- 🎨 [Code Style Guide](@STYLE.md)
- ⚖️ [Quality Review Gates](@REVIEW.md)

---
*Last Updated: {{today}}*
