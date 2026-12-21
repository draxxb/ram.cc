import type { Account, GroupLayout, GroupSort } from "../api";
import { ArrowDown, ArrowUp, ChevronDown, ChevronRight, GripVertical } from "lucide-react";
import { useRef, useState } from "react";

const sortLabels: Record<GroupSort, string> = {
  manual: "Manual", lives: "Lives", silver: "Silver", days: "Days",
  username: "Username", robux: "Robux", last_used: "Last used",
};

export function groupOrder(names: string[], saved: GroupLayout[]) {
  const remaining = new Set(names);
  const known = saved.filter(g => remaining.delete(g.name));
  const added = [...remaining].sort((a,b) => !a ? 1 : !b ? -1 : a.localeCompare(b));
  return known.concat(added.map(name => ({ name, collapsed: false, sort: "manual", descending: false })));
}

export function moveGroup(order: GroupLayout[], name: string, target: string, after: boolean) {
  const from = order.find(g => g.name === name);
  if (!from || name === target) return order;
  const next = order.filter(g => g !== from);
  const to = next.findIndex(g => g.name === target);
  if (to < 0) return order;
  next.splice(to + Number(after), 0, from);
  return next;
}

export function sortRows(rows: Account[], {sort, descending}: GroupLayout) {
  if (sort === "manual") return rows;
  const value = (a: Account) => {
    if (sort === "username") return a.username;
    if (sort === "last_used" || sort === "robux") return a[sort];
    if (sort === "lives" || sort === "days" || sort === "silver")
      return a.hud_reads[sort] ? a.rogue?.[sort] : null;
    return null;
  };
  return [...rows].sort((a,b) => {
    const x = value(a), y = value(b);
    if (x == null || y == null) return Number(x == null) - Number(y == null);
    const cmp = typeof x === "string" ? x.localeCompare(String(y), undefined, { sensitivity: "base" }) : x - Number(y);
    return descending ? -cmp : cmp;
  });
}

type Drop = { from: string; to: string; after: boolean };

export function useGroupDrag(order: GroupLayout[], save: (next: GroupLayout[]) => void) {
  const [drop, setDrop] = useState<Drop | null>(null);
  const pending = useRef<Drop | null>(null);
  function cancel() {
    pending.current = null;
    setDrop(null);
  }
  function grip(name: string) {
    return {
      onPointerDown(e: React.PointerEvent<HTMLButtonElement>) {
        if (e.button !== 0 || !e.isPrimary) return;
        e.currentTarget.setPointerCapture(e.pointerId);
      },
      onPointerMove(e: React.PointerEvent<HTMLButtonElement>) {
        const el = e.currentTarget;
        if (!el.hasPointerCapture(e.pointerId)) return;
        const list = el.closest<HTMLElement>(".list")!;
        const r = list.getBoundingClientRect();
        if (e.clientY < r.top + 70) list.scrollTop -= 18;
        if (e.clientY > r.bottom - 36) list.scrollTop += 18;
        const target = document.elementFromPoint(e.clientX,e.clientY);
        if (!target || !list.contains(target)) return cancel();
        const block = target.closest<HTMLElement>("[data-section]");
        const to = block?.dataset.section ?? (e.clientY < r.top + 40 ? order[0]!.name : order[order.length-1]!.name);
        const header = block?.querySelector(".group-h")?.getBoundingClientRect();
        const after = header ? e.clientY > header.top + header.height / 2 : e.clientY >= r.top + 40;
        if (to === name) return cancel();
        if (pending.current?.to === to && pending.current.after === after) return;
        pending.current = { from:name, to, after };
        setDrop(pending.current);
      },
      onPointerUp() {
        const d = pending.current;
        cancel();
        if (d) save(moveGroup(order,d.from,d.to,d.after));
      },
      onLostPointerCapture: cancel, onPointerCancel: cancel,
      onKeyDown(e: React.KeyboardEvent<HTMLButtonElement>) {
        if (e.key === "Escape") { cancel(); return; }
        if (e.key !== "ArrowUp" && e.key !== "ArrowDown") return;
        e.preventDefault();
        const down = e.key === "ArrowDown";
        const neighbor = order[order.findIndex(g => g.name === name) + (down ? 1 : -1)];
        if (neighbor) save(moveGroup(order,name,neighbor.name,down));
      },
    };
  }
  return {grip, drop};
}

export function GroupHeader({layout, count, label, checked, partial, toggle, change, grip}: {
  layout: GroupLayout; count: number; label: string; checked: boolean; partial: boolean;
  toggle: () => void; change: (patch: Partial<GroupLayout>) => void;
  grip?: ReturnType<ReturnType<typeof useGroupDrag>["grip"]>;
}) {
  const {collapsed,sort,descending} = layout;
  return <div className="group-h">
    <label className="check" title={checked ? "Deselect this group" : "Select this group"}>
      <input type="checkbox" aria-label={`Select ${label}`} checked={checked}
        ref={el => { if (el) el.indeterminate = partial; }} onChange={toggle} />
      <span className="box" />
    </label>
    {grip && <button type="button" className="group-grip" title="Drag group or press ↑ / ↓ to move" aria-label={`Move ${label}`} {...grip}><GripVertical/></button>}
    <button type="button" className="group-fold" aria-expanded={!collapsed} onClick={()=>change({collapsed:!collapsed})} title={`${collapsed ? "Expand" : "Collapse"} ${label}`}>
      {collapsed ? <ChevronRight/> : <ChevronDown/>}
      <span className="ellipsis">{label}</span><span className="count">{count}</span>
    </button>
    <select aria-label={`Sort ${label} by`} className="select group-sort" value={sort} onChange={e=>{
      const field = e.target.value as GroupSort;
      change({sort:field,descending:field !== "manual" && field !== "username"});
    }}>
      {Object.entries(sortLabels).map(([value,text])=><option key={value} value={value}>{text}</option>)}
    </select>
    <button type="button" className="group-direction" disabled={sort==="manual"}
      aria-label={`Reverse sort for ${label}`} title={sort==="manual"?"Drag accounts to reorder":descending?"Descending · Click for ascending":"Ascending · Click for descending"}
      onClick={()=>change({descending:!descending})}>{descending?<ArrowDown/>:<ArrowUp/>}</button>
  </div>;
}
