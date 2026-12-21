import { useState, useEffect, useMemo, useRef, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  UsersRound,
  ScanLine,
  Droplets,
  MousePointer2,
  Play,
  Square,
  Plus,
  Trash2,
  Settings2,
  Crosshair,
  Heart,
  Keyboard,
} from "lucide-react";
import { Btn, Toggle, Field } from "../components";
import { useApp } from "../store";
import { SharedSettings } from "./SharedSettings";
import { moves, recognize, type Defaults } from "../rogueMoves";

const pages = {
  Counters: Heart,
  Hotbar: Keyboard,
  Mana: Droplets,
  Automation: Play,
  Settings: Settings2,
};
const modes = {
  snap: "Snap Trainer",
  brew: "Alchemy / Smith",
  sell: "Appraise Sell",
  day: "Day Farm",
  gacha: "Gacha",
};
type Mode = keyof typeof modes;
const keys = [..."1234567890-="];
const features = { hot: "Hotbar tracker", mana: "Mana overlay", ...modes };
const off = {
  hot: false,
  mana: false,
  snap: false,
  brew: false,
  sell: false,
  day: false,
  gacha: false,
  marks: false,
  ticks: false,
  forceScale: false,
  percent: false,
  cooldowns: false,
};
type Rect = { x: number; y: number; w: number; h: number };
type Move = Rect &
  Defaults & { slot: number; text: string; name: string; edited?: boolean };
type Spot = {
  x: number;
  y: number;
  width: number;
  height: number;
  sample: string;
};
type Step = { key: string; item: string; clicks: number };
const timing = {
  gap: 150,
  pick: 250,
  wait: 1000,
  after: 300,
  arrive: 120,
  hold: 60,
  playWait: 3000,
  chairWait: 500,
  farmWait: 110000,
  menuWait: 15000,
  gHold: 200,
  gGap: 20,
  chargeWait: 500,
  rest: 100,
};
type Recipe = typeof timing & {
  desired: string;
  margin: number;
  stayForDays?: boolean;
  name: string;
  sound: boolean;
  middle: number;
  match: number;
  count: number;
  key: string;
  low: number;
  high: number;
  weapons: boolean;
  nudge: boolean;
  points: Record<string, Spot>;
  steps: Step[];
};
const recipe = (name = "Recipe 1"): Recipe => ({
  ...timing,
  desired:"",
  margin:30000,
  name,
  sound: false,
  middle: 100,
  match: 0.99,
  count: 1,
  key: "1",
  low: 0,
  high: 0,
  weapons: false,
  nudge: false,
  points: {},
  steps: [{ key: "1", item: "", clicks: 1 }],
});
const fresh = () => ({
  ...off,
  opacity: 85,
  slots: [] as Move[],
  bar: null as Rect | null,
  barWidth: 0,
  barHeight: 0,
  width: 0,
  height: 0,
  snapRun: recipe(),
  sellRun: recipe(),
  dayRun: recipe(),
  gachaRun: recipe(),
  recipes: [recipe()],
  index: 0,
});
type Profile = ReturnType<typeof fresh>;
const prefix = "rogue.assist.v1.";
function load(id: number): Profile {
  try {
    const o: Profile = {
      ...fresh(),
      ...JSON.parse(localStorage.getItem(prefix + id) || "{}"),
    };
    for (const card of o.slots) {
      if (
        card.edited ||
        card.name !== card.text ||
        card.cd ||
        card.alt ||
        card.hi ||
        card.hi2
      )
        continue;
      const name = recognize(card.text);
      if (name !== card.name) Object.assign(card, moves[name], { name });
    }
    return o;
  } catch {
    return fresh();
  }
}
type Client = [number, number];

