/** The 3D map (three.js, loaded only with the Cosmos tab). Returns null when the browser has no WebGL (the panel then shows its
 *  list). Everything is in the active theme's colours, on its paper (light) or its night (dark):
 *  - an orbiting system: inclined paths and luminous trails carry the indicator clusters around the shared core;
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
import { css, fnv, SPIRAL_ORIGIN, SPIRAL_PITCH, SPIRAL_TILT, SPIRAL_RATE, type Galaxy as Galaxy0, type Sky } from "./layout";
import milkyWayUrl from "./milky-way.webp";

export interface CameraPose { position: [number, number, number]; target: [number, number, number]; positions: Float32Array; orbit: Float32Array; phase: number }

export interface SceneApi {
  setStage(group: string | null, selected: string | null, near: readonly string[], restore?: CameraPose): void;
  captureView(): CameraPose;
  /** A new sky; keepCamera when only the colours changed (no entrance, the camera and any unfolded cluster stay). */
  setSky(sky: Sky, keepCamera?: boolean): void;
  /** Per-star opacity (0..1), the selected star (its lines light up) and the stars to name beside it. Changes fade. */
  setEmphasis(alpha: (id: string) => number, selected: string | null, near: readonly string[]): void;
  /** Fly to a cluster and unfold it into a labelled disc; null folds it back and returns to the whole map. */
  focusGalaxy(id: string | null): void;
  reset(): void;
  setRotate(on: boolean): void;
  setPresentation(on: boolean): void;
  /** Show or hide each kind of line: threads to the centre (and their flowing dots), lines between relatives, arches between clusters. */
  setLines(on: { threads: boolean; relatives: boolean; arches: boolean }): void;
  dispose(): void;
}
export interface SceneEvents { hover(id: string | null, x: number, y: number): void; pick(id: string | null): void; pickGalaxy(id: string): void }

const DEG = Math.PI / 180;
/** An unfolded cluster names its largest stars only (the rest by hover), so the names stay readable. */
const MEMBER_NAMES = 14;
const FOV_WIDE = 40, FOV_TALL = 54; // vertical field of view: landscape · portrait
const OVERVIEW_EL = 54 * DEG, OVERVIEW_EL_TALL = 62 * DEG, GALAXY_EL = 14 * DEG;
const GLIDE_MS = 900, GALAXY_MS = 1500, ENTRY_MS = 1500, UNFOLD_MS = 900;
const ARC_SEG = 20, STAR_MIN_PX = 3.5, GOLDEN = Math.PI * (3 - Math.sqrt(5)), EASE = 0.2;
const arcT = Float32Array.from({ length: ARC_SEG * 2 }, (_, k) => (Math.floor(k / 2) + k % 2) / ARC_SEG);
const arcBend = arcT.map(t => 2 * t * (1 - t));
/** Per mode: sprite scale; thread opacity (idle · lit · hover · dimmed); constellation line opacity (idle · lit · hover · dimmed);
 *  flow dot opacity; cluster wash; depth fade; largest sprite. */
const LOOK = {
  light: { star: 2.75, arc: 0.015, lit: 0.85, hot: 0.7, dim: 0.025, sib: 0.19, sibLit: 0.9, sibHot: 0.7, sibDim: 0.13, flow: 0.55, wash: 0.2, fog: 0.08, maxPx: 38 },
  dark: { star: 3.05, arc: 0.008, lit: 0.6, hot: 0.45, dim: 0.015, sib: 0.11, sibLit: 0.9, sibHot: 0.7, sibDim: 0.04, flow: 0.35, wash: 0.2, fog: 0.16, maxPx: 34 },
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
/** A deterministic, fine-grained nebula for the distant sky. */
function nebulaTexture(): THREE.CanvasTexture {
  const canvas = document.createElement("canvas"); canvas.width = 1024; canvas.height = 576;
  const ctx = canvas.getContext("2d")!, image = ctx.createImageData(canvas.width, canvas.height);
  let seed = 18349;
  const random = () => { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return (seed >>> 0) / 2 ** 32; };
  const fields = [7, 15, 32, 70, 145].map(n => ({ n, values: Float32Array.from({ length: (n + 1) ** 2 }, random) }));
  const noise = (field: typeof fields[number], x: number, y: number) => {
    const { n, values } = field, px = clamp(x, 0, 0.9999) * n, py = clamp(y, 0, 0.9999) * n;
    const ix = Math.floor(px), iy = Math.floor(py), fx = smooth(px - ix), fy = smooth(py - iy);
    const i = iy * (n + 1) + ix, a = values[i] * (1 - fx) + values[i + 1] * fx, b = values[i + n + 1] * (1 - fx) + values[i + n + 2] * fx;
    return a * (1 - fy) + b * fy;
  };
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const u = x / canvas.width, v = y / canvas.height, f = noise(fields[0], u, v), g = noise(fields[1], u, v);
    const detail = f * 0.43 + g * 0.28 + noise(fields[2], u, v) * 0.15 + noise(fields[3], u, v) * 0.09 + noise(fields[4], u, v) * 0.05;
    const center = 0.71 - u * 0.44 + Math.sin(u * 6.1) * 0.10 + (f - 0.5) * 0.16;
    const band = Math.exp(-Math.pow((v - center) / 0.19, 2));
    const cloud = band * Math.pow(Math.max(0, detail - 0.23), 1.9);
    const filament = Math.exp(-Math.pow((v - center + 0.09 * Math.sin(u * 8 + g * 3)) / 0.052, 2)) * Math.pow(detail, 3);
    const violet = 0.5 + 0.5 * Math.sin(u * 6.5 + g * 2.5), vignette = 1 - 0.44 * Math.hypot(u - 0.5, v - 0.5);
    const k = (y * canvas.width + x) * 4;
    image.data[k] = (8 + cloud * (44 + violet * 55) + filament * 25) * vignette;
    image.data[k + 1] = (12 + cloud * (77 - violet * 23) + filament * 38) * vignette;
    image.data[k + 2] = (24 + cloud * 112 + filament * 64) * vignette;
    image.data[k + 3] = 255;
  }
  ctx.putImageData(image, 0, 0);
  for (let k = 0; k < 780; k++) {
    const x = random() * canvas.width, y = random() * canvas.height, bright = random();
    const radius = bright > 0.97 ? 1.0 + random() * 0.7 : 0.25 + random() * 0.55;
    ctx.fillStyle = `rgba(${bright > 0.86 ? "255,225,174" : "174,207,255"},${0.09 + bright ** 3 * 0.75})`;
    ctx.beginPath(); ctx.arc(x, y, radius, 0, Math.PI * 2); ctx.fill();
    if (bright > 0.988) {
      ctx.strokeStyle = "rgba(196,217,255,.23)"; ctx.lineWidth = 0.6;
      ctx.beginPath(); ctx.moveTo(x - 3, y); ctx.lineTo(x + 3, y); ctx.moveTo(x, y - 3); ctx.lineTo(x, y + 3); ctx.stroke();
    }
  }
  const t = new THREE.CanvasTexture(canvas); t.colorSpace = THREE.SRGBColorSpace; t.generateMipmaps = false; t.minFilter = THREE.LinearFilter;
  return t;
}

/** The continuous gas disk is baked once; the entire texture and its real stars rotate together. */
function galaxyGasTexture(extent: number, arms: number, dark: boolean) {
  const canvas = document.createElement("canvas"); canvas.width = canvas.height = 768;
  const ctx = canvas.getContext("2d")!, image = ctx.createImageData(canvas.width, canvas.height);
  let seed = 14973;
  const random = () => { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return (seed >>> 0) / 2 ** 32; };
  const grids = [8, 19, 47, 109].map(n => ({ n, data: Float32Array.from({length:(n+1)**2},random) }));
  const sample = (g: typeof grids[number], x: number, y: number) => {
    const u = x*g.n, v = y*g.n, ix = Math.floor(u), iy = Math.floor(v), fx = smooth(u-ix), fy = smooth(v-iy), i = iy*(g.n+1)+ix;
    return (g.data[i]*(1-fx)+g.data[i+1]*fx)*(1-fy)+(g.data[i+g.n+1]*(1-fx)+g.data[i+g.n+2]*fx)*fy;
  };
  const side = canvas.width, scale = extent * 1.08;
  for (let y = 0; y < side; y++) for (let x = 0; x < side; x++) {
    const u = x/side, v = y/side, xx = (u-.5)*2*scale, zz = (v-.5)*2*scale, r = Math.hypot(xx,zz);
    const t = r/extent;
    if (t > 1.07) continue;
    const n = sample(grids[0],u,v)*.41 + sample(grids[1],u,v)*.29 + sample(grids[2],u,v)*.18 + sample(grids[3],u,v)*.12;
    const phase = Math.atan2(zz,xx) - SPIRAL_PITCH*Math.log(Math.max(r,17)/SPIRAL_ORIGIN) + (n-.5)*.31;
    const d = Math.abs(Math.atan2(Math.sin(phase*arms),Math.cos(phase*arms)))/arms;
    const width = .115 + .10*t;
    const arm = Math.exp(-Math.pow(d/width,2)), haze = Math.exp(-Math.pow(d/(width*2.8),2));
    const dustLane = .29*Math.exp(-Math.pow((d-width*.54)/(width*.16),2))*(1-n);
    const envelope = smooth(clamp((1.05-t)/.17,0,1))*(.95-.42*t);
    const nucleus = Math.exp(-Math.pow(r/(extent*.105),2));
    const light = Math.max(0,(arm*.80+haze*.20-dustLane)*envelope*(.20+n*.85) + nucleus*.53);
    const warmth = Math.exp(-r/(extent*.30));
    const purple = .5+.5*Math.sin(phase*arms*.45 + n*3.2);
    const k = (y*side+x)*4;
    image.data[k] = dark ? 79 + 130*warmth + 32*purple : 70 + 84*warmth;
    image.data[k+1] = dark ? 115 + 56*warmth : 79 + 26*warmth;
    image.data[k+2] = dark ? 205 - 90*warmth + 15*purple : 150 - 80*warmth;
    image.data[k+3] = Math.min(255, light*(dark?225:166));
  }
  ctx.putImageData(image,0,0);
  const texture = new THREE.CanvasTexture(canvas); texture.colorSpace = THREE.SRGBColorSpace;
  texture.minFilter = THREE.LinearFilter; texture.generateMipmaps = false;
  return texture;
}

