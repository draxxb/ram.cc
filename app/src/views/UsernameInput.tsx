import { useEffect, useId, useRef, useState } from "react";
import { Search, UserPlus, UserRound } from "lucide-react";
import { api } from "../api";
import { Btn } from "../components";

const valid = /^[a-z0-9_]{3,20}$/i;

export function UsernameInput({value, change, submit, hasSource}: {
  value: string; change: (s: string) => void; submit: (target: string) => void; hasSource: boolean;
}) {
  const id = useId();
  const [options, setOptions] = useState<string[]>([]);
  const [cursor, setCursor] = useState(-1);
  const [status, setStatus] = useState("");
  const [original, setOriginal] = useState("");
  const generation = useRef(0);
  const pending = useRef(false);
  const queued = useRef(false);
  const verified = useRef("");
  const [hidden, hide] = useState(false);
  const timer = useRef<number | undefined>(undefined);
  const input = useRef<HTMLInputElement | null>(null);

  function reset() {
    window.clearTimeout(timer.current);
    generation.current++;
    queued.current = false;
    hide(false);
    pending.current = false;
    setOptions([]);
    setCursor(-1);
    setStatus("");
    setOriginal("");
  }
  useEffect(() => () => { generation.current++; window.clearTimeout(timer.current); }, []);

  function lookup(name: string, search: boolean) {
    reset();
    verified.current = "";
    if (!valid.test(name)) return;
    const request = generation.current;
    pending.current = true;
    timer.current = window.setTimeout(async () => {
      setStatus(search ? "Searching Roblox…" : "Checking spelling…");
      try {
        const {names, correction} = await api.usernameSuggestions(name, search);
        if (request !== generation.current) return;
        const exact = names[0]?.toLowerCase() === name.toLowerCase();
        const corrected = correction && !search ? correction : "";
        const target = corrected || (exact ? names[0] : "");
        const clicked = queued.current;
        queued.current = false;
        if (target && clicked && (exact || !hasSource)) {
          reset();
          change(target);
          submit(target);
          return;
        }
        setOptions(names);
        if (corrected) {
          verified.current = corrected;
          setOriginal(name);
          change(corrected);
          setStatus(clicked ? "Check the correction, then click Follow." : "Corrected from @" + name);
        } else {
          if (exact) verified.current = name;
          setStatus(!names.length ? "No matches. Check spelling or try the search icon." :
            exact ? "Roblox usernames" : clicked ? "Choose a username below, then click Follow." : "Closest matches");
          if (names.length && !exact) setCursor(0);
        }
      } catch (e) {
        if (request === generation.current) {
          queued.current = false;
          setStatus(String(e));
        }
      } finally {
        if (request === generation.current) pending.current = false;
      }
    }, search ? 0 : 750);
  }

  function choose(name: string) {
    reset();
    verified.current = name;
    change(name);
  }

  function follow() {
    hide(false);
    if (!valid.test(value)) {
      setStatus("Enter a Roblox username with 3–20 letters, digits or underscores.");
      return;
    }
    // Keep one explicit click through the debounce and network request.
    // Editing the field or leaving during lookup cancels that intent.
    if (pending.current) {
      queued.current = true;
      setStatus("Checking spelling before Follow…");
      return;
    }
    if (options.length && options[0].toLowerCase() !== value.toLowerCase()) {
      setStatus("Choose a username below, then click Follow.");
      setCursor(i => Math.max(0,i));
      return;
    }
    if (verified.current !== value) {
      lookup(value, false);
      queued.current = true;
      setStatus("Checking spelling before Follow…");
      return;
    }
    reset();
    submit(value);
  }

  return <>
    <div className="name-input">
      <input ref={input} className="input" role="combobox" aria-autocomplete="both" aria-expanded={!!status && !hidden}
        aria-label="Username to follow" aria-controls={status && !hidden ? id : undefined} autoComplete="off" spellCheck={false}
        aria-activedescendant={!hidden && options[cursor] ? id+"-"+cursor : undefined}
        placeholder="Username to follow" value={value}
        onChange={e => {
          const name = e.target.value.replace(/^\s*@?/, "").trimEnd();
          change(name);
          lookup(name, false);
        }}
        onFocus={() => hide(false)}
        onBlur={() => {
          if (pending.current) reset();
          else hide(true);
        }}
        onKeyDown={e => {
          if (e.nativeEvent.isComposing) return;
          if (e.key === "Escape") {
            if (original) choose(original); else reset();
            return;
          }
          if (options.length && (e.key === "ArrowDown" || e.key === "ArrowUp")) {
            e.preventDefault();
            setCursor(i => e.key === "ArrowDown" ? (i+1)%options.length : (i<=0 ? options.length : i)-1);
          } else if (e.key === "Enter") {
            e.preventDefault();
            if (options[cursor]) choose(options[cursor]);
            else if (original) reset();
            else follow();
          }
        }}/>
      <button className="public-search" type="button" aria-label="Search Roblox users"
        title="Search public Roblox users by username or display name" disabled={!valid.test(value)}
        onMouseDown={e=>e.preventDefault()} onClick={() => { input.current?.focus(); lookup(value,true); }}>
        <Search/>
      </button>
      {status && !hidden && <div className="name-options" id={id} role="listbox" aria-label="Public Roblox usernames">
        <div className="correction-line">
          <span role="status" className="hint">{status}</span>
          {original && <button type="button" title="Restore what you typed (Esc)" onMouseDown={e=>e.preventDefault()}
            onClick={()=>choose(original)}>Undo</button>}
        </div>
        {options.map((name,i) => <button type="button" role="option" tabIndex={-1} key={name} id={id+"-"+i}
          aria-selected={i===cursor} onMouseDown={e=>e.preventDefault()} onClick={()=>choose(name)}>
          <UserRound/><span className="ellipsis">@{name}</span>
          {i===0 && <small>{original ? "Corrected" : name.toLowerCase()===value.toLowerCase() ? "Exact" : "Closest"}</small>}
        </button>)}
      </div>}
    </div>
    <Btn onMouseDown={e=>e.preventDefault()} onClick={follow} disabled={!value.trim()} title={hasSource ? "Join this player with selected accounts" : "Choose an account to join this player"}><UserPlus/>Follow</Btn>
  </>;
}
