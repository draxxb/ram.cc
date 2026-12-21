// App-wide state: the backend snapshot, selection, toasts, theme application,
// the update offer and the crash counter.

import {invoke} from "@tauri-apps/api/core";
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { api, type Account, type GraphicsSettings, type LimitSettings, type Settings, type Snapshot } from "./api";
import type { ToastItem } from "./components";

export interface UpdateOffer {
  version: string;
  notes: string;
  date: string;
  state: "available" | "downloading" | "ready" | "failed";
  progress: number; // 0..1 while downloading
  error: string;
}

interface Ctx {
  snap: Snapshot | null;
  accounts: Account[];
  settings: Settings | null;
  refresh: () => Promise<void>;
  saveSettings: (patch: Partial<Settings>) => Promise<void>;
  saveGraphics: (patch: Partial<GraphicsSettings>) => Promise<void>;
  saveLimits: (patch: Partial<LimitSettings>) => Promise<void>;
  selected: number[];
  setSelected: (ids: number[]) => void;
  toast: (text: string, tone?: ToastItem["tone"]) => void;
  toasts: ToastItem[];
  dismissToast: (id: number) => void;
  launchStatus: Record<number, { state: string; message: string }>;
  update: UpdateOffer | null;
  checkForUpdate: () => Promise<boolean>;
  declineUpdate: () => void;
  installUpdate: () => Promise<void>;
  checking: boolean;
  updateStatus: string;
  crashCount: number;
  clearCrashCount: () => void;
  /** A username as it should be shown: masked when Hide usernames is on. */
  nameOf: (username: string) => string;
}

const AppCtx = createContext<Ctx | null>(null);

export function useApp(): Ctx {
  const c = useContext(AppCtx);
  if (!c) throw new Error("useApp outside provider");
  return c;
}

const THEME_ATTR: Record<string, string> = {
  Glass: "glass", System: "", Light: "light", Dark: "dark", Mocha: "mocha", Macchiato: "macchiato", Frappe: "frappe", Latte: "latte",
  Nord: "nord", Dracula: "dracula", Gruvbox: "gruvbox", RosePine: "rosepine", Lineage: "lineage",
};

function applyTheme(s: Settings) {
  const root = document.documentElement;
  let name = THEME_ATTR[s.theme] ?? "";
  if (!name) name = window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  root.setAttribute("data-theme", name);
  root.toggleAttribute("data-life-colors", s.life_colors && s.life_opacity > 0);
  root.style.setProperty("--life-opacity", String(Math.min(100, s.life_opacity) / 100));
  root.setAttribute("data-density", (s.density ?? "Normal").toLowerCase());
  if (s.accent != null) {
    const hex = "#" + (s.accent & 0xffffff).toString(16).padStart(6, "0");
    root.style.setProperty("--accent", hex);
    // Readable text on the accent: pick by luminance.
    const r = (s.accent >> 16) & 255, g = (s.accent >> 8) & 255, b = s.accent & 255;
    root.style.setProperty("--accent-text", (r * 299 + g * 587 + b * 114) / 1000 > 140 ? "#101214" : "#ffffff");
  } else {
    root.style.removeProperty("--accent");
    root.style.removeProperty("--accent-text");
  }
  root.style.setProperty("--radius", `${Math.max(0, Math.min(16, s.corner_radius)) + 4}px`);
  root.style.setProperty("--radius-sm", `${Math.max(0, Math.min(16, s.corner_radius))}px`);
}

/** "Thornwick_Eli" → "Tho********" when hiding, like niccs' manager. */
export function maskName(username: string, hide: boolean): string {
  if (!hide || !username) return username;
  return username.slice(0, 3) + "********";
}

