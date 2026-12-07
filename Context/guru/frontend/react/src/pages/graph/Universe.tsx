import { useEffect, useMemo, useRef, useState, type CSSProperties, type ReactNode } from "react";
import type { Indexed, Lens, Market } from "../../services/graph/model";
import { css, ease, reducedMotion, type Styles, type Tokens } from "../../services/graph/visual";
import {
  bridge, cullLabels, ENTRANCE_MS, fitDistance, fitView, focusDistance, galaxyPalette, hash01, highlightAlpha, keyLine, LABEL_WEIGHT, labelText, labelWidth,
  mapPalette, morphFrame, MORPH_MS, MORPH_STAGGER, neighbourhood, spaceColors, universeStyles, type LabelCand, type Morph, type Neighbourhood, type View,
} from "../../services/graph/universe";
import { mix, type RGB } from "../../services/graph/model";
import {
  breath, cosmosDisplay, entranceFrom, FLOOR_Y, HUB_Y, linkLit, LINK_STRATEGY, turnPoint, UNFOLD,
  VIS_CORE, VIS_HIDDEN, VIS_HUB, VIS_IND, VIS_INNER, VIS_LEAF, VIS_STAR, type Cosmos,
} from "../../services/graph/cosmos";
import { KIND_LABEL } from "./parts";
import { Icon } from "./MapIcon";
import { loadThree, type Three } from "./three";

/* The map stage: a ring of strategies (methods) seen at a tilt, surrounded by radial bursts, one per guru or collection (or
   style), each a hub with its books and their variants, in its own colour. Every drawn link is a pack edge (cosmos.mapLinks),
   all of them in ONE LineSegments draw with per-vertex colour and alpha (additive at night, normal on paper); every dot is in
   ONE Points draw. At night faint star specks sit far behind and a dotted orbit guide traces where the big clusters ride.
   The map turns slowly and the clusters breathe; Pause stops both. Pointing at a dot dims the rest and lights its links
   (a hub lights its whole cluster); clicking opens its card. Cluster names are buttons that unfold the cluster.
   `live` is the layout (with the entrance / regrouping morph); `disp` is what is drawn (unfold, breathing, turn). */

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
  /** true: the tilted 3D view; false: the flat map seen from above */
  tilt3d?: boolean;
  /** extra buttons for the right-hand control stack (full screen, reset, pause, Light | Dark) */
  controls?: ReactNode;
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

/** Camera that frames the ring and the big clusters: tilted (3D) so the ring reads as an ellipse, or flat from above. The
 *  small pale bursts may run off the edges, as in a map. The picture sits a little right of centre, clear of the map card. */