// world-size sprites that fade with depth; additive (glow, dark) or alpha-blended (ink dots, light); a ring marks a generic rule
const STAR_VS = `attribute float aSize; attribute vec4 aColor; attribute float aMark;
uniform float uScale; uniform float uMinPx; uniform float uMaxPx; uniform float uFog; uniform float uPixelRatio;
varying vec3 vRGB; varying float vA; varying float vMark;
void main() {
  vec4 mv = modelViewMatrix * vec4(position, 1.0);
  float depth = max(1.0, -mv.z), px = aSize * uScale / depth, f = uFog * depth;
  float minPx = uMinPx * uPixelRatio, maxPx = uMaxPx * uPixelRatio;
  float shrink = minPx > 0.0 ? clamp(px / minPx, 0.0, 1.0) : 1.0;
  vRGB = aColor.rgb; vA = aColor.a * exp(-f * f) * shrink; vMark = aMark;
  gl_PointSize = aSize > 0.0 ? clamp(px, minPx, maxPx) : 0.0;
  gl_Position = aSize > 0.0 ? projectionMatrix * mv : vec4(2.0, 2.0, 2.0, 1.0);
}`;
const STAR_FS = `uniform sampler2D uTex; uniform float uAdd; uniform float uAlpha; varying vec3 vRGB; varying float vA; varying float vMark;
void main() {
  float d = length(gl_PointCoord - 0.5), a = texture2D(uTex, gl_PointCoord).a;
  // mark 1: a thin ring (generic rule); mark 2: a wider, stronger ring round a building block, like a map symbol
  float hub = step(1.5, vMark), ring = step(0.5, vMark) * smoothstep(mix(0.022, 0.026, hub), 0.0, abs(d - mix(0.3, 0.33, hub)));
  float k = min(1.0, a + ring * mix(0.42, 0.55, hub));
  if (k < 0.004) discard;
  if (uAdd > 0.5) { gl_FragColor = vec4(vRGB * vA * k * uAlpha, 1.0); return; }
  // light: a printed dot whose rim is a shade darker; rings in the same darker ink
  float rim = smoothstep(0.14, 0.19, d) * (1.0 - smoothstep(0.21, 0.25, d));
  gl_FragColor = vec4(vRGB * (1.0 - 0.38 * max(rim, ring)), vA * k * uAlpha);
}`;
// One instanced billboard draw for the soft glows, instead of a sprite/material per galaxy.
const HAZE_VS = `attribute vec3 aCenter; attribute vec2 aScale; attribute vec4 aTint;
varying vec2 vUv; varying vec4 vTint;
void main() {
  vec4 mv = modelViewMatrix * vec4(aCenter, 1.0);
  mv.xy += position.xy * aScale;
  vUv = uv; vTint = aTint;
  gl_Position = projectionMatrix * mv;
}`;
const HAZE_FS = `uniform sampler2D uTex; uniform float uAdd; uniform float uDecor;
varying vec2 vUv; varying vec4 vTint;
void main() {
  float a = texture2D(uTex, vUv).a * vTint.a * uDecor;
  if (a < .002) discard;
  gl_FragColor = uAdd > .5 ? vec4(vTint.rgb * a, 1.0) : vec4(vTint.rgb, a);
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
interface Lab { el: HTMLDivElement; pos: THREE.Vector3; star?: number; prio: number; anchor: "above" | "right"; w: number; h: number; id?: string; back?: boolean; minor?: boolean; kind?: "pack" | "core" | "hub" | "member" }
interface Anim { t0: number; ms: number; from: Float32Array; to: Float32Array; delay: Float32Array; arcsIn?: boolean }

export function createScene(host: HTMLElement, labelHost: HTMLElement, ev: SceneEvents): SceneApi | null {
  if (typeof WebGLRenderingContext === "undefined") return null; // no WebGL at all (old browser, tests)
  let renderer: THREE.WebGLRenderer;
  // alpha: light mode clears to transparent so the chart paper (CSS) shows through
  try { renderer = new THREE.WebGLRenderer({ antialias: false, powerPreference: "high-performance", alpha: true }); } catch { return null; }
  const reduce = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
  const maxPR = Math.min(window.devicePixelRatio || 1, 1.5);
  const uPixelRatio = { value: maxPR };
  let width = 1, height = 1, qualityStart = 0, qualityFrames = 0, qualityGood = 0;
  renderer.setPixelRatio(uPixelRatio.value);
  const canvas = renderer.domElement;
  canvas.setAttribute("role", "img");
  canvas.setAttribute("aria-label", "3D map of the indicator catalogue. Drag to turn, scroll to zoom, click a star.");
  host.appendChild(canvas);
  const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(FOV_WIDE, 1, 0.5, 6000);
  const controls = new OrbitControls(camera, canvas);
  Object.assign(controls, { enableDamping: true, dampingFactor: 0.07, rotateSpeed: 0.55, zoomSpeed: 0.9, panSpeed: 0.7, zoomToCursor: true, autoRotateSpeed: 0.08 });

  // dark: a bright core fading to a long glow; light: an ink dot with a crisp edge and a soft halo
  const glowTex = sprite([[0, 1], [0.09, 0.92], [0.18, 0.46], [0.3, 0.17], [0.48, 0.05], [0.7, 0.012], [1, 0]]);
  const markerTex = sprite([[0, 1], [0.16, 1], [0.24, 0.62], [0.36, 0.15], [0.65, 0.015], [1, 0]]);
  const dotTex = sprite([[0, 1], [0.17, 1], [0.21, 0.85], [0.25, 0.22], [0.4, 0.08], [0.65, 0.02], [1, 0]]);
  const hazeTex = sprite([[0, 0.62], [0.16, 0.34], [0.38, 0.12], [0.62, 0.035], [1, 0]]);
  const milkyWay = new THREE.TextureLoader().load(milkyWayUrl); milkyWay.colorSpace = THREE.SRGBColorSpace;
  const uStarScale = { value: 1 }; let starBoost = 1; // stars only: an opened cluster in the universe shows its stars at full size
  const uScale = { value: 1 }, uFog = { value: 0.0008 }, uReveal = { value: 1 }, uTime = { value: 0 }, uDecor = { value: 1 };
  const starMat = (tex: THREE.Texture, add: boolean, minPx: number, maxPx: number) => new THREE.ShaderMaterial({ vertexShader: STAR_VS, fragmentShader: STAR_FS,
    uniforms: { uTex: { value: tex }, uScale, uFog, uAdd: { value: add ? 1 : 0 }, uMinPx: { value: minPx }, uMaxPx: { value: maxPx }, uPixelRatio, uAlpha: { value: 1 } },
    transparent: true, depthWrite: false, depthTest: false, blending: add ? THREE.AdditiveBlending : THREE.NormalBlending });
  const lineMat = (add: boolean, dash = false) => new THREE.ShaderMaterial({ vertexShader: LINE_VS, fragmentShader: LINE_FS, uniforms: { uAdd: { value: add ? 1 : 0 }, uReveal, uDash: { value: dash ? 1 : 0 }, uTime, uMul: { value: 1 } },
    transparent: true, depthWrite: false, depthTest: false, blending: add ? THREE.AdditiveBlending : THREE.NormalBlending });
  type Glow = { pos: number[]; size: number[]; colour: readonly number[]; alpha: number };
  let hazeCenters: THREE.InstancedBufferAttribute | null = null;
  const hazeBatch = (glows: Glow[], dark: boolean) => {
    const g = new THREE.InstancedBufferGeometry();
    g.setIndex([0, 1, 2, 0, 2, 3]);
    g.setAttribute("position", new THREE.Float32BufferAttribute([-0.5,-0.5,0, 0.5,-0.5,0, 0.5,0.5,0, -0.5,0.5,0], 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute([0,0, 1,0, 1,1, 0,1], 2));
    hazeCenters = new THREE.InstancedBufferAttribute(Float32Array.from(glows.flatMap(g => g.pos)), 3).setUsage(THREE.DynamicDrawUsage);
    g.setAttribute("aCenter", hazeCenters);
    g.setAttribute("aScale", new THREE.InstancedBufferAttribute(Float32Array.from(glows.flatMap(g => g.size)), 2));
    g.setAttribute("aTint", new THREE.InstancedBufferAttribute(Float32Array.from(glows.flatMap(g => [...g.colour, g.alpha])), 4));
    g.instanceCount = glows.length;
    const m = new THREE.ShaderMaterial({ vertexShader: HAZE_VS, fragmentShader: HAZE_FS, uniforms: { uTex: { value: hazeTex }, uAdd: { value: dark ? 1 : 0 }, uDecor },
      transparent: true, depthWrite: false, depthTest: false, blending: dark ? THREE.AdditiveBlending : THREE.NormalBlending });
    materials.push(m);
    const mesh = new THREE.Mesh(g, m); mesh.frustumCulled = false; mesh.renderOrder = -3;
    return mesh;
  };

  let nebula: THREE.CanvasTexture | null = null;
  let sky: Sky | null = null, index = new Map<string, number>(), objects: THREE.Object3D[] = [], materials: THREE.Material[] = [];
  let labels: Lab[] = [], dynamic: Lab[] = [], unfoldLabels: Lab[] = [];
  let arcLocal = new Uint8Array(0);
  let rotateOn = false, dragging = false;
  let lineOn = { threads: true, relatives: true, arches: false }, lineObjs: { threads: THREE.Object3D[]; relatives: THREE.Object3D[]; arches: THREE.Object3D[] } = { threads: [], relatives: [], arches: [] };
  const applyLines = () => { for (const k of ["threads", "relatives", "arches"] as const) for (const o of lineObjs[k]) o.visible = lineOn[k] && (o.userData.show ?? true); };
  let starGeo: THREE.BufferGeometry | null = null, arcGeo: THREE.BufferGeometry | null = null, sibGeo: THREE.BufferGeometry | null = null, flowGeo: THREE.BufferGeometry | null = null;
  let stars: THREE.Points | null = null;
  // threads into the core (arcs) and constellation lines (sibs): endpoints, current and target opacity; stars likewise
  let arcLinks: Sky["links"] = [], arcFrom = new Int32Array(0), arcTo = new Int32Array(0), arcCur = new Float32Array(0), arcTgt = new Float32Array(0), arcK = new Float32Array(0);
  let sibLinks: Sky["links"] = [], sibFrom = new Int32Array(0), sibTo = new Int32Array(0), sibCur = new Float32Array(0), sibTgt = new Float32Array(0);
  let flowPhase = new Float32Array(0), base = new Float32Array(0), cur = new Float32Array(0), starAlpha = new Float32Array(0), starTgt = new Float32Array(0), arcAlphaBase = new Float32Array(0);
  let density = 1, skyR = 100, arcFade = 1, fading = false, look: (typeof LOOK)[keyof typeof LOOK] = LOOK.light;
  let selected: string | null = null, hoverId: string | null = null, galaxyFocus: string | null = null, unfolded: string | null = null, pts: THREE.Vector3[] = [];
  let members = new Map<string, number[]>(), anim: Anim | null = null;
  let stageNear: readonly string[] = [];
  let orbitTime = 0, motionTime = 0, lastFrame = performance.now();
  let orbitPositions = new Float32Array(0);
  let orbits = new Map<string, { initial: THREE.Vector3; center: THREE.Vector3; axis: THREE.Vector3; washIndex: number; labelOffset: number; members: number[]; rate: number; radius: number }>();
  let updateArches = () => {};
  let coreBall: THREE.Points | null = null, galaxyDisk: THREE.Points | null = null, gasDisk: THREE.Mesh | null = null;
  let gasTexture: THREE.CanvasTexture | null = null;
  const gasTilt = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(1,0,0), -Math.PI/2-SPIRAL_TILT);
  const moonQuaternion = new THREE.Quaternion(), galaxyAxis = new THREE.Vector3(0, Math.cos(SPIRAL_TILT), -Math.sin(SPIRAL_TILT));
  const orbitVector = new THREE.Vector3(), orbitTurn = new THREE.Quaternion();
  const moveOrbits = () => {
    orbitPositions.set(base);
    for (const o of orbits.values()) {
      orbitTurn.setFromAxisAngle(o.axis, orbitTime * o.rate);
      o.center.copy(o.initial).applyQuaternion(orbitTurn);
      if (hazeCenters && o.washIndex >= 0) hazeCenters.setXYZ(o.washIndex, o.center.x, o.center.y, o.center.z);
      moonQuaternion.setFromAxisAngle(galaxyAxis, orbitTime * .065);
      for (const i of o.members) {
        orbitVector.fromArray(base, i * 3).sub(o.initial).applyQuaternion(moonQuaternion).add(o.initial).applyQuaternion(orbitTurn).toArray(orbitPositions, i * 3);
      }
    }
    for (const l of labels) {
      if (l.kind !== "pack" || !l.id) continue;
      const o = orbits.get(l.id)!;
      l.pos.copy(o.center); l.pos.y += o.labelOffset;
    }
    galaxyDisk?.quaternion.setFromAxisAngle(galaxyAxis, orbitTime * SPIRAL_RATE);
    if (gasDisk) gasDisk.quaternion.setFromAxisAngle(galaxyAxis, orbitTime * SPIRAL_RATE).multiply(gasTilt);
    if (hazeCenters) hazeCenters.needsUpdate = true;
    updateArches();
  };
  const centre = new THREE.Vector3();
  let flight: { t0: number; ms: number; from: THREE.Vector3; to: THREE.Vector3; cam0: THREE.Vector3; cam1: THREE.Vector3 } | null = null;
  const fly = (to: THREE.Vector3, cam1: THREE.Vector3, ms: number) => {
    if (reduce) { controls.target.copy(to); camera.position.copy(cam1); flight = null; return; }
    flight = { t0: performance.now(), ms, from: controls.target.clone(), to: to.clone(), cam0: camera.position.clone(), cam1: cam1.clone() };
  };
  // dragging hands the camera back to the viewer: a pending glide stops and there is nothing to ease back to
  controls.addEventListener("start", () => { flight = null; dragging = true; });
  controls.addEventListener("end", () => { dragging = false; });

  const resize = () => {
    const w = width = host.clientWidth || 1, h = height = host.clientHeight || 1;
    renderer.setSize(w, h, false); canvas.style.width = "100%"; canvas.style.height = "100%";
    camera.aspect = w / h; camera.fov = camera.aspect < 1 ? FOV_TALL : FOV_WIDE; camera.updateProjectionMatrix();
    uScale.value = (h * uPixelRatio.value) / (2 * Math.tan((camera.fov * DEG) / 2));
  };
  const overviewDir = () => { const el = camera.aspect < 1 ? OVERVIEW_EL_TALL : OVERVIEW_EL; return new THREE.Vector3(0, Math.sin(el), Math.cos(el)); };
  /** The nearest distance along `dir` at which every framing point projects inside the margin (binary search). */
  const fitDistance = (dir: THREE.Vector3, at = centre, points = pts, lim = camera.aspect < 1 ? 0.8 : 0.83) => {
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
    lineObjs = { threads: [], relatives: [], arches: [] };
    orbits.clear(); updateArches = () => {}; coreBall = null; galaxyDisk = null; gasDisk = null; gasTexture?.dispose(); gasTexture = null; hazeCenters = null;
    stars = null; starGeo = null; arcGeo = null; sibGeo = null; flowGeo = null; anim = null; unfolded = null;
  };
  const label = (text: string, sub: string, cls: string, pos: THREE.Vector3, prio: number, anchor: Lab["anchor"], colour?: string, star?: number): Lab => {
    const el = document.createElement("div"); el.className = `cos-lab ${cls}`;
    const t = document.createElement("span"); t.className = "t"; t.textContent = text; el.appendChild(t);
    if (sub) { const s = document.createElement("span"); s.className = "s"; s.textContent = sub; el.appendChild(s); }
    if (colour) el.style.setProperty("--pk", colour);
    if (star !== undefined) { el.classList.add("pick"); el.addEventListener("click", () => { if (sky) { const node = sky.stars[star]; if (!galaxyFocus) ev.pickGalaxy(node.group); else ev.pick(node.id); } }); } // a star's name selects it
    labelHost.appendChild(el);
    return { el, pos, star, prio, anchor, w: el.offsetWidth, h: el.offsetHeight };
  };
  /** Line segments with per-vertex colour and alpha. */
  const lines = (pos: Float32Array, col: Float32Array, alpha: Float32Array, add: boolean, along = new Float32Array(alpha.length), dash = false) => {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(pos, 3).setUsage(THREE.DynamicDrawUsage)); g.setAttribute("aColor", new THREE.BufferAttribute(col, 3)); g.setAttribute("aAlpha", new THREE.BufferAttribute(alpha, 1));
    g.setAttribute("aT", new THREE.BufferAttribute(along, 1)); // 0 at the line's start, 1 at its end
    const m = lineMat(add, dash); materials.push(m);
    const l = new THREE.LineSegments(g, m); l.frustumCulled = false;
    return l;
  };
  /** Threads as Béziers from each star up and over into its core star; constellation lines straight; both from current positions. */
  const writeLines = () => {
    if (arcGeo && lineOn.threads) {
      const p = arcGeo.getAttribute("position") as THREE.BufferAttribute, lp = p.array as Float32Array;
      let w = 0;
      for (let i = 0; i < arcFrom.length; i++) {
        const a = arcFrom[i] * 3, b = arcTo[i] * 3, x = cur[a], y = cur[a + 1], z = cur[a + 2];
        const dx = cur[b] - x, dy = cur[b + 1] - y, dz = cur[b + 2] - z;
        const lift = arcLinks[i].arc && !arcLocal[i] ? Math.sqrt(dx * dx + dy * dy + dz * dz) * 0.34 : 0;
        for (let k = 0; k < arcT.length; k++) {
          const t = arcT[k];
          lp[w++] = x + dx * t; lp[w++] = y + dy * t + lift * arcBend[k]; lp[w++] = z + dz * t;
        }
      }
      p.needsUpdate = true;
    }
    if (sibGeo && lineOn.relatives) {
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
      arcTgt[i] = ends * (lit ? look.lit * litK : h ? look.hot * hotK : sel ? 0 : look.arc * density * (arcLocal[i] ? 0.25 : 1));
      arcK[i] = ends * (lit || h ? 1 : sel ? 0 : 0.12);
    }
    for (let i = 0; i < sibFrom.length; i++) {
      const l = sibLinks[i], lit = sel !== null && (l.from === sel || l.to === sel), h = hot !== null && (l.from === hot || l.to === hot);
      sibTgt[i] = Math.min(starTgt[sibFrom[i]], starTgt[sibTo[i]]) * (lit ? look.sibLit * litK : h ? look.sibHot * hotK : sel ? 0 : look.sib * (galaxyFocus ? 2.8 : 1));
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
  const stepFade = (dt: number) => {
    let moving = false;
    const amount = 1 - Math.pow(1 - EASE, dt / (1000 / 60));
    const ease = (c: Float32Array, t: Float32Array) => { for (let i = 0; i < c.length; i++) { const d = t[i] - c[i]; if (Math.abs(d) > 0.002) { c[i] += d * amount; moving = true; } else c[i] = t[i]; } };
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
    if (!flowGeo || sky?.theme.mode !== "dark" || !lineOn.threads) return;
    const p = flowGeo.getAttribute("position") as THREE.BufferAttribute, c = flowGeo.getAttribute("aColor") as THREE.BufferAttribute;
    const pp = p.array as Float32Array, cc = c.array as Float32Array;
    for (let i = 0; i < arcFrom.length; i++) {
      const a = arcFrom[i] * 3, b = arcTo[i] * 3, d = Math.hypot(cur[b] - cur[a], cur[b + 1] - cur[a + 1], cur[b + 2] - cur[a + 2]);
      const u = (flowPhase[i] + t / (2600 + (i % 7) * 260)) % 1, s = 1 - u; // from the block (b) out to the indicator (a)
      const cx = (cur[a] + cur[b]) / 2, cy = (cur[a + 1] + cur[b + 1]) / 2 + (arcLinks[i].arc && !arcLocal[i] ? d * 0.34 : 0), cz = (cur[a + 2] + cur[b + 2]) / 2;
      pp[i * 3] = bez(cur[a], cx, cur[b], s); pp[i * 3 + 1] = bez(cur[a + 1], cy, cur[b + 1], s); pp[i * 3 + 2] = bez(cur[a + 2], cz, cur[b + 2], s);
      cc[i * 4 + 3] = look.flow * arcK[i] * arcFade * Math.sin(Math.PI * u);
    }
    p.needsUpdate = true; c.needsUpdate = true;
  };

  // picking: the visible star nearest the pointer ray, relative to its size
  const raycaster = new THREE.Raycaster(), pointer = new THREE.Vector2();
  const pointerRay = (cx: number, cy: number) => {
    const r = canvas.getBoundingClientRect();
    pointer.set(((cx - r.left) / r.width) * 2 - 1, -((cy - r.top) / r.height) * 2 + 1);
    raycaster.setFromCamera(pointer, camera);
    return r;
  };
  const clusterSphere = new THREE.Sphere(), hit = new THREE.Vector3();
  const pickCluster = (cx: number, cy: number) => {
    if (!sky || galaxyFocus || selected || anim) return null;
    pointerRay(cx, cy);
    let nearest = Infinity, chosen: string | null = null;
    for (const [id, orbit] of orbits) {
      clusterSphere.set(orbit.center, orbit.radius * .75);
      if (raycaster.ray.intersectSphere(clusterSphere, hit)) {
        const distance = camera.position.distanceToSquared(hit);
        if (distance < nearest) { nearest = distance; chosen = id; }
      }
    }
    if (!chosen && sky.core.count) {
      clusterSphere.set(centre, sky.core.radius);
      if (raycaster.ray.intersectsSphere(clusterSphere)) chosen = "core";
    }
    return chosen;
  };
  const pick = (cx: number, cy: number): string | null => {
    if (!stars || !sky) return null;
    const r = pointerRay(cx, cy), list = sky.stars;
    // about 9 screen pixels at the target's depth, whatever the zoom
    const perPx = (2 * camera.position.distanceTo(controls.target) * Math.tan((camera.fov * DEG) / 2)) / Math.max(1, r.height);
    raycaster.params.Points = { threshold: Math.max(0.4, 9 * perPx) };
    stars.geometry.computeBoundingSphere();
    const hits = raycaster.intersectObject(stars).filter((h) => h.index !== undefined && starTgt[h.index] > 0.15);
    if (!hits.length) return null;
    hits.sort((a, b) => (a.distanceToRay ?? 0) / list[a.index!].size - (b.distanceToRay ?? 0) / list[b.index!].size);
    return list[hits[0].index!].id;
  };
  let down: [number, number] | null = null, pointerPos: [number, number] | null = null, hoverDirty = false, lastHoverCheck = 0;
  let hoverScreen: [number, number] | null = null;
  const clearHover = () => {
    if (hoverId !== null) { hoverId = null; retarget(); ev.hover(null, 0, 0); }
    hoverScreen = null;
    canvas.style.cursor = dragging ? "grabbing" : "grab";
  };
  const onMove = (e: PointerEvent) => { pointerPos = [e.clientX, e.clientY]; hoverDirty = true; };
  const updateHover = (now: number, moving: boolean) => {
    if (dragging || flight || anim) { clearHover(); return; }
    if (!pointerPos || !(hoverDirty || moving) || now - lastHoverCheck < 50) return;
    lastHoverCheck = now; hoverDirty = false;
    const [x, y] = pointerPos, id = pick(x, y), changed = id !== hoverId;
    if (!id) { clearHover(); if (pickCluster(x, y)) canvas.style.cursor = "pointer"; return; }
    canvas.style.cursor = "pointer";
    if (changed) { hoverId = id; retarget(); }
    const i = index.get(id)!, r = canvas.getBoundingClientRect(), p = orbitVector.fromArray(cur, i * 3).project(camera);
    const sx = r.left + ((p.x + 1) / 2) * r.width, sy = r.top + ((1 - p.y) / 2) * r.height;
    const pos: [number, number] = p.z < 1 && Number.isFinite(sx) && Number.isFinite(sy) ? [sx, sy] : [x, y];
    if (changed || !hoverScreen || Math.hypot(pos[0] - hoverScreen[0], pos[1] - hoverScreen[1]) >= 2) {
      hoverScreen = pos; ev.hover(id, ...pos);
    }
  };
  const onDown = (e: PointerEvent) => { down = [e.clientX, e.clientY]; };
  const onUp = (e: PointerEvent) => {
    if (down && Math.hypot(e.clientX - down[0], e.clientY - down[1]) < 5) {
      const star = pick(e.clientX, e.clientY);
      if (star && sky) { if (!galaxyFocus && !selected) ev.pickGalaxy(sky.stars[index.get(star)!].group); else ev.pick(star); }
      else { const cluster = pickCluster(e.clientX, e.clientY); if (cluster) ev.pickGalaxy(cluster); }
    }
    down = null; hoverDirty = true;
  };
  const onLeave = () => { pointerPos = null; hoverDirty = false; clearHover(); };
  canvas.addEventListener("pointermove", onMove); canvas.addEventListener("pointerdown", onDown); canvas.addEventListener("pointerup", onUp); canvas.addEventListener("pointerleave", onLeave);

  // each frame: camera flight, star moves, fades, flow, controls, render, then the labels by priority, each giving way to any it overlaps
  const v = new THREE.Vector3();
  let raf = 0;
  const frame = (now: number) => {
    raf = requestAnimationFrame(frame);
    const elapsed = Math.max(0, now - lastFrame), dt = Math.min(100, elapsed); lastFrame = now;
    const blend = 1 - Math.pow(0.88, dt / (1000 / 60));
    uStarScale.value += (uScale.value * (galaxyFocus ? starBoost : 1.4) - uStarScale.value) * blend;
    if (flight) {
      const k = clamp((now - flight.t0) / flight.ms, 0, 1), e = easeInOut(k);
      controls.target.lerpVectors(flight.from, flight.to, e); camera.position.lerpVectors(flight.cam0, flight.cam1, e);
      if (k >= 1) flight = null;
    }
    stepAnim(now);
    if (fading) fading = stepFade(dt);
    const active = rotateOn && !reduce;
    const revolving = active && !selected && !galaxyFocus && !flight && !anim;
    if (revolving) {
      orbitTime += dt / 1000;
      moveOrbits(); cur.set(orbitPositions); positionsChanged();
    }
    if (active) {
      motionTime += dt; uTime.value = motionTime * 0.00055;
      if (coreBall) coreBall.rotation.y = motionTime * 0.00016;
    }
    const decorTarget = galaxyFocus || selected ? (look === LOOK.light ? 0.045 : 0.015) : 1;
    if (gasDisk) (gasDisk.material as THREE.MeshBasicMaterial).opacity = uDecor.value * (look === LOOK.dark ? 0.58 : 0.6);
    uDecor.value += (decorTarget - uDecor.value) * (reduce ? 1 : blend);
    if (!reduce && (active || anim)) stepFlow(motionTime);
    controls.autoRotate = revolving && !dragging;
    controls.dampingFactor = 1 - Math.pow(0.93, dt / (1000 / 60));
    const cameraMoved = controls.update(dt / 1000);
    renderer.render(scene, camera);
    updateHover(now, revolving || cameraMoved);

    // Lower render resolution only when a sustained frame budget is missed. HTML labels stay full-resolution.
    if (revolving && elapsed < 200 && !document.hidden) {
      if (!qualityStart) { qualityStart = now; qualityFrames = 0; }
      qualityFrames++;
      if (now - qualityStart >= 1200) {
        const average = (now - qualityStart) / qualityFrames;
        const oldPR = uPixelRatio.value;
        let newPR = oldPR;
        if (average > 21.5) { newPR = Math.max(0.65, oldPR * 0.83); qualityGood = 0; }
        else if (average < 18) {
          qualityGood += now - qualityStart;
          if (qualityGood >= 12000) { newPR = Math.min(maxPR, oldPR + 0.08); qualityGood = 0; }
        } else qualityGood = 0;
        if (Math.abs(oldPR - newPR) > 0.005) {
          uPixelRatio.value = newPR;
          renderer.setPixelRatio(newPR);
          uScale.value *= newPR / oldPR; uStarScale.value *= newPR / oldPR;
        }
        qualityStart = now; qualityFrames = 0;
      }
    } else { qualityStart = 0; qualityGood = 0; }
    const w = width, h = height, dist = camera.position.distanceTo(controls.target);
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
        || (selected !== null && (l.kind === "member" || l.kind === "pack" || l.kind === "core" || l.kind === "hub"));
      let show = !quiet && (l.star === undefined || starTgt[l.star] > .15) && v.z < 1 && Math.abs(v.x) < 1.1 && Math.abs(v.y) < 1.1 && !(anim && l.star !== undefined && !unfolded);
      const x = ((v.x + 1) / 2) * w, y = ((1 - v.y) / 2) * h;
      if (!l.w) continue; // hidden labels have no footprint
      const rx = clamp(l.anchor === "above" ? x - l.w / 2 : x + 8, 8, Math.max(8, w - l.w - 8));
      const ry = clamp(l.anchor === "above" ? y - l.h : y - l.h / 2, 8, Math.max(8, h - l.h - 44));
      if (show) show = !placed.some((p) => rx < p[0] + p[2] + 6 && rx + l.w + 6 > p[0] && ry < p[1] + p[3] && ry + l.h > p[1]);
      if (show) placed.push([rx, ry, l.w, l.h]);
      l.el.classList.toggle("on", show);
      if (show) { l.el.style.transform = `translate3d(${rx.toFixed(1)}px, ${ry.toFixed(1)}px, 0)`; if (l.back !== undefined) l.el.classList.toggle("far", far); }
    }
  };
  raf = requestAnimationFrame(frame); // first frame on the next tick, once every helper below is defined

  /** Put each name beside its own star, trying the other side when a long name would overlap. */
  const screen = (i: number) => { v.set(cur[i * 3], cur[i * 3 + 1], cur[i * 3 + 2]).project(camera); return { x: ((v.x + 1) / 2) * width, y: ((1 - v.y) / 2) * height, ok: v.z < 1 && Math.abs(v.x) < 1.2 && Math.abs(v.y) < 1.2 }; };
  const hideLab = (l: Lab) => l.el.classList.remove("on");
  const callout = (w: number, h: number): [number, number, number, number][] => {
    const sel = dynamic[0];
    if (!sel || sel.star === undefined) return [];
    const S = screen(sel.star);
    if (!S.ok) { dynamic.forEach(hideLab); return []; }
    for (const l of dynamic) if (!l.w) { l.w = l.el.offsetWidth; l.h = l.el.offsetHeight; }
    const dark = sky?.theme.mode === "dark";
    const sx = clamp(S.x + (dark ? 30 : 15), 8, Math.max(8, w - sel.w - 8));
    const sy = clamp(S.y - sel.h / 2, 8, Math.max(8, h - sel.h - 45));
    sel.el.style.transform = `translate3d(${sx.toFixed(1)}px, ${sy.toFixed(1)}px, 0)`;
    sel.el.classList.add("on");
    const rects: [number, number, number, number][] = [[S.x - 32, S.y - 32, 64, 64], [sx - 5, sy - 5, sel.w + 10, sel.h + 10]];
    for (const l of dynamic.slice(1)) {
      const p = screen(l.star!);
      const positions = [[p.x + 9, p.y - l.h / 2], [p.x - l.w - 9, p.y - l.h / 2], [p.x - l.w / 2, p.y + 10], [p.x - l.w / 2, p.y - l.h - 10]];
      const point = p.ok ? positions.find(([x, y]) => x >= 4 && x + l.w < w - 4 && y >= 4 && y + l.h < h - 44 && !rects.some(r => x < r[0] + r[2] + 5 && x + l.w + 5 > r[0] && y < r[1] + r[3] + 5 && y + l.h + 5 > r[1])) : undefined;
      if (!point) { hideLab(l); continue; }
      const [x, y] = point;
      l.el.style.transform = `translate3d(${x.toFixed(1)}px, ${y.toFixed(1)}px, 0)`;
      l.el.classList.add("on"); rects.push([x, y, l.w, l.h]);
    }
    return rects;
  };
  /** Where a cluster's stars sit when it is unfolded: its own web, flattened onto a plane facing a camera at `dir` and enlarged so
   *  every name has room; relatives stay next to each other. A cluster without spread falls back to a sunflower. */
  const unfoldTarget = (id: string, dir: THREE.Vector3) => {
    const g = id === "core" ? sky!.core : sky!.galaxies.find((x) => x.id === id)!, idx = members.get(id) ?? [], to = orbitPositions.slice(), c0 = id === "core" ? new THREE.Vector3(...sky!.core.center) : orbits.get(id)!.center;
    const f = dir.clone().negate(), right = new THREE.Vector3().crossVectors(f, new THREE.Vector3(0, 1, 0)).normalize(), up = new THREE.Vector3().crossVectors(right, f).normalize();
    const R = Math.max(g.radius * 1.4, 6.2 * Math.sqrt(idx.length));
    // the web lies mostly in its horizontal plane (the layout flattens height): read it from above, x across and z up the screen
    const flat = idx.map((i) => [base[i * 3] - g.center[0], base[i * 3 + 2] - g.center[2]] as [number, number]);
    const reach = Math.max(1e-6, ...flat.map(([x, z]) => Math.hypot(x, z)));
    idx.forEach((i, k) => {
      let [x, y] = reach > 1e-3 ? [flat[k][0] / reach, -flat[k][1] / reach] : [0, 0];
      if (reach <= 1e-3) { const r = Math.sqrt((k + 0.5) / idx.length), th = k * GOLDEN; [x, y] = [Math.cos(th) * r, Math.sin(th) * r]; }
      for (let c = 0; c < 3; c++) to[i * 3 + c] = c0.getComponent(c) + (right.getComponent(c) * x + up.getComponent(c) * y) * R;
    });
    return { to, R, g, idx };
  };
  const galaxyDir = (out: readonly number[]) => new THREE.Vector3(out[0] * Math.cos(GALAXY_EL), Math.sin(GALAXY_EL), out[2] * Math.cos(GALAXY_EL)).normalize();
  const clearUnfold = () => { for (const l of unfoldLabels) l.el.remove(); unfoldLabels = []; };

  const api: SceneApi = {
    setSky(next, keepCamera = false) {
      const keepUnfold = keepCamera ? galaxyFocus : null;
      const pose = keepCamera && sky ? api.captureView() : undefined, keepSelected = selected, keepNear = stageNear;
      clearSky(); sky = next; index = new Map(next.stars.map((s, i) => [s.id, i]));
      const th = next.theme, dark = th.mode === "dark";
      look = LOOK[th.mode];
      renderer.setClearColor(srgb(th.sky), dark ? 1 : 0);
      scene.background = dark ? (nebula ??= nebulaTexture()) : null; // light: transparent, so the paper (CSS) shows
      const n = next.stars.length;
      base = new Float32Array(n * 3); next.stars.forEach((s, i) => base.set(s.pos, i * 3)); cur = base.slice(); orbitPositions = base.slice();
      if (!keepCamera) { orbitTime = 0; motionTime = 0; }
      members = new Map();
      next.stars.forEach((s, i) => { (members.get(s.group) ?? members.set(s.group, []).get(s.group)!).push(i); });
      for (const list of members.values()) list.sort((a, b) => next.stars[b].size - next.stars[a].size || next.stars[a].id.localeCompare(next.stars[b].id));
      const glows: Glow[] = [];
      // A far stellar field gives the orbits depth even while the camera is still.
      if (dark) {
        const N = 2600, R = (next.ringRadius || 80) * 7, p = new Float32Array(N * 3), c = new Float32Array(N * 4), z = new Float32Array(N), mk = new Float32Array(N);
        for (let k = 0; k < N; k++) {
          const u = fnv(`dust${k}`) / 2 ** 32, v = fnv(`dust${k}v`) / 2 ** 32, w = fnv(`dust${k}w`) / 2 ** 32;
          const th2 = 2 * Math.PI * u, ph = Math.acos(2 * v - 1), r = R * (0.85 + 0.3 * w);
          p.set([r * Math.sin(ph) * Math.cos(th2), r * Math.cos(ph), r * Math.sin(ph) * Math.sin(th2)], k * 3);
          const warm = w > 0.84 ? [1, 0.88, 0.65] : w < 0.30 ? [0.56, 0.75, 1] : [0.82, 0.88, 1];
          c.set([...warm, 0.36 + 0.60 * w * w], k * 4); z[k] = (0.7 + 2.6 * w * w * w) * (R / 260); // world size: about 1 to 4 px at that distance
        }
        const dg = new THREE.BufferGeometry();
        dg.setAttribute("position", new THREE.BufferAttribute(p, 3)); dg.setAttribute("aColor", new THREE.BufferAttribute(c, 4));
        dg.setAttribute("aSize", new THREE.BufferAttribute(z, 1)); dg.setAttribute("aMark", new THREE.BufferAttribute(mk, 1));
        const dm = starMat(glowTex, true, 0.8, 4); dm.uniforms.uFog = { value: 0 }; materials.push(dm); // far away by design: no depth fade
        const dust = new THREE.Points(dg, dm); dust.frustumCulled = false; dust.renderOrder = -4; objects.push(dust);
        // A mapped celestial sphere turns with the view, adding real sky detail to the softer nebula.
        const skyMaterial = new THREE.MeshBasicMaterial({ map: milkyWay, side: THREE.BackSide, transparent: true,
          opacity: .74, depthWrite: false, depthTest: false, blending: THREE.AdditiveBlending });
        const dome = new THREE.Mesh(new THREE.SphereGeometry(R * 2.2, 40, 24), skyMaterial);
        dome.rotation.set(.28, .8, .51); dome.frustumCulled = false; dome.renderOrder = -6;
        materials.push(skyMaterial); objects.push(dome);
        // Distant diffuse clouds give the moving stars a backdrop with parallax.
        const clouds = [
          { pos: [-0.45, 0.28, -0.62], color: [0.18, 0.32, 0.77], size: 0.95 },
          { pos: [0.50, -0.23, -0.72], color: [0.40, 0.20, 0.68], size: 0.92 },
          { pos: [0.34, 0.35, 0.68], color: [0.17, 0.38, 0.63], size: 1.05 },
          { pos: [-0.50, -0.15, 0.58], color: [0.44, 0.24, 0.45], size: 0.85 },
        ];
        for (const cloud of clouds) {
          glows.push({ pos: cloud.pos.map(x => x * R), size: [R * cloud.size, R * cloud.size * 0.52], colour: cloud.color, alpha: 0.16 });
        }
      }
      // A single coherent galaxy. The decorative dust follows the same logarithmic arms as the categories.
      for (const g of next.galaxies) {
        orbits.set(g.id, { initial: new THREE.Vector3(...g.center), center: new THREE.Vector3(...g.center),
          axis: new THREE.Vector3(...g.orbit.axis), rate: g.orbit.rate, radius: g.radius, washIndex: -1, labelOffset: g.radius * .85, members: members.get(g.id) ?? [] });
      }
      const armCount = Math.max(1, new Set(next.galaxies.map(g => g.orbit.arm)).size);
      const extent = Math.max(140, ...next.galaxies.map(g => Math.hypot(...g.center) + g.radius * 1.1));
      gasTexture = galaxyGasTexture(extent, armCount, dark);
      const gasMat = new THREE.MeshBasicMaterial({ map: gasTexture, transparent: true, depthWrite: false, depthTest: false,
        side: THREE.DoubleSide, blending: dark ? THREE.AdditiveBlending : THREE.NormalBlending, opacity: dark ? .85 : .76 });
      gasMat.forceSinglePass = true;
      gasDisk = new THREE.Mesh(new THREE.PlaneGeometry(extent * 2.16, extent * 2.16), gasMat);
      gasDisk.quaternion.copy(gasTilt); gasDisk.renderOrder = -4; gasDisk.frustumCulled = false; objects.push(gasDisk); materials.push(gasMat);
      const N = dark ? 4300 : 2400, dp = new Float32Array(N * 3), dc = new Float32Array(N * 4), ds = new Float32Array(N);
      let dustSeed = 723631;
      const dustRandom = () => { dustSeed ^= dustSeed << 13; dustSeed ^= dustSeed >>> 17; dustSeed ^= dustSeed << 5; return (dustSeed >>> 0) / 2 ** 32; };
      for (let k = 0; k < N; k++) {
        const t = dustRandom(), r = 22 + (extent - 22) * Math.pow(t, .76);
        const arm = k % armCount, scatter = dustRandom()+dustRandom()+dustRandom()-1.5;
        const angle = arm * 2 * Math.PI / armCount + SPIRAL_PITCH * Math.log(r / SPIRAL_ORIGIN) + scatter * (.31 + .22 * t);
        const x = Math.cos(angle) * r, z = Math.sin(angle) * r, heat = 1-t, bright = dustRandom();
        dp.set([x, z * Math.sin(SPIRAL_TILT) + scatter * (6 + 16*t), z * Math.cos(SPIRAL_TILT)], k * 3);
        const gold = heat ** 2;
        const tint: number[] = dark ? [.45 + .55*gold, .59 + .26*gold, .91 - .54*gold] : [.30 + .30*gold, .32 + .13*gold, .56 - .30*gold];
        const envelope = Math.sin(Math.PI * (.09 + .88*t)) ** .65;
        dc.set([...tint, (dark ? .39 : .20) * envelope * (.30 + .70*bright)], k * 4);
        ds[k] = (dark ? 1.8 : 1.0) + (dark ? 6.5 : 4.4) * bright ** 7;
      }
      const dustGeometry = new THREE.BufferGeometry();
      dustGeometry.setAttribute("position", new THREE.BufferAttribute(dp, 3)); dustGeometry.setAttribute("aColor", new THREE.BufferAttribute(dc, 4));
      dustGeometry.setAttribute("aSize", new THREE.BufferAttribute(ds, 1)); dustGeometry.setAttribute("aMark", new THREE.BufferAttribute(new Float32Array(N), 1));
      const dustMat = starMat(dark ? glowTex : dotTex, dark, .65, dark ? 20 : 11);
      dustMat.uniforms.uFog = { value: 0 }; dustMat.uniforms.uAlpha = uDecor; materials.push(dustMat);
      galaxyDisk = new THREE.Points(dustGeometry, dustMat); galaxyDisk.frustumCulled = false; galaxyDisk.renderOrder = -3; objects.push(galaxyDisk);
      // The luminous central nucleus (the shared building blocks are the selectable points).
      const cr = Math.max(next.core.radius * 1.15, (next.ringRadius || 80) * 0.12), B = dark ? 1550 : 720;
      const bp = new Float32Array(B * 3), bc = new Float32Array(B * 4), bz = new Float32Array(B), bm = new Float32Array(B);
      for (let k = 0; k < B; k++) {
        const heat = fnv(`sun-dust:${k}`) / 2 ** 32, jitter = fnv(`sun-angle:${k}`) / 2 ** 32;
        const t = (k + 0.5) / B, r = cr * (1.1 + 1.55 * Math.pow(t, 0.68));
        const angle = (k % 4) * Math.PI / 2 + 3.7 * Math.log(r / cr) + (jitter - 0.5) * (0.35 + t * .58);
        const x = Math.cos(angle) * r, z = Math.sin(angle) * r;
        bp.set([x, x * .15 - z * .18 + (heat - .5) * cr * .17, z], k * 3);
        const fade = (1 - t) ** 1.25, colour = dark ? [1 - t * .35, .52 + t * .25, .15 + t * .77] : th.accent;
        bc.set([...colour, (dark ? .66 : .45) * fade * (.26 + heat * .74)], k * 4);
        bz[k] = dark ? 1.4 + 3.2 * heat ** 3 : 1 + 1.8 * heat;
      }
      const bg = new THREE.BufferGeometry();
      bg.setAttribute("position", new THREE.BufferAttribute(bp, 3)); bg.setAttribute("aColor", new THREE.BufferAttribute(bc, 4));
      bg.setAttribute("aSize", new THREE.BufferAttribute(bz, 1)); bg.setAttribute("aMark", new THREE.BufferAttribute(bm, 1));
      const bmat = starMat(dark ? glowTex : dotTex, dark, 0.7, dark ? 13 : 6); bmat.uniforms.uFog = { value: 0 }; bmat.uniforms.uAlpha = uDecor; materials.push(bmat);
      const ball = new THREE.Points(bg, bmat); ball.frustumCulled = false; ball.renderOrder = -1; objects.push(ball); coreBall = ball;
      // the stars
      const col = new Float32Array(n * 4), size = new Float32Array(n), mark = new Float32Array(n);
      starAlpha = new Float32Array(n); starTgt = new Float32Array(n);
      next.stars.forEach((s, i) => { starTgt[i] = starAlpha[i] = s.dim ? 0.3 : 1; col.set([...s.color, starAlpha[i]], i * 4); size[i] = s.size * look.star * (dark && s.hub ? 0.5 : 1); mark[i] = dark ? 0 : s.hub ? 2 : s.mark ? 1 : 0; }); // the universe: plain points of light, no map rings
      starGeo = new THREE.BufferGeometry();
      starGeo.setAttribute("position", new THREE.BufferAttribute(cur, 3).setUsage(THREE.DynamicDrawUsage)); starGeo.setAttribute("aColor", new THREE.BufferAttribute(col, 4));
      starGeo.setAttribute("aSize", new THREE.BufferAttribute(size, 1)); starGeo.setAttribute("aMark", new THREE.BufferAttribute(mark, 1));
      const sm = starMat(dark ? markerTex : dotTex, dark, STAR_MIN_PX, look.maxPx); sm.uniforms.uScale = uStarScale; starBoost = dark ? 1.75 : 1.15; materials.push(sm);
      stars = new THREE.Points(starGeo, sm); stars.frustumCulled = false;
      // a wash of each cluster's colour behind it; the core's halo in the accent
      // a soft zone of each cluster's colour behind it, like a highlighted range on a chart
      for (const g of next.galaxies) {
        orbits.get(g.id)!.washIndex = glows.length;
        glows.push({ pos: [...g.center], size: [g.radius * 3.5, g.radius * 3.5], colour: g.color,
          alpha: dark ? 0.36 : 0.17 });
      }
      const halo = (dark ? [[th.glow, 0.65, 1.25], [th.accent, 0.32, 3.2], [th.accent, 0.12, 7]] : [[th.glow, 0.14, 2.6], [th.accent, 0.06, 6]]) as [readonly number[], number, number][];
      const core = next.core;
      for (const [colour, alpha, k] of halo) {
        const size = (dark ? Math.max(core.radius, (next.ringRadius || 80) * 0.16) * 0.9 : core.radius) * k;
        glows.push({ pos: [...core.center], size: [size, size], colour, alpha });
      }
      objects.push(hazeBatch(glows, dark));
      // threads into the core, the dots that flow along them, and each cluster's constellation lines
      arcLinks = next.links.filter((l) => l.kind !== "sib" && index.has(l.from) && index.has(l.to));
      sibLinks = next.links.filter((l) => l.kind === "sib" && index.has(l.from) && index.has(l.to));
      const A = arcLinks.length, S = sibLinks.length;
      arcFrom = Int32Array.from(arcLinks, (l) => index.get(l.from)!); arcTo = Int32Array.from(arcLinks, (l) => index.get(l.to)!);
      sibFrom = Int32Array.from(sibLinks, (l) => index.get(l.from)!); sibTo = Int32Array.from(sibLinks, (l) => index.get(l.to)!);
      arcCur = new Float32Array(A); arcTgt = new Float32Array(A); arcK = new Float32Array(A); sibCur = new Float32Array(S); sibTgt = new Float32Array(S);
      flowPhase = Float32Array.from(arcLinks, (l) => fnv(`${l.from}>${l.to}`) / 2 ** 32);
      // the universe: a thread inside one cluster stays straight and faint, not a bright little arch
      arcLocal = Uint8Array.from(arcLinks, (l) => +(dark && next.stars[index.get(l.from)!].group === next.stars[index.get(l.to)!].group));
      const lc = new Float32Array(A * ARC_SEG * 6);
      arcLinks.forEach((l, i) => { for (let s = 0; s < ARC_SEG * 2; s++) lc.set(l.color, (i * ARC_SEG * 2 + s) * 3); });
      arcAlphaBase = new Float32Array(ARC_SEG * 2);
      for (let s = 0; s < ARC_SEG * 2; s++) { const t = Math.ceil(s / 2) / ARC_SEG; arcAlphaBase[s] = dark ? Math.sin(Math.PI * t) ** 0.8 : (0.35 + 0.65 * t) * smooth(clamp(t / 0.12, 0, 1)); } // the universe: threads fade into the cluster instead of piling up white at their ends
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
      // the universe's high pale arches: two categories whose indicators are built on the same building blocks are joined by an
      // arch over the sky, brighter the more blocks they share (the strongest 40 pairs)
      if (dark) {
        const blocksOf = new Map<string, Set<number>>();
        for (let k = 0; k < arcLinks.length; k++) { const gid = next.stars[arcFrom[k]].group; if (gid !== "core") (blocksOf.get(gid) ?? blocksOf.set(gid, new Set()).get(gid)!).add(arcTo[k]); }
        const pairs: [Galaxy0, Galaxy0, number][] = [];
        const gs = next.galaxies;
        for (let a = 0; a < gs.length; a++) for (let b = a + 1; b < gs.length; b++) {
          const A2 = blocksOf.get(gs[a].id), B2 = blocksOf.get(gs[b].id);
          if (!A2 || !B2) continue;
          let shared = 0; for (const x of A2) if (B2.has(x)) shared++;
          if (shared) pairs.push([gs[a], gs[b], shared]);
        }
        pairs.sort((x, y) => y[2] - x[2]);
        const top = pairs.slice(0, 40), SEG = 48, most = top[0]?.[2] ?? 1;
        const ap = new Float32Array(top.length * SEG * 6), ac = new Float32Array(top.length * SEG * 6), aa = new Float32Array(top.length * SEG * 2), at = new Float32Array(top.length * SEG * 2);
        top.forEach(([, , n2], i) => {
          const strength = 0.015 + 0.045 * n2 / most;
          for (let k = 0; k < SEG; k++) for (let e = 0; e < 2; e++) {
            const t = (k + e) / SEG, w = (i * SEG + k) * 2 + e;
            ac.set([0.72, 0.76, 0.94], w * 3); aa[w] = strength * Math.sin(Math.PI * t) ** 2; at[w] = t;
          }
        });
        if (top.length) {
          const arch = lines(ap, ac, aa, true, at); objects.push(arch); lineObjs.arches = [arch];
          const attribute = arch.geometry.getAttribute("position") as THREE.BufferAttribute;
          updateArches = () => {
            if (!lineOn.arches) return;
            top.forEach(([g1, g2], i) => {
              const a = orbits.get(g1.id)!.center, b = orbits.get(g2.id)!.center;
              const lift = Math.max(a.y, b.y) + a.distanceTo(b) * 0.6;
              for (let k = 0; k < SEG; k++) for (let e = 0; e < 2; e++) {
                const t = (k + e) / SEG, w = ((i * SEG + k) * 2 + e) * 3;
                ap[w] = bez(a.x, (a.x + b.x) / 2, b.x, t);
                ap[w + 1] = bez(a.y + g1.radius, lift, b.y + g2.radius, t);
                ap[w + 2] = bez(a.z, (a.z + b.z) / 2, b.z, t);
              }
            });
            attribute.needsUpdate = true;
          };
        }
      }
      flow.userData.show = flow.visible; lineObjs.threads = [arcs, flow]; lineObjs.relatives = [sibs]; applyLines();
      objects.push(sibs, arcs, flow, stars);
      for (const o of objects) scene.add(o);
      // labels: cluster names (largest first), the core's name, its leading stars with how many are built on each
      for (const [rank, g] of [...next.galaxies].sort((a, b) => b.count - a.count).entries()) {
        const l = label(g.name, (g.count + (g.atCentre ?? 0)).toLocaleString("en-IN"), "is-pack", new THREE.Vector3(g.center[0], g.center[1] + g.radius * 0.95, g.center[2]), 3, "above", css(g.color));
        if (dark && rank >= 10) l.el.classList.add("minor"); // the universe names its ten largest; the rest show their name on hover
        l.id = g.id; l.back = false; l.minor = g.count < 10; l.kind = "pack"; l.el.addEventListener("click", () => ev.pickGalaxy(g.id)); labels.push(l);
      }
      const coreLabel = Object.assign(label(core.name, String(core.count), "is-core", new THREE.Vector3(core.center[0], core.center[1] + core.radius * 1.15, core.center[2]), 2, "above"), { back: false, kind: "core" as const });
      coreLabel.el.addEventListener("click", () => ev.pickGalaxy("core")); coreLabel.el.style.pointerEvents = "auto"; coreLabel.el.style.cursor = "pointer"; labels.push(coreLabel);
      labels.sort((a, b) => a.prio - b.prio);
      moveOrbits();
      cur.set(orbitPositions);
      // Include the entire orbital system in the frame, so stars stay in view as they revolve.
      pts = next.stars.map((s) => new THREE.Vector3(...s.pos));
      for (const g of next.galaxies) {
        const o = orbits.get(g.id)!;
        for (let k = 0; k < 12; k++) pts.push(o.initial.clone().applyAxisAngle(o.axis, k * Math.PI / 6).multiplyScalar(1 + g.radius / o.initial.length() * 1.15));
      }
      centre.set(0, 0, 0);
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
        animate(from, orbitPositions, ENTRY_MS, delay, true);
      } else if (keepUnfold && (keepUnfold === "core" || next.galaxies.some((g) => g.id === keepUnfold))) {
        const { to, idx } = unfoldTarget(keepUnfold, camera.position.clone().sub(controls.target).normalize());
        cur.set(to); unfolded = keepUnfold;
        unfoldLabels = idx.slice(0, MEMBER_NAMES).map((i) => Object.assign(label(next.stars[i].name, "", "is-mem", new THREE.Vector3(), 1.5, "right", css(next.stars[i].color), i), { kind: "member" as const }));
      }
      if (keepCamera) arcFade = uReveal.value = 1;
      positionsChanged(); starGeo.computeBoundingSphere();
      retarget(); arcCur.set(arcTgt); sibCur.set(sibTgt); writeAlphas(); fading = false;
      if (!reduce) stepFlow(motionTime);
      if (pose && pose.positions.length === cur.length) api.setStage(keepUnfold, keepSelected, keepNear, pose);
    },
    setEmphasis(alpha, sel, near) {
      if (!sky) return;
      selected = sel;
      const neighbours = new Set(near);
      const sizeAttr = starGeo?.getAttribute("aSize") as THREE.BufferAttribute | undefined;
      sky.stars.forEach((s, i) => {
        starTgt[i] = alpha(s.id);
        const baseSize = s.size * look.star * (sky!.theme.mode === "dark" && s.hub ? 0.5 : 1);
        sizeAttr?.setX(i, baseSize * (s.id === sel ? 2 : sel && neighbours.has(s.id) ? 1.35 : 1));
      });
      if (sizeAttr) sizeAttr.needsUpdate = true;
      retarget();
      for (const l of labels) l.el.classList.toggle("dim", !!sel || (galaxyFocus !== null && l.id !== undefined && l.id !== galaxyFocus));
      for (const l of unfoldLabels) l.el.classList.toggle("dim", !!sel);
      for (const l of dynamic) l.el.remove();
      dynamic = [];
      // The full relationship list remains available in the details card for highly connected nodes.
      const named = sel ? [sel, ...near.filter((id) => id !== sel).slice(0, 24)] : [];
      named.forEach((id, k) => {
        const i = index.get(id); if (i === undefined) return;
        const s = sky!.stars[i];
        const l = label(s.name, k === 0 ? s.sub : "", k === 0 ? "is-sel" : "is-nb", new THREE.Vector3(), k === 0 ? 0 : 1, "right", css(s.color), i);
        dynamic.push(l);
      });
    },
    captureView() {
      return { position: (flight?.cam1 ?? camera.position).toArray() as [number, number, number], target: (flight?.to ?? controls.target).toArray() as [number, number, number], positions: (anim?.to ?? cur).slice(), orbit: orbitPositions.slice(), phase: orbitTime };
    },
    setStage(group, sel, near, restore) {
      if (!sky) return;
      stageNear = [...near];
      arcFade = uReveal.value = 1;
      if (restore && restore.positions.length === cur.length) {
        galaxyFocus = unfolded = group;
        orbitTime = restore.phase;
        moveOrbits();
        orbitPositions.set(restore.orbit);
        clearUnfold();
        if (group) unfoldLabels = (members.get(group) ?? []).slice(0, MEMBER_NAMES).map((i) => Object.assign(label(sky!.stars[i].name, "", "is-mem", new THREE.Vector3(), 1.5, "right", css(sky!.stars[i].color), i), { kind: "member" as const }));
        animate(cur, restore.positions, UNFOLD_MS, new Float32Array(cur.length / 3));
        fly(new THREE.Vector3(...restore.target), new THREE.Vector3(...restore.position), GLIDE_MS);
        return;
      }
      if (!sel) { api.focusGalaxy(group); return; }
      const i = index.get(sel); if (i === undefined) return;
      galaxyFocus = group; unfolded = group;
      clearUnfold();
      const settled = anim?.to ?? cur, to = settled.slice();
      const at = new THREE.Vector3().fromArray(settled, i * 3);
      const dir = (flight ? flight.cam1.clone().sub(flight.to) : camera.position.clone().sub(controls.target)).normalize();
      const forward = dir.clone().negate(), right = new THREE.Vector3().crossVectors(forward, new THREE.Vector3(0, 1, 0)).normalize(), up = new THREE.Vector3().crossVectors(right, forward).normalize();
      const ids = [...new Set(near)].filter(id => id !== sel && index.has(id)).sort();
      const spacing = 16, points = [at.clone()];
      ids.forEach((id, k) => {
        const sparse = ids.length <= 12;
        const radius = sparse ? Math.max(22, spacing * Math.sqrt(ids.length)) : spacing * Math.sqrt(k + 3);
        const angle = sparse ? (2 * Math.PI * k + Math.PI / 2) / ids.length : k * GOLDEN + Math.PI / 4;
        const p = at.clone().addScaledVector(right, radius * Math.cos(angle)).addScaledVector(up, radius * Math.sin(angle));
        p.toArray(to, index.get(id)! * 3); points.push(p);
      });
      animate(cur, to, UNFOLD_MS, new Float32Array(cur.length / 3));
      const d = Math.max(40, fitDistance(dir, at, points, 0.65));
      fly(at, at.clone().addScaledVector(dir, d), GLIDE_MS);
    },
    focusGalaxy(id) {
      if (!sky) return;
      galaxyFocus = id;
      clearUnfold();
      const g = id === "core" ? { ...sky.core, id: "core" } : id ? sky.galaxies.find((x) => x.id === id) : undefined;
      if (!g) {
        if (unfolded) animate(cur, orbitPositions, UNFOLD_MS, new Float32Array(cur.length / 3));
        unfolded = null;
        const dir = overviewDir(); fly(centre, centre.clone().addScaledVector(dir, fitDistance(dir)), GALAXY_MS);
        return;
      }
      // unfold: the cluster opens into a disc facing the camera, every star named; the camera frames the disc
      const c = g.id === "core" ? new THREE.Vector3(...sky.core.center) : orbits.get(g.id)!.center.clone();
      const radial = g.id === "core" ? new THREE.Vector3(0, 0, 1) : c.clone().setY(0).normalize();
      const dir = galaxyDir(radial.toArray()), { to, R, idx } = unfoldTarget(g.id, dir);
      const delay = new Float32Array(cur.length / 3); idx.forEach((i, k) => { delay[i] = Math.min(260, k * 3); });
      animate(cur, to, UNFOLD_MS, delay);
      unfolded = g.id;
      unfoldLabels = idx.slice(0, MEMBER_NAMES).map((i) => Object.assign(label(sky!.stars[i].name, "", "is-mem", new THREE.Vector3(), 1.5, "right", css(sky!.stars[i].color), i), { kind: "member" as const }));
      const f = dir.clone().negate(), right = new THREE.Vector3().crossVectors(f, new THREE.Vector3(0, 1, 0)).normalize(), up = new THREE.Vector3().crossVectors(right, f).normalize();
      const ring = Array.from({ length: 16 }, (_, k) => { const a = (k / 16) * 2 * Math.PI; return c.clone().addScaledVector(right, Math.cos(a) * (R + 14)).addScaledVector(up, Math.sin(a) * (R + 6)); });
      fly(c, c.clone().addScaledVector(dir, fitDistance(dir, c, ring, 0.82)), GALAXY_MS);
    },
    reset() { api.focusGalaxy(null); },
    setRotate(on) { rotateOn = on; },
    setPresentation(on) { controls.autoRotateSpeed = on ? 0.45 : 0.08; },
    setLines(on) { lineOn = { ...on }; updateArches(); writeLines(); stepFlow(motionTime); applyLines(); },
    dispose() {
      cancelAnimationFrame(raf); ro?.disconnect(); controls.dispose(); clearSky();
      canvas.removeEventListener("pointermove", onMove); canvas.removeEventListener("pointerdown", onDown); canvas.removeEventListener("pointerup", onUp); canvas.removeEventListener("pointerleave", onLeave);
      glowTex.dispose(); markerTex.dispose(); dotTex.dispose(); hazeTex.dispose(); nebula?.dispose(); milkyWay.dispose(); renderer.dispose(); canvas.remove();
    },
  };
  return api;
}
