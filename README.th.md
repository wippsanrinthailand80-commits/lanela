# lanela (ภาษาไทย)

[English README](README.md) — ฉบับเต็มของเอกสารนี้ดูที่ README ภาษาอังกฤษ

เกมเอนจินโมดูลาร์เขียนด้วย Rust พร้อม C ABI สำหรับขับเคลื่อนจาก C++ ใช้
software renderer จึงรันได้ทุกที่ รวมถึงเครื่อง headless ที่ไม่มี GPU

**นามสกุลไฟล์:** `.lnl` (ไฟล์ฉาก/scene)

## ที่มาของโปรเจกต์

lanela ถูกสร้างขึ้นโดยใช้ AI ช่วยคิดและพัฒนา — โปรดตั้งความคาดหวังตามนั้น
ครับ นี่เป็นเอนจินทดลองขนาดเล็ก (indie) ระบบต่าง ๆ ถูกทำให้เรียบง่าย
(software rendering, CPU ray tracing, bitmap font ขนาดเล็ก) ไม่ใช่เครื่องมือ
ระดับโปรดักชัน AAA

## การรองรับภาษาไทย

ภาษาไทยรองรับใน **เวอร์ชันล่าสุด** ครับ:

- เอกสารภาษาไทย (ไฟล์นี้)
- ข้อความไทยแบบ UTF-8 ใช้ได้ตลอดทั้งระบบ — ในไฟล์ฉาก `.lnl`
  (ชื่อออบเจ็กต์, tag), บทไดอะล็อก (`.dlg`) และผ่าน C ABI
  ใส่ชื่อภาษาไทย เช่น ผู้เล่น, ร้านกาแฟ, สวัสดีครับ ได้โดยตรง
- ฟอนต์ UI ในตัวรองรับตัวอักษรละติน A–Z / 0–9 (5×7) และภาษาไทยครบชุด
  (พยัญชนะ สระ วรรณยุกต์ ตัวเลขไทย — glyph ขนาด 9×12 สร้างจากฟอนต์ Loma)
  ข้อความไทยจึงแสดงผลใน label, ปุ่ม และกล่องไดอะล็อกได้เลย

## มีอะไรบ้าง

| Crate | หน้าที่ |
|---|---|
| `lanela-math` | เวกเตอร์/เมทริกซ์/สี/เร็กต์ |
| `lanela-core` | เกมลูป, เวลา, อินพุต (รวม analog stick), เอนทิตี/คอมโพเนนต์ |
| `lanela-render` | Framebuffer, texture (โหลด PNG), raster 2D, ray tracing (CPU), upscaling แบบ FSR |
| `lanela-2d` | กล้อง 2D, sprite/texture, text, tilemap |
| `lanela-3d` | กล้อง 3D, mesh (สร้างในโค้ดและ import OBJ), material, light |
| `lanela-ui` | Canvas, widget (ปุ่ม/checkbox/slider/text input/analog stick), layout, ฟอนต์ |
| `lanela-dialog` | ระบบไดอะล็อกสำหรับ visual novel: สคริปต์ `.dlg`, ตัวพิมพ์ดีด, ตัวเลือก, backlog |
| `lanela-scene` | พาร์ส/เขียนไฟล์ `.lnl` และ runtime |
| `lanela-audio` | สังเคราะห์เสียง, โหลด/เล่น WAV, mixer แบบ loop |
| `lanela-app` | Runner, headless/windowed (winit + softbuffer), export PNG |
| `lanela-capi` | C ABI สำหรับ C/C++ |

## เกมที่มีให้เล่น

| เกม | แพ็กเกจ | วิธีเล่น |
|---|---|---|
| 2D Demo | `lanela-2d-demo` | ลูกบอลเด้ง + UI widget |
| 3D Demo | `lanela-3d-demo` | โมเดล 3D (สร้างในโค้ด + import OBJ) |
| Scene Demo | `lanela-scene-demo` | ด่านจากไฟล์ `.lnl` + เสียงสังเคราะห์ |
| Snake | `lanela-snake-demo` | ลูกศร/WASD, `P` หยุด, `Space` เริ่มใหม่, analog stick |
| Breakout | `lanela-breakout-demo` | เมาส์/ลูกศร, `Space` ยิงบอล, `P` หยุด |
| Visual Novel | `lanela-visual-novel-demo` | `Space`/คลิก ไปต่อ, `1`-`3` เลือกตัวเลือก, `B` ดู backlog |
| Ray Trace | `lanela-raytrace-demo` | ฉาก ray tracing + FSR upscale |

เล่นแบบหน้าต่างจริงบนเดสก์ท็อป:

```bash
LANELA_WINDOWED=1 cargo run -p lanela-snake-demo --features windowed
```

## เริ่มต้นใช้งาน

```bash
cargo build
cargo test --workspace
cargo run -p lanela-2d-demo
cargo run -p lanela-3d-demo
cargo run -p lanela-scene-demo
cargo run -p lanela-snake-demo
cargo run -p lanela-breakout-demo
cargo run -p lanela-visual-novel-demo
cargo run -p lanela-raytrace-demo
```

เกมเขียนเฟรมลงไดเรกทอรี `out/` แบบสัมพัทธ์ของ working directory ปัจจุบัน
และพิมพ์ error ออก stderr (exit 1) หากเขียนไฟล์ไม่สำเร็จ

build ทุกเกมทุกแพลตฟอร์ม (Linux `.deb`, Windows `.exe`, Android APK, macOS/iOS ผ่านสคริปต์/workflow):

```bash
./scripts/build-games.sh
```

## ไฟล์ `.lnl`

คุณสมบัติที่กำหนดไว้ตายตัว: `position`, `rotation`, `scale`, `sprite`,
`mesh`, `material`, `visible`, `tag` (หลายอันได้) และ `color`
ดูตัวอย่างและรายละเอียดทั้งหมดใน README ภาษาอังกฤษ

## ลิขสิทธิ์และการอ้างอิง

lanela เผยแพร่ภายใต้ **MIT License** (ดู [LICENSE](LICENSE)) — ใครก็ตาม
สามารถนำไปใช้ คัดลอก แก้ไข และแจกจ่ายต่อได้อย่างอิสระ รวมถึงในงานเชิงพาณิชย์

ข้อกำหนดจากโปรเจกต์: **ใครก็ตามที่ดัดแปลงหรือแจกจ่าย lanela ต้องระบุไว้
ใน README ของตัวเองว่าโปรเจกต์นั้นพัฒนามาจาก Lanela** (เช่น “Based on
Lanela”) เนื่องจากเราวางแผนจะนำไปเผยแพร่บน Xbox จึงจำเป็นต้องระบุที่มา
ให้ชัดเจนและตรวจสอบได้ โปรดเก็บประกาศลิขสิทธิ์ MIT ของ repo นี้ไว้ และ
เพิ่มข้อความ based on Lanela ใน README ของโปรเจกต์คุณด้วย
