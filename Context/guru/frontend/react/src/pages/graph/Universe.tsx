import { useEffect, useMemo, useRef, useState, type CSSProperties, type ReactNode } from "react";
import type { Indexed, Lens, Market } from "../../services/graph/model";
import { css, ease, reducedMotion, type Styles, type Tokens } from "../../services/graph/visual";
import {
  bridge, cullLabels, ENTRANCE_MS, fitDistance, fitView, focusDistance, galaxyPalette, hash01, highlightAlpha, keyLine, LABEL_WEIGHT, labelText, labelWidth,
  morphFrame, MORPH_MS, MORPH_STAGGER, neighbourhood, spaceColors, universeStyles, type LabelCand, type Morph, type Neighbourhood, type View,
} from "../../services/graph/universe";
import { cosmosDisplay, entranceFrom, FLOOR_Y, HUB_Y, turnPoint, UNFOLD, VIS_CORE, VIS_HIDDEN, VIS_IND, VIS_STAR, type Cosmos } from "../../services/graph/cosmos";
import { KIND_LABEL } from "./parts";
import { loadThree, type Three } from "./three";

/* The cosmos stage: constellations of books (one per guru or style) floating over a perspective floor, around a dense
   core of strategies (methods). The stage follows the site theme: on "paper" (light themes) points are solid soft dots
   with a faint halo and everything blends normally; at "night" (dark themes) they are soft additive light. One Points draw
   call; thin lines join each book to its closest relative; quiet arcs run from the core to the books the strategies come
   from, with a few slow comets at rest and flowing light only on the hovered or chosen arcs. The indicator layer (off by
   default) adds indicator clusters with arcs to the strategies that use them. Cluster titles are always-on tags (the main
   reading layer) and glide into their cluster on click, which unfolds it and lets the book names in. Edges are never all drawn.
   `live` is the layout (with the entrance / regrouping morph); `disp` is what is drawn (unfolded cluster, turn). */

const VERT = `attribute float asize; attribute vec3 acolor; attribute float aalpha; attribute float agrow;
uniform float scale; uniform float time; uniform float drift; uniform float dist;
varying vec3 vColor; varying float vAlpha;
float h(vec3 p){ return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453); }
void main(){
  float r = h(floor(position * 0.25));
  vec3 p = position + drift * vec3(sin(time * 0.21 + r * 6.283), cos(time * 0.17 + r * 4.1), sin(time * 0.13 + r * 2.7));
  vec4 mv = modelViewMatrix * vec4(p, 1.0);
  float z = max(-mv.z, 1.0);
  float fade = clamp(1.35 - (z - dist) / (dist * 1.2), 0.45, 1.0);
  vColor = acolor; vAlpha = aalpha * fade * agrow;
  gl_PointSize = clamp(asize * (0.25 + 0.75 * agrow) * scale / z, 1.5, 64.0);
  gl_Position = projectionMatrix * mv;
}`;
/* paper: a solid dot over half the sprite with a soft edge and a faint halo; night: a small soft light, barely any bloom. */
const FRAG = `uniform float white; uniform float paper; varying vec3 vColor; varying float vAlpha;
void main(){
  float d = length(gl_PointCoord - 0.5) * 2.0;
  if (d > 1.0) discard;
  if (paper > 0.5) {
    float dot = 1.0 - smoothstep(0.4, 0.5, d), halo = (1.0 - smoothstep(0.45, 1.0, d)) * 0.09;
    gl_FragColor = vec4(vColor, (dot * 0.82 + halo) * vAlpha);
  } else {
    float core = exp(-d * d * 15.0), halo = exp(-d * d * 5.0) * 0.14;
    float a = (core + halo) * vAlpha * (1.0 - smoothstep(0.8, 1.0, d));
    gl_FragColor = vec4(mix(vColor, vec3(1.0), core * white), a);
  }
}`;
/* Arcs: one slow comet per curve (per-curve offsets), drawn only on a share of the curves (aseed < share): all of them
   for hovered or chosen arcs, a very few at rest. Points off the comet are skipped. */
const FLOW_VERT = `attribute float at; attribute float asize; attribute vec3 acolor; attribute float aalpha; attribute float aseed;
uniform float time; uniform float scale; uniform float speed; uniform float gain; uniform float share;
varying vec3 vC; varying float vA;
void main(){
  vec4 mv = modelViewMatrix * vec4(position, 1.0); float z = max(-mv.z, 1.0);
  float w = pow(fract(at - time * speed), 14.0) * step(aseed, share);
  vA = gain * aalpha * w; vC = acolor;
  gl_PointSize = vA < 0.004 ? 0.0 : clamp(asize * scale / z * (0.6 + 0.6 * w), 1.0, 9.0);
  gl_Position = projectionMatrix * mv;
}`;
const FLOW_FRAG = `uniform float paper; varying vec3 vC; varying float vA;
void main(){ float d = length(gl_PointCoord - 0.5) * 2.0; if (d > 1.0) discard; float a = exp(-d * d * 4.5) * vA;
  gl_FragColor = vec4(paper > 0.5 ? vC : mix(vC, vec3(1.0), 0.25 * a), a); }`;

interface Props {
  ix: Indexed; lens: Lens; market: Market; mask: boolean[]; tokens: Tokens; focus: number; path: number[] | null; cosmos: Cosmos;
  cluster: number; hubSel: number; rotate: boolean; resetKey: number; imp: number[];
  /** site surface variables re-pointed at the stage tokens when the stage's Light | Dark differs from the site theme */
  vars?: Record<string, string>;
  onSelect: (id: string) => void; onCluster: (k: number) => void; children?: ReactNode;
}
type Cam = View;
const rgb01 = (c: number[]) => c.map(v => v / 255);
const SIZE_K = 1.1;
const SPIN = 0.035; // rad/s when Rotate is on: a turn in three minutes
const HUB_CYCLE_MS = 6000;
const FAN_MAX = 64; // arcs drawn for one strategy or indicator
/** At most `max` items spread evenly through `xs` (all of them when there are fewer). */
const sample = <T,>(xs: T[], max: number): T[] => (xs.length <= max ? xs : Array.from({length: max}, (_, k) => xs[Math.floor((k * xs.length) / max)]));
const DRIFT = 0.7; // world units of slow drift per point (none with reduced motion)
const aspectOf = (el: HTMLElement | null) => (el && el.clientHeight ? el.clientWidth / el.clientHeight : 1.6);

