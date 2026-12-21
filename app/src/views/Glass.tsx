import { SkyboxPanel } from "./Skybox";
import { CursorPanel } from "./Cursor";
import { createPortal } from "react-dom";
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  ArrowUpRight,
  ArrowRight,
  ArrowLeftRight,
  Download,
  Plus,
  Keyboard,
  History,
  RefreshCw,
  FolderOpen,
  FolderPlus,
  Folder,
  ChevronRight,
  ShieldCheck,
  Play,
  Trash2,
  Square,
  Copy,
  SlidersHorizontal,
  Pencil,
  Check,
  Layers3,
} from "lucide-react";
import { Btn, Field, Modal, Toggle } from "../components";
import {
  ImportDialog,
  VaultSetupDialog,
  VaultUnlockDialog,
  ConfirmDialog,
} from "../dialogs";
import { useApp } from "../store";
import { api, type ScriptProfile as Profile, type MacroFolder, type Game } from "../api";

export function Waves() {
  return (
    <svg
      className="waves"
      viewBox="0 0 1400 900"
      preserveAspectRatio="xMidYMid slice"
      aria-hidden
    >
      <defs>
        <linearGradient id="silk" x1="0" y1="0" x2="1" y2=".9">
          <stop stopColor="#08cfd8" stopOpacity=".04" />
          <stop offset=".31" stopColor="#67e7ff" stopOpacity=".8" />
          <stop offset=".38" stopColor="#347ed7" stopOpacity=".3" />
          <stop offset=".59" stopColor="#21419d" stopOpacity=".1" />
          <stop offset=".8" stopColor="#b984ff" stopOpacity=".8" />
          <stop offset="1" stopColor="#402282" stopOpacity=".1" />
        </linearGradient>
        <linearGradient id="rim">
          <stop stopColor="#94fff3" />
          <stop offset=".46" stopColor="#68b5ff" stopOpacity=".07" />
          <stop offset=".85" stopColor="#dfbbff" />
          <stop offset="1" stopColor="#a486ff" stopOpacity=".1" />
        </linearGradient>
        <filter id="soft">
          <feGaussianBlur stdDeviation="20" />
        </filter>
        <path
          id="curl"
          d="M-160 820C390 930 280 230 725 337S1190 692 1510 96L1510 212C1200 966 936 452 634 459S550 1118 -160 902Z"
        />
      </defs>
      <use href="#curl" fill="url(#silk)" filter="url(#soft)" />
      <use href="#curl" fill="url(#silk)" stroke="url(#rim)" strokeWidth="2" />
      <use
        href="#curl"
        fill="url(#silk)"
        transform="rotate(-13 800 550) translate(0 120)"
        opacity=".42"
      />
      {Array.from({ length: 14 }, (_, i) => (
        <path
          key={i}
          d={
            "M-100 " +
            (790 + 8 * i) +
            "C400 1020 270 " +
            (145 + i * 12) +
            " 720 " +
            (323 + i * 8) +
            "S1250 " +
            (730 + 25 * i) +
            " 1490 4"
          }
          fill="none"
          stroke="url(#rim)"
          opacity={0.42 / (i * 0.4 + 1)}
        />
      ))}
    </svg>
  );
}
type Jump = (
  v: "recent" | "transfer" | "scripts" | "player" | "settings",
) => void;
export function Welcome({
  go,
  add,
  load,
  pick,
}: {
  pick: (id: number) => void;
  go: Jump;
  add: () => void;
  load: () => void;
}) {
  const { snap, refresh } = useApp();
  const [vault, setVault] = useState(false);
  const ready = !!snap?.vault.configured;
  return (
    <div className="desk welcome">
      <div className="page-title">
        <div>
          <small>WORKSPACE</small>
          <h1>Accounts</h1>
        </div>
        <Btn onClick={() => go("transfer")}>
          <ArrowLeftRight />
          Transfer settings
        </Btn>
      </div>
      <section className="pane hero">
        <div className="art" aria-hidden>
          <i />
          <i />
          <i />
          <i />
        </div>
        <div className="hero-copy">
          <small>ROBLOX ACCOUNT MANAGER</small>
          <h2>
            Bring your accounts
            <br />
            together.
          </h2>
          <p>
            Choose who joins, which scripts run, and how each client starts.
          </p>
          <div className="row">
            <Btn kind="primary" onClick={add}>
              <Plus />
              Add account
            </Btn>
            <Btn onClick={load}>
              <Download />
              Import accounts
            </Btn>
          </div>
        </div>
      </section>
      {!!snap?.recent_places.length && (
        <div className="recent-strip">
          <div className="row">
            <h3 className="grow">Recent games</h3>
            <Btn sm kind="ghost" onClick={() => go("recent")}>
              View all {snap.recent_places.length}
              <ArrowRight />
            </Btn>
          </div>
          <div className="shortcuts">
            {snap.recent_places.slice(0, 3).map((id) => (
              <button key={id} className="pane" onClick={() => pick(id)}>
                <b>
                  {snap.games.find((g) => g.place_id === id)?.name ||
                    "Name unavailable"}
                </b>
                <span className="mono">Place ID · {id}</span>
              </button>
            ))}
          </div>
        </div>
      )}
      <div className="shortcuts">
        <button
          className="pane"
          onClick={() => (ready ? go("settings") : setVault(true))}
        >
          <ShieldCheck />
          <ArrowUpRight />
          <b>{ready ? "Vault settings" : "Set up your vault"}</b>
          <span>
            {ready
              ? "Manage protection and auto-lock."
              : "Protect saved sign-ins on this PC."}
          </span>
        </button>
        <button className="pane" onClick={() => go("scripts")}>
          <Keyboard />
          <ArrowUpRight />
          <b>AHK scripts</b>
          <span>Choose scripts for each account.</span>
        </button>
        <button className="pane" onClick={() => go("player")}>
          <History />
          <ArrowUpRight />
          <b>Player mods</b>
          <span>Choose a skybox, customize cursors or open PlayerRollback.</span>
        </button>
      </div>
      {vault && (
        <VaultSetupDialog
          onClose={() => {
            setVault(false);
            void refresh();
          }}
        />
      )}
    </div>
  );
}

