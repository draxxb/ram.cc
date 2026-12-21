import { useState } from "react";
import {
  ArrowRight,
  Copy,
  Gamepad2,
  History,
  Search,
  RefreshCw,
} from "lucide-react";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { useApp } from "../store";
import { invoke } from "@tauri-apps/api/core";
import { api } from "../api";
import { Btn } from "../components";

export function Recent({
  pick,
  compact = false,
  active = "",
}: {
  pick: (id: number) => void;
  compact?: boolean;
  active?: string;
}) {
  const { snap, saveSettings, toast, refresh } = useApp();
  const [q, filter] = useState("");
  const ids = snap?.recent_places || [];
  const rows = ids.map((id) => ({
    id,
    name: snap?.games.find((g) => g.place_id === id)?.name || "",
  }));
  const shown = rows.filter((g) =>
    (g.name + " " + g.id).toLowerCase().includes(q.toLowerCase().trim()),
  );
  const [checking, setChecking] = useState(false);
  const reload = async () => {
    setChecking(true);
    let success = 0;
    for (const id of ids) {
      try {
        if (await api.placeInfo(id)) success++;
      } catch {
        break;
      }
    }
    try {
      success = await invoke<number>("refresh_titles");
    } catch {
      /* Keep individually resolved titles. */
    }
    await refresh();
    setChecking(false);
    toast(
      "Found names for " + success + " of " + ids.length + " places.",
      success === ids.length ? "good" : "warn",
    );
  };
  const copy = async (id: number) => {
    try {
      await writeText(String(id));
      toast("Place ID copied.", "good");
    } catch (e) {
      toast(String(e), "bad");
    }
  };
  const list = (
    <div className="recent-list">
      <div className="row recent-search">
        <Search />
        <input
          className="input grow"
          value={q}
          placeholder="Search by game or Place ID"
          onChange={(e) => filter(e.target.value)}
        />
      </div>
      {!shown.length && (
        <p className="muted">
          {q
            ? "No matching games."
            : "Launch a game or transfer RecentGames.json to fill this list."}
        </p>
      )}
      {shown.map((g, i) => (
        <div
          key={g.id}
          className={"game-line " + (active === String(g.id) ? "current" : "")}
        >
          <button
            className="choose-game"
            onClick={() => pick(g.id)}
            title={"Use " + (g.name || g.id) + " in the launcher"}
          >
            <span
              className="tile"
              style={{
                background:
                  "linear-gradient(135deg,hsl(" +
                  ((i * 48 + 189) % 360) +
                  " 64% 54% / .58),#4152a569)",
              }}
            >
              <Gamepad2 />
            </span>
            <span className="grow">
              <b>{g.name || "Name unavailable"}</b>
              <span className="mono">Place ID · {g.id}</span>
            </span>
            {!compact && (
              <span className="use-game">
                Use in launcher <ArrowRight />
              </span>
            )}
          </button>
          <Btn
            icon
            kind="ghost"
            title="Copy Place ID"
            onClick={() => copy(g.id)}
          >
            <Copy />
          </Btn>
        </div>
      ))}
    </div>
  );
  if (compact) return list;
  return (
    <div className="desk">
      <div className="page-title">
        <div>
          <small>GAME LIBRARY</small>
          <h1>Recent games</h1>
        </div>
        <label className="row muted">
          Keep up to
          <select
            className="select"
            value={snap?.settings.max_recent || 12}
            onChange={(e) =>
              saveSettings({ max_recent: Number(e.target.value) })
            }
          >
            {[
              ...new Set([
                5,
                8,
                12,
                20,
                30,
                50,
                snap?.settings.max_recent || 12,
              ]),
            ]
              .sort((a, b) => a - b)
              .map((n) => (
                <option key={n} value={n}>
                  {n} games
                </option>
              ))}
          </select>
        </label>
      </div>
      <section className="pane">
        <div className="row">
          <History />
          <h3 className="grow">Recently launched · {ids.length}</h3>
          <Btn disabled={!ids.length || checking} onClick={reload}>
            <RefreshCw />
            {checking ? "Looking up…" : "Check names"}
          </Btn>
        </div>
        <p>
          Choose a game to fill the Place ID on Accounts. The previous Job ID
          will be cleared.
        </p>
        {list}
      </section>
    </div>
  );
}
