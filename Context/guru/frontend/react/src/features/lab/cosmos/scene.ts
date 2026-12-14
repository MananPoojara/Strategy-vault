/** The 3D map (three.js, loaded only with the Cosmos tab). Returns null when the browser has no WebGL (the panel then shows its
 *  list). Everything is in the active theme's colours, on its paper (light) or its night (dark):
 *  - a trading-terminal map: a chart-grid floor, each cluster standing on it on a stem like a column, casting a soft coloured shadow;
 *  - each cluster a constellation: fine lines between indicators made from the same building blocks;
 *  - the build story: on opening, every indicator flies out of the building block it is made from to its place, and small dots
 *    keep flowing from each block out along its threads to the indicators built on it;
 *  - continuity: every change of emphasis fades, a click eases the camera to the star and deselecting eases back, hovering lights
 *    a star's lines, focusing a cluster unfolds it into a flat, labelled disc facing the viewer.
 *  Motion stops under prefers-reduced-motion.
 *
 *  The world-size sprite shader, Bézier arcs into the core and label placement are adapted from Viśvarūpa
 *  (web/src/views/observatory/scene.ts). MIT License. Copyright (c) 2026 Himanshu Mohanty and the Viśvarūpa contributors.
 *  Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation
 *  files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy,
 *  modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the
 *  Software is furnished to do so, subject to the following conditions: The above copyright notice and this permission notice
 *  shall be included in all copies or substantial portions of the Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY
 *  OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
 *  PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 *  LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR
 *  THE USE OR OTHER DEALINGS IN THE SOFTWARE. */
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { css, fnv, type Sky, type Vec } from "./layout";

export interface SceneApi {
  /** A new sky; keepCamera when only the colours changed (no entrance, the camera and any unfolded cluster stay). */
  setSky(sky: Sky, keepCamera?: boolean): void;
  /** Per-star opacity (0..1), the selected star (its lines light up) and the stars to name beside it. Changes fade. */
  setEmphasis(alpha: (id: string) => number, selected: string | null, near: readonly string[]): void;
  /** Centre a star and back the camera off until it and every star in `near` fit on screen (a building block shows its whole
   *  fan, a small indicator gets a close-up); the view before is kept for back(). */
  frame(id: string, near: readonly string[]): void;
  /** Ease back to the view before the first glide. */
  back(): void;
  /** Fly to a cluster and unfold it into a labelled disc; null folds it back and returns to the whole map. */
  focusGalaxy(id: string | null): void;
  reset(): void;
  setRotate(on: boolean): void;
  dispose(): void;
}
export interface SceneEvents { hover(id: string | null, x: number, y: number): void; pick(id: string | null): void; pickGalaxy(id: string): void }

const DEG = Math.PI / 180;
const FOV_WIDE = 40, FOV_TALL = 54; // vertical field of view: landscape · portrait
const OVERVIEW_EL = 29 * DEG, OVERVIEW_EL_TALL = 62 * DEG, GALAXY_EL = 14 * DEG;
const GLIDE_MS = 900, GALAXY_MS = 1500, ENTRY_MS = 1500, UNFOLD_MS = 900;
const ARC_SEG = 20, STAR_MIN_PX = 2.2, GOLDEN = Math.PI * (3 - Math.sqrt(5)), EASE = 0.2;
/** Per mode: sprite scale; thread opacity (idle · lit · hover · dimmed); constellation line opacity (idle · lit · hover · dimmed);
 *  flow dot opacity; cluster wash; floor shadow; floor lines; depth fade; largest sprite. */
const LOOK = {
  light: { star: 2.4, arc: 0.16, lit: 0.95, hot: 0.75, dim: 0.03, sib: 0.24, sibLit: 0.9, sibHot: 0.7, sibDim: 0.05, flow: 0.55, wash: 0, shadow: 0.06, grid: 0.07, fog: 0.09, maxPx: 48 },
  dark: { star: 3.4, arc: 0.17, lit: 1, hot: 0.75, dim: 0.03, sib: 0.24, sibLit: 0.9, sibHot: 0.7, sibDim: 0.05, flow: 0.75, wash: 0.09, shadow: 0.07, grid: 0.05, fog: 0.16, maxPx: 150 },
} as const;

/** Our colours are sRGB numbers; built-in materials and the clear colour expect them tagged as such (else they render lighter). */
const srgb = (c: readonly number[]) => new THREE.Color().setRGB(c[0], c[1], c[2], THREE.SRGBColorSpace);
const clamp = (x: number, a: number, b: number) => Math.min(b, Math.max(a, x));
const smooth = (k: number) => k * k * (3 - 2 * k);
const easeInOut = (k: number) => (k < 0.5 ? 4 * k * k * k : 1 - Math.pow(-2 * k + 2, 3) / 2);
const easeOut = (k: number) => 1 - Math.pow(1 - k, 3);
const bez = (p0: number, p1: number, p2: number, t: number) => (1 - t) * (1 - t) * p0 + 2 * (1 - t) * t * p1 + t * t * p2;

/** White radial-gradient sprite; alpha carries the shape. */
function sprite(stops: [number, number][]): THREE.CanvasTexture {
  const c = document.createElement("canvas"); c.width = c.height = 128;
  const g = c.getContext("2d")!, grad = g.createRadialGradient(64, 64, 0, 64, 64, 64);
  for (const [at, a] of stops) grad.addColorStop(at, `rgba(255,255,255,${a})`);
  g.fillStyle = grad; g.fillRect(0, 0, 128, 128);
  const t = new THREE.CanvasTexture(c); t.needsUpdate = true;
  return t;
}
// world-size sprites that fade with depth; additive (glow, dark) or alpha-blended (ink dots, light); a ring marks a generic rule
const STAR_VS = `attribute float aSize; attribute vec4 aColor; attribute float aMark;
uniform float uScale; uniform float uMinPx; uniform float uMaxPx; uniform float uFog;
varying vec3 vRGB; varying float vA; varying float vMark;
void main() {
  vec4 mv = modelViewMatrix * vec4(position, 1.0);
  float depth = max(1.0, -mv.z), px = aSize * uScale / depth, f = uFog * depth;
  float shrink = uMinPx > 0.0 ? clamp(px / uMinPx, 0.0, 1.0) : 1.0;
  vRGB = aColor.rgb; vA = aColor.a * exp(-f * f) * shrink; vMark = aMark;
  gl_PointSize = aSize > 0.0 ? clamp(px, uMinPx, uMaxPx) : 0.0;
  gl_Position = aSize > 0.0 ? projectionMatrix * mv : vec4(2.0, 2.0, 2.0, 1.0);
}`;
const STAR_FS = `uniform sampler2D uTex; uniform float uAdd; varying vec3 vRGB; varying float vA; varying float vMark;
void main() {
  float d = length(gl_PointCoord - 0.5), a = texture2D(uTex, gl_PointCoord).a;
  // mark 1: a thin ring (generic rule); mark 2: a wider, stronger ring round a building block, like a map symbol
  float hub = step(1.5, vMark), ring = step(0.5, vMark) * smoothstep(mix(0.022, 0.026, hub), 0.0, abs(d - mix(0.3, 0.33, hub)));
  float k = min(1.0, a + ring * mix(0.42, 0.55, hub));
  if (k < 0.004) discard;
  if (uAdd > 0.5) { gl_FragColor = vec4(vRGB * vA * k, 1.0); return; }
  // light: a printed dot whose rim is a shade darker; rings in the same darker ink
  float rim = smoothstep(0.14, 0.19, d) * (1.0 - smoothstep(0.21, 0.25, d));
  gl_FragColor = vec4(vRGB * (1.0 - 0.38 * max(rim, ring)), vA * k);
}`;
const LINE_VS = `attribute vec3 aColor; attribute float aAlpha; attribute float aT; varying vec3 vColor; varying float vAlpha; varying float vT;
void main() { vColor = aColor; vAlpha = aAlpha; vT = aT; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`;
const LINE_FS = `uniform float uAdd; uniform float uReveal; uniform float uDash; uniform float uTime; uniform float uMul; varying vec3 vColor; varying float vAlpha; varying float vT;
void main() {
  float a = uMul * vAlpha * (1.0 - smoothstep(uReveal, uReveal + 0.04, vT)); // drawn from its start, like a pen stroke
  if (uDash > 0.5 && vAlpha > 0.45) { float ph = fract(vT * 16.0 - uTime); a *= smoothstep(0.0, 0.06, ph) * (1.0 - smoothstep(0.46, 0.54, ph)); } // lit threads only: dashes marching outward
  if (a < 0.002) discard;
  gl_FragColor = uAdd > 0.5 ? vec4(vColor * a, 1.0) : vec4(vColor, a);
}`;