export function AppProvider({ children }: { children: ReactNode }) {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [selected, setSelected] = useState<number[]>([]);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const [launchStatus, setLaunchStatus] = useState<Record<number, { state: string; message: string }>>({});
  const [update, setUpdate] = useState<UpdateOffer | null>(null);
  const [crashCount, setCrashCount] = useState(0);
  const toastId = useRef(1);

  const refresh = useCallback(async () => {
    try {
      const s = await api.snapshot();
      setSnap(s);
      applyTheme(s.settings);
      setSelected((sel) => sel.filter((id) => s.accounts.some((a) => a.id === id)));
    } catch (e) {
      console.error(e);
    }
  }, []);

  const toast = useCallback((text: string, tone?: ToastItem["tone"]) => {
    const id = toastId.current++;
    setToasts((t) => [...t, { id, text, tone }]);
    window.setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 5000);
  }, []);
  const dismissToast = useCallback((id: number) => setToasts((t) => t.filter((x) => x.id !== id)), []);

  const missingPlaces=snap?.recent_places.filter(id=>!snap.games.find(g=>g.place_id===id)?.name).join(",")||"";
  const attemptedPlaces=useRef(new Set<number>());
  useEffect(()=>{
    if(!missingPlaces)return;
    let live=true;
    void (async()=>{
      for(const token of missingPlaces.split(",")){
        if(!live)break;
        const id=Number(token);
        if(attemptedPlaces.current.has(id))continue;
        attemptedPlaces.current.add(id);
        try{if(await api.placeInfo(id))await refresh()}catch{ /* Show the ID while offline. */ }
      }
    })();
    return()=>{live=false};
  },[missingPlaces,refresh]);

  const needsTitles=!!snap?.games.some(g=>g.name==="[TITLE UNAVAILABLE]" && snap.recent_places.includes(g.place_id));
  const batchDone=useRef("");
  useEffect(()=>{
    if(!snap||missingPlaces||!needsTitles)return;
    const key=snap.recent_places.join(",");
    if(batchDone.current===key)return;
    batchDone.current=key;
    void invoke("refresh_titles").then(refresh).catch(()=>{});
  },[missingPlaces,needsTitles,snap,refresh]);

  const saveSettings = useCallback(async (patch: Partial<Settings>) => {
    if (!snap) return;
    const next = { ...snap.settings, ...patch };
    applyTheme(next);
    const saved = await api.setSettings(next);
    setSnap((s) => (s ? { ...s, settings: saved, recent_places:s.recent_places.slice(0,saved.max_recent) } : s));
  }, [snap]);

  const saveGraphics = useCallback(async (patch: Partial<GraphicsSettings>) => {
    if (!snap) return;
    const saved = await api.setGraphics({ ...snap.graphics, ...patch });
    setSnap((s) => (s ? { ...s, graphics: saved } : s));
  }, [snap]);

  const saveLimits = useCallback(async (patch: Partial<LimitSettings>) => {
    if (!snap) return;
    const saved = await api.setLimits({ ...snap.limits, ...patch });
    setSnap((s) => (s ? { ...s, limits: saved } : s));
  }, [snap]);

  const [updateStatus, setUpdateStatus] = useState("");
  const [checking, setChecking] = useState(false);
  const active = useRef(false);

  // Only the user's Check for updates button calls this. Checking never downloads a build.
  const checkForUpdate = useCallback(async (): Promise<boolean> => {
    if (active.current) return false;
    active.current = true;
    setChecking(true);
    setUpdateStatus("");
    try {
      const u = await api.updateCheck();
      if (!u) {
        setUpdate(null);
        setUpdateStatus("You’re up to date.");
        return false;
      }
      setUpdate({ ...u, state: "available", progress: 0, error: "" });
      return true;
    } catch (e) {
      setUpdateStatus(String(e));
      return false;
    } finally {
      active.current = false;
      setChecking(false);
    }
  }, []);

  const installUpdate = useCallback(async () => {
    if (!update || active.current || update.state === "ready") return;
    active.current = true;
    setUpdate({ ...update, state: "downloading", progress: 0, error: "" });
    try {
      await api.updateInstall(update.version);
      setUpdate({ ...update, state: "ready", progress: 1, error: "" });
    } catch (e) {
      setUpdate({ ...update, state: "failed", error: String(e) });
    } finally {
      active.current = false;
    }
  }, [update]);
  const declineUpdate = useCallback(() => setUpdate(u => u?.state === "available" || u?.state === "failed" ? null : u), []);
  const clearCrashCount = useCallback(() => setCrashCount(0), []);

  useEffect(() => {
    void refresh();
    // Headshots: public API, refreshed when missing or a day old.
    api.refreshAvatars().catch(() => {});
    const unsubs: Array<() => void> = [];
    // A batch check fires one event per account; take one snapshot for the burst.
    let pending: number | null = null;
    api.onAccountUpdated(() => {
      if (pending != null) return;
      pending = window.setTimeout(() => { pending = null; void refresh(); }, 120);
    }).then((u) => unsubs.push(u));
    // A launch line is cleared when the client is seen (Running) or gone
    // (Exited), and "Client starting…" never outlives two minutes.
    const expiry = new Map<number, number>();
    const clear = (account: number) => setLaunchStatus((m) => { const n = { ...m }; delete n[account]; return n; });
    api.onLaunchStatus((e) => {
      const old = expiry.get(e.account); if (old) window.clearTimeout(old);
      if (e.state === "Running" || e.state === "Exited") { clear(e.account); return; }
      setLaunchStatus((m) => ({ ...m, [e.account]: { state: e.state, message: e.message } }));
      if (e.state === "Failed") toast(e.message, "bad");
      expiry.set(e.account, window.setTimeout(() => clear(e.account), e.state === "Failed" ? 30_000 : 120_000));
    }).then((u) => unsubs.push(u));
    api.onCrashesChanged((n) => setCrashCount((c) => c + n)).then((u) => unsubs.push(u));
    api.onUpdateProgress((p) => setUpdate((u) => u?.state === "downloading" ? { ...u, progress: Math.min(1, p.got / p.total) } : u)).then((u) => unsubs.push(u));
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onScheme = () => { void refresh(); };
    mq.addEventListener("change", onScheme);
    // Auto-lock tick for master-password vaults.
    const tick = window.setInterval(async () => {
      try { if (await api.vaultTick()) { toast("Vault locked after inactivity.", "warn"); void refresh(); } } catch { /* ignore */ }
    }, 20_000);
    return () => { unsubs.forEach((u) => u()); mq.removeEventListener("change", onScheme); window.clearInterval(tick); };
  }, [refresh, toast]);

  const hideNames = !!snap?.settings.hide_usernames;
  const nameOf = useCallback((username: string) => maskName(username, hideNames), [hideNames]);

  const value = useMemo<Ctx>(() => ({
    snap, accounts: snap?.accounts ?? [], settings: snap?.settings ?? null, refresh, saveSettings, saveGraphics, saveLimits,
    selected, setSelected, toast, toasts, dismissToast, launchStatus,
    update, checkForUpdate, installUpdate, checking, updateStatus, declineUpdate, crashCount, clearCrashCount, nameOf,
  }), [nameOf, saveLimits, snap, refresh, saveSettings, saveGraphics, selected, toast, toasts, dismissToast, launchStatus, update, checkForUpdate, installUpdate, checking, updateStatus, declineUpdate, crashCount, clearCrashCount]);

  return <AppCtx.Provider value={value}>{children}</AppCtx.Provider>;
}
