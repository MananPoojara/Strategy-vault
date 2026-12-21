import { useCallback, useEffect, useMemo, useState, useRef, lazy, Suspense } from "react";
import { loadCatalogue } from "../../services/research-catalogue";
import { loadDetail, loadPack, type LoadedPack } from "../../services/graph/data";
import {
  bookIndex,
  charts,
  models,
  relations,
  type BookIndex,
  type Item,
} from "../../services/graph/bookMap";
import { countLabel, definitions, layerGuide } from "../../services/graph/bookGuide";
import { pageLink, type Detail, type UiNode } from "../../services/graph/model";
import { enterFull, exitFull, fullscreenElement, type FullMode } from "../../services/graph/stage";
import type { Body, Flight, HomeFlight } from "./BookSpace";
import css from "./BookAtlas.css?inline";
const Space = lazy(() => import("./BookSpace"));
const views = ["3D Universe", "Whole Map", "Focus"];
const maps = ["Concept Universe", "Author Universe"];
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
    { nodes } = index;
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
  // Commit a multi-level return to the URL once the camera lands.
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
  const trail = home?.target ?? q.get("trail") ?? "";
  const previousTrail = useRef(trail);
  const field = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const previous = previousTrail.current;
    previousTrail.current = trail;
    const ascending = trail ? previous.startsWith(trail + "|") : !!previous;
    if (ascending && view !== views[0] && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
      field.current?.animate(
        [{ opacity: 0.25, transform: "scale(1.06)" }, { opacity: 1, transform: "scale(1)" }],
        { duration: 420, easing: "ease-out" },
      );
    }
  }, [trail, view]);
  const path = useMemo(() => {
    const result: Item[] = [];
    for (const id of trail.split("|").filter(Boolean)) {
      const key = id === nodes[index.unassigned].id && result.length ? index.unassigned : ix.byId.get(id);
      if (
        key === undefined ||
        (key !== index.unassigned && !index.search.has(key)) ||
        (author && ["style", "concept"].includes(nodes[key].kind))
      )
        break;
      if (!result.length) {
        result.push(index.locate(key, author).at(-1)!);
        continue;
      }
      const parent = result.at(-1)!;
      // Bookmarks made before the subconcept layer went directly to an author.
      if (nodes[parent.key].kind === "style" && nodes[key].kind === "guru") {
        const credits = new Set(index.locate(key, false)[0].variants);
        const variants = parent.variants.filter((v) => credits.has(v));
        if (!variants.length) break;
        result.push({ key, variants });
        continue;
      }
      const next = index.children(parent, author).find((x) => x.key === key);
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
    [list, setList] = useState(false);
  const root = useRef<HTMLElement>(null);
  // Preserve the actual scrolled page for the reverse flight after React detaches it.
  const departing = useRef<{ panel: HTMLElement; scroll: number } | null>(null);
  const rememberPanel = useCallback((panel: HTMLElement | null) => {
    if (!panel) return;
    return () => {
      departing.current = { panel, scroll: panel.firstElementChild?.scrollTop ?? 0 };
    };
  }, []);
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
    change({ trail: encode(p), page: "" });
  }
  function finishReturn() {
    go(path);
    setHash(location.hash);
    setHome(undefined);
  }
  function returnToLevel(depth: number) {
    if (home) return;
    const target = path.slice(0, depth);
    const layers = path.length - depth;
    // Adjacent breadcrumbs use the same reverse curve as Back.
    if (
      !layers ||
      (depth > 0 && layers === 1) ||
      view !== views[0] ||
      matchMedia("(prefers-reduced-motion: reduce)").matches
    ) {
      go(target);
      return;
    }
    setList(false);
    setQuery("");
    // A deep link or a search can skip levels. Supply their actual data only
    // when the renderer does not already have a cached copy.
    const passes = path
      .slice(depth, -1)
      .map((item, i) => {
        const branch = path.slice(0, depth + i + 1);
        return {
          trail: encode(branch),
          build: () => {
            const members = index.children(item, author).slice(0, limit);
            return {
              bodies: mapBodies(members, branch.length, 0),
              edges: mapEdges(members, item),
              parentColor: colorForPath(branch),
              parentKey: item.key,
            };
          },
        };
      })
      .reverse();
    setHome({ target: encode(target), layers, passes });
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
  function mapEdges(items: Item[], current: Item | undefined) {
    const pairs: number[][] = [];
    if (model === "Cosmic Web" && view !== views[2]) {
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
    }
    return pairs;
  }
  const edges = useMemo(
    () => mapEdges(items, current),
    [index, items, author, model, nodes, ix, current, view],
  );
  const link = node && pageLink(ix, node);
  const variant = node?.kind === "strategy";
  const [detail, setDetail] = useState<Detail["rules"]>([]);
  useEffect(() => {
    let live = true;
    setDetail([]);
    if (variant)
      loadDetail(pack.base, node.id)
        .then((d) => {
          if (live) setDetail(d?.rules || []);
        })
        .catch(() => {
          if (live) setDetail([{ index: 0, kind: "unprefixed", text: "Rules unavailable" }]);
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
        <div
          className="bv-find"
          onKeyDown={(e) => {
            if (e.nativeEvent.isComposing || !search.length) return;
            const input = e.currentTarget.querySelector("input")!;
            if (e.key === "Escape") {
              e.preventDefault();
              e.stopPropagation();
              input.focus();
              setQuery("");
              return;
            }
            if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
            const results = Array.from(e.currentTarget.querySelectorAll("button"));
            const i = results.indexOf(e.target as HTMLButtonElement);
            e.preventDefault();
            if (e.key === "ArrowDown") results[Math.min(i + 1, results.length - 1)]?.focus();
            else if (i > 0) results[i - 1].focus();
            else input.focus();
          }}
        >
          <input
            type="search"
            placeholder="Search books, authors, strategies"
            aria-label="Search book maps"
            aria-keyshortcuts="ArrowDown"
            aria-controls={query ? "bv-search-results" : undefined}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && !e.nativeEvent.isComposing && search.length) jump(search[0]);
            }}
          />
          {query && (
            <div className="bv-results" id="bv-search-results">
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
        <button disabled={!path.length || !!home} onClick={() => go(path.slice(0, -1))}>
          ← Back
        </button>
        <nav>
          <button disabled={!!home} onClick={() => returnToLevel(0)}>
            All
          </button>
          <button disabled={!!home} onClick={() => setReset((r) => r + 1)}>
            Reset
          </button>
          {path.map((p, i) => (
            <button
              key={p.key}
              title={nodes[p.key].label}
              disabled={!!home}
              onClick={() => returnToLevel(i + 1)}
            >
              › {nodes[p.key].label}
            </button>
          ))}
        </nav>
        {!!children.length && (
          <button
            className="bv-explore"
            onClick={toggleDirectory}
            aria-expanded={list}
            aria-controls="bv-directory"
            title="List every entry in this layer and read its meaning"
          >
            <svg
              aria-hidden="true"
              width="16"
              height="16"
              viewBox="0 0 16 16"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.5"
              strokeLinecap="round"
            >
              <path d="M2 4h1m3 0h8M2 8h1m3 0h8M2 12h1m3 0h8" />
            </svg>
            {children.length === 1 ? "View " : "Explore all "}
            {guide.heading}
            <span aria-hidden="true">{list ? "▴" : "▾"}</span>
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
                const concept = index.children(style, false).find((x) => x.key === path.at(-2)?.key);
                const person = concept && index.children(concept, false).find((x) => x.key === current!.key);
                go(concept && person ? [style, concept, person] : [style]);
              }}
            >
              {nodes[k].label}
            </button>
          ))}
        </div>
      )}
      {variant && view === views[0] && (
        <div className="bv-guide">
          <strong style={{ color: parentColor }}>Variant</strong>
          <span>{title}</span>
        </div>
      )}
      {!!items.length && (
        <div className="bv-guide" title={guide.text}>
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
        </div>
      )}
      <div
        ref={field}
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
            aria-label="Explore this layer"
          >
            <div className="bv-directory-heading">
              <strong>{title}</strong>
              <button aria-label="Close list" onClick={() => setList(false)}>
                ×
              </button>
            </div>
            {(node || author) && <p>{guide.text}</p>}
            {!focus && <p>Star clusters open another layer. Planets open the last entry in a branch.</p>}
            {!node && !author && (
              <p>A variant is one version of a strategy. It can match more than one trading style.</p>
            )}
            {node?.kind === "style" && (
              <p>Choose a subconcept to see its authors. An author can appear under several subconcepts.</p>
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
              departing={departing}
              home={home}
              onHome={home ? finishReturn : undefined}
              trail={encode(path)}
              depth={path.length}
              parentKey={current?.key}
              parentColor={parentColor}
              top={view === views[1]}
            />
          </Suspense>
        )}
        {!items.length && (
          <article
            key={node?.id}
            className={focus ? "" : "bv-arrival"}
            style={{ "--planet-color": parentColor || "#a8dbff" } as React.CSSProperties}
            ref={focus ? undefined : rememberPanel}
          >
            <div className="bv-detail-content" tabIndex={0} role="region" aria-label={title}>
              <small>{node ? kind(node) : "Books"}</small>
              <h2>{title}</h2>
              {variant && path.length > 1 && (
                <p className="bv-source">
                  {path
                    .slice(-3, -1)
                    .map((x) => nodes[x.key].label)
                    .join(" · ")}
                </p>
              )}
              {!!detail.length && (
                <div className="bv-rules">
                  {detail.map(({ kind, text }, i) => (
                    <p key={i}>
                      <strong>{kind === "unprefixed" ? "Rule" : kind}</strong>
                      <span>{text.replace(/^[EXFA]\|/, "")}</span>
                    </p>
                  ))}
                </div>
              )}
              {!variant && <p>{guide.text}</p>}
            </div>
            {link && (
              <footer className="bv-detail-actions">
                <a href={link} onClick={openReport}>
                  Open in Strategy Vault ↗
                </a>
              </footer>
            )}
          </article>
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