/** kind: what the name belongs to, so each focus level shows only its own names (overview: clusters and blocks; unfolded: members;
 *  selected: the star and its relatives). */
interface Lab { el: HTMLDivElement; pos: THREE.Vector3; star?: number; prio: number; anchor: "above" | "right"; w: number; h: number; id?: string; back?: boolean; minor?: boolean; kind?: "pack" | "core" | "hub" | "member"; lead?: HTMLDivElement }
interface Anim { t0: number; ms: number; from: Float32Array; to: Float32Array; delay: Float32Array; arcsIn?: boolean }

export function createScene(host: HTMLElement, labelHost: HTMLElement, ev: SceneEvents): SceneApi | null {
  if (typeof WebGLRenderingContext === "undefined") return null; // no WebGL at all (old browser, tests)
  let renderer: THREE.WebGLRenderer;
  // alpha: light mode clears to transparent so the chart paper (CSS) shows through
  try { renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: "high-performance", alpha: true }); } catch { return null; }
  const reduce = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
  const PR = Math.min(window.devicePixelRatio || 1, 2);
  renderer.setPixelRatio(PR);
  const canvas = renderer.domElement;
  canvas.setAttribute("role", "img");
  canvas.setAttribute("aria-label", "3D map of the indicator catalogue. Drag to turn, scroll to zoom, click a star.");
  host.appendChild(canvas);
  const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(FOV_WIDE, 1, 0.5, 6000);
  const controls = new OrbitControls(camera, canvas);
  Object.assign(controls, { enableDamping: true, dampingFactor: 0.07, rotateSpeed: 0.55, zoomSpeed: 0.9, panSpeed: 0.7, zoomToCursor: true, autoRotateSpeed: 0.43 });

  // dark: a bright core fading to a long glow; light: an ink dot with a crisp edge and a soft halo
  const glowTex = sprite([[0, 1], [0.09, 0.92], [0.18, 0.46], [0.3, 0.17], [0.48, 0.05], [0.7, 0.012], [1, 0]]);
  const dotTex = sprite([[0, 1], [0.17, 1], [0.21, 0.85], [0.25, 0.22], [0.4, 0.08], [0.65, 0.02], [1, 0]]);
  const hazeTex = sprite([[0, 0.62], [0.16, 0.34], [0.38, 0.12], [0.62, 0.035], [1, 0]]);
  const uScale = { value: 1 }, uFog = { value: 0.0008 }, uReveal = { value: 1 }, uTime = { value: 0 };
  const starMat = (tex: THREE.Texture, add: boolean, minPx: number, maxPx: number) => new THREE.ShaderMaterial({ vertexShader: STAR_VS, fragmentShader: STAR_FS,
    uniforms: { uTex: { value: tex }, uScale, uFog, uAdd: { value: add ? 1 : 0 }, uMinPx: { value: minPx * PR }, uMaxPx: { value: maxPx * PR } },
    transparent: true, depthWrite: false, depthTest: false, blending: add ? THREE.AdditiveBlending : THREE.NormalBlending });
  const lineMat = (add: boolean, dash = false) => new THREE.ShaderMaterial({ vertexShader: LINE_VS, fragmentShader: LINE_FS, uniforms: { uAdd: { value: add ? 1 : 0 }, uReveal, uDash: { value: dash ? 1 : 0 }, uTime, uMul: { value: 1 } },
    transparent: true, depthWrite: false, depthTest: false, blending: add ? THREE.AdditiveBlending : THREE.NormalBlending });
  const hazeMat = (c: readonly number[], opacity: number, add: boolean, sprite = true) => {
    const o = { map: hazeTex, color: srgb(c), transparent: true, opacity, depthWrite: false, depthTest: false, blending: add ? THREE.AdditiveBlending : THREE.NormalBlending };
    return sprite ? new THREE.SpriteMaterial({ ...o, fog: false }) : new THREE.MeshBasicMaterial(o);
  };

  let sky: Sky | null = null, index = new Map<string, number>(), objects: THREE.Object3D[] = [], materials: THREE.Material[] = [];
  let labels: Lab[] = [], dynamic: Lab[] = [], unfoldLabels: Lab[] = [];
  let starGeo: THREE.BufferGeometry | null = null, arcGeo: THREE.BufferGeometry | null = null, sibGeo: THREE.BufferGeometry | null = null, flowGeo: THREE.BufferGeometry | null = null;
  let stars: THREE.Points | null = null;
  // threads into the core (arcs) and constellation lines (sibs): endpoints, current and target opacity; stars likewise
  let arcLinks: Sky["links"] = [], arcFrom = new Int32Array(0), arcTo = new Int32Array(0), arcCur = new Float32Array(0), arcTgt = new Float32Array(0), arcK = new Float32Array(0);
  let sibLinks: Sky["links"] = [], sibFrom = new Int32Array(0), sibTo = new Int32Array(0), sibCur = new Float32Array(0), sibTgt = new Float32Array(0);
  let flowPhase = new Float32Array(0), base = new Float32Array(0), cur = new Float32Array(0), starAlpha = new Float32Array(0), starTgt = new Float32Array(0), arcAlphaBase = new Float32Array(0);
  let density = 1, skyR = 100, arcFade = 1, fading = false, look: (typeof LOOK)[keyof typeof LOOK] = LOOK.light;
  let selected: string | null = null, hoverId: string | null = null, galaxyFocus: string | null = null, unfolded: string | null = null, pts: THREE.Vector3[] = [];
  let members = new Map<string, number[]>(), anim: Anim | null = null, saved: { target: THREE.Vector3; pos: THREE.Vector3 } | null = null;
  let floorMul: { value: number } | null = null, floorTarget = 1; // the floor grid steps back while a cluster is unfolded
  const centre = new THREE.Vector3();
  let flight: { t0: number; ms: number; from: THREE.Vector3; to: THREE.Vector3; cam0: THREE.Vector3; cam1: THREE.Vector3 } | null = null;
  const fly = (to: THREE.Vector3, cam1: THREE.Vector3, ms: number) => {
    if (reduce) { controls.target.copy(to); camera.position.copy(cam1); flight = null; return; }
    flight = { t0: performance.now(), ms, from: controls.target.clone(), to: to.clone(), cam0: camera.position.clone(), cam1: cam1.clone() };
  };
  // dragging hands the camera back to the viewer: a pending glide stops and there is nothing to ease back to
  controls.addEventListener("start", () => { flight = null; saved = null; });

  const resize = () => {
    const w = host.clientWidth || 1, h = host.clientHeight || 1;
    renderer.setSize(w, h, false); canvas.style.width = "100%"; canvas.style.height = "100%";
    camera.aspect = w / h; camera.fov = camera.aspect < 1 ? FOV_TALL : FOV_WIDE; camera.updateProjectionMatrix();
    uScale.value = (h * PR) / (2 * Math.tan((camera.fov * DEG) / 2));
  };
  const overviewDir = () => { const el = camera.aspect < 1 ? OVERVIEW_EL_TALL : OVERVIEW_EL; return new THREE.Vector3(0, Math.sin(el), Math.cos(el)); };
  /** The nearest distance along `dir` at which every framing point projects inside the margin (binary search). */
  const fitDistance = (dir: THREE.Vector3, at = centre, points = pts, lim = camera.aspect < 1 ? 0.8 : 0.86) => {
    const v = new THREE.Vector3(), savedPos = camera.position.clone(), savedQ = camera.quaternion.clone();
    let lo = 1, hi = skyR * 10;
    for (let k = 0; k < 22; k++) {
      const d = (lo + hi) / 2;
      camera.position.copy(at).addScaledVector(dir, d); camera.lookAt(at); camera.updateMatrixWorld();
      let m = 0;
      for (const p of points) { v.copy(p).project(camera); m = Math.max(m, v.z > 1 || v.z < -1 ? 9 : Math.max(Math.abs(v.x), Math.abs(v.y))); }
      if (m > lim) lo = d; else hi = d;
    }
    camera.position.copy(savedPos); camera.quaternion.copy(savedQ); camera.updateMatrixWorld();
    return hi;
  };
  let lastAspect = 0;
  const ro = typeof ResizeObserver === "function" ? new ResizeObserver(() => {
    resize();
    // a real shape change (phone rotation, window resize) re-frames the whole map from the current direction
    if (sky && Math.abs(camera.aspect - lastAspect) > 0.15 && !flight && !galaxyFocus) {
      const dir = camera.position.clone().sub(controls.target).normalize();
      controls.target.copy(centre); camera.position.copy(centre).addScaledVector(dir, fitDistance(dir));
    }
    lastAspect = camera.aspect;
  }) : null;
  ro?.observe(host); resize(); lastAspect = camera.aspect;

  const clearSky = () => {
    for (const o of objects) { scene.remove(o); if (o instanceof THREE.Points || o instanceof THREE.LineSegments || o instanceof THREE.Mesh) o.geometry.dispose(); }
    for (const m of materials) m.dispose();
    objects = []; materials = []; labelHost.replaceChildren(); labels = []; dynamic = []; unfoldLabels = [];
    stars = null; starGeo = null; arcGeo = null; sibGeo = null; flowGeo = null; anim = null; unfolded = null; saved = null;
  };
  const label = (text: string, sub: string, cls: string, pos: THREE.Vector3, prio: number, anchor: Lab["anchor"], colour?: string, star?: number): Lab => {
    const el = document.createElement("div"); el.className = `cos-lab ${cls}`;
    const t = document.createElement("span"); t.className = "t"; t.textContent = text; el.appendChild(t);
    if (sub) { const s = document.createElement("span"); s.className = "s"; s.textContent = sub; el.appendChild(s); }
    if (colour) el.style.setProperty("--pk", colour);
    if (star !== undefined) { el.classList.add("pick"); el.addEventListener("click", () => { if (sky) ev.pick(sky.stars[star].id); }); } // a star's name selects it
    labelHost.appendChild(el);
    return { el, pos, star, prio, anchor, w: el.offsetWidth, h: el.offsetHeight };
  };
  /** Line segments with per-vertex colour and alpha. */
  const lines = (pos: Float32Array, col: Float32Array, alpha: Float32Array, add: boolean, along = new Float32Array(alpha.length), dash = false) => {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(pos, 3)); g.setAttribute("aColor", new THREE.BufferAttribute(col, 3)); g.setAttribute("aAlpha", new THREE.BufferAttribute(alpha, 1));
    g.setAttribute("aT", new THREE.BufferAttribute(along, 1)); // 0 at the line's start, 1 at its end
    const m = lineMat(add, dash); materials.push(m);
    const l = new THREE.LineSegments(g, m); l.frustumCulled = false;
    return l;
  };
  /** Threads as Béziers from each star up and over into its core star; constellation lines straight; both from current positions. */
  const writeLines = () => {
    if (arcGeo) {
      const p = arcGeo.getAttribute("position") as THREE.BufferAttribute, lp = p.array as Float32Array;
      let w = 0;
      for (let i = 0; i < arcFrom.length; i++) {
        const a = arcFrom[i] * 3, b = arcTo[i] * 3, d = Math.hypot(cur[b] - cur[a], cur[b + 1] - cur[a + 1], cur[b + 2] - cur[a + 2]);
        const cx = (cur[a] + cur[b]) / 2, cy = (cur[a + 1] + cur[b + 1]) / 2 + (arcLinks[i].arc ? d * 0.34 : 0), cz = (cur[a + 2] + cur[b + 2]) / 2;
        for (let s = 0; s < ARC_SEG; s++) for (const t of [s / ARC_SEG, (s + 1) / ARC_SEG]) {
          lp[w++] = bez(cur[a], cx, cur[b], t); lp[w++] = bez(cur[a + 1], cy, cur[b + 1], t); lp[w++] = bez(cur[a + 2], cz, cur[b + 2], t);
        }
      }
      p.needsUpdate = true;
    }
    if (sibGeo) {
      const p = sibGeo.getAttribute("position") as THREE.BufferAttribute, sp = p.array as Float32Array;
      for (let i = 0; i < sibFrom.length; i++) for (let c = 0; c < 3; c++) { sp[i * 6 + c] = cur[sibFrom[i] * 3 + c]; sp[i * 6 + 3 + c] = cur[sibTo[i] * 3 + c]; }
      p.needsUpdate = true;
    }
  };
  /** Where each star and line should settle after a change of selection, hover or emphasis. */
  const retarget = () => {
    const sel = selected, hot = sel ? null : hoverId;
    // a star with many threads (SMA has 119) lights them as a soft bundle: fainter the more there are, no marching dashes
    const touching = (id: string | null) => id === null ? 0 : arcLinks.reduce((n, l) => n + +(l.from === id || l.to === id), 0) + sibLinks.reduce((n, l) => n + +(l.from === id || l.to === id), 0);
    const crowd = (id: string | null) => clamp(Math.sqrt(12 / Math.max(12, touching(id))), 0.32, 1);
    const litK = crowd(sel), hotK = crowd(hot);
    for (let i = 0; i < arcFrom.length; i++) {
      const l = arcLinks[i], lit = sel !== null && (l.from === sel || l.to === sel), h = hot !== null && (l.from === hot || l.to === hot);
      const ends = Math.min(starTgt[arcFrom[i]], starTgt[arcTo[i]]);
      arcTgt[i] = lit ? look.lit * litK : h ? look.hot * hotK : sel ? look.dim : look.arc * density * ends;
      arcK[i] = lit || h ? 1 : sel ? 0.03 : ends * 0.5;
    }
    for (let i = 0; i < sibFrom.length; i++) {
      const l = sibLinks[i], lit = sel !== null && (l.from === sel || l.to === sel), h = hot !== null && (l.from === hot || l.to === hot);
      sibTgt[i] = lit ? look.sibLit * litK : h ? look.sibHot * hotK : sel ? look.sibDim : look.sib * Math.min(starTgt[sibFrom[i]], starTgt[sibTo[i]]);
    }
    if (reduce) { starAlpha.set(starTgt); arcCur.set(arcTgt); sibCur.set(sibTgt); writeAlphas(); } else fading = true;
  };
  const writeAlphas = () => {
    if (starGeo) { const c = starGeo.getAttribute("aColor") as THREE.BufferAttribute, arr = c.array as Float32Array; for (let i = 0; i < starAlpha.length; i++) arr[i * 4 + 3] = starAlpha[i]; c.needsUpdate = true; }
    if (arcGeo) {
      const a = arcGeo.getAttribute("aAlpha") as THREE.BufferAttribute, arr = a.array as Float32Array;
      for (let i = 0; i < arcCur.length; i++) for (let s = 0; s < ARC_SEG * 2; s++) arr[i * ARC_SEG * 2 + s] = arcAlphaBase[s] * arcCur[i];
      a.needsUpdate = true;
    }
    if (sibGeo) { const a = sibGeo.getAttribute("aAlpha") as THREE.BufferAttribute, arr = a.array as Float32Array; for (let i = 0; i < sibCur.length; i++) arr[i * 2] = arr[i * 2 + 1] = sibCur[i]; a.needsUpdate = true; }
  };
  /** One easing step of every opacity towards its target; false once all have arrived. */
  const stepFade = () => {
    let moving = false;
    const ease = (c: Float32Array, t: Float32Array) => { for (let i = 0; i < c.length; i++) { const d = t[i] - c[i]; if (Math.abs(d) > 0.002) { c[i] += d * EASE; moving = true; } else c[i] = t[i]; } };
    ease(starAlpha, starTgt); ease(arcCur, arcTgt); ease(sibCur, sibTgt);
    writeAlphas();
    return moving;
  };
  const positionsChanged = () => { if (!starGeo) return; (starGeo.getAttribute("position") as THREE.BufferAttribute).needsUpdate = true; writeLines(); };
  /** Move the stars from `from` to `to`, each after its delay (ms); the lines follow. Instant under reduced motion. */
  const animate = (from: Float32Array, to: Float32Array, ms: number, delay: Float32Array, arcsIn = false) => {
    if (reduce) { cur.set(to); positionsChanged(); starGeo?.computeBoundingSphere(); anim = null; if (arcsIn) { arcFade = uReveal.value = 1; } return; }
    anim = { t0: performance.now(), ms, from: from.slice(), to: to.slice(), delay, arcsIn };
  };
  const stepAnim = (now: number) => {
    if (!anim) return;
    let done = true;
    for (let i = 0; i < cur.length / 3; i++) {
      const k = clamp((now - anim.t0 - anim.delay[i]) / anim.ms, 0, 1), e = easeOut(k);
      if (k < 1) done = false;
      for (let c = 0; c < 3; c++) cur[i * 3 + c] = anim.from[i * 3 + c] + (anim.to[i * 3 + c] - anim.from[i * 3 + c]) * e;
    }
    positionsChanged();
    if (anim.arcsIn) arcFade = uReveal.value = smooth(clamp((now - anim.t0 - anim.ms * 0.3) / (anim.ms * 0.9), 0, 1)); // lines draw themselves outward
    if (done) { if (anim.arcsIn) arcFade = uReveal.value = 1; anim = null; starGeo?.computeBoundingSphere(); }
  };
  /** One dot per thread, flowing from the core star out to the indicator built on it; brighter on lit threads. */
  const stepFlow = (t: number) => {
    if (!flowGeo) return;
    const p = flowGeo.getAttribute("position") as THREE.BufferAttribute, c = flowGeo.getAttribute("aColor") as THREE.BufferAttribute;
    const pp = p.array as Float32Array, cc = c.array as Float32Array;
    for (let i = 0; i < arcFrom.length; i++) {
      const a = arcFrom[i] * 3, b = arcTo[i] * 3, d = Math.hypot(cur[b] - cur[a], cur[b + 1] - cur[a + 1], cur[b + 2] - cur[a + 2]);
      const u = (flowPhase[i] + t / (2600 + (i % 7) * 260)) % 1, s = 1 - u; // from the block (b) out to the indicator (a)
      const cx = (cur[a] + cur[b]) / 2, cy = (cur[a + 1] + cur[b + 1]) / 2 + d * 0.34, cz = (cur[a + 2] + cur[b + 2]) / 2;
      pp[i * 3] = bez(cur[a], cx, cur[b], s); pp[i * 3 + 1] = bez(cur[a + 1], cy, cur[b + 1], s); pp[i * 3 + 2] = bez(cur[a + 2], cz, cur[b + 2], s);
      cc[i * 4 + 3] = look.flow * arcK[i] * arcFade * Math.sin(Math.PI * u);
    }
    p.needsUpdate = true; c.needsUpdate = true;
  };

  // picking: the visible star nearest the pointer ray, relative to its size
  const raycaster = new THREE.Raycaster(), pointer = new THREE.Vector2();
  const pick = (cx: number, cy: number): string | null => {
    if (!stars || !sky) return null;
    const r = canvas.getBoundingClientRect(), list = sky.stars;
    pointer.set(((cx - r.left) / r.width) * 2 - 1, -((cy - r.top) / r.height) * 2 + 1);
    raycaster.setFromCamera(pointer, camera);
    // about 9 screen pixels at the target's depth, whatever the zoom
    const perPx = (2 * camera.position.distanceTo(controls.target) * Math.tan((camera.fov * DEG) / 2)) / Math.max(1, r.height);
    raycaster.params.Points = { threshold: Math.max(0.4, 9 * perPx) };
    const hits = raycaster.intersectObject(stars).filter((h) => h.index !== undefined && starTgt[h.index] > 0.15);
    if (!hits.length) return null;
    hits.sort((a, b) => (a.distanceToRay ?? 0) / list[a.index!].size - (b.distanceToRay ?? 0) / list[b.index!].size);
    return list[hits[0].index!].id;
  };
  let down: [number, number] | null = null;
  const onMove = (e: PointerEvent) => {
    const id = pick(e.clientX, e.clientY);
    canvas.style.cursor = id ? "pointer" : "grab";
    if (id !== hoverId) { hoverId = id; retarget(); }
    // the crosshair snaps to the star itself, like a chart crosshair to a bar
    if (id) {
      const i = index.get(id)!, r = canvas.getBoundingClientRect(), p = new THREE.Vector3(cur[i * 3], cur[i * 3 + 1], cur[i * 3 + 2]).project(camera);
      const sx = r.left + ((p.x + 1) / 2) * r.width, sy = r.top + ((1 - p.y) / 2) * r.height;
      // a star behind the camera has no screen position: fall back to the pointer
      if (Number.isFinite(sx) && Number.isFinite(sy) && p.z < 1) ev.hover(id, sx, sy); else ev.hover(id, e.clientX, e.clientY);
    } else ev.hover(null, e.clientX, e.clientY);
  };
  const onDown = (e: PointerEvent) => { down = [e.clientX, e.clientY]; };
  const onUp = (e: PointerEvent) => { if (down && Math.hypot(e.clientX - down[0], e.clientY - down[1]) < 5) ev.pick(pick(e.clientX, e.clientY)); down = null; };
  const onLeave = () => { if (hoverId) { hoverId = null; retarget(); } ev.hover(null, 0, 0); };
  canvas.addEventListener("pointermove", onMove); canvas.addEventListener("pointerdown", onDown); canvas.addEventListener("pointerup", onUp); canvas.addEventListener("pointerleave", onLeave);

  // each frame: camera flight, star moves, fades, flow, controls, render, then the labels by priority, each giving way to any it overlaps
  const v = new THREE.Vector3();
  let raf = 0;
  const frame = () => {
    raf = requestAnimationFrame(frame);
    const now = performance.now();
    if (flight) {
      const k = clamp((now - flight.t0) / flight.ms, 0, 1), e = easeInOut(k);
      controls.target.lerpVectors(flight.from, flight.to, e); camera.position.lerpVectors(flight.cam0, flight.cam1, e);
      if (k >= 1) flight = null;
    }
    stepAnim(now);
    if (fading) fading = stepFade();
    if (floorMul && Math.abs(floorMul.value - floorTarget) > 0.005) floorMul.value += (floorTarget - floorMul.value) * (reduce ? 1 : 0.15);
    if (!reduce) { stepFlow(now); uTime.value = now * 0.00055; }
    controls.update(); renderer.render(scene, camera);
    const w = host.clientWidth, h = host.clientHeight, dist = camera.position.distanceTo(controls.target);
    const placed: [number, number, number, number][] = [[0, h - 40, Math.min(w, 520), 40]]; // the legend stays clear
    placed.push(...callout(w, h));
    for (const l of [...unfoldLabels, ...labels]) {
      if (l.star !== undefined) v.set(cur[l.star * 3], cur[l.star * 3 + 1], cur[l.star * 3 + 2]); else v.copy(l.pos);
      const toCam = camera.position.distanceTo(v), far = toCam > dist + skyR * 0.35;
      v.project(camera);
      // a small cluster names itself only when the camera is near it or it is in focus
      const quiet = (l.minor && toCam > skyR * 0.9 && galaxyFocus !== l.id)
        // unfolded: only this cluster's member names (its own tag included); selected: members give way to the star and its relatives
        || (unfolded !== null && (l.kind === "core" || l.kind === "hub" || (l.kind === "pack" && l.id !== unfolded)))
        || (selected !== null && l.kind === "member");
      let show = !quiet && v.z < 1 && Math.abs(v.x) < 1.1 && Math.abs(v.y) < 1.1 && !(anim && l.star !== undefined && !unfolded);
      const x = ((v.x + 1) / 2) * w, y = ((1 - v.y) / 2) * h;
      if (!l.w) { l.w = l.el.offsetWidth; l.h = l.el.offsetHeight; }
      const rx = l.anchor === "above" ? x - l.w / 2 : x + 8, ry = l.anchor === "above" ? y - l.h : y - l.h / 2;
      if (show) show = !placed.some((p) => rx < p[0] + p[2] + 6 && rx + l.w + 6 > p[0] && ry < p[1] + p[3] && ry + l.h > p[1]);
      if (show) placed.push([rx, ry, l.w, l.h]);
      l.el.classList.toggle("on", show);
      if (show) { l.el.style.transform = `translate(${rx.toFixed(1)}px, ${ry.toFixed(1)}px)`; if (l.back !== undefined) l.el.classList.toggle("far", far); }
    }
  };
  raf = requestAnimationFrame(frame); // first frame on the next tick, once every helper below is defined

  /** The selection as a chart callout: its tag beside the star, its relatives' names in a tidy column under it (sorted top to
   *  bottom, flipped to the left near the edge), each joined to its own star by a thin leader line, so none can hide another. */
  const screen = (i: number) => { v.set(cur[i * 3], cur[i * 3 + 1], cur[i * 3 + 2]).project(camera); return { x: ((v.x + 1) / 2) * host.clientWidth, y: ((1 - v.y) / 2) * host.clientHeight, ok: v.z < 1 && Math.abs(v.x) < 1.2 && Math.abs(v.y) < 1.2 }; };
  const hideLab = (l: Lab) => { l.el.classList.remove("on"); if (l.lead) l.lead.style.opacity = "0"; };
  const callout = (w: number, h: number): [number, number, number, number][] => {
    const sel = dynamic[0];
    if (!sel || sel.star === undefined) return [];
    const S = screen(sel.star);
    if (!S.ok) { dynamic.forEach(hideLab); return []; }
    for (const l of dynamic) if (!l.w) { l.w = l.el.offsetWidth; l.h = l.el.offsetHeight; }
    const rects: [number, number, number, number][] = [];
    const rows = dynamic.slice(1).map((l) => ({ l, p: screen(l.star!) })).filter((r) => { if (!r.p.ok) hideLab(r.l); return r.p.ok; }).sort((a, b) => a.p.y - b.p.y);
    const widest = Math.max(sel.w, ...rows.map((r) => r.l.w + 30)), flip = S.x + 12 + widest > w - 8;
    const sx = flip ? S.x - 12 - sel.w : S.x + 12, sy = S.y - sel.h / 2;
    sel.el.style.transform = `translate(${sx.toFixed(1)}px, ${sy.toFixed(1)}px)`; sel.el.classList.add("on"); rects.push([sx, sy, sel.w, sel.h]);
    const rowH = Math.max(20, ...rows.map((r) => r.l.h + 4)), total = rows.length * rowH;
    let y0 = sy + sel.h + 8;
    if (y0 + total > h - 44) y0 = Math.max(36, sy - 8 - total); // no room below: the column sits above the tag
    const colX = flip ? sx + sel.w - 18 : sx + 18;
    rows.forEach(({ l, p }, k) => {
      const ly = y0 + k * rowH, lx = flip ? colX - l.w : colX, ax = flip ? colX + 3 : colX - 3, ay = ly + l.h / 2;
      l.el.style.transform = `translate(${lx.toFixed(1)}px, ${ly.toFixed(1)}px)`; l.el.classList.add("on"); rects.push([lx, ly, l.w, l.h]);
      if (l.lead) {
        const dx = ax - p.x, dy = ay - p.y;
        l.lead.style.width = `${Math.hypot(dx, dy).toFixed(1)}px`; l.lead.style.opacity = "1";
        l.lead.style.transform = `translate(${p.x.toFixed(1)}px, ${p.y.toFixed(1)}px) rotate(${Math.atan2(dy, dx)}rad)`;
      }
    });
    return rects;
  };
  /** Where a cluster's stars sit when it is unfolded: its own web, flattened onto a plane facing a camera at `dir` and enlarged so
   *  every name has room; relatives stay next to each other. A cluster without spread falls back to a sunflower. */
  const unfoldTarget = (id: string, dir: THREE.Vector3) => {
    const g = sky!.galaxies.find((x) => x.id === id)!, idx = members.get(id) ?? [], to = base.slice();
    const f = dir.clone().negate(), right = new THREE.Vector3().crossVectors(f, new THREE.Vector3(0, 1, 0)).normalize(), up = new THREE.Vector3().crossVectors(right, f).normalize();
    const R = Math.max(g.radius * 1.4, 6.2 * Math.sqrt(idx.length));
    // the web lies mostly in its horizontal plane (the layout flattens height): read it from above, x across and z up the screen
    const flat = idx.map((i) => [base[i * 3] - g.center[0], base[i * 3 + 2] - g.center[2]] as [number, number]);
    const reach = Math.max(1e-6, ...flat.map(([x, z]) => Math.hypot(x, z)));
    idx.forEach((i, k) => {
      let [x, y] = reach > 1e-3 ? [flat[k][0] / reach, -flat[k][1] / reach] : [0, 0];
      if (reach <= 1e-3) { const r = Math.sqrt((k + 0.5) / idx.length), th = k * GOLDEN; [x, y] = [Math.cos(th) * r, Math.sin(th) * r]; }
      for (let c = 0; c < 3; c++) to[i * 3 + c] = g.center[c] + (right.getComponent(c) * x + up.getComponent(c) * y) * R;
    });
    return { to, R, g, idx };
  };
  const galaxyDir = (out: readonly number[]) => new THREE.Vector3(out[0] * Math.cos(GALAXY_EL), Math.sin(GALAXY_EL), out[2] * Math.cos(GALAXY_EL)).normalize();
  const clearUnfold = () => { for (const l of unfoldLabels) l.el.remove(); unfoldLabels = []; };

  const api: SceneApi = {
    setSky(next, keepCamera = false) {
      const keepUnfold = keepCamera ? galaxyFocus : null;
      clearSky(); sky = next; index = new Map(next.stars.map((s, i) => [s.id, i]));
      const th = next.theme, dark = th.mode === "dark";
      look = LOOK[th.mode];
      renderer.setClearColor(srgb(th.sky), dark ? 1 : 0); // light: transparent, so the paper (CSS) shows
      const n = next.stars.length;
      base = new Float32Array(n * 3); next.stars.forEach((s, i) => base.set(s.pos, i * 3)); cur = base.slice();
      members = new Map();
      next.stars.forEach((s, i) => { if (s.group !== "core") (members.get(s.group) ?? members.set(s.group, []).get(s.group)!).push(i); });
      for (const list of members.values()) list.sort((a, b) => next.stars[b].size - next.stars[a].size || next.stars[a].id.localeCompare(next.stars[b].id));
      // the floor: chart grid below everything; each cluster on a stem with a soft shadow of its colour
      const floorY = Math.min(...next.galaxies.map((g) => g.center[1] - g.radius), -next.core.radius) - 10;
      {
        // the floor is chart paper: a square grid under the map, a stronger line every fifth, a border; clusters stand on it like columns
        const R = next.ringRadius || 80, half = R * 1.35, DIV = 16, step = (2 * half) / DIV;
        const nSeg = (DIV + 1) * 2 + next.galaxies.length + 1, pos = new Float32Array(nSeg * 6), col = new Float32Array(nSeg * 6), al = new Float32Array(nSeg * 2);
        let w = 0;
        const seg = (a: Vec, b: Vec, alpha: number, c: readonly number[] = th.grid, top = alpha) => { pos.set(a, w * 6); pos.set(b, w * 6 + 3); col.set(c, w * 6); col.set(c, w * 6 + 3); al[w * 2] = alpha; al[w * 2 + 1] = top; w++; };
        for (let k = 0; k <= DIV; k++) {
          const v = -half + k * step, edge = k === 0 || k === DIV, major = k % 4 === 0, a = look.grid * (edge ? 2.2 : major ? 1.4 : 0.6);
          seg([v, floorY, -half], [v, floorY, half], a); seg([-half, floorY, v], [half, floorY, v], a);
        }
        for (const g of next.galaxies) seg([g.center[0], floorY, g.center[2]], [g.center[0], g.center[1] - g.radius * 0.55, g.center[2]], look.grid * 1.6, g.color, look.grid * 0.3);
        seg([0, floorY, 0], [0, -next.core.radius * 0.9, 0], look.grid * 1.6, th.accent, look.grid * 0.3);
        const floor = lines(pos, col, al, dark); objects.push(floor);
        floorMul = (floor.material as THREE.ShaderMaterial).uniforms.uMul as { value: number }; floorMul.value = floorTarget = keepUnfold ? 0.25 : 1;
        const shadow = (x: number, z: number, r: number, c: readonly number[], a: number) => {
          const m = hazeMat(c, a, dark, false) as THREE.MeshBasicMaterial; materials.push(m);
          const s = new THREE.Mesh(new THREE.CircleGeometry(r, 48), m); s.rotation.x = -Math.PI / 2; s.position.set(x, floorY + 0.05, z); s.renderOrder = -3;
          return s;
        };
        objects.push(...next.galaxies.map((g) => shadow(g.center[0], g.center[2], g.radius * 1.25, g.color, look.shadow)), shadow(0, 0, next.core.radius * 1.6, th.accent, look.shadow * 1.4));
      }
      // the stars
      const col = new Float32Array(n * 4), size = new Float32Array(n), mark = new Float32Array(n);
      starAlpha = new Float32Array(n); starTgt = new Float32Array(n);
      next.stars.forEach((s, i) => { starTgt[i] = starAlpha[i] = s.dim ? 0.3 : 1; col.set([...s.color, starAlpha[i]], i * 4); size[i] = s.size * look.star; mark[i] = s.hub ? 2 : s.mark ? 1 : 0; });
      starGeo = new THREE.BufferGeometry();
      starGeo.setAttribute("position", new THREE.BufferAttribute(cur, 3)); starGeo.setAttribute("aColor", new THREE.BufferAttribute(col, 4));
      starGeo.setAttribute("aSize", new THREE.BufferAttribute(size, 1)); starGeo.setAttribute("aMark", new THREE.BufferAttribute(mark, 1));
      const sm = starMat(dark ? glowTex : dotTex, dark, STAR_MIN_PX, look.maxPx); materials.push(sm);
      stars = new THREE.Points(starGeo, sm); stars.frustumCulled = false;
      // a wash of each cluster's colour behind it; the core's halo in the accent
      // a soft zone of each cluster's colour behind it, like a highlighted range on a chart
      const washes = next.galaxies.filter(() => look.wash > 0).map((g) => { const m = hazeMat(g.color, look.wash, dark); materials.push(m); const s = new THREE.Sprite(m as THREE.SpriteMaterial); s.position.set(...g.center); s.scale.setScalar(g.radius * 2.5); s.renderOrder = -2; return s; });
      const halo = (dark ? [[th.plain, 0.18, 1.2], [th.glow, 0.28, 3], [th.accent, 0.12, 8]] : [[th.glow, 0.14, 2.6], [th.accent, 0.06, 6]]) as [readonly number[], number, number][];
      const core = next.core, coreHalo = halo.map(([c, a, k]) => { const m = hazeMat(c, a, dark); materials.push(m); const s = new THREE.Sprite(m as THREE.SpriteMaterial); s.position.set(...core.center); s.scale.setScalar(core.radius * k); s.renderOrder = -1; return s; });
      // threads into the core, the dots that flow along them, and each cluster's constellation lines
      arcLinks = next.links.filter((l) => l.kind !== "sib" && index.has(l.from) && index.has(l.to));
      sibLinks = next.links.filter((l) => l.kind === "sib" && index.has(l.from) && index.has(l.to));
      const A = arcLinks.length, S = sibLinks.length;
      arcFrom = Int32Array.from(arcLinks, (l) => index.get(l.from)!); arcTo = Int32Array.from(arcLinks, (l) => index.get(l.to)!);
      sibFrom = Int32Array.from(sibLinks, (l) => index.get(l.from)!); sibTo = Int32Array.from(sibLinks, (l) => index.get(l.to)!);
      arcCur = new Float32Array(A); arcTgt = new Float32Array(A); arcK = new Float32Array(A); sibCur = new Float32Array(S); sibTgt = new Float32Array(S);
      flowPhase = Float32Array.from(arcLinks, (l) => fnv(`${l.from}>${l.to}`) / 2 ** 32);
      const lc = new Float32Array(A * ARC_SEG * 6);
      arcLinks.forEach((l, i) => { for (let s = 0; s < ARC_SEG * 2; s++) lc.set(l.color, (i * ARC_SEG * 2 + s) * 3); });
      arcAlphaBase = new Float32Array(ARC_SEG * 2);
      for (let s = 0; s < ARC_SEG * 2; s++) { const t = Math.ceil(s / 2) / ARC_SEG; arcAlphaBase[s] = (0.35 + 0.65 * t) * smooth(clamp(t / 0.12, 0, 1)); }
      density = clamp(Math.sqrt(220 / Math.max(220, A)), 0.4, 1); // hundreds of threads share one budget of light
      // along each thread: 0 at the core star, 1 at the indicator, so it draws (and its dashes march) outward from the block
      const arcAlong = new Float32Array(A * ARC_SEG * 2); for (let i = 0; i < A; i++) for (let s = 0; s < ARC_SEG * 2; s++) arcAlong[i * ARC_SEG * 2 + s] = 1 - Math.ceil(s / 2) / ARC_SEG;
      const arcs = lines(new Float32Array(A * ARC_SEG * 6), lc, new Float32Array(A * ARC_SEG * 2), dark, arcAlong, !dark); arcGeo = arcs.geometry;
      const sc = new Float32Array(S * 6); sibLinks.forEach((l, i) => { sc.set(l.color, i * 6); sc.set(l.color, i * 6 + 3); });
      const sibAlong = new Float32Array(S * 2); for (let i = 0; i < S; i++) sibAlong[i * 2 + 1] = 1;
      const sibs = lines(new Float32Array(S * 6), sc, new Float32Array(S * 2), false, sibAlong); sibGeo = sibs.geometry; // alpha-blended: a busy star settles at the line colour, never white
      flowGeo = new THREE.BufferGeometry();
      const flowCol = new Float32Array(A * 4); for (let i = 0; i < A; i++) flowCol.set([...(dark ? th.glow : th.accent), 0], i * 4);
      flowGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(A * 3), 3)); flowGeo.setAttribute("aColor", new THREE.BufferAttribute(flowCol, 4));
      flowGeo.setAttribute("aSize", new THREE.BufferAttribute(new Float32Array(A).fill(dark ? 3.4 : 2.2), 1)); flowGeo.setAttribute("aMark", new THREE.BufferAttribute(new Float32Array(A), 1));
      const fm = starMat(dark ? glowTex : dotTex, dark, 1.5, 14); materials.push(fm);
      const flow = new THREE.Points(flowGeo, fm); flow.frustumCulled = false; flow.visible = dark && !reduce; // light mode flows by its marching dashes
      objects.push(...washes, ...coreHalo, sibs, arcs, flow, stars);
      for (const o of objects) scene.add(o);
      // labels: cluster names (largest first), the core's name, its leading stars with how many are built on each
      const usedBy = new Map<number, number>(); for (const t of arcTo) usedBy.set(t, (usedBy.get(t) ?? 0) + 1);
      for (const g of [...next.galaxies].sort((a, b) => b.count - a.count)) {
        const l = label(g.name, (g.count + (g.atCentre ?? 0)).toLocaleString("en-IN"), "is-pack", new THREE.Vector3(g.center[0], g.center[1] + g.radius * 0.95, g.center[2]), 3, "above", css(g.color));
        l.id = g.id; l.back = false; l.minor = g.count < 10; l.kind = "pack"; l.el.addEventListener("click", () => ev.pickGalaxy(g.id)); labels.push(l);
      }
      labels.push(Object.assign(label(core.name, String(core.count), "is-core", new THREE.Vector3(core.center[0], core.center[1] + core.radius * 1.15, core.center[2]), 2, "above"), { back: false, kind: "core" as const }));
      for (const id of next.hubLabels) { const i = index.get(id); if (i !== undefined) labels.push(label(next.stars[i].name, `${usedBy.get(i) ?? 0} ${next.stars[i].kind === "level" ? "rules at it" : "built on it"}`, "is-hub", new THREE.Vector3(...next.stars[i].pos), 2, "right", undefined, i)); labels[labels.length - 1].kind = "hub"; }
      labels.sort((a, b) => a.prio - b.prio);
      // framing points: the stars, the cluster names, the main ring on the floor
      pts = next.stars.map((s) => new THREE.Vector3(...s.pos)).concat(next.galaxies.map((g) => new THREE.Vector3(g.center[0], g.center[1] + g.radius * 1.6, g.center[2])),
        Array.from({ length: 12 }, (_, k) => new THREE.Vector3(Math.cos((k / 12) * 2 * Math.PI) * next.ringRadius, floorY, Math.sin((k / 12) * 2 * Math.PI) * next.ringRadius)));
      centre.set(0, 0, 0); for (const p of pts) centre.add(p); centre.divideScalar(Math.max(1, pts.length));
      skyR = Math.max(10, ...pts.map((p) => centre.distanceTo(p))); uFog.value = look.fog / Math.max(400, skyR * 2.2);
      controls.maxDistance = skyR * 7; controls.minDistance = 4;
      if (!keepCamera) {
        galaxyFocus = null; const dir = overviewDir(), d = fitDistance(dir);
        controls.target.copy(centre); camera.position.copy(centre).addScaledVector(dir, reduce ? d : d * 1.5);
        fly(centre, centre.clone().addScaledVector(dir, d), ENTRY_MS + 500);
        // the entrance: each indicator flies out of the building block it is made from (or its cluster's heart) to its place
        const from = new Float32Array(n * 3), delay = new Float32Array(n), firstBlock = new Map<number, number>();
        arcFrom.forEach((f, i) => { if (!firstBlock.has(f)) firstBlock.set(f, arcTo[i]); });
        const rank = new Map([...next.galaxies].sort((a, b) => b.count - a.count).map((g, k) => [g.id, k]));
        next.stars.forEach((s, i) => {
          const src = s.hub ? [0, 0, 0] : firstBlock.has(i) ? next.stars[firstBlock.get(i)!].pos : next.galaxies.find((g) => g.id === s.group)?.center ?? [0, 0, 0];
          from.set(s.hub ? [s.pos[0] * 0.2, s.pos[1] * 0.2, s.pos[2] * 0.2] : src, i * 3);
          delay[i] = s.hub ? 0 : 200 + (rank.get(s.group) ?? 0) * 35 + (fnv(s.id) / 2 ** 32) * 260;
        });
        cur.set(from); arcFade = uReveal.value = reduce ? 1 : 0;
        animate(from, base, ENTRY_MS, delay, true);
      } else if (keepUnfold && next.galaxies.some((g) => g.id === keepUnfold)) {
        const { to, idx } = unfoldTarget(keepUnfold, camera.position.clone().sub(controls.target).normalize());
        cur.set(to); unfolded = keepUnfold;
        unfoldLabels = idx.map((i) => Object.assign(label(next.stars[i].name, "", "is-mem", new THREE.Vector3(), 1.5, "right", css(next.stars[i].color), i), { kind: "member" as const }));
      }
      if (keepCamera) arcFade = uReveal.value = 1;
      positionsChanged(); starGeo.computeBoundingSphere();
      retarget(); arcCur.set(arcTgt); sibCur.set(sibTgt); writeAlphas(); fading = false;
    },
    setEmphasis(alpha, sel, near) {
      if (!sky) return;
      selected = sel; sky.stars.forEach((s, i) => { starTgt[i] = alpha(s.id); }); retarget();
      for (const l of labels) l.el.classList.toggle("dim", !!sel || (galaxyFocus !== null && l.id !== undefined && l.id !== galaxyFocus));
      for (const l of unfoldLabels) l.el.classList.toggle("dim", !!sel);
      for (const l of dynamic) { l.el.remove(); l.lead?.remove(); }
      dynamic = [];
      // name the neighbours only when there are few; a busy star's full list is in the details card
      const named = sel ? [sel, ...(near.length <= 12 ? near.filter((id) => id !== sel) : [])] : [];
      named.slice(0, 24).forEach((id, k) => {
        const i = index.get(id); if (i === undefined) return;
        const s = sky!.stars[i];
        const l = label(s.name, k === 0 ? s.sub : "", k === 0 ? "is-sel" : "is-nb", new THREE.Vector3(), k === 0 ? 0 : 1, "right", css(s.color), i);
        if (k > 0) { l.lead = document.createElement("div"); l.lead.className = "cos-lead"; l.lead.style.setProperty("--pk", css(s.color)); labelHost.insertBefore(l.lead, labelHost.firstChild); }
        dynamic.push(l);
      });
    },
    frame(id, near) {
      const i = index.get(id); if (i === undefined || !sky) return;
      if (!saved) saved = { target: controls.target.clone(), pos: camera.position.clone() };
      const at = (k: number) => new THREE.Vector3(cur[k * 3], cur[k * 3 + 1], cur[k * 3 + 2]);
      const to = at(i), dir = camera.position.clone().sub(controls.target).normalize();
      const others = near.map((n) => index.get(n)).filter((k): k is number => k !== undefined).map(at);
      // fit the star and its links with room for the callout; alone: a gentle close-up; never inside a cluster
      const d = others.length ? fitDistance(dir, to, [to, ...others], 0.7) : camera.position.distanceTo(controls.target) * 0.8;
      fly(to, to.clone().addScaledVector(dir, Math.max(d, unfolded ? 30 : skyR * 0.3)), GLIDE_MS);
    },
    back() {
      if (!saved) return;
      const s = saved; saved = null;
      fly(s.target, s.pos, GLIDE_MS);
    },
    focusGalaxy(id) {
      if (!sky) return;
      galaxyFocus = id; saved = null;
      clearUnfold();
      const g = id ? sky.galaxies.find((x) => x.id === id) : undefined;
      if (!g) {
        if (unfolded) animate(cur, base, UNFOLD_MS, new Float32Array(cur.length / 3));
        unfolded = null;
        floorTarget = 1;
        const dir = overviewDir(); fly(centre, centre.clone().addScaledVector(dir, fitDistance(dir)), GALAXY_MS);
        return;
      }
      // unfold: the cluster opens into a disc facing the camera, every star named; the camera frames the disc
      const dir = galaxyDir(g.out), { to, R, idx } = unfoldTarget(g.id, dir);
      const delay = new Float32Array(cur.length / 3); idx.forEach((i, k) => { delay[i] = Math.min(260, k * 3); });
      animate(cur, to, UNFOLD_MS, delay);
      unfolded = g.id;
      floorTarget = 0.25;
      unfoldLabels = idx.map((i) => Object.assign(label(sky!.stars[i].name, "", "is-mem", new THREE.Vector3(), 1.5, "right", css(sky!.stars[i].color), i), { kind: "member" as const }));
      const f = dir.clone().negate(), right = new THREE.Vector3().crossVectors(f, new THREE.Vector3(0, 1, 0)).normalize(), up = new THREE.Vector3().crossVectors(right, f).normalize();
      const c = new THREE.Vector3(...g.center), ring = Array.from({ length: 16 }, (_, k) => { const a = (k / 16) * 2 * Math.PI; return c.clone().addScaledVector(right, Math.cos(a) * (R + 14)).addScaledVector(up, Math.sin(a) * (R + 6)); });
      fly(c, c.clone().addScaledVector(dir, fitDistance(dir, c, ring, 0.82)), GALAXY_MS);
    },
    reset() { api.focusGalaxy(null); },
    setRotate(on) { controls.autoRotate = on && !reduce; },
    dispose() {
      cancelAnimationFrame(raf); ro?.disconnect(); controls.dispose(); clearSky();
      canvas.removeEventListener("pointermove", onMove); canvas.removeEventListener("pointerdown", onDown); canvas.removeEventListener("pointerup", onUp); canvas.removeEventListener("pointerleave", onLeave);
      glowTex.dispose(); dotTex.dispose(); hazeTex.dispose(); renderer.dispose(); canvas.remove();
    },
  };
  return api;
}
