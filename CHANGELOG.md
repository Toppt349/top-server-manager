# Changelog

## 2.0.9

### English
- **Security:** a `.sql` file (import, restore, migration) could run programs on this PC. Database client commands are now disabled.
- **Security:** SQLite scripts can no longer create files outside the database; an imported profile can no longer edit the hosts file, open the site to the network or hide itself; the web root must stay inside the project.
- **Security:** the PHP built-in server (used without Caddy) no longer serves `.env`, `.git`, `.sql` or backup files.
- Smaller hardening of phpMyAdmin, administrator commands and the mail catcher; `serde_json` updated.
- **Security:** SQL from a project folder (including `topserver.json`) now waits for your approval before it runs.
- **Security:** restoring a file that is not one of the app's own backups runs as the site's database user, not root; MariaDB `/*! ... */` comments are checked like normal SQL.
- App updater in Settings: from this version on, a newer release can be installed with one click (signed files only).
- Fixed: `;` inside text in the SQL console; a failed runtime repair removed the old runtime; public links are reconnected only after the restarted site is up; long-running logs now rotate; the window no longer freezes during slow actions.

### ภาษาไทย
- **ความปลอดภัย:** ไฟล์ `.sql` (นำเข้า กู้คืน migration) เคยสั่งรันโปรแกรมบนเครื่องได้ ปิดคำสั่งพิเศษของโปรแกรมฐานข้อมูลแล้ว
- **ความปลอดภัย:** สคริปต์ SQLite สร้างไฟล์นอกฐานข้อมูลไม่ได้ โปรไฟล์ที่นำเข้าแก้ไฟล์ hosts เปิดเว็บออกเครือข่าย หรือซ่อนตัวไม่ได้ และ web root ต้องอยู่ในโฟลเดอร์โปรเจกต์
- **ความปลอดภัย:** เซิร์ฟเวอร์สำรองของ PHP (ตอนไม่ใช้ Caddy) ไม่เปิด `.env` `.git` `.sql` และไฟล์สำรองอีก
- เพิ่มการป้องกันย่อยของ phpMyAdmin คำสั่งผู้ดูแลระบบ และตัวดักอีเมล อัปเดต `serde_json`
- **ความปลอดภัย:** SQL จากโฟลเดอร์โปรเจกต์ (รวม `topserver.json`) ต้องกดอนุมัติก่อนรัน
- **ความปลอดภัย:** กู้คืนจากไฟล์ที่ไม่ใช่ไฟล์สำรองของแอป จะรันด้วยผู้ใช้ฐานข้อมูลของเว็บ ไม่ใช่ root และตรวจคำสั่งในคอมเมนต์ `/*! ... */` ของ MariaDB ด้วย
- ระบบอัปเดตแอปในหน้าตั้งค่า: ตั้งแต่รุ่นนี้เป็นต้นไป กดอัปเดตได้เลย (ติดตั้งเฉพาะไฟล์ที่เซ็นแล้ว)
- แก้: ช่องรัน SQL รับ `;` ในข้อความได้ ซ่อม runtime ไม่สำเร็จแล้วของเก่าไม่หาย ต่อลิงก์สาธารณะกลับเมื่อเว็บพร้อมแล้ว log หมุนระหว่างรันได้ และหน้าจอไม่ค้างตอนทำงานหนัก

## 2.0.8

### English
- **Security:** after an update, or when the app is reopened, websites still running with old rules are restarted automatically.
- Websites now keep an access log (`<id>.access.log`, 10 MB x 5 files): time, address (including Cf-Connecting-Ip), method, path and status. Cookies, headers and query strings are not recorded.
- Fixed: `<FilesMatch "\.(?i:jpg|png)$">` allow rules work inside a blocked folder (profile pictures).
- Duplicate `.htaccess` rules are no longer written twice.

