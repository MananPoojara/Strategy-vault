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
import { focusLayout, focusType } from "../../services/graph/bookFocus";
import { countLabel, definitions, layerGuide } from "../../services/graph/bookGuide";
import { pageLink, type Detail, type UiNode } from "../../services/graph/model";
import { enterFull, exitFull, fullscreenElement, type FullMode } from "../../services/graph/stage";
import type { Body, Flight, HomeFlight } from "./BookSpace";
import { filmData } from "../../services/graph/film";
import GraphFilm, { filmSource, type Screening } from "./GraphFilm";
import { GraphSound } from "./GraphSound";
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
const authorPageSize = 12;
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
  zoom,
  edges,
}: {
  bodies: Body[];
  title: string;
  select: (i: number) => void;
  chart: string;
  zoom: number;
  edges: number[][];
}) {
  const box = useRef<HTMLDivElement>(null);
  const [{ width, height }, resize] = useState({ width: 960, height: 560 });
  useEffect(() => {
    const el = box.current!;
    const observer = new ResizeObserver(() => {
      if (el.clientWidth > 24 && el.clientHeight > 24)
        resize({ width: el.clientWidth, height: el.clientHeight });
    });
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  const { points, paths, cardW, cardH, midX, midY, fit, compact } = useMemo(
    () => focusLayout(chart, bodies.length, width, height),
    [chart, bodies.length, width, height],
  );
  // Shrink around each branch endpoint without changing the hub or the diagram fit.
  const cardScale = compact ? 0.9 : 0.82;
  const type = focusType(bodies.length, cardW, cardH, compact);
  const w = width / fit,
    h = height / fit;
  useEffect(() => {
    const el = box.current!;
    el.scrollTop = (el.scrollHeight - el.clientHeight) / 2;
    el.scrollLeft = (el.scrollWidth - el.clientWidth) / 2;
  }, [chart, bodies, zoom, width, height]);
  return (
    <div className="bv-scroll" data-packed={bodies.length > 10 && compact} ref={box}>
      <svg
        width={Math.round(width * zoom)}
        height={Math.round(height * zoom)}
        viewBox={`${midX - w / 2} ${midY - h / 2} ${w} ${h}`}
      >
        {points.map(([x, y], i) => (
          <path
            key={i}
            fill="none"
            stroke={bodies[i].color}
            opacity={bodies.length > 10 ? 0.22 : 0.55}
            d={
              paths[i] ??
              (charts.indexOf(chart) >= 2
                ? `M0 0 L${x} ${y}`
                : width < height || compact
                  ? `M0 0 C0 ${y / 2} ${x} ${y / 2} ${x} ${y}`
                  : `M0 0 C${x / 2} 0 ${x / 2} ${y} ${x} ${y}`)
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
        <foreignObject key={title} x={-cardW / 2} y={-cardH / 2} width={cardW} height={cardH}>
          <strong title={title}>
            <span>{title}</span>
          </strong>
        </foreignObject>
        {points.map(([x, y], i) => (
          <foreignObject
            key={bodies[i].key}
            transform={`translate(${x} ${y}) scale(${cardScale})`}
            x={-cardW / 2}
            y={-cardH / 2}
            width={cardW}
            height={cardH}
          >
            <button
              style={{
                borderColor: bodies[i].color,
                borderRadius: chart === charts[3] ? cardH / 2 : 10,
                fontSize: type.name,
              }}
              onClick={() => select(i)}
              data-entry={i}
              title={
                compact ? bodies[i].name + " · " + countLabel(bodies[i].weight, bodies[i].unit ?? "variant") : bodies[i].name
              }
            >
              {!compact && (
                <small style={{ fontSize: type.caption }}>
                  {bodies[i].kind} · {countLabel(bodies[i].weight, bodies[i].unit ?? "variant")}
                </small>
              )}
              <span>{bodies[i].name}</span>
            </button>
          </foreignObject>
        ))}
      </svg>
    </div>
  );
}
// PROTECTED (user, 25 Dec 2026): the smooth graph → Vault page switch is intentional; tests/graph-open-vault.test.ts guards it. Keep it when merging.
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
  const link = event.currentTarget, hash = link.hash;
  if (hash === location.hash) return;
  event.preventDefault();
  const root = document.documentElement;
  root.classList.add("vt-open-vault");
  const transition = document.startViewTransition(
    () =>
      // Frames are paused while this runs, so waiting for requestAnimationFrame froze the page until Chrome's
      // 4 s timeout. Finish as soon as the graph has left the page (the new page is committed in the same render).
      new Promise<void>((resolve) => {
        const watch = new MutationObserver(() => link.isConnected || done());
        const timer = setTimeout(done, 1500);
        function done() {
          watch.disconnect();
          clearTimeout(timer);
          resolve();
        }
        watch.observe(document.body, { childList: true, subtree: true });
        location.hash = hash;
      }),
  );
  transition.finished.finally(() => root.classList.remove("vt-open-vault"));
}

function Atlas({ pack, mapped, library, catalogue }: { pack: LoadedPack; mapped: BookIndex; library: BookIndex; catalogue: number }) {
  const { ix } = pack;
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
  const [film, setFilm] = useState<Screening>();
  const [filmError, setFilmError] = useState(false);
  const playButton = useRef<HTMLButtonElement>(null);
  const [home, setHome] = useState<HomeFlight>();
  useEffect(() => {
    const sync = () => {
      setFilm(undefined);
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
  const index = author ? library : mapped;
  const { nodes } = index;
  const archive = useMemo(() => filmSource ? filmData(mapped, ix, catalogue) : undefined, [mapped, ix, catalogue]);
  const trail = home?.target ?? q.get("trail") ?? "";
  const previousTrail = useRef(trail);
  const field = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const previous = previousTrail.current;
    previousTrail.current = trail;
    const ascending = trail ? previous.startsWith(trail + "|") : !!previous;
    if (ascending && view !== views[0] && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
      field.current?.animate(
        [
          { opacity: 0.25, transform: "scale(1.06)" },
          { opacity: 1, transform: "scale(1)" },
        ],
        { duration: 420, easing: "ease-out" },
      );
    }
  }, [trail, view]);
  const path = useMemo(() => {
    const result: Item[] = [];
    for (const id of trail.split("|").filter(Boolean)) {
      const key = id === nodes[index.unassigned].id && result.length ? index.unassigned : (index.library?.byId ?? ix.byId).get(id);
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
  const returnDisabled = !path.length || !!home;
  const current = path.at(-1),
    node = current && nodes[current.key];
  useEffect(() => {
    function back(e: KeyboardEvent) {
      if (film) return;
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
  const ranking = author && !current;
  const limit = ranking ? authorPageSize : view === views[2] ? Math.max(1, children.length) : 512;
  const page = Math.min(
    Math.max(0, Number(q.get("page")) | 0),
    Math.max(0, Math.ceil(children.length / limit) - 1),
  );
  const items = useMemo(() => children.slice(page * limit, (page + 1) * limit), [children, page, limit]);
  const [query, setQuery] = useState(""),
    [paused, setPaused] = useState(() => matchMedia("(prefers-reduced-motion: reduce)").matches),
    [reset, setReset] = useState(0),
    [directory, setDirectory] = useState(false),
    [rankedList, setRankedList] = useState(() => matchMedia("(min-width: 1050px)").matches);
  const list = ranking ? rankedList && !film && !home : directory;
  const setList = ranking ? setRankedList : setDirectory;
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
  function encode(p: Item[]) { return p.map(it => nodes[it.key].id).join("|"); }
  function go(p: Item[]) {
    setQuery("");
    setDirectory(false);
    const rank = author && !p.length && path.length === 1
      ? index.children(undefined, true).findIndex(item => item.key === path[0].key)
      : -1;
    change({ trail: encode(p), page: rank >= authorPageSize ? String(Math.floor(rank / authorPageSize)) : "" });
  }
  function finishReturn() {
    go(path);
    setHash(location.hash);
    setHome(undefined);
  }
  function buildPasses(branchPath: Item[], depth: number) {
    return branchPath.slice(depth, -1).map((item, i) => {
      const branch = branchPath.slice(0, depth + i + 1);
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
    });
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
    setDirectory(false);
    setQuery("");
    // A deep link or a search can skip levels. Supply their actual data only
    // when the renderer does not already have a cached copy.
    const passes = buildPasses(path, depth).reverse();
    setHome({ target: encode(target), layers, passes });
  }
  function jump(i: number) {
    go(index.locate(i, author));
  }
  const select = (i: number) => go([...path, items[i]]);
  const title = node?.label || map;
  function mapBodies(items: Item[], depth: number, offset: number): Body[] {
    return items.map(({ key, variants }, i) => {
      const counts = new Map<string, number>();
      for (const v of variants) {
        const id = nodes[v].book!;
        counts.set(id, (counts.get(id) || 0) + 1);
      }
      return {
        name: nodes[key].label,
        key,
        weight: author && !depth ? index.authors.get(key)!.length : variants.length,
        unit: author && !depth ? "book" : "variant",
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
  const layer = useMemo(
    () =>
      layerGuide(
        node,
        author,
        children.map((p) => nodes[p.key].kind),
      ),
    [node, author, children, nodes],
  );
  const guide = ranking
    ? { ...layer, heading: countLabel(children.length - Number(index.library?.unknown !== undefined), "author") }
    : author && node?.kind === "guru"
      ? { ...layer, text: "Select a book for its catalogue details or mapped strategies." }
      : layer;
  const rankedRows = useMemo(() => ranking && list && children.map((p, i) => (
    <button className="bv-entry bv-rank" key={p.key} onClick={() => go([p])}>
      <span>{index.library?.unknown === p.key ? "–" : i + 1}</span>
      <b>{nodes[p.key].label}</b>
      <small>{countLabel(index.authors.get(p.key)!.length, "book")}</small>
    </button>
  )), [ranking, list, children, index, hash]);
  const [preview, setPreview] = useState<Body>();
  const active = preview && bodies.includes(preview) && (!list || ranking) && !home ? preview : undefined;
  function toggleDirectory() {
    setList(!list);
  }
  function describe(target: EventTarget | null) {
    const id = target instanceof Element ? target.closest("[data-entry]")?.getAttribute("data-entry") : null;
    if (!list || ranking) setPreview(id == null ? undefined : bodies[Number(id)]);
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
  const record = current && index.library?.records.get(current.key);
  const link = node && ix.byId.has(node.id) ? pageLink(ix, node) : null;
  function switchTrail(toAuthor: boolean) {
    if (!current || !node || ["style", "concept"].includes(node.kind)) return "";
    const target = toAuthor ? library : mapped;
    const source = index.library?.sources.get(current.key)?.values().next().value;
    const key = source ?? (target.library?.byId ?? ix.byId).get(node.id);
    if (key === undefined || !target.search.has(key)) return "";
    return target.locate(key, toAuthor).map(it => target.nodes[it.key].id).join("|");
  }
  const variant = node?.kind === "strategy";
  const [detail, setDetail] = useState<Detail["rules"]>();
  useEffect(() => {
    let live = true;
    setDetail(undefined);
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
  function endFilm(failed = false) {
    setFilm(undefined);
    setFilmError(failed);

    requestAnimationFrame(() => playButton.current?.focus({ preventScroll: true }));
  }
  function playFilm() {
    const audio = new Audio(filmSource);
    setFilmError(false);
    setQuery("");
    setDirectory(false);
    setPreview(undefined);
    if (archive) setFilm({ audio, archive, paused: false });
    void audio.play().catch(() => {
      if (audio.error || !audio.paused) endFilm(true);
      else setFilm(active => active?.audio === audio ? { ...active, paused: true } : active);
    });
  }
  const [zoom, setZoom] = useState(1);
  useEffect(() => setZoom(1), [chart, view, map, trail, page, reset]);
  return (
    <section className="bv" data-screening={film ? "" : undefined} data-full={full} ref={root}>
      <header>
        <Options
          label="Book maps"
          items={maps}
          value={map}
          choose={(m) =>
            change({
              map: m,
              trail: switchTrail(m === maps[1]),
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
        <button disabled={returnDisabled} onClick={() => go(path.slice(0, -1))}>
          ← Back
        </button>
        <nav>
          <button disabled={returnDisabled} onClick={() => returnToLevel(0)}>
            Return to overview
          </button>
          <button
            disabled={!!home}
            onClick={() => {
              setReset((r) => r + 1);
            }}
          >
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
          <button title="Toggle automatic rotation" onClick={() => setPaused(!paused)}>
            {paused ? "Resume" : "Pause"}
          </button>
        )}
        {!path.length && archive && view === views[0] && (
          <button className="bv-screen" ref={playButton} disabled={!!home}
            title="Inside the collection · 69 seconds · plays with sound" onClick={playFilm}>
            <span aria-hidden="true">▶</span> {filmError ? "Retry film" : "Play film"}
          </button>
        )}
        <GraphSound depth={film ? 0 : path.length} reading={variant} space={view === views[0]} suspended={!!film} />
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
                  : countLabel(active.weight, active.unit ?? "variant") + " in this branch. Select to explore.")
              : ranking
                ? index.books.size.toLocaleString() + " catalogue books · Most books first · Showing " +
                  (page * limit + 1) + "–" + (page * limit + items.length)
                : guide.text}
          </span>
          {focus && (
            <div className="bv-zoom" role="group" aria-label="Chart zoom">
              <button
                aria-label="Zoom out"
                disabled={zoom <= 0.5}
                onClick={() => setZoom(Math.max(0.5, zoom - (zoom > 2 ? 0.5 : 0.25)))}
              >
                −
              </button>
              <button
                aria-label="Zoom in"
                disabled={zoom >= 6}
                onClick={() => setZoom(Math.min(6, zoom + (zoom >= 2 ? 0.5 : 0.25)))}
              >
                +
              </button>
              <button onClick={() => setZoom(1)}>Fit</button>
            </div>
          )}
        </div>
      )}
      <div
        ref={field}
        className={ranking && list ? "bv-field bv-ranked" : "bv-field"}
        inert={!!film}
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
              <strong>{ranking ? "Authors by book count" : title}</strong>
              <button aria-label="Close list" onClick={() => setList(false)}>
                ×
              </button>
            </div>
            {node && <p>{guide.text}</p>}
            {!ranking && !focus && <p>Star clusters open another layer. Planets open the last entry in a branch.</p>}
            {!node && !author && (
              <p>A variant is one version of a strategy. It can match more than one trading style.</p>
            )}
            {node?.kind === "style" && (
              <p>Choose a subconcept to see its authors. An author can appear under several subconcepts.</p>
            )}
            {ranking ? rankedRows : children.map((p, i) => {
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
          items.length > 0 && <Diagram key={reset} {...{ bodies, select, chart, title, edges, zoom }} />
        ) : (
          <Suspense fallback="Opening…">
            <Space
              {...{ bodies, select, model, edges, reset }}
              paused={film ? film.paused : paused}
              screening={film}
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
            className={focus ? "bv-arrival bv-focus-detail" : "bv-arrival"}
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
              {!!detail?.length && (
                <div className="bv-rules">
                  {detail.map(({ kind, text }, i) => (
                    <p key={i}>
                      <strong>{kind === "unprefixed" ? "Rule" : kind}</strong>
                      <span>{text.replace(/^[EXFA]\|/, "")}</span>
                    </p>
                  ))}
                </div>
              )}
              {record ? (
                <>
                  <p>{index.bylines.get(current!.key)?.join(" · ")} {record.y}</p>
                  <p>Catalogue record {record.id} · No strategies mapped to this book.</p>
                </>
              ) : !variant && <p>{guide.text}</p>}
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
      {film && (
        <GraphFilm film={film}
          onPause={paused => setFilm(f => f && { ...f, paused })}
          onEnd={endFilm} />
      )}
    </section>
  );
}
export default function BookAtlas() {
  const [data, setData] = useState<{ pack: LoadedPack; mapped: BookIndex; library: BookIndex; catalogue: number }>();
  const [error, setError] = useState("");
  useEffect(() => {
    Promise.all([loadPack(), loadCatalogue()])
      .then(([pack, cat]) => setData({ pack, mapped: bookIndex(pack.ix, cat.books), library: bookIndex(pack.ix, { catalogue: cat.books }), catalogue: cat.books.length }))
      .catch((e) => setError(e.message));
  }, []);
  return (
    <>
      <style>{css}</style>
      {data ? <Atlas {...data} /> : <div role="status">{error || "Loading book maps…"}</div>}
    </>
  );
}
