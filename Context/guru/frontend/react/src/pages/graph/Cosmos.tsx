import { useEffect, useMemo, useRef, useState } from "react";
import { findPath, type Indexed, type Lens, type Market } from "../../services/graph/model";
import { computeStyles, withFocus, css, ease, lerpStyles, reducedMotion, type Styles, type Tokens } from "../../services/graph/visual";

/* 3D Cosmos: author-card galaxies around the hub core. three.js is the vendored r149 UMD build (/vendor/three-0.149.min.js),
   injected on first use only; it never enters the application bundle. */

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Three = any;
declare global { interface Window { THREE?: Three } }

let threeLoad: Promise<Three> | undefined;
export function loadThree(src = "/vendor/three-0.149.min.js"): Promise<Three> {
  if (window.THREE) return Promise.resolve(window.THREE);
  return (threeLoad ??= new Promise((ok, no) => {
    const s = document.createElement("script");
    s.src = src; s.async = true;
    s.onload = () => (window.THREE ? ok(window.THREE) : no(new Error("three.js did not load.")));
    s.onerror = () => { threeLoad = undefined; no(new Error("three.js could not be loaded.")); };
    document.head.appendChild(s);
  }));
}

const VERT = `attribute float asize; attribute vec3 acolor; attribute float aalpha; uniform float scale;
varying vec3 vColor; varying float vAlpha;
void main(){ vColor=acolor; vAlpha=aalpha; vec4 mv=modelViewMatrix*vec4(position,1.0);
 gl_PointSize=clamp(asize*scale/max(-mv.z,1.0),1.5,64.0); gl_Position=projectionMatrix*mv; }`;
const FRAG = `uniform float glow; varying vec3 vColor; varying float vAlpha;
void main(){ vec2 c=gl_PointCoord-0.5; float d=length(c); if(d>0.5) discard;
 float core=smoothstep(0.5,0.34,d); float halo=(1.0-d*2.0)*glow;
 gl_FragColor=vec4(vColor, vAlpha*max(core, halo*0.55)); }`;

interface Props { ix: Indexed; lens: Lens; market: Market; mask: boolean[]; tokens: Tokens; focus: number; onSelect: (id: string) => void; path: [string, string] | null }