### ภาษาไทย
- **ความปลอดภัย:** หลังอัปเดตหรือเปิดโปรแกรมใหม่ เว็บที่ยังรันด้วยกฎเก่าจะถูกเริ่มใหม่ให้อัตโนมัติ
- เว็บมี access log แล้ว (`<id>.access.log` ขนาด 10 MB x 5 ไฟล์) เก็บเวลา IP (รวม Cf-Connecting-Ip) เมธอด path และสถานะ ไม่เก็บคุกกี้ header และ query string
- แก้: กฎอนุญาต `<FilesMatch "\.(?i:jpg|png)$">` ใช้ได้ในโฟลเดอร์ที่ถูกบล็อก (รูปโปรไฟล์)
- กฎ `.htaccess` ที่ซ้ำกันไม่ถูกเขียนสองรอบ

## 2.0.7

Security fixes for websites that use `.htaccess` (Apache compatibility). Stop and start those websites after updating.

### English
- **Security:** blocked folders and `[F]` / `[G]` rules now ignore letter case (`/Uploads/...` was served when `/uploads/` was blocked).
- **Security:** block rules in `storage`, `cache`, `tmp`, `vendor` and in folders with non-English names are no longer ignored.
- `RedirectMatch 403`, `404` and `gone` are supported; a block rule that cannot be translated is reported.
- `<FilesMatch>` with "allow" in a sub folder works again inside a blocked folder (for example profile pictures).

### ภาษาไทย
- **ความปลอดภัย:** โฟลเดอร์ที่ถูกบล็อกและกฎ `[F]` / `[G]` ไม่แยกตัวพิมพ์ใหญ่เล็กแล้ว (เดิมบล็อก `/uploads/` แต่ `/Uploads/...` ยังเปิดได้)
- **ความปลอดภัย:** กฎบล็อกใน `storage`, `cache`, `tmp`, `vendor` และโฟลเดอร์ชื่อภาษาไทยไม่ถูกข้ามอีก
- รองรับ `RedirectMatch 403`, `404` และ `gone` ถ้าแปลงกฎบล็อกไม่ได้จะแจ้งเตือน
- `<FilesMatch>` ที่อนุญาตไฟล์ในโฟลเดอร์ย่อยใช้ได้แล้ว (เช่น รูปโปรไฟล์)

## 2.0.6

### English
- Security: updated the `url` (RUSTSEC-2026-0592) and `cookie` (RUSTSEC-2026-0594) libraries.

## 2.0.5

### English
- **Security:** an imported profile can no longer point at a stored secret (database password or DDNS token).
- Managed MariaDB is shut down cleanly, and quitting or restarting no longer kills PostgreSQL or Redis without saving.
- Removing a server closes its public link. Stopping home-network sharing sets the server back to this PC only and removes its firewall rules (TCP and UDP).
- If the safety backup fails, the data is not edited.
- MariaDB backups with binary data (images in tables) can be restored.
- Several sites starting at once no longer collide on MariaDB / PostgreSQL / Redis start or on the same PHP FastCGI port.
- Pressing Stop while a server is still starting now cancels the start.
- Project file backups work while a Minecraft server is running (`session.lock` is skipped).
- Automatic safety copies no longer push out your own or scheduled backups.
- A damaged SQLite backup is refused instead of replacing the live database.

### ภาษาไทย
- **ความปลอดภัย:** ไฟล์โปรไฟล์ที่นำเข้าอ้างถึงรหัสลับที่เก็บไว้ไม่ได้แล้ว
- ปิด MariaDB แบบถูกวิธี และการออกจากแอปหรือรีสตาร์ทไม่ฆ่า PostgreSQL / Redis ทิ้งโดยไม่บันทึก
- ลบเซิร์ฟเวอร์แล้วลิงก์สาธารณะปิดด้วย เลิกแชร์ในวงบ้านแล้วกลับเป็นเฉพาะเครื่องนี้ และลบกฎ Firewall ทั้ง TCP/UDP
- สำรองไม่สำเร็จ จะไม่แก้ข้อมูล
- กู้คืนไฟล์สำรอง MariaDB ที่มีข้อมูลไบนารี (รูปในตาราง) ได้แล้ว
- เว็บหลายตัวเริ่มพร้อมกันไม่ชนกันแล้ว (MariaDB / PostgreSQL / Redis และพอร์ต PHP)
- กดหยุดตอนกำลังเริ่ม = ยกเลิกการเริ่มจริง
- สำรองไฟล์ Minecraft ตอนเซิร์ฟเวอร์รันได้ (ข้าม `session.lock`)
- สำเนาอัตโนมัติก่อนแก้ข้อมูลไม่ดันไฟล์สำรองของคุณหรือตามตารางทิ้ง
- ไฟล์สำรอง SQLite ที่เสียจะถูกปฏิเสธ ไม่ทับฐานข้อมูลจริง