export type Request = {
  profiles: Profile[];
  submit: (ids: number[]) => Promise<void>;
};
export function Review({
  request,
  close,
}: {
  request: Request;
  close: () => void;
}) {
  const { accounts, nameOf, snap } = useApp();
  const [picked, set] = useState(request.profiles.map((p) => p.id));
  return (
    <Modal
      title="Scripts for this launch"
      onClose={close}
      footer={
        <>
          <Btn onClick={close}>Cancel</Btn>
          <Btn onClick={() => request.submit([])}>Skip all</Btn>
          <Btn kind="primary" onClick={() => request.submit(picked)}>
            <Play />
            Launch · {picked.length} scripts
          </Btn>
        </>
      }
    >
      <p>Only checked scripts will run. Your saved profiles stay the same.</p>
      {folderGroups(request.profiles, snap?.macro_folders ?? []).map(({folder,rows})=>{
        if(!rows.length)return null;
        const ids = rows.map(p=>p.id);
        const all = ids.every(id=>picked.includes(id));
        return <div key={folder?.id ?? 0}>
          {(folder || rows.length !== request.profiles.length) && <div className="review-folder">
            <FolderOpen/><b className="grow ellipsis">{folder ? folder.name + " · " + nameOf(accounts.find(a=>a.id===folder.account)?.username ?? "") : "Unfiled"}</b>
            <Btn sm onClick={()=>set(all ? picked.filter(id=>!ids.includes(id)) : Array.from(new Set([...picked,...ids])))}>
              {all ? "Deselect all" : "Select all"}
            </Btn>
          </div>}
          {rows.map((p) => (
            <label className="pick" key={p.id}>
              <input
                type="checkbox"
                checked={picked.includes(p.id)}
                onChange={(e) =>
                  set(
                    e.target.checked
                      ? [...picked, p.id]
                      : picked.filter((id) => id !== p.id),
                  )
                }
              />
              <div>
                <b>
                  {p.label} ·{" "}
                  {nameOf(accounts.find((a) => a.id === p.account)?.username || "")}
                </b>
                <div className="hint wrap">
                  {p.path} · {p.delay}s after{" "}
                  {p.wait_game ? "joining" : "detection"}
                </div>
              </div>
            </label>
          ))}
        </div>;
      })}
    </Modal>
  );
}

type Info = {
  handler: string;
  installed: string[];
  runtimes: string[];
  ready: boolean;
};
function useInfo() {
  const [data, set] = useState<Info>();
  const { toast } = useApp();
  const load = () => {
    invoke<Info>("player_info")
      .then(set)
      .catch((e) => toast(String(e), "bad"));
  };
  useEffect(() => {
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  }, []);
  return { data, load };
}
export function Player() {
  const { data, load } = useInfo();
  const [tab, setTab] = useState("Skybox");
  const { toast } = useApp();
  return (
    <div className="desk">
      <div className="page-title">
        <div>
          <small>ROBLOX PLAYER</small>
          <h1>Player mods</h1>
        </div>
        <Btn onClick={load}>
          <RefreshCw />
          Refresh
        </Btn>
      </div>
      <div className="mod-tabs" role="group" aria-label="Player tools">
        {["Skybox","Cursors","Player Rollback"].map(t => <button key={t} type="button" aria-pressed={tab === t} onClick={() => setTab(t)}>{t}</button>)}
      </div>
      <div className="mod-content" hidden={tab !== "Skybox"}><SkyboxPanel /></div>
      <div className="mod-content" hidden={tab !== "Cursors"}>
        <CursorPanel />
        <CursorPanel shift />
      </div>
      <div className="mod-content" hidden={tab !== "Player Rollback"}>
      <section className="pane feature">
        <History />
        <h2>Choose a player build</h2>
        <p>
          ram.cc launches through Windows. A build selected in PlayerRollback
          applies to every account using those links.
        </p>
        <Btn
          kind="primary"
          disabled={!data?.ready}
          onClick={() =>
            invoke("open_rollback").catch((e) => toast(String(e), "bad"))
          }
        >
          Open PlayerRollback <ArrowUpRight />
        </Btn>
        <p className="hint">
          {data && !data.ready
            ? "Optional add-on. Place the original PlayerRollback folder beside ram.cc.exe to enable this tool."
            : "This opens your separate, unsigned tool. Changes require confirmation there."}
        </p>
      </section>
      <section className="pane">
        <h3>Registered launcher</h3>
        <p className="mono wrap">
          {data?.handler || "No registered player detected"}
        </p>
        <h3>Installed builds · {data?.installed.length ?? 0}</h3>
        {data?.installed.map((v) => (
          <div className="line" key={v}>
            <Layers3 />
            <span className="mono grow">{v}</span>
            {data.handler.toLowerCase().includes(v.toLowerCase()) && (
              <span className="good">Registered</span>
            )}
          </div>
        ))}
        {!data?.installed.length && (
          <p>No local player builds found in Roblox\Versions.</p>
        )}
      </section>
      <section className="pane">
        <h3>Switching back</h3>
        <p>
          Use <b>Restore previous</b> in PlayerRollback. If you changed Windows
          defaults, first switch both Roblox links back to the previous app.
          Older clients can have security issues or require an update.
        </p>
      </section>
      </div>
    </div>
  );
}

