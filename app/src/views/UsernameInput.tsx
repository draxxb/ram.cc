import { useEffect, useId, useRef, useState } from "react";
import { Search, UserPlus, UserRound } from "lucide-react";
import { api } from "../api";
import { Btn } from "../components";

const valid = /^[a-z0-9_]{3,20}$/i;

export function UsernameInput({value, change, submit, disabled}: {
  value: string; change: (s: string) => void; submit: () => void; disabled: boolean;
}) {
  const id = useId();
  const [options, setOptions] = useState<string[]>([]);
  const [cursor, setCursor] = useState(-1);
  const [status, setStatus] = useState("");
  const [original, setOriginal] = useState("");
  const generation = useRef(0);
  const pending = useRef(false);
  const timer = useRef<number | undefined>(undefined);
  const input = useRef<HTMLInputElement | null>(null);

  function reset() {
    window.clearTimeout(timer.current);
    generation.current++;
    pending.current = false;
    setOptions([]);
    setCursor(-1);
    setStatus("");
    setOriginal("");
  }
  useEffect(() => () => { generation.current++; window.clearTimeout(timer.current); }, []);

  function lookup(name: string, search: boolean) {
    reset();
    if (!valid.test(name)) return;
    const request = generation.current;
    pending.current = true;
    timer.current = window.setTimeout(async () => {
      setStatus(search ? "Searching Roblox…" : "Checking spelling…");
      try {
        const {names, correction} = await api.usernameSuggestions(name, search);
        if (request !== generation.current) return;
        setOptions(names);
        if (correction && !search) {
          setOriginal(name);
          change(correction);
          setStatus("Corrected from @" + name);
        } else {
          const exact = names[0]?.toLowerCase() === name.toLowerCase();
          setStatus(!names.length ? "No close matches" : exact ? "Roblox usernames" : "Closest matches");
          if (names.length && !exact) setCursor(0);
        }
      } catch (e) {
        if (request === generation.current) setStatus(String(e));
      } finally {
        if (request === generation.current) pending.current = false;
      }
    }, search ? 0 : 750);
  }

  function choose(name: string) {
    reset();
    change(name);
  }

  function follow() {
    // A click before the lookup finishes must not launch the old spelling.
    if (pending.current) {
      setStatus("Checking spelling…");
      return;
    }
    if (options.length && options[0].toLowerCase() !== value.toLowerCase()) {
      choose(options[cursor] ?? options[0]);
      return;
    }
    reset();
    submit();
  }

  return <>
    <div className="name-input">
      <input ref={input} className="input" role="combobox" aria-autocomplete="both" aria-expanded={!!status}
        aria-label="Username to follow" aria-controls={status ? id : undefined} autoComplete="off" spellCheck={false}
        aria-activedescendant={options[cursor] ? id+"-"+cursor : undefined}
        placeholder="Username to follow" value={value}
        onChange={e => {
          const name = e.target.value.replace(/^\s*@?/, "").trimEnd();
          change(name);
          lookup(name, false);
        }}
        onBlur={reset}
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
      {status && <div className="name-options" id={id} role="listbox" aria-label="Public Roblox usernames">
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
    <Btn onMouseDown={e=>e.preventDefault()} onClick={follow} disabled={disabled || !value.trim()}><UserPlus/>Follow</Btn>
  </>;
}