## 2.0.4

### English
- **HTML websites with any file name.** "Add from a folder" now finds `index.html` / `index.htm` (also in `public`, `dist`, `build`, `www`) and otherwise any `.html` page. A single HTML file can be picked, and the start page can be changed in the settings.
- Personal folders (Desktop, Downloads, Documents, the user profile, drive roots) are refused as static websites, and static sites never serve `.php` files as text.

### ภาษาไทย
- **รองรับเว็บ HTML ชื่อไฟล์อะไรก็ได้:** หา `index.html` / `index.htm` (รวมใน `public`, `dist`, `build`, `www`) ถ้าไม่เจอใช้ไฟล์ `.html` อื่น เลือกไฟล์ HTML ตรง ๆ ได้ และเปลี่ยนหน้าแรกได้ในตั้งค่า
- ไม่ให้แชร์โฟลเดอร์ส่วนตัว (Desktop, Downloads, Documents, โฟลเดอร์ผู้ใช้, root ของไดรฟ์) และเว็บ HTML ไม่ส่งไฟล์ `.php` ออกไปเป็นข้อความ

## 2.0.3

### English
- **ngrok for game servers.** The quick share card for Minecraft Java and other TCP servers now offers ngrok next to playit.gg, with step-by-step setup. ngrok TCP needs a card on the ngrok account (not charged on the free plan), and the address changes on every restart. UDP servers such as Bedrock are refused because ngrok has no UDP.
- ngrok game addresses are shown the way players type them (`0.tcp.ap.ngrok.io:12345`, without `tcp://`). For Minecraft Java the address is verified with a real status ping.

### ภาษาไทย
- **ใช้ ngrok กับเซิร์ฟเวอร์เกมได้แล้ว:** การ์ดแชร์ของ Minecraft Java และเซิร์ฟเวอร์ TCP อื่น ๆ มีตัวเลือก ngrok เพิ่มข้าง playit.gg พร้อมขั้นตอนทีละข้อ
  - ngrok แบบ TCP ต้องเพิ่มบัตรในบัญชีก่อน แต่แพ็กเกจฟรีไม่ตัดเงิน
  - ที่อยู่จะเปลี่ยนทุกครั้งที่เปิดใหม่
  - ใช้กับเซิร์ฟเวอร์ UDP เช่น Bedrock ไม่ได้ เพราะ ngrok ไม่รองรับ UDP
- ที่อยู่ของ ngrok แสดงแบบที่ผู้เล่นพิมพ์ในเกมได้เลย (`0.tcp.ap.ngrok.io:12345` ไม่มี `tcp://`) และ Minecraft Java ตรวจด้วยการ ping จริง

## 2.0.2

### English
- **Fixed: the Thai installer showed empty options and an empty warning box.** Tauri ships no Thai text for its own installer messages, such as "already installed – what do you want to do?", "the app is running, press OK to close it", the uninstall options and the WebView2 messages. All 28 messages are now translated.
- Automated build: one test assumed PHP is not installed on the machine, which failed on GitHub's Windows runners where PHP is preinstalled.

### ภาษาไทย
- **แก้: ตัวติดตั้งภาษาไทยมีตัวเลือกว่างและกล่องเตือนว่าง** เพราะ Tauri ไม่มีคำแปลไทยของข้อความตัวติดตั้ง เช่น "ติดตั้งไว้แล้ว จะทำอะไรต่อ", "โปรแกรมกำลังเปิดอยู่ กด OK เพื่อปิด", ตัวเลือกถอนการติดตั้ง และข้อความ WebView2 ตอนนี้แปลครบทั้ง 28 ข้อความแล้ว
- ระบบ build อัตโนมัติ: แก้เทสต์ที่คาดว่าเครื่องไม่มี PHP ซึ่งไม่ผ่านบนเครื่องของ GitHub ที่มี PHP ติดตั้งมาอยู่แล้ว