/** Camera that frames the whole cosmos from the front at a tilt, centred on screen. */
function overview(cm: Cosmos, aspect: number): Cam {
  const pts: number[][] = [];
  for (const c of cm.clusters) for (let a = 0; a < 6; a++) pts.push([c.c[0] + Math.cos(a) * c.r, c.c[1] + c.r * 0.5 + 18, c.c[2] + Math.sin(a) * c.r]);
  pts.push([0, HUB_Y + cm.hubR * 0.6, 0]);
  const v = fitView(pts, Math.PI / 2, aspect < 0.9 ? 0.85 : 0.94, aspect, 55, aspect < 0.9 ? 0.98 : 0.86);
  // the search, bar and Groups button float along the top: drop the picture a little so they sit over open floor
  v.ty += v.r * (aspect < 0.9 ? 0.035 : 0.04);
  return v;
}
function clusterCam(cm: Cosmos, k: number, angle: number, aspect: number, theta: number): Cam {
  const c = cm.clusters[k], p = turnPoint(c.c, angle), pts: number[][] = [];
  for (let a = 0; a < 12; a++) { const q = (a / 12) * Math.PI * 2; pts.push([p[0] + Math.cos(q) * c.r * UNFOLD, p[1], p[2] + Math.sin(q) * c.r * UNFOLD]); }
  return {theta, phi: 1.0, r: Math.max(150, fitDistance(pts, p, theta, 1.0, aspect, 55, 0.66)), tx: p[0], ty: p[1], tz: p[2]};
}

interface FlowSpec { a: number; b: number; size: number; alpha: number; ca: number[]; cb: number[]; line?: number }
/** One set of arcs. Buffers are allocated once; `refill` recomputes the curves in place when the stars move. */
function makeFlow(THREE: Three, specs: FlowSpec[], steps: number, lift: number) {
  const m = specs.length, per = steps + 1;
  const p = new Float32Array(m * per * 3), at = new Float32Array(m * per), sz = new Float32Array(m * per), col = new Float32Array(m * per * 3), al = new Float32Array(m * per);
  const seed = new Float32Array(m * per);
  const lp = new Float32Array(m * steps * 6), lc = new Float32Array(m * steps * 8);
  specs.forEach((s, k) => {
    const off = hash01(k, 9), sd = hash01(k, 3);
    for (let j = 0; j < per; j++) {
      const t = j / steps, q = k * per + j;
      at[q] = t * 0.999 + off; sz[q] = s.size; al[q] = s.alpha; seed[q] = sd;
      for (let d = 0; d < 3; d++) col[q * 3 + d] = s.ca[d] + (s.cb[d] - s.ca[d]) * t;
    }
    // the line: colour along the arc, alpha in the fourth channel (thin and quiet unless the spec says otherwise)
    for (let j = 0; j < steps; j++) for (const [e, t] of [[0, j / steps], [1, (j + 1) / steps]] as const) {
      const o = (k * steps + j) * 8 + e * 4;
      for (let d = 0; d < 3; d++) lc[o + d] = s.ca[d] + (s.cb[d] - s.ca[d]) * t;
      lc[o + 3] = s.line ?? s.alpha * 0.55;
    }
  });
  const pg = new THREE.BufferGeometry();
  pg.setAttribute("position", new THREE.BufferAttribute(p, 3)); pg.setAttribute("at", new THREE.BufferAttribute(at, 1));
  pg.setAttribute("asize", new THREE.BufferAttribute(sz, 1)); pg.setAttribute("acolor", new THREE.BufferAttribute(col, 3)); pg.setAttribute("aalpha", new THREE.BufferAttribute(al, 1));
  pg.setAttribute("aseed", new THREE.BufferAttribute(seed, 1));
  const lg = new THREE.BufferGeometry();
  lg.setAttribute("position", new THREE.BufferAttribute(lp, 3)); lg.setAttribute("color", new THREE.BufferAttribute(lc, 4));
  return {
    pg, lg,
    refill(pos: Float32Array) {
      specs.forEach((s, k) => {
        const c = bridge(pos.subarray(s.a * 3, s.a * 3 + 3), pos.subarray(s.b * 3, s.b * 3 + 3), steps, lift);
        p.set(c, k * per * 3);
        for (let j = 0; j < steps; j++) lp.set(c.slice(j * 3, j * 3 + 6), (k * steps + j) * 6);
      });
      pg.attributes.position.needsUpdate = true; lg.attributes.position.needsUpdate = true;
    },
  };
}