type Legacy = {
  path: string;
  limit: number | null;
  delay: number | null;
  multi: boolean | null;
  hide: boolean | null;
  place: string | null;
  follow: string | null;
  fps: number | null;
  games: Game[];
  skipped: number;
};
export function Transfer() {
  const { refresh, toast, snap } = useApp();
  const [data, set] = useState<Legacy | null>(null);
  const [keys, select] = useState<string[]>([]);
  const [dialog, show] = useState("");
  const [busy, wait] = useState(false);
  const [done, finish] = useState(false);
  const read = async (path?: string) => {
    try {
      const d = await invoke<Legacy | null>("read_legacy", {
        path: path || null,
      });
      set(d);
      finish(false);
      select(
        d
          ? [
              "delay",
              "multi",
              "hide",
              "place",
              "follow",
              "games",
              "limit",
            ].filter((k) =>
              k === "games" ? d.games.length > 0 : d[k as keyof Legacy] != null,
            )
          : [],
      );
    } catch (e) {
      toast(String(e), "bad");
    }
  };
  useEffect(() => {
    void read();
  }, []);
  const apply = async () => {
    if (!data) return;
    wait(true);
    try {
      await invoke("apply_legacy", { path: data.path, keys });
      await refresh();
      finish(true);
      toast("Preferences saved to ram.cc.", "good");
    } catch (e) {
      toast(String(e), "bad");
    } finally {
      wait(false);
    }
  };
  const choice = (
    key: string,
    label: string,
    value: unknown,
    extra?: string,
  ) => {
    if (value == null) return null;
    return (
      <label className="pick">
        <input
          type="checkbox"
          checked={keys.includes(key)}
          onChange={(e) => {
            finish(false);
            select(
              e.target.checked ? [...keys, key] : keys.filter((k) => k !== key),
            );
          }}
        />
        <div className="grow">
          {label}
          {extra && <div className="hint">{extra}</div>}
        </div>
        <b>
          {typeof value === "boolean" ? (value ? "On" : "Off") : String(value)}
        </b>
      </label>
    );
  };
  const close = () => {
    show("");
    void refresh();
  };
  return (
    <div className="desk">
      <div className="page-title">
        <div>
          <small>ROBLOX ACCOUNT MANAGER</small>
          <h1>Transfer settings</h1>
        </div>
        <Btn
          onClick={async () => {
            const p = await open({
              multiple: false,
              filters: [{ name: "RAMSettings", extensions: ["ini"] }],
            });
            if (p) await read(p);
          }}
        >
          <FolderOpen />
          Choose INI
        </Btn>
      </div>
      <section className="pane">
        <h3>{data ? "Review preferences" : "Find your settings"}</h3>
        <p className="wrap">
          {data?.path ||
            "Choose RAMSettings.ini in your old account manager folder."}
        </p>
        {data && (
          <>
            {choice(
              "delay",
              "Time between launches",
              data.delay != null ? data.delay + " seconds" : null,
            )}
            {choice("multi", "Multiple Roblox clients", data.multi)}
            {choice("hide", "Hide usernames", data.hide)}
            {choice("place", "Default place ID", data.place)}
            {choice(
              "follow",
              "Follow target",
              data.follow ? "Saved username" : null,
            )}
            {choice("limit", "Recent games limit", data.limit)}
            {choice(
              "games",
              "Recent games",
              data.games.length ? data.games.length + " places" : null,
              "Merges names and Place IDs without duplicating games.",
            )}
            {data.games.length > 0 && (
              <details className="game-preview">
                <summary>Preview game names and Place IDs</summary>
                {data.games.map((g) => (
                  <div className="line" key={g.place_id}>
                    <span className="grow ellipsis">
                      {snap?.games.find((x) => x.place_id === g.place_id)
                        ?.name ||
                        g.name ||
                        "Look up on import"}
                    </span>
                    <span className="mono">{g.place_id}</span>
                  </div>
                ))}
              </details>
            )}
            {choice(
              "fps",
              "Enable graphics limits for alts",
              data.fps ? Math.max(5, Math.min(360, data.fps)) + " FPS" : null,
              "Old cap " + data.fps + " FPS. ram.cc supports 5–360 FPS.",
            )}
            <p className="hint">
              Only checked items change. {data.skipped} other general
              preferences and all web server, credential and watcher options are
              excluded. Your original folder stays untouched.
            </p>
            <Btn
              kind="primary"
              disabled={!keys.length || busy || done}
              onClick={apply}
            >
              {done ? <Check /> : <ArrowRight />}
              {done
                ? "Settings applied"
                : busy
                  ? "Applying…"
                  : "Apply selected settings"}
            </Btn>
          </>
        )}
      </section>
      <section className="pane">
        <h3>Accounts and sign-ins</h3>
        <p>
          Preview AccountData.json separately. Set up or unlock the vault before
          including sessions.
        </p>
        <div className="row">
          {!snap?.vault.unlocked && (
            <Btn
              onClick={() => show(snap?.vault.configured ? "unlock" : "vault")}
            >
              <ShieldCheck />
              {snap?.vault.configured ? "Unlock vault" : "Set up vault"}
            </Btn>
          )}
          <Btn onClick={() => show("import")}>
            <Download />
            Import accounts
          </Btn>
        </div>
      </section>
      {dialog === "vault" && <VaultSetupDialog onClose={close} />}
      {dialog === "unlock" && <VaultUnlockDialog onClose={close} />}
      {dialog === "import" && <ImportDialog onClose={close} />}
    </div>
  );
}

