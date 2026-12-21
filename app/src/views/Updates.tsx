import { useEffect, useState, type ReactNode } from "react";
import { api } from "../api";
import { Btn, Modal } from "../components";
import { useApp } from "../store";

/** Renders release notes written in simple Markdown (headings, bullets, bold, code). */
export function Notes({ text }: { text: string }) {
  const out: ReactNode[] = [];
  let list: ReactNode[] = [];
  const flush = () => { if (list.length) { out.push(<ul key={`ul${out.length}`}>{list}</ul>); list = []; } };
  const inline = (s: string): ReactNode[] => s.split(/(`[^`]+`|\*\*[^*]+\*\*|\*[^*\s][^*]*\*)/g).filter(Boolean).map((p, i) =>
    p.startsWith("`") ? <code key={i} className="mono">{p.slice(1, -1)}</code> : p.startsWith("**") ? <b key={i}>{p.slice(2, -2)}</b> : p.startsWith("*") && p.length > 2 ? <i key={i}>{p.slice(1, -1)}</i> : <span key={i}>{p}</span>);
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line) continue;
    const h = /^#{1,4}\s+(.*)$/.exec(line);
    if (h) { flush(); out.push(<h3 key={`h${out.length}`}>{h[1]}</h3>); continue; }
    const li = /^[-*]\s+(.*)$/.exec(line);
    if (li) { list.push(<li key={`li${out.length}-${list.length}`}>{inline(li[1]!)}</li>); continue; }
    flush();
    out.push(<p key={`p${out.length}`} style={{ margin: "4px 0", fontSize: 13 }}>{inline(line)}</p>);
  }
  flush();
  return <div className="notes">{out.length ? out : <p className="muted" style={{ margin: 0 }}>No notes for this release.</p>}</div>;
}

export function UpdateDialog({ onClose }: { onClose: () => void }) {
  const { update, installUpdate, snap } = useApp();
  if (!update) return null;
  const busy = update.state === "downloading";
  const ready = update.state === "ready";
  return (
    <Modal title={ready ? "Update ready" : busy ? "Downloading update" : `Update to ram.cc ${update.version}?`} onClose={onClose}
      footer={<>
        <Btn onClick={onClose}>{ready ? "Done" : busy ? "Hide" : "Not now"}</Btn>
        {!ready && !busy && <Btn kind="primary" onClick={installUpdate}>{update.state === "failed" ? "Try again" : "Yes, update on exit"}</Btn>}
      </>}>
      <div className="row"><b>v{snap?.version}</b><span className="muted">→</span><b className="accent">v{update.version}</b><span className="grow" /><span className="hint">{update.date}</span></div>
      <p style={{margin:0}}>{ready
        ? "Download verified. Close ram.cc when you’re ready. The next time you open it, you’ll have the new version."
        : "Download this release and install it when you close ram.cc? Your accounts, settings and running Roblox sessions stay in place."}</p>
      {busy && <div className="row"><progress className="grow" value={update.progress} max={1}/>{Math.round(update.progress * 100)}%</div>}
      {update.state === "failed" && <div className="bad" role="alert">{update.error}</div>}
      <div style={{maxHeight:260,overflow:"auto",padding:"12px",borderRadius:"var(--radius-sm)",background:"var(--surface-2)"}}>
        <Notes text={update.notes} />
      </div>
    </Modal>
  );
}
/** Shown once after RAM has been updated: the notes of the version now running. */
export function WhatsNewDialog() {
  const { snap, refresh } = useApp();
  const [notes, setNotes] = useState<string | null>(null);
  const [open, setOpen] = useState(true);
  useEffect(() => { api.releaseNotes().then(setNotes).catch(() => setNotes("")); }, []);
  if (!open || !snap || notes === null) return null;
  const close = async () => { setOpen(false); await api.markSeenVersion().catch(() => {}); void refresh(); };
  return (
    <Modal title={`What's new in ram.cc ${snap.version}`} onClose={close} footer={<Btn kind="primary" onClick={close}>Got it</Btn>}>
      <Notes text={notes} />
    </Modal>
  );
}
