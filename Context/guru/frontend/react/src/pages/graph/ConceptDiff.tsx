import { useEffect, useMemo, useState } from "react";
import { loadDetail, type LoadedPack } from "../../services/graph/data";
import { conceptRows, num, pageLink, type Market, type Receipt } from "../../services/graph/model";
import { KIND_LABEL } from "./parts";

/* Concept Diff: how each guru's strategies use one indicator, concept or style, with rule receipts and India vs US counts.
   Pre/post-publication performance is not computed yet and is shown as such. */

const EDGE_OF: Record<string, string> = {primitive: "USES_PRIMITIVE", concept: "HAS_CONCEPT", style: "HAS_STYLE"};

export function ConceptDiff({pack, focus, market, onSelect}: {pack: LoadedPack; focus: number; market: Market; onSelect: (id: string) => void}) {
  const {ix} = pack;
  const hubs = useMemo(() => ix.g.nodes.map((x, i) => ({x, i})).filter(({x}) => x.kind in EDGE_OF)
    .map(h => ({...h, n: ix.adj[h.i].filter(j => ix.g.nodes[j].kind === "strategy").length})).filter(h => h.n > 0)
    .sort((a, b) => a.x.kind.localeCompare(b.x.kind) || b.n - a.n), [ix]);
  const fromFocus = focus >= 0 && ix.g.nodes[focus].kind in EDGE_OF ? focus : -1;
  const [hub, setHub] = useState(fromFocus >= 0 ? fromFocus : hubs.find(h => h.x.id === "primitive:rsi")?.i ?? hubs[0]?.i ?? -1);
  useEffect(() => { if (fromFocus >= 0) setHub(fromFocus); }, [fromFocus]);
  const rows = useMemo(() => (hub >= 0 ? conceptRows(ix, hub) : []), [ix, hub]);
  const [open, setOpen] = useState<number | null>(null), [all, setAll] = useState(false);
  const shown = all ? rows : rows.slice(0, 20);
  const h = hub >= 0 ? ix.g.nodes[hub] : null;
  const total = rows.reduce((a, r) => a + r.strategies.length, 0);
  const sum = (m: "india" | "us") => rows.reduce((a, r) => ({s: a.s + r[m].significant, t: a.t + r[m].total}), {s: 0, t: 0});
  const ind = sum("india"), us = sum("us");
  return (
    <section className="kg-diff">
      <div className="kg-diff-pick">
        <label className="kg-field">Indicator, concept or style
          <select value={hub} onChange={e => { setHub(+e.target.value); setOpen(null); }}>
            {(["primitive", "concept", "style"] as const).map(k => (
              <optgroup key={k} label={KIND_LABEL[k] + "s"}>
                {hubs.filter(x => x.x.kind === k).map(x => <option key={x.i} value={x.i}>{x.x.label} ({x.n})</option>)}
              </optgroup>
            ))}
          </select>
        </label>
        {h && <button type="button" className="link" onClick={() => onSelect(h.id)}>Show in graph</button>}
      </div>
      {h && (
        <dl className="kg-stats kg-diff-sum">
          <div><dt>Strategies</dt><dd>{total.toLocaleString("en-IN")}</dd></div>
          <div><dt>Gurus &amp; collections</dt><dd>{rows.length}</dd></div>
          <div><dt>India runs</dt><dd>{ind.s}/{ind.t} significant</dd></div>
          <div><dt>US runs</dt><dd>{us.s}/{us.t} significant</dd></div>
          <div><dt>Pre vs post publication</dt><dd className="kg-nc">not computed yet</dd></div>
        </dl>
      )}
      <p className="kg-hint">Contradiction links need the receipt-checked AI layer, which has not been run; none are shown.</p>
      <div className="kg-tablewrap">
        <table className="tbl kg-diff-t">
          <thead><tr>
            <th>Guru / collection</th><th className="n">Strategies</th><th className="n">India</th><th className="n">US</th>
            <th className="n" title="Median across this guru's strategies of each strategy's median Sharpe">Sharpe IN / US</th><th />
          </tr></thead>
          <tbody>
            {shown.map(r => {
              const g = ix.g.nodes[r.galaxy], isOpen = open === r.galaxy;
              return [
                <tr key={r.galaxy} className={market !== "all" ? `mk-${market}` : ""}>
                  <td><button type="button" className="link" onClick={() => onSelect(g.id)}>{g.label}</button>{g.kind === "collection" && <em> collection</em>}</td>
                  <td className="n">{r.strategies.length}</td>
                  <td className="n">{r.india.total ? `${r.india.significant}/${r.india.total}` : "–"}</td>
                  <td className="n">{r.us.total ? `${r.us.significant}/${r.us.total}` : "–"}</td>
                  <td className="n">{num(r.medianSharpe.india)} / {num(r.medianSharpe.us)}</td>
                  <td><button type="button" className="link" aria-expanded={isOpen} onClick={() => setOpen(isOpen ? null : r.galaxy)}>{isOpen ? "Hide" : "Rules"}</button></td>
                </tr>,
                isOpen && <tr key={r.galaxy + "-d"} className="kg-diff-d"><td colSpan={6}><Receipts pack={pack} hub={hub} strategies={r.strategies} onSelect={onSelect} /></td></tr>,
              ];
            })}
          </tbody>
        </table>
      </div>
      {rows.length > 20 && <button type="button" className="link" onClick={() => setAll(a => !a)}>{all ? "Show fewer" : `Show all ${rows.length}`}</button>}
      <p className="kg-hint">India and US columns: significant runs / zero-cost runs, summed over the strategies. Sharpe: median of the strategies&apos; median Sharpe.</p>
    </section>
  );
}

function Receipts({pack, hub, strategies, onSelect}: {pack: LoadedPack; hub: number; strategies: number[]; onSelect: (id: string) => void}) {
  const {ix} = pack, hubNode = ix.g.nodes[hub], type = EDGE_OF[hubNode.kind];
  const [rec, setRec] = useState<Record<string, Receipt[]> | null>(null);
  const list = strategies.slice(0, 30);
  useEffect(() => {
    let live = true;
    Promise.all(list.map(async s => {
      const sid = ix.g.nodes[s].id, d = await loadDetail(pack.base, sid).catch(() => null);
      return [sid, d?.receipts[`${type}|${sid}|${hubNode.id}`] || []] as const;
    })).then(r => live && setRec(Object.fromEntries(r)));
    return () => { live = false; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [hub, strategies.join(",")]);
  if (!rec) return <p className="kg-hint">Loading rule receipts…</p>;
  return (
    <ul className="kg-receipts">
      {list.map(s => {
        const x = ix.g.nodes[s], link = pageLink(ix, x);
        return (
          <li key={s}>
            <button type="button" className="link" onClick={() => onSelect(x.id)}>{x.label}</button>{link && <> · <a href={link}>open</a></>}
            {(rec[x.id] || []).slice(0, 2).map((r, j) => <blockquote key={j}>“{r.verbatim_quote.replace(/^[FEAX]\|/, "")}”</blockquote>)}
          </li>
        );
      })}
      {strategies.length > list.length && <li className="kg-hint">and {strategies.length - list.length} more</li>}
    </ul>
  );
}