export function groupByLive<T extends {id:number}>(accounts:T[],clients:Client[]) {
  const online = new Set(clients.map(([id]) => id));
  const liveAccounts:T[] = [], offlineAccounts:T[] = [];
  for (const a of accounts) (online.has(a.id) ? liveAccounts : offlineAccounts).push(a);
  return {liveAccounts, offlineAccounts, online};
}
type MeterStats = {
  rate: number;
  value: number;
  capture: number;
  draw: number;
  changes: number;
};
type Result = {
  id: number;
  pid: number;
  data: MeterStats & {
    kind: string;
    mode: Mode;
    running: boolean;
    message: string;
    slots: Move[];
    width: number;
    height: number;
    bar: Rect;
    point: string;
    value: Spot;
  };
};
function runFor(o: Profile, mode: Mode) {
  if (mode === "gacha") return o.gachaRun;
  return mode === "brew"
    ? o.recipes[o.index]
    : o[mode === "snap" ? "snapRun" : mode === "sell" ? "sellRun" : "dayRun"];
}
function replaceRun(o: Profile, mode: Mode, change: Partial<Recipe>) {
  const r = { ...runFor(o, mode), ...change };
  return mode === "brew"
    ? { ...o, recipes: o.recipes.map((q, i) => (i === o.index ? r : q)) }
    : { ...o, [mode + "Run"]: r };
}
function Num({
  label,
  n,
  set,
  max = 3600000,
  step = 1,
  min = 0,
}: {
  label: string;
  n: number;
  set: (n: number) => void;
  max?: number;
  step?: number;
  min?: number;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  return (
    <Field label={label}>
      <input
        className="input"
        type="number"
        aria-label={label}
        min={min}
        max={max}
        step={step}
        value={draft ?? n}
        onBlur={() => setDraft(null)}
        onChange={(e) => {
          const text = e.target.value;
          setDraft(text);
          const v = Math.max(min, Math.min(max, Number(text)));
          set(step === 1 ? Math.round(v) : v);
        }}
      />
    </Field>
  );
}
function options(o: Profile) {
  const { snapRun, sellRun, dayRun, gachaRun, recipes, index, ...rest } = o;
  return rest;
}

export function Assist({
  visible,
  children,
}: {
  visible: boolean;
  children: ReactNode;
}) {
  const { accounts, nameOf, toast } = useApp();
  const [bulk, setBulk] = useState(false);
  const [page, go] = useState<keyof typeof pages>("Counters");
  const [mode, choose] = useState<Mode>("snap");
  const [clients, found] = useState<Client[]>([]);
  const [id, select] = useState(0);
  const [preferred, pick] = useState(0);
  const [liveFilter, filterLive] = useState(false);
  const {liveAccounts, offlineAccounts, online} = useMemo(() => groupByLive(accounts,clients), [accounts,clients]);
  const account = accounts.find(a => a.id === id) ?? accounts[0];
  const aid = account?.id ?? 0;
  const live = clients.filter((c) => c[0] === aid);
  const pid = live.find((c) => c[1] === preferred)?.[1] ?? live[0]?.[1] ?? 0;
  const [o, save] = useState(fresh);
  const [owner, bind] = useState(-1);
  const [status, say] = useState("");
  const [gachaStatus, setGachaStatus] = useState("");
  const [stats, measure] = useState<MeterStats | null>(null);
  const [busy, busySet] = useState(false);
  const [running, run] = useState(false);
  const [slot, focus] = useState(0);
  const [confirm, arm] = useState(false);
  const [notify, setNotify] = useState(false);
  const [webhook, setWebhook] = useState("");
  const [shot, setShot] = useState(false);
  useEffect(() => {
    setNotify(false);
    setShot(false);
    setWebhook("");
  }, [aid, mode]);
  const target = useRef({ aid, pid });
  target.current = { aid, pid };
  const patch = (p: Partial<Profile>) => save((prev) => ({ ...prev, ...p }));
  const send = (cmd: string, extra: object = {}) => {
    if (!pid || owner !== aid) return;
    void invoke("assist_command", {
      id: aid,
      pid,
      message: { cmd, options: options(o), ...extra },
    }).catch((e) => {
      say(String(e));
      busySet(false);
      run(false);
    });
  };
  const onlyLive = liveFilter && online.has(aid);
  // Prefer an active client on the first poll. Once chosen, keep the target
  // stable across later joins, exits and changes in the client list order.
  useEffect(() => {
    if (visible && page !== "Counters" && !bulk && !id && !running && !busy && liveAccounts.length) select(liveAccounts[0].id);
    if (liveFilter && !online.has(aid)) filterLive(false);
  }, [id, aid, running, busy, liveAccounts, liveFilter, online, page, visible, bulk]);
  const polling =
    (visible && (page !== "Counters" || bulk)) ||
    running ||
    busy ||
    !!(o.hot && o.cooldowns && o.slots.length) ||
    o.mana;
  useEffect(() => {
    if (!polling) return;
    let disposed = false;
    const poll = () =>
      invoke<Client[]>("assist_clients")
        .then((v) => {
          if (!disposed)
            found((old) =>
              JSON.stringify(v) === JSON.stringify(old) ? old : v,
            );
        })
        .catch(() => {});
    void poll();
    const timer = setInterval(poll, 2500);
    return () => {
      disposed = true;
      clearInterval(timer);
    };
  }, [polling]);
  useEffect(() => {
    const stop = listen<Result>(
      "assist-event",
      ({ payload: { id, pid, data: d } }) => {
        if (id !== target.current.aid || pid !== target.current.pid) return;
        if (d.kind === "meter") {
          measure(d);
          return;
        }
        if (d.kind === "searching") {
          say("Looking for the mana bar · Keep the game and both edges visible");
          measure(null);
          return;
        }
        if (d.kind === "autoBar") {
          save(prev => prev.mana ? { ...prev, bar: d.bar, barWidth: d.width, barHeight: d.height } : prev);
          say("Mana bar found automatically · " + d.bar.w + " × " + d.bar.h + " px");
          return;
        }
        busySet(false);
        if (d.kind === "run") {
          run(d.running);
          if (d.mode === "gacha") setGachaStatus(d.message || "");
        }
        if (d.message) say(d.message);
        if (d.kind === "point")
          save((prev) =>
            replaceRun(prev, d.mode, {
              points: { ...runFor(prev, d.mode).points, [d.point]: d.value },
            }),
          );
        if (d.kind !== "slots" && d.kind !== "bar") return;
        say(
          d.kind === "slots"
            ? d.slots.length + " moves found · Key lists updated"
            : "Mana bar found · " + d.bar.w + " × " + d.bar.h + " px",
        );
        if (d.kind === "slots") focus(d.slots[0].slot);
        save((prev) => {
          const base = { ...prev, width: d.width, height: d.height };
          if (d.kind === "bar")
            return { ...prev, bar: d.bar, barWidth: d.width, barHeight: d.height };
          return {
            ...base,
            barWidth: prev.barWidth || prev.width,
            barHeight: prev.barHeight || prev.height,
            slots: d.slots.map((s) => {
              const name = recognize(s.text);
              const old = prev.slots.find(
                (x) =>
                  x.slot === s.slot &&
                  (x.name === name ||
                    x.text === s.text ||
                    (x.edited && !!s.text && recognize(x.text) === name)),
              );
              return { ...(old ?? moves[name]), ...s, name: old?.name ?? name };
            }),
          };
        });
      },
    );
    return () => {
      void stop.then((f) => f());
    };
  }, []);
  useEffect(() => {
    measure(null);
    save(load(aid));
    bind(aid);
    focus(0);
  }, [aid]);
  useEffect(() => {
    say("");
    setGachaStatus("");
    run(false);
    busySet(false);
    arm(false);
    return () => {
      void invoke("assist_stop");
    };
  }, [aid, pid]);
  useEffect(() => {
    if (owner !== aid || !aid) return;
    try {
      localStorage.setItem(prefix + aid, JSON.stringify(o));
    } catch {
      toast("Unable to save assist settings.", "bad");
    }
    if (!pid) return;
    if (
      (o.hot && o.cooldowns && o.slots.length) ||
      o.mana ||
      running
    )
      send("config");
    else if (!busy) void invoke("assist_stop");
  }, [owner, aid, pid, o, running, busy]);
  if (!visible) return null;
  const toggle = (k: keyof typeof off, label: string, hint?: string) => (
    <Toggle
      key={k}
      label={label}
      hint={hint}
      checked={o[k]}
      onChange={(v) => {
        if (k === "mana") {
          measure(null);
          say(v ? "Focus the game to find the mana bar automatically." : "");
          if (v && !o.percent && !o.marks && !o.ticks) {
            patch({mana:true,percent:true});
            return;
          }
        }
        patch({ [k]: v });
      }}
    />
  );
  const nav = (p: keyof typeof pages) => {
    go(p);
    if (!running && !busy) say("");
    arm(false);
  };
  const r = runFor(o, mode);
  const shownStatus = page === "Automation" && mode === "gacha" && gachaStatus ? gachaStatus : status;
  const margin = Math.max(30000,r.margin);
  const missing =
    mode === "gacha"
      ? r.count > 1 && r.desired.replace(/[^a-z0-9]/gi, "").replace(/^scroll(of)?|scroll$/i, "").length < 3
        ? "Enter your target scroll before approving multiple rolls."
        : o.dayRun.farmWait - margin - o.dayRun.chairWait < 21000
        ? "Increase Day Farm seated time or reduce the margin to leave at least 21 seconds after the chair delay."
        : ""
      : mode === "snap"
      ? !o.bar
        ? "Find the mana bar first."
        : r.high <= r.low
          ? "Set a mana range or select a scanned spell."
          : ""
      : (mode === "day"
            ? []
            : mode === "sell"
              ? ["merchant", "item", "appraise", "confirm"]
              : ["pot", "tool", ...r.steps.map((s) => s.item).filter(Boolean)]
          ).some(
            (k) =>
              !r.points[k] || (k.startsWith("item") && !r.points[k].sample),
          )
        ? "Set all required positions and learn any inventory cards before starting."
        : "";
  const change = (p: Partial<Recipe>) => {
    arm(false);
    save((prev) => replaceRun(prev, mode, p));
  };
  const action = (cmd: string, point = "", approveRolls = false) => {
    if (!pid || running || busy) return;
    arm(false);
    busySet(true);
    setGachaStatus("");
    say(
      cmd === "scan" || cmd === "scanOnce"
        ? "Reading hotbar…"
        : cmd === "locate"
          ? "Finding the bar…"
          : "Preparing…",
    );
    send(
      cmd,
      cmd === "start" || cmd === "testPlay" || cmd === "inspectNpc" || cmd === "testBag" || cmd === "testNpc" || cmd === "returnMenu" || cmd === "pick"
        ? {
            mode,
            recipe: mode === "gacha" ? {
              ...o.dayRun, count:r.count, desired:r.desired.trim(), margin,
              stayForDays: cmd === "start" && r.stayForDays !== false,
              approvedSilver: cmd === "start" && approveRolls ? r.count * 250 : 0,
            } : r,
            point,
            hook: cmd === "start" && notify ? webhook.trim() : "",
            screenshot: notify && mode === "day" && shot,
          }
        : {},
    );
  };
  const locked = running || busy;
  const stop = () => {
    void invoke("assist_stop");
    run(false);
    busySet(false);
    setGachaStatus("");
    say("Stopped");
    arm(false);
  };
  const m = o.slots.find((s) => s.slot === slot);
  const update = (p: Partial<Move>) =>
    patch({
      slots: o.slots.map((s) =>
        s.slot === slot ? { ...s, ...p, edited: true } : s,
      ),
    });
  const locate = (
    <Btn
      kind="primary"
      disabled={!pid || locked}
      onClick={() => action("locate")}
    >
      <Crosshair />
      Find mana bar
    </Btn>
  );
  const edit = (
    k: keyof Omit<Defaults, "split">,
    label: string,
    cd = false,
  ) => (
    <Num
      key={k}
      label={label}
      n={m?.[k] ?? 0}
      set={(v) => update({ [k]: v })}
      max={cd ? 600 : 100}
      step={cd ? 0.1 : 1}
    />
  );
  const calibration = (key: string, label: string) => {
    const pos = r.points[key];
    return (
      <Btn
        key={key}
        disabled={!pid || locked}
        onClick={() => action("pick", key)}
      >
        <MousePointer2 />
        {label}
        <span className={pos ? "good" : "muted"}>
          {pos ? pos.x + ", " + pos.y : "Set"}
        </span>
      </Btn>
    );
  };
  const slotChoice = (
    value: string,
    onChange: (v: string) => void,
    learn = false,
  ) => (
    <select
      className="select"
      aria-label="Hotbar key"
      value={value}
      onChange={(e) => onChange(e.target.value)}
    >
      {keys.map((k, i) => (
        <option key={k} value={k}>
          {k} · {o.slots.find((s) => s.slot === i)?.name || "Slot"}
        </option>
      ))}
      {learn && <option value="item">Inventory card</option>}
    </select>
  );
  const delay = (k: keyof typeof timing, label: string) => (
    <Num key={k} label={label} n={r[k]} set={(v) => change({ [k]: v })} />
  );
  return (
    <div className="desk rogue">
      <div className="row apart">
        <small>ROGUE LINEAGE</small>
        {!locked && <Btn sm disabled={!accounts.length} onClick={()=>setBulk(true)}>
          <UsersRound/> All accounts
        </Btn>}
        {bulk && <SharedSettings ordered={[...liveAccounts,...offlineAccounts]} online={online}
          prefix={prefix} close={()=>setBulk(false)}
          applied={(ids,changes)=>{
            if (owner===aid && ids.includes(aid) && Object.keys(changes).length) patch(changes);
          }}/>}
        {locked && (
          <Btn kind="danger" sm onClick={stop}>
            <Square />
            Stop {running ? modes[mode] : "task"}
          </Btn>
        )}
      </div>
      <nav className="mod-tabs assist-nav">
        {(Object.keys(pages) as (keyof typeof pages)[]).map((p) => {
          const Icon = pages[p];
          return (
            <button key={p} aria-pressed={p === page} onClick={() => nav(p)}>
              <Icon size={15} />
              {p}
            </button>
          );
        })}
      </nav>
      {page === "Counters" ? (
        children
      ) : !account ? (
        <section className="pane">
          Add an account to configure Rogue Lineage tools.
        </section>
      ) : (
        <>
          <div className="row assist-target">
            <select
              className="select"
              disabled={locked}
              value={aid}
              aria-label="Account"
              onChange={(e) => {
                select(+e.target.value);
                pick(0);
              }}
            >
              {liveAccounts.length > 0 && (
                <optgroup label={`Live · ${liveAccounts.length}`}>
                  {liveAccounts.map(a => <option key={a.id} value={a.id}>{nameOf(a.username)} • Live</option>)}
                </optgroup>
              )}
              {!onlyLive && offlineAccounts.length > 0 && (
                <optgroup label={`Offline · ${offlineAccounts.length}`}>
                  {offlineAccounts.map(a => <option key={a.id} value={a.id}>{nameOf(a.username)}</option>)}
                </optgroup>
              )}
            </select>
            <button type="button" className="live-filter" aria-pressed={onlyLive}
              title={onlyLive ? "Show all accounts" : "Show only live Rogue Lineage accounts"}
              disabled={locked || !liveAccounts.length}
              onClick={() => {
                if (!onlyLive && !online.has(aid) && liveAccounts.length) {
                  select(liveAccounts[0].id);
                  pick(0);
                }
                filterLive(!onlyLive);
              }}>
              <i/> Live {liveAccounts.length}
            </button>
            {live.length > 1 && (
              <select
                className="select"
                aria-label="Game window"
                disabled={locked}
                value={pid}
                onChange={(e) => pick(+e.target.value)}
              >
                {live.map((c) => (
                  <option key={c[1]} value={c[1]}>
                    PID {c[1]}
                  </option>
                ))}
              </select>
            )}
            <span className={pid ? "good" : "muted"}>
              {pid ? "● Linked · " + pid : "Join Rogue Lineage to connect"}
            </span>
            <span className="grow" />
            <Btn
              sm
              onClick={() => {
                stop();
                patch(off);
              }}
            >
              Turn all off
            </Btn>
          </div>
          {shownStatus && (
            <div role="status" className="assist-status">
              {shownStatus}
            </div>
          )}
          {page === "Settings" && (
            <section className="pane assist-pane">
              <h2>Account settings</h2>
              <p>
                Choose what to enable for this account. Automation always waits
                for Start.
              </p>
              <div className="assist-grid">
                {(Object.keys(features) as (keyof typeof features)[]).map((k) =>
                  toggle(k, features[k]),
                )}
              </div>
              <hr />
              <Field label={"Overlay opacity · " + o.opacity + "%"}>
                <input
                  className="assist-range"
                  type="range"
                  min="30"
                  max="100"
                  value={o.opacity}
                  onChange={(e) => patch({ opacity: +e.target.value })}
                />
              </Field>
            </section>
          )}
          {page === "Hotbar" && (
            <>
              <section className="pane assist-pane">
                <div className="row apart">
                  {toggle(
                    "hot",
                    "Hotbar tracker",
                    "Scan visible move cards and keep their original keys.",
                  )}
                  <Btn
                    kind="primary"
                    disabled={!o.hot || !pid || locked}
                    onClick={() => action("scan")}
                  >
                    <ScanLine />
                    Find moves
                  </Btn>
                </div>
                {o.hot &&
                  toggle(
                    "cooldowns",
                    "Show cooldowns in game",
                    "Glass timers sit above move names. Set durations below.",
                  )}
                <div className="assist-cards">
                  {keys.map((k, i) => {
                    const s = o.slots.find((x) => x.slot === i);
                    return (
                      <button
                        key={k}
                        disabled={!o.hot || !s}
                        aria-pressed={!!s && slot === i}
                        onClick={() => focus(i)}
                      >
                        <kbd>{k}</kbd>
                        <b>{s?.name || (!s ? "—" : "Unnamed")}</b>
                        {s && (
                          <span>
                            M1 {s.cd ? s.cd + "s" : "—"} · M2{" "}
                            {s.alt ? s.alt + "s" : "—"}
                          </span>
                        )}
                      </button>
                    );
                  })}
                </div>
                {!o.slots.length && (
                  <p>
                    Enable the tracker, open the in-game hotbar, then click Find
                    moves. Scan again after changing the layout or window size.
                  </p>
                )}
              </section>
              {o.hot && m && (
                <section className="pane assist-pane">
                  <div className="row">
                    <h2>Key {keys[m.slot]}</h2>
                    <span
                      className="muted"
                      title={"Original scan · " + (m.text || "unknown")}
                    >
                      {m.name || "Unnamed move"}
                    </span>
                  </div>
                  <div className="assist-fields">
                    <Field label="Move">
                      <input
                        className="input"
                        list="rl-moves"
                        value={m.name}
                        onChange={(e) => {
                          const name = e.target.value;
                          update({
                            name,
                            cd: 0,
                            alt: 0,
                            split: false,
                            lo: 0,
                            hi: 0,
                            lo2: 0,
                            hi2: 0,
                            ...moves[name],
                          });
                        }}
                      />
                      <datalist id="rl-moves">
                        {Object.keys(moves).map((n) => (
                          <option key={n}>{n}</option>
                        ))}
                      </datalist>
                    </Field>
                    {edit("cd", "M1 seconds", true)}
                    {edit("alt", "M2 seconds", true)}
                  </div>
                  <Toggle
                    label="Separate M2 timer"
                    checked={!!m.split}
                    onChange={(v) => update({ split: v })}
                  />
                  <div className="assist-fields">
                    {edit("lo", "M1 from %")}
                    {edit("hi", "M1 to %")}
                    {edit("lo2", "M2 from %")}
                    {edit("hi2", "M2 to %")}
                  </div>
                </section>
              )}
            </>
          )}
          {page === "Mana" && (
            <section className="pane assist-pane">
              <div className="row apart">
                {toggle(
                  "mana",
                  "Mana overlay",
                  "Finds the bar automatically while this game is in front.",
                )}
                {o.mana && locate}
              </div>
              {o.mana ? (
                <>
                  <div className="assist-grid">
                    <Field label="10% scale">
                      <select
                        aria-label="10% scale"
                        className="select"
                        value={
                          !o.ticks ? "off" : o.forceScale ? "always" : "auto"
                        }
                        onChange={(e) =>
                          patch({
                            ticks: e.target.value !== "off",
                            forceScale: e.target.value === "always",
                          })
                        }
                      >
                        <option value="off">Off · use my own</option>
                        <option value="auto">Auto · avoid duplicates</option>
                        <option value="always">Always show ram.cc</option>
                      </select>
                    </Field>
                    {toggle("percent", "Live percentage")}
                    {toggle(
                      "marks",
                      "Spell ranges",
                      "Scan moves first. Select a spell in game to show its M1 and M2 ranges.",
                    )}
                  </div>
                  <div className="assist-meter">
                    <div
                      style={
                        o.percent && stats && stats.value >= 0
                          ? {
                              background:
                                "linear-gradient(to right, var(--accent) " +
                                stats.value +
                                "%, var(--surface) " +
                                stats.value +
                                "%)",
                            }
                          : undefined
                      }
                    />
                    <span>0%</span>
                    <span>25%</span>
                    <span>50%</span>
                    <span>75%</span>
                    <span>100%</span>
                  </div>
                  {o.percent && o.bar && (
                    <div className="hint">
                      {stats && stats.value >= 0
                        ? "Last reading " +
                          stats.value +
                          "% · " +
                          stats.rate +
                          " samples/s · " +
                          stats.capture +
                          " ms average capture · " +
                          stats.draw +
                          " ms last redraw including capture"
                        : "Focus the game to sample live mana."}
                    </div>
                  )}
                  {o.bar ? (
                    <>
                      <small>
                        BAR BOUNDS · {o.barWidth || o.width} × {o.barHeight || o.height}
                      </small>
                      <div className="assist-fields">
                        {(["x", "y", "w", "h"] as const).map((k, i) => (
                          <Num
                            key={k}
                            label={["Left", "Top", "Width", "Height"][i]}
                            n={o.bar![k]}
                            set={(v) => patch({ bar: { ...o.bar!, [k]: v } })}
                          />
                        ))}
                      </div>
                    </>
                  ) : (
                    <p>
                      Bring the game to the front. The bar is detected automatically
                      once both edges are visible. Choose a display above.
                    </p>
                  )}
                </>
              ) : (
                <p>
                  Enable the overlay to configure live readings, a percentage
                  scale and spell ranges.
                </p>
              )}
            </section>
          )}

          {page === "Automation" && (
            <>
              <div className="row apart assist-wrap">
                <div>
                  <strong>Hotbar</strong>
                  <span className="hint"> · {o.slots.length ? o.slots.length + " moves saved" : "Scan to fill the key lists"}</span>
                </div>
                <Btn disabled={!pid || locked} onClick={() => action("scanOnce")}>
                  <ScanLine /> Find moves
                </Btn>
              </div>
              <div className="assist-modes">
                {(Object.keys(modes) as Mode[]).map((k) => (
                  <button
                    key={k}
                    disabled={locked}
                    aria-pressed={mode === k}
                    onClick={() => {
                      choose(k);
                      arm(false);
                      say("");
                    }}
                  >
                    {modes[k]}
                    <span className={o[k] ? "good" : "muted"}>
                      {o[k] ? "Enabled" : "Off"}
                    </span>
                  </button>
                ))}
              </div>
              <section className="pane assist-pane">
                <div className="row apart">
                  {toggle(
                    mode,
                    modes[mode],
                    {
                      snap: "Charge into the chosen mana range, equip, click and unequip. Counts attempts.",
                      brew: "Combine hotbar ingredients or learned inventory cards in sequence.",
                      sell: "Appraise and confirm the sale of a learned inventory item.",
                      day: "Play, equip a chair, sit, wait and return to the menu.",
                      gacha: "Sit, choose each creature in game and repeat until your scroll or spending limit.",
                    }[mode],
                  )}
                  <Btn
                    kind="primary"
                    disabled={
                      locked ||
                      !pid ||
                      !o[mode] ||
                      !!missing ||
                      (notify && !webhook.trim())
                    }
                    onClick={() =>
                      mode === "sell" || mode === "gacha" ? arm(true) : action("start")
                    }
                  >
                    <Play />
                    Start
                  </Btn>
                </div>
                {missing && o[mode] && (
                  <div className="assist-status">{missing}</div>
                )}
                {confirm && mode === "gacha" && o.gacha && !missing && (
                  <div className="assist-status roll-review">
                    <strong>Confirm on {nameOf(account.username)} · {r.desired.trim() || "Any scroll"}</strong>
                    <p>Up to {r.count} {r.count === 1 ? "roll" : "rolls"} at 250 silver each. Pick the creature in game each time. ram.cc then pays automatically and checks your inventory. Approval ends with this run.</p>
                    <div className="row assist-wrap">
                      <Btn disabled={locked || !pid} kind="primary" onClick={() => action("start", "", true)}>
                        Approve up to {(r.count * 250).toLocaleString()} silver
                      </Btn>
                      {r.count === 1 && <Btn disabled={locked || !pid} onClick={() => action("start")}>I’ll pay manually</Btn>}
                      <Btn onClick={() => arm(false)}>Cancel</Btn>
                    </div>
                  </div>
                )}
                {confirm && mode === "sell" && o.sell && !missing && (
                  <div className="assist-status">
                    <strong>
                      Sell {r.count} item(s) on {nameOf(account.username)}?
                    </strong>{" "}
                    This clicks Confirm and Sure. Check the item and positions
                    first.
                    <div className="row">
                      <Btn kind="danger" onClick={() => action("start")}>
                        Confirm sale
                      </Btn>
                      <Btn onClick={() => arm(false)}>Cancel</Btn>
                    </div>
                  </div>
                )}
                {o[mode] && (
                  <fieldset className="assist-pane" disabled={locked}>
                    {mode === "gacha" && (
                      <>
                        <div className="assist-grid roll-settings">
                          <div>
                            <Field label="Desired scroll">
                              <input className="input" placeholder="e.g. Velo" value={r.desired} maxLength={60}
                                onChange={e => change({desired:e.target.value})}/>
                            </Field>
                            <p>Stops if you already have it. Required for multiple rolls.</p>
                          </div>
                          <div>
                            <Num label="Maximum rolls" n={r.count} min={1} max={500} set={count => change({count})}/>
                            <p>250 silver each · <strong>{(250 * r.count).toLocaleString()} silver max</strong></p>
                          </div>
                          <div>
                            <Num label="Return early by (seconds)" n={margin / 1000} min={30}
                              max={Math.max(30,Math.floor((o.dayRun.farmWait-o.dayRun.chairWait)/1000)-21)}
                              set={s=>change({margin:s*1000})}/>
                            <p>Tries Menu by <strong>{Math.max(0,(o.dayRun.farmWait-margin)/1000)}s</strong> after Play, including load time.</p>
                          </div>
                        </div>
                        <div className="assist-status roll-review">
                          <div className="row apart assist-wrap">
                            <strong>Day Farm · Chair key {o.dayRun.key}</strong>
                            <span>{o.slots.find(s=>keys[s.slot]===o.dayRun.key)?.name || "Check the chair slot"}</span>
                          </div>
                          <p>Sit and deselect the chair · {o.dayRun.chairWait} ms chair delay · {o.dayRun.farmWait/1000}s timer · {o.dayRun.menuWait/1000}s between visits</p>
                          <Toggle
                            label="Stay seated for days"
                            hint={`After the last verified roll, stay seated until ${Math.max(0,(o.dayRun.farmWait-margin)/1000)}s after Play while the shield is visible. A day reminder closes with Bye and uses the same timer. The test returns immediately.`}
                            checked={r.stayForDays !== false}
                            onChange={(stayForDays) => change({stayForDays})}
                          />
                          <p>Start on Play facing Xenyari. If the chair hides him, click him once when prompted. Choose each creature yourself. Keep the pointer unlocked. After payment, ram.cc checks the receipt and tries the centered Bye up to three times before reading inventory.</p>
                        </div>
                        <div className="row assist-wrap">
                          <Btn disabled={!pid || locked} onClick={()=>action("inspectNpc")}><ScanLine/> Check NPC &amp; shield</Btn>
                          <Btn disabled={!pid || locked} onClick={()=>action("testBag")}><ScanLine/> Read open inventory</Btn>
                          <span className="hint">Both checks are read-only.</span>
                        </div>
                        <div className="row assist-wrap">
                          <Btn disabled={!pid || locked} onClick={()=>action("returnMenu")}>Return to Menu</Btn>
                          <span className="hint">Dismiss a recognized single Bye before Menu. No Play or payment.</span>
                        </div>
                        <div className="row assist-wrap">
                          <Btn disabled={!pid || locked} onClick={()=>action("testNpc")}><MousePointer2/> Test NPC click</Btn>
                          <span className="hint">Choose the creature in game within 35s. This test selects Bye on a verified offer and tries Menu. No purchase.</span>
                        </div>
                        <p className="hint">Keep scrolls visible. A missing shield, unclear result or target match ends the run. A chime means Menu is still blocked. Check for Play and return manually if needed. Esc or changing focus stops all input, including Menu.</p>
                      </>
                    )}
                    {mode !== "gacha" && <>
                    <p>
                      {mode === "day"
                        ? "Start on the Play screen. ram.cc brings the linked game forward and finds Play automatically. Keep the cursor unlocked. Test Play stops when the HUD appears."
                        : "Switch to the selected game within 4 seconds of Start."}
                      {" "}Press Esc or switch windows to stop. Each Set button gives you 4 seconds to hover over a target in game.
                    </p>
                    {mode === "brew" && (
                      <>
                        <div className="row">
                          <select
                            aria-label="Recipe"
                            className="select"
                            value={o.index}
                            onChange={(e) => patch({ index: +e.target.value })}
                          >
                            {o.recipes.map((q, i) => (
                              <option key={i} value={i}>
                                {q.name}
                              </option>
                            ))}
                          </select>
                          <Btn
                            onClick={() =>
                              patch({
                                index: o.recipes.length,
                                recipes: [
                                  ...o.recipes,
                                  recipe("Recipe " + (o.recipes.length + 1)),
                                ],
                              })
                            }
                          >
                            <Plus />
                            New
                          </Btn>
                          <Btn
                            disabled={o.recipes.length === 1}
                            onClick={() =>
                              patch({
                                index: 0,
                                recipes: o.recipes.filter(
                                  (_, i) => i !== o.index,
                                ),
                              })
                            }
                          >
                            <Trash2 />
                            Delete
                          </Btn>
                        </div>
                        <Field label="Recipe name">
                          <input
                            className="input"
                            value={r.name}
                            onChange={(e) => change({ name: e.target.value })}
                          />
                        </Field>
                        <Toggle
                          label="Weapon smithing"
                          hint="Re-equip for every anvil click."
                          checked={r.weapons}
                          onChange={(weapons) => change({ weapons })}
                        />
                        <div className="row">
                          {calibration("pot", r.weapons ? "Anvil" : "Cauldron")}
                          {calibration("tool", r.weapons ? "Hammer" : "Spoon")}
                        </div>
                        <small>SEQUENCE</small>
                        {r.steps.map((s, i) => {
                          const apply = (p: Partial<Step>) =>
                            change({
                              steps: r.steps.map((q, j) =>
                                i === j ? { ...q, ...p } : q,
                              ),
                            });
                          return (
                            <div className="row assist-step" key={i}>
                              <b>{i + 1}</b>
                              {slotChoice(
                                s.item ? "item" : s.key,
                                (v) =>
                                  apply(
                                    v === "item"
                                      ? { item: "item" + crypto.randomUUID() }
                                      : { item: "", key: v },
                                  ),
                                true,
                              )}
                              {s.item && calibration(s.item, "Learn")}
                              <Num
                                label="Clicks"
                                n={s.clicks}
                                min={1}
                                max={99}
                                set={(clicks) => apply({ clicks })}
                              />
                              <Btn
                                title="Remove step"
                                disabled={r.steps.length <= 1}
                                onClick={() =>
                                  change({
                                    steps: r.steps.filter((_, j) => j !== i),
                                  })
                                }
                              >
                                <Trash2 />
                              </Btn>
                            </div>
                          );
                        })}
                        <Btn
                          onClick={() =>
                            change({
                              steps: [
                                ...r.steps,
                                { item: "", key: "1", clicks: 1 },
                              ],
                            })
                          }
                        >
                          <Plus />
                          Add step
                        </Btn>
                      </>
                    )}
                    {mode === "sell" && (
                      <>
                        <p>
                          Center the pointer over the item text to learn it.
                          Leave inventory open and keep the card in that
                          position. A changed card stops the run.
                        </p>
                        <div className="row assist-wrap">
                          {calibration("merchant", "Merchant")}
                          {calibration("item", "Learn item")}
                          {calibration("appraise", "Appraise")}
                          {calibration("confirm", "Confirm / Sure")}
                        </div>
                      </>
                    )}
                    <div className="assist-fields">
                      <Num
                        label={mode === "snap" ? "Attempts" : "Rounds"}
                        n={r.count}
                        min={1}
                        max={5000}
                        set={(count) => change({ count })}
                      />
                      {(mode === "day" || mode === "snap") && (
                        <Field
                          label={mode === "day" ? "Chair key" : "Spell key"}
                        >
                          {slotChoice(r.key, (key) => {
                            const s = o.slots.find(
                              (x) => x.slot === keys.indexOf(key),
                            );
                            change({
                              key,
                              ...(s?.hi ? { low: s.lo ?? 0, high: s.hi } : {}),
                            });
                          })}
                        </Field>
                      )}
                      {mode === "snap" && (
                        <>
                          <Num
                            label="Mana from %"
                            max={99}
                            n={r.low}
                            set={(low) => change({ low })}
                          />
                          <Num
                            label="Mana to %"
                            max={100}
                            n={r.high}
                            set={(high) => change({ high })}
                          />
                        </>
                      )}
                    </div>
                    {mode === "day" && (
                      <div className="row">
                        <Btn disabled={!pid || locked} onClick={() => action("testPlay")}>
                          <Play/> Test Play
                        </Btn>
                        {calibration("play", "Play position")}
                        <span className="hint">Optional · auto-detected each round</span>
                      </div>
                    )}
                    {mode === "snap" && (
                      <div className="row assist-wrap">
                        {locate}
                        <span className="muted">
                          {o.bar ? "Mana calibrated" : "Calibration needed"}
                        </span>
                        {(["M1", "M2"] as const).map((v, i) => {
                          const spell = o.slots.find(
                            (x) => x.slot === keys.indexOf(r.key),
                          );
                          const hi = i ? spell?.hi2 : spell?.hi;
                          return hi ? (
                            <Btn
                              key={v}
                              onClick={() =>
                                change({
                                  low: (i ? spell?.lo2 : spell?.lo) ?? 0,
                                  high: hi,
                                })
                              }
                            >
                              Use {v}
                            </Btn>
                          ) : null;
                        })}
                      </div>
                    )}
                    {mode === "snap" && (
                      <>
                        <Toggle
                          label="Detect casts and mana dings"
                          hint="Analyzes system output locally during training. Audio is never saved."
                          checked={r.sound}
                          onChange={(sound) => change({ sound })}
                        />
                        <div className="assist-fields">
                          <Num
                            label="Middle of range (%)"
                            min={1}
                            max={100}
                            n={r.middle}
                            set={(middle) => change({ middle })}
                          />
                          {r.sound && (
                            <Num
                              label="Cast match threshold"
                              min={0.5}
                              max={0.99}
                              step={0.01}
                              n={r.match}
                              set={(match) => change({ match })}
                            />
                          )}
                        </div>
                      </>
                    )}
                    <small>TIMING · MILLISECONDS</small>
                    <div className="assist-fields">
                      {mode === "snap" ? (
                        <>
                          {delay("gHold", "G hold")}
                          {delay("gGap", "G gap · 0 disables")}
                          {delay("chargeWait", "Recharge delay")}
                          {delay("rest", "Cast rest")}
                        </>
                      ) : (
                        <>
                          {delay("arrive", "Cursor settle")}
                          {delay("hold", "Click hold")}
                          {mode === "day" ? (
                            <>
                              {delay("playWait", "Minimum after Play")}
                              {delay("chairWait", "Before sitting")}
                              {delay("farmWait", "Seated time")}
                              {delay("menuWait", "Menu wait")}
                            </>
                          ) : (
                            <>
                              {delay("gap", "Click gap")}
                              {delay("pick", "After pickup")}
                              {delay(
                                "wait",
                                mode === "sell"
                                  ? "Before appraisal"
                                  : "Before tool",
                              )}
                              {delay("after", "Between rounds")}
                            </>
                          )}
                        </>
                      )}
                    </div>
                    {mode !== "snap" && (
                      <Toggle
                        label="Nudge cursor before clicks"
                        checked={r.nudge}
                        onChange={(nudge) => change({ nudge })}
                      />
                    )}
                    {mode !== "sell" && (
                      <>
                        <hr />
                        <Toggle
                          label="Discord progress alerts"
                          hint={
                            mode === "snap"
                              ? "Every 250 attempts."
                              : mode === "day"
                                ? "Every 30 minutes of chair waits."
                                : "On completion or a missing ingredient."
                          }
                          checked={notify}
                          onChange={(v) => {
                            setNotify(v);
                            setShot(false);
                            setWebhook("");
                          }}
                        />
                        {notify && (
                          <>
                            <Field label="Discord webhook · for this session only">
                              <input
                                type="password"
                                className="input"
                                autoComplete="off"
                                placeholder="https://discord.com/api/webhooks/…"
                                value={webhook}
                                onChange={(e) => setWebhook(e.target.value)}
                              />
                            </Field>
                            {mode === "day" && (
                              <Toggle
                                label="Include the game window in alerts"
                                hint="The picture can include chat and usernames."
                                checked={shot}
                                onChange={setShot}
                              />
                            )}
                          </>
                        )}
                      </>
                    )}
                    </>}
                  </fieldset>
                )}
              </section>
            </>
          )}
        </>
      )}
    </div>
  );
}