export const TILT_PHI = 1.12, FLAT_PHI = 0.16;
function overview(cm: Cosmos, aspect: number, tilt = true): Cam {
  const pts: number[][] = [];
  for (const c of cm.clusters) if (c.major) for (let a = 0; a < 8; a++) { const q = (a / 8) * Math.PI * 2; pts.push([c.c[0] + Math.cos(q) * c.r * 0.8, c.c[1], c.c[2] + Math.sin(q) * c.r * 0.8]); }
  for (let a = 0; a < 8; a++) { const q = (a / 8) * Math.PI * 2; pts.push([Math.cos(q) * cm.hubR, HUB_Y, Math.sin(q) * cm.hubR]); }
  // the ring stays at the centre of the picture; the distance fits the big clusters around it
  const phone = aspect < 0.9, phi = tilt ? TILT_PHI : FLAT_PHI, t = [0, HUB_Y, 0];
  const v: Cam = {theta: Math.PI / 2, phi, r: fitDistance(pts, t, Math.PI / 2, phi, aspect, 55, phone ? 1.05 : 0.98), tx: t[0], ty: t[1], tz: t[2]};
  // a phone frames the ring and the nearer clusters a little closer; the outer bursts may run off the edges
  if (phone) v.r *= 0.8;
  else {
    // nudge the target left along the camera's right axis, so the picture moves right of the card
    const k = v.r * 0.04; v.tx -= Math.sin(v.theta) * k; v.tz += Math.cos(v.theta) * k;
  }
  return v;
}
function clusterCam(cm: Cosmos, k: number, angle: number, aspect: number, theta: number, tilt = true): Cam {
  const c = cm.clusters[k], p = turnPoint(c.c, angle), pts: number[][] = [];
  for (let a = 0; a < 12; a++) { const q = (a / 12) * Math.PI * 2; pts.push([p[0] + Math.cos(q) * c.r * UNFOLD, p[1], p[2] + Math.sin(q) * c.r * UNFOLD]); }
  const phi = tilt ? 1.0 : FLAT_PHI;
  return {theta, phi, r: Math.max(150, fitDistance(pts, p, theta, phi, aspect, 55, 0.66)), tx: p[0], ty: p[1], tz: p[2]};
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

const STAR_N = 1600;
/** Size (world units) and opacity of a drawn dot by what it is; big clusters read first. */
function dotLook(v: number, major: boolean): [number, number] {
  switch (v) {
    case VIS_HUB: return major ? [34, 1] : [10, 0.9];
    case VIS_STAR: return major ? [7, 0.95] : [4.6, 0.8];
    case VIS_LEAF: return major ? [3.9, 0.82] : [2.8, 0.6];
    case VIS_CORE: return [2.6, 0.5];
    case VIS_INNER: return [13, 1];
    default: return [0, 0];
  }
}

export default function Universe({ix, lens, market, mask, tokens, focus, path, cosmos, cluster, hubSel, rotate, resetKey, imp, onSelect, onCluster, vars, children, tilt3d = true, controls}: Props) {
  const stage = useRef<HTMLDivElement>(null), host = useRef<HTMLDivElement>(null), labels = useRef<HTMLDivElement>(null), tip = useRef<HTMLDivElement>(null);
  const [error, setError] = useState(""), [ready, setReady] = useState(false);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const world = useRef<any>(null);
  const onSelectRef = useRef(onSelect), onClusterRef = useRef(onCluster);
  onSelectRef.current = onSelect; onClusterRef.current = onCluster;
  const pal = useMemo(() => galaxyPalette(tokens), [tokens]);
  const mp = useMemo(() => mapPalette(tokens), [tokens]);
  /** A cluster's colour: its own hue for the big ones, a pale tint for the small ones. */
  const hueOf = useMemo(() => (k: number): RGB => { const c = cosmos.clusters[k], h = mp.hues[k % mp.hues.length]; return !c || c.major ? h : mp.pale(h); }, [cosmos, mp]);
  const base = useMemo(() => {
    const s = universeStyles(ix, lens, market, mask, tokens, imp, cosmos.clusterOf), kindLens = lens === "kind", night = tokens.dark;
    const set = (i: number, c: RGB) => { s.color[i * 3] = c[0] / 255; s.color[i * 3 + 1] = c[1] / 255; s.color[i * 3 + 2] = c[2] / 255; };
    for (let i = 0; i < cosmos.vis.length; i++) {
      const v = cosmos.vis[i], k = cosmos.clusterOf[i], C = k >= 0 ? cosmos.clusters[k] : null;
      if (v === VIS_HIDDEN) { s.alpha[i] = 0; continue; }
      if (v === VIS_IND) { s.size[i] *= 0.8; continue; }
      const [size, alpha] = dotLook(v, !C || C.major);
      // a very dense burst would add up to a white blob at night: its dots and spokes thin out with its size
      const thin = night && C && v !== VIS_HUB ? Math.min(1, Math.sqrt(320 / Math.max(1, C.stars.length + C.leaves.length))) : 1;
      s.size[i] = size; s.alpha[i] = alpha * thin * (mask[i] ? 1 : 0.14);
      if (v === VIS_CORE) set(i, mp.ring);
      else if (v === VIS_INNER) set(i, mp.inner);
      else if (kindLens && k >= 0) set(i, v === VIS_HUB && night ? mix(hueOf(k), [255, 255, 255], 0.3) : hueOf(k));
    }
    return s;
  }, [ix, lens, market, mask, tokens, imp, cosmos, mp, hueOf]);
  const space = useMemo(() => spaceColors(tokens), [tokens]);
  const ctx = useRef({ix, imp, market, base, focus, path, cosmos, cluster, hubSel, rotate, pal, space, tilt3d, hueOf, mp});
  ctx.current = {ix, imp, market, base, focus, path, cosmos, cluster, hubSel, rotate, pal, space, tilt3d, hueOf, mp};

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
      // every drawn link, one draw: positions follow the dots, colours carry the cluster hue and the highlight in alpha
      const rel = new THREE.LineSegments(new THREE.BufferGeometry(), lineMat(1));
      // night only: faint star specks far behind, and a dotted orbit guide where the big clusters ride (layout only, no data)
      const spec = new Float32Array(STAR_N * 3);
      for (let k = 0; k < STAR_N; k++) {
        const y = 1 - 2 * hash01(k, 61), s2 = Math.sqrt(1 - y * y), th = 2 * Math.PI * hash01(k, 62), R = 5200 + 3800 * hash01(k, 63);
        spec[k * 3] = Math.cos(th) * s2 * R; spec[k * 3 + 1] = y * R * 0.7; spec[k * 3 + 2] = Math.sin(th) * s2 * R;
      }
      const sg = new THREE.BufferGeometry(); sg.setAttribute("position", new THREE.BufferAttribute(spec, 3));
      const specks = new THREE.Points(sg, new THREE.PointsMaterial({color: 0xb8b8b0, size: 1.4, sizeAttenuation: false, transparent: true, opacity: 0.5, depthWrite: false, depthTest: false}));
      const orbitDots = new THREE.Points(new THREE.BufferGeometry(), new THREE.PointsMaterial({color: 0xffffff, size: 2.6, sizeAttenuation: false, transparent: true, opacity: 0.75, depthWrite: false, depthTest: false}));
      specks.frustumCulled = orbitDots.frustumCulled = false; specks.renderOrder = -1; orbitDots.renderOrder = 1;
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
      scene.add(specks, floor, rel, orbitDots, points);
      // slow comets: about one pass along an arc every six to ten seconds
      const HUBL = layer(0.1, 3), NEAR = layer(0.16, 6), PATH = layer(0.13, 8);
      /** Paper (light themes) blends normally over the off-white canvas; night adds light over the dark one. */
      const setMode = (paper: boolean) => {
        specks.visible = orbitDots.visible = !paper; floor.visible = paper;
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
        hubShown: -1, hubT0: performance.now(), hubIdx: 0, homeR: 0, litLinks: null as Set<number> | null, scale: new Float32Array(0),
        specks, orbitDots, buildOrbit: () => {}, paintLinks: () => {},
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
        const cm = W.cm as Cosmos, p = rel.geometry.attributes.position?.array as Float32Array | undefined, L = cm.links;
        if (!p) return;
        for (let l = 0; l < L.length; l++) { const j = L[l] * 3, o = l * 3; p[o] = disp[j]; p[o + 1] = disp[j + 1]; p[o + 2] = disp[j + 2]; }
        rel.geometry.attributes.position.needsUpdate = true;
      };
      W.buildRel = () => {
        const cm = W.cm as Cosmos, m = cm.linkKind.length;
        rel.geometry.dispose(); rel.geometry = new THREE.BufferGeometry();
        rel.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(m * 6), 3));
        rel.geometry.setAttribute("color", new THREE.BufferAttribute(new Float32Array(m * 8), 4));
        W.paintLinks(); refillRel();
      };
      /** Link colours: each link in its cluster's hue (the book end), faint at rest; lit links (hover, focus) bright and the
       *  rest pushed back; an unfolded cluster keeps its own links and lets the others recede. */
      W.paintLinks = () => {
        const cm = W.cm as Cosmos, col = rel.geometry.attributes.color?.array as Float32Array | undefined;
        if (!col) return;
        const {base: b, cluster: ck} = ctx.current, paper = ctx.current.space.mode === "paper", lit = W.litLinks, c = b.color, K = cm.linkKind, L = cm.links;
        const A = paper ? [0.2, 0.11, 0.045, 0.1] : [0.26, 0.15, 0.04, 0.13];
        // lit links stay legible without adding up to a white sheet when a whole cluster lights
        const on = (paper ? 0.55 : 0.5) * (lit ? Math.max(0.35, Math.min(1, Math.sqrt(120 / Math.max(1, lit.size)))) : 1);
        for (let l = 0; l < K.length; l++) {
          const x = L[l * 2], y = L[l * 2 + 1], ky = cm.clusterOf[y], k = ky >= 0 ? ky : cm.clusterOf[x], src = ky >= 0 ? y : x;
          const C = k >= 0 ? cm.clusters[k] : null;
          let a = A[K[l]] * (C && !C.major ? 0.55 : 1) * (C && !paper ? Math.min(1, Math.sqrt(320 / Math.max(1, C.stars.length + C.leaves.length))) : 1);
          if (lit) a = lit.has(l) ? on : a * 0.16;
          else if (ck >= 0) a = cm.clusterOf[x] === ck || ky === ck ? Math.min(0.5, a * 2.2) : a * 0.22;
          // a strategy's link fades in from the ring, so the centre stays a clean ellipse
          const a0 = K[l] === LINK_STRATEGY ? a * 0.35 : a;
          const o = l * 8;
          col[o] = c[src * 3]; col[o + 1] = c[src * 3 + 1]; col[o + 2] = c[src * 3 + 2]; col[o + 3] = a0;
          col[o + 4] = col[o]; col[o + 5] = col[o + 1]; col[o + 6] = col[o + 2]; col[o + 7] = a;
        }
        rel.geometry.attributes.color.needsUpdate = true;
        W.dirty = true;
      };
      // the orbit guide: a dotted arc from the biggest cluster most of the way round the ring (layout only)
      W.buildOrbit = () => {
        const cm = W.cm as Cosmos, c0 = cm.clusters.find(c => !c.layer);
        orbitDots.geometry.dispose(); orbitDots.geometry = new THREE.BufferGeometry();
        if (!c0) return;
        const a0 = Math.atan2(c0.c[2], c0.c[0]), r0 = Math.hypot(c0.c[0], c0.c[2]) - c0.r * 0.2, N = 110, p = new Float32Array(N * 3);
        for (let k = 0; k < N; k++) {
          const t = k / (N - 1), a = a0 + t * Math.PI * 0.8, rr = r0 + (cm.orbit * 1.08 - r0) * t;
          p[k * 3] = Math.cos(a) * rr; p[k * 3 + 1] = c0.c[1] + (HUB_Y + cm.hubR * 0.25 - c0.c[1]) * t; p[k * 3 + 2] = Math.sin(a) * rr;
        }
        orbitDots.geometry.setAttribute("position", new THREE.BufferAttribute(p, 3));
        const h = ctx.current.hueOf(0);
        orbitDots.material.color.setRGB(h[0] / 255, h[1] / 255, h[2] / 255);
      };
      // the arcs on show: at rest (-1) a share of every cluster's strategies fanning out of the core to their books; for one
      // strategy, its arc to its book; for one indicator (layer on), its arcs to the strategies that use it
      W.buildHub = (hIdx: number) => {
        W.hubShown = hIdx;
        const cm = W.cm as Cosmos;
        // one item's fan: an even sample of at most FAN_MAX arcs (a busy indicator reaches over a thousand strategies; its
        // label gives the count), so the arcs spread as a veil instead of merging into one solid ribbon
        const pairs: [number, number][] = hIdx === -1 ? [] : hIdx >= 0 ? sample(cm.fan.get(hIdx) || [], FAN_MAX).map(j => [hIdx, j] as [number, number]) : [];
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
          if (cm.vis[i] === VIS_STAR) { const f = cm.fan.get(i) || []; for (const m of f) specs.push({a: m, b: i, size: 3.2, alpha: 0.7 * k, line: 0, ca: colOf(i), cb: colOf(i)}); }
          else if (cm.vis[i] === VIS_CORE) { const f = cm.fan.get(i) || []; for (const j of f) specs.push({a: i, b: j, size: 3.6, alpha: 0.8 * k, line: 0, ca: colOf(j), cb: colOf(j)}); }
          else if (cm.vis[i] === VIS_HUB || cm.vis[i] === VIS_LEAF) continue;
          else if (cm.vis[i] === VIS_IND) { const f = sample(cm.fan.get(i) || [], FAN_MAX); for (const j of f) specs.push({a: i, b: j, size: 3.6, alpha: 0.8 * k, line: veil(f.length), ca: colOf(i), cb: colOf(j)}); }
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
        if (ck >= 0) { a0 = b.alpha.slice(); for (let i = 0; i < n; i++) if (cm.vis[i] !== VIS_HIDDEN && cm.vis[i] !== VIS_CORE && cm.clusterOf[i] !== ck) a0[i] *= 0.3; }
        let lit: Set<number> | null = null, links: Set<number> | null = null;
        const addAll = (s: Iterable<number>) => { lit ??= new Set(); for (const i of s) lit.add(i); };
        for (const [i, N] of [[f, W.focusN], [W.hover, W.hoverN]] as const) {
          if (i < 0) continue;
          const v = cm.vis[i];
          if (v === VIS_IND) addAll([i, ...(cm.fan.get(i) || [])]);
          else if (v !== VIS_HIDDEN && v !== VIS_INNER) { const L = linkLit(cm, i); addAll(L.nodes); links ??= new Set(); for (const l of L.links) links.add(l); }
          else if (N) addAll(N.lit);
        }
        if (W.pathSet) addAll(W.pathSet);
        if (hs >= 0) addAll([hs, ...(cm.fan.get(hs) || [])]);
        // anything lit dims the links that are not
        W.litLinks = links ?? (lit ? new Set<number>() : null);
        const alpha = highlightAlpha(a0, lit, 0.14, 0.7);
        if (f >= 0) alpha[f] = Math.max(alpha[f], 0.95);
        const size = b.size.slice();
        if (f >= 0) size[f] = Math.max(size[f] * 1.6, 12);
        if (W.hover >= 0) size[W.hover] = Math.max(size[W.hover] * 1.4, 9);
        W.tgt = {color: b.color, size, alpha};
        if (!W.animating && !cur.size.some(v => v > 0)) { cur.color.set(b.color); cur.size.set(size); cur.alpha.set(alpha); geo.attributes.acolor.needsUpdate = geo.attributes.asize.needsUpdate = geo.attributes.aalpha.needsUpdate = true; }
        W.animating = true; W.dirty = true;
        W.paintLinks();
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
        const f = (v: number) => v.toLocaleString("en-IN");
        if (cm.vis[i] === VIS_HUB) { const C = cm.clusters[cm.clusterOf[i]]; return `${f(C.stars.length)} book${C.stars.length === 1 ? "" : "s"} · ${f(C.leaves.length)} variants`; }
        if (cm.vis[i] === VIS_STAR) { const ms = cm.fan.get(i)?.length ?? 0, vs = g.strategiesOf.get(i)?.length ?? 0; return `${f(ms)} strateg${ms === 1 ? "y" : "ies"} · ${f(vs)} variant${vs === 1 ? "" : "s"}`; }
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
        if (!W.morph) for (const i of cm.inner) if (!cls.has(i)) cls.set(i, "inner");
        for (const i of [f, W.hover]) if (i >= 0 && cm.vis[i] === VIS_STAR) for (const m of (cm.fan.get(i) || []).slice(0, 3)) strong(m, "near");
        if (W.focusN && f >= 0 && cm.vis[f] !== VIS_STAR) [...W.focusN.lit].filter(i => cm.vis[i] !== VIS_HIDDEN && i !== f).sort((a, b) => im[b] - im[a]).slice(0, 6).forEach(i => strong(i, "near"));
        const landed = !W.morph, lit = !!(W.focusN || W.hoverN || W.pathSet);
        // book names wait until the camera comes in (or a cluster is unfolded): at the overview only the cluster tags read
        const zoomed = W.homeR > 0 && cam.r < W.homeR * 0.72;
        const TAG = 1e5;
        // cluster names: the big clusters (and the unfolded one), just under their hub, never on top of each other
        if (landed) cm.clusters.forEach((c, k) => {
          if (ck >= 0 && k !== ck) return; // inside a cluster, only its own name
          if (!c.major && k !== ck) return;
          const p = c.node >= 0 ? [disp[c.node * 3], disp[c.node * 3 + 1], disp[c.node * 3 + 2]] : turnPoint(c.c, W.angle);
          if (!proj(p[0], p[1], p[2])) return;
          const text = labelText(c.label, phone ? 18 : 28), wdt = labelWidth(text, 11.5) + 8;
          cands.push({key: n + k, x: pp[0], y: pp[1] + 24, w: wdt, h: 18, pri: TAG + c.stars.length + c.leaves.length + (k === ck ? 1e6 : 0), strong: !phone || k === ck});
        });
        for (let i = 0; i < n; i++) {
          const st = cls.get(i);
          if (!st && (!landed || (cm.vis[i] !== VIS_STAR && cm.vis[i] !== VIS_IND))) continue;
          if (st && cm.vis[i] === VIS_HUB && cm.clusters[cm.clusterOf[i]]?.major && st !== "on") continue; // its name is the tag
          if (!proj(disp[i * 3], disp[i * 3 + 1], disp[i * 3 + 2])) continue;
          if (!st && (pp[0] < 0 || pp[0] > vw || pp[1] < 0 || pp[1] > vh)) continue;
          const rad = (cur.size[i] * scale) / pp[2] * 0.25;
          const inFocus = ck >= 0 && cm.clusterOf[i] === ck;
          if (!st && !inFocus && (!zoomed || rad < (phone ? 7 : 5.2))) continue;
          if (!st && cur.alpha[i] < 0.2) continue;
          let pri = rad * LABEL_WEIGHT[g.g.nodes[i].kind] * (1 + 0.1 * Math.log1p(im[i]));
          if (inFocus) pri *= 3;
          if (since.has(i)) pri *= 1.3;
          const px = st === "on" || st === "on path" || st === "hub" ? 13 : st === "inner" ? 10.5 : 11.5;
          const text = labelText(g.g.nodes[i].label, st ? 40 : 26) + (extra.has(i) ? ` · ${extra.get(i)}` : "");
          cands.push({key: i, x: pp[0], y: pp[1] - Math.min(14, rad * 0.7) - 2, w: labelWidth(text, px), h: px + 4, pri: st === "inner" ? 1.5e6 : st ? 2e6 : pri, strong: !!st && st !== "inner" && st !== "near"});
          if (!cls.has(i)) cls.set(i, "s");
        }
        // keep the floating controls (top) and the legend (bottom) clear of passing names; chosen names always show
        const top = 6, foot = 6;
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
              b.textContent = labelText(C.label, phone ? 18 : 28);
              b.style.setProperty("--tint", css(C.layer ? P[k % P.length] : ctx.current.hueOf(k)));
              b.title = C.layer ? `${C.label}: ${C.stars.length.toLocaleString("en-IN")}. Click to unfold.`
                : `${C.label}: ${C.stars.length.toLocaleString("en-IN")} books, ${C.leaves.length.toLocaleString("en-IN")} variants. Click to unfold.`;
              d = b;
            } else d = document.createElement("div");
            labelLayer.appendChild(d); pool.set(c.key, d);
          }
          if (!isTag) {
            const t = extra.has(c.key) ? `${labelText(g.g.nodes[c.key].label, 40)} · ${extra.get(c.key)}` : labelText(g.g.nodes[c.key].label, c.strong ? 40 : 26);
            if (d.textContent !== t) d.textContent = t;
          }
          if (!since.has(c.key)) since.set(c.key, now + (c.strong ? 0 : Math.min(700, rank * 6)));
          const cn = isTag ? `kg-tag${c.key - n === ck ? " on" : ck >= 0 ? " away" : ""}${lit ? " dim" : ""}` : `kg-label ${cls.get(c.key) || "s"}${lit && !c.strong ? " dim" : ""}`;
          const tf = `translate(${Math.round(c.x)}px, ${Math.round(c.y)}px) translate(-50%, -100%)`;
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
        // breathing: each cluster swells and settles about its hub (paused with the turn, none with reduced motion)
        const live2 = !rm && rot;
        if (live2) moved = true;
        for (let k = 0; k < W.unfold.length; k++) {
          const target = k === ck ? UNFOLD : 1, d = target - W.unfold[k];
          if (Math.abs(d) > 1e-3) { W.unfold[k] = rm ? target : W.unfold[k] + d * (1 - Math.exp(-dt / 240)); moved = true; }
          else if (d) { W.unfold[k] = target; moved = true; }
        }
        if (moved) {
          if (W.scale.length !== W.unfold.length) W.scale = new Float32Array(W.unfold.length);
          for (let k = 0; k < W.unfold.length; k++) W.scale[k] = W.unfold[k] * (live2 && !cm.clusters[k].layer ? breath(k, W.time) : 1);
          cosmosDisplay(live, cm, W.scale, W.angle, disp);
          floor.rotation.y = orbitDots.rotation.y = -W.angle; specks.rotation.y = -W.angle * 0.25;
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
        if (!rm && rot) {
          W.time += dt / 1000; mat.uniforms.time.value = W.time;
          for (const Lr of [HUBL, NEAR, PATH]) Lr.pts.material.uniforms.time.value = W.time;
          dirty = true;
        }
        mat.uniforms.drift.value = rm || !rot ? 0 : DRIFT;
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
        for (const o of [points, floor, rel, specks, orbitDots, HUBL.pts, HUBL.line, NEAR.pts, NEAR.line, PATH.pts, PATH.line]) { o.geometry.dispose(); o.material.dispose(); }
        renderer.dispose(); cv.remove(); labelLayer.textContent = "";
      };
      setReady(true);
    }, (e: Error) => setError(e.message));
    return () => { alive = false; cancelAnimationFrame(raf); world.current?.dispose?.(); world.current = null; setReady(false); };
  }, [ix]);

  const home = () => { const W = world.current; if (!W?.cm) return null; const v = overview(W.cm, aspectOf(host.current), ctx.current.tilt3d); W.homeR = v.r; return v; };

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
    W.buildFloor(); W.buildRel(); W.buildOrbit(); W.restyle(); W.buildNear(); W.buildPath();
    const v = overview(cosmos, aspectOf(host.current), ctx.current.tilt3d);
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
    if (cluster >= 0 && cluster < W.cm.clusters.length) W.flyTo(clusterCam(W.cm, cluster, W.angle, aspectOf(host.current), W.cam.theta, ctx.current.tilt3d), 1400);
    else if (prev >= 0) { const v = home(); if (v) W.flyTo(v, 1400); }
    W.lastInput = performance.now();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [cluster, ready, cosmos]);

  useEffect(() => { const W = world.current; if (W && ready && W.cm) { W.restyle(); W.dirty = true; } }, [hubSel, ready]);
  useEffect(() => { const W = world.current; if (W && ready && W.cm) { const v = home(); if (v) W.flyTo(v, 1200); } }, [resetKey]); // eslint-disable-line react-hooks/exhaustive-deps
  // 3D | flat: glide between the tilted view and the map from above (into the unfolded cluster when there is one)
  const firstTilt = useRef(true);
  useEffect(() => {
    const W = world.current;
    if (firstTilt.current) { firstTilt.current = false; return; }
    if (!W || !ready || !W.cm) return;
    const ck = ctx.current.cluster;
    const v = ck >= 0 ? clusterCam(W.cm, ck, W.angle, aspectOf(host.current), W.cam.theta, tilt3d) : home();
    if (v) W.flyTo(v, 1300);
  }, [tilt3d]); // eslint-disable-line react-hooks/exhaustive-deps

  // ---- lens / market / filter / theme
  useEffect(() => {
    const W = world.current;
    if (W && ready && W.cm) { W.mat.uniforms.white.value = lens === "kind" ? 0.25 : 0.08; W.restyle(); W.buildRel(); W.buildNear(); W.buildHub(W.hubShown); }
  }, [base, ready, lens]);
  useEffect(() => {
    const W = world.current;
    if (W && ready && W.cm) { W.setMode(space.mode === "paper"); W.buildFloor(); W.buildOrbit(); W.buildPath(); W.paintLinks(); W.clearLabels(); W.dirty = true; }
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
        aria-label="The map: a ring of strategies surrounded by clusters, one per guru or collection (or style), each with its books and their variants. Arrow keys turn, plus and minus zoom, slash searches, F full screen; cluster names are buttons."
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
      <div className="kg-ov kg-ctl" role="toolbar" aria-label="Map controls" aria-orientation="vertical">
        <button type="button" aria-label="Zoom in (+)" title="Zoom in (+)" onClick={() => zoom(0.8)}><Icon d="M12 5v14M5 12h14" /></button>
        <button type="button" aria-label="Zoom out (−)" title="Zoom out (−)" onClick={() => zoom(1.25)}><Icon d="M5 12h14" /></button>
        {controls}
      </div>
      {children}
    </div>
  );
}

