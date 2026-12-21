// The main screen: toolbar, account list, details pane, launch bar.

import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { readText, writeText } from "@tauri-apps/plugin-clipboard-manager";
import { Counters, lifeColor } from "./Rogue";
import { UsernameInput } from "./UsernameInput";
import { GroupHeader, groupOrder, sortRows, useGroupDrag } from "./Groups";
import type { GroupLayout } from "../api";
import { Recent } from "./Recent";
import { AccountScripts, ApplyMacroFolder, Welcome, Review, type Request } from "./Glass";
import { Check, Pause, Coins, Sun, Power, Palette, SlidersHorizontal, Gamepad2, History, Heart, Keyboard, Bookmark, Plus, Download, RefreshCw, Trash2, Globe, KeyRound, Star, Crown, Play, Search, Gauge, Copy, ClipboardPaste, FolderInput, ArrowDownAZ, CookingPot } from "lucide-react";
import { api, ago, signInLabel, type Account, type Game } from "../api";
import { Avatar, Btn, Field, Modal, StatusBadge, Toggle, tone } from "../components";
import { ContextMenu, type MenuItem } from "../menu";
import { useApp } from "../store";
import { AddAccountDialog, ConfirmDialog, ImportDialog, RevealCookieDialog } from "../dialogs";

function matches(a: Account, q: string): boolean {
  if (!q) return true;
  const s = q;
  return [a.username, a.alias, a.display_name, a.group, a.notes, ...a.tags].some((v) => v.toLowerCase().includes(s));
}

/** Second line of a row: launch progress, else alias and description, else the sign-in detail. */
function subtitle(a: Account, hide: boolean, ls?: { state: string; message: string }): string {
  if (ls && ls.state !== "Running" && ls.message) return ls.message;
  const parts = [a.alias, a.notes.split(/\r?\n/)[0] ?? ""].map((s) => s.trim()).filter(Boolean);
  if (parts.length) return parts.join(" · ");
  if (!hide && a.display_name && a.display_name !== a.username) return a.display_name;
  if (a.sign_in.detail && a.sign_in.state !== "Verified") return a.sign_in.detail;
  return "";
}

/** Place-name lookup for the launch bar, debounced; the cache lives in the store. */
function usePlaceInfo(placeId: string): { state: "idle" | "loading" | "ok" | "unknown" | "error"; game: Game | null; error: string } {
  const [r, setR] = useState<{ state: "idle" | "loading" | "ok" | "unknown" | "error"; game: Game | null; error: string }>({ state: "idle", game: null, error: "" });
  useEffect(() => {
    const pid = Number(placeId.trim().match(/\d{3,}/)?.[0] ?? 0);
    if (!pid) { setR({ state: "idle", game: null, error: "" }); return; }
    let alive = true;
    setR((p) => ({ ...p, state: "loading" }));
    const t = window.setTimeout(async () => {
      try {
        const g = await api.placeInfo(pid);
        if (alive) setR(g ? { state: "ok", game: g, error: "" } : { state: "unknown", game: null, error: "" });
      } catch (e) {
        if (alive) setR({ state: "error", game: null, error: String(e) });
      }
    }, 450);
    return () => { alive = false; window.clearTimeout(t); };
  }, [placeId]);
  return r;
}

type Dialog =
  | null | { kind: "add" } | { kind: "import" }
  | { kind: "copyCookie"; id: number; what: "cookie" | "password" | "userpass" } | { kind: "remove"; ids: number[] } | { kind: "removeCookie"; id: number }
  | { kind: "applyFolder"; ids: number[] }
  | { kind: "newGroup"; ids: number[] };

interface DragState { ids: number[]; startX: number; startY: number; active: boolean; over: number | null; after: boolean; }