type Status = {
  token: number;
  account: number;
  label: string;
  client: number | null;
  pid: number | null;
  status: string;
  ended: boolean;
};
function folderGroups(profiles: Profile[], folders: MacroFolder[]) {
  const filed = new Set(folders.flatMap(f => f.scripts));
  return [
    ...folders.map(folder => ({
      folder, rows: profiles.filter(p => p.account === folder.account && folder.scripts.includes(p.id)),
    })),
    { folder: null, rows: profiles.filter(p => !filed.has(p.id)) },
  ];
}

type FolderDialog =
  | { kind: "create" }
  | { kind: "rename" | "copy" | "remove"; folder: MacroFolder };

function FolderForm({ dialog, account, submit, close }: {
  dialog: FolderDialog;
  account: number;
  submit: (change: object, message: string) => Promise<boolean>;
  close: () => void;
}) {
  const { accounts, snap, nameOf } = useApp();
  const folder = "folder" in dialog ? dialog.folder : null;
  const [name, setName] = useState(folder?.name ?? "");
  const [target, setTarget] = useState(accounts.find(a => a.id !== account)?.id ?? 0);
  const [keep, setKeep] = useState(false);
  const [busy, setBusy] = useState(false);
  const { kind } = dialog;
  const deleting = kind === "remove";
  const copying = kind === "copy";
  const destination = copying ? target : account;
  const normalized = name.trim().toLowerCase();
  const conflict = normalized === "unfiled" || snap?.macro_folders.some(f =>
    f.account === destination && f.id !== folder?.id && f.name.toLowerCase() === normalized);
  const blocked = busy || (!deleting && (!destination || !normalized || conflict));
  const title = {create:"New folder", rename:"Rename folder", copy:"Copy folder", remove:"Remove folder"}[kind];
  const save = async () => {
    if (blocked) return;
    setBusy(true);
    const data = {kind, id: folder?.id};
    const change = deleting ? data : copying ? {...data, name, target, keep_enabled: keep} : {...data, name};
    const message = {create:"Folder created.", rename:"Folder renamed.", remove:"Scripts kept in Unfiled.",
      copy:"Copied to " + nameOf(accounts.find(a => a.id === target)?.username ?? "") + "."}[kind];
    if (await submit(change, message)) close();
    else setBusy(false);
  };
  return <Modal title={title} onClose={close} footer={<>
    <Btn onClick={close}>Cancel</Btn>
    <Btn kind={deleting ? "danger" : "primary"} disabled={blocked} onClick={save}>
      {kind === "create" ? "Create folder" : kind === "rename" ? "Save name" : title}
    </Btn>
  </>}>
    {deleting ? <p>Remove <strong>{folder?.name}</strong>? Its profiles will move to Unfiled. Your files, running macros and launch settings will stay intact.</p> : <>
      {copying && <Field label="Copy to account">
        <select className="select" aria-label="Copy to account" value={target} onChange={e=>setTarget(Number(e.target.value))}>
          {accounts.filter(a=>a.id!==account).map(a=><option key={a.id} value={a.id}>{nameOf(a.username)}</option>)}
        </select>
      </Field>}
      <Field label="Folder name" hint={conflict ? "Choose a different name on this account." : undefined}>
        <input autoFocus className="input" aria-label="Folder name" maxLength={48} value={name}
          placeholder="e.g. Window shortcuts" onChange={e=>setName(e.target.value)}
          onKeyDown={e=>{if(e.key==="Enter" && !e.nativeEvent.isComposing)void save()}}/>
      </Field>
      {copying && <>
        <p>Copy {folder?.scripts.length} {folder?.scripts.length === 1 ? "profile" : "profiles"}, including arguments, timers and game filters. Both accounts will use the same local files. You can edit each copy separately.</p>
        <Toggle label="Keep enabled scripts on" checked={keep} onChange={setKeep}
          hint={keep ? "Enabled copies can run on the next matching launch." : "All copies start disabled."}/>
      </>}
    </>}
  </Modal>;
}

