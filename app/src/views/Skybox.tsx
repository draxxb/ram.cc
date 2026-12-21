import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, ImagePlus, RotateCcw, Sparkles } from "lucide-react";
import { Btn } from "../components";
import { useApp } from "../store";

type Status = { active: string | null; builds: number; pending: number };
type Tile = { name: string; src: string };
function png(bytes: number[]) {
  let binary = "";
  for (let n = 0; n < bytes.length; n += 8192)
    binary += String.fromCharCode(...bytes.slice(n,n+8192));
  return "data:image/png;base64," + btoa(binary);
}
let previews: Promise<Tile[]> | undefined;
function loadTiles() {
  return previews ??= invoke<[string, number[]][]>("skybox_previews")
    .then(list => list.map(([name, data]) => ({ name, src: png(data) })))
    .catch(e => { previews = undefined; throw e; });
}

export function SkyboxPanel() {
  const { toast } = useApp();
  const [tiles, setTiles] = useState<Tile[]>([]);
  const [status, setStatus] = useState<Status>();
  const [choice, choose] = useState("");
  const [photo, setPhoto] = useState<{ file: File; src: string }>();
  const [busy, setBusy] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    let alive = true;
    const error = (e: unknown) => { if (alive) toast(String(e), "bad"); };
    loadTiles().then(v => { if (alive) setTiles(v); }).catch(error);
    const sync = () => invoke<Status>("skybox", { choice: "status" })
      .then(v => { if (alive) setStatus(v); }).catch(error);
    sync();
    window.addEventListener("focus", sync);
    return () => { alive = false; window.removeEventListener("focus", sync); };
  }, []);
  const pick = async (file?: File) => {
    if (!file) return;
    setBusy(true);
    try {
      if (!["image/jpeg","image/png"].includes(file.type) || file.size > 24*1024*1024)
        throw Error("Choose a 2:1 JPEG or PNG up to 24 MB.");
      const bitmap = await createImageBitmap(file);
      try {
        if (bitmap.width !== bitmap.height*2 || bitmap.width > 8192)
          throw Error("Use a 2:1 panorama, for example 4096 × 2048. Maximum width is 8192 pixels.");
        const canvas = document.createElement("canvas");
        canvas.width = 512; canvas.height = 256;
        canvas.getContext("2d")!.drawImage(bitmap,0,0,512,256);
        setPhoto({ file, src: canvas.toDataURL("image/jpeg",0.9) });
        choose("Custom");
      } finally { bitmap.close(); }
    } catch(e) { toast(String(e),"bad"); }
    finally { setBusy(false); }
  };
  const apply = async (name: string) => {
    setBusy(true);
    try {
      let next: Status;
      if (name === "Custom" && photo) {
        const bmp = await createImageBitmap(photo.file);
        const canvas = document.createElement("canvas");
        canvas.width = 2048; canvas.height = 1024;
        const ctx = canvas.getContext("2d", { alpha: false })!;
        ctx.imageSmoothingQuality = "high";
        try { ctx.drawImage(bmp,0,0,2048,1024); } finally { bmp.close(); }
        const data = ctx.getImageData(0,0,2048,1024).data;
        next = await invoke<Status>("skybox_panorama", new Uint8Array(data.buffer));
      } else {
        next = await invoke<Status>("skybox", { choice: name });
      }
      setStatus(next); choose(""); setPhoto(undefined);
      if (next.pending) toast("Some builds are busy or incompatible. ram.cc will retry.","warn");
      else if (!next.builds) toast("Saved. Waiting for a compatible Roblox build.","good");
      else toast((next.active ? next.active + " applied." : "Original sky restored.") + " Restart Roblox to see it.","good");
    } catch(e) { toast(String(e),"bad"); }
    finally { setBusy(false); }
  };
  return <section className="pane sky-panel" aria-label="Skybox">
    <div className="row">
      <h3 className="grow">Skybox</h3>
      <span className="cursor-badge" role="status">{busy ? "Preparing…" : !status ? "Checking…" : status.pending ? "Retry pending" : status.active || "Default"}</span>
    </div>
    <p>Pick a sky for all accounts. Your choice carries over to new Roblox builds.</p>
    <div className="sky-grid">
      {tiles.map(({ name, src }) => {
        const marked = (choice || status?.active) === name;
        return <button key={name} type="button" className="sky-tile" disabled={busy} aria-pressed={marked} onClick={() => choose(name)}>
          <img src={src} alt="" />
          <span>{name}</span>{marked && <Check size={16} />}
        </button>;
      })}
    </div>
    <div className="sky-upload">
      {photo ? <img src={photo.src} alt="Panorama preview" /> : <ImagePlus size={23}/>}
      <div className="grow">
        <b className="ellipsis">{photo?.file.name || "Your panorama"}</b>
        <div className="hint">2:1 PNG or JPEG · up to 24 MB</div>
      </div>
      {photo && choice !== "Custom" && <Btn disabled={busy} onClick={() => choose("Custom")}>Select</Btn>}
      <input hidden type="file" ref={input} accept="image/png,image/jpeg" onChange={e => { void pick(e.target.files?.[0]); e.target.value = ""; }} />
      <Btn disabled={busy} onClick={() => input.current?.click()}>Choose image</Btn>
    </div>
    <div className="row sky-actions">
      <Btn kind="primary" disabled={busy || !choice || !status} onClick={() => apply(choice)}>
        <Sparkles/> {busy ? "Preparing…" : choice && choice !== "Custom" ? "Apply " + choice : "Apply skybox"}
      </Btn>
      <Btn disabled={busy || (!status?.active && !status?.pending)} onClick={() => apply("default")}><RotateCcw/>Restore default</Btn>
      <span className="hint">{status?.builds ?? 0} player builds</span>
    </div>
    <p className="hint">Restart Roblox after applying or restoring. Experiences that supply their own sky may look unchanged.</p>
  </section>;
}
