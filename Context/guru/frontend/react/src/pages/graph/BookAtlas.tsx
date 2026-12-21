import { useEffect, useMemo, useState, useRef, lazy, Suspense } from "react";
import { loadCatalogue } from "../../services/research-catalogue";
import { loadDetail, loadPack, type LoadedPack } from "../../services/graph/data";
import {
  bookIndex,
  charts,
  models,
  relations,
  compareDetails,
  type BookIndex,
  type Item,
} from "../../services/graph/bookMap";
import { countLabel, definitions, layerGuide } from "../../services/graph/bookGuide";
import { pageLink, type UiNode } from "../../services/graph/model";
import { enterFull, exitFull, fullscreenElement, type FullMode } from "../../services/graph/stage";
import type { Body, Flight, HomeFlight } from "./BookSpace";
import css from "./BookAtlas.css?inline";
const Space = lazy(() => import("./BookSpace"));
const views = ["3D Universe", "Whole Map", "Focus"];
const maps = ["Concept Universe", "Author Universe"];
const relationHelp: Record<string, string> = {
  "Shared concepts": "Lines connect entries that share a trading style or subconcept.",
  "Shared indicators": "Lines connect entries whose rules use the same indicator.",
  "Shared books & co-authors":
    "Lines connect entries linked to the same book, including authors who share a book credit.",
  "Similar rules": "Compare two variants by the percentage of distinct words their rules have in common.",
  "Backtest correlation":
    "Compare annualized growth rates across at least three matching zero-cost backtests. This does not compare daily returns.",
};
const palette = [
  "#ffd18c",
  "#83c6ff",
  "#b6a1ff",
  "#6ce4da",
  "#ff9078",
  "#e4b8ff",
  "#91abff",
  "#e7e79a",
  "#9ef1cd",
];
const layerColor = (position: number, depth: number) => palette[(position + depth * 2) % palette.length];
const kind = (n: UiNode) =>
  (
    ({
      guru: "Author",
      style: "Concept",
      concept: "Subconcept",
      method: "Strategy",
      strategy: "Variant",
      book: "Book",
    }) as Record<string, string>
  )[n.kind];