export function Scripts() {
  const { accounts, selected, nameOf, snap, saveSettings, refresh, toast } =
    useApp();
  const [id, setId] = useState(selected[0] || accounts[0]?.id || 0);
  const [edit, show] = useState<Profile | null>(null);
  const [remove, ask] = useState<Profile | null>(null);
  const [jobs, setJobs] = useState<Status[]>([]);
  const { data } = useInfo();
  const profiles = snap?.scripts.filter((p) => p.account === id) || [];
  const selectedAccount=accounts.find(a=>a.id===id);
  const activeJobs=jobs.filter(j=>!j.ended);
  const mine=activeJobs.filter(j=>j.account===id);
  const stopGroup=async(account:number|null,queuedOnly=false)=>{
    try{
      const count=await invoke<number>("stop_macros",{account,queuedOnly});
      toast((queuedOnly?"Canceled ":"Stopped ")+count+(count===1?" macro":" macros"),"good");
    }catch(e){toast(String(e),"bad")}finally{status()}
  };
  const status = () => {
    invoke<Status[]>("script_status")
      .then(setJobs)
      .catch(() => {});
  };
  useEffect(() => {
    status();
    const it = window.setInterval(()=>{if(document.hasFocus())status()}, 3000);
    window.addEventListener("focus",status);
    return () => {clearInterval(it);window.removeEventListener("focus",status)};
  }, []);
  const save = async (p: Profile, folder: number | null) => {
    try {
      await invoke("save_script", { script: p, folder });
      setId(p.account);
      setNewFolder(undefined);
      show(null);
      await refresh();
      toast("Script profile saved.", "good");
    } catch (e) {
      toast(String(e), "bad");
    }
  };
  const runtime = data?.runtimes[0] || "";
  const folders = snap?.macro_folders.filter(f => f.account === id) ?? [];
  const [folderDialog, setFolderDialog] = useState<FolderDialog | null>(null);
  const [newFolder, setNewFolder] = useState<number>();
  const changeFolder = async (change: object, message?: string) => {
    try {
      await invoke("edit_macro_folder", { account: id, change });
      await refresh();
      if (message) toast(message,"good");
      return true;
    } catch (e) {
      toast(String(e),"bad");
      return false;
    }
  };
  const addProfile = (folderId?: number) => {
    setNewFolder(folderId);
    show({
      id: 0,
      account: id,
      label: "",
      path: "",
      runtime,
      enabled: true,
      wait_game: false,
      delay: 2,
      stop_exit: true,
      minutes: 0,
      place: "",
      arguments: [],
    });
  };
  const profileRow = (p: Profile, folderId?: number) => (
    <div className="line macro-entry" key={p.id}>
      <div className="grow">
        <b>{p.label}</b> ·{" "}
        <span className={p.enabled ? "good" : "muted"}>
          {p.enabled ? "Enabled" : "Off"}
        </span>
        <div className="hint ellipsis" title={p.path}>
          {p.path}
        </div>
        <div className="hint">
          {p.delay}s after {p.wait_game ? "joining" : "detection"} ·{" "}
          {p.place ? "Place " + p.place : "Any game"}
          {selectedAccount?.stop_macros_on_exit ? " · Stop with account" : p.stop_exit ? " · Stop with client" : ""}
        </div>
      </div>
      {folders.length > 0 && <select className="select macro-move" aria-label={"Move " + p.label + " to folder"} title="Move to folder" value={folderId ?? 0}
        onChange={e=>changeFolder({kind:"move",script:p.id,folder:Number(e.target.value)||null})}>
        <option value={0}>Unfiled</option>
        {folders.map(f=><option key={f.id} value={f.id}>{f.name}</option>)}
      </select>}
      <Btn icon title="Edit profile" onClick={() => show(p)}>
        <Pencil />
      </Btn>
      <Btn
        icon
        title="Copy to another account"
        onClick={() =>
          show({
            ...p,
            id: 0,
            account: accounts.find((a) => a.id !== id)?.id || id,
          })
        }
      >
        <Copy />
      </Btn>
      <Btn icon title="Remove profile" onClick={() => ask(p)}>
        <Trash2 />
      </Btn>
    </div>
  );
  return (
    <div className="desk">
      <div className="page-title">
        <div>
          <small>AUTOHOTKEY</small>
          <h1>Launch scripts</h1>
        </div>
        <Btn
          kind="primary"
          disabled={!id}
          onClick={() => addProfile()}
        >
          <Plus />
          Add script
        </Btn>
      </div>
      <section className="pane">
        <div className="row">
          <Keyboard />
          <h3 className="grow">Account profiles</h3>
          <select
            className="select"
            value={id}
            disabled={!accounts.length}
            onChange={(e) => setId(Number(e.target.value))}
          >
            {!accounts.length && <option value={0}>No accounts</option>}
            {accounts.map((a) => (
              <option key={a.id} value={a.id}>
                {nameOf(a.username)} ·{" "}
                {snap?.scripts.filter((p) => p.account === a.id).length}
              </option>
            ))}
          </select>
        </div>
        <div className="macro-controls">
          {selectedAccount&&<Toggle label="Stop all macros when this account closes"
            hint="Applies to every ram.cc macro tied to that Roblox window. Turn off to follow each script’s exit setting."
            checked={selectedAccount.stop_macros_on_exit}
            onChange={async stop_macros_on_exit=>{
              try {await api.updateAccount({id,stop_macros_on_exit});await refresh()}
              catch(e){toast(String(e),"bad")}
            }}/>}
          <div className="row">
            <Btn disabled={!mine.length} onClick={()=>stopGroup(id)}><Square/>Stop account · {mine.length}</Btn>
            <Btn disabled={!mine.some(j=>j.pid===null)} onClick={()=>stopGroup(id,true)}>Cancel queued</Btn>
            <Btn kind="danger" disabled={!activeJobs.length} onClick={()=>stopGroup(null)}><Square/>Stop all · {activeJobs.length}</Btn>
          </div>
          <div className="hint">Stop all covers all accounts. Scripts started outside ram.cc are left running.</div>
        </div>
        <div className="folder-toolbar">
          <div className="grow">
            <h3>Macro folders</h3>
            <div className="hint">{profiles.length} {profiles.length === 1 ? "script" : "scripts"} · {profiles.filter(p=>p.enabled).length} enabled</div>
          </div>
          <Btn disabled={!id} onClick={()=>setFolderDialog({kind:"create"})}><FolderPlus/>New folder</Btn>
        </div>
        {!folders.length && !profiles.length && (
          <div className="folder-empty">
            <FolderOpen/>
            <div><strong>{id ? "Organize your launch scripts" : "Add an account to get started"}</strong>
              <div className="hint">{id ? "Create a folder for a set of macros, then copy it to another account." : "Add or import an account from Accounts."}</div>
            </div>
          </div>
        )}
        {folderGroups(profiles, folders).map(({folder,rows}) => {
          if (!folder && !rows.length) return null;
          const enabled = rows.filter(p=>p.enabled).length;
          const allOn = enabled === rows.length;
          const name = folder?.name ?? "Unfiled";
          return <section key={folder?.id ?? 0} className="macro-folder">
            <div className="folder-heading">
              {folder ? <button className="folder-summary" aria-expanded={!folder.collapsed}
                title={name} onClick={()=>changeFolder({kind:"collapse", id:folder.id, collapsed:!folder.collapsed})}>
                <ChevronRight className={folder.collapsed ? "" : "expanded"}/>
                {folder.collapsed ? <Folder/> : <FolderOpen/>}
                <strong className="ellipsis">{name}</strong>
                <span className="folder-count">{rows.length ? enabled + "/" + rows.length + " on" : "Empty"}</span>
              </button> : <div className="folder-summary"><Layers3/><strong>Unfiled</strong><span className="folder-count">{rows.length}</span></div>}
              {folder && <div className="folder-actions">
                {!!rows.length && <Btn sm onClick={()=>changeFolder({kind:"enable",id:folder.id,enabled:!allOn},
                  allOn ? "Folder disabled for future launches." : "Folder enabled for future launches.")}
                  title="Applies to future launches. Running scripts keep running.">{allOn ? "Disable all" : "Enable all"}</Btn>}
                <Btn icon title="Add script to folder" onClick={()=>addProfile(folder.id)}><Plus/></Btn>
                <Btn icon title="Rename folder" onClick={()=>setFolderDialog({kind:"rename",folder})}><Pencil/></Btn>
                <Btn icon disabled={!rows.length || accounts.length<2} title="Copy folder to another account"
                  onClick={()=>setFolderDialog({kind:"copy",folder})}><Copy/></Btn>
                <Btn icon title="Remove folder and keep scripts" onClick={()=>setFolderDialog({kind:"remove",folder})}><Trash2/></Btn>
              </div>}
            </div>
            {!folder?.collapsed && <div className="folder-body">
              {!rows.length && <div className="folder-help hint">Use + to add a script or move a profile here with its folder menu.</div>}
              {rows.map(p=>profileRow(p, folder?.id))}
            </div>}
          </section>;
        })}
        {folderDialog && createPortal(
          <FolderForm dialog={folderDialog} account={id} submit={changeFolder} close={()=>setFolderDialog(null)}/>,
          document.body,
        )}
        <hr />
        <Toggle
          label="Review scripts before launch"
          checked={!!snap?.settings.ask_scripts}
          onChange={(ask_scripts) => saveSettings({ ask_scripts })}
          hint="Choose a different set each time you join or follow. Turn off to run enabled scripts automatically."
        />
      </section>
      <section className="pane">
        <div className="row">
          <SlidersHorizontal />
          <h3>Runtime and targeting</h3>
        </div>
        <p className="wrap">
          {runtime || "Select AutoHotkey.exe when adding a script."}
        </p>
        <p>
          Each script receives RAM_CLIENT_PID, RAM_ACCOUNT_ID and RAM_PLACE_ID.
          A script must use the PID to scope its hotkeys. Global hotkeys can
          affect other windows. Use a separate instance per client when sharing
          one file.
        </p>
      </section>
      <section className="pane">
        <h3>Session activity</h3>
        {!jobs.length && (
          <p>Queued, running and recently finished scripts appear here.</p>
        )}
        {jobs.map((j) => (
          <div className="line" key={j.token}>
            <div className="grow">
              <b>
                {j.label} ·{" "}
                {nameOf(
                  accounts.find((a) => a.id === j.account)?.username ||
                    "Removed",
                )}
              </b>
              <div className="hint">
                {j.status} {j.client && " · Roblox " + j.client}{" "}
                {j.pid && " · AHK " + j.pid}
              </div>
            </div>
            {!j.ended && (
              <Btn
                onClick={() =>
                  invoke("stop_script", { token: j.token })
                    .then(status)
                    .catch((e) => toast(String(e), "bad"))
                }
              >
                <Square />
                Stop
              </Btn>
            )}
          </div>
        ))}
      </section>
      {edit && (
        <Editor
          original={edit}
          initialFolder={edit.id ? undefined : edit.account === id ? newFolder : undefined}
          save={save}
          runtimes={data?.runtimes || []}
          close={() => {show(null);setNewFolder(undefined)}}
        />
      )}
      {remove && (
        <ConfirmDialog
          title="Remove this profile?"
          text="This stops its scripts and removes the association. The .ahk file stays on disk."
          danger
          onClose={() => ask(null)}
          onYes={async () => {
            await invoke("remove_script", { id: remove.id });
            await refresh();
            status();
          }}
        />
      )}
    </div>
  );
}
function Editor({
  original,
  initialFolder,
  save,
  close,
  runtimes,
}: {
  original: Profile;
  initialFolder?: number;
  save: (p: Profile, folder: number | null) => Promise<void>;
  close: () => void;
  runtimes: string[];
}) {
  const { accounts, nameOf, snap } = useApp();
  const [p, set] = useState(original);
  const folders = snap?.macro_folders.filter(f=>f.account===p.account) ?? [];
  const [folder, setFolder] = useState(initialFolder ?? folders.find(f=>f.scripts.includes(original.id))?.id ?? 0);
  const [busy, wait] = useState(false);
  const patch = (v: Partial<Profile>) => set((x) => ({ ...x, ...v }));
  const choose = async (runtime: boolean) => {
    const f = await open({
      multiple: false,
      filters: [
        {
          name: runtime ? "AutoHotkey" : "Script",
          extensions: [runtime ? "exe" : "ahk"],
        },
      ],
    });
    if (f)
      patch(
        runtime
          ? { runtime: f }
          : {
              path: f,
              label:
                p.label ||
                f
                  .split(/[\\/]/)
                  .pop()
                  ?.replace(/\.ahk$/i, "") ||
                "",
            },
      );
  };
  return (
    <Modal
      wide
      title={p.id ? "Edit script" : "New launch script"}
      onClose={close}
      footer={
        <>
          <Btn onClick={close}>Cancel</Btn>
          <Btn
            kind="primary"
            disabled={busy || !p.path || !p.runtime || !p.label.trim()}
            onClick={async () => {
              wait(true);
              await save({ ...p, arguments: p.arguments.filter(Boolean) }, folder || null);
              wait(false);
            }}
          >
            Save profile
          </Btn>
        </>
      }
    >
      <div className="pair">
        <Field label="Account">
          <select
            className="select"
            value={p.account}
            onChange={(e) => {patch({ account: Number(e.target.value) }); setFolder(0)}}
          >
            {accounts.map((a) => (
              <option key={a.id} value={a.id}>
                {nameOf(a.username)}
              </option>
            ))}
          </select>
        </Field>
        <Field label="Profile name">
          <input
            className="input"
            placeholder="Window shortcuts"
            value={p.label}
            onChange={(e) => patch({ label: e.target.value })}
          />
        </Field>
      </div>
      {folders.length > 0 && <Field label="Macro folder">
        <select className="select" aria-label="Macro folder" value={folder} onChange={e=>setFolder(Number(e.target.value))}>
          <option value={0}>Unfiled</option>
          {folders.map(f=><option key={f.id} value={f.id}>{f.name}</option>)}
        </select>
      </Field>}
      <Field label="AutoHotkey script">
        <div className="row">
          <input
            className="input grow"
            readOnly
            placeholder="Choose a local .ahk file"
            value={p.path}
          />
          <Btn onClick={() => choose(false)}>
            <FolderOpen />
            Browse
          </Btn>
        </div>
      </Field>
      <Field label="Interpreter">
        <div className="row">
          <select
            className="select grow"
            value={p.runtime}
            onChange={(e) => patch({ runtime: e.target.value })}
          >
            {[...new Set([p.runtime, ...runtimes])].map((r) => (
              <option key={r} value={r}>
                {r || "Choose an AutoHotkey executable"}
              </option>
            ))}
          </select>
          <Btn onClick={() => choose(true)}>Browse</Btn>
        </div>
      </Field>
      <div className="pair">
        <Field label="Start when">
          <select
            className="select"
            value={String(p.wait_game)}
            onChange={(e) => patch({ wait_game: e.target.value === "true" })}
          >
            <option value="true">Game joined</option>
            <option value="false">Client identified</option>
          </select>
        </Field>
        <Field label="Delay in seconds (0–600)">
          <input
            className="input"
            type="number"
            min={0}
            max={600}
            value={p.delay}
            onChange={(e) => patch({ delay: Number(e.target.value) })}
          />
        </Field>
        <Field label="Run limit in minutes (0 for unlimited)">
          <input
            className="input"
            type="number"
            min={0}
            max={1440}
            value={p.minutes}
            onChange={(e) => patch({ minutes: Number(e.target.value) })}
          />
        </Field>
        <Field label="Only for place ID">
          <input
            className="input"
            placeholder="Any game, including Follow"
            value={p.place}
            onChange={(e) => patch({ place: e.target.value.trim() })}
          />
        </Field>
      </div>
      <Field label="Arguments (one per line, stored in plain text)">
        <textarea
          rows={2}
          className="textarea"
          placeholder="Optional · Do not enter passwords or tokens"
          value={p.arguments.join("\n")}
          onChange={(e) => patch({ arguments: e.target.value.split("\n") })}
        />
      </Field>
      <div className="pair">
        <Toggle
          label="Enabled"
          checked={p.enabled}
          onChange={(enabled) => patch({ enabled })}
        />
        <Toggle
          label="Stop when the client exits"
          checked={p.stop_exit}
          onChange={(stop_exit) => patch({ stop_exit })}
        />
      </div>
      <div className="hint">
        Only approve scripts and interpreters you trust. Saving approves their
        current contents. Closing ram.cc stops all managed scripts.
      </div>
    </Modal>
  );
}

