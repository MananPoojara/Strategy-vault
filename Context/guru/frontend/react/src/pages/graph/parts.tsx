import { useMemo, useRef, useState } from "react";
import { num, pct, type Indexed, type Kind, type Market, type MarketRollup, type UiNode } from "../../services/graph/model";

export const KIND_LABEL: Record<Kind, string> = {
  guru: "Guru", collection: "Collection", book: "Book", method: "Method", strategy: "Strategy", primitive: "Indicator", concept: "Concept",
  style: "Style", holding_bucket: "Holding period", direction: "Direction", verdict: "Verdict", market: "Market",
};
export function Segmented<T extends string>({label, value, options, onChange}: {label: string; value: T; options: {id: T; label: string}[]; onChange: (v: T) => void}) {
  return (
    <div className="kg-seg" role="group" aria-label={label}>
      <span className="kg-seg-l">{label}</span>
      <div className="join sm">
        {options.map(o => (
          <button key={o.id} type="button" className={`join-item ${value === o.id ? "active" : ""}`} aria-pressed={value === o.id} onClick={() => onChange(o.id)}>{o.label}</button>
        ))}
      </div>
    </div>
  );
}

export function NodeSearch({ix, placeholder, onPick, label = "Find"}: {ix: Indexed; placeholder: string; onPick: (id: string) => void; label?: string}) {
  const [q, setQ] = useState(""), [open, setOpen] = useState(false), [active, setActive] = useState(0);
  const id = useRef(`kgs-${Math.random().toString(36).slice(2, 8)}`).current;
  const hits = useMemo(() => {
    const s = q.trim().toLowerCase();
    if (s.length < 2) return [];
    const out: UiNode[] = [];
    const rank = (x: UiNode) => (x.kind === "guru" || x.kind === "collection" ? 0 : x.kind === "book" ? 1 : x.kind === "strategy" ? 2 : 3);
    for (const x of ix.g.nodes) if (x.kind !== "method" && (x.label.toLowerCase().includes(s) || x.id.toLowerCase() === s)) out.push(x);
    return out.sort((a, b) => rank(a) - rank(b) || a.label.length - b.label.length || a.id.localeCompare(b.id)).slice(0, 8);
  }, [ix, q]);
  const pick = (x: UiNode) => { onPick(x.id); setQ(""); setOpen(false); };
  return (
    <div className="kg-search">
      <label className="sr-only" htmlFor={id}>{label}</label>
      <input id={id} type="search" value={q} placeholder={placeholder} role="combobox" aria-expanded={open && hits.length > 0} aria-controls={`${id}-l`}
        aria-activedescendant={open && hits[active] ? `${id}-${active}` : undefined} autoComplete="off"
        onChange={e => { setQ(e.target.value); setOpen(true); setActive(0); }} onBlur={() => setTimeout(() => setOpen(false), 150)}
        onKeyDown={e => {
          if (e.key === "ArrowDown") { e.preventDefault(); setActive(a => Math.min(a + 1, hits.length - 1)); }
          else if (e.key === "ArrowUp") { e.preventDefault(); setActive(a => Math.max(a - 1, 0)); }
          else if (e.key === "Enter" && hits[active]) { e.preventDefault(); pick(hits[active]); }
          else if (e.key === "Escape") setOpen(false);
        }} />
      {open && hits.length > 0 && (
        <ul className="kg-search-list" role="listbox" id={`${id}-l`}>
          {hits.map((x, i) => (
            <li key={x.id} id={`${id}-${i}`} role="option" aria-selected={i === active} className={i === active ? "on" : ""}
              onMouseDown={e => { e.preventDefault(); pick(x); }}>
              <span>{x.label}</span><em>{KIND_LABEL[x.kind]}</em>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

export function MarketStats({r, market}: {r: MarketRollup; market: Market}) {
  return (
    <div className="kg-stats">
      <dl>
        <div><dt>Median CAGR</dt><dd className={cls(r.median_cagr)}>{pct(r.median_cagr)}</dd></div>
        <div><dt>Median Sharpe</dt><dd>{num(r.median_sharpe)}</dd></div>
        <div><dt>Median Max DD</dt><dd className="neg">{pct(r.median_max_dd)}</dd></div>
        <div><dt>Median win rate</dt><dd>{pct(r.median_win_rate, 0)}</dd></div>
        <div><dt>Runs</dt><dd>{r.significant_label}</dd></div>
      </dl>
      {r.total_runs === 0 && <p className="kg-hint">No zero-cost runs {market === "all" ? "" : `in ${market === "india" ? "India" : "the US"}`}.</p>}
    </div>
  );
}
const cls = (v: number | null) => (v === null ? "" : v >= 0 ? "pos" : "neg");

