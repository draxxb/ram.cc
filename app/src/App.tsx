import { useEffect, useRef, useState } from "react";
import { Users, Activity, Settings as SettingsIcon, Lock, Unlock, ShieldOff, Stethoscope, ArrowDownToLine } from "lucide-react";
import { api } from "./api";
import { AppProvider, useApp } from "./store";
import { Toasts } from "./components";
import { AccountsView } from "./views/Accounts";
import { SettingsView } from "./views/Settings";
import { ClientsView } from "./views/Clients";
import { DiagnosticsView } from "./views/Diagnostics";
import { UpdateDialog, WhatsNewDialog } from "./views/Updates";
import { Tour } from "./views/Tour";
import { VaultUnlockDialog } from "./dialogs";
import "./styles/ui.css";
import "./styles/app.css";
import "./styles/glass.css";
import "./styles/manager.css";
import { Heart } from "lucide-react";
import { Rogue } from "./views/Rogue";
import { Keyboard, History, ArrowLeftRight } from "lucide-react";
import { GlassControl, Scripts, Transfer, Player, Waves } from "./views/Glass";

type View = "rogue" | "scripts" | "transfer" | "player" | "accounts" | "clients" | "diagnostics" | "settings";

function Shell() {
  const { snap, accounts, selected, setSelected, toasts, dismissToast, refresh, update, crashCount, saveSettings } = useApp();
  const [expanded, expand] = useState(() => localStorage.getItem("ram-expanded") === "1");
  const [view, setView] = useState<View>("accounts");
  const [unlock, setUnlock] = useState(false);
  const [showUpdate, setShowUpdate] = useState(false);
  // The tutorial: the step it opens at, or null while closed. It opens by
  // itself the first time RAM runs and from the bottom of Settings.
  const [tour, setTour] = useState<number | null>(null);
  const tourOffered = useRef(false);
  useEffect(() => {
    if (!snap || tourOffered.current) return;
    tourOffered.current = true;
    if (!snap.settings.tour_seen) setTour((t) => t ?? 0);
  }, [snap]);
  const endTour = () => {
    setTour(null);
    setView("accounts");
    if (snap && !snap.settings.tour_seen) void saveSettings({ tour_seen: true });
  };
  const vault = snap?.vault;
  // A new version found at launch is announced once: Update now or Later.
  // One found hours into a session only lights the sidebar pill, so a
  // dialog never lands on top of whatever the user is doing.
  const born = useRef(Date.now());
  const announced = useRef(false);
  useEffect(() => {
    if (announced.current || !update || update.state !== "available") return;
    // The tutorial goes first; the offer follows when it closes.
    if (tour !== null) return;
    if (Date.now() - born.current > 300_000) return;
    announced.current = true;
    setShowUpdate(true);
  }, [update, tour]);
  // The webview's own right-click menu (Back, Refresh, Print) has no place
  // in an app; text fields keep theirs for copy and paste.
  useEffect(() => {
    const block = (e: MouseEvent) => { const el = e.target as HTMLElement; if (!el.closest("input, textarea")) e.preventDefault(); };
    window.addEventListener("contextmenu", block);
    return () => window.removeEventListener("contextmenu", block);
  }, []);
  // Dev hook for screenshots (env vars; no effect in normal use).
  const [hinted, setHinted] = useState(false);
  useEffect(() => {
    if (hinted || !snap) return;
    setHinted(true);
    api.startHint().then(([v, first, dialog]) => {
      if (v === "rogue" || v === "scripts" || v === "player" || v === "transfer" || v === "clients" || v === "settings" || v === "accounts" || v === "diagnostics") setView(v);
      if (first && snap.accounts.length) setSelected([snap.accounts[0]!.id]);
      if (dialog.startsWith("tour")) setTour(Number(dialog.split(":")[1] ?? 0) || 0);
      else if (dialog === "bottom") window.setTimeout(() => document.querySelector(".settings")?.scrollTo(0, 1e6), 400);
      else if (dialog) window.dispatchEvent(new CustomEvent("ram-start-dialog", { detail: dialog }));
    }).catch(() => {});
  }, [snap, hinted, setSelected]);
  const valid = accounts.filter((a) => a.sign_in.state === "Verified").length;
  const invalid = accounts.filter((a) => a.sign_in.state === "SignedOut").length;
  const running = accounts.filter((a) => a.client === "Running").length;
  // "What's new" once after an update: the stored seen_version lags the running one.
  const whatsNew = !!snap && snap.settings.seen_version !== "" && snap.settings.seen_version !== snap.version;

  const vaultPill = vault && (
    <div
      data-tour="vault"
      className={`vault-pill ${!vault.configured ? "" : vault.unlocked ? "unlocked" : "locked"}`}
      onClick={() => (vault.configured && !vault.unlocked ? setUnlock(true) : setView("settings"))}
      title={vault.configured ? (vault.unlocked ? "Vault unlocked" : "Vault locked — click to unlock") : "No cookie vault yet"}
    >
      {!vault.configured ? <ShieldOff /> : vault.unlocked ? <Unlock /> : <Lock />}
      <span className="grow ellipsis">
        {!vault.configured ? "No vault" : vault.unlocked ? `Vault · ${vault.cookies} cookie${vault.cookies === 1 ? "" : "s"}` : "Vault locked"}
      </span>
    </div>
  );
  const tabs: Array<[View, string, React.ReactNode]> = [["accounts", "Accounts", <Users />], ["scripts", "AHK scripts", <Keyboard />], ["rogue","Rogue Lineage",<Heart />], ["clients", "Clients", <Activity />], ["player", "Player Rollback", <History />], ["diagnostics", "Diagnostics", <Stethoscope />], ["settings", "Settings", <SettingsIcon />]];

  return (
    <div className={view === "accounts" && accounts.length && !expanded ? "shell slim" : "shell"}>
      <Waves /><aside className="sidebar">
        <button type="button" className="brand" disabled={view !== "accounts" || !accounts.length}
          title={view==="accounts" && accounts.length ? (expanded ? "Collapse sidebar" : "Expand sidebar") : "RAM Glass"}
          onClick={()=>{localStorage.setItem("ram-expanded", expanded ? "0" : "1");expand(!expanded)}}>
          <div className="gem"><i /></div><b>RAM <em>Glass</em></b>
        </button>
        {tabs.map(([id, name, icon]) => (
          <button key={id} title={name} aria-label={name} data-tour={`nav-${id}`} className={`nav ${view === id || (id==="settings"&&view==="transfer") ? "active" : ""}`} onClick={() => setView(id)}>
            {icon}<span>{name}</span>{id === "diagnostics" && crashCount > 0 && <span className="pip" title={`${crashCount} new crash record${crashCount === 1 ? "" : "s"}`} />}
          </button>
        ))}
        <div className="spacer" />
        {update && update.state !== "dismissed" && (
          <div className="update-pill" onClick={() => setShowUpdate(true)} title="A new RAM is available">
            <ArrowDownToLine />
            <span className="grow ellipsis">{update.state === "installing" ? `Installing ${update.version}…` : update.state === "downloading" ? `Downloading ${update.version}…` : `RAM ${update.version} available`}</span>
          </div>
        )}
        {snap?.settings.theme==="Glass"&&<GlassControl/>}<div className="version">RAM  {snap?.version || "0.4.2"} &nbsp; / &nbsp; GLASS</div>{vaultPill}
      </aside>
      <main className="content">
        {view === "accounts" && <AccountsView go={setView} onNeedUnlock={() => setUnlock(true)} />}
        {view === "clients" && <ClientsView />}
        {view === "scripts" && <Scripts />}
        {view === "rogue" && <Rogue />}

        {view === "player" && <Player />}
        {view === "diagnostics" && <DiagnosticsView />}
        {(view==="settings"||view==="transfer")&&<>
          <div className="preferences-tabs">
            <button className={view==="settings"?"active":""} onClick={()=>setView("settings")}><SettingsIcon/>Settings</button>
            <button className={view==="transfer"?"active":""} onClick={()=>setView("transfer")}><ArrowLeftRight/>Transfer</button>
          </div>
          {view==="transfer"?<Transfer/>:<SettingsView onNeedUnlock={() => setUnlock(true)} onShowUpdate={() => setShowUpdate(true)} onShowTour={() => setTour(0)} />}
        </>}
      </main>
      <footer className="statusbar">
        <span><b className="accent">{selected.length}</b> selected</span>
        <span><b>{accounts.length}</b> accounts</span>
        <span><b className="good">{valid}</b> valid</span>
        <span><b className="good">{running}</b> in game</span>
        {snap?.startup_note && <span className="warn ellipsis" title={snap.startup_note}>{snap.startup_note}</span>}
        <span className="legend">
          <span className="good"><i className="dot" /> valid</span>
          <span className="bad"><i className="dot" /> invalid{invalid ? ` (${invalid})` : ""}</span>
          <span className="warn"><i className="dot" /> needs check</span>
          <span className="accent"><i className="dot" /> running</span>
        </span>
      </footer>
      <Toasts items={toasts} dismiss={dismissToast} />
      {unlock && <VaultUnlockDialog onClose={() => { setUnlock(false); void refresh(); }} />}
      {showUpdate && update && tour === null && <UpdateDialog onClose={() => setShowUpdate(false)} />}
      {whatsNew && !showUpdate && tour === null && <WhatsNewDialog />}
      {tour !== null && <Tour key={tour} start={tour} setView={setView} onDone={endTour} />}
    </div>
  );
}

export default function App() {
  return (
    <AppProvider>
      <Shell />
    </AppProvider>
  );
}