export function AccountScripts({
  id,
  manage,
}: {
  id: number;
  manage: () => void;
}) {
  const { snap, refresh, toast } = useApp();
  const [draft, show] = useState<Profile | null>(null);
  const [runtimes, set] = useState<string[]>([]);
  const linked = snap?.scripts.filter((p) => p.account === id) ?? [];
  const add = async () => {
    try {
      const path = await open({
        multiple: false,
        filters: [{ name: "AutoHotkey script", extensions: ["ahk"] }],
      });
      if (!path) return;
      const info = await invoke<Info>("player_info");
      set(info.runtimes);
      show({
        id: 0,
        account: id,
        label:
          path
            .split(/[\\/]/)
            .pop()
            ?.replace(/\.ahk$/i, "") || "",
        path,
        runtime: info.runtimes[0] || "",
        enabled: true,
        wait_game: false,
        delay: 2,
        stop_exit: true,
        minutes: 0,
        place: "",
        arguments: [],
      });
    } catch (e) {
      toast(String(e), "bad");
    }
  };
  const save = async (script: Profile, folder: number | null) => {
    try {
      await invoke("save_script", { script, folder });
      show(null);
      await refresh();
      toast("Launch script linked.", "good");
    } catch (e) {
      toast(String(e), "bad");
    }
  };
  return (
    <div className="quick-script">
      <div className="row">
        <Btn kind="primary" className="grow" onClick={add}>
          <Plus />
          Add AHK
        </Btn>
        <Btn onClick={manage}>
          <Keyboard />
          Manage · {linked.length}
        </Btn>
      </div>
      {linked.map((p) => (
        <div key={p.id} className="ellipsis hint" title={p.path}>
          {p.enabled ? "●" : "○"} {p.label} ·{" "}
          {p.enabled
            ? p.delay + "s after " + (p.wait_game ? "join" : "launch")
            : "Off"}
        </div>
      ))}
      {draft &&
        createPortal(
          <Editor
            original={draft}
            runtimes={runtimes}
            save={save}
            close={() => show(null)}
          />,
          document.body,
        )}
    </div>
  );
}

