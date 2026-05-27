# ⚖️ REVIEW.md — Quality Review Gates

## §S. Severity Levels (ระดับความรุนแรง)

### 🔴 S1: Critical (Blocker)
- ระบบ Crash หรือเกิด Panic ใน Production flow
- ช่องโหว่ความปลอดภัยร้ายแรง (เช่น Command Injection ใน Sandbox)
- ข้อมูลสูญหายหรือเสียหาย (Data Integrity Loss)
- Build หรือ Tests พัง

### 🟡 S2: Major
- ฟีเจอร์หลักทำงานไม่ตรงตาม SPEC
- ประสิทธิภาพลดลงอย่างเห็นได้ชัด (Performance Regression)
- Memory Leak หรือทรัพยากรถูกใช้เกินขอบเขต
- ละเมิดกฎ Invariants ใน SPEC.md

### 🔵 S3: Minor (Quality)
- โค้ดอ่านยาก หรือไม่เป็นไปตาม STYLE.md
- ขาด Unit Tests ในส่วนที่สำคัญ
- Documentation ล้าสมัยหรือไม่ชัดเจน
- มี Warning จาก Compiler หรือ Lint

## §G. Quality Gates (เกณฑ์การผ่าน)
1. **[G.1] Code Safety**: ต้องผ่านการตรวจสอบ `cargo clippy` และไม่มี `unsafe` code โดยไม่จำเป็น
2. **[G.2] Test Coverage**: โค้ดใหม่ต้องมีเทสครอบคลุม (อย่างน้อย 80% coverage สำหรับ business logic)
3. **[G.3] Documentation**: ทุก Public API และฟังก์ชันสำคัญต้องมี doc comment (ภาษาไทย/อังกฤษ)
4. **[G.4] Sandbox Integrity**: การเปลี่ยนแปลงในส่วน Isolation ต้องผ่านการ Review จาก "Human Architect" เสมอ

---
*Last Updated: {{today}}*
