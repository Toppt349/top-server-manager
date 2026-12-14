import { useState } from "react";
import { ask } from "@tauri-apps/plugin-dialog";
import { Download, RefreshCw } from "lucide-react";
import { api } from "../lib/api";
import { L } from "../lib/i18n";
import { ActionButton } from "./ui";

type Update = Awaited<ReturnType<typeof api.checkUpdate>>;

export default function UpdateCard() {
  // undefined = not checked yet, null = up to date
  const [u, setU] = useState<Update | undefined>(undefined);
  return (
    <div className="card">
      <h3>{L("อัปเดตโปรแกรม", "App update")}</h3>
      <p className="dim">{L("ตรวจจากหน้า Releases บน GitHub เฉพาะเมื่อกดปุ่ม ไฟล์ต้องมีลายเซ็นถูกต้องจึงจะติดตั้ง", "Checks GitHub Releases only when you press the button. Only correctly signed files are installed.")}</p>
      {u === null && <p>{L("เป็นเวอร์ชันล่าสุดแล้ว", "You have the latest version")}</p>}
      {u && (
        <>
          <p><b>{L(`มีเวอร์ชันใหม่ ${u.version}`, `Version ${u.version} is available`)}</b> <span className="dim">({L("ตอนนี้", "current")} {u.current})</span></p>
          {u.notes && <pre className="mono sel" style={{ whiteSpace: "pre-wrap", maxHeight: 200, overflow: "auto" }}>{u.notes}</pre>}
        </>
      )}
      <div className="row wrap mt">
        <ActionButton onClick={async () => setU(await api.checkUpdate())}><RefreshCw /> {L("ตรวจหาอัปเดต", "Check for updates")}</ActionButton>
        {u && (
          <ActionButton className="btn primary" onClick={async () => {
            const ok = await ask(
              L("โปรแกรมจะปิดเพื่อติดตั้ง แล้วเปิดใหม่ ลิงก์สาธารณะจะหลุดชั่วคราว ติดตั้งตอนนี้ไหม?", "The app closes to install and opens again. Public links drop for a moment. Install now?"),
              { title: L(`อัปเดตเป็น ${u.version}`, `Update to ${u.version}`) },
            );
            if (ok) await api.installUpdate(u.version);
          }}><Download /> {L("อัปเดตเลย", "Update now")}</ActionButton>
        )}
      </div>
    </div>
  );
}
