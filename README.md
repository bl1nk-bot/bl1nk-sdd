# 🤖 Sandbox Multi-Agent Playground

ระบบ Agent Runtime ที่เน้นความปลอดภัย ความยืดหยุ่น และความแม่นยำ สร้างด้วย Rust และ Python

## 🌟 Overview
โปรเจกต์นี้ถูกออกแบบมาเพื่อเป็นสนามทดลองสำหรับ AI Agents ที่สามารถทำงานร่วมกันในสภาพแวดล้อมที่ถูกแยกส่วน (Isolated Sandbox) โดยมีระบบ Orchestrator คอยวางแผนและกระจายงานไปยัง Workers ต่างๆ

## 🛠️ Tech Stack
- **Backend Core**: Rust (Harness, Orchestrator, Sandbox Manager)
- **Workers**: Python/Rust (Curator, Dream, Code-Agent)
- **Database**: TiDB (Cloud/Local) + SQLite (Session Cache)
- **Frontend**: LobeChat (Integration)

## 📂 Project Structure
- `chonost/`: Rust Workspace หลัก
- `sandbox/`: Infrastructure และสภาพแวดล้อมการรัน
- `docs/`: รายละเอียดเชิงลึกเพิ่มเติม

## 📖 Documentation
สำหรับผู้พัฒนาและ AI Agents โปรดดูเอกสารหลักดังนี้:
- 🤖 [AGENTS.md](AGENTS.md): ศูนย์กลางคำสั่งสำหรับ AI
- 🏗️ [SPEC.md](SPEC.md): รายละเอียดสถาปัตยกรรมทางเทคนิค
- 🗺️ [PLAN.md](PLAN.md): แผนการพัฒนาและ Roadmap
- 📝 [TODO.md](TODO.md): รายการงานปัจจุบันและสถานะ
- 🎨 [STYLE.md](STYLE.md): แนวทางการเขียนโค้ด
- ⚖️ [REVIEW.md](REVIEW.md): เกณฑ์การตรวจสอบคุณภาพ

## 🚀 Getting Started
(รายละเอียดการติดตั้งจะถูกอัปเดตในภายหลัง หรือดูที่ `sandbox/docs/SETUP.md`)

---
*Created with ❤️ by Human Architect & Gemini CLI*
