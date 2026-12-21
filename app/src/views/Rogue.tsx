import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Coins, Heart, Sun, ScanLine, Eraser, ShieldCheck } from "lucide-react";
import { useApp } from "../store";
import { Avatar, Btn, Toggle } from "../components";
import type { Account } from "../api";

const date = (at: number) => new Date(at * 1000).toLocaleString();
export function lifeColor(a: Account) {
  const lives = a.hud_reads.lives ? a.rogue?.lives : null;
  return lives === 1 || lives === 3 ? lives : undefined;
}
export function Counters({ a }: { a: Account }) {
  const v = a.rogue;
  const fields = a.hud_reads;
  if(!fields.lives && !fields.days && !fields.silver) return <span className="muted reads-off">HUD off</span>;
  const olderLives = !!v?.lives_at && v.lives_at < v.at;
  const olderDays = !!v?.days_at && v.days_at < v.at;
  const olderSilver = !!v?.silver_at && v.silver_at < v.at;
  return (
    <span
      className="counters"
      title={v ? "Last confirmed " + date(v.at) : "No confirmed reading"}
    >
      {fields.lives&&<span data-life={lifeColor(a)} title={v?.lives!=null?"Lives · "+date(v.lives_at??v.at):"No lives reading"}>
        <Heart /> {v?.lives ?? "–"} {v?.lives === 1 ? "life" : "lives"}{olderLives && <small aria-label="Earlier life reading"> ↺</small>}
      </span>}
      {fields.days&&<span title={v?.days!=null?"Days · "+date(v.days_at??v.at):"No day reading"}>
        <Sun /> Day {v?.days!=null ? String(v.days).padStart(3, "0") : "–––"}{olderDays && <small aria-label="Earlier day reading"> ↺</small>}
      </span>}
      {fields.silver&&<span className="silver" title={v?.silver_at ? (olderSilver ? "Previous silver reading · " : "Silver · ") + date(v.silver_at) : "No confirmed silver reading"}>
        <Coins/> {v?.silver?.toLocaleString() ?? "–"}<span className="currency"> silver</span>{olderSilver && <small aria-label="Earlier silver reading"> ↺</small>}
      </span>}
    </span>
  );
}

