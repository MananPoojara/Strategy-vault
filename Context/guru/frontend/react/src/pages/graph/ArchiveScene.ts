import { hash01 } from "../../services/graph/universe";
import { cutTimes, portraits, type Archive } from "../../services/graph/film";
import type { Three } from "./three";
import type { Body } from "./BookSpace";

const tau = 2 * Math.PI;
const clamp = (v: number) => Math.min(1, Math.max(0, v));
const ease = (v: number) => clamp(v) ** 2 * (3 - 2 * clamp(v));
const inks = ["#0c3037", "#492527", "#142844", "#1e232b"];
const gilt = ["#ffdb91", "#ffc491", "#c6deff", "#ffe5ad"];

// Original cloth bindings, using the catalogue titles rather than scans.
function binding(T: Three, edition: number, author: string, title: string) {
  const canvas = document.createElement("canvas");
  canvas.width = 768;
  canvas.height = 1080;
  const c = canvas.getContext("2d")!;
  c.fillStyle = inks[edition];
  c.fillRect(0, 0, 768, 1080);
  for (let i = 0; i < 1080; i += 3) {
    c.fillStyle = "rgba(255,255,255,.047)";
    c.fillRect(0, i, 768, 1);
    c.fillStyle = "rgba(0,0,0,.15)";
    c.fillRect(i, 0, 1, 1080);
  }
  const gradient = c.createLinearGradient(0, 0, 78, 0);
  for (const [i, a] of [".45", ".05", ".22", ".04", ".6", ".1", "0"].entries()) {
    gradient.addColorStop(i / 6, "rgba(0,0,0," + a + ")");
  }
  c.fillStyle = gradient;
  c.fillRect(0, 0, 78, 1080);
  c.strokeStyle = c.fillStyle = gilt[edition];
  c.lineWidth = 2;
  for (const d of [40, 49]) c.strokeRect(d + 38, d, 730 - 2 * d, 1080 - 2 * d);
  c.textAlign = "center";
  c.font = "500 29px Georgia, serif";
  c.fillText(author.toUpperCase().split("").join(" "), 405, 151, 560);
  c.fillRect(330, 199, 150, 2);
  const lines =
    title === "Strategy Vault"
      ? ["Strategy", "Vault"]
      : title.split(" ").reduce<string[]>((rows, word) => {
          if (!rows.length || rows.at(-1)!.length + word.length > 16) rows.push(word);
          else rows[rows.length - 1] += " " + word;
          return rows;
        }, []);
  c.font = (edition === 3 ? "104" : "68") + "px Georgia, serif";
  lines.forEach((line, i) => c.fillText(line, 405, 365 + (i - (lines.length - 1) / 2) * 89, 562));
  c.translate(405, 737);
  for (let i = 0; i < 46; i++) {
    c.save();
    c.rotate(i * 0.047 + edition * 0.4);
    c.beginPath();
    c.ellipse(0, 0, 194, 55 + i * 1.9, 0, 0, tau);
    c.lineWidth = i % 6 === 0 ? 2 : 0.72;
    c.stroke();
    c.restore();
  }
  c.beginPath();
  c.arc(0, 0, 16, 0, tau);
  c.fill();
  c.fillRect(-78, 247, 156, 2);
  const texture = new T.CanvasTexture(canvas);
  texture.anisotropy = 4;
  const cover = new T.MeshStandardMaterial({ map: texture, metalness: 0.19, roughness: 0.55 });
  const group = new T.Group();
  function part(w: number, h: number, d: number, x: number, z: number, material: Three) {
    const mesh = new T.Mesh(new T.BoxGeometry(w, h, d), material);
    mesh.position.set(x, 0, z);
    group.add(mesh);
    return mesh;
  }
  const cloth = new T.MeshStandardMaterial({ color: inks[edition] });
  const leaf = new T.MeshStandardMaterial({ color: 0xc5ae80, roughness: 0.91 });
  part(1.94, 2.75, 0.25, 0, 0, leaf);
  part(0.105, 2.82, 0.324, -0.97, 0, cloth);
  part(2, 2.82, 0.045, 0, -0.15, cloth);
  part(2, 2.82, 0.045, 0, 0.15, cover);
  for (let i = 0; i < 5; i++)
    part(0.114, 0.026, 0.335, -0.97, 0.0, new T.MeshStandardMaterial({ color: 0xd6aa68 })).position.y =
      (i - 2) * 0.56;
  return group;
}

type Populate = (
  T: Three,
  group: Three,
  bodies: Body[],
  model: string,
  edges: number[][],
  bearing: number,
  top: boolean,
) => { centers: Three[]; elapsed: { value: number }; pixels: { value: number } };

