import { useEffect, useId, useRef, useState } from "react";
import { Search, UserRound } from "lucide-react";
import { api } from "../api";

export function UsernameInput({value,change,submit}:{
  value:string;change:(s:string)=>void;submit:()=>void
}) {
  const id=useId();
  const [options,setOptions]=useState<string[]>([]);
  const [cursor,setCursor]=useState(-1);
  const [status,setStatus]=useState("");
  const [open,setOpen]=useState(false);
  const generation=useRef(0);
  const timer=useRef<number | undefined>(undefined);
  const valid=/^[a-z0-9_]{3,20}$/i;
  function reset(){
    window.clearTimeout(timer.current);
    generation.current++;
    setOpen(false);setOptions([]);setCursor(-1);setStatus("");
  }
  useEffect(()=>()=>{generation.current++;window.clearTimeout(timer.current)},[]);
  function lookup(name:string,search:boolean){
    reset();
    if(!valid.test(name)) return;
    const request=generation.current;
    timer.current=window.setTimeout(async()=>{
      setOpen(true);
      setStatus(search?"Searching Roblox…":"Checking spelling…");
      try{
        const names=await api.usernameSuggestions(name,search);
        if(request!==generation.current) return;
        setOptions(names);
        setStatus(names.length ? (search?"Roblox results":"Roblox usernames") : "No close matches");
      }catch(e){if(request===generation.current)setStatus(String(e))}
    },search ? 0 : 550);
  }
  function choose(name:string){reset();change(name)}
  return <div className="name-input">
    <input className="input" role="combobox" aria-autocomplete="list" aria-expanded={open}
      aria-label="Username to follow" aria-controls={open?id:undefined} autoComplete="off" spellCheck={false}
      aria-activedescendant={options[cursor] ? id+"-"+cursor : undefined}
      placeholder="Username to follow" value={value}
      onChange={e=>{const name=e.target.value.replace(/^\s*@?/,"").trimEnd();change(name);lookup(name,false)}}
      onBlur={reset}
      onKeyDown={e=>{
        if(e.nativeEvent.isComposing) return;
        if(e.key==="Escape"){reset();return}
        if(options.length && (e.key==="ArrowDown" || e.key==="ArrowUp")){
          e.preventDefault();
          setCursor(i=>e.key==="ArrowDown"?(i+1)%options.length:(i<=0?options.length:i)-1);
        } else if(e.key==="Enter"){
          e.preventDefault();
          if(options[cursor]) choose(options[cursor]);
          else {reset();submit()}
        }
      }}/>
    <button className="public-search" type="button" aria-label="Search Roblox users"
      title="Search public Roblox users by username or display name" disabled={!valid.test(value)}
      onMouseDown={e=>e.preventDefault()} onClick={e=>{
        e.currentTarget.parentElement?.querySelector("input")?.focus();
        lookup(value,true);
      }}><Search/></button>
    {open && <div className="name-options" id={id} role="listbox" aria-label="Public Roblox usernames">
      <div role="status" className="hint">{status}</div>
      {options.map((name,i)=><button type="button" role="option" tabIndex={-1} key={name} id={id+"-"+i}
        aria-selected={i===cursor} onMouseDown={e=>e.preventDefault()} onClick={()=>choose(name)}>
        <UserRound/><span className="ellipsis">@{name}</span>
        {name.toLowerCase()===value.toLowerCase()&&<small>Exact</small>}
      </button>)}
    </div>}
  </div>;
}
