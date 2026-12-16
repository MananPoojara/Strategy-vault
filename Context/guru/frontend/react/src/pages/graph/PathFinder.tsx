import { Fragment, useEffect, useState } from "react";
import { loadDetail, type LoadedPack } from "../../services/graph/data";
import { pageLink, type PathResult, type Receipt } from "../../services/graph/model";
import { KIND_LABEL, NodeSearch } from "./parts";
import type { GraphState } from "./GraphPage";

/* Find a path: hub-penalised shortest path (ONTOLOGY.path_finder, model.findPath). Market and Verdict hubs are never on a path.
   The panel floats over the universe, which draws the route as a glowing trail; the hop cards say why each step connects. */

export const EDGE_LABEL: Record<string, string> = {
  AUTHORED: "wrote", PUBLISHED_IN: "published in", MEMBER_OF: "variant of method", USES_PRIMITIVE: "uses indicator",
  HAS_CONCEPT: "has concept", HAS_STYLE: "style", TRADES_DIRECTION: "trades", TESTED_IN: "tested in",
};
const TEXT_EDGES = new Set(["USES_PRIMITIVE", "HAS_CONCEPT", "HAS_STYLE"]);
/** "/rules/0" -> "rule 1"; "/name" -> "name". */
export const ruleLabel = (path?: string) => {
  const m = /^\/rules\/(\d+)$/.exec(path || "");
  return m ? `rule ${+m[1] + 1}` : (path || "").replace(/^\//, "");
};
const EXAMPLES: [string, string][] = [["guru:connors", "guru:lwilliams"], ["guru:connors", "primitive:bollinger"]];

interface Props {
  pack: LoadedPack; from: string; to: string; path: PathResult | null;
  onChange: (p: Partial<GraphState>, push?: boolean) => void; onSelect: (id: string) => void; onClose: () => void;
}

export function PathPanel({pack, from, to, path, onChange, onSelect, onClose}: Props) {
  const {ix} = pack;
  const [receipts, setReceipts] = useState<Record<string, Receipt[]>>({});
  useEffect(() => {
    if (!path) return;
    let live = true;
    const want = path.nodes.slice(1).map((v, k) => ({u: path.nodes[k], v, t: path.edgeTypes[k]})).filter(h => TEXT_EDGES.has(h.t));
    Promise.all(want.map(async h => {
      const s = ix.g.nodes[h.u].kind === "strategy" ? h.u : h.v, hub = s === h.u ? h.v : h.u, sid = ix.g.nodes[s].id;
      const d = await loadDetail(pack.base, sid).catch(() => null);
      const id = `${h.t}|${sid}|${ix.g.nodes[hub].id}`;
      return [id, d?.receipts[id] || []] as const;
    })).then(r => live && setReceipts(Object.fromEntries(r)));
    return () => { live = false; };
  }, [path, ix, pack.base]);
  const end = (id: string, which: "from" | "to") => {
    const i = ix.byId.get(id), x = i !== undefined ? ix.g.nodes[i] : null;
    return x ? (
      <span className="kg-end"><em>{KIND_LABEL[x.kind]}</em> {x.label}
        <button type="button" className="kg-x" aria-label={`Clear ${which}`} onClick={() => onChange({[which]: ""})}>×</button></span>
    ) : <NodeSearch ix={ix} label={which === "from" ? "From" : "To"} placeholder={which === "from" ? "From… (guru, book, strategy, indicator)" : "To…"} onPick={id2 => onChange({[which]: id2})} />;
  };
  return (
    <section className="kg-ov kg-card kg-path" aria-label="Find a path">
      <header>
        <span className="kg-kind">Find a path</span>
        <h2>From one node to another</h2>
        <button type="button" className="kg-x" aria-label="Close path finder" onClick={onClose}>×</button>
      </header>
      <div className="kg-path-ends">
        <div><span className="kg-seg-l">From</span>{end(from, "from")}</div>
        <div><span className="kg-seg-l">To</span>{end(to, "to")}</div>
        {(from || to) && <button type="button" className="link" onClick={() => onChange({from: "", to: ""})}>Clear</button>}
      </div>
      {(!from || !to) && (
        <p className="kg-hint">Pick two nodes. Try{" "}
          {EXAMPLES.map(([x, y], i) => (
            <Fragment key={x + y}>{i > 0 && " or "}<button type="button" className="link" onClick={() => onChange({from: x, to: y})}>
              {ix.g.nodes[ix.byId.get(x) ?? 0]?.label} → {ix.g.nodes[ix.byId.get(y) ?? 0]?.label}</button></Fragment>
          ))}.</p>
      )}
      {from && to && !path && <p className="kg-hint" role="status">No path without passing through a Market or Verdict hub.</p>}
      {path && path.nodes.length > 1 && (
        <>
          <p className="kg-sub" role="status"><b>{path.nodes.length - 1}</b> hops · cost <b>{path.cost.toFixed(2)}</b> (busy hubs cost more)</p>
          <ol className="kg-hops">
            {path.nodes.map((v, k) => {
              const x = ix.g.nodes[v], link = pageLink(ix, x), r = x.rollups?.all;
              const t = path.edgeTypes[k], next = path.nodes[k + 1];
              const s = next !== undefined ? (ix.g.nodes[v].kind === "strategy" ? v : next) : -1;
              const rid = next !== undefined && TEXT_EDGES.has(t) ? `${t}|${ix.g.nodes[s].id}|${ix.g.nodes[s === v ? next : v].id}` : "";
              return (
                <li key={v}>
                  <div className="kg-hop">
                    <em>{KIND_LABEL[x.kind]}</em>
                    <button type="button" className="link" onClick={() => onSelect(x.id)}>{x.label}</button>
                    {r && <span className="kg-hop-n">{r.total_runs ? r.significant_label : "no zero-cost runs"}</span>}
                    {link && <a href={link} className="kg-hop-open">open</a>}
                  </div>
                  {next !== undefined && (
                    <div className="kg-edge">
                      <span>{EDGE_LABEL[t] || t}</span>
                      {rid && (receipts[rid] || []).slice(0, 2).map((rc, j) => (
                        <blockquote key={j} cite={rc.locator.field_path}>“{rc.verbatim_quote.replace(/^[FEAX]\|/, "")}” <small>{ruleLabel(rc.locator.field_path)}</small></blockquote>
                      ))}
                    </div>
                  )}
                </li>
              );
            })}
          </ol>
        </>
      )}
    </section>
  );
}
