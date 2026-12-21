import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { MousePointer2, RotateCcw, Upload } from "lucide-react";
import { Btn } from "../components";
import { useApp } from "../store";

type Status = { selected: number[] | null; builds: number; pending: number };

function preview(bytes: number[]) {
  return "data:image/png;base64," + btoa(String.fromCharCode(...bytes));
}

export function CursorPanel() {
  const { toast } = useApp();
  const input = useRef<HTMLInputElement>(null);
  const [status, setStatus] = useState<Status>();
  const [draft, setDraft] = useState<number[]>();
  const [busy, setBusy] = useState(false);
  const [name, setName] = useState("");
  useEffect(() => {
    let alive = true;
    const refresh = () => invoke<Status>("cursor_status").then(s => { if (alive) setStatus(s); })
      .catch(e => { if (alive) toast(String(e), "bad"); });
    refresh();
    window.addEventListener("focus", refresh);
    return () => { alive = false; window.removeEventListener("focus", refresh); };
  }, []);
  const pick = async (file?: File) => {
    if (!file) return;
    setBusy(true);
    try {
      const header = new DataView(await file.slice(0, 24).arrayBuffer());
      if (header.byteLength < 24 || header.getUint32(0) !== 0x89504e47 ||
          header.getUint32(4) !== 0x0d0a1a0a || header.getUint32(12) !== 0x49484452 ||
          file.size > 4194304 || header.getUint32(16) > 2048 || header.getUint32(20) > 2048) {
        throw Error("Choose a PNG up to 2048 × 2048 and 4 MB.");
      }
      const image = await createImageBitmap(file);
      const canvas = document.createElement("canvas");
      canvas.width = canvas.height = 64;
      const ctx = canvas.getContext("2d")!;
      const scale = Math.min(64 / image.width, 64 / image.height);
      const w = Math.max(1, Math.round(image.width * scale));
      const h = Math.max(1, Math.round(image.height * scale));
      ctx.imageSmoothingQuality = "high";
      ctx.drawImage(image, Math.floor((64-w)/2), Math.floor((64-h)/2), w, h);
      image.close();
      if (!ctx.getImageData(0,0,64,64).data.some((n,i) => i % 4 === 3 && n > 25)) {
        throw Error("That image appears transparent. Choose a visible cursor.");
      }
      const png = await new Promise<Blob>((resolve,reject) =>
        canvas.toBlob(b => b ? resolve(b) : reject(Error("Could not prepare the cursor.")), "image/png"));
      setDraft(Array.from(new Uint8Array(await png.arrayBuffer())));
      setName(file.name);
    } catch (e) { toast(String(e), "bad"); }
    finally { setBusy(false); }
  };
  const apply = async (image: number[] | null) => {
    setBusy(true);
    try {
      const s = await invoke<Status>("set_cursor", { image });
      setStatus(s);
      setDraft(undefined);
      setName("");
      if (s.pending) toast("Some textures are unavailable. ram.cc will retry.", "warn");
      else toast(image ? "Cursor saved. Restart Roblox to use it." : "Default restored. Restart Roblox to see it.", "good");
    } catch (e) { toast(String(e), "bad"); }
    finally { setBusy(false); }
  };
  const selected = draft ?? status?.selected;
  return <section className="pane cursor-panel">
    <div className="cursor-preview" aria-label="Cursor preview">
      {selected ? <img width="64" height="64" src={preview(selected)} alt="Selected cursor" /> : <MousePointer2 size={28} />}
    </div>
    <div style={{ minWidth: 0 }}>
      <div className="row"><h3>Roblox cursor</h3>
        <span className="cursor-badge">{draft ? "Preview" : status?.selected ? "Custom" : "Default"}</span>
      </div>
      <p className="wrap">{name || "Use a transparent PNG with the click point in the center."} Fits a 64 × 64 square. Applies to standard mouse arrows on all accounts.</p>
      <div className="row cursor-actions">
        <input ref={input} hidden type="file" accept="image/png,.png" onChange={e => { void pick(e.target.files?.[0]); e.target.value = ""; }} />
        <Btn disabled={busy} onClick={() => input.current?.click()}><Upload />Choose PNG</Btn>
        {draft && <Btn kind="primary" disabled={busy} onClick={() => apply(draft)}>Apply cursor</Btn>}
        {draft && <Btn disabled={busy} onClick={() => { setDraft(undefined); setName(""); }}>Cancel</Btn>}
        <Btn disabled={busy || !status?.selected} onClick={() => apply(null)}><RotateCcw />Restore default</Btn>
      </div>
      <p className="hint">{status?.builds ?? 0} compatible builds · {status?.pending ? "Some files need a retry. " : ""}
        {status?.selected ? "Reapplies after Roblox updates. " : "Each build’s original arrows are backed up before applying. "}
        Restart Roblox after changes. Games with their own cursors may override this.
      </p>
    </div>
  </section>;
}