import { Assist } from "./Assist";
export function Rogue({visible}:{visible:boolean}){
  return <Assist visible={visible}><CounterPage /></Assist>
}
function CounterPage() {
  const { accounts, nameOf, settings, saveSettings, refresh, toast } = useApp();
  const [state, set] = useState<[string, number | null]>(["", null]);
  const [query, search] = useState("");
  const enabled = !!settings?.rogue_enabled;
  useEffect(() => {
    if (!enabled) return;
    const update = () =>
      invoke<[string, number | null]>("rogue_status")
        .then(set)
        .catch(() => {});
    void update();
    window.addEventListener("focus", update);
    return () => window.removeEventListener("focus", update);
  }, [enabled, accounts, settings?.rogue_once, settings?.rogue_interval]);
  const active = accounts.find((a) => a.id === state[1]);
  const filtered = accounts.filter((a) =>
    [nameOf(a.username), a.alias, a.group]
      .join(" ")
      .toLowerCase()
      .includes(query.toLowerCase()),
  );
  const clear = async (id: number) => {
    try {
      await invoke("clear_rogue", { id });
      await refresh();
      toast("Saved reading cleared.");
    } catch (e) {
      toast(String(e), "bad");
    }
  };
  return (
    <>
      <div className="page-title">
        <div>
          <h1>Lives, days &amp; silver</h1>
        </div>
        <div className="row">
          <ScanLine size={18} />
          <span className={enabled ? "good" : "muted"}>
            {enabled ? "Tracking enabled" : "Tracking off"}
          </span>
        </div>
      </div>
      <section className="pane">
        <div className="row">
          <div className="grow">
            <Toggle
              label="Read the in-game counter"
              checked={enabled}
              onChange={(rogue_enabled) =>
                saveSettings({ rogue_enabled }).catch((e) =>
                  toast(String(e), "bad"),
                )
              }
            />
          </div>
          <Toggle
            label="Show counters on Accounts"
            checked={settings?.rogue_show ?? (enabled || accounts.some(a => !!a.rogue))}
            onChange={(rogue_show) => saveSettings({ rogue_show }).catch(e => toast(String(e), "bad"))}
          />
          <select
            className="select"
            aria-label="Scan schedule"
            value={
              settings?.rogue_once
                ? "once"
                : String(settings?.rogue_interval ?? 30)
            }
            onChange={(e) =>
              saveSettings(
                e.target.value === "once"
                  ? { rogue_once: true }
                  : {
                      rogue_once: false,
                      rogue_interval: Number(e.target.value),
                    },
              )
            }
          >
            <option value="once">Launch &amp; exit</option>
            {[6, 10, 30, 60].map((n) => (
              <option key={n} value={n}>
                Launch, every {n}s &amp; exit
              </option>
            ))}
          </select>
        </div>
        <p>
          <b>On launch, rejoin, Menu or Play</b> · Each linked Rogue Lineage client is checked independently. Windows can overlap. Leave them unminimized with the HUD enabled. Two matching readings confirm each value.{" "}
          Click Menu with the HUD visible to save before leaving. After Play, ram.cc waits three seconds and retries until the enabled counters appear. A zero balance needs six extra seconds to settle.
        </p>
        <p>
          <b>On exit</b> · With the counter visible, click the Roblox <b>×</b> or press <b>Alt+F4</b>. A matching pair is saved when the client exits. If the window disappears too quickly, the previous reading stays. Clients → Save &amp; close is also available.
        </p>
        <div className="row">
          <div className="track-state grow">
            <span className={enabled ? "good" : "muted"}>
              <ShieldCheck size={17} />
            </span>
            <span>
              {enabled
                ? (active ? nameOf(active.username) + " · " : "") +
                  (state[0] || "Waiting for Rogue Lineage")
                : "Off · saved readings stay available"}
            </span>
          </div>
          <Btn
            disabled={!enabled}
            onClick={async () => {
              try {
                await invoke("rescan");
                set(["Checking all linked Rogue Lineage clients", null]);
              } catch (e) {
                toast(String(e), "bad");
              }
            }}
          >
            Scan all accounts
          </Btn>
        </div>
        <p className="hint">
          Right-click an account and choose HUD readings to switch lives, days or silver on and off.
          Covered clients use a temporary window capture. Minimized or protected windows can’t always be read.
          Images stay in memory. Each counter updates independently. A ↺ marks a value kept from an earlier reading.
          Hover over a counter to see when it was last confirmed.
        </p>
      </section>
      <section className="pane">
        <div className="row">
          <h3 className="grow">Last confirmed by account</h3>
          <input
            className="input"
            placeholder="Find account or group"
            value={query}
            onChange={(e) => search(e.target.value)}
          />
        </div>
        {filtered.map((a) => (
          <div key={a.id} className="line" data-life={lifeColor(a)}>
            <Avatar name={nameOf(a.username)} seed={a.id} src={a.avatar_url} />
            <div className="grow">
              <b>{nameOf(a.username)}</b>
              <div className="hint">
                {a.rogue ? [a.rogue.source,date(a.rogue.at)].filter(Boolean).join(" · ") : "No reading yet"}
              </div>
            </div>
            <Counters a={a} />
            <Btn
              icon
              title="Clear saved reading"
              disabled={!a.rogue}
              onClick={() => clear(a.id)}
            >
              <Eraser />
            </Btn>
          </div>
        ))}
        {!accounts.length && (
          <p>Add or import an account to see its counters here.</p>
        )}
        {!!accounts.length && !filtered.length && <p>No matching accounts.</p>}
      </section>
    </>
  );
}
