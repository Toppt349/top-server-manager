# คู่มือส่งต่องาน (อัปเดต 14 ธ.ค. 2026)

สำหรับเจ้าของโปรเจกต์ หรือผู้ช่วย AI ที่มารับงานต่อ

## สถานะ

- เวอร์ชันที่ปล่อยแล้ว: **2.0.8**
- บน `main` มีการแก้ความปลอดภัยและระบบอัปเดตที่ **ยังไม่ได้ปล่อย** (ดูหัวข้อ Unreleased ใน `CHANGELOG.md`)
- เวอร์ชันถัดไป: **2.0.9**

## โครงสร้าง

| ที่ | หน้าที่ |
|---|---|
| `crates/tsm-core` | ตัวเครื่องยนต์: เว็บเซิร์ฟเวอร์ ฐานข้อมูล การแชร์ออนไลน์ |
| `crates/tsm-cli` | สั่งงานจาก command line |
| `src-tauri` | หน้าต่างแอป และคำสั่งที่หน้าจอเรียกใช้ |
| `src` | หน้าจอ (React) |
| `scripts/build-dist.ps1` | สร้างชุดแจกจ่ายใน `dist/` |

## ตรวจว่าโค้ดยังดีอยู่

```powershell
npm ci
```

```powershell
npm run typecheck
```

```powershell
cargo test --workspace
```

```powershell
cargo audit
```

`ui-preview` (`npm run dev`, พอร์ต 1420) แสดงหน้าจอด้วยข้อมูลจำลอง

## กุญแจเซ็นอัปเดต (ทำครั้งเดียว)

```powershell
npx.cmd tauri signer generate -w "$env:USERPROFILE\.tauri\topserver.key"
```

1. ตั้งรหัสผ่านและจดเก็บไว้
2. สำรอง `topserver.key` ไว้นอกเครื่อง **ถ้าหาย แอปที่ติดตั้งแล้วจะอัปเดตอัตโนมัติไม่ได้อีก**
3. คัดลอกข้อความในไฟล์ `topserver.key.pub` ไปใส่ที่ `plugins.updater.pubkey` ใน `src-tauri/tauri.conf.json` (ตอนนี้ว่างอยู่ ปุ่มอัปเดตจึงยังใช้ไม่ได้)

**ห้ามใส่ไฟล์กุญแจหรือรหัสผ่านลงใน git หรือส่งให้ใคร รวมถึง AI**

## ปล่อยเวอร์ชันใหม่

1. แก้เลขเวอร์ชันให้ตรงกัน 3 ไฟล์: `src-tauri/tauri.conf.json`, `package.json`, `Cargo.toml`
2. ใน `CHANGELOG.md` เปลี่ยน `## Unreleased` เป็นเลขเวอร์ชัน (มีทั้งอังกฤษและไทย)
3. build แบบเซ็น (รันในเครื่องตัวเอง):

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "$env:USERPROFILE\.tauri\topserver.key"
```

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Read-Host "รหัสผ่านกุญแจ"
```

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-dist.ps1
```

ต้องได้ `dist\latest.json` ถ้าไม่มี แปลว่าไม่ได้เซ็น

4. commit, ติด tag `v2.0.9` แบบ annotated แล้ว push ทั้ง `main` และ tag
5. สร้าง Release บน GitHub จาก tag นั้น แนบ **`TOP-Server-Manager-Setup.exe` และ `latest.json`** แล้วกด Publish
6. เช็กว่า GitHub Actions ผ่าน และ SHA-256 ของไฟล์ที่แนบตรงกับ `dist\SHA256SUMS.txt`
7. เครื่องที่ใช้รุ่นเก่ากว่า 2.0.9 ต้องติดตั้งเองครั้งแรก หลังจากนั้นกดอัปเดตในหน้าตั้งค่าได้

## งานที่ค้าง

**ความเสี่ยงที่ยังอยู่**
- เว็บ PHP รันด้วยบัญชี Windows เดียวกับผู้ใช้ เว็บที่ถูกเจาะอ่านไฟล์ของผู้ใช้ได้
- การกู้คืนจากไฟล์สำรองของแอปเองยังใช้สิทธิ์ root

**ยังไม่ได้ทดสอบ**
- กดอัปเดตจริงจากแอปที่ติดตั้ง และเว็บที่เปิดอยู่กลับมาเองหรือไม่
- นำเข้าไฟล์ SQL เข้า PostgreSQL จริง (ต้องใช้ `psql` ที่รู้จัก `\restrict` ถ้าเก่าเกินไปจะนำเข้าไม่ได้)

**ยังเหลือจากการตรวจรอบก่อน**
- มีโค้ดที่อาจไม่ใช้แล้ว และบางส่วนยังไม่มีเทสต์ (เช่น การซ่อม runtime และการกู้คืน MariaDB)

## กฎที่ต้องรักษา

- ไม่เปิดฐานข้อมูลออกสู่สาธารณะ
- ไม่แก้เราเตอร์หรือ Firewall โดยไม่ได้รับอนุญาต และไม่ปิด Firewall
- ไม่ลบหรือเขียนทับไฟล์โปรเจกต์ของผู้ใช้เอง
- ไม่ยอมรับ EULA ของ Minecraft แทนผู้ใช้
- ไม่เดาโครงสร้างฐานข้อมูล และขออนุมัติก่อนรัน SQL ที่ไม่รู้จัก
- ไม่ส่งความลับกลับไปที่หน้าจอ และไม่อ่านหรือพิมพ์ค่าใน `secrets.json`
