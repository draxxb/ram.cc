import { useState } from "react";
import { createPortal } from "react-dom";
import { invoke } from "@tauri-apps/api/core";
import { Btn, Modal } from "../components";
import { useApp } from "../store";
import type { Account } from "../api";

const tabs = {
  Counters: { lives: "Read lives", days: "Read days", silver: "Read silver", counter_display: "On account rows" },
  Overlays: { hot: "Hotbar tracker", cooldowns: "Cooldowns", mana: "Mana overlay", percent: "Live percentage", marks: "Spell ranges", scale: "Mana scale" },
  Tools: { snap: "Snap trainer", brew: "Alchemy / Smith", sell: "Appraise sell", day: "Day farm", gacha: "Gacha" },
  Launch: { stop_macros_on_exit: "Stop macros on exit", full_quality: "Full quality" },
};
type Tab = keyof typeof tabs;
const exclusions = "rogue.assist.excluded.v1";

export function splitChanges(values: Record<string,string>) {
  const account: Record<string,boolean|string> = {};
  const overlay: Record<string,boolean> = {};
  for (const [key,value] of Object.entries(values)) {
    if (value === "Keep") continue;
    if (key === "scale") {
      overlay.ticks = value !== "Off";
      overlay.forceScale = value === "Always";
    } else if (key === "counter_display") account[key] = value;
    else if (key in tabs.Counters || key in tabs.Launch) account[key] = value === "On";
    else if (key in tabs.Overlays || key in tabs.Tools) overlay[key] = value === "On";
  }
  return {account,overlay};
}

export function mergeProfile(raw: string|null, patch: Record<string,boolean>) {
  const profile = raw === null ? {} : JSON.parse(raw);
  if (!profile || typeof profile !== "object" || Array.isArray(profile))
    throw Error("Unable to read an account’s assist settings.");
  return JSON.stringify({...profile, ...patch});
}

function initialSelection(accounts: Account[]) {
  let excluded: number[] = [];
  try {
    const saved = JSON.parse(localStorage.getItem(exclusions) || "[]");
    if (Array.isArray(saved)) excluded = saved;
  } catch { return new Set<number>(); }
  const skip = new Set(excluded);
  return new Set(accounts.filter(a => !skip.has(a.id)).map(a=>a.id));
}