export function AccountsView({ onNeedUnlock,go }: { onNeedUnlock: () => void; go:(v:"transfer"|"scripts"|"player"|"settings")=>void }) {
  const { snap, accounts, selected, setSelected, toast, refresh, launchStatus, nameOf, saveSettings } = useApp();
  const [q, setQ] = useState("");
  const [group, setGroup] = useState("");
  const [dialog, setDialog] = useState<Dialog>(null);
  const [placeId, setPlaceId] = useState(snap?.settings.saved_place ?? "");
  const [jobId, setJobId] = useState("");
  const [pickFollow, setPickFollow] = useState<string|null>(null);
  const [follow, setFollow] = useState("");
  const [review,setReview]=useState<Request|null>(null);
  const [mode,setMode]=useState("default");
  const [showGames,setShowGames]=useState(false);
  const [controls, setControls]=useState(false);
  const [scripts, setScripts]=useState(false);
  const [targeted,setTargeted]=useState(false);
  const choosePlace=(id:number)=>{setPlaceId(String(id));setJobId("");setTargeted(true)};
  useEffect(()=>{setControls(false);setScripts(false)},[selected[0],selected.length]);
  useEffect(()=>{if (snap?.settings.saved_place) setPlaceId(snap.settings.saved_place)},[snap?.settings.saved_place]);
  useEffect(()=>{if (snap?.settings.saved_follow) setFollow(snap.settings.saved_follow)},[snap?.settings.saved_follow]);
  const start = async(ids:number[], place:number, run:(p:number[])=>Promise<void>)=>{
    const profiles=(snap?.scripts??[]).filter(p=>ids.includes(p.account)&&p.enabled&&(!p.place||Number(p.place)===place));
    const submit=async(choices:number[])=>{
      setReview(null);
      try{await run(choices);setMode("default")}catch(e){toast(String(e),"bad")}
    };
    if(profiles.length && (mode==="ask" || (mode==="default" && snap?.settings.ask_scripts))) setReview({profiles,submit});
    else await submit(mode==="skip"?[]:profiles.map(p=>p.id));
  };
  const [menu, setMenu] = useState<null | { x: number; y: number; ids: number[] }>(null);
  const [drag, setDrag] = useState<DragState | null>(null);
  const dragRef = useRef<DragState | null>(null);
  const suppressClick = useRef(false);
  const anchor = useRef<number | null>(null);
  const place = usePlaceInfo(placeId);
  const hide = !!snap?.settings.hide_usernames;
  const showCounters = snap?.settings.rogue_show ?? (!!snap?.settings.rogue_enabled || accounts.some(a => !!a.rogue));

  const selectedIds = useMemo(() => new Set(selected), [selected]);
  const groupCounts = useMemo(() => {
    const counts = new Map<string, number>();
    for (const { group } of accounts) {
      if (group) counts.set(group, (counts.get(group) ?? 0) + 1);
    }
    return counts;
  }, [accounts]);
  const layout = useMemo(() => groupOrder(accounts.map(a => a.group), snap?.settings.group_layout ?? []),
    [accounts, snap?.settings.group_layout]);
  const groups = useMemo(() => layout.map(item => item.name).filter(Boolean), [layout]);
  const filterGroup = groupCounts.has(group) ? group : "";
  const [foldedMatches, setFoldedMatches] = useState<string[]>([]);
  useEffect(() => setFoldedMatches([]), [q]);
  // A keyboard jump may reveal a folded group without saving a layout change.
  const [revealed, setRevealed] = useState<string | null>(null);
  useEffect(() => setRevealed(null), [q, filterGroup]);
  const grouped = useMemo(() => {
    const byName = new Map<string, Account[]>();
    const search = q.trim().toLowerCase();
    for (const a of accounts) {
      if ((filterGroup && a.group !== filterGroup) || !matches(a,search)) continue;
      const rows = byName.get(a.group);
      if (rows) rows.push(a); else byName.set(a.group,[a]);
    }
    return layout.flatMap(item => {
      const rows = byName.get(item.name);
      if (!rows) return [];
      const collapsed = search ? foldedMatches.includes(item.name) : item.collapsed;
      return [{ item: {...item,collapsed: collapsed && item.name !== revealed}, list:sortRows(rows,item) }];
    });
  }, [accounts, layout, q, filterGroup, foldedMatches, revealed]);
  const visible = useMemo(() => grouped.flatMap(({item,list}) => item.collapsed ? [] : list), [grouped]);
  const saveLayout = (next: GroupLayout[]) => {
    void saveSettings({group_layout:next}).catch(e => toast(String(e),"bad"));
  };
  const { grip, drop } = useGroupDrag(layout, saveLayout);
  const changeGroup = (name:string, patch: Partial<GroupLayout>) => {
    if (patch.collapsed != null && revealed === name) setRevealed(null);
    if (patch.collapsed) {
      const members = new Set(accounts.filter(a=>a.group===name).map(a=>a.id));
      setSelected(selected.filter(id=>!members.has(id)));
    }
    if (q.trim() && patch.collapsed != null) {
      setFoldedMatches(names => patch.collapsed ? [...names,name] : names.filter(n=>n!==name));
      return;
    }
    saveLayout(layout.map(g => g.name===name ? {...g,...patch} : g));
  };
  const one = selected.length === 1 ? accounts.find((a) => a.id === selected[0]) ?? null : null;
  const vaultUnlocked = !!snap?.vault.unlocked;
  const vaultConfigured = !!snap?.vault.configured;
  const includeMain = !!snap?.settings.include_main_in_batch;
  const selectable = useMemo(() => visible.filter((a) => includeMain || !a.is_main).map((a) => a.id), [visible, includeMain]);
  const allOn = selectable.length > 0 && selectable.every((id) => selectedIds.has(id));
  const someOn = selected.length > 0 && !allOn;

  // Dev hook for screenshots: RAM_START_DIALOG=add|import opens a dialog.
  useEffect(() => {
    const on = (e: Event) => {
      const d = (e as CustomEvent<string>).detail;
      if (d === "add" || d === "import") setDialog({ kind: d });
      if (d === "menu") { const first = document.querySelector<HTMLElement>(".acct"); if (first) { const id = Number(first.dataset.id); setSelected([id]); setMenu({ x: 430, y: 150, ids: [id] }); } }
    };
    window.addEventListener("ram-start-dialog", on);
    return () => window.removeEventListener("ram-start-dialog", on);
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (document.querySelector('[role="dialog"]') || el.closest("input,textarea,select,button")) return;
      if (e.ctrlKey && e.key.toLowerCase() === "a") { e.preventDefault(); setSelected(selectable); }
      if (e.key === "Delete" && selected.length) setDialog({ kind: "remove", ids: selected });
      if (e.key === "Enter" && selected.length) void join();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selectable, selected, placeId, jobId, mode, snap]);

  const listRef = useRef<HTMLDivElement>(null);
  const typed = useRef({ prefix: "", time: 0 });
  const jumpTo = useRef<number | null>(null);
  const focusList = () => {
    typed.current.prefix = "";
    listRef.current?.focus({ preventScroll: true });
  };
  useLayoutEffect(() => {
    const id = jumpTo.current;
    if (id == null || selected[0] !== id) return;
    listRef.current?.querySelector('.acct[data-id="' + id + '"]')?.scrollIntoView({ block: "center", inline: "nearest" });
    jumpTo.current = null;
  }, [selected, visible]);
  const jumpByName = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.target !== e.currentTarget || !selected.length || menu || drag || hide ||
        e.altKey || e.ctrlKey || e.metaKey || e.nativeEvent.isComposing || e.defaultPrevented ||
        document.querySelector('[role="dialog"]')) return;
    if (e.key === "Escape") typed.current.prefix = "";
    if (e.repeat || !/^[a-z0-9_]$/i.test(e.key)) return;
    e.preventDefault();
    const now = performance.now();
    const letter = e.key.toLowerCase();
    const rows = grouped.flatMap(g => g.list);
    const current = rows.findIndex(a => a.id === anchor.current);
    const find = (prefix: string) => {
      // Start after the selection on a new search. Keep it eligible when refining.
      const start = current < 0 ? 0 : current + Number(prefix.length === 1);
      for (let i = 0; i < rows.length; i++) {
        const a = rows[(start + i) % rows.length];
        if (a.username.toLowerCase().startsWith(prefix)) return a;
      }
    };
    let prefix = (now - typed.current.time < 1000 ? typed.current.prefix : "") + letter;
    let match = find(prefix);
    if (!match && prefix.length > 1) {
      prefix = letter;
      match = find(prefix);
    }
    typed.current = { prefix: match ? prefix : "", time: now };
    if (!match) return;
    if (grouped.some(g => g.item.name === match.group && g.item.collapsed)) setRevealed(match.group);
    anchor.current = jumpTo.current = match.id;
    setSelected([match.id]);
  };

  const select = (a: Account, e: React.MouseEvent) => {
    if (suppressClick.current) { suppressClick.current = false; return; }
    focusList();
    const ids = visible.map((x) => x.id);
    if (e.shiftKey && anchor.current != null) {
      const i = ids.indexOf(anchor.current), j = ids.indexOf(a.id);
      if (i >= 0 && j >= 0) { const [s, t] = i < j ? [i, j] : [j, i]; setSelected(ids.slice(s, t + 1)); return; }
    }
    if (e.ctrlKey) { setSelected(selectedIds.has(a.id) ? selected.filter((x) => x !== a.id) : [...selected, a.id]); }
    else setSelected([a.id]);
    anchor.current = a.id;
  };
  const toggle = (a: Account) => {
    focusList();
    setSelected(selectedIds.has(a.id) ? selected.filter((x) => x !== a.id) : [...selected, a.id]);
    anchor.current = a.id;
  };
  const toggleAll = () => setSelected(allOn ? [] : selectable);
  const toggleGroup = (list: Account[]) => {
    const ids = list.filter((a) => includeMain || !a.is_main).map((a) => a.id);
    const on = ids.length > 0 && ids.every((id) => selectedIds.has(id));
    setSelected(on ? selected.filter((id) => !ids.includes(id)) : Array.from(new Set([...selected, ...ids])));
  };

  const needCookieVault = (): boolean => {
    if (!vaultConfigured) { toast("Set up the cookie vault in Settings → Security first.", "warn"); return true; }
    if (!vaultUnlocked) { onNeedUnlock(); return true; }
    return false;
  };

  const join = async (ids: number[] = selected) => {
    if (!ids.length) { toast("Select an account to launch.", "warn"); return; }
    const pid = Number(placeId.trim().match(/\d{3,}/)?.[0] ?? 0);
    if (!pid) { toast("Enter a place ID.", "warn"); return; }
    if (needCookieVault()) return;
    await start(ids,pid,choices=>api.launch(ids, pid, jobId.trim() || null,choices));
  };
  const doFollow = async (target: string, ids = selected) => {
    if (!ids.length) {
      setPickFollow(target);
      return;
    }
    if (needCookieVault()) return;
    await start(ids,0,async choices=>{
      await api.follow(ids, target, choices);
      toast("Joining @" + target + " with " + ids.length + (ids.length === 1 ? " account…" : " accounts…"));
    });
  };
  const openBrowser = async (id: number) => {
    try { const note = await api.openBrowser(id); if (note) toast(note); } catch (e) { toast(String(e), "bad"); }
  };
  const check = async (ids: number[]) => {
    if (!ids.length) return;
    if (!vaultUnlocked && vaultConfigured) { onNeedUnlock(); return; }
    try { await api.checkAccounts(ids); } catch (e) { toast(String(e), "bad"); }
  };
  const remove = async (ids: number[]) => {
    try { await api.removeAccounts(ids); setSelected([]); await refresh(); toast(`Removed ${ids.length} account${ids.length === 1 ? "" : "s"}.`); } catch (e) { toast(String(e), "bad"); }
  };
  const copy = async (text: string, what: string) => {
    try { await writeText(text); toast(`${what} copied.`, "good"); } catch (e) { toast(String(e), "bad"); }
  };
  const copyCookie = async (id: number, what: "cookie" | "password" | "userpass" = "cookie") => {
    if (needCookieVault()) return;
    try {
      const c = await api.cookieReveal(id, undefined, what);
      await writeText(c);
      toast(what === "cookie" ? "Cookie copied. Anyone with it can sign in as this account; clear your clipboard when done." : what === "password" ? "Password copied. Clear your clipboard when done." : "username:password copied. Clear your clipboard when done.", "warn");
    } catch (e) {
      const t = String(e);
      if (t.includes("PASSWORD_REQUIRED")) setDialog({ kind: "copyCookie", id, what });
      else if (!t.includes("Cancelled")) toast(t, "bad");
    }
  };
  const pasteCookie = async (id: number) => {
    if (needCookieVault()) return;
    try {
      const text = await readText();
      const who = await api.cookieSet(id, text ?? "");
      toast(`Cookie stored for ${nameOf(who)}. Checking…`, "good");
    } catch (e) { toast(String(e), "bad"); }
  };
  const setGroupOf = async (ids: number[], g: string) => {
    try { for (const id of ids) await api.updateAccount({ id, group: g }); await refresh(); } catch (e) { toast(String(e), "bad"); }
  };
  const sortAlpha = () => saveLayout(layout.map(g=>({...g,sort:"username",descending:false})));

  // ---- drag to reorder -----------------------------------------------------
  const applyDrop = async (d: DragState) => {
    if (d.over == null || d.ids.includes(d.over)) return;
    const destination = accounts.find(a=>a.id===d.over)?.group;
    if (layout.some(g=>g.name===destination && g.sort!=="manual") &&
        accounts.every(a=>!d.ids.includes(a.id) || a.group===destination)) {
      toast("Choose Manual in this group before dragging account rows.", "warn");
      return;
    }
    const order = accounts.map((a) => a.id);
    const moving = order.filter((id) => d.ids.includes(id));
    const rest = order.filter((id) => !d.ids.includes(id));
    const at = rest.indexOf(d.over) + (d.after ? 1 : 0);
    const next = [...rest.slice(0, at), ...moving, ...rest.slice(at)];
    const target = accounts.find((a) => a.id === d.over);
    try {
      await api.reorderAccounts(next);
      // Dropping into another group moves the accounts there too.
      if (target) for (const id of moving) { const a = accounts.find((x) => x.id === id); if (a && a.group !== target.group) await api.updateAccount({ id, group: target.group }); }
      await refresh();
    } catch (e) { toast(String(e), "bad"); }
  };
  const onRowPointerDown = (a: Account, e: React.PointerEvent) => {
    if (e.button !== 0 || q || (e.target as HTMLElement).closest(".check")) return;
    const ids = selectedIds.has(a.id) && selected.length > 1 ? selected : [a.id];
    dragRef.current = { ids, startX: e.clientX, startY: e.clientY, active: false, over: null, after: false };
    const move = (ev: PointerEvent) => {
      const d = dragRef.current; if (!d) return;
      if (!d.active && Math.hypot(ev.clientX - d.startX, ev.clientY - d.startY) < 7) return;
      const el = (document.elementFromPoint(ev.clientX, ev.clientY) as HTMLElement | null)?.closest<HTMLElement>(".acct");
      const over = el ? Number(el.dataset.id) : null;
      const after = el ? ev.clientY > el.getBoundingClientRect().top + el.offsetHeight / 2 : false;
      dragRef.current = { ...d, active: true, over, after };
      setDrag(dragRef.current);
      // Scroll the list when the pointer nears its edges.
      const list = document.querySelector<HTMLElement>(".accounts .list");
      if (list) { const r = list.getBoundingClientRect(); if (ev.clientY < r.top + 28) list.scrollTop -= 14; else if (ev.clientY > r.bottom - 28) list.scrollTop += 14; }
    };
    const up = () => {
      window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", up); window.removeEventListener("pointercancel", up);
      const d = dragRef.current; dragRef.current = null; setDrag(null);
      if (d?.active) { suppressClick.current = true; window.setTimeout(() => { suppressClick.current = false; }, 0); void applyDrop(d); }
    };
    window.addEventListener("pointermove", move); window.addEventListener("pointerup", up); window.addEventListener("pointercancel", up);
  };

  const countersVisible = (a: Account) =>
    a.counter_display === "Follow" ? showCounters : a.counter_display === "Show";
  const setDisplay = async (list: Account[], counter_display: Account["counter_display"]) => {
    try {
      for (const a of list) {
        if (a.counter_display !== counter_display)
          await api.updateAccount({ id: a.id, counter_display });
      }
      if (counter_display === "Show" && !snap?.settings.rogue_enabled)
        toast("Turn on tracking in Rogue Lineage for new readings.");
    } catch (e) {
      toast(String(e), "bad");
    } finally {
      await refresh();
    }
  };

  // ---- right-click menu ------------------------------------------------------
  const openMenu = (a: Account, e: React.MouseEvent) => {
    e.preventDefault();
    const ids = selectedIds.has(a.id) ? selected : [a.id];
    if (!selectedIds.has(a.id)) setSelected([a.id]);
    setMenu({ x: e.clientX, y: e.clientY, ids });
  };
  const updateReads=async(list:Account[],patch:Partial<Account["hud_reads"]>)=>{
    try {
      for (const a of list) await api.updateAccount({id:a.id,hud_reads:{...a.hud_reads,...patch}});
      await refresh();
      if(!snap?.settings.rogue_enabled && Object.values(patch).some(Boolean))
        toast("Saved. Use Resume HUD to start reading.");
    }catch(e){toast(String(e),"bad");await refresh()}
  };
  const menuItems = (ids: number[]): MenuItem[] => {
    const menuIds = new Set(ids);
    const list = accounts.filter((a) => menuIds.has(a.id));
    const a = list.length === 1 ? list[0]! : null;
    const n = list.length;
    const showing = list.every(countersVisible);
    const readSwitch = (label:string, key:keyof Account["hud_reads"], icon:React.ReactNode):MenuItem => {
      const all=list.every(x=>x.hud_reads[key]);
      const any=list.some(x=>x.hud_reads[key]);
      return { label, icon, hint: all?"On":any?"Mixed":"Off", keepOpen:true,
        onClick:()=>updateReads(list, { [key]: !all }) };
    };
    const copySub: MenuItem[] = a ? [
      { label: "Username", onClick: () => copy(a.username, "Username") },
      ...(a.alias ? [{ label: "Alias", onClick: () => copy(a.alias, "Alias") }] : []),
      { label: "User ID", disabled: !a.roblox_user_id, onClick: () => copy(String(a.roblox_user_id), "User ID") },
      { label: "Profile link", disabled: !a.roblox_user_id, onClick: () => copy(`https://www.roblox.com/users/${a.roblox_user_id}/profile`, "Profile link") },
      { sep: true },
      { label: "Cookie", icon: <KeyRound />, disabled: !a.has_cookie, onClick: () => copyCookie(a.id) },
      { label: "Password", icon: <KeyRound />, disabled: !a.has_password, hint: a.has_password ? undefined : "added by cookie", onClick: () => copyCookie(a.id, "password") },
      { label: "username:password", icon: <KeyRound />, disabled: !a.has_password, onClick: () => copyCookie(a.id, "userpass") },
    ] : [
      { label: "Usernames", onClick: () => copy(list.map((x) => x.username).join("\n"), `${n} usernames`) },
      { label: "User IDs", onClick: () => copy(list.map((x) => x.roblox_user_id ?? "").filter(Boolean).join("\n"), "User IDs") },
    ];
    return [
      { label: n > 1 ? `Join Server (${n})` : "Join Server", icon: <Play />, onClick: () => join(ids) },
      { label: "Open Browser", icon: <Globe />, disabled: !a, onClick: () => a && openBrowser(a.id) },
      { label: n > 1 ? `Check sign-in (${n})` : "Check sign-in", icon: <RefreshCw />, onClick: () => check(ids) },
      { sep: true },
      { label: "Apply macro folder", icon: <Keyboard />, hint: n > 1 ? String(n) : undefined,
        onClick: () => setDialog({ kind: "applyFolder", ids }) },
      { label:"HUD readings",icon:<SlidersHorizontal/>,sub:[
        readSwitch("Lives","lives",<Heart/>),
        readSwitch("Days","days",<Sun/>),
        readSwitch("Silver","silver",<Coins/>),
        {sep:true},
        {label:"Turn all off",icon:<Pause/>,onClick:()=>updateReads(list,{lives:false,days:false,silver:false})},
        {label:"Turn all on",icon:<Power/>,onClick:()=>updateReads(list,{lives:true,days:true,silver:true})},
      ]},
      { label: (showing ? "Hide counters" : "Show counters") + (n > 1 ? " (" + n + ")" : ""),
        icon: <Heart />, onClick: () => setDisplay(list, showing ? "Hide" : "Show") },
      ...(list.some(x => x.counter_display !== "Follow") ? [
        { label: "Follow heart toggle", icon: <RefreshCw />, onClick: () => setDisplay(list, "Follow") }
      ] : []),
      { sep: true },
      { label: "Copy", icon: <Copy />, sub: copySub },
      { label: "Paste cookie", icon: <ClipboardPaste />, disabled: !a, hint: a ? undefined : "one account", onClick: () => a && pasteCookie(a.id) },
      { sep: true },
      ...(a ? [
        { label: a.is_main ? "Unset Main" : "Set as Main", icon: <Crown />, onClick: async () => { await api.setMain(a.is_main ? null : a.id); await refresh(); } },
        { label: a.favorite ? "Remove favorite" : "Favorite", icon: <Star />, onClick: async () => { await api.updateAccount({ id: a.id, favorite: !a.favorite }); await refresh(); } },
        { label: a.full_quality ? "Use performance settings" : "Full quality", icon: <Gauge />, disabled: a.is_main, onClick: async () => { await api.updateAccount({ id: a.id, full_quality: !a.full_quality }); await refresh(); } },
      ] as MenuItem[] : []),
      { label: "Move to group", icon: <FolderInput />, sub: [
        ...groups.map((g) => ({ label: g, onClick: () => setGroupOf(ids, g) })),
        ...(groups.length ? [{ sep: true }] : []),
        { label: "No group", onClick: () => setGroupOf(ids, "") },
        { label: "New group…", onClick: () => setDialog({ kind: "newGroup", ids }) },
      ] },
      { label: "Sort all by username", icon: <ArrowDownAZ />, onClick: sortAlpha },
      { sep: true },
      { label: "Remove cookie", icon: <CookingPot />, disabled: !a || !a.has_cookie, onClick: () => a && setDialog({ kind: "removeCookie", id: a.id }) },
      { label: n > 1 ? `Remove ${n} accounts` : "Remove account", icon: <Trash2 />, danger: true, onClick: () => setDialog({ kind: "remove", ids }) },
    ];
  };

  const placeHint = (() => {
    switch (place.state) {
      case "loading": return <span className="muted">Looking up the place…</span>;
      case "ok": return <span><b>{place.game!.name}</b>{place.game!.creator ? <span className="muted"> · by {place.game!.creator}</span> : null}</span>;
      case "unknown": return <span className="bad">No Roblox place has that ID.</span>;
      case "error": return <span className="warn" title={place.error}>Could not look up the place right now.</span>;
      default: return <span className="muted">Type a place ID or paste a game link.</span>;
    }
  })();

  if (!accounts.length && !targeted && snap) return <>
    {showGames&&<Modal title="Recent games" onClose={()=>setShowGames(false)}><Recent compact active={placeId} pick={id=>{choosePlace(id);setShowGames(false)}}/></Modal>}
    <Welcome pick={choosePlace} go={v=>v==="recent"?setShowGames(true):go(v)} add={()=>setDialog({kind:"add"})} load={()=>setDialog({kind:"import"})} />
    {dialog?.kind==="add" && <AddAccountDialog onClose={()=>setDialog(null)} onImport={()=>setDialog({kind:"import"})} />}
    {dialog?.kind==="import" && <ImportDialog onClose={()=>setDialog(null)} />}
  </>;
  return (
    <div className={`accounts manager ${drag?.active ? "dragging" : ""}`}>
      <div className="toolbar">
        <strong className="table-name">Accounts <small>{visible.length}</small></strong>
        <div className="row grow" style={{ position: "relative" }}>
          <Search style={{ position: "absolute", left: 10, width: 15, height: 15, color: "var(--muted)", pointerEvents: "none" }} />
          <input className="input grow" style={{ paddingLeft: 32 }} placeholder="Filter accounts…" value={q} onChange={(e) => setQ(e.target.value)} />
        </div>
        {groups.length > 0 && (
          <select className="select" value={filterGroup} onChange={(e) => setGroup(e.target.value)}>
            <option value="">All groups ({accounts.length})</option>
            {groups.map((g) => <option key={g} value={g}>{g} ({groupCounts.get(g)})</option>)}
          </select>
        )}
        <Btn className="pause-hud" title={snap?.settings.rogue_enabled?"Pause HUD readings for every account":"Enable HUD readings using each account's saved switches"}
          onClick={()=>saveSettings({rogue_enabled:!snap?.settings.rogue_enabled}).catch(e=>toast(String(e),"bad"))}>
          {snap?.settings.rogue_enabled?<><Pause/>Pause all</>:<><Power/>Resume HUD</>}
        </Btn>
        <Btn icon className="show-counters" aria-pressed={showCounters} aria-label="Show lives, days and silver on Accounts"
          title={showCounters ? "Hide lives, days & silver by default · right-click a row to override" : "Show lives, days & silver by default · right-click a row to override"}
          onClick={() => saveSettings({ rogue_show: !showCounters }).catch(e => toast(String(e), "bad"))}><Heart /></Btn>
        <Btn onClick={() => check(selected.length ? selected : accounts.map((a) => a.id))} title="Check sign-in (selected, or all)"><RefreshCw />Check</Btn>
        <Btn data-tour="import" onClick={() => setDialog({ kind: "import" })}><Download />Import</Btn>
      </div>

      <div className="list" data-tour="list" ref={listRef} tabIndex={-1}
        onKeyDown={jumpByName} onBlur={() => { typed.current.prefix = ""; }}>
        <div className="account-head">
          <label className="check" title={allOn ? "Clear selection" : "Select all shown accounts"}>
            <input type="checkbox" aria-label="Select all shown accounts" checked={allOn} ref={(el) => { if (el) el.indeterminate = someOn; }} onChange={toggleAll} />
            <span className="box" />
          </label>
          <span title="Select a row and type the start of a username to jump to it">Username</span><span>Alias</span><span>Description</span><span className="stat-label">Status</span>
        </div>
        {accounts.length === 0 ? (
          <div className="empty"><div><b>Your game is selected.</b><p>Add or import an account to join.</p><Btn kind="primary" onClick={()=>setDialog({kind:"add"})}><Plus/>Add account</Btn></div></div>
        ) : grouped.length === 0 ? (
          <div className="empty"><div>No accounts match.</div></div>
        ) : grouped.map(({item, list}) => {
          const g = item.name;
          const gIds = list.filter((a) => includeMain || !a.is_main).map((a) => a.id);
          const gOn = gIds.length > 0 && gIds.every((id) => selectedIds.has(id));
          return (
            <div key={g} data-section={g} className={`group-block ${drop?.from===g?"group-moving":""} ${drop?.to===g ? (drop.after?"group-after":"group-before"):""}`}>
              <GroupHeader layout={item} count={list.length} label={g || (groups.length ? "No group" : "All accounts")}
                checked={gOn} partial={!gOn && gIds.some(id=>selectedIds.has(id))} toggle={()=>toggleGroup(list)}
                change={patch=>changeGroup(g,patch)} grip={layout.length>1 && !q && !filterGroup ? grip(g) : undefined}/>
              {!item.collapsed && list.map((a) => {
                const ls = launchStatus[a.id];
                const sub = subtitle(a, hide, ls);
                const on = selectedIds.has(a.id);
                const showHud = countersVisible(a);
                const dropCls = drag?.active && drag.over === a.id && !drag.ids.includes(a.id) ? (drag.after ? "drop-after" : "drop-before") : "";
                const moving = drag?.active && drag.ids.includes(a.id);
                return (
                  <div key={a.id} data-id={a.id} data-life={showHud ? lifeColor(a) : undefined} className={`acct ${showHud?"has-rogue":""} ${on ? "selected" : ""} ${dropCls} ${moving ? "moving" : ""}`}
                    onClick={(e) => select(a, e)} onDoubleClick={() => { setSelected([a.id]); void join([a.id]); }}
                    onContextMenu={(e) => openMenu(a, e)} onPointerDown={(e) => onRowPointerDown(a, e)}>
                    <label className="check" onClick={(e) => e.stopPropagation()} onDoubleClick={(e) => e.stopPropagation()}>
                      <input type="checkbox" checked={on} onChange={() => toggle(a)} />
                      <span className="box" />
                    </label>
                    <div className="user-cell" title={hide ? undefined : a.username + (a.last_used ? " · Last used " + ago(a.last_used) : "")}>
                      <Avatar name={hide ? "?" : a.username} seed={a.id} src={hide ? null : a.avatar_url}/>
                      <b className="ellipsis">{nameOf(a.username)}</b>
                      {(a.is_main || a.premium) && <Crown className="warn" aria-label={a.is_main ? "Main account" : "Premium"}/>}
                      {a.favorite && <Star className="warn" aria-label="Favorite"/>}
                      {a.full_quality && !a.is_main && <Gauge aria-label="Full quality"/>}
                    </div>
                    <span className="ellipsis cell" title={a.alias}>{a.alias || <i>—</i>}</span>
                    <span className={`ellipsis cell ${ls?.state === "Failed" ? "bad" : ""}`} title={a.notes || sub}>{ls && ls.state !== "Running" && ls.message ? ls.message : a.notes || <i>—</i>}</span>
                    <div className="acct-state">
                      <StatusBadge a={a}/>
                      {showHud&&<Counters a={a}/>}
                      <span className="balance">{a.client === "Running" ? <span className="accent">● In game</span> : a.robux != null ? "R$ " + a.robux.toLocaleString() : a.has_cookie ? <KeyRound aria-label="Cookie stored"/> : null}</span>
                    </div>
                  </div>
                );
              })}
            </div>
          );
        })}
      </div>

      <div className="account-tools">
        <Btn data-tour="add" kind="primary" onClick={()=>setDialog({kind:"add"})}><Plus/>Add account</Btn>
        <Btn disabled={!selected.length} onClick={()=>setDialog({kind:"remove",ids:selected})}><Trash2/>Remove</Btn>
        <label className="hide-names"><input type="checkbox" checked={hide} onChange={()=>saveSettings({hide_usernames:!hide})}/>Hide usernames</label>
        <Btn disabled={!one} onClick={()=>one && openBrowser(one.id)}><Globe/>Open browser</Btn>
      </div>
      <aside className="details command" data-tour="details">
        <section className="join-panel" data-tour="launch">
          <div className="place-title">
            <Gamepad2/><strong className="ellipsis">{place.state==="ok"?placeHint:(snap?.games.find(g=>String(g.place_id)===placeId)?.name||placeHint)}</strong>
            <Btn icon title="Recent games" aria-label="Recent games" onClick={()=>setShowGames(true)}><History/></Btn>
            <Btn icon title="Save place and follow target as defaults" aria-label="Save launch defaults" onClick={async()=>{const p=placeId.match(/\d{3,}/)?.[0];if(!p)return toast("Enter a place ID.","warn");await saveSettings({saved_place:p,saved_follow:follow.trim()});toast("Launch defaults saved.")}}><Bookmark/></Btn>
          </div>
          <div className="id-pair">
            <label>Place ID<input className="input mono" placeholder="ID or link" value={placeId} onChange={e=>setPlaceId(e.target.value)} onKeyDown={e=>e.key==="Enter"&&join()}/></label>
            <label>Job ID<input className="input mono" placeholder="Optional" value={jobId} onChange={e=>setJobId(e.target.value)} onKeyDown={e=>e.key==="Enter"&&join()}/></label>
          </div>
          <div className="id-pair presets">
            <select aria-label="Saved games" className="select" value="" onChange={e=>{if(e.target.value)choosePlace(Number(e.target.value))}}>
              <option value="">Saved games</option>
              {snap?.games.map(g=><option key={g.place_id} value={g.place_id}>{g.name || "Game"} · {g.place_id}</option>)}
            </select>
            <select aria-label="Scripts for next launch" className="select" value={mode} onChange={e=>setMode(e.target.value)}>
              <option value="default">AHK · {snap?.settings.ask_scripts?"Review":"Auto"}</option>
              <option value="skip">Skip once</option><option value="ask">Choose once</option><option value="run">Run enabled once</option>
            </select>
          </div>
          <div className="command-row">
            <Btn kind="primary" onClick={()=>join()} disabled={!selected.length||place.state==="unknown"} title={selected.length ? "Launch selected accounts" : "Select an account to launch"}><Play/>Join Server{selected.length>1?" ("+selected.length+")":""}</Btn>
            <Btn onClick={()=>setScripts(true)}><Keyboard/>AHK</Btn>
          </div>
          <div className="command-row">
            <UsernameInput value={follow} change={setFollow} submit={doFollow} hasSource={!!selected.length}/>
          </div>
          {follow.trim() && !selected.length && <div className="follow-hint">Click Follow to choose a launch account.</div>}
        </section>
        <QuickEdit a={one} count={selected.length} hide={hide} show={!!one&&countersVisible(one)} />
        <div className="bottom-pair">
          <Btn onClick={()=>go("settings")}><Palette/>Edit theme</Btn>
          <Btn disabled={!one} onClick={()=>setControls(true)}><SlidersHorizontal/>Account control</Btn>
        </div>
      </aside>
      {pickFollow && <FollowPicker target={pickFollow} cancel={()=>setPickFollow(null)} confirm={id=>{
        setSelected([id]);
        setPickFollow(null);
        void doFollow(pickFollow,[id]);
      }}/>}
      {showGames&&<Modal title="Recent games" onClose={()=>setShowGames(false)}><div className="game-picker"><Recent compact active={placeId} pick={id=>{choosePlace(id);setShowGames(false)}}/></div></Modal>}
      {scripts&&<Modal title="AHK scripts" onClose={()=>setScripts(false)}>
        {one?<AccountScripts id={one.id} manage={()=>go("scripts")}/>:<Btn onClick={()=>go("scripts")}><Keyboard/>Manage AHK scripts</Btn>}
      </Modal>}
      {controls&&one&&<Modal title="Account control" onClose={()=>setControls(false)}>
        <div className="details account-options">
          <Details a={one} onOpenBrowser={()=>openBrowser(one.id)} onCheck={()=>check([one.id])} onRemove={()=>{setControls(false);setDialog({kind:"remove",ids:[one.id]})}}/>
        </div>
      </Modal>}
      {review && <Review request={review} close={()=>setReview(null)}/>}
      {dialog?.kind === "applyFolder" && <ApplyMacroFolder initialTargets={dialog.ids}
        close={() => setDialog(null)} manage={() => { setDialog(null); go("scripts"); }}/>}
      {menu && <ContextMenu x={menu.x} y={menu.y} items={menuItems(menu.ids)} onClose={() => setMenu(null)} />}
      {dialog?.kind === "add" && <AddAccountDialog onClose={() => setDialog(null)} onImport={() => setDialog({ kind: "import" })} />}
      {dialog?.kind === "import" && <ImportDialog onClose={() => setDialog(null)} />}
      {dialog?.kind === "copyCookie" && <RevealCookieDialog id={dialog.id} what={dialog.what} name={nameOf(accounts.find((a) => a.id === dialog.id)?.username ?? "")} needPassword onClose={() => setDialog(null)} />}
      {dialog?.kind === "newGroup" && <NewGroupDialog onClose={() => setDialog(null)} onCreate={(g) => setGroupOf(dialog.ids, g)} />}
      {dialog?.kind === "remove" && <ConfirmDialog danger title="Remove account" text={`Remove ${dialog.ids.length === 1 ? nameOf(accounts.find((a) => a.id === dialog.ids[0])?.username ?? "") : dialog.ids.length + " accounts"} from RAM? Any stored cookie is deleted from this PC; the Roblox account itself is not affected.`} onYes={() => remove(dialog.ids)} onClose={() => setDialog(null)} />}
      {dialog?.kind === "removeCookie" && <ConfirmDialog danger title="Remove cookie" text="Delete the stored cookie for this account? The account stays in the list." onYes={async () => { await api.cookieRemove(dialog.id); await refresh(); }} onClose={() => setDialog(null)} />}
    </div>
  );
}