export function GlassControl() {
  const [tint, setTint] = useState(() =>
    Number(localStorage.getItem("glass-tint") || "48"),
  );
  const [mode, setMode] = useState(
    () => localStorage.getItem("glass-mode") || "clear",
  );
  const { toast } = useApp();
  useEffect(() => {
    document.documentElement.style.setProperty(
      "--glass-tint",
      String((100 - tint) / 100),
    );
    localStorage.setItem("glass-tint", String(tint));
  }, [tint]);
  useEffect(() => {
    localStorage.setItem("glass-mode", mode);
    invoke("glass_effect", { mode }).catch((e) => toast(String(e), "warn"));
  }, [mode, toast]);
  return (
    <div className="glass-control">
      <label htmlFor="tint" className="row">
        <span className="grow">Transparency</span>
        {tint}%
      </label>
      <input
        id="tint"
        type="range"
        min="0"
        max="85"
        value={tint}
        onChange={(e) => setTint(+e.target.value)}
      />
      <select
        aria-label="Glass finish"
        className="select"
        value={mode}
        onChange={(e) => setMode(e.target.value)}
      >
        <option value="clear">Clear glass</option>
        <option value="blur">Frosted glass</option>
        <option value="acrylic">Windows Acrylic</option>
      </select>
    </div>
  );
}
