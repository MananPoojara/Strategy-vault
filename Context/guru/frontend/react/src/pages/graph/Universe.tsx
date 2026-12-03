import { useEffect, useMemo, useRef, useState, type CSSProperties, type ReactNode } from "react";
import type { Indexed, Lens, Market } from "../../services/graph/model";
import { css, ease, reducedMotion, type Styles, type Tokens } from "../../services/graph/visual";
import {
  aggregateLinks, arc, displayPositions, focusDistance, frameNodes, keyLine, litAlpha, modeCamera, modeLayout, modeStyles, modeTopLabels,
  morphFrame, MORPH_MS, neighbourhood, OVERVIEW_DISTANCE, spaceColors, startMorph, trailPoints, universeStyles, VIS_HIDDEN, VIS_SATELLITE,
  type Morph, type Neighbourhood, type UniverseMode,
} from "../../services/graph/universe";
import { KIND_LABEL } from "./parts";
import { loadThree, type Three } from "./three";

/* The universe: guru and collection galaxies on an outer shell around a core of shared hubs. Nodes are additive glow sprites
   (one Points draw call). Edges are never all drawn: only the hovered/focused neighbourhood, the path trail and faint
   galaxy → hub threads. Labels are a small pool of DOM elements, re-projected each frame.
   Modes (All | Books | Authors | Categories) re-lay one kind out as its own galaxy (services/graph/universe.ts modeLayout);
   a mode switch morphs the positions on the CPU (one buffer upload per frame, only while morphing) and lets new stars
   bloom out of the centre through the per-node grow attribute. */

const VERT = `attribute float asize; attribute vec3 acolor; attribute float aalpha; attribute float agrow;
uniform float scale; uniform float time; uniform float drift; uniform float dist;
varying vec3 vColor; varying float vAlpha;
float h(vec3 p){ return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453); }
void main(){
  float r = h(position);
  vec3 p = position + drift * vec3(sin(time * 0.21 + r * 6.283), cos(time * 0.17 + r * 4.1), sin(time * 0.13 + r * 2.7));
  vec4 mv = modelViewMatrix * vec4(p, 1.0);
  float z = max(-mv.z, 1.0);
  float fade = clamp(1.3 - (z - dist) / (dist * 1.3), 0.28, 1.0);
  float tw = asize < 9.0 ? 0.8 + 0.2 * sin(time * 1.1 + r * 40.0) : 1.0;
  vColor = acolor; vAlpha = aalpha * fade * tw * agrow;
  gl_PointSize = clamp(asize * (0.25 + 0.75 * agrow) * scale / z, 1.5, 120.0);
  gl_Position = projectionMatrix * mv;
}`;
const FRAG = `uniform float white; varying vec3 vColor; varying float vAlpha;
void main(){
  float d = length(gl_PointCoord - 0.5) * 2.0;
  if (d > 1.0) discard;
  float core = exp(-d * d * 20.0), halo = exp(-d * d * 4.2) * 0.45;
  float a = (core + halo) * vAlpha * (1.0 - smoothstep(0.8, 1.0, d));
  gl_FragColor = vec4(mix(vColor, vec3(1.0), core * white), a);
}`;
/* Path trail: particles along the route, with light pulses flowing from start to end. */
const TRAIL_VERT = `attribute float at; uniform float time; uniform float scale; varying float vA;
void main(){
  vec4 mv = modelViewMatrix * vec4(position, 1.0); float z = max(-mv.z, 1.0);
  float w = pow(fract(at * 3.0 - time * 0.32), 6.0);
  vA = 0.55 + 0.45 * w;
  gl_PointSize = clamp(10.0 * scale / z * (0.8 + 1.0 * w), 4.0, 34.0);
  gl_Position = projectionMatrix * mv;
}`;
const TRAIL_FRAG = `uniform vec3 color; varying float vA;
void main(){ float d = length(gl_PointCoord - 0.5) * 2.0; if (d > 1.0) discard; float a = exp(-d * d * 5.0) * vA; gl_FragColor = vec4(mix(color, vec3(1.0), 0.35 * a), a); }`;

interface Props {
  ix: Indexed; lens: Lens; market: Market; mask: boolean[]; tokens: Tokens; focus: number; path: number[] | null; mode: UniverseMode;
  imp: number[]; onSelect: (id: string) => void; children?: ReactNode;
}
type Cam = {theta: number; phi: number; r: number; tx: number; ty: number; tz: number};
const HOME: Cam = {theta: 0.6, phi: 1.2, r: OVERVIEW_DISTANCE, tx: 0, ty: 0, tz: 0};
const rgb01 = (c: number[]) => c.map(v => v / 255);