## 2.0.1

### English
- **Fixed: Minecraft and other game servers could not be shared from the Hosting page.** The quick share card only offered Cloudflare Tunnel, which carries websites only, so pressing Go always failed. The card now fits the server:
  - **Websites:** Cloudflare (temporary link or your own domain), or Home / same Wi-Fi.
  - **Games and TCP/UDP servers:** playit.gg with step-by-step setup (agent secret key, tunnel type and the local address to use), or Home / same Wi-Fi.
- Sending a game server to Cloudflare is now refused with a clear message that points to playit.gg.
- The version in the sidebar now comes from the build instead of being fixed at 2.0.0.

### ภาษาไทย
- **แก้: แชร์ Minecraft และเกมอื่น ๆ จากหน้าโฮสต์ไม่ได้** การ์ดแชร์เดิมมีแต่ Cloudflare Tunnel ซึ่งใช้ได้เฉพาะเว็บ กดเปิดเลยจึงขึ้นข้อผิดพลาดทุกครั้ง ตอนนี้การ์ดเลือกวิธีให้ตรงกับเซิร์ฟเวอร์:
  - **เว็บ:** Cloudflare (ลิงก์ชั่วคราวหรือโดเมนของคุณ) หรือในบ้าน / Wi-Fi เดียวกัน
  - **เกมและเซิร์ฟเวอร์ TCP/UDP:** playit.gg พร้อมขั้นตอนทีละข้อ (Secret key ของ agent, ชนิดของ tunnel และที่อยู่ในเครื่องที่ต้องใส่) หรือในบ้าน / Wi-Fi เดียวกัน
- ถ้าพยายามส่งเกมไปที่ Cloudflare แอปจะปฏิเสธและบอกให้ใช้ playit.gg แทน
- เลขเวอร์ชันที่มุมซ้ายล่างอ่านจากตัว build แล้ว ไม่ได้ฝังไว้เป็น 2.0.0

## 2.0.0 – first public release

### English

**Run sites and games**
- PHP 7.4–8.5 per site (with Caddy), Node.js, static sites, Java / Minecraft Java, Minecraft Bedrock and custom executables.
- "Add from a folder" detects the site type, database and missing runtimes, then offers one button to install and start.
- WordPress and Laravel in one click. Apache `.htaccess` rules are translated, and lines that cannot be translated are reported, never guessed.
- `https://name.test` local domains with a locally trusted certificate.
- Auto-restart with back-off and crash-loop protection. Servers keep running after the window closes and are re-attached on the next start.

**Databases**
- SQLite, MariaDB and PostgreSQL 18, set up automatically. Each site gets its own database and user, and its settings (`DB_*`, `DATABASE_URL`) are passed in automatically.
- Built-in table editor and SQL console. Read statements run read-only; changes need confirmation and are backed up first.
- Backup, restore, SQL import / export, phpMyAdmin with one-time sign-in, and data moves from XAMPP MySQL.
- Redis cache. It listens on 127.0.0.1 only and has dangerous commands turned off.

**Sharing**
- Cloudflare Tunnel (temporary link or your own domain), LAN, direct IP with UPnP / NAT-PMP, playit.gg, ngrok, Tailscale and FRP.
- "Public Online" is shown only after the public address actually answered.
- Database and admin ports can never be published. Firewall and router changes happen only after you confirm.

**Also included**
- Test mail catcher (SMTP 127.0.0.1:1025).
- Discord / Telegram alerts when something goes down.
- Resource monitor and log viewer with secrets redacted.
- Thai / English interface, and an illustrated guide in both languages.

**Security**
- Backup copies and log files (`.bak`, `.log`, …) are never served.
- PHP never runs inside upload folders, and security headers are sent.
- Each site gets its own OPcache, so two copies of the same PHP version do not crash each other.
- Every runtime download is verified with SHA-256 (ngrok: Authenticode).
- New listen-address check: the app warns when a server can be reached from the network although it is set to *this PC only* (or the other way round), and fixes Minecraft's `server-ip` with one confirmed click.