function QuickEdit({a,count,hide,show}:{a:Account|null;count:number;hide:boolean;show:boolean}) {
  const {refresh,toast,nameOf} = useApp();
  const [alias, setAlias] = useState("");
  const [notes, setNotes] = useState("");
  useEffect(()=>setAlias(a?.alias??""),[a?.id,a?.alias]);
  useEffect(()=>setNotes(a?.notes??""),[a?.id,a?.notes]);
  const save=async (key:"alias"|"notes")=>{
    if(!a)return;
    try {
      await api.updateAccount({id:a.id,[key]:key==="alias"?alias:notes});
      await refresh();
      toast(key==="alias"?"Alias saved":"Description saved","good");
    } catch(e){toast(String(e),"bad")}
  };
  return <section className="quick-edit">
    <div className="profile-title">
      {a && <Avatar name={hide?"?":a.username} seed={a.id} src={hide?null:a.avatar_url}/>}
      <strong className="ellipsis">{a?nameOf(a.username):count?count+" accounts selected":"Select an account"}</strong>
      {a&&<StatusBadge a={a}/>}
    </div>
    {a&&show&&<Counters a={a}/>}
    <div className="command-row">
      <input className="input" disabled={!a} aria-label="Alias" value={alias} placeholder="Alias" onChange={e=>setAlias(e.target.value)} onKeyDown={e=>e.key==="Enter"&&save("alias")}/>
      <Btn disabled={!a||alias===a.alias} onClick={()=>save("alias")}>Set alias</Btn>
    </div>
    <label className="description">Description
      <textarea className="textarea" rows={3} disabled={!a} value={notes} onChange={e=>setNotes(e.target.value)} placeholder={a?"Notes for this account":"Choose one account to edit"}/>
    </label>
    <Btn disabled={!a||notes===a.notes} onClick={()=>save("notes")}>Set description</Btn>
  </section>;
}