function Options({
  label,
  items,
  value,
  choose,
}: {
  label: string;
  items: string[];
  value: string;
  choose: (s: string) => void;
}) {
  return (
    <div className="bv-options" role="group" aria-label={label}>
      <select aria-label={label} value={value} onChange={(e) => choose(e.target.value)}>
        {items.map((s) => (
          <option key={s}>{s}</option>
        ))}
      </select>
      {items.map((s) => (
        <button key={s} aria-pressed={value === s} onClick={() => choose(s)}>
          {s}
        </button>
      ))}
    </div>
  );
}
function Diagram({
  bodies,
  title,
  select,
  chart,
  edges,
}: {
  bodies: Body[];
  title: string;
  select: (i: number) => void;
  chart: string;
  edges: number[][];
}) {
  const index = charts.indexOf(chart),
    n = bodies.length,
    radial = index >= 2;
  const [scale, setScale] = useState(0.9);
  const box = useRef<HTMLDivElement>(null);
  const h = radial ? Math.max(620, n * 85) : Math.max(440, Math.ceil(n / (index === 0 ? 2 : 1)) * 74 + 60);
  const w = radial ? h + 146 : 920;
  useEffect(() => {
    const el = box.current!;
    const fit = () => setScale(Math.min(1.08, el.clientWidth / w, el.clientHeight / h));
    const observer = new ResizeObserver(fit);
    observer.observe(el);
    return () => observer.disconnect();
  }, [chart, w, h]);
  const cx = radial ? w / 2 : index === 0 ? 460 : 145,
    cy = h / 2;
  const points = bodies.map((_, i) => {
    const t = (i * 2 * Math.PI) / n;
    if (radial) {
      const r = index === 2 ? 0.45 : 0.35 + 0.14 * (i % 2);
      return [cx + (h - 66) * r * Math.cos(t), cy + (h - 66) * r * Math.sin(t)];
    }
    return [index === 0 ? (i % 2 ? 750 : 170) : 685, 55 + (index === 0 ? Math.floor(i / 2) : i) * 74];
  });
  useEffect(() => {
    const el = box.current!;
    el.scrollTop = (el.scrollHeight - el.clientHeight) / 2;
    el.scrollLeft = (el.scrollWidth - el.clientWidth) / 2;
  }, [chart, bodies, scale]);
  return (
    <>
      <div className="bv-zoom">
        <button onClick={() => setScale(Math.max(0.35, scale - 0.15))}>−</button>
        <button onClick={() => setScale(Math.min(2, scale + 0.15))}>+</button>
        <button
          onClick={() => setScale(Math.min(box.current!.clientWidth / w, box.current!.clientHeight / h))}
        >
          Fit
        </button>
      </div>
      <div className="bv-scroll" ref={box}>
        <svg width={w * scale} height={h * scale} viewBox={"0 0 " + w + " " + h}>
          {points.map(([x, y], i) => (
            <path
              key={i}
              fill="none"
              stroke={bodies[i].color}
              opacity=".55"
              d={
                radial
                  ? "M" + cx + " " + cy + "L" + x + " " + y
                  : "M" +
                    cx +
                    " " +
                    cy +
                    " C" +
                    (cx + x) / 2 +
                    " " +
                    cy +
                    " " +
                    (cx + x) / 2 +
                    " " +
                    y +
                    " " +
                    x +
                    " " +
                    y
              }
            />
          ))}
          {edges.map(([a, b]) => (
            <line
              key={a + "-" + b}
              x1={points[a][0]}
              y1={points[a][1]}
              x2={points[b][0]}
              y2={points[b][1]}
              stroke="#7dccff"
              strokeDasharray="4 4"
            />
          ))}
          <foreignObject key={title} x={cx - 100} y={cy - 30} width="200" height="60">
            <strong>{title}</strong>
          </foreignObject>
          {points.map(([x, y], i) => (
            <foreignObject key={bodies[i].key} x={x - 94} y={y - 29} width="188" height="58">
              <button
                style={{ borderColor: bodies[i].color, borderRadius: index === 3 ? 30 : 10 }}
                onClick={() => select(i)}
                data-entry={i}
                title={bodies[i].name}
              >
                <small>
                  {bodies[i].kind} · {countLabel(bodies[i].weight, "variant")}
                </small>
                <span>{bodies[i].name}</span>
              </button>
            </foreignObject>
          ))}
        </svg>
      </div>
    </>
  );
}
function Compare({
  pack,
  index,
  current,
  mode,
  open,
}: {
  pack: LoadedPack;
  index: BookIndex;
  current: Item;
  mode: string;
  open: (k: number) => void;
}) {
  const { nodes } = pack.ix.g;
  const [other, setOther] = useState(-1),
    [score, setScore] = useState("");
  const rules = mode === relations[3];
  useEffect(() => {
    let active = true;
    if (other < 0) return;
    setScore("Comparing…");
    Promise.all([current.key, other].map((k) => loadDetail(pack.base, nodes[k].id)))
      .then(([a, b]) => {
        if (!active) return;
        const value = a && b ? compareDetails(a, b, rules) : null;
        setScore(
          value === null
            ? "Insufficient matching data"
            : rules
              ? Math.round(100 * value) + "% rule vocabulary overlap"
              : "Pearson r = " + value.toFixed(3),
        );
      })
      .catch(() => {
        if (active) setScore("Details unavailable");
      });
    return () => {
      active = false;
    };
  }, [other, current, pack, rules, nodes]);
  if (nodes[current.key].kind !== "strategy")
    return <p>Open a variant to compare it with another variant.</p>;
  return (
    <>
      <select aria-label="Compare variant" value={other} onChange={(e) => setOther(Number(e.target.value))}>
        <option value="-1">Choose a variant</option>
        {index.all
          .filter((i) => i !== current.key)
          .map((i) => (
            <option key={i} value={i}>
              {nodes[i].label}
            </option>
          ))}
      </select>
      {other >= 0 && (
        <>
          <p>{score}</p>
          <button onClick={() => open(other)}>Go to variant →</button>
        </>
      )}
    </>
  );
}
function openReport(event: React.MouseEvent<HTMLAnchorElement>) {
  if (
    event.metaKey ||
    event.ctrlKey ||
    event.altKey ||
    event.shiftKey ||
    !document.startViewTransition ||
    matchMedia("(prefers-reduced-motion: reduce)").matches
  )
    return;
  const hash = event.currentTarget.hash;
  if (hash === location.hash) return;
  event.preventDefault();
  document.startViewTransition(
    () =>
      new Promise<void>((resolve) => {
        window.addEventListener(
          "hashchange",
          () => requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
          { once: true },
        );
        location.hash = hash;
      }),
  );
}