### Known limitations
- **The installer is not code-signed.** Windows SmartScreen warns on first run: choose *More info → Run anyway*.
- **No automatic app updates yet.** Download new versions from Releases.
- **Backups are not encrypted.**
- **Not every hosting provider has been tested with a real account.** The Cloudflare quick tunnel was verified end to end. ngrok, playit.gg, Tailscale and FRP were tested against their documented interfaces only.
- **Not tested end to end:** Laravel and Django on PostgreSQL.
- **Supervision needs the app running.** It runs from the tray icon, not as a Windows service.

---

### ภาษาไทย

**รันเว็บและเกม**
- PHP 7.4–8.5 (แต่ละเว็บใช้คนละรุ่นได้) ทำงานคู่กับ Caddy, Node.js และเว็บ HTML รวมถึง Minecraft Java, Bedrock และโปรแกรมเซิร์ฟเวอร์อื่น ๆ
- "เพิ่มจากโฟลเดอร์" ดูให้เองว่าเว็บเป็นแบบไหน ใช้ฐานข้อมูลอะไร ขาดโปรแกรมอะไร แล้วกดปุ่มเดียวเพื่อติดตั้งและเริ่ม
- ติดตั้ง WordPress หรือ Laravel ได้ในคลิกเดียว และใช้ไฟล์ `.htaccess` เดิมได้
- เปิดเว็บด้วยชื่อ `https://ชื่อ.test`
- ล่มแล้วเปิดใหม่เอง ปิดหน้าต่างแล้วเว็บยังทำงานต่อ

**ฐานข้อมูล**
- SQLite, MariaDB และ PostgreSQL 18 ตั้งให้อัตโนมัติ แต่ละเว็บได้ฐานข้อมูลและผู้ใช้ของตัวเอง
- แก้ข้อมูลในตารางได้ในแอป ทุกการแก้ต้องยืนยันและมีการสำรองก่อน
- สำรอง กู้คืน นำเข้าและส่งออก SQL ใช้ phpMyAdmin ได้ และย้ายข้อมูลจาก XAMPP ได้
- มี Redis เปิดได้เฉพาะในเครื่อง
- เตือนเมื่อเซิร์ฟเวอร์เปิดกว้างกว่าที่ตั้งไว้ (เช่น Minecraft ตั้งเป็นเฉพาะเครื่องนี้ แต่เครื่องอื่นเข้าได้) และแก้ให้ในคลิกเดียว (ถามก่อนเสมอ)

**แชร์ให้คนอื่นเข้า**
- ใช้ Cloudflare Tunnel, LAN, IP ตรง, playit.gg, ngrok, Tailscale หรือ FRP
- แอปจะขึ้นว่า "ออนไลน์" ก็ต่อเมื่อเข้าจากอินเทอร์เน็ตได้จริงแล้วเท่านั้น
- พอร์ตฐานข้อมูลเปิดสาธารณะไม่ได้ และแอปไม่แตะ Firewall หรือเราเตอร์โดยไม่ถามก่อน

**อื่น ๆ**
- กล่องอีเมลทดสอบ
- แจ้งเตือนทาง Discord / Telegram เมื่อเว็บล่ม
- หน้าดูทรัพยากรและบันทึก (ข้อมูลลับถูกซ่อนให้)
- หน้าจอภาษาไทย / อังกฤษ และคู่มือพร้อมภาพทั้ง 2 ภาษา

**ข้อจำกัดที่ควรรู้**
- **ตัวติดตั้งยังไม่มีลายเซ็นดิจิทัล:** Windows จะเตือน ให้กด More info → Run anyway
- **ยังไม่มีอัปเดตอัตโนมัติ:** ต้องดาวน์โหลดรุ่นใหม่จากหน้า Releases เอง
- **ไฟล์สำรองยังไม่เข้ารหัส**
- **ยังไม่ได้ทดสอบกับบัญชีจริงทุกผู้ให้บริการ:** ngrok, playit.gg, Tailscale และ FRP ยังไม่ได้ลอง ส่วน Cloudflare ทดสอบจริงแล้ว