function NewGroupDialog({ onClose, onCreate }: { onClose: () => void; onCreate: (name: string) => void }) {
  const [name, setName] = useState("");
  const go = () => { if (name.trim()) { onCreate(name.trim()); onClose(); } };
  return (
    <Modal title="New group" onClose={onClose} footer={<><Btn onClick={onClose}>Cancel</Btn><Btn kind="primary" onClick={go} disabled={!name.trim()}>Move</Btn></>}>
      <Field label="Group name"><input className="input" autoFocus value={name} onChange={(e) => setName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && go()} placeholder="e.g. Healers" /></Field>
    </Modal>
  );
}

function Details({ a, onOpenBrowser, onCheck, onRemove }: { a: Account; onOpenBrowser: () => void; onCheck: () => void; onRemove: () => void }) {
  const { refresh, toast, snap, nameOf } = useApp();
  const [alias, setAlias] = useState(a.alias);
  const [notes, setNotes] = useState(a.notes);
  const [grp, setGrp] = useState(a.group);
  const [fps, setFps] = useState(a.fps_cap == null ? "" : String(a.fps_cap));
  useEffect(() => { setAlias(a.alias); setNotes(a.notes); setGrp(a.group); setFps(a.fps_cap == null ? "" : String(a.fps_cap)); }, [a.id, a.alias, a.notes, a.group, a.fps_cap]);
  const save = async (patch: Parameters<typeof api.updateAccount>[0]) => { try { await api.updateAccount(patch); await refresh(); } catch (e) { toast(String(e), "bad"); } };
  const t = tone(a.sign_in.state);
  const perfOn = !!snap?.graphics.enabled;
  const hide = !!snap?.settings.hide_usernames;
  const browserName = snap?.browser_name || "browser";
  return (
    <>
      <div className="head">
        <Avatar lg name={hide ? a.username.slice(0, 1) : a.username} seed={a.id} src={a.avatar_url} />
        <div className="t grow">
          <b className="ellipsis">{nameOf(a.username)}</b>
          <span className="ellipsis">{!hide && a.display_name && a.display_name !== a.username ? `${a.display_name} · ` : ""}{hide ? "ID hidden" : a.roblox_user_id ? `ID ${a.roblox_user_id}` : "ID unknown"}</span>
        </div>
      </div>
      <label className="row">
        <span className="grow">Counters</span>
        <select className="select" aria-label="Counters for this account"
          value={a.counter_display}
          onChange={e => save({ id: a.id, counter_display: e.target.value as Account["counter_display"] })}>
          <option value="Follow">Follow heart toggle</option>
          <option value="Show">Always show</option>
          <option value="Hide">Always hide</option>
        </select>
      </label>
      {(a.counter_display === "Show" || (a.counter_display === "Follow" && (snap?.settings.rogue_show ?? (a.rogue||snap?.settings.rogue_enabled))))&&<div>
        <div className="row"><Counters a={a}/></div>
        <div className="hint">{a.rogue?"Last confirmed "+new Date(a.rogue.at*1000).toLocaleString():"Waiting for a Rogue Lineage reading"}</div>
      </div>}
      <div className="chips">
        <span className={`badge ${t}`} title={a.sign_in.detail}><span className="dot" />{a.checking ? "Checking…" : signInLabel(a.sign_in.state)}{a.sign_in.last_check ? ` · ${ago(a.sign_in.last_check)}` : ""}</span>
        {a.robux != null && <span className="badge accent">R$ {a.robux.toLocaleString()}</span>}
        {a.premium && <span className="badge warn">Premium</span>}
        {a.client === "Running" && <span className="badge good">In game</span>}
        {!a.has_cookie ? <span className="badge muted">no cookie</span>
          : a.has_password ? <span className="badge muted" title="Signed in with username and password. The password is saved in the vault, so both it and the cookie can be copied (right-click → Copy)."><KeyRound style={{ width: 11, height: 11 }} />login + password</span>
          : a.method === "Login" ? <span className="badge muted" title="Signed in through the browser. Only the session cookie is stored; no password was saved."><KeyRound style={{ width: 11, height: 11 }} />browser sign-in</span>
          : <span className="badge muted" title="Added from a cookie. Only the session cookie is stored; there is no password to copy."><KeyRound style={{ width: 11, height: 11 }} />cookie only</span>}
      </div>
      {a.sign_in.detail && a.sign_in.state !== "Verified" && <div className="hint">{a.sign_in.detail}</div>}

      <div className="actions">
        <Btn kind="primary" onClick={onOpenBrowser} title={`Open roblox.com in ${browserName}, signed in as this account (its own profile). A sign-in done there is saved automatically.`}><Globe />Open Browser</Btn>
        <Btn onClick={onCheck} disabled={a.checking}><RefreshCw />Check</Btn>
      </div>
      <div className="hint">Right-click the account for copy, paste cookie, groups and remove.</div>

      <Field label="Alias">
        <div className="inline"><input className="input" value={alias} onChange={(e) => setAlias(e.target.value)} onKeyDown={(e) => e.key === "Enter" && save({ id: a.id, alias })} placeholder="A name only you see" /><Btn sm onClick={() => save({ id: a.id, alias })} disabled={alias === a.alias}>Set</Btn></div>
      </Field>
      <Field label="Group">
        <div className="inline"><input className="input" value={grp} onChange={(e) => setGrp(e.target.value)} onKeyDown={(e) => e.key === "Enter" && save({ id: a.id, group: grp })} placeholder="e.g. Farm" /><Btn sm onClick={() => save({ id: a.id, group: grp })} disabled={grp === a.group}>Set</Btn></div>
      </Field>
      <Field label="Description">
        <textarea className="textarea" rows={3} value={notes} onChange={(e) => setNotes(e.target.value)} placeholder="Notes…" />
        <div><Btn sm onClick={() => save({ id: a.id, notes })} disabled={notes === a.notes}>Set description</Btn></div>
      </Field>
      <Toggle checked={a.is_main} onChange={async (v) => { await api.setMain(v ? a.id : null); await refresh(); }} label="Main account" hint="Left out of Select All, and never given the performance settings." />
      <Toggle checked={a.favorite} onChange={(v) => save({ id: a.id, favorite: v })} label="Favorite" />
      {!a.is_main && (
        <>
          <Toggle checked={a.full_quality} onChange={(v) => save({ id: a.id, full_quality: v })} label="Full quality" hint={perfOn ? "Keeps the user's own graphics for this account; the FPS cap still applies." : "Performance settings are off (Settings → Performance), so this changes nothing yet."} />
          <Field label="FPS cap for this account" hint={perfOn ? "Blank uses the global cap." : "Takes effect when performance settings are on."}>
            <div className="inline"><input className="input" style={{ maxWidth: 110 }} type="number" min={5} max={360} placeholder="global" value={fps} onChange={(e) => setFps(e.target.value)} onKeyDown={(e) => e.key === "Enter" && save({ id: a.id, fps_cap: fps.trim() ? Math.max(5, Math.min(360, Number(fps))) : null, clear_fps_cap: !fps.trim() })} /><Btn sm onClick={() => save({ id: a.id, fps_cap: fps.trim() ? Math.max(5, Math.min(360, Number(fps))) : null, clear_fps_cap: !fps.trim() })} disabled={(fps.trim() ? Number(fps) : null) === a.fps_cap}>Set</Btn></div>
          </Field>
        </>
      )}
      <div><Btn kind="danger" sm onClick={onRemove}><Trash2 />Remove account</Btn></div>
    </>
  );
}