export default function Universe({ix, lens, market, mask, tokens, focus, path, cosmos, cluster, hubSel, rotate, resetKey, imp, onSelect, onCluster, vars, children}: Props) {
  const stage = useRef<HTMLDivElement>(null), host = useRef<HTMLDivElement>(null), labels = useRef<HTMLDivElement>(null), tip = useRef<HTMLDivElement>(null);
  const [error, setError] = useState(""), [ready, setReady] = useState(false);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const world = useRef<any>(null);
  const onSelectRef = useRef(onSelect), onClusterRef = useRef(onCluster);
  onSelectRef.current = onSelect; onClusterRef.current = onCluster;
  const pal = useMemo(() => galaxyPalette(tokens), [tokens]);
  const base = useMemo(() => {
    const s = universeStyles(ix, lens, market, mask, tokens, imp, cosmos.clusterOf);
    for (let i = 0; i < cosmos.vis.length; i++) {
      const v = cosmos.vis[i];
      if (v === VIS_HIDDEN) s.alpha[i] = 0;
      else if (v === VIS_STAR) s.size[i] *= 1.25;
      else if (v === VIS_CORE && lens === "kind") {
        // a strategy takes its book's colour: the core reads as one calm, dense body of every cluster's hues
        // (night lifts it a little toward white; paper keeps the hue and lets the overlap build the density)
        const b = cosmos.fan.get(i)?.[0] ?? -1, night = tokens.dark;
        for (let d = 0; d < 3; d++) s.color[i * 3 + d] = b >= 0 ? (night ? s.color[b * 3 + d] * 0.72 + 0.28 : s.color[b * 3 + d]) : night ? 0.85 : tokens.ink3[d] / 255;
        s.alpha[i] = (night ? 0.5 : 0.42) * (mask[i] ? 1 : 0.14);
        s.size[i] *= night ? 0.9 : 0.85;
      }
    }
    return s;
  }, [ix, lens, market, mask, tokens, imp, cosmos]);
  const space = useMemo(() => spaceColors(tokens), [tokens]);
  const ctx = useRef({ix, imp, market, base, focus, path, cosmos, cluster, hubSel, rotate, pal, space});
  ctx.current = {ix, imp, market, base, focus, path, cosmos, cluster, hubSel, rotate, pal, space};

  // ---- scene setup (once per graph)
  useEffect(() => {
    let alive = true, raf = 0;
    const el = host.current!;
    loadThree().then((THREE: Three) => {
      if (!alive) return;
      const n = ix.g.nodes.length, w = el.clientWidth || 800, h = el.clientHeight || 560;
      let renderer: Three;
      try { renderer = new THREE.WebGLRenderer({antialias: true, alpha: true, premultipliedAlpha: true, powerPreference: "high-performance"}); }
      catch { setError("WebGL is not available in this browser."); return; }
      renderer.setPixelRatio(Math.min(devicePixelRatio || 1, 1.75)); renderer.setSize(w, h);
      el.appendChild(renderer.domElement);
      const cv = renderer.domElement as HTMLCanvasElement;
      cv.setAttribute("aria-hidden", "true");
      const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(55, w / h, 1, 20000);
      const add = {blending: THREE.CustomBlending, blendEquation: THREE.AddEquation, blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneFactor,
        blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor};
      const geo = new THREE.BufferGeometry();
      const live = new Float32Array(n * 3), disp = new Float32Array(n * 3), grow = new Float32Array(n);
      geo.setAttribute("position", new THREE.BufferAttribute(disp, 3));
      geo.setAttribute("agrow", new THREE.BufferAttribute(grow, 1));
      const cur: Styles = {color: new Float32Array(n * 3), size: new Float32Array(n), alpha: new Float32Array(n)};
      geo.setAttribute("acolor", new THREE.BufferAttribute(cur.color, 3));
      geo.setAttribute("asize", new THREE.BufferAttribute(cur.size, 1));
      geo.setAttribute("aalpha", new THREE.BufferAttribute(cur.alpha, 1));
      const scaleOf = (hh: number) => hh * 0.96 * SIZE_K;
      const mat = new THREE.ShaderMaterial({vertexShader: VERT, fragmentShader: FRAG, transparent: true, depthWrite: false, depthTest: false, ...add,
        uniforms: {scale: {value: scaleOf(h)}, time: {value: 0}, drift: {value: DRIFT}, dist: {value: 1500}, white: {value: 0.25}, paper: {value: 0}}});
      const points = new THREE.Points(geo, mat);
      points.frustumCulled = false; points.renderOrder = 5;
      const lineMat = (o: number) => new THREE.LineBasicMaterial({vertexColors: true, transparent: true, opacity: o, ...add, depthWrite: false, depthTest: false});
      // the floor: a perspective grid under the constellations, fading out toward its edges
      const floor = new THREE.LineSegments(new THREE.BufferGeometry(), lineMat(1));
      // close relatives (one line per pair), refilled when stars move
      const rel = new THREE.LineSegments(new THREE.BufferGeometry(), lineMat(1));
      const layer = (speed: number, order: number) => {
        const pts = new THREE.Points(new THREE.BufferGeometry(), new THREE.ShaderMaterial({vertexShader: FLOW_VERT, fragmentShader: FLOW_FRAG, transparent: true,
          depthWrite: false, depthTest: false, ...add, uniforms: {time: {value: 0}, scale: {value: scaleOf(h)}, speed: {value: speed}, gain: {value: 1}, share: {value: 1}, paper: {value: 0}}}));
        const line = new THREE.LineSegments(new THREE.BufferGeometry(), lineMat(1));
        pts.frustumCulled = line.frustumCulled = false; pts.renderOrder = order + 1; line.renderOrder = order;
        scene.add(line, pts);
        return {pts, line, flow: null as null | ReturnType<typeof makeFlow>};
      };
      for (const o of [floor, rel]) o.frustumCulled = false;
      floor.renderOrder = 0; rel.renderOrder = 2;
      scene.add(floor, rel, points);
      // slow comets: about one pass along an arc every six to ten seconds
      const HUBL = layer(0.1, 3), NEAR = layer(0.16, 6), PATH = layer(0.13, 8);
      /** Paper (light themes) blends normally over the off-white canvas; night adds light over the dark one. */
      const setMode = (paper: boolean) => {
        for (const m of [mat, floor.material, rel.material, ...[HUBL, NEAR, PATH].flatMap(Lr => [Lr.pts.material, Lr.line.material])]) {
          if (paper) m.blending = THREE.NormalBlending; else Object.assign(m, add);
          if (m.uniforms?.paper) m.uniforms.paper.value = paper ? 1 : 0;
          m.needsUpdate = true;
        }
      };
      const cam: Cam = {theta: Math.PI / 2, phi: 1.08, r: 1500, tx: 0, ty: 0, tz: 0};
      const W = world.current = {
        THREE, renderer, camera, scene, geo, mat, cur, tgt: null as Styles | null, animating: false, cam, floor, rel, HUBL, NEAR, PATH,
        live, disp, grow, cm: null as Cosmos | null, unfold: new Float32Array(0), angle: 0, morph: null as Morph | null, morphT0: 0, morphMs: MORPH_MS,
        fly: null as null | {t0: number; dur: number; a: Cam; b: Cam}, lastInput: -1e9, dirty: true, moved: true, time: 0,
        hover: -1, hoverN: null as Neighbourhood | null, focusN: null as Neighbourhood | null, pathSet: null as Set<number> | null,
        hubShown: -1, hubT0: performance.now(), hubIdx: 0, homeR: 0,
        frames: 0, fpsT: performance.now(), last: performance.now(), mvp: new THREE.Matrix4(), v: new THREE.Vector3(),
        setMode, restyle: () => {}, buildFloor: () => {}, buildRel: () => {}, buildHub: (_h: number) => {}, buildNear: () => {}, buildPath: () => {}, refill: () => {},
        clearLabels: () => {}, flyTo: (_b: Cam, _d?: number) => {}, dispose: () => {},
      };
      W.flyTo = (b: Cam, dur = 1300) => {
        const a = {...cam};
        while (b.theta - a.theta > Math.PI) a.theta += 2 * Math.PI;
        while (a.theta - b.theta > Math.PI) a.theta -= 2 * Math.PI;
        if (reducedMotion()) { Object.assign(cam, b); W.fly = null; } else W.fly = {t0: performance.now(), dur, a, b};
        stage.current?.setAttribute("data-fly", reducedMotion() ? "0" : "1");
        W.dirty = true;
      };
      const setFlow = (Lr: typeof HUBL, f: ReturnType<typeof makeFlow> | null) => {
        Lr.pts.geometry.dispose(); Lr.line.geometry.dispose();
        Lr.flow = f;
        Lr.pts.geometry = f ? f.pg : new THREE.BufferGeometry(); Lr.line.geometry = f ? f.lg : new THREE.BufferGeometry();
        if (f) f.refill(disp);
        W.dirty = true;
      };
      const colOf = (i: number) => { const c = ctx.current.base.color; return [c[i * 3], c[i * 3 + 1], c[i * 3 + 2]]; };
      W.buildFloor = () => {
        // a faint grid (grey on paper, the accent at night), fading out toward its edges
        const sp = ctx.current.space, cm = W.cm as Cosmos, R = cm.radius * 1.25, steps = 14, acc = rgb01(sp.grid), p: number[] = [], c: number[] = [];
        const peak = sp.mode === "paper" ? 0.32 : 0.26;
        for (let k = 0; k <= steps; k++) {
          const u = -R + (2 * R * k) / steps;
          for (const [a, b] of [[[u, -R], [u, R]], [[-R, u], [R, u]]]) {
            const segs = 12;
            for (let s = 0; s < segs; s++) for (const t of [s / segs, (s + 1) / segs]) {
              const x = a[0] + (b[0] - a[0]) * t, z = a[1] + (b[1] - a[1]) * t, f = Math.max(0, 1 - Math.hypot(x, z) / (R * 1.05)) ** 1.3 * peak;
              p.push(x, FLOOR_Y, z); c.push(acc[0], acc[1], acc[2], f);
            }
          }
        }
        floor.geometry.dispose(); floor.geometry = new THREE.BufferGeometry();
        floor.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(p), 3));
        floor.geometry.setAttribute("color", new THREE.BufferAttribute(new Float32Array(c), 4));
      };
      const refillRel = () => {
        const cm = W.cm as Cosmos, p = rel.geometry.attributes.position?.array as Float32Array | undefined;
        if (!p) return;
        cm.relatives.forEach(([a, b], k) => { for (let d = 0; d < 3; d++) { p[k * 6 + d] = disp[a * 3 + d]; p[k * 6 + 3 + d] = disp[b * 3 + d]; } });
        rel.geometry.attributes.position.needsUpdate = true;
      };
      W.buildRel = () => {
        const cm = W.cm as Cosmos, m = cm.relatives.length, c = new Float32Array(m * 8), la = ctx.current.space.mode === "paper" ? 0.34 : 0.3;
        cm.relatives.forEach(([a, b], k) => { const ca = colOf(a), cb = colOf(b); for (let d = 0; d < 3; d++) { c[k * 8 + d] = ca[d]; c[k * 8 + 4 + d] = cb[d]; } c[k * 8 + 3] = c[k * 8 + 7] = la; });
        rel.geometry.dispose(); rel.geometry = new THREE.BufferGeometry();
        rel.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(m * 6), 3));
        rel.geometry.setAttribute("color", new THREE.BufferAttribute(c, 4));
        refillRel();
      };
      // the arcs on show: at rest (-1) a share of every cluster's strategies fanning out of the core to their books; for one
      // strategy, its arc to its book; for one indicator (layer on), its arcs to the strategies that use it
      W.buildHub = (hIdx: number) => {
        W.hubShown = hIdx;
        const cm = W.cm as Cosmos;
        // one item's fan: an even sample of at most FAN_MAX arcs (a busy indicator reaches over a thousand strategies; its
        // label gives the count), so the arcs spread as a veil instead of merging into one solid ribbon
        const pairs: [number, number][] = hIdx === -1 ? cm.rest : hIdx >= 0 ? sample(cm.fan.get(hIdx) || [], FAN_MAX).map(j => [hIdx, j] as [number, number]) : [];
        const one = hIdx >= 0, paper = ctx.current.space.mode === "paper";
        // at rest: hairlines at low opacity, comets on a very few of them; one item: its own arcs, clearer, all flowing
        // a big fan stays a veil, not a ribbon: the line alpha falls with the number of arcs drawn
        const rl = paper ? 0.1 : 0.065, ol = Math.min(0.34, (paper ? 1.0 : 1.3) / Math.sqrt(Math.max(1, pairs.length)));
        setFlow(HUBL, pairs.length ? makeFlow(THREE, pairs.map(([a, b]) => ({a, b, size: one ? 3.4 : 2.6, alpha: one ? 0.7 : 0.6, line: one ? ol : rl, ca: colOf(a), cb: colOf(b)})), 22, 0.3) : null);
        HUBL.pts.material.uniforms.share.value = one ? Math.min(1, 24 / pairs.length) : 0.05;
      };
      // a star's (or any node's) own links: its building blocks as arcs into it, or its pack links
      W.buildNear = () => {
        const cm = W.cm as Cosmos, specs: FlowSpec[] = [];
        for (const [i, N, k] of [[ctx.current.focus, W.focusN, 1], [W.hover, W.hoverN, 0.8]] as const) {
          if (i < 0) continue;
          // lines thin out as a fan grows, so a busy item shows a veil of arcs rather than a solid ribbon
          const veil = (m: number) => Math.min(0.4, 1.3 / Math.sqrt(Math.max(1, m))) * k;
          if (cm.vis[i] === VIS_STAR) { const f = cm.fan.get(i) || []; for (const m of f) specs.push({a: m, b: i, size: 3.6, alpha: 0.8 * k, line: veil(f.length), ca: colOf(m), cb: colOf(i)}); }
          else if (cm.vis[i] === VIS_CORE || cm.vis[i] === VIS_IND) { const f = sample(cm.fan.get(i) || [], FAN_MAX); for (const j of f) specs.push({a: i, b: j, size: 3.6, alpha: 0.8 * k, line: veil(f.length), ca: colOf(i), cb: colOf(j)}); }
          else if (N) for (const [a, b] of N.edges.slice(0, 300)) specs.push({a, b, size: 3.2, alpha: 0.65 * k, line: 0.32 * k, ca: colOf(a), cb: colOf(b)});
        }
        setFlow(NEAR, specs.length ? makeFlow(THREE, specs, 20, 0.3) : null);
        NEAR.pts.material.uniforms.share.value = Math.min(1, 40 / Math.max(1, specs.length));
      };
      W.buildPath = () => {
        const p = ctx.current.path, pc = rgb01(ctx.current.space.path);
        setFlow(PATH, p && p.length > 1 ? makeFlow(THREE, p.slice(1).map((b, k) => ({a: p[k], b, size: 6, alpha: 1, line: 0.85, ca: pc, cb: pc})), 40, 0.25) : null);
      };
      W.refill = () => { for (const Lr of [HUBL, NEAR, PATH]) if (Lr.flow) Lr.flow.refill(disp); refillRel(); };

      // target styles: base (lens, filter, hidden kinds), then highlight (focus ∪ hover ∪ path ∪ chosen hub item)
      W.restyle = () => {
        const {base: b, focus: f, cluster: ck, cosmos: cm, hubSel: hs} = ctx.current;
        let a0 = b.alpha;
        if (ck >= 0) { a0 = b.alpha.slice(); for (let i = 0; i < n; i++) if (cm.vis[i] === VIS_STAR && cm.clusterOf[i] !== ck) a0[i] *= 0.35; }
        let lit: Set<number> | null = null;
        const hubLit = hs >= 0 ? new Set([hs, ...(cm.fan.get(hs) || [])]) : null;
        const nearLit = (i: number, N: Neighbourhood | null) => (i < 0 ? null : cm.vis[i] !== VIS_HIDDEN ? new Set([i, ...(cm.fan.get(i) || [])]) : N?.lit ?? null);
        for (const s of [nearLit(f, W.focusN), nearLit(W.hover, W.hoverN), W.pathSet, hubLit]) if (s) { lit ??= new Set(); for (const i of s) lit.add(i); }
        const alpha = highlightAlpha(a0, lit, 0.22, 0.6);
        if (f >= 0) alpha[f] = Math.max(alpha[f], 0.95);
        const size = b.size.slice();
        if (f >= 0) size[f] = Math.max(size[f] * 1.6, 14);
        if (W.hover >= 0) size[W.hover] = Math.max(size[W.hover] * 1.35, 9);
        W.tgt = {color: b.color, size, alpha};
        if (!W.animating && !cur.size.some(v => v > 0)) { cur.color.set(b.color); cur.size.set(size); cur.alpha.set(alpha); geo.attributes.acolor.needsUpdate = geo.attributes.asize.needsUpdate = geo.attributes.aalpha.needsUpdate = true; }
        W.animating = true; W.dirty = true;
        const busy = !!(lit && !hubLit) || f >= 0;
        HUBL.pts.material.uniforms.gain.value = busy ? 0.3 : 1; HUBL.line.material.opacity = busy ? 0.35 : 1;
        rel.material.opacity = lit ? 0.4 : 1;
      };

      const place = () => {
        const {theta, phi, r, tx, ty, tz} = cam;
        camera.position.set(tx + r * Math.sin(phi) * Math.cos(theta), ty + r * Math.cos(phi), tz + r * Math.sin(phi) * Math.sin(theta));
        camera.lookAt(tx, ty, tz);
        camera.updateMatrixWorld();
        mat.uniforms.dist.value = r;
      };

      // ---- names: cluster tags (always on), the hub item on show, star names as the camera comes closer
      const labelLayer = labels.current!;
      const pool = new Map<number, HTMLElement>(), since = new Map<number, number>();
      const pp = [0, 0, 0];
      const proj = (x: number, y: number, z: number) => {
        W.v.set(x, y, z).applyMatrix4(camera.matrixWorldInverse);
        const depth = -W.v.z;
        W.v.applyMatrix4(camera.projectionMatrix);
        pp[0] = (W.v.x + 1) / 2 * cv.clientWidth; pp[1] = (1 - W.v.y) / 2 * cv.clientHeight; pp[2] = depth;
        return depth > 2;
      };
      /** "Turtle Rules · 6 variants · Way of the Turtle" for a strategy; "412 strategies built on it" for an indicator. */
      const describe = (i: number) => {
        const {ix: g, cosmos: cm} = ctx.current, x = g.g.nodes[i];
        if (x.kind === "method") { const b = cm.fan.get(i)?.[0]; const nv = g.adj[i].filter(j => g.g.nodes[j].kind === "strategy").length;
          return `${nv.toLocaleString("en-IN")} variant${nv === 1 ? "" : "s"}${b !== undefined ? " · " + labelText(g.g.nodes[b].label, 34) : ""}`; }
        if (cm.vis[i] === VIS_IND) return `${(cm.fan.get(i)?.length ?? 0).toLocaleString("en-IN")} strategies built on it`;
        return "";
      };
      const drawLabels = (now: number) => {
        const {ix: g, focus: f, path: pth, imp: im, cosmos: cm, cluster: ck, pal: P} = ctx.current, vw = cv.clientWidth, vh = cv.clientHeight;
        const scale = mat.uniforms.scale.value, phone = vw < 560;
        const cands: LabelCand[] = [], cls = new Map<number, string>(), extra = new Map<number, string>();
        const strong = (i: number, c: string) => { if (i >= 0 && (!cls.has(i) || cls.get(i) === "near")) cls.set(i, c); };
        strong(f, "on"); strong(W.hover, "on");
        if (pth) pth.forEach((i, k) => strong(i, k === 0 || k === pth.length - 1 ? "on path" : "path"));
        if (W.hubShown >= 0 && !W.morph) { strong(W.hubShown, "hub"); extra.set(W.hubShown, describe(W.hubShown)); }
        for (const i of [f, W.hover]) if (i >= 0 && cm.vis[i] === VIS_STAR) for (const m of (cm.fan.get(i) || []).slice(0, 5)) strong(m, "near");
        if (W.focusN && f >= 0 && cm.vis[f] !== VIS_STAR) [...W.focusN.lit].filter(i => cm.vis[i] !== VIS_HIDDEN && i !== f).sort((a, b) => im[b] - im[a]).slice(0, 6).forEach(i => strong(i, "near"));
        const landed = !W.morph, lit = !!(W.focusN || W.hoverN || W.pathSet);
        // book names wait until the camera comes in (or a cluster is unfolded): at the overview only the cluster tags read
        const zoomed = W.homeR > 0 && cam.r < W.homeR * 0.72;
        const TAG = 1e5;
        // cluster tags: always on, biggest first, never on top of each other
        if (landed) cm.clusters.forEach((c, k) => {
          if (ck >= 0 && k !== ck) return; // inside a cluster, only its own name
          const p = turnPoint([c.c[0], c.c[1] + c.r * (k === ck ? UNFOLD : 1) * 0.62 + 6, c.c[2]], W.angle);
          if (!proj(p[0], p[1], p[2])) return;
          const text = labelText(c.label.toUpperCase(), phone ? 20 : 30), wdt = labelWidth(text, 11) + 34;
          cands.push({key: n + k, x: pp[0] + wdt / 2 - 18, y: pp[1], w: wdt, h: 20, pri: TAG + c.stars.length + (k === ck ? 1e6 : 0), strong: k === ck || cm.clusters.length <= 30});
        });
        for (let i = 0; i < n; i++) {
          const st = cls.get(i);
          if (!st && (!landed || (cm.vis[i] !== VIS_STAR && cm.vis[i] !== VIS_IND))) continue;
          if (!proj(disp[i * 3], disp[i * 3 + 1], disp[i * 3 + 2])) continue;
          if (!st && (pp[0] < 0 || pp[0] > vw || pp[1] < 0 || pp[1] > vh)) continue;
          const rad = (cur.size[i] * scale) / pp[2] * 0.25;
          const inFocus = ck >= 0 && cm.clusterOf[i] === ck;
          if (!st && !inFocus && (!zoomed || rad < (phone ? 7 : 5.2))) continue;
          if (!st && cur.alpha[i] < 0.2) continue;
          let pri = rad * LABEL_WEIGHT[g.g.nodes[i].kind] * (1 + 0.1 * Math.log1p(im[i]));
          if (inFocus) pri *= 3;
          if (since.has(i)) pri *= 1.3;
          const px = st === "on" || st === "on path" || st === "hub" ? 13 : 11.5;
          const text = labelText(g.g.nodes[i].label, st ? 40 : 26) + (extra.has(i) ? ` · ${extra.get(i)}` : "");
          cands.push({key: i, x: pp[0], y: pp[1] - Math.min(14, rad * 0.7) - 2, w: labelWidth(text, px), h: px + 4, pri: st ? 2e6 : pri, strong: !!st});
          if (!cls.has(i)) cls.set(i, "s");
        }
        // keep the floating controls (top) and the legend (bottom) clear of passing names; chosen names always show
        const top = innerWidth <= 720 ? 130 : innerWidth <= 1240 ? 100 : 58, foot = 34;
        const shown = cullLabels(cands.filter(c => c.strong && c.key < n || (c.y - c.h > top && c.y < vh - foot)), phone ? 40 : 130, vw, vh);
        const keep = new Set<number>();
        shown.forEach((c, rank) => {
          keep.add(c.key);
          let d = pool.get(c.key);
          const isTag = c.key >= n;
          if (!d) {
            if (isTag) {
              const k = c.key - n, C = cm.clusters[k], b = document.createElement("button");
              b.type = "button"; b.dataset.k = String(k);
              b.textContent = labelText(C.label.toUpperCase(), phone ? 20 : 30);
              const em = document.createElement("em"); em.textContent = C.stars.length.toLocaleString("en-IN"); b.appendChild(em);
              b.style.setProperty("--tint", css(P[k % P.length]));
              b.title = `${C.label}: ${C.stars.length.toLocaleString("en-IN")} ${C.layer ? C.label.toLowerCase() : "books"}. Click to unfold.`;
              d = b;
            } else d = document.createElement("div");
            labelLayer.appendChild(d); pool.set(c.key, d);
          }
          if (!isTag) {
            const t = extra.has(c.key) ? `${labelText(g.g.nodes[c.key].label, 40)} · ${extra.get(c.key)}` : labelText(g.g.nodes[c.key].label, c.strong ? 40 : 26);
            if (d.textContent !== t) d.textContent = t;
          }
          if (!since.has(c.key)) since.set(c.key, now + (c.strong ? 0 : Math.min(700, rank * 6)));
          const cn = isTag ? `kg-tag${c.key - n === ck ? " on" : ck >= 0 ? " away" : ""}${cm.clusters[c.key - n].stars.length < 3 ? " minor" : ""}` : `kg-label ${cls.get(c.key) || "s"}${lit && !c.strong ? " dim" : ""}`;
          const tf = isTag ? `translate(${Math.round(c.x - c.w / 2 + 18)}px, ${Math.round(c.y)}px) translate(0, -100%)` : `translate(${Math.round(c.x)}px, ${Math.round(c.y)}px) translate(-50%, -100%)`;
          const fresh = Math.max(0, Math.min(1, (now - since.get(c.key)!) / 380));
          const ops = (Math.round(fresh * 20) / 20).toString();
          if (d.className !== cn) d.className = cn;
          if (d.style.transform !== tf) d.style.transform = tf;
          if (d.style.opacity !== ops) d.style.opacity = ops;
          if (d.hidden) d.hidden = false;
        });
        for (const [k, d] of pool) if (!keep.has(k)) {
          since.delete(k);
          if (pool.size > 400) { d.remove(); pool.delete(k); } else if (!d.hidden) d.hidden = true;
        }
      };
      W.clearLabels = () => { for (const d of pool.values()) d.remove(); pool.clear(); since.clear(); };
      const onTag = (e: MouseEvent) => {
        const b = (e.target as HTMLElement).closest?.("button.kg-tag") as HTMLElement | null;
        if (!b) return;
        const k = +b.dataset.k!;
        onClusterRef.current(ctx.current.cluster === k ? -1 : k);
      };
      labelLayer.addEventListener("click", onTag);

      const loop = (now: number) => {
        raf = requestAnimationFrame(loop);
        hoverTick();
        const dt = Math.min(64, now - W.last), rm = reducedMotion();
        W.last = now;
        let dirty = W.dirty, moved = W.moved;
        W.dirty = false; W.moved = false;
        const cm = W.cm as Cosmos | null;
        if (!cm) return;
        if (W.morph) {
          const t = rm ? 1 : (now - W.morphT0) / W.morphMs;
          if (morphFrame(W.morph, Math.min(1, t), live, grow)) { W.morph = null; stage.current?.setAttribute("data-morph", "0"); }
          geo.attributes.agrow.needsUpdate = true;
          moved = true;
        }
        const {cluster: ck, focus: f, rotate: rot, hubSel: hs} = ctx.current;
        const idle = !rm && f < 0 && W.hover < 0 && !W.pathSet && !W.fly && now - W.lastInput > 1500;
        if (idle && rot && ck < 0) { W.angle += (dt / 1000) * SPIN; moved = true; }
        for (let k = 0; k < W.unfold.length; k++) {
          const target = k === ck ? UNFOLD : 1, d = target - W.unfold[k];
          if (Math.abs(d) > 1e-3) { W.unfold[k] = rm ? target : W.unfold[k] + d * (1 - Math.exp(-dt / 240)); moved = true; }
          else if (d) { W.unfold[k] = target; moved = true; }
        }
        if (moved) {
          cosmosDisplay(live, cm, W.unfold, W.angle, disp);
          floor.rotation.y = -W.angle;
          geo.attributes.position.needsUpdate = true;
          W.refill();
          dirty = true;
        }
        // arcs on show: a chosen strategy (strip) or the pointed-at core / indicator; with the indicator layer on, its busiest
        // indicators take turns while nothing is chosen; otherwise the resting fan out of the core
        const own = (i: number) => i >= 0 && (cm.vis[i] === VIS_CORE || cm.vis[i] === VIS_IND);
        const want = hs >= 0 ? hs : own(f) ? f : own(W.hover) ? W.hover : -2;
        if (want !== -2) { if (W.hubShown !== want) W.buildHub(want); }
        else if (!W.morph && cm.indicators) {
          const top = cm.clusters.filter(c => c.layer).flatMap(c => c.stars).sort((a, b) => (cm.fan.get(b)?.length ?? 0) - (cm.fan.get(a)?.length ?? 0)).slice(0, 8);
          if (W.hubShown < 0 || !top.includes(W.hubShown) || (!rm && idle && now - W.hubT0 > HUB_CYCLE_MS)) {
            if (top.includes(W.hubShown)) W.hubIdx = (W.hubIdx + 1) % top.length;
            W.hubT0 = now; W.buildHub(top[W.hubIdx % top.length] ?? -1);
          }
        } else if (!W.morph && W.hubShown !== -1) W.buildHub(-1);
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
          if (k >= 1) { W.fly = null; stage.current?.setAttribute("data-fly", "0"); }
          dirty = true;
        }
        if (!rm) {
          W.time += dt / 1000; mat.uniforms.time.value = W.time;
          for (const Lr of [HUBL, NEAR, PATH]) Lr.pts.material.uniforms.time.value = W.time;
          dirty = true;
        }
        mat.uniforms.drift.value = rm ? 0 : DRIFT;
        if (!dirty) return;
        place();
        renderer.render(scene, camera);
        drawLabels(now);
        W.frames++;
        if (now - W.fpsT > 1000) { stage.current?.setAttribute("data-fps", String(Math.round((W.frames * 1000) / (now - W.fpsT)))); W.frames = 0; W.fpsT = now; }
      };

      // ---- picking: nearest visible point within its glow radius
      const pick = (cx: number, cy: number) => {
        const r = cv.getBoundingClientRect(), mx = cx - r.left, my = cy - r.top;
        W.mvp.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
        const e = W.mvp.elements, scale = mat.uniforms.scale.value;
        let best = -1, bs = Infinity;
        for (let i = 0; i < n; i++) {
          if (cur.alpha[i] < 0.06) continue;
          const x = disp[i * 3], y = disp[i * 3 + 1], z = disp[i * 3 + 2];
          const cw = e[3] * x + e[7] * y + e[11] * z + e[15];
          if (cw < 2) continue;
          const sx = ((e[0] * x + e[4] * y + e[8] * z + e[12]) / cw + 1) / 2 * r.width, sy = (1 - (e[1] * x + e[5] * y + e[9] * z + e[13]) / cw) / 2 * r.height;
          const dx = sx - mx, dy = sy - my, d2 = dx * dx + dy * dy, rad = Math.max(7, Math.min(36, (cur.size[i] * scale) / cw * 0.22));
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
            const {ix: g, market: m, imp: im, cosmos: cm} = ctx.current, x = g.g.nodes[i], r = stage.current!.getBoundingClientRect();
            t.innerHTML = "";
            const b = document.createElement("b"), k = document.createElement("span"), l = document.createElement("em");
            b.textContent = x.label; k.textContent = x.kind === "method" ? "Strategy" : x.kind === "strategy" ? "Variant" : KIND_LABEL[x.kind];
            l.textContent = describe(i) || keyLine(g, i, m, im);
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
        W.restyle(); W.buildNear();
      };

      // ---- input: drag turns, right-drag (or shift-drag) moves, two fingers or the wheel zoom, tap/click selects
      const pts = new Map<number, {x: number; y: number}>();
      let start: {x: number; y: number; theta: number; phi: number; dist: number; r: number; tx: number; tz: number; pan: boolean} | null = null, dragged = false, hoverReq: [number, number] | null = null;
      const touch = () => { W.lastInput = performance.now(); W.fly = null; };
      const onDown = (e: PointerEvent) => {
        pts.set(e.pointerId, {x: e.clientX, y: e.clientY}); cv.setPointerCapture(e.pointerId); touch();
        const ps = [...pts.values()];
        start = {x: e.clientX, y: e.clientY, theta: cam.theta, phi: cam.phi, r: cam.r, tx: cam.tx, tz: cam.tz, pan: e.button === 2 || e.shiftKey,
          dist: ps.length > 1 ? Math.hypot(ps[0].x - ps[1].x, ps[0].y - ps[1].y) : 0};
        dragged = ps.length > 1;
      };
      const onMove = (e: PointerEvent) => {
        if (!pts.has(e.pointerId)) { if (e.pointerType === "mouse") hoverReq = [e.clientX, e.clientY]; return; }
        pts.set(e.pointerId, {x: e.clientX, y: e.clientY});
        if (!start) return;
        touch();
        const ps = [...pts.values()];
        if (ps.length > 1 && start.dist) {
          const d = Math.hypot(ps[0].x - ps[1].x, ps[0].y - ps[1].y);
          cam.r = Math.min(9000, Math.max(60, start.r * (start.dist / Math.max(1, d))));
        } else {
          const dx = e.clientX - start.x, dy = e.clientY - start.y;
          if (Math.abs(dx) + Math.abs(dy) > 4) dragged = true;
          if (dragged && start.pan) {
            const k = cam.r / cv.clientHeight, s = Math.sin(cam.theta), c = Math.cos(cam.theta);
            cam.tx = start.tx - (dx * s - dy * c) * k * 1.1; cam.tz = start.tz + (dx * c + dy * s) * k * 1.1;
          } else if (dragged) { cam.theta = start.theta + dx * 0.004; cam.phi = Math.min(1.45, Math.max(0.25, start.phi - dy * 0.004)); }
          if (dragged && W.hover >= 0) setHover(-1);
        }
        W.dirty = true;
      };
      const onUp = (e: PointerEvent) => {
        const had = pts.delete(e.pointerId);
        if (had && !dragged && pts.size === 0) {
          const i = pick(e.clientX, e.clientY);
          if (e.pointerType !== "mouse") { setHover(i, e.clientX, e.clientY); if (tip.current) tip.current.hidden = true; }
          if (i >= 0) onSelectRef.current(ix.g.nodes[i].id);
          else if (ctx.current.focus >= 0) onSelectRef.current("");
        }
        if (pts.size === 0) start = null;
        else { const p0 = [...pts.values()][0]; start = {x: p0.x, y: p0.y, theta: cam.theta, phi: cam.phi, r: cam.r, tx: cam.tx, tz: cam.tz, pan: false, dist: 0}; }
      };
      const onLeave = (e?: PointerEvent) => { if (e && e.pointerType !== "mouse") return; hoverReq = null; if (W.hover >= 0 || !tip.current?.hidden) setHover(-1); };
      const onDocMove = (e: PointerEvent) => { if (e.pointerType === "mouse" && e.target !== cv && (W.hover >= 0 || !tip.current?.hidden)) onLeave(); };
      document.addEventListener("pointermove", onDocMove, {passive: true});
      const onWheel = (e: WheelEvent) => { e.preventDefault(); touch(); cam.r = Math.min(9000, Math.max(60, cam.r * Math.exp(e.deltaY * 0.0012))); W.dirty = true; };
      const onMenu = (e: Event) => e.preventDefault();
      cv.addEventListener("pointerdown", onDown); cv.addEventListener("pointermove", onMove); cv.addEventListener("pointerup", onUp);
      cv.addEventListener("pointercancel", onUp); cv.addEventListener("pointerleave", onLeave); cv.addEventListener("wheel", onWheel, {passive: false});
      cv.addEventListener("contextmenu", onMenu);
      const hoverTick = () => {
        if (hoverReq && !start) { const [x, y] = hoverReq; hoverReq = null; setHover(pick(x, y), x, y); }
        if (W.hover >= 0) W.lastInput = performance.now();
      };
      raf = requestAnimationFrame(loop);

      const resize = () => {
        const w2 = el.clientWidth, h2 = el.clientHeight;
        if (!w2 || !h2) return;
        renderer.setSize(w2, h2); camera.aspect = w2 / h2; camera.updateProjectionMatrix();
        mat.uniforms.scale.value = scaleOf(h2);
        for (const Lr of [HUBL, NEAR, PATH]) Lr.pts.material.uniforms.scale.value = scaleOf(h2);
        W.dirty = true;
      };
      const ro = new ResizeObserver(resize); ro.observe(el);
      W.dispose = () => {
        ro.disconnect();
        cv.removeEventListener("pointerdown", onDown); cv.removeEventListener("pointermove", onMove); cv.removeEventListener("pointerup", onUp);
        cv.removeEventListener("pointercancel", onUp); cv.removeEventListener("pointerleave", onLeave); cv.removeEventListener("wheel", onWheel);
        cv.removeEventListener("contextmenu", onMenu); labelLayer.removeEventListener("click", onTag);
        document.removeEventListener("pointermove", onDocMove);
        for (const o of [points, floor, rel, HUBL.pts, HUBL.line, NEAR.pts, NEAR.line, PATH.pts, PATH.line]) { o.geometry.dispose(); o.material.dispose(); }
        renderer.dispose(); cv.remove(); labelLayer.textContent = "";
      };
      setReady(true);
    }, (e: Error) => setError(e.message));
    return () => { alive = false; cancelAnimationFrame(raf); world.current?.dispose?.(); world.current = null; setReady(false); };
  }, [ix]);

  const home = () => { const W = world.current; if (!W?.cm) return null; const v = overview(W.cm, aspectOf(host.current)); W.homeR = v.r; return v; };

  // ---- cosmos (grouping / star kind): the first one flies out of the hub, later ones regroup in place
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) return;
    const first = !W.cm, prev = W.cm as Cosmos | null, rm = reducedMotion(), n = cosmos.vis.length;
    W.cm = cosmos; W.unfold = new Float32Array(cosmos.clusters.length).fill(1);
    W.clearLabels(); W.hubShown = -3; W.hubIdx = 0;
    if (first) {
      const e = entranceFrom(cosmos);
      W.morph = {from: e.from, to: cosmos.pos, delay: e.delay, enter: e.enter};
      W.morphMs = ENTRANCE_MS;
    } else {
      const from = W.live.slice(), enter = new Uint8Array(n), delay = new Float32Array(n);
      for (let i = 0; i < n; i++) {
        if (cosmos.vis[i] !== VIS_HIDDEN && prev!.vis[i] === VIS_HIDDEN) enter[i] = 1;
        delay[i] = cosmos.clusterOf[i] < 0 ? 0 : MORPH_STAGGER * Math.min(1, Math.sqrt(cosmos.clusterOf[i] / Math.max(1, cosmos.clusters.length)));
      }
      W.morph = {from, to: cosmos.pos, delay, enter};
      W.morphMs = MORPH_MS * 1.3;
    }
    W.morphT0 = performance.now();
    stage.current?.setAttribute("data-morph", "1");
    if (rm) { morphFrame(W.morph, 1, W.live, W.grow); W.morph = null; stage.current?.setAttribute("data-morph", "0"); }
    W.geo.attributes.agrow.needsUpdate = true; W.moved = true;
    W.setMode(ctx.current.space.mode === "paper");
    W.buildFloor(); W.buildRel(); W.restyle(); W.buildNear(); W.buildPath();
    const v = overview(cosmos, aspectOf(host.current));
    W.homeR = v.r;
    if (first && !rm) Object.assign(W.cam, {...v, r: v.r * 1.55, phi: v.phi - 0.3, theta: v.theta - 0.5});
    if (ctx.current.focus < 0 && ctx.current.cluster < 0) W.flyTo(v, first ? ENTRANCE_MS : 1300);
  }, [cosmos, ready]);

  // ---- cluster: glide in and unfold it, or back out to the whole map
  const lastCluster = useRef(-1);
  useEffect(() => {
    const W = world.current;
    if (!W || !ready || !W.cm) return;
    W.restyle();
    const prev = lastCluster.current;
    lastCluster.current = cluster;
    if (cluster >= 0 && cluster < W.cm.clusters.length) W.flyTo(clusterCam(W.cm, cluster, W.angle, aspectOf(host.current), W.cam.theta), 1400);
    else if (prev >= 0) { const v = home(); if (v) W.flyTo(v, 1400); }
    W.lastInput = performance.now();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [cluster, ready, cosmos]);

  useEffect(() => { const W = world.current; if (W && ready && W.cm) { W.restyle(); W.dirty = true; } }, [hubSel, ready]);
  useEffect(() => { const W = world.current; if (W && ready && W.cm) { const v = home(); if (v) W.flyTo(v, 1200); } }, [resetKey]); // eslint-disable-line react-hooks/exhaustive-deps

  // ---- lens / market / filter / theme
  useEffect(() => {
    const W = world.current;
    if (W && ready && W.cm) { W.mat.uniforms.white.value = lens === "kind" ? 0.25 : 0.08; W.restyle(); W.buildRel(); W.buildNear(); W.buildHub(W.hubShown); }
  }, [base, ready, lens]);
  useEffect(() => {
    const W = world.current;
    if (W && ready && W.cm) { W.setMode(space.mode === "paper"); W.buildFloor(); W.buildPath(); W.clearLabels(); W.dirty = true; }
  }, [space, pal, ready]);

  // ---- focus: its links stay lit; the camera glides to it when the focus itself changes
  const flownTo = useRef(-1);
  useEffect(() => {
    const W = world.current;
    if (!W || !ready || !W.cm) { flownTo.current = -1; return; }
    W.focusN = focus >= 0 ? neighbourhood(ix, focus, imp) : null;
    if (W.hover === focus) W.hoverN = null;
    W.restyle(); W.buildNear();
    const moved = flownTo.current !== focus;
    flownTo.current = focus;
    if (focus >= 0 && moved) {
      const k = ix.g.nodes[focus].kind, d = W.disp;
      W.flyTo({...W.cam, tx: d[focus * 3], ty: d[focus * 3 + 1], tz: d[focus * 3 + 2], r: Math.min(W.cam.r, focusDistance(k) * 1.6)});
      W.lastInput = performance.now();
    }
  }, [focus, ready, ix, imp, cosmos]);

  // ---- path: one bright arc chain and a frame that shows the whole route
  useEffect(() => {
    const W = world.current;
    if (!W || !ready || !W.cm) return;
    const nodes = path && path.length > 1 ? path : [];
    W.pathSet = nodes.length ? new Set(nodes) : null;
    W.buildPath(); W.restyle();
    if (nodes.length) {
      const d = W.disp, c = [0, 0, 0];
      for (const i of nodes) for (let k = 0; k < 3; k++) c[k] += d[i * 3 + k] / nodes.length;
      let rad = 0;
      for (const i of nodes) rad = Math.max(rad, Math.hypot(d[i * 3] - c[0], d[i * 3 + 2] - c[2]));
      W.flyTo({...W.cam, tx: c[0], ty: c[1], tz: c[2], r: Math.max(320, rad * 2.8)}, 1300); W.lastInput = performance.now();
    }
  }, [path, ready, cosmos]);

  const zoom = (f: number) => { const W = world.current; if (W) { W.cam.r = Math.min(9000, Math.max(60, W.cam.r * f)); W.fly = null; W.lastInput = performance.now(); W.dirty = true; } };
  const turn = (dt: number, dp = 0) => { const W = world.current; if (W) { W.cam.theta += dt; W.cam.phi = Math.min(1.45, Math.max(0.25, W.cam.phi + dp)); W.lastInput = performance.now(); W.dirty = true; } };
  const stageStyle = {
    "--sp-deep": css(space.deep), "--sp-mid": css(space.mid), "--sp-text": css(space.text), "--sp-accent": css(space.accent), "--sp-path": css(space.path),
    "--sp-grid": css(space.grid), "--sp-halo": css(space.halo), ...vars,
  } as CSSProperties;
  return (
    <div className="kg-stage" ref={stage} style={stageStyle} data-ready={ready ? "1" : "0"} data-cluster={cluster} data-stage={space.mode}>
      <div className="kg-space" ref={host} tabIndex={0} role="application"
        aria-label="Graph cosmos: clusters of books around a core of strategies. Arrow keys turn, plus and minus zoom, slash searches; cluster names are buttons."
        onKeyDown={e => {
          const m: Record<string, () => void> = {ArrowLeft: () => turn(-0.08), ArrowRight: () => turn(0.08), ArrowUp: () => turn(0, -0.06), ArrowDown: () => turn(0, 0.06),
            "+": () => zoom(0.85), "=": () => zoom(0.85), "-": () => zoom(1.18), "0": () => { const W = world.current, v = home(); if (W && v) W.flyTo(v, 1200); }};
          if (m[e.key]) { e.preventDefault(); m[e.key](); }
        }}>
        <div className="kg-labels" ref={labels} />
        <div className="kg-tip" ref={tip} hidden aria-hidden="true" />
        {!ready && !error && <div className="kg-loading" role="status">Loading the cosmos…</div>}
        {error && <div className="kg-loading" role="alert"><b>3D unavailable.</b> {error} The 2D Explorer tab shows the same graph.</div>}
      </div>
      <p className="kg-ov kg-hint-pill" aria-hidden="true">Drag to turn · scroll to zoom · click a name to unfold · F full screen</p>
      <div className="kg-ov kg-legend2" aria-label="Legend">
        <span><i className="hb" />Strategy (method)</span>
        <span><i className="st" />Book</span>
        <span><i className="arc" />Published in</span>
        <span><i className="rl" />Close relatives</span>
        {cosmos.indicators && <span><i className="in" />Indicator</span>}
      </div>
      {children}
    </div>
  );
}
