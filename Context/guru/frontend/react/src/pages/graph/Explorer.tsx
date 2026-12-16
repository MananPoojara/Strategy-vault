import { useEffect, useMemo, useRef, useState } from "react";
import type { Indexed, Lens, Market } from "../../services/graph/model";
import { computeStyles, withFocus, css, ease, EDGE_LAYERS, lerpStyles, reducedMotion, type Styles, type Tokens } from "../../services/graph/visual";

/* 2D Explorer: canvas view of the same graph (precomputed p2 layout). Drag to pan, wheel or buttons to zoom, click to select.
   Edges: solid = verified explicit/derived, dashed = inferred or flagged (Layer A is all solid). */

interface Props { ix: Indexed; lens: Lens; market: Market; mask: boolean[]; tokens: Tokens; focus: number; onSelect: (id: string) => void }

const R2 = (size: number) => Math.max(1.2, Math.sqrt(size) * 1.25);

export function Explorer({ix, lens, market, mask, tokens, focus, onSelect}: Props) {
  const canvas = useRef<HTMLCanvasElement>(null), wrap = useRef<HTMLDivElement>(null);
  const [layers, setLayers] = useState<string[]>(["structure", "primitive", "concept", "style"]);
  const [allEdges, setAllEdges] = useState(false);
  const view = useRef({x: 0, y: 0, k: 0.2}), anim = useRef<{from: Styles; to: Styles; t0: number; cur: Styles} | null>(null);
  const [, redraw] = useState(0);
  const target = useMemo(() => withFocus(computeStyles(ix, lens, market, mask, tokens), focus), [ix, lens, market, mask, tokens, focus]);
  const types = useMemo(() => new Set(EDGE_LAYERS.filter(l => layers.includes(l.id)).flatMap(l => l.types).map(t => ix.g.edge_types.indexOf(t))), [layers, ix]);
  const hover = useRef(-1);

  // fit the whole graph once
  useEffect(() => {
    const el = wrap.current!;
    let minX = Infinity, maxX = -Infinity, minY = Infinity, maxY = -Infinity;
    for (const x of ix.g.nodes) { minX = Math.min(minX, x.p2[0]); maxX = Math.max(maxX, x.p2[0]); minY = Math.min(minY, x.p2[1]); maxY = Math.max(maxY, x.p2[1]); }
    const w = el.clientWidth || 800, h = el.clientHeight || 560, k = 0.92 * Math.min(w / (maxX - minX || 1), h / (maxY - minY || 1));
    view.current = {k, x: w / 2 - k * (minX + maxX) / 2, y: h / 2 - k * (minY + maxY) / 2};
  }, [ix]);

  // morph to the new styles
  useEffect(() => {
    const cur = anim.current?.cur;
    const from = cur ? {color: cur.color.slice(), size: cur.size.slice(), alpha: cur.alpha.slice()} : target;
    anim.current = {from, to: target, t0: performance.now(), cur: cur || {color: target.color.slice(), size: target.size.slice(), alpha: target.alpha.slice()}};
  }, [target]);

  // focus: centre on the node
  useEffect(() => {
    if (focus < 0) return;
    const el = wrap.current!, x = ix.g.nodes[focus], v = view.current;
    const k = Math.max(v.k, x.kind === "guru" || x.kind === "collection" ? 0.9 : 2.2);
    const b = {k, x: el.clientWidth / 2 - k * x.p2[0], y: el.clientHeight / 2 - k * x.p2[1]}, a = {...v}, t0 = performance.now();
    if (reducedMotion()) { view.current = b; return; }
    let raf = 0;
    const step = (now: number) => {
      const t = ease(Math.min(1, (now - t0) / 700));
      view.current = {k: a.k + (b.k - a.k) * t, x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t};
      if (t < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  }, [focus, ix]);

  // render loop: draws only when the view, hover, styles or animation changed; nodes are batched by (quantised) colour
  useEffect(() => {
    let raf = 0, last = "";
    const cv = canvas.current!, ctx = cv.getContext("2d")!, nodes = ix.g.nodes, n = nodes.length;
    const font = `12px ${getComputedStyle(document.body).fontFamily || "system-ui"}`;
    const px = new Float32Array(n), py = new Float32Array(n);
    const q = (v: number) => Math.round(v * 255 / 8) * 8;
    const draw = (now: number) => {
      raf = requestAnimationFrame(draw);
      const el = wrap.current!, dpr = Math.min(devicePixelRatio || 1, 2), w = el.clientWidth, h = el.clientHeight;
      const A = anim.current;
      if (!A) return;
      const k = reducedMotion() ? 1 : Math.min(1, (now - A.t0) / 420), moving = k < 1;
      const {x: vx, y: vy, k: vk} = view.current, stamp = `${vx}|${vy}|${vk}|${w}|${h}|${hover.current}|${A.t0}`;
      if (!moving && stamp === last) return;
      last = moving ? "" : stamp;
      if (cv.width !== Math.round(w * dpr) || cv.height !== Math.round(h * dpr)) { cv.width = Math.round(w * dpr); cv.height = Math.round(h * dpr); cv.style.width = w + "px"; cv.style.height = h + "px"; }
      const t0 = performance.now();
      lerpStyles(A.from, A.to, ease(k), A.cur);
      const S = A.cur;
      for (let i = 0; i < n; i++) { px[i] = vx + vk * nodes[i].p2[0]; py[i] = vy + vk * nodes[i].p2[1]; }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.fillStyle = css(tokens.bg); ctx.fillRect(0, 0, w, h);
      // edges (batched: one path per dash style)
      ctx.lineWidth = 0.8;
      const strokeEdges = (alpha: number, pick: (t: number, a: number, b: number) => boolean) => {
        for (const solid of [1, 0]) {
          ctx.strokeStyle = css(tokens.ink2, alpha); ctx.setLineDash(solid ? [] : [4, 3]); ctx.beginPath();
          for (const [t, a, b, sd] of ix.g.edges) if (sd === solid && pick(t, a, b)) { ctx.moveTo(px[a], py[a]); ctx.lineTo(px[b], py[b]); }
          ctx.stroke();
        }
      };
      if (allEdges) strokeEdges(0.08, (t, a, b) => types.has(t) && mask[a] && mask[b]);
      if (focus >= 0) strokeEdges(0.7, (t, a, b) => (a === focus || b === focus) && types.has(t));
      ctx.setLineDash([]);
      // nodes: dimmed first, highlighted on top; one fill per colour bucket
      const zr = Math.min(2.4, Math.max(0.6, vk * 2.4));
      for (const pass of [0, 1]) {
        const buckets = new Map<string, number[]>();
        for (let i = 0; i < n; i++) {
          if ((S.alpha[i] > 0.5 ? 1 : 0) !== pass || px[i] < -20 || py[i] < -20 || px[i] > w + 20 || py[i] > h + 20) continue;
          const key = `rgba(${q(S.color[i * 3])},${q(S.color[i * 3 + 1])},${q(S.color[i * 3 + 2])},${Math.round(S.alpha[i] * 20) / 20})`;
          const l = buckets.get(key);
          if (l) l.push(i); else buckets.set(key, [i]);
        }
        for (const [color, list] of buckets) {
          ctx.fillStyle = color; ctx.beginPath();
          for (const i of list) {
            const r = R2(S.size[i]) * zr;
            if (r < 1.6) ctx.rect(px[i] - r, py[i] - r, 2 * r, 2 * r);
            else { ctx.moveTo(px[i] + r, py[i]); ctx.arc(px[i], py[i], r, 0, Math.PI * 2); }
          }
          ctx.fill();
        }
      }
      // labels: cards when zoomed in enough, hubs when closer, focus and hover
      ctx.font = font; ctx.textBaseline = "middle";
      const labelAt = (i: number, strong: boolean) => {
        const t = nodes[i].label.length > 34 ? nodes[i].label.slice(0, 33) + "…" : nodes[i].label;
        ctx.fillStyle = css(strong ? tokens.ink : tokens.ink2, strong ? 1 : 0.85);
        ctx.fillText(t, px[i] + 7, py[i]);
      };
      for (let i = 0; i < n; i++) {
        const kd = nodes[i].kind;
        if (S.alpha[i] <= 0.5 || px[i] < 0 || py[i] < 0 || px[i] > w || py[i] > h) continue;
        if ((kd === "guru" || kd === "collection") && vk > 0.35) labelAt(i, false);
        else if ((kd === "primitive" || kd === "concept" || kd === "style" || kd === "market" || kd === "verdict") && vk > 1.2) labelAt(i, false);
      }
      if (hover.current >= 0) labelAt(hover.current, true);
      if (focus >= 0) {
        labelAt(focus, true);
        ctx.strokeStyle = css(tokens.blue); ctx.lineWidth = 2;
        ctx.beginPath(); ctx.arc(px[focus], py[focus], 9, 0, Math.PI * 2); ctx.stroke();
      }
      cv.dataset.drawMs = (performance.now() - t0).toFixed(1); // read by the browser check (frame cost)
    };
    raf = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(raf);
  }, [ix, tokens, focus, types, allEdges, mask]);

  // input
  useEffect(() => {
    const cv = canvas.current!;
    let down: {x: number; y: number; vx: number; vy: number} | null = null, moved = false;
    const pick = (e: PointerEvent | MouseEvent) => {
      const rect = cv.getBoundingClientRect(), mx = e.clientX - rect.left, my = e.clientY - rect.top, {x, y, k} = view.current, S = anim.current?.cur;
      let best = -1, bd = 10 * 10;
      ix.g.nodes.forEach((n, i) => {
        if (S && S.alpha[i] < 0.3) return;
        const dx = x + k * n.p2[0] - mx, dy = y + k * n.p2[1] - my, d = dx * dx + dy * dy;
        if (d < bd) { bd = d; best = i; }
      });
      return best;
    };
    const pd = (e: PointerEvent) => { down = {x: e.clientX, y: e.clientY, vx: view.current.x, vy: view.current.y}; moved = false; cv.setPointerCapture(e.pointerId); };
    const pm = (e: PointerEvent) => {
      if (down) {
        const dx = e.clientX - down.x, dy = e.clientY - down.y;
        if (Math.abs(dx) + Math.abs(dy) > 3) moved = true;
        view.current = {...view.current, x: down.vx + dx, y: down.vy + dy};
      } else { const i = pick(e); hover.current = i; cv.style.cursor = i >= 0 ? "pointer" : "grab"; }
    };
    const pu = (e: PointerEvent) => { if (down && !moved) { const i = pick(e); if (i >= 0) onSelect(ix.g.nodes[i].id); } down = null; };
    const wh = (e: WheelEvent) => {
      e.preventDefault();
      const rect = cv.getBoundingClientRect(), mx = e.clientX - rect.left, my = e.clientY - rect.top, v = view.current;
      const k = Math.min(40, Math.max(0.03, v.k * Math.exp(-e.deltaY * 0.0015)));
      view.current = {k, x: mx - (mx - v.x) * (k / v.k), y: my - (my - v.y) * (k / v.k)};
    };
    cv.addEventListener("pointerdown", pd); cv.addEventListener("pointermove", pm); cv.addEventListener("pointerup", pu); cv.addEventListener("wheel", wh, {passive: false});
    return () => { cv.removeEventListener("pointerdown", pd); cv.removeEventListener("pointermove", pm); cv.removeEventListener("pointerup", pu); cv.removeEventListener("wheel", wh); };
  }, [ix, onSelect]);

  const zoom = (f: number) => {
    const el = wrap.current!, v = view.current, k = Math.min(40, Math.max(0.03, v.k * f)), cx = el.clientWidth / 2, cy = el.clientHeight / 2;
    view.current = {k, x: cx - (cx - v.x) * (k / v.k), y: cy - (cy - v.y) * (k / v.k)}; redraw(n => n + 1);
  };
  const pan = (dx: number, dy: number) => { view.current = {...view.current, x: view.current.x + dx, y: view.current.y + dy}; };
  return (
    <div className="kg-explorer">
      <div className="kg-canvas" ref={wrap} tabIndex={0} role="application" aria-label="2D graph. Arrow keys pan, plus and minus zoom; use Find to select a node."
        onKeyDown={e => {
          const m: Record<string, () => void> = {ArrowLeft: () => pan(40, 0), ArrowRight: () => pan(-40, 0), ArrowUp: () => pan(0, 40), ArrowDown: () => pan(0, -40), "+": () => zoom(1.25), "=": () => zoom(1.25), "-": () => zoom(0.8)};
          if (m[e.key]) { e.preventDefault(); m[e.key](); }
        }}>
        <canvas ref={canvas} aria-hidden="true" />
      </div>
      <aside className="kg-layers" aria-label="Edge layers">
        <fieldset>
          <legend>Edge layers</legend>
          {EDGE_LAYERS.map(l => (
            <label key={l.id} className="kg-check">
              <input type="checkbox" checked={layers.includes(l.id)} onChange={() => setLayers(s => s.includes(l.id) ? s.filter(x => x !== l.id) : [...s, l.id])} />{l.label}
            </label>
          ))}
          <label className="kg-check"><input type="checkbox" checked={allEdges} onChange={e => setAllEdges(e.target.checked)} /> Draw for all highlighted nodes</label>
        </fieldset>
        <p className="kg-key"><i className="solid" /> verified <i className="dashed" /> inferred / flagged</p>
        <p className="kg-hint">Colour follows the lens above.</p>
        <div className="kg-zoom">
          <button type="button" className="dbtn sm" onClick={() => zoom(1.25)} aria-label="Zoom in">+</button>
          <button type="button" className="dbtn sm" onClick={() => zoom(0.8)} aria-label="Zoom out">−</button>
        </div>
      </aside>
    </div>
  );
}