export default function Universe({ix, lens, market, mask, tokens, focus, path, mode, imp, onSelect, children}: Props) {
  const stage = useRef<HTMLDivElement>(null), host = useRef<HTMLDivElement>(null), labels = useRef<HTMLDivElement>(null), tip = useRef<HTMLDivElement>(null);
  const [error, setError] = useState(""), [ready, setReady] = useState(false), [paused, setPaused] = useState(false);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const world = useRef<any>(null);
  const onSelectRef = useRef(onSelect);
  onSelectRef.current = onSelect;
  const allPos = useMemo(() => displayPositions(ix), [ix]);
  const layout = useMemo(() => modeLayout(ix, mode), [ix, mode]);
  const lensed = useMemo(() => universeStyles(ix, lens, market, mask, tokens, imp), [ix, lens, market, mask, tokens, imp]);
  const base = useMemo(() => modeStyles(lensed, layout.vis, layout.mode), [lensed, layout]);
  const tops = useMemo(() => modeTopLabels(ix, mode, imp), [ix, mode, imp]);
  const space = useMemo(() => spaceColors(tokens), [tokens]);
  const vis = layout.vis;
  const ctx = useRef({ix, imp, market, base, focus, path, tops, vis, layout});
  ctx.current = {ix, imp, market, base, focus, path, tops, vis, layout};

  // ---- scene setup (once per graph)
  useEffect(() => {
    let alive = true, raf = 0;
    const el = host.current!;
    loadThree().then((THREE: Three) => {
      if (!alive) return;
      const n = ix.g.nodes.length, w = el.clientWidth || 800, h = el.clientHeight || 560;
      let renderer: Three;
      try { renderer = new THREE.WebGLRenderer({antialias: false, alpha: true, premultipliedAlpha: true, powerPreference: "high-performance"}); }
      catch { setError("WebGL is not available in this browser."); return; }
      renderer.setPixelRatio(Math.min(devicePixelRatio || 1, 1.75)); renderer.setSize(w, h);
      el.appendChild(renderer.domElement);
      const cv = renderer.domElement as HTMLCanvasElement;
      cv.setAttribute("aria-hidden", "true");
      const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(55, w / h, 1, 30000);
      /* Additive light that leaves the canvas alpha at 0: the night sky is a CSS gradient behind the canvas, so the GPU never
         fills a full-screen background (this matters under software rendering). */
      const add = {blending: THREE.CustomBlending, blendEquation: THREE.AddEquation, blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneFactor,
        blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor};
      // nodes
      const geo = new THREE.BufferGeometry();
      // live positions start at the centre: the first mode effect blooms the universe out of it
      const live = new Float32Array(n * 3), grow = new Float32Array(n);
      geo.setAttribute("position", new THREE.BufferAttribute(live, 3));
      geo.setAttribute("agrow", new THREE.BufferAttribute(grow, 1));
      const cur: Styles = {color: new Float32Array(n * 3), size: new Float32Array(n), alpha: new Float32Array(n)};
      geo.setAttribute("acolor", new THREE.BufferAttribute(cur.color, 3));
      geo.setAttribute("asize", new THREE.BufferAttribute(cur.size, 1));
      geo.setAttribute("aalpha", new THREE.BufferAttribute(cur.alpha, 1));
      const mat = new THREE.ShaderMaterial({vertexShader: VERT, fragmentShader: FRAG, transparent: true, depthWrite: false, depthTest: false, ...add,
        uniforms: {scale: {value: h * 0.96}, time: {value: 0}, drift: {value: 2.5}, dist: {value: HOME.r}, white: {value: 0.45}}});
      const points = new THREE.Points(geo, mat);
      points.frustumCulled = false;
      // edges: aggregate threads (always, faint), neighbourhood (hover/focus), path line
      const lineMat = () => new THREE.LineBasicMaterial({vertexColors: true, transparent: true, ...add, depthWrite: false, depthTest: false});
      const threads = new THREE.LineSegments(new THREE.BufferGeometry(), lineMat());
      const near = new THREE.LineSegments(new THREE.BufferGeometry(), lineMat());
      const pathLine = new THREE.Line(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({transparent: true, ...add, depthWrite: false, depthTest: false, opacity: 0.85}));
      const trailMat = new THREE.ShaderMaterial({vertexShader: TRAIL_VERT, fragmentShader: TRAIL_FRAG, transparent: true, depthWrite: false, depthTest: false, ...add,
        uniforms: {time: {value: 0}, scale: {value: h * 0.96}, color: {value: new THREE.Color(1, 1, 1)}}});
      const trail = new THREE.Points(new THREE.BufferGeometry(), trailMat);
      for (const o of [threads, near, pathLine, trail]) o.frustumCulled = false;
      // a deterministic star field far behind everything
      const stars = new Float32Array(1400 * 3);
      let seed = 7;
      const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
      for (let i = 0; i < 1400; i++) {
        const r = 5000 + rnd() * 5000, th = rnd() * Math.PI * 2, ph = Math.acos(2 * rnd() - 1);
        stars[i * 3] = r * Math.sin(ph) * Math.cos(th); stars[i * 3 + 1] = r * Math.cos(ph); stars[i * 3 + 2] = r * Math.sin(ph) * Math.sin(th);
      }
      const sg = new THREE.BufferGeometry(); sg.setAttribute("position", new THREE.BufferAttribute(stars, 3));
      const starField = new THREE.Points(sg, new THREE.PointsMaterial({size: 1.3, sizeAttenuation: false, transparent: true, opacity: 0.55, depthWrite: false, ...add}));
      scene.add(starField, threads, near, points, pathLine, trail);

      const cam: Cam = {...HOME, r: reducedMotion() ? HOME.r : HOME.r * 1.6, theta: HOME.theta - (reducedMotion() ? 0 : 0.5)};
      const W = world.current = {
        THREE, renderer, camera, scene, geo, mat, cur, tgt: null as Styles | null, animating: false, cam, threads, near, pathLine, trail, trailMat, starField,
        live, grow, vis: null as Uint8Array | null, morph: null as Morph | null, morphT0: 0, intro: true,
        fly: null as null | {t0: number; dur: number; a: Cam; b: Cam}, lastInput: -1e9, paused: false, dirty: true, time: 0,
        hover: -1, hoverN: null as Neighbourhood | null, focusN: null as Neighbourhood | null, pathSet: null as Set<number> | null,
        frames: 0, fpsT: performance.now(), last: performance.now(), mvp: new THREE.Matrix4(), v: new THREE.Vector3(),
        restyle: () => {}, rebuildEdges: () => {}, buildThreads: () => {}, flyTo: (_b: Cam, _d?: number) => {}, dispose: () => {},
      };
      W.flyTo = (b: Cam, dur = 1100) => {
        if (reducedMotion()) { Object.assign(cam, b); W.fly = null; } else W.fly = {t0: performance.now(), dur, a: {...cam}, b};
        W.dirty = true;
      };
      if (!reducedMotion()) W.flyTo({...HOME}, 2200);

      // compose the target styles: lens/filter base, then highlight (focus ∪ hover ∪ path), then emphasis on focus and hover
      W.restyle = () => {
        const {base: b, focus: f, vis: v} = ctx.current;
        let lit: Set<number> | null = null;
        for (const s of [W.focusN?.lit, W.hoverN?.lit, W.pathSet]) if (s) { lit ??= new Set(); for (const i of s) lit.add(i); }
        const alpha = litAlpha(b.alpha, v, lit, 0.2);
        if (f >= 0 && alpha !== b.alpha) alpha[f] = Math.max(alpha[f], 0.9);
        const size = b.size.slice();
        if (f >= 0) size[f] = Math.max(size[f] * 1.7, 16);
        if (W.hover >= 0) size[W.hover] = Math.max(size[W.hover] * 1.35, 10);
        W.tgt = {color: b.color, size, alpha};
        if (!W.animating && !cur.size.some(v => v > 0)) { cur.color.set(b.color); cur.size.set(size); cur.alpha.set(alpha); geo.attributes.acolor.needsUpdate = geo.attributes.asize.needsUpdate = geo.attributes.aalpha.needsUpdate = true; }
        W.animating = true; W.dirty = true;
        threads.material.opacity = lit ? 0.3 : 1;
        threads.visible = ctx.current.layout.mode === "all" && !W.morph;
      };
      // neighbourhood lines, brightest at the source end, in the source's colour
      W.rebuildEdges = () => {
        const segs: [number, number, number][] = [], v = ctx.current.vis, pos = live;
        for (const [N, k] of [[W.focusN, 0.95], [W.hoverN, 0.8]] as const) if (N) for (const [a, b] of N.edges) if (v[a] !== VIS_HIDDEN && v[b] !== VIS_HIDDEN) segs.push([a, b, k]);
        const p = new Float32Array(segs.length * 6), c = new Float32Array(segs.length * 6), col = ctx.current.base.color;
        segs.forEach(([a, b, k], s) => {
          for (let d = 0; d < 3; d++) { p[s * 6 + d] = pos[a * 3 + d]; p[s * 6 + 3 + d] = pos[b * 3 + d]; }
          for (let d = 0; d < 3; d++) { c[s * 6 + d] = Math.min(1, col[a * 3 + d] * k + 0.08); c[s * 6 + 3 + d] = col[b * 3 + d] * k * 0.35; }
        });
        near.geometry.dispose(); near.geometry = new THREE.BufferGeometry();
        near.geometry.setAttribute("position", new THREE.BufferAttribute(p, 3)); near.geometry.setAttribute("color", new THREE.BufferAttribute(c, 3));
        W.dirty = true;
      };
      // galaxy → hub threads (aggregate, faint), coloured like their galaxy in the current theme
      const links = aggregateLinks(ix);
      W.buildThreads = () => {
        const steps = 10, maxW = Math.max(1, ...links.map(l => l.weight)), pos = allPos;
        const p: number[] = [], c: number[] = [];
        const col = ctx.current.base.color;
        for (const l of links) {
          const a = [pos[l.galaxy * 3], pos[l.galaxy * 3 + 1], pos[l.galaxy * 3 + 2]], b = [pos[l.hub * 3], pos[l.hub * 3 + 1], pos[l.hub * 3 + 2]];
          const pts = arc(a, b, steps), k = 0.05 + 0.13 * Math.sqrt(l.weight / maxW);
          for (let s = 0; s < steps; s++) {
            for (let d = 0; d < 6; d++) p.push(pts[s * 3 + d]);
            const f0 = 1 - s / steps, f1 = 1 - (s + 1) / steps;
            for (const f of [f0, f1]) for (let d = 0; d < 3; d++) c.push(col[l.galaxy * 3 + d] * k * (0.35 + 0.65 * f));
          }
        }
        threads.geometry.dispose(); threads.geometry = new THREE.BufferGeometry();
        threads.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(p), 3));
        threads.geometry.setAttribute("color", new THREE.BufferAttribute(new Float32Array(c), 3));
        W.dirty = true;
      };

      const place = () => {
        const {theta, phi, r, tx, ty, tz} = cam;
        camera.position.set(tx + r * Math.sin(phi) * Math.cos(theta), ty + r * Math.cos(phi), tz + r * Math.sin(phi) * Math.sin(theta));
        camera.lookAt(tx, ty, tz);
        camera.updateMatrixWorld();
        mat.uniforms.dist.value = r;
      };
      // ---- labels: focus, hover, path, focus neighbours, then the top names; greedy overlap check; depth fade
      const pool: HTMLDivElement[] = [];
      const labelLayer = labels.current!;
      const drawLabels = () => {
        const {ix: g, focus: f, path: pth, tops: top, imp: im, vis: v} = ctx.current, rect = {w: cv.clientWidth, h: cv.clientHeight}, pos = live;
        const want: [number, string][] = [];
        const seen = new Set<number>();
        const push = (i: number, cls: string) => { if (i >= 0 && !seen.has(i)) { seen.add(i); want.push([i, cls]); } };
        push(f, "on"); push(W.hover, "on");
        if (pth && pth.length) { push(pth[0], "path end"); push(pth[pth.length - 1], "path end"); pth.forEach(i => push(i, "path")); }
        if (W.focusN) [...W.focusN.lit].filter(i => g.g.nodes[i].kind !== "strategy" && g.g.nodes[i].kind !== "method" && i !== f && v[i] !== VIS_HIDDEN)
          .sort((a, b) => im[b] - im[a]).slice(0, 6).forEach(i => push(i, "near"));
        const dimTops = !!(W.focusN || W.hoverN || W.pathSet);
        // resting names wait until a mode transition has landed (blooming stars would pile their names up in the centre)
        if (!W.morph) top.forEach(i => push(i, dimTops ? "top dim" : "top"));
        const boxes: [number, number, number, number][] = [];
        let used = 0;
        for (const [i, cls] of want.slice(0, 26)) {
          W.v.set(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]).applyMatrix4(camera.matrixWorldInverse);
          const z = -W.v.z;
          if (z < 2) continue;
          W.v.applyMatrix4(camera.projectionMatrix);
          const x = (W.v.x + 1) / 2 * rect.w, y = (1 - W.v.y) / 2 * rect.h;
          if (x < -40 || y < -20 || x > rect.w + 40 || y > rect.h + 20) continue;
          const text = g.g.nodes[i].label.length > 30 ? g.g.nodes[i].label.slice(0, 29) + "…" : g.g.nodes[i].label;
          const bw = text.length * 6.6 + 10, box: [number, number, number, number] = [x - bw / 2, y - 26, x + bw / 2, y - 8];
          const strong = cls === "on" || cls === "path end";
          if (!strong && boxes.some(b => b[0] < box[2] && box[0] < b[2] && b[1] < box[3] && box[1] < b[3])) continue;
          boxes.push(box);
          let d = pool[used];
          if (!d) { d = document.createElement("div"); labelLayer.appendChild(d); pool.push(d); }
          used++;
          const tf = `translate(${Math.round(x)}px, ${Math.round(y)}px) translate(-50%, -150%)`, cn = `kg-label ${cls}`;
          const op = strong ? "1" : (Math.round(Math.max(0.35, Math.min(1, 1.3 - (z - cam.r) / (cam.r * 1.3))) * 10) / 10).toString();
          if (d.textContent !== text) d.textContent = text;
          if (d.className !== cn) d.className = cn;
          if (d.style.transform !== tf) d.style.transform = tf;
          if (d.style.opacity !== op) d.style.opacity = op;
          if (d.hidden) d.hidden = false;
        }
        for (let k = used; k < pool.length; k++) if (!pool[k].hidden) pool[k].hidden = true;
      };

      const loop = (now: number) => {
        raf = requestAnimationFrame(loop);
        hoverTick();
        const dt = Math.min(64, now - W.last), rm = reducedMotion();
        W.last = now;
        let dirty = W.dirty;
        W.dirty = false;
        if (W.morph) {
          const t = rm ? 1 : (now - W.morphT0) / MORPH_MS;
          if (morphFrame(W.morph, Math.min(1, t), live, grow)) {
            W.morph = null; stage.current?.setAttribute("data-morph", "0");
            threads.visible = ctx.current.layout.mode === "all"; W.rebuildEdges();
          }
          geo.attributes.position.needsUpdate = geo.attributes.agrow.needsUpdate = true;
          dirty = true;
        }
        if (W.animating && W.tgt) {
          const k = rm ? 1 : 1 - Math.exp(-dt / 110), T = W.tgt;
          let md = 0;
          const step = (a: Float32Array, b: Float32Array) => { for (let i = 0; i < a.length; i++) { const d = b[i] - a[i]; if (d) { a[i] += d * k; md = Math.max(md, Math.abs(d)); } } };
          step(cur.color, T.color); step(cur.size, T.size); step(cur.alpha, T.alpha);
          if (md < 0.003) { cur.color.set(T.color); cur.size.set(T.size); cur.alpha.set(T.alpha); W.animating = false; }
          geo.attributes.acolor.needsUpdate = geo.attributes.asize.needsUpdate = geo.attributes.aalpha.needsUpdate = true;
          dirty = true;
        }
        if (W.fly) {
          const k = Math.min(1, (now - W.fly.t0) / W.fly.dur), e = ease(k);
          for (const key of Object.keys(cam) as (keyof Cam)[]) cam[key] = W.fly.a[key] + (W.fly.b[key] - W.fly.a[key]) * e;
          if (k >= 1) W.fly = null;
          dirty = true;
        } else if (!rm && !W.paused && now - W.lastInput > 2500) { cam.theta += dt * 0.000035; dirty = true; }
        if (!rm && !W.paused) { W.time += dt / 1000; mat.uniforms.time.value = W.time; trailMat.uniforms.time.value = W.time; dirty = true; }
        mat.uniforms.drift.value = rm ? 0 : 2.5;
        if (!dirty) return;
        place();
        renderer.render(scene, camera);
        drawLabels();
        W.frames++;
        if (now - W.fpsT > 1000) { stage.current?.setAttribute("data-fps", String(Math.round((W.frames * 1000) / (now - W.fpsT)))); W.frames = 0; W.fpsT = now; }
      };

      // ---- picking: project every visible node once per request, nearest within its glow radius wins
      const pick = (cx: number, cy: number) => {
        const r = cv.getBoundingClientRect(), mx = cx - r.left, my = cy - r.top;
        W.mvp.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
        const e = W.mvp.elements, scale = mat.uniforms.scale.value;
        let best = -1, bs = Infinity;
        const v = ctx.current.vis, ba = ctx.current.base.alpha, pos = live;
        for (let i = 0; i < n; i++) {
          // hidden in this mode, a satellite outside the clicked node's neighbourhood (hover reveals satellites but does not
          // hand the pointer over to them), or filtered out (not merely dimmed by a highlight)
          if (v[i] === VIS_HIDDEN || (v[i] === VIS_SATELLITE ? !W.focusN?.lit.has(i) : ba[i] < 0.2)) continue;
          const x = pos[i * 3], y = pos[i * 3 + 1], z = pos[i * 3 + 2];
          const cw = e[3] * x + e[7] * y + e[11] * z + e[15];
          if (cw < 2) continue;
          const sx = ((e[0] * x + e[4] * y + e[8] * z + e[12]) / cw + 1) / 2 * r.width, sy = (1 - (e[1] * x + e[5] * y + e[9] * z + e[13]) / cw) / 2 * r.height;
          const dx = sx - mx, dy = sy - my, d2 = dx * dx + dy * dy, rad = Math.max(8, Math.min(40, (cur.size[i] * scale) / cw * 0.28));
          if (d2 > rad * rad) continue;
          const s = d2 / (rad * rad) - 0.002 * cur.size[i];
          if (s < bs) { bs = s; best = i; }
        }
        return best;
      };
      const setHover = (i: number, cx = 0, cy = 0) => {
        const t = tip.current;
        if (t) {
          if (i >= 0) {
            const {ix: g, market: m, imp: im} = ctx.current, x = g.g.nodes[i], r = stage.current!.getBoundingClientRect();
            t.innerHTML = "";
            const b = document.createElement("b"), k = document.createElement("span"), l = document.createElement("em");
            b.textContent = x.label; k.textContent = KIND_LABEL[x.kind]; l.textContent = keyLine(g, i, m, im);
            t.append(k, b, l);
            const left = Math.min(cx - r.left + 14, r.width - 260);
            t.style.transform = `translate(${Math.max(8, left)}px, ${Math.max(8, cy - r.top + 14)}px)`;
            t.hidden = false;
          } else t.hidden = true;
        }
        if (i === W.hover) return;
        W.hover = i;
        W.hoverN = i >= 0 && i !== ctx.current.focus ? neighbourhood(ctx.current.ix, i, ctx.current.imp, 300) : null;
        cv.style.cursor = i >= 0 ? "pointer" : "grab";
        W.restyle(); W.rebuildEdges();
      };

      // ---- input: one pointer orbits, two pointers pinch-zoom, tap/click selects (tap = hover + focus), wheel zooms
      const pts = new Map<number, {x: number; y: number}>();
      let start: {x: number; y: number; theta: number; phi: number; dist: number; r: number} | null = null, moved = false, hoverReq: [number, number] | null = null;
      const touch = () => { W.lastInput = performance.now(); W.fly = null; };
      const onDown = (e: PointerEvent) => {
        pts.set(e.pointerId, {x: e.clientX, y: e.clientY}); cv.setPointerCapture(e.pointerId); touch();
        const ps = [...pts.values()];
        start = {x: e.clientX, y: e.clientY, theta: cam.theta, phi: cam.phi, r: cam.r, dist: ps.length > 1 ? Math.hypot(ps[0].x - ps[1].x, ps[0].y - ps[1].y) : 0};
        if (ps.length === 1) moved = false; else moved = true;
      };
      const onMove = (e: PointerEvent) => {
        if (!pts.has(e.pointerId)) { if (e.pointerType === "mouse") hoverReq = [e.clientX, e.clientY]; return; }
        pts.set(e.pointerId, {x: e.clientX, y: e.clientY});
        if (!start) return;
        touch();
        const ps = [...pts.values()];
        if (ps.length > 1 && start.dist) {
          const d = Math.hypot(ps[0].x - ps[1].x, ps[0].y - ps[1].y);
          cam.r = Math.min(6000, Math.max(60, start.r * (start.dist / Math.max(1, d))));
        } else {
          const dx = e.clientX - start.x, dy = e.clientY - start.y;
          if (Math.abs(dx) + Math.abs(dy) > 4) moved = true;
          if (moved) { cam.theta = start.theta + dx * 0.005; cam.phi = Math.min(2.9, Math.max(0.25, start.phi - dy * 0.005)); if (W.hover >= 0) setHover(-1); }
        }
        W.dirty = true;
      };
      const onUp = (e: PointerEvent) => {
        const had = pts.delete(e.pointerId);
        if (had && !moved && pts.size === 0) {
          const i = pick(e.clientX, e.clientY);
          // a tap lights the node's links (hover) and opens its card (focus); the card replaces the tooltip
          if (e.pointerType !== "mouse") { setHover(i, e.clientX, e.clientY); if (tip.current) tip.current.hidden = true; }
          if (i >= 0) onSelectRef.current(ix.g.nodes[i].id);
          else if (ctx.current.focus >= 0) onSelectRef.current("");
        }
        if (pts.size === 0) start = null;
        else { const p0 = [...pts.values()][0]; start = {x: p0.x, y: p0.y, theta: cam.theta, phi: cam.phi, r: cam.r, dist: 0}; }
      };
      // touch pointers always "leave" after lifting; a tap's hover (tooltip + lit links) stays until the next tap or drag
      const onLeave = (e?: PointerEvent) => { if (e && e.pointerType !== "mouse") return; hoverReq = null; if (W.hover >= 0 || !tip.current?.hidden) setHover(-1); };
      const onDocMove = (e: PointerEvent) => { if (e.pointerType === "mouse" && e.target !== cv && (W.hover >= 0 || !tip.current?.hidden)) onLeave(); };
      document.addEventListener("pointermove", onDocMove, {passive: true});
      const onWheel = (e: WheelEvent) => { e.preventDefault(); touch(); cam.r = Math.min(6000, Math.max(60, cam.r * Math.exp(e.deltaY * 0.0012))); W.dirty = true; };
      cv.addEventListener("pointerdown", onDown); cv.addEventListener("pointermove", onMove); cv.addEventListener("pointerup", onUp);
      cv.addEventListener("pointercancel", onUp); cv.addEventListener("pointerleave", onLeave); cv.addEventListener("wheel", onWheel, {passive: false});
      // pointing at a node holds the idle drift, so the node stays under the cursor (hover is a question; nothing else moves)
      const hoverTick = () => {
        if (hoverReq && !start) { const [x, y] = hoverReq; hoverReq = null; setHover(pick(x, y), x, y); }
        if (W.hover >= 0) W.lastInput = performance.now();
      };
      raf = requestAnimationFrame(loop);

      const resize = () => {
        const w2 = el.clientWidth, h2 = el.clientHeight;
        if (!w2 || !h2) return;
        renderer.setSize(w2, h2); camera.aspect = w2 / h2; camera.updateProjectionMatrix();
        mat.uniforms.scale.value = trailMat.uniforms.scale.value = h2 * 0.96; W.dirty = true;
      };
      const ro = new ResizeObserver(resize); ro.observe(el);
      W.dispose = () => {
        ro.disconnect();
        cv.removeEventListener("pointerdown", onDown); cv.removeEventListener("pointermove", onMove); cv.removeEventListener("pointerup", onUp);
        cv.removeEventListener("pointercancel", onUp); cv.removeEventListener("pointerleave", onLeave); cv.removeEventListener("wheel", onWheel);
        document.removeEventListener("pointermove", onDocMove);
        for (const o of [points, threads, near, pathLine, trail, starField]) { o.geometry.dispose(); o.material.dispose(); }
        renderer.dispose(); cv.remove(); labelLayer.textContent = "";
      };
      W.restyle();
      setReady(true);
    }, (e: Error) => setError(e.message));
    return () => { alive = false; cancelAnimationFrame(raf); world.current?.dispose?.(); world.current = null; setReady(false); };
  }, [ix, allPos]);

  // ---- mode: morph to the new layout (stars fly from where they are, new stars bloom out of the centre), re-frame the camera
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) return;
    const prev = W.vis as Uint8Array | null, rm = reducedMotion();
    W.hover = -1; W.hoverN = null; if (tip.current) tip.current.hidden = true;
    W.morph = startMorph(W.live, prev, layout); W.morphT0 = performance.now(); W.vis = layout.vis;
    W.threads.visible = false;
    stage.current?.setAttribute("data-morph", "1");
    if (rm) { morphFrame(W.morph, 1, W.live, W.grow); W.morph = null; stage.current?.setAttribute("data-morph", "0"); W.threads.visible = layout.mode === "all";
      W.geo.attributes.position.needsUpdate = W.geo.attributes.agrow.needsUpdate = true; }
    const intro = W.intro; W.intro = false;
    // the first frame of the "all" universe keeps the page's intro fly-in; every later switch glides to the mode's frame
    if (!(intro && layout.mode === "all")) {
      const el = host.current, c = modeCamera(layout, el && el.clientHeight ? el.clientWidth / el.clientHeight : 1.6);
      W.flyTo({theta: W.cam.theta + (intro ? 0 : 0.35), phi: c.phi, r: c.r, tx: 0, ty: 0, tz: 0}, intro ? 1800 : 1250);
    }
    W.restyle(); W.rebuildEdges(); W.dirty = true;
  }, [layout, ready]);

  // ---- lens / market / filter / theme: morph to the new base styles
  useEffect(() => {
    const W = world.current;
    if (W && ready) { W.mat.uniforms.white.value = lens === "kind" ? 0.45 : 0.12; W.restyle(); W.rebuildEdges(); W.buildThreads(); }
  }, [base, ready, lens]);

  // ---- theme: canvas night and accents
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) return;
    W.renderer.setClearColor(0x000000, 0);
    W.buildThreads();
    W.starField.material.color = new W.THREE.Color(...rgb01(space.text));
    W.pathLine.material.color = new W.THREE.Color(...rgb01(space.path));
    W.trailMat.uniforms.color.value = new W.THREE.Color(...rgb01(space.path));
    W.dirty = true;
  }, [space, ready]);

  // ---- focus: neighbourhood stays lit; the camera glides to the node only when the focus itself changes
  //      (a market switch re-weights the neighbourhood but keeps the user's view)
  const flownTo = useRef(-1);
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) { flownTo.current = -1; return; }
    W.focusN = focus >= 0 ? neighbourhood(ix, focus, imp) : null;
    if (W.hover === focus) W.hoverN = null;
    W.restyle(); W.rebuildEdges();
    const moved = flownTo.current !== focus;
    flownTo.current = focus;
    if (focus >= 0 && moved) {
      const k = ix.g.nodes[focus].kind, r = focusDistance(k), pos = layout.pos;
      W.flyTo({...W.cam, tx: pos[focus * 3], ty: pos[focus * 3 + 1], tz: pos[focus * 3 + 2], r});
      W.lastInput = performance.now();
    }
  }, [focus, ready, ix, imp, layout]);

  // ---- path: glowing trail and a camera frame that shows the whole route
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) return;
    const {THREE} = W, nodes = path && path.length > 1 ? path : [], pos = layout.pos;
    W.pathSet = nodes.length ? new Set(nodes) : null;
    const line = new Float32Array(nodes.flatMap(i => [pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]]));
    W.pathLine.geometry.dispose(); W.pathLine.geometry = new THREE.BufferGeometry();
    W.pathLine.geometry.setAttribute("position", new THREE.BufferAttribute(line, 3));
    const tr = trailPoints(pos, nodes, 4, 2400);
    W.trail.geometry.dispose(); W.trail.geometry = new THREE.BufferGeometry();
    W.trail.geometry.setAttribute("position", new THREE.BufferAttribute(tr.xyz, 3)); W.trail.geometry.setAttribute("at", new THREE.BufferAttribute(tr.t, 1));
    W.restyle();
    if (nodes.length) { const f = frameNodes(pos, nodes); W.flyTo({...W.cam, tx: f.c[0], ty: f.c[1], tz: f.c[2], r: f.r}, 1300); W.lastInput = performance.now(); }
  }, [path, ready, layout]);

  useEffect(() => { const W = world.current; if (W) { W.paused = paused; W.dirty = true; } }, [paused, ready]);

  const zoom = (f: number) => { const W = world.current; if (W) { W.cam.r = Math.min(6000, Math.max(60, W.cam.r * f)); W.fly = null; W.lastInput = performance.now(); W.dirty = true; } };
  const turn = (dt: number, dp = 0) => { const W = world.current; if (W) { W.cam.theta += dt; W.cam.phi = Math.min(2.9, Math.max(0.25, W.cam.phi + dp)); W.lastInput = performance.now(); W.dirty = true; } };
  const reset = () => {
    const W = world.current, el = host.current;
    if (!W) return;
    const c = modeCamera(layout, el && el.clientHeight ? el.clientWidth / el.clientHeight : 1.6);
    W.flyTo({...HOME, theta: W.cam.theta, phi: c.phi, r: c.r}, 1200);
  };
  const stageStyle = {
    "--sp-deep": css(space.deep), "--sp-mid": css(space.mid), "--sp-text": css(space.text), "--sp-accent": css(space.accent), "--sp-path": css(space.path),
  } as CSSProperties;
  return (
    <div className="kg-stage" ref={stage} style={stageStyle} data-ready={ready ? "1" : "0"} data-mode={mode}>
      <div className="kg-space" ref={host} tabIndex={0} role="application"
        aria-label="Graph universe. Arrow keys orbit, plus and minus zoom, slash searches. Use the search box to open a node."
        onKeyDown={e => {
          const m: Record<string, () => void> = {ArrowLeft: () => turn(-0.08), ArrowRight: () => turn(0.08), ArrowUp: () => turn(0, -0.06), ArrowDown: () => turn(0, 0.06),
            "+": () => zoom(0.85), "=": () => zoom(0.85), "-": () => zoom(1.18), "0": reset};
          if (m[e.key]) { e.preventDefault(); m[e.key](); }
        }}>
        <div className="kg-labels" ref={labels} aria-hidden="true" />
        <div className="kg-tip" ref={tip} hidden aria-hidden="true" />
        {!ready && !error && <div className="kg-loading" role="status">Loading the universe…</div>}
        {error && <div className="kg-loading" role="alert"><b>3D unavailable.</b> {error} The 2D Explorer tab shows the same graph.</div>}
      </div>
      {children}
      <div className="kg-ov kg-cam" role="group" aria-label="Camera">
        <button type="button" onClick={() => zoom(0.8)} aria-label="Zoom in">+</button>
        <button type="button" onClick={() => zoom(1.25)} aria-label="Zoom out">−</button>
        <button type="button" onClick={reset} aria-label="Reset view" title="Reset view">⟲</button>
        <button type="button" onClick={() => setPaused(p => !p)} aria-pressed={paused} aria-label={paused ? "Resume motion" : "Pause motion"} title={paused ? "Resume motion" : "Pause motion"}>{paused ? "▶" : "❚❚"}</button>
      </div>
    </div>
  );
}