function Atlas({ pack, index }: { pack: LoadedPack; index: BookIndex }) {
  const { ix } = pack,
    { nodes } = ix.g;
  const [full, setFull] = useState<FullMode>("");
  useEffect(() => {
    const sync = () => {
      if (!fullscreenElement()) setFull((mode) => (mode === "api" ? "" : mode));
    };
    document.addEventListener("fullscreenchange", sync);
    document.addEventListener("webkitfullscreenchange", sync);
    return () => {
      document.removeEventListener("fullscreenchange", sync);
      document.removeEventListener("webkitfullscreenchange", sync);
    };
  }, []);
  async function toggleFull() {
    if (full) {
      await exitFull(full);
      setFull("");
    } else if (root.current) setFull(await enterFull(root.current));
  }
  const [hash, setHash] = useState(location.hash);
  // All has its own flight. Commit the root URL once it lands.
  const [home, setHome] = useState<HomeFlight>();
  useEffect(() => {
    const sync = () => {
      setHome(undefined);
      setHash(location.hash);
    };
    window.addEventListener("hashchange", sync);
    return () => window.removeEventListener("hashchange", sync);
  }, []);
  const q = new URLSearchParams(hash.split("?")[1]);
  function change(patch: Record<string, string>) {
    const next = new URLSearchParams(q);
    for (const [k, v] of Object.entries(patch))
      if (v) next.set(k, v);
      else next.delete(k);
    location.hash = "/graph?" + next;
  }
  const option = (key: string, items: string[]) => items.find((s) => s === q.get(key)) || items[0];
  const map = option("map", maps),
    author = map === maps[1],
    view = option("view", views),
    chart = option("chart", charts),
    model = option("model", models);
  const trail = home ? "" : (q.get("trail") ?? "");
  const path = useMemo(() => {
    const result: Item[] = [];
    for (const id of trail.split("|").filter(Boolean)) {
      const key = ix.byId.get(id);
      if (
        key === undefined ||
        !index.search.has(key) ||
        (author && ["style", "concept"].includes(nodes[key].kind))
      )
        break;
      if (!result.length) {
        result.push(index.locate(key, author).at(-1)!);
        continue;
      }
      const next = index.children(result.at(-1), author).find((x) => x.key === key);
      if (!next) break;
      result.push(next);
    }
    return result;
  }, [index, ix, trail, author]);
  function colorForPath(path: Item[]) {
    const parent = path.at(-1);
    if (!parent) return "";
    const siblings = index.children(path.at(-2), author);
    const position = siblings.findIndex((item) => item.key === parent.key);
    return layerColor(Math.max(0, position), path.length - 1);
  }
  const parentColor = useMemo(() => colorForPath(path), [path, index, author]);
  const current = path.at(-1),
    node = current && nodes[current.key];
  useEffect(() => {
    function back(e: KeyboardEvent) {
      if (
        e.key.toLowerCase() === "f" &&
        !e.repeat &&
        !e.ctrlKey &&
        !e.altKey &&
        !e.metaKey &&
        !(e.target as HTMLElement)?.closest?.("input,textarea,select,[contenteditable]")
      ) {
        e.preventDefault();
        void toggleFull();
        return;
      }
      if (e.key !== "Escape" || fullscreenElement()) return;
      if (full === "css") {
        setFull("");
        return;
      }
      if (query) setQuery("");
      else if (list) setList(false);
      else if (relation) setRelation("");
      else if (path.length) go(path.slice(0, -1));
    }
    window.addEventListener("keydown", back);
    return () => window.removeEventListener("keydown", back);
  });
  const children = useMemo(() => index.children(current, author), [index, current, author]);
  const limit = view === views[2] ? 10 : 512;
  const page = Math.min(
    Math.max(0, Number(q.get("page")) | 0),
    Math.max(0, Math.ceil(children.length / limit) - 1),
  );
  const items = useMemo(() => children.slice(page * limit, (page + 1) * limit), [children, page, limit]);
  const [query, setQuery] = useState(""),
    [paused, setPaused] = useState(() => matchMedia("(prefers-reduced-motion: reduce)").matches),
    [reset, setReset] = useState(0),
    [relation, setRelation] = useState(""),
    [list, setList] = useState(false);
  const root = useRef<HTMLElement>(null);
  const flights = useRef(new Map<string, Flight>()).current;
  const search = useMemo(
    () =>
      query.trim()
        ? [...index.search]
            .filter(
              (i) =>
                (!author || !["style", "concept"].includes(nodes[i].kind)) &&
                nodes[i].label.toLowerCase().includes(query.toLowerCase().trim()),
            )
            .slice(0, 20)
        : [],
    [query, index, nodes, author],
  );
  const encode = (p: Item[]) => p.map((it) => nodes[it.key].id).join("|");
  function go(p: Item[]) {
    setQuery("");
    setList(false);
    setRelation("");
    change({ trail: encode(p), page: "" });
  }
  function returnToAll() {
    if (!path.length || view !== views[0] || matchMedia("(prefers-reduced-motion: reduce)").matches) {
      go([]);
      setHash(location.hash);
      setHome(undefined);
      return;
    }
    setList(false);
    setRelation("");
    setQuery("");
    // A deep link or a search can skip levels. Supply their actual data only
    // when the renderer does not already have a cached copy.
    const passes = path
      .slice(0, -1)
      .map((item, i) => {
        const branch = path.slice(0, i + 1);
        return {
          trail: encode(branch),
          build: () => {
            const members = index.children(item, author).slice(0, limit);
            return {
              bodies: mapBodies(members, branch.length, 0),
              edges: mapEdges(members, item, ""),
              parentColor: colorForPath(branch),
              parentKey: item.key,
            };
          },
        };
      })
      .reverse();
    setHome({ layers: path.length, passes });
  }
  function jump(i: number) {
    go(index.locate(i, author));
  }
  const select = (i: number) => go([...path, items[i]]);
  const title = node?.label || map;
  function mapBodies(items: Item[], depth: number, offset: number) {
    return items.map(({ key, variants }, i) => {
      const counts = new Map<string, number>();
      for (const v of variants) {
        const id = nodes[v].book!;
        counts.set(id, (counts.get(id) || 0) + 1);
      }
      return {
        name: nodes[key].label,
        key,
        weight: variants.length,
        color: layerColor(i + offset, depth),
        kind: kind(nodes[key]),
        terminal:
          nodes[key].kind === "strategy" ||
          (nodes[key].kind === "method" && !variants.length) ||
          (nodes[key].kind === "book" && !index.children({ key, variants }, author).length),
        counts: [...counts.values()],
      };
    });
  }
  const bodies = useMemo(
    () => mapBodies(items, path.length, page * limit),
    [items, nodes, index, author, page, limit, path.length],
  );
  const guide = useMemo(
    () =>
      layerGuide(
        node,
        author,
        children.map((p) => nodes[p.key].kind),
      ),
    [node, author, children, nodes],
  );
  const [preview, setPreview] = useState<Body>();
  const active = preview && bodies.includes(preview) && !list && !home ? preview : undefined;
  function toggleDirectory() {
    setRelation("");
    setList(!list);
  }
  function describe(target: EventTarget | null) {
    const id = target instanceof Element ? target.closest("[data-entry]")?.getAttribute("data-entry") : null;
    setPreview(id == null ? undefined : bodies[Number(id)]);
  }
  const links = useMemo(() => {
    if (author || node?.kind !== "guru") return [];
    return index
      .shared(index.locate(current!.key, true)[0], relations[0])
      .filter((k) => nodes[k].kind === "style");
  }, [author, node, current, index, nodes]);
  function mapEdges(items: Item[], current: Item | undefined, relation: string) {
    const pairs: number[][] = [];
    if (!relation && model === "Cosmic Web" && view !== views[2]) {
      // Only draw filaments between groups with common authors or tags.
      const tags = items.map(
        (item) =>
          new Set<string | number>(
            !current && !author
              ? item.variants.map((v) => nodes[ix.byId.get(nodes[v].book!)!].galaxy || "")
              : index.shared(item, relations[1]),
          ),
      );
      tags.forEach((a, i) => {
        let n = 0;
        for (let j = 0; j < i && n < 3; j++)
          if ([...a].some((k) => k !== "" && tags[j].has(k))) {
            pairs.push([i, j]);
            n++;
          }
      });
      return pairs;
    }
    if (!relations.slice(0, 3).includes(relation)) return pairs;
    const sets = items.map((x) => new Set(index.shared(x, relation)));
    sets.forEach((a, i) => {
      for (let j = 0; j < i; j++) if ([...a].some((k) => sets[j].has(k))) pairs.push([i, j]);
    });
    return pairs;
  }
  const edges = useMemo(
    () => mapEdges(items, current, relation),
    [index, items, relation, author, model, nodes, ix, current, view],
  );
  const link = node && pageLink(ix, node);
  const variant = node?.kind === "strategy";
  const [detail, setDetail] = useState<string[]>([]);
  useEffect(() => {
    let live = true;
    setDetail([]);
    if (variant)
      loadDetail(pack.base, node.id)
        .then((d) => {
          if (live) setDetail(d?.rules.map((r) => r.text) || []);
        })
        .catch(() => {
          if (live) setDetail(["Rules unavailable"]);
        });
    return () => {
      live = false;
    };
  }, [variant, node, pack]);
  const focus = view === views[2];
  return (
    <section className="bv" data-full={full} ref={root}>
      <header>
        <Options
          label="Book maps"
          items={maps}
          value={map}
          choose={(m) =>
            change({
              map: m,
              trail:
                current && !["style", "concept"].includes(node!.kind)
                  ? encode(index.locate(current.key, m === maps[1]))
                  : "",
              page: "",
            })
          }
        />
        <Options
          label="Perspective"
          items={views}
          value={view}
          choose={(s) => change({ view: s, page: "" })}
        />
        <div className="bv-variants">
          <Options
            label="Variations"
            items={focus ? charts : models}
            value={focus ? chart : model}
            choose={(v) => change(focus ? { chart: v } : { model: v })}
          />
          <a href="#/graph?tab=cosmos">Classic Graph ↗</a>
        </div>
        <div className="bv-find">
          <input
            type="search"
            placeholder="Search books, authors, strategies"
            aria-label="Search book maps"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && search.length) jump(search[0]);
            }}
          />
          {query && (
            <div className="bv-results">
              {search.map((i) => (
                <button key={i} onClick={() => jump(i)}>
                  <small>{kind(nodes[i])}</small> {nodes[i].label}
                </button>
              ))}
              {!search.length && "No matches"}
            </div>
          )}
        </div>
      </header>
      <div className="bv-bar">
        <button disabled={!path.length} onClick={() => go(path.slice(0, -1))}>
          ← Back
        </button>
        <nav>
          <button disabled={!!home} onClick={returnToAll}>
            All
          </button>
          <button disabled={!!home} onClick={() => setReset((r) => r + 1)}>
            Reset
          </button>
          {path.map((p, i) => (
            <button key={p.key} title={nodes[p.key].label} onClick={() => go(path.slice(0, i + 1))}>
              › {nodes[p.key].label}
            </button>
          ))}
        </nav>
        {!!children.length && (
          <button
            onClick={toggleDirectory}
            aria-expanded={list}
            aria-controls="bv-directory"
            title="List every entry in this layer and read its meaning"
          >
            Browse {children.length}
          </button>
        )}
        {children.length > limit && (
          <>
            <button
              aria-label="Previous group"
              disabled={!page}
              onClick={() => change({ page: String(page - 1) })}
            >
              ‹
            </button>
            {page + 1}/{Math.ceil(children.length / limit)}
            <button
              aria-label="Next group"
              disabled={(page + 1) * limit >= children.length}
              onClick={() => change({ page: String(page + 1) })}
            >
              ›
            </button>
          </>
        )}
        <select
          value={relation}
          title="Connect visible entries or compare two strategy variants"
          aria-label="Relationships"
          onChange={(e) => {
            setList(false);
            setRelation(e.target.value);
          }}
        >
          <option value="">Relationships</option>
          {relations.map((r) => (
            <option key={r}>{r}</option>
          ))}
        </select>
        {link && items.length > 0 && (
          <a href={link} onClick={openReport}>
            Open in Vault ↗
          </a>
        )}
        {view === views[0] && (
          <button onClick={() => setPaused(!paused)}>{paused ? "Resume" : "Pause"}</button>
        )}
        <button
          className="bv-fullscreen"
          title="Toggle fullscreen (F)"
          aria-keyshortcuts="F"
          aria-pressed={!!full}
          onClick={toggleFull}
        >
          <span aria-hidden="true">{full ? "↙" : "⛶"}</span> {full ? "Exit fullscreen" : "Fullscreen"}
        </button>
      </div>
      {links.length > 0 && (
        <div className="bv-cross">
          <small>Linked concepts</small>
          {links.map((k) => (
            <button
              key={k}
              onClick={() => {
                const style = index.locate(k, false)[0];
                const person = index.children(style, false).find((x) => x.key === current!.key);
                if (person) go([style, person]);
              }}
            >
              {nodes[k].label}
            </button>
          ))}
        </div>
      )}
      {!!items.length && (
        <button className="bv-guide" aria-expanded={list} onClick={toggleDirectory} title={guide.text}>
          <strong style={{ color: active?.color || parentColor || "#a8d6ff" }}>
            {active ? active.kind + " · " + active.name : guide.heading}
          </strong>
          <span>
            {active
              ? definitions[nodes[active.key].id] ||
                (active.terminal
                  ? "Open this entry to see its details."
                  : countLabel(active.weight, "variant") + " in this branch. Select to explore.")
              : guide.text}
          </span>
          <small>{list ? "Close" : "Guide"}</small>
        </button>
      )}
      <div
        className="bv-field"
        onMouseOver={(e) => describe(e.target)}
        onMouseLeave={() => setPreview(undefined)}
        onFocus={(e) => describe(e.target)}
        onBlur={() => setPreview(undefined)}
      >
        {list && (
          <div
            className="bv-results bv-directory"
            id="bv-directory"
            role="region"
            aria-label="Browse this layer"
          >
            <div className="bv-directory-heading">
              <strong>{title}</strong>
              <button aria-label="Close Browse" onClick={() => setList(false)}>
                ×
              </button>
            </div>
            {(node || author) && <p>{guide.text}</p>}
            {!focus && <p>Star clusters open another layer. Planets open the last entry in a branch.</p>}
            {!node && !author && (
              <p>A variant is one version of a strategy. It can match more than one trading style.</p>
            )}
            {node?.kind === "style" && (
              <p>Choose a subconcept to narrow the selection, or an author to go straight to their books.</p>
            )}
            {children.map((p, i) => {
              const entry = nodes[p.key];
              return (
                <button className="bv-entry" key={p.key} onClick={() => go([...path, p])}>
                  <small style={{ color: layerColor(i, path.length) }}>
                    {kind(entry)}
                    {entry.kind !== "strategy" && " · " + countLabel(p.variants.length, "variant")}
                  </small>
                  <b>{entry.label}</b>
                  {definitions[entry.id] && <span>{definitions[entry.id]}</span>}
                </button>
              );
            })}
          </div>
        )}
        {focus ? (
          items.length > 0 && <Diagram key={reset} {...{ bodies, select, chart, title, edges }} />
        ) : (
          <Suspense fallback="Opening…">
            <Space
              {...{ bodies, select, model, edges, reset, paused }}
              flights={flights}
              home={home}
              onHome={home ? returnToAll : undefined}
              trail={encode(path)}
              depth={path.length}
              parentKey={current?.key}
              parentColor={parentColor}
              top={view === views[1]}
            />
          </Suspense>
        )}
        {!items.length && (
          <article key={node?.id} className={focus ? "" : "bv-arrival"}>
            <small>{node ? kind(node) : "Books"}</small>
            <h2>{title}</h2>
            {variant && (
              <p>
                This variant is one specific version of the strategy.
                {link && " Open it in Strategy Vault for the full report."}
              </p>
            )}
            {detail.map((line, i) => (
              <p key={i}>{line}</p>
            ))}
            {!variant && <p>{guide.text}</p>}
            {link && (
              <a href={link} onClick={openReport}>
                Open in Strategy Vault ↗
              </a>
            )}
          </article>
        )}
        {relation && (
          <aside>
            <button aria-label="Close relationships" onClick={() => setRelation("")}>
              ×
            </button>
            <b>{relation}</b>
            <p>{relationHelp[relation]}</p>
            {relations.indexOf(relation) < 3 ? (
              <>
                <p>{countLabel(edges.length, "linked pair")} in this view</p>
                {current &&
                  index.shared(current, relation).map((k) => (
                    <div key={k}>
                      {nodes[k].label}
                      {index.bylines.has(k) && <small> · {index.bylines.get(k)!.join(", ")}</small>}
                    </div>
                  ))}
              </>
            ) : current ? (
              <Compare
                key={current.key + relation}
                {...{ current, index, pack, mode: relation, open: jump }}
              />
            ) : (
              <p>Select a strategy variant to compare.</p>
            )}
          </aside>
        )}
      </div>
    </section>
  );
}
export default function BookAtlas() {
  const [data, setData] = useState<{ pack: LoadedPack; index: BookIndex }>();
  const [error, setError] = useState("");
  useEffect(() => {
    Promise.all([loadPack(), loadCatalogue()])
      .then(([pack, cat]) => setData({ pack, index: bookIndex(pack.ix, cat.books) }))
      .catch((e) => setError(e.message));
  }, []);
  return (
    <>
      <style>{css}</style>
      {data ? <Atlas {...data} /> : <div role="status">{error || "Loading book maps…"}</div>}
    </>
  );
}