function FollowPicker({target, cancel, confirm}: {
  target: string; cancel: () => void; confirm: (id: number) => void;
}) {
  const { accounts, nameOf, settings } = useApp();
  const [query, search] = useState("");
  const [id, pick] = useState<number | null>(null);
  const shown = accounts.filter(a =>
    [nameOf(a.username), settings?.hide_usernames ? "" : a.alias, a.group]
      .join(" ").toLowerCase().includes(query.trim().toLowerCase())
  );
  const chosen = shown.find(a => a.id === id);
  return <Modal title={"Follow @" + target} onClose={cancel} footer={<>
    <Btn onClick={cancel}>Cancel</Btn>
    <Btn kind="primary" disabled={!chosen} onClick={()=>{ if (chosen) confirm(chosen.id); }}>
      Follow @{target}
    </Btn>
  </>}>
    <div>Choose which of your accounts will join this player.</div>
    <input className="input" autoFocus placeholder="Search accounts or groups" aria-label="Search accounts or groups"
      value={query} onChange={e=>{search(e.target.value);pick(null)}}/>
    <div className="follow-picker" role="group" aria-label="Launch account">
      {shown.map(a=><button key={a.id} type="button" aria-pressed={id===a.id} onClick={()=>pick(a.id)}>
        <Avatar seed={a.id} name={nameOf(a.username)} src={settings?.hide_usernames ? null : a.avatar_url}/>
        <span className="grow ellipsis">{nameOf(a.username)}
          <small className="muted ellipsis">{[settings?.hide_usernames ? "" : a.alias,a.group].filter(Boolean).join(" · ")}</small>
        </span>
        <small className="muted">{a.client_pid ? "In game" : !a.has_cookie ? "Sign in needed" : ""}</small>
        {id===a.id && <Check size={16}/>}
      </button>)}
      {!shown.length && <p className="muted">No matching accounts</p>}
    </div>
  </Modal>;
}