export function SharedSettings({ordered, online, prefix, close, applied}: {
  ordered: Account[];
  online: Set<number>;
  prefix: string;
  close: () => void;
  applied: (ids:number[],patch:Record<string,boolean>) => void;
}) {
  const {nameOf,settings,toast,refresh} = useApp();
  const [tab,setTab] = useState<Tab>("Counters");
  const [query,search] = useState("");
  const [selected,select] = useState(()=>initialSelection(ordered));
  const [values,set] = useState<Record<string,string>>({});
  const [saving,busy] = useState(false);
  const [error,fail] = useState("");
  const needle = query.trim().toLowerCase();
  const shown = ordered.filter(a => (nameOf(a.username)+" "+a.group).toLowerCase().includes(needle));
  const ids = ordered.filter(a=>selected.has(a.id)).map(a=>a.id);
  const changed = Object.values(values).filter(v=>v!=="Keep").length;
  const hints = {
    Counters: settings?.rogue_enabled ? "Follow uses your global display setting." : "HUD tracking is paused. Enable it in Counters to start reading.",
    Overlays: "Enable Mana overlay for percentage and ranges. Scan each window separately.",
    Tools: "Enabling a tool makes it available. You still start it manually.",
    Launch: "Only scripts started by ram.cc are affected. Main accounts keep full quality.",
  };
  function include(yes:boolean) {
    const next = new Set(selected);
    for(const a of shown) yes ? next.add(a.id) : next.delete(a.id);
    select(next);
  }
  async function apply() {
    if (!ids.length || !changed || saving) return;
    busy(true);
    fail("");
    const {account,overlay} = splitChanges(values);
    const previous = new Map<string,string|null>();
    const writes = new Map<string,string>();
    try {
      if (Object.keys(overlay).length) {
        for (const id of ids) {
          const key = prefix + id;
          writes.set(key,mergeProfile(localStorage.getItem(key),overlay));
        }
      }
      writes.set(exclusions,JSON.stringify(ordered.filter(a=>!selected.has(a.id)).map(a=>a.id)));
      for (const [key,value] of writes) {
        const old = localStorage.getItem(key);
        localStorage.setItem(key,value);
        previous.set(key,old);
      }
      if (Object.keys(account).length) await invoke("apply_preferences",{ids,patch:account});
    } catch (e) {
      for (const [key,old] of [...previous].reverse()) {
        if (old === null) localStorage.removeItem(key);
        else localStorage.setItem(key,old);
      }
      fail(String(e));
      busy(false);
      return;
    }
    applied(ids,overlay);
    close();
    toast("Updated "+ids.length+(ids.length===1?" account":" accounts"),"good");
    if (Object.keys(account).length) void refresh();
  }

  return createPortal(<Modal wide title="Apply to accounts" onClose={()=>{if(!saving)close()}}
    footer={<>
      <span className="grow muted shared-total">{changed} {changed===1?"change":"changes"} · {ordered.length-ids.length} excluded</span>
      <Btn disabled={saving} onClick={close}>Cancel</Btn>
      <Btn kind="primary" disabled={saving || !changed || !ids.length} onClick={apply}>
        {saving?"Applying…":"Apply to "+ids.length+(ids.length===1?" account":" accounts")}
      </Btn>
    </>}>
    <div className="shared-prefs">
      <section className="shared-people">
        <strong>{ids.length} of {ordered.length} included</strong>
        <input aria-label="Search accounts or groups" placeholder="Search accounts or groups" className="input" value={query} onChange={e=>search(e.target.value)}/>
        <div className="shared-choice">
          {needle ? <>
            <button onClick={()=>include(true)}>Include shown</button>
            <button onClick={()=>include(false)}>Exclude shown</button>
          </> : <>
            <button onClick={()=>include(true)}>All</button>
            <button onClick={()=>select(new Set(online))}>Live</button>
            <button onClick={()=>include(false)}>None</button>
          </>}
        </div>
        <div className="shared-list">
          {!shown.length && <p className="muted">No matches</p>}
          {shown.map(a=><label key={a.id}>
            <input type="checkbox" checked={selected.has(a.id)} onChange={e=>{
              const next=new Set(selected);
              e.target.checked?next.add(a.id):next.delete(a.id);
              select(next);
            }}/>
            <span>{nameOf(a.username)}{a.group && <small>{a.group}</small>}</span>
            {online.has(a.id) && <b>● Live</b>}
          </label>)}
        </div>
      </section>
      <section className="shared-options">
        <div className="shared-choice">
          {(Object.keys(tabs) as Tab[]).map(t=><button key={t} aria-pressed={tab===t} onClick={()=>setTab(t)}>
            {t}{Object.keys(tabs[t]).some(k=>values[k] && values[k]!=="Keep")?" •":""}
          </button>)}
        </div>
        <div className="shared-hint">Keep leaves each account’s current setting alone.</div>
        {Object.entries(tabs[tab]).map(([key,label])=>
          <div className="shared-row" key={key}>
            <span>{label}</span>
            <div className="shared-choice" role="group" aria-label={label}>
              {(key==="scale"?["Keep","Auto","Always","Off"]:key==="counter_display"?["Keep","Follow","Show","Hide"]:["Keep","On","Off"]).map(v=>
                <button key={v} aria-pressed={(values[key]??"Keep")===v} onClick={()=>set({...values,[key]:v})}>{v}</button>)}
            </div>
          </div>)}
        <p className="shared-hint">{hints[tab]}</p>
        <p className="shared-hint">Applies once. Your exclusions are remembered for next time.</p>
      </section>
    </div>
    {error && <div role="alert" className="bad">{error}</div>}
  </Modal>,document.body);
}