export default function Cosmos({ix, lens, market, mask, tokens, focus, onSelect, path}: Props) {
  const host = useRef<HTMLDivElement>(null), label = useRef<HTMLDivElement>(null);
  const [space, setSpace] = useState(() => { try { return localStorage.getItem("kg-space") === "1"; } catch { return false; } });
  const [error, setError] = useState(""), [ready, setReady] = useState(false), [fps, setFps] = useState(0);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const world = useRef<any>(null);
  const target = useMemo(() => withFocus(computeStyles(ix, lens, market, mask, tokens), focus), [ix, lens, market, mask, tokens, focus]);
  const pathNodes = useMemo(() => {
    if (!path) return null;
    const a = ix.byId.get(path[0]), b = ix.byId.get(path[1]);
    return a === undefined || b === undefined ? null : findPath(ix, a, b)?.nodes ?? null;
  }, [ix, path]);

  // ---- scene setup (once per graph)
  useEffect(() => {
    let alive = true, raf = 0;
    const el = host.current!;
    loadThree().then(THREE => {
      if (!alive) return;
      const n = ix.g.nodes.length, w = el.clientWidth || 800, h = el.clientHeight || 560;
      const renderer = new THREE.WebGLRenderer({antialias: true, alpha: true, preserveDrawingBuffer: true});
      renderer.setPixelRatio(Math.min(devicePixelRatio || 1, 2)); renderer.setSize(w, h);
      el.appendChild(renderer.domElement);
      renderer.domElement.setAttribute("aria-hidden", "true");
      const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(55, w / h, 1, 20000);
      const pos = new Float32Array(n * 3);
      ix.g.nodes.forEach((x, i) => { pos[i * 3] = x.p3[0]; pos[i * 3 + 1] = x.p3[1]; pos[i * 3 + 2] = x.p3[2]; });
      const geo = new THREE.BufferGeometry();
      geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
      const cur: Styles = {color: new Float32Array(n * 3), size: new Float32Array(n), alpha: new Float32Array(n)};
      geo.setAttribute("acolor", new THREE.BufferAttribute(cur.color, 3));
      geo.setAttribute("asize", new THREE.BufferAttribute(cur.size, 1));
      geo.setAttribute("aalpha", new THREE.BufferAttribute(cur.alpha, 1));
      const mat = new THREE.ShaderMaterial({vertexShader: VERT, fragmentShader: FRAG, transparent: true, depthWrite: false,
        uniforms: {scale: {value: h * 0.96}, glow: {value: 0.6}}});
      const points = new THREE.Points(geo, mat);
      scene.add(points);
      const lines = new THREE.LineSegments(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({transparent: true, opacity: 0.55}));
      const pathLine = new THREE.Line(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({transparent: true, opacity: 0.95}));
      scene.add(lines, pathLine);
      // deterministic star field for the dark-space canvas
      const stars = new Float32Array(1800 * 3);
      let seed = 7;
      const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
      for (let i = 0; i < 1800; i++) {
        const r = 4000 + rnd() * 4000, th = rnd() * Math.PI * 2, ph = Math.acos(2 * rnd() - 1);
        stars[i * 3] = r * Math.sin(ph) * Math.cos(th); stars[i * 3 + 1] = r * Math.cos(ph); stars[i * 3 + 2] = r * Math.sin(ph) * Math.sin(th);
      }
      const sg = new THREE.BufferGeometry(); sg.setAttribute("position", new THREE.BufferAttribute(stars, 3));
      const starField = new THREE.Points(sg, new THREE.PointsMaterial({size: 1.2, sizeAttenuation: false, color: 0xaab4c8, transparent: true, opacity: 0.7}));
      scene.add(starField);
      const cam = {theta: 0.6, phi: 1.15, r: 1900, tx: 0, ty: 0, tz: 0};
      const W = world.current = {THREE, renderer, scene, camera, points, geo, mat, lines, pathLine, starField, pos, cur, from: null as Styles | null,
        to: null as Styles | null, t0: 0, cam, fly: null as null | {t0: number; dur: number; a: typeof cam; b: typeof cam; queue?: (typeof cam)[]}, frames: 0, fpsT: performance.now(),
        drag: false, idle: true, dispose: () => {}};
      const place = () => {
        const {theta, phi, r, tx, ty, tz} = cam;
        camera.position.set(tx + r * Math.sin(phi) * Math.cos(theta), ty + r * Math.cos(phi), tz + r * Math.sin(phi) * Math.sin(theta));
        camera.lookAt(tx, ty, tz);
      };
      const loop = (now: number) => {
        raf = requestAnimationFrame(loop);
        if (W.to && W.from) {
          const k = reducedMotion() ? 1 : Math.min(1, (now - W.t0) / 420);
          lerpStyles(W.from, W.to, ease(k), W.cur);
          geo.attributes.acolor.needsUpdate = geo.attributes.asize.needsUpdate = geo.attributes.aalpha.needsUpdate = true;
          if (k >= 1) W.from = null;
        }
        if (W.fly) {
          const k = Math.min(1, (now - W.fly.t0) / W.fly.dur), e = ease(k);
          for (const key of Object.keys(cam) as (keyof typeof cam)[]) cam[key] = W.fly.a[key] + (W.fly.b[key] - W.fly.a[key]) * e;
          if (k >= 1) {
            const next = W.fly.queue?.shift();
            W.fly = next ? {t0: now, dur: 700, a: {...cam}, b: next, queue: W.fly.queue} : null;
          }
        } else if (!W.drag && !reducedMotion() && W.idle) cam.theta += 0.0006;
        place();
        renderer.render(scene, camera);
        W.frames++;
        if (now - W.fpsT > 1000) { setFps(Math.round((W.frames * 1000) / (now - W.fpsT))); W.frames = 0; W.fpsT = now; }
      };
      place();
      raf = requestAnimationFrame(loop);
      // ---- input: drag to orbit, wheel to zoom, click to pick, keys for keyboard users
      const pick = (cx: number, cy: number) => {
        const rect = renderer.domElement.getBoundingClientRect(), v = new THREE.Vector3();
        let best = -1, bd = 14 * 14;
        for (let i = 0; i < n; i++) {
          if (W.cur.alpha[i] < 0.3) continue;
          v.set(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]).project(camera);
          if (v.z > 1) continue;
          const sx = (v.x + 1) / 2 * rect.width, sy = (1 - v.y) / 2 * rect.height, dx = sx - (cx - rect.left), dy = sy - (cy - rect.top), d = dx * dx + dy * dy;
          if (d < bd) { bd = d; best = i; }
        }
        return best;
      };
      let down: {x: number; y: number; theta: number; phi: number} | null = null, moved = false;
      const cv = renderer.domElement as HTMLCanvasElement;
      cv.addEventListener("pointerdown", (e: PointerEvent) => { down = {x: e.clientX, y: e.clientY, theta: cam.theta, phi: cam.phi}; moved = false; W.drag = true; W.idle = false; cv.setPointerCapture(e.pointerId); });
      cv.addEventListener("pointermove", (e: PointerEvent) => {
        if (down) {
          const dx = e.clientX - down.x, dy = e.clientY - down.y;
          if (Math.abs(dx) + Math.abs(dy) > 3) moved = true;
          cam.theta = down.theta + dx * 0.006; cam.phi = Math.min(3.0, Math.max(0.15, down.phi - dy * 0.006)); W.fly = null;
        } else {
          const i = pick(e.clientX, e.clientY);
          const lb = label.current;
          if (lb) {
            if (i >= 0) { lb.textContent = ix.g.nodes[i].label; lb.style.transform = `translate(${e.offsetX + 12}px, ${e.offsetY + 8}px)`; lb.hidden = false; }
            else lb.hidden = true;
          }
          cv.style.cursor = i >= 0 ? "pointer" : "grab";
        }
      });
      cv.addEventListener("pointerup", (e: PointerEvent) => {
        W.drag = false;
        if (down && !moved) { const i = pick(e.clientX, e.clientY); if (i >= 0) onSelectRef.current(ix.g.nodes[i].id); }
        down = null;
      });
      cv.addEventListener("wheel", (e: WheelEvent) => { e.preventDefault(); cam.r = Math.min(6000, Math.max(40, cam.r * Math.exp(e.deltaY * 0.001))); W.fly = null; }, {passive: false});
      const resize = () => {
        const w2 = el.clientWidth, h2 = el.clientHeight;
        if (!w2 || !h2) return;
        renderer.setSize(w2, h2); camera.aspect = w2 / h2; camera.updateProjectionMatrix(); mat.uniforms.scale.value = h2 * 0.96;
      };
      const ro = new ResizeObserver(resize); ro.observe(el);
      W.dispose = () => { ro.disconnect(); renderer.dispose(); geo.dispose(); mat.dispose(); cv.remove(); };
      W.idle = true;
      setReady(true);
    }, (e: Error) => setError(e.message));
    return () => { alive = false; cancelAnimationFrame(raf); world.current?.dispose?.(); world.current = null; };
  }, [ix]);

  const onSelectRef = useRef(onSelect);
  onSelectRef.current = onSelect;

  // ---- lens / filter / theme transitions
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) return;
    W.from = {color: W.cur.color.slice(), size: W.cur.size.slice(), alpha: W.cur.alpha.slice()};
    if (!W.to) W.from = target; // first paint: no morph from empty
    W.to = target; W.t0 = performance.now();
  }, [target, ready]);

  // ---- background (theme bg, or dark space for this view only)
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) return;
    W.renderer.setClearColor(space ? 0x04060c : new W.THREE.Color(css(tokens.bg)), 1);
    W.starField.visible = space;
    W.mat.blending = space || tokens.dark ? W.THREE.AdditiveBlending : W.THREE.NormalBlending;
    W.mat.uniforms.glow.value = space || tokens.dark ? 0.9 : 0.12;
    W.mat.needsUpdate = true;
    try { localStorage.setItem("kg-space", space ? "1" : "0"); } catch { /* per-viewer convenience only */ }
  }, [space, tokens, ready]);

  // ---- focus: neighbourhood lines + camera fly-to
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) return;
    const {THREE, pos} = W;
    const seg: number[] = [];
    if (focus >= 0) for (const j of ix.adj[focus]) seg.push(pos[focus * 3], pos[focus * 3 + 1], pos[focus * 3 + 2], pos[j * 3], pos[j * 3 + 1], pos[j * 3 + 2]);
    W.lines.geometry.dispose();
    W.lines.geometry = new THREE.BufferGeometry();
    W.lines.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(seg), 3));
    W.lines.material.color = new THREE.Color(css(space || tokens.dark ? [200, 214, 232] : tokens.ink2));
    if (focus >= 0 && !pathNodes) {
      const x = ix.g.nodes[focus], r = x.kind === "guru" || x.kind === "collection" ? 520 : x.kind === "book" ? 260 : 160;
      const b = {...W.cam, tx: x.p3[0], ty: x.p3[1], tz: x.p3[2], r};
      if (reducedMotion()) Object.assign(W.cam, b); else W.fly = {t0: performance.now(), dur: 1100, a: {...W.cam}, b};
      W.idle = false;
    }
  }, [focus, ready, ix, tokens, space, pathNodes]);

  // ---- path fly-through
  useEffect(() => {
    const W = world.current;
    if (!W || !ready) return;
    const {THREE} = W;
    const pts = (pathNodes || []).flatMap(i => ix.g.nodes[i].p3);
    W.pathLine.geometry.dispose();
    W.pathLine.geometry = new THREE.BufferGeometry();
    W.pathLine.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(pts), 3));
    W.pathLine.material.color = new THREE.Color(css(tokens.blue));
    if (pathNodes && pathNodes.length) {
      const stops = pathNodes.map(i => ({...W.cam, tx: ix.g.nodes[i].p3[0], ty: ix.g.nodes[i].p3[1], tz: ix.g.nodes[i].p3[2], r: 220}));
      if (reducedMotion()) Object.assign(W.cam, stops[stops.length - 1]);
      else { const [first, ...rest] = stops; W.fly = {t0: performance.now(), dur: 900, a: {...W.cam}, b: first, queue: rest}; }
      W.idle = false;
    }
  }, [pathNodes, ready, ix, tokens]);

  const zoom = (f: number) => { const W = world.current; if (W) { W.cam.r = Math.min(6000, Math.max(40, W.cam.r * f)); W.fly = null; W.idle = false; } };
  const turn = (d: number) => { const W = world.current; if (W) { W.cam.theta += d; W.idle = false; } };
  const reset = () => { const W = world.current; if (W) W.fly = {t0: performance.now(), dur: 900, a: {...W.cam}, b: {theta: 0.6, phi: 1.15, r: 1900, tx: 0, ty: 0, tz: 0}}; };
  return (
    <div className={`kg-cosmos ${space ? "space" : ""}`}>
      <div className="kg-canvas" ref={host} tabIndex={0} role="application" aria-label="3D graph. Arrow keys rotate, plus and minus zoom; use Find to select a node."
        onKeyDown={e => {
          if (e.key === "ArrowLeft") turn(-0.08); else if (e.key === "ArrowRight") turn(0.08);
          else if (e.key === "+" || e.key === "=") zoom(0.85); else if (e.key === "-") zoom(1.18); else return;
          e.preventDefault();
        }}>
        <div className="kg-hover" ref={label} hidden />
        {!ready && !error && <div className="empty" role="status">Loading 3D…</div>}
        {error && <div className="empty" role="alert"><b>3D unavailable</b>{error} The 2D Explorer shows the same graph.</div>}
      </div>
      <div className="kg-overlay">
        <label className="kg-check"><input type="checkbox" checked={space} onChange={e => setSpace(e.target.checked)} /> Dark space</label>
        <button type="button" className="dbtn sm" onClick={() => zoom(0.8)} aria-label="Zoom in">+</button>
        <button type="button" className="dbtn sm" onClick={() => zoom(1.25)} aria-label="Zoom out">−</button>
        <button type="button" className="dbtn sm" onClick={reset}>Reset view</button>
        <span className="kg-fps" data-fps={fps} aria-hidden="true">{fps ? `${fps} fps` : ""}</span>
      </div>
    </div>
  );
}