export function archiveScene(T: Three, stars: Three, data: Archive, populate: Populate) {
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(42, 1, 0.03, 180);
  const sky = stars.clone();
  // The Graph sky normally uses additive blending. Put it at the far plane so
  // opaque book jackets and page blocks occlude it in the library shots.
  sky.material = stars.material.clone();
  sky.material.depthTest = true;
  sky.material.uniforms.viewport = stars.material.uniforms.viewport;
  scene.add(sky);
  camera.layers.enable(1);
  const library = new T.Group(),
    galaxy = new T.Group(),
    clock = new T.Group(),
    books = new T.Group();
  scene.add(library, galaxy, books, clock);
  const key = new T.DirectionalLight(0xffedd4, 1.65);
  const edge = new T.DirectionalLight(0x8fbfff, 1.7);
  edge.position.set(-4, 2, -3);
  scene.add(key, edge, new T.HemisphereLight(0xd2e7ff, 0x806049, 0.7));
  const volumes = [
    ...data.cast.map((b, i) => binding(T, i, b.name, b.title)),
    binding(T, 3, "The collection", "Strategy Vault"),
  ];
  books.add(...volumes);

  // A circular archive. Every spine corresponds to one catalogue record.
  const shelf = new T.InstancedMesh(
    new T.BoxGeometry(1, 1, 1),
    new T.ShaderMaterial({
      vertexShader: `
      varying vec2 st; varying vec3 tint; varying float depth;
      void main(){
        vec4 p=modelViewMatrix*instanceMatrix*vec4(position,1.);
        depth=-p.z;
        st=uv; tint=instanceColor*(.43+.57*max(0.,normal.y));
        gl_Position=projectionMatrix*p;
      }`,
      fragmentShader: `
      varying vec2 st; varying vec3 tint; varying float depth;
      void main(){
        float d=min(st.y,1.-st.y);
        float gold=1.-smoothstep(.008,.016,abs(d-.115));
        gold+=.65*(1.-smoothstep(.003,.008,abs(d-.15)));
        gold+=.47*step(.34,d)*step(.68,fract(27.*st.y))*step(.28,st.x)*step(st.x,.72);
        vec3 color=mix(tint,vec3(.97,.71,.39),gold);
        gl_FragColor=vec4(color*(.52+.48*sin(3.14159*st.x))*exp(-.038*max(0.,depth)),1.);
      }`,
    }),
    data.catalogue,
  );
  const o = new T.Object3D();
  const perRow = 108;
  for (let i = 0; i < data.catalogue; i++) {
    const row = Math.floor(i / perRow),
      a = (tau * (i % perRow)) / perRow + row * 0.038;
    const r = 6.9 + hash01(i, 2) * 0.17;
    o.position.set(Math.sin(a) * r, -Math.cos(a) * r, 3 - row * 1.55);
    o.rotation.set(-Math.PI / 2, 0, a, "ZXY");
    o.scale.set(0.36, 1.12 + 0.32 * hash01(i, 3), 0.92);
    o.updateMatrix();
    shelf.setMatrixAt(i, o.matrix);
    shelf.setColorAt(
      i,
      new T.Color(["#b49065", "#70504a", "#496376", "#506765", "#855434", "#485061"][i % 6]),
    );
  }
  library.add(shelf);
  // Reuse the interactive graph's stellar renderer with the author universe.
  const bodies = data.profiles.map(({ name, key, titles, linked }) => ({
    key,
    name,
    weight: titles.length,
    kind: "Author",
    counts: titles.map(() => 1),
    color: linked ? "#ffd38d" : ["#a3ceff", "#9acccc", "#bed5ee"][key % 3],
    terminal: false,
  }));
  const field = populate(T, galaxy, bodies, "Solar Galaxy", [], 0, false);
  const gold = new T.MeshBasicMaterial({ color: 0xffd890 });
  const orb = new T.SphereGeometry(1, 12, 8);
  const dots = new T.InstancedMesh(orb, gold, data.connected.length);
  const vertices: number[] = [];
  // One point per distinct book. Its spoke joins the time-exit concept at the centre.
  data.connected.forEach((id, i) => {
    const a = (tau * i) / data.connected.length;
    const r = 2.92 + 0.33 * Math.sin(i * 3.9);
    o.position.set(r * Math.cos(a), r * Math.sin(a), 0.45 * Math.sin(i * 7));
    o.scale.setScalar(data.cast.some((b) => b.book === id) ? 0.082 : 0.045);
    o.updateMatrix();
    dots.setMatrixAt(i, o.matrix);
    vertices.push(0, 0, 0, ...o.position.toArray());
  });
  const lines = new T.LineSegments(
    new T.BufferGeometry().setAttribute("position", new T.Float32BufferAttribute(vertices, 3)),
    new T.LineBasicMaterial({ color: 0xffc479, transparent: true, opacity: 0.58 }),
  );
  clock.add(dots, lines);
  for (let j = 0; j < 3; j++) {
    const ring = new T.Mesh(new T.TorusGeometry(3.53 + j * 0.075, 0.006, 4, 200), gold);
    clock.add(ring);
  }
  const ticks: number[] = [];
  for (let i = 0; i < 60; i++) {
    const a = (tau * i) / 60;
    for (const r of [i % 5 ? 3.82 : 4, 3.73]) ticks.push(Math.cos(a) * r, Math.sin(a) * r, 0);
  }
  clock.add(
    new T.LineSegments(
      new T.BufferGeometry().setAttribute("position", new T.Float32BufferAttribute(ticks, 3)),
      new T.LineBasicMaterial({ color: 0xffda98 }),
    ),
  );
  const hand = new T.Group(),
    needle = new T.Mesh(new T.BoxGeometry(0.026, 3.54, 0.024), gold);
  needle.position.y = 1.67;
  hand.add(needle);
  clock.add(hand);
  const core = new T.Mesh(orb, gold);
  core.scale.setScalar(0.17);
  clock.add(core);
  // Warm points mark only the profiles that share the time-exit tag.
  const strands: number[] = [];
  data.profiles.forEach(({ linked }, i) => {
    if (!linked) return;
    const end = field.centers[i];
    const arc = new T.QuadraticBezierCurve3(
      new T.Vector3(),
      new T.Vector3(end.x * 0.65, 0.9 + hash01(i, 43) * 0.9, end.z * 0.33),
      end,
    );
    const path = arc.getPoints(36);
    for (let n = 1; n < path.length; n++) strands.push(...path[n - 1].toArray(), ...path[n].toArray());
  });
  const links = new T.LineSegments(
    new T.BufferGeometry().setAttribute("position", new T.Float32BufferAttribute(strands, 3)),
    new T.LineBasicMaterial({ transparent: true, blending: T.AdditiveBlending, color: 0xffcf89 }),
  );
  galaxy.add(links);
  // Fine additive halos behind the 25 points and central pin.
  const haloMaterial = new T.ShaderMaterial({
    uniforms: { size: { value: 1 } },
    transparent: true,
    depthWrite: false,
    blending: T.AdditiveBlending,
    vertexShader: `uniform float size;
      void main(){gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
        gl_PointSize=size/max(.1,gl_Position.w);}`,
    fragmentShader: `void main(){vec2 p=gl_PointCoord-.5;float r=dot(p,p);
      gl_FragColor=vec4(1.,.62,.2,.6*exp(-r*56.)+.12*exp(-r*16.));}`,
  });
  const halos = new T.Points(
    new T.BufferGeometry().setAttribute(
      "position",
      new T.Float32BufferAttribute([...vertices.filter((_, i) => i % 6 >= 3), 0, 0, 0], 3),
    ),
    haloMaterial,
  );
  clock.add(halos);
  const v = new T.Vector3();
  let last = -1;
  function render(renderer: Three, w: number, h: number, time: number, reduced: boolean) {
    const t = reduced
      ? [4, 12, 22, 35, 39, 44, time >= 52 ? 56 : 49, 64][cutTimes.filter((n) => time >= n).length]
      : time;
    if (last === t && camera.aspect === w / h && !galaxy.visible) return;
    last = t;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    sky.material.uniforms.elapsed.value = t;
    const portrait = w / h < 0.93;
    const fit = Math.max(1, (h / w) * 0.77);
    const intro = t < 9.4,
      hero = t >= 32.6 && t < 46.6,
      reveal = t >= 46.6 && t < 61.8;
    library.visible = t >= 9.4 && t < 16;
    books.visible = intro || hero || reveal;
    galaxy.visible = !books.visible && !library.visible;
    clock.visible = reveal;
    key.position.set(3 * Math.sin(t * 0.58), 3, 4);
    camera.position.set(0, 0, 6);
    camera.up.set(0, 1, 0);
    const look = new T.Vector3();
    if (intro || hero) {
      const i = intro ? 3 : t < 37.2 ? 0 : t < 41.8 ? 1 : 2;
      const f = intro ? t / 9.4 : (t - portraits[i]) / 4.6;
      const side = i % 2 === 0 ? 1 : -1;
      const pull = intro ? ease(f * 1.18) : f;
      camera.position.set(
        (0.95 - 0.95 * pull) * side,
        0.32 - 0.6 * pull,
        (intro ? 1.62 + 4.5 * pull : 4.25 + 1.8 * f) * fit,
      );
      volumes.forEach((book, j) => {
        book.visible = i === j;
        book.position.set(intro || portrait ? 0 : side * 1.37, portrait && !intro ? 0.83 : 0, 0);
        book.rotation.set(-0.09 + 0.17 * pull, side * (-0.33 + 0.19 * pull), side * (-0.1 + 0.14 * pull));
      });
      if (intro) look.y = 0.4 * (1 - pull);
    } else if (library.visible) {
      const u = (t - 9.4) / 6.6;
      camera.position.set(Math.sin(u * 2) * 1.9, -2.6 + u * 3, 4 - 28 * u);
      look.set(0, 0, -42);
      library.rotation.z = 0.35 * u;
    } else if (reveal) {
      const u = ease((t - 46.6) / 6.4);
      camera.position.set(2.8 * (1 - u), 1.2 * (1 - u), (7 + 7.7 * u) * Math.max(1, fit * 1.06));
      const drift = ease((t - 52) / 10);
      clock.rotation.set(0.44 - 0.33 * u + 0.25 * drift, -0.65 + 0.74 * u - 0.5 * drift, t * 0.02);
      haloMaterial.uniforms.size.value = h * renderer.getPixelRatio() * 0.82;
      camera.position.z -= 1.65 * drift;
      camera.position.x -= 1.1 * drift;
      clock.scale.setScalar(0.45 + 0.55 * u);
      hand.rotation.z = (-tau * (Math.floor(t) + ease((t % 1) * 6))) / 60;
      lines.geometry.setDrawRange(0, 2 * Math.ceil(data.connected.length * ease((t - 49) / 4)));
      clock.position.set(portrait ? 0 : 2.75 * u, portrait ? 3.15 * u : 0, 0);
      volumes.forEach((book, i) => {
        book.visible = i < 3 && u < 0.99;
        const a = (i * tau) / 3 + t * 0.26;
        book.scale.setScalar(1 - u * 0.96);
        book.position.set(
          Math.cos(a) * (1.8 + u) * (portrait ? 0.76 : 1) + clock.position.x,
          Math.sin(a) * (1.5 + u),
          1.1 + 0.45 * Math.cos(a),
        );
        book.rotation.set(0.09, -0.22 + 0.2 * i, -0.11 + 0.08 * i);
      });
    } else {
      const u = clamp((t - 16) / 16.6),
        final = t >= 61.8;
      const a = final ? 1.15 + (t - 61.8) * 0.055 : 0.7 + u * 1.05;
      const r = final ? 7 + (t - 61.8) * 1.48 : 15.9 - 10 * u;
      const pitch = final ? 0.25 + (t - 61.8) * 0.043 : 0.14 + 0.46 * Math.sin(Math.PI * u * 0.88);
      camera.position.set(
        Math.sin(a) * r * Math.cos(pitch),
        r * Math.sin(pitch),
        Math.cos(a) * r * Math.cos(pitch),
      );
      field.pixels.value = renderer.getPixelRatio() * h * 1.42;
      field.elapsed.value = t;
      links.visible = final;
      links.material.opacity = 0.48 * ease((t - 61.8) / 1.8);
    }
    camera.lookAt(look);
    camera.updateMatrixWorld();
    renderer.setViewport(0, 0, w, h);
    renderer.render(scene, camera);
    // Attach sparse nameplates to the actual moving cluster centres.
    const tags = renderer.domElement.closest(".bv")?.querySelectorAll(".bv-signature");
    const placed: number[][] = [];
    tags?.forEach((el: HTMLElement) => {
      const j = Number(el.dataset.index);
      v.copy(field.centers[j]).project(camera);
      el.style.transform =
        "translate(-50%,-100%) translate(" + ((v.x + 1) * w) / 2 + "px," + ((1 - v.y) * h) / 2 + "px)";
      const x = (v.x * w) / 2,
        y = (v.y * h) / 2;
      const visible =
        v.z < 1 &&
        Math.abs(x) < w / 2 - 85 &&
        y < h / 2 - 70 &&
        y > -0.44 * h &&
        !placed.some(([px, py]) => Math.abs(px - x) < 175 && Math.abs(py - y) < 60);
      el.style.opacity = visible ? "1" : "0";
      if (visible) placed.push([x, y]);
    });
  }
  return {
    render,
    dispose() {
      scene.remove(sky);
      sky.material.dispose();
      scene.traverse((obj: Three) => {
        obj.geometry?.dispose();
        obj.material?.map?.dispose();
        obj.material?.dispose();
        if (obj.isInstancedMesh) obj.dispose?.();
      });
    },
  };
}
