import { filmFlight } from "../../services/graph/film";
import {
  planetFrame,
  playbackFrame,
  eyeDistance,
  flightBank,
  approachDuration,
  flightDuration,
  entryTime,
  homeShot,
  bookShot,
  approachArc,
  obliqueTilt,
  homeProgress,
  returnBearing,
  homeLayer,
  travel,
} from "../../services/graph/bookCamera";
import { Fragment, useEffect, useRef, useState } from "react";
import { loadThree, type Three } from "./three";
import { hash01 } from "../../services/graph/universe";
import { dandelion } from "../../services/graph/cosmos";
import { centeredLabel, clusterCenter, clusterDensity, clusterStar, galaxyDistance, motionRatio, renderRatio } from "../../services/graph/bookCluster";

export interface Body {
  key: number;
  name: string;
  weight: number;
  counts: number[];
  color: string;
  kind: string;
  terminal: boolean;
}
export interface HomeFlight {
  target: string;
  layers: number;
  passes: Array<{
    trail: string;
    build: () => { bodies: Body[]; edges: number[][]; parentKey: number; parentColor: string };
  }>;
}
interface Props {
  departing: React.RefObject<{ panel: HTMLElement; scroll: number } | null>;
  flights: Map<string, Flight>;
  home?: HomeFlight;
  inward?: HomeFlight;
  filmAudio?: HTMLAudioElement;
  onReach?: (level: number) => void;
  onHome?: () => void;
  onSettled?: (trail: string) => void;
  trail: string;
  depth: number;
  parentKey?: number;
  parentColor: string;
  bodies: Body[];
  model: string;
  top: boolean;
  paused: boolean;
  reset: number;
  select: (i: number) => void;
  edges: number[][];
}
const tau = Math.PI * 2;
// Stars use one point buffer. The radial falloff leaves empty space completely black.
const vertexShader = `
attribute float mass;
attribute vec4 orbit;
uniform float elapsed;
attribute vec3 tint;
varying vec3 v;
varying float glint;
varying float sharpness;
uniform float pixels;
void main(){
 float angle=elapsed*orbit.z;
 vec3 p=position;
 p.xz=orbit.xy+mat2(cos(angle),sin(angle),-sin(angle),cos(angle))*(p.xz-orbit.xy);
 vec4 eye=modelViewMatrix*vec4(p,1.);
 // Bend only the distant side of the decorative disk. Work in eye space
 // so the arc changes with inclination and never moves a selectable body.
 if(orbit.w>150.){
   vec3 origin=modelViewMatrix[3].xyz;
   float unit=length(modelViewMatrix[0].xyz);
   vec3 offset=(eye.xyz-origin)/max(unit,.001);
   float behind=smoothstep(.06,1.3,-offset.z);
   float bend=.48*behind*exp(-dot(offset.xy,offset.xy)*.64);
   eye.xy+=offset.xy*unit*bend/(.28+length(offset.xy));
 }
 gl_Position=projectionMatrix*eye;
 float diameter=mass*pixels/max(.4,gl_Position.w);
 bool cluster = orbit.w < 50.;
 float light=1.;
 if(cluster){
   // Light the near hemisphere and attenuate stars behind the center.
   vec3 offset=p-vec3(orbit.x,orbit.w,orbit.y);
   vec3 n=normalize(normalMatrix*offset);
   float front=dot(n,normalize(-eye.xyz));
   float key=max(0.,dot(n,normalize(vec3(-.58,.72,.42))));
   float edge=1.-smoothstep(.02,.30,abs(front));
   light=(.44+.78*smoothstep(-.32,.34,front))*(.63+1.24*key)+edge*(.2+.52*key);
   diameter*=.82+.25*smoothstep(-.35,.65,front);
 }
 gl_PointSize=clamp(diameter,1.25,mass>.25 ? 108. : 42.);
 sharpness=mass>.25 ? -1. : smoothstep(2.,9.,diameter);
 // Glints belong to rare luminous stars, never to the broad diffuse halos.
 float phase=dot(position,vec3(83.1,31.7,42.9));
 glint=smoothstep(.08,.13,mass)*(1.-smoothstep(.18,.25,mass))*smoothstep(5.,11.,diameter);
 float pulse=.94+.06*sin(phase+elapsed*(.6+mass*4.));
 v=tint*pulse*light;
}`;
const fragmentShader = `
varying vec3 v;
varying float glint;
varying float sharpness;
uniform float opacity;
void main(){
 vec2 p=abs(gl_PointCoord*2.-1.);
 float r=dot(p,p);
 if(r>1.)discard;
 // Keep diffuse cloud centers soft, but give individual stars a defined disc.
 float d=sqrt(r);
 float s=max(0.,sharpness);
 float radius=mix(.34,.19,s);
 float edge=mix(.27,.045,s);
 float core=(1.-smoothstep(radius-edge,radius+edge,d))*(1.+.6*s);
 if(sharpness<0.)core=exp(-r*7.);
 float halo=mix(.055,.025,s)*(1.-d);
 float spike=glint*exp(-min(p.x,p.y)*32.-r*2.);
 vec3 radiance=v*(core+halo+.28*spike)+glint*.34*core*core;
 gl_FragColor=vec4(radiance*.76,opacity);
}`;
// Planetary light is tied to the stellar core. Axial rotation and latitude
// dependent winds both use the flight clock so reversing time retraces them.
function planets(T: Three, elapsed: { value: number }, halo = false) {
  return new T.ShaderMaterial({
    transparent: true,
    defines: halo ? { RIM_LIGHT: 1 } : {},
    depthWrite: !halo,
    blending: halo ? T.AdditiveBlending : T.NormalBlending,
    uniforms: {
      visibility: { value: 1 },
      elapsed,
      lensShift: { value: new T.Vector2() },
      hiddenIndex: { value: -1 },
      lightOffset: { value: new T.Vector3() },
    },
    vertexShader: `
 uniform vec2 lensShift;
 uniform int hiddenIndex;
 uniform vec3 lightOffset;
 varying vec3 local;
 varying vec3 tint;
 varying vec3 normalEye;
 varying vec3 sunEye;
 varying vec3 toEye;
 void main(){
   if(gl_InstanceID==hiddenIndex){ gl_Position=vec4(2.,2.,2.,1.); return; }
   local=position;
   tint=instanceColor;
   normalEye=normalize(normalMatrix*normal);
   vec3 center=instanceMatrix[3].xyz;
   sunEye=normalize(normalMatrix*(vec3(-.95,2.3,1.)-center-lightOffset));
   vec4 eye=modelViewMatrix*instanceMatrix*vec4(position,1.);
   toEye=-eye.xyz;
   #ifdef RIM_LIGHT
     toEye.xy-=lensShift*modelViewMatrix[3].z;
     if(isOrthographic) toEye=vec3(0.,0.,1.);
   #endif
   // Shift the optical axis for the off-center portrait to keep its limb circular.
   eye.xy-=lensShift*(eye.z-modelViewMatrix[3].z);
   gl_Position=projectionMatrix*eye;
 }`,
    fragmentShader: halo ? `
 uniform float visibility;
 varying vec3 tint;
 varying vec3 normalEye;
 varying vec3 sunEye;
 varying vec3 toEye;
 void main(){
   vec3 n=normalize(normalEye);
   float facing=abs(dot(n,normalize(toEye)));
   // The shell extends 16% past the body. Its light peaks at the visible limb,
   // falling away softly into space and into the volume of the star cloud.
   float d=facing-.51;
   float shine=max(0.,dot(n,normalize(sunEye)));
   float glow=exp(-d*d*22.)*.12+exp(-d*d*165.)*.16;
   vec3 color=mix(tint,vec3(1.),.12+.33*shine);
   gl_FragColor=vec4(color*glow*(.32+1.32*shine*shine),visibility);
 }` : `
 uniform float visibility;
 uniform float elapsed;
 uniform mat3 normalMatrix;
 varying vec3 local;
 varying vec3 tint;
 varying vec3 normalEye;
 varying vec3 sunEye;
 varying vec3 toEye;
 void main(){
   vec3 n=normalize(normalEye);
   vec3 eye=normalize(toEye);
   vec3 sun=normalize(sunEye);
   float facing=clamp(dot(n,eye),0.,1.);
   float fresnel=pow(1.-facing,4.);
   // Flow fine mineral striations around the axis. Filter the fine detail
   // by pixel footprint so it fades out on the smallest or distant planets.
   vec3 p=normalize(local);
   float seed=dot(tint,vec3(3.,5.,7.));
   float spin=seed+elapsed*(.11+.027*cos(p.y*22.));
   p.xz=mat2(cos(spin),sin(spin),-sin(spin),cos(spin))*p.xz;
   float eddy=sin(13.*p.x+3.*sin(p.z*7.+4.*p.y))+sin(p.z*18.+p.x*16.);
   float lat=p.y+.014*eddy+.006*sin(35.*p.x+13.*p.z+eddy);
   float footprint=.01;
   #if __VERSION__ >= 300
     footprint=fwidth(lat);
   #endif
   float grain=1.-smoothstep(.006,.026,footprint);
   float bands=sin(lat*(28.+8.*sin(seed))+eddy*.2+seed)+.52*cos(lat*61.+seed);
   float flecks=sin(108.*p.x+eddy)*sin(125.*p.z+3.*eddy);
   float veins=grain*(.45*cos(lat*147.+eddy)+.25*sin(lat*311.));
   vec3 metal=mix(tint,vec3(.89,.93,1.),.19+.08*bands);
   float relief=.038*bands+.04*veins+.013*grain*flecks;
   vec3 axis=normalize(normalMatrix[1]);
   vec3 brushed=normalize(n+(axis-n*dot(n,axis))*relief);
   float cosine=dot(brushed,sun);
   float light=smoothstep(-.13,.2,cosine)*sqrt(max(0.,.08+.92*cosine));
   // Reflect a cool overhead sky and a narrow band of warm galactic light.
   // The reflected direction changes with the camera even on the night side.
   vec3 ray=reflect(-eye,brushed);
   float horizon=dot(ray,axis)+.13*sin(ray.x*4.+ray.z*2.);
   float ribbon=exp(-horizon*horizon*65.);
   float glint=max(dot(ray,sun),0.);
   vec3 sky=vec3(.42,.64,1.)*(.05+.34*smoothstep(.15,.96,ray.y));
   sky+=vec3(1.,.85,.66)*ribbon*(.16+.28*max(0.,ray.x));
   vec3 reflection=sky*mix(metal,vec3(1.),.32+fresnel*.68);
   vec3 specular=mix(metal,vec3(1.,.95,.86),.72)*
     (.46*pow(glint,12.)+1.05*pow(glint,110.));
   vec3 rim=mix(metal,vec3(.75,.87,1.),.58)*fresnel*(.46+.44*light);
   vec3 surface=metal*(.1+.57*light)*(.95+.16*bands+.13*veins+.06*grain*flecks);
   gl_FragColor=vec4(surface+reflection+specular+rim,visibility);
 }`,
  });
}
// Share the planet transforms, light source and selection mask with the outer glow.
function rimLights(T: Three, count: number, elapsed: { value: number }, surface?: Three) {
  const material = planets(T, elapsed, true);
  const rim = new T.InstancedMesh(new T.SphereGeometry(1.16, 32, 20), material, count);
  if (surface) {
    rim.instanceMatrix = surface.instanceMatrix;
    rim.instanceColor = surface.instanceColor;
    material.uniforms = surface.material.uniforms;
    surface.add(rim);
  }
  return rim;
}

// A distant sky and nearer dust share a single draw. Camera translation affects
// the near shell more strongly, so dragging and flying both produce parallax.
// A shallow field of ice-blue and amber motes. Project each at its own depth
// so the near ones glide past the lens faster than the distant star field.
function passageDust(T: Three, viewport: { value: Three }) {
  const seeds = new Float32Array(840 * 3);
  for (let i = 0; i < seeds.length; i++) seeds[i] = hash01(i, 521);
  const geometry = new T.BufferGeometry();
  geometry.setAttribute("position", new T.BufferAttribute(seeds, 3));
  const dust = new T.Points(geometry, new T.ShaderMaterial({
    uniforms: { viewport, distanceAlong: { value: 0 }, intensity: { value: 0 } },
    transparent: true,
    depthWrite: false,
    depthTest: false,
    blending: T.AdditiveBlending,
    vertexShader: `
      uniform vec2 viewport;
      uniform float distanceAlong, intensity;
      varying vec3 light;
      void main() {
        float depth = fract(position.z - distanceAlong * (.28 + .15 * position.y));
        vec2 ray = position.xy * 2. - 1.;
        ray.x *= 1.65;
        vec2 screen = ray / (.24 + depth);
        screen.x *= viewport.y / viewport.x;
        gl_Position = vec4(screen, 0., 1.);
        float nearEye = 1. - depth;
        float fade = smoothstep(0., .20, depth) * smoothstep(0., .22, nearEye);
        float size = nearEye * nearEye;
        gl_PointSize = clamp(viewport.y / 810., .8, 2.) * (2. + 7. * size);
        vec3 tint = mix(vec3(.54,.81,1.), vec3(1.,.8,.56), pow(position.z, 4.));
        light = tint * intensity * fade * (.24 + .66 * size);
      }`,
    fragmentShader: `
      varying vec3 light;
      void main() {
        vec2 p = gl_PointCoord * 2. - 1.;
        float r = dot(p,p);
        gl_FragColor = vec4(light, exp(-12.*r) + .12*exp(-3.*r));
      }`,
  }));
  dust.frustumCulled = false;
  dust.renderOrder = 20;
  return dust;
}

function starField(T: Three, clock: { value: number }) {
  const background = 46000;
  const galaxies = 86,
    starsPerGalaxy = 880;
  const nebulaStart = background + galaxies * starsPerGalaxy;
  const clouds = 14;
  const knots = 640;
  const count = nebulaStart + clouds * knots;
  const positions = new Float32Array(count * 3);
  const traits = new Float32Array(count * 3);
  for (let i = 0; i < background; i++) {
    const longitude = tau * hash01(i, 80);
    const latitude =
      i % 4 === 0
        ? 0.46 * Math.sin(longitude + 0.5) + (hash01(i, 81) + hash01(i, 82) - 1) * 0.24
        : Math.asin(2 * hash01(i, 81) - 1);
    const distance = 36 + 112 * hash01(i, 83);
    const radius = distance * Math.cos(latitude);
    positions.set(
      [radius * Math.cos(longitude), distance * Math.sin(latitude), radius * Math.sin(longitude)],
      3 * i,
    );
    traits.set([hash01(i, 84), hash01(i, 85), hash01(i, 86)], 3 * i);
  }
  // Distribute galaxies across three depths, each with its own inclination
  // and spiral pitch. Negative temperature marks these decorative stars.
  for (let j = 0; j < galaxies; j++) {
    const angle = j * 2.399963;
    const y = 1 - (2 * (j + 0.5)) / galaxies;
    const flat = Math.sqrt(1 - y * y);
    const center = new T.Vector3(Math.cos(angle) * flat, y, Math.sin(angle) * flat).multiplyScalar(
      galaxyDistance(j),
    );
    // Tilt relative to the line of sight so the spiral arms remain readable.
    const plane = new T.Quaternion().setFromUnitVectors(new T.Vector3(0, 0, 1), center.clone().normalize());
    const tilt = new T.Euler(0.32 + hash01(j, 91) * 1.08, 0, hash01(j, 93) * Math.PI, "ZXY");
    const size = 10 + hash01(j, 94) * 5;
    const pitch = 3 + hash01(j, 95) * 4;
    for (let i = 0; i < starsPerGalaxy; i++) {
      const k = background + j * starsPerGalaxy + i;
      const r = hash01(k, 96) ** 1.65;
      const phi = (i % 2) * Math.PI + r * pitch + hash01(k, 97) * 0.75;
      const star = new T.Vector3(r * Math.cos(phi), r * Math.sin(phi), (hash01(k, 98) - 0.5) * 0.09);
      star
        .multiplyScalar(size)
        .applyEuler(tilt)
        .applyQuaternion(plane)
        .add(center)
        .toArray(positions, 3 * k);
      traits.set([r, -1 - hash01(j, 99), hash01(k, 100)], 3 * k);
    }
  }
  // Short, tapered strands of gas share the star draw. Leave dark gaps
  // between them, with a second set above the equator for low camera angles.
  for (let j = 0; j < clouds; j++) {
    const longitude = -0.25 + (j * tau) / 7 + (j % 2) * 0.22 + (j >= 7 ? 0.4 : 0);
    const latitude = (j >= 7 ? 1 : -1) * (j % 2 ? 0.69 : 0.19);
    for (let i = 0; i < knots; i++) {
      const k = nebulaStart + j * knots + i;
      const t = hash01(k, 110) * 2 - 1;
      const filament = i % 5;
      const wave = Math.sin(t * 4 + j) * 0.04 + 0.014 * Math.sin(t * 11 + filament + j);
      const width = 0.013 + 0.045 * hash01(k, 111);
      const lat =
        latitude + t * (j % 3 ? 0.17 : -0.14) + wave +
        (filament - 2) * 0.019 + width * (hash01(k, 112) + hash01(k, 113) - 1);
      const lon = longitude + t * 0.44;
      const r = 180 * Math.cos(lat);
      positions.set([r * Math.sin(lon), 180 * Math.sin(lat), -r * Math.cos(lon)], 3 * k);
      traits.set([width, -3 - (j % 2), (1 - t * t) ** 2], 3 * k);
    }
  }
  const geometry = new T.BufferGeometry();
  geometry.setAttribute("position", new T.BufferAttribute(positions, 3));
  geometry.setAttribute("traits", new T.BufferAttribute(traits, 3));
  const viewport = { value: new T.Vector2() };
  const material = new T.ShaderMaterial({
    depthWrite: false,
    depthTest: false,
    transparent: true,
    blending: T.AdditiveBlending,
    uniforms: { elapsed: clock, viewport },
    vertexShader: `
     attribute vec3 traits;
     uniform float elapsed;
     uniform vec2 viewport;
     varying vec3 light;
     varying float flare;
     void main(){
       vec3 ray=mat3(viewMatrix)*(position-cameraPosition*.35);
       float aspect=viewport.x/viewport.y;
       gl_Position=vec4(ray.x*2.414/aspect,ray.y*2.414,0.,-ray.z);
       if(traits.y<=-3.){
         flare=-1.;
         vec3 gas=mix(vec3(.18,1.,.71),vec3(.67,.32,1.),-traits.y-3.);
         light=gas*traits.z*.033;
         gl_PointSize=viewport.y*(.022+traits.x);
         return;
       }
       float bright=pow(traits.x,8.);
       flare=pow(traits.x,180.);
       float pulse=.9+.1*sin(elapsed*(.5+traits.y)+traits.z*55.);
       vec3 tint=mix(vec3(.71,.84,1.),vec3(1.,.81,.62),traits.y);
       tint=mix(vec3(1.),tint,smoothstep(.58,1.,traits.z));
       if(traits.y<0.){
         flare=0.;
         vec3 arm=mix(vec3(.48,.66,1.),vec3(1.,.65,.42),-traits.y-1.);
         light=mix(vec3(1.,.88,.73),arm,smoothstep(.04,.36,traits.x))*(.17+.34*traits.z);
         // Distant spirals cover fewer pixels. Dim their stars to avoid
         // additive blending turning their concentrated cores solid white.
         float proximity=clamp(128./length(ray),.28,1.08);
         light*=proximity;
         gl_PointSize=clamp(viewport.y/310.,1.7,4.8)*mix(.66,1.,proximity);
         return;
       }
       light=tint*pulse*(.29+.92*bright+.6*flare);
       gl_PointSize=max(2.,(1.8+2.8*bright+11.*flare)*clamp(viewport.y/800.,.68,1.75));
     }`,
    fragmentShader: `
     varying vec3 light;
     varying float flare;
     void main(){
       vec2 p=abs(gl_PointCoord*2.-1.);
       float d=dot(p,p);
       if(flare<0.){
         gl_FragColor=vec4(light,exp(-d*4.)*(1.-smoothstep(.5,1.,d)));
         return;
       }
       float core=mix(1.-smoothstep(.045,.34,d),exp(-d*54.),flare);
       float rays=exp(-min(p.x,p.y)*25.-d*3.);
       gl_FragColor=vec4(light*.96,core+flare*(.19*exp(-d*3.)+.44*rays));
     }`,
  });
  const stars = new T.Points(geometry, material);
  stars.renderOrder = -20;
  stars.frustumCulled = false;
  stars.layers.set(1);
  return { stars, viewport };
}

function bodyRadius(span: number, body: Body) {
  return body.terminal ? span * 0.43 : span * 0.76 * (0.68 + 0.32 * Math.min(1, Math.log2(1 + body.weight) / 7));
}

function populate(
  T: Three,
  scene: Three,
  bodies: Body[],
  model: string,
  edges: number[][],
  bearing: number,
  top: boolean,
) {
  const count = bodies.length;
  // Fill GPU-ready buffers directly to avoid copying several growing arrays
  // on the click that starts a flight. Web and book spokes can exceed the estimate.
  const groups = bodies.filter((b) => !b.terminal).length;
  const starsPerGroup = Math.min(11500, Math.floor(79000 / Math.max(count, 1)));
  const haloCount = Math.min(2700, Math.floor(30000 / Math.max(count, 1)));
  const diskPoints = model === "Solar Galaxy" && count > 1 ? 38002 : 0;
  const capacity = Math.max(512, diskPoints + groups * (starsPerGroup + haloCount) + count);
  let orbits = new Float32Array(4 * capacity),
    pos = new Float32Array(3 * capacity),
    colors = new Float32Array(3 * capacity),
    sizes = new Float32Array(capacity),
    used = 0;
  const lines: number[] = [],
    web: number[] = [];
  function grow(data: Float32Array) {
    const buffer = new Float32Array(data.length * 2);
    buffer.set(data);
    return buffer;
  }
  function point(x: number, y: number, z: number, color: Three, size: number, light: number, orbit?: Three) {
    if (used === sizes.length) {
      orbits = grow(orbits);
      pos = grow(pos);
      colors = grow(colors);
      sizes = grow(sizes);
    }
    const i = used++;
    orbits[i * 4] = orbit?.x ?? 0;
    orbits[i * 4 + 1] = orbit?.z ?? 0;
    orbits[i * 4 + 2] = orbit?.w ?? 0;
    orbits[i * 4 + 3] = orbit?.y ?? 100;
    pos[i * 3] = x;
    pos[i * 3 + 1] = y;
    pos[i * 3 + 2] = z;
    colors[i * 3] = color.r * light;
    colors[i * 3 + 1] = color.g * light;
    colors[i * 3 + 2] = color.b * light;
    sizes[i] = size;
  }
  // Whole Map uses concentric rings. The 3D view distributes systems in depth.
  const rings = Math.ceil(Math.sqrt(count / 12));
  const centers = bodies.map((_, i) => {
    if (!top) return new T.Vector3(...clusterCenter(i, count, bearing));
    const ring = Math.ceil((Math.sqrt(1 + (4 * (i + 1) * rings * (rings + 1)) / count) - 1) / 2);
    const boundary = (n: number) => Math.floor((count * n * (n + 1)) / (rings * (rings + 1)));
    const first = boundary(ring - 1);
    const angle = (tau * (i - first)) / (boundary(ring) - first) + ring * 0.19;
    const radius = count === 1 ? 0 : rings === 1 ? 3.97 : (4.65 * ring) / rings;
    return new T.Vector3(radius * Math.cos(angle), 0, radius * Math.sin(angle));
  });
  const span = count === 1 ? 2.6 : Math.min(1.65, 3.94 / Math.sqrt(count || 1));
  function ring(c: Three, r: number, tilt: number) {
    for (let k = 0; k < 96; k++)
      for (const t of [k, k + 1]) {
        const a = (t * tau) / 96;
        lines.push(c.x + Math.cos(a) * r, c.y + Math.sin(a) * r * tilt, c.z + Math.sin(a) * r);
      }
  }
  function dust(c: Three, r: number, n: number, color: Three, seed: number) {
    n = Math.ceil(n * clusterDensity(seed));
    const warm = new T.Color(0xffc58a);
    for (let k = 0; k < n; k++) {
      const s = k + seed * 100003;
      const { x, y, z, size } = clusterStar(model, seed, k, n);
      const hue = k % 11 === 0 ? warm : k % 5 === 0 ? white : color;
      point(
        c.x + r * x,
        c.y + r * y,
        c.z + r * z,
        hue,
        size,
        0.24 + hash01(s, 4) ** 4 * 1.5,
        { x: c.x, y: c.y, z: c.z, w: 0.03 },
      );
    }
  }
  const white = new T.Color(0xfff5e8);
  const origin = new T.Vector3();
  if (model === "Solar Galaxy" && count > 1) {
    // A rotating stellar bar, white bulge and four branching spiral arms.
    const spin = { x: 0, y: top ? 100 : 200, z: 0, w: 0.044 };
    const ice = new T.Color(0x93bdff),
      rose = new T.Color(0xff91bd),
      pearl = new T.Color(0xffffff);
    const gold = new T.Color(0xffdbaf);
    point(0, 0, 0, pearl, 1.9, 0.64, spin);
    point(0, 0, 0, pearl, 0.96, 1.3, spin);
    for (let i = 0; i < 6800; i++) {
      const a = tau * hash01(i, 41),
        r = hash01(i, 42) ** 1.6;
      point(
        1.28 * r * Math.cos(a),
        (hash01(i, 43) + hash01(i, 44) - 1) * 0.48 * Math.sqrt(r),
        0.67 * r * Math.sin(a),
        r < 0.58 ? pearl : gold,
        0.039 + 0.092 * hash01(i, 45) ** 4,
        0.26,
        spin,
      );
    }
    // Cool outer arms and warm inner bar. Soft gas knots follow the
    // same orbital clock as the sharp stars, including on a reverse flight.
    const gas = new T.Color(0x91b5fa);
    for (let i = 0; i < 26000; i++) {
      const f = hash01(i, 51),
        r = 0.56 + 5.45 * f;
      const scatter = hash01(i, 52) + hash01(i, 53) - 1;
      const branch = i % 7 < 2;
      const a =
        ((i % 4) * tau) / 4 +
        2.42 * Math.log(0.38 + r * 0.66) +
        (branch ? 0.08 + f * 0.52 : 0) +
        scatter * (i % 5 === 0 ? 1.5 : 0.14 + 0.18 * (1 - f));
      const knot = Math.sin(36 * f + (i % 4)) ** 8;
      // Narrow, ragged dust lanes at the inner edge of each spiral arm.
      const lane = (scatter + 0.2 + 0.09 * Math.sin(39 * f + (i % 4))) * 6;
      const transmission = 1 - 0.94 * Math.exp(-lane * lane);
      const strength = (1 - f * f) * (branch ? 0.58 : 1) * (i % 2 ? 0.56 : 1);
      const x = r * Math.cos(a);
      const z = r * Math.sin(a);
      const warp = 0.32 * f * f * Math.sin(a + 0.64);
      const y = (hash01(i, 54) + hash01(i, 55) - 1) * (0.25 - 0.14 * f) + warp;
      if (i % 5 === 1) {
        const shade = f < 0.2 ? gold : knot > 0.74 ? rose : gas;
        point(
          x, y * 0.65, z, shade, 0.26 + 0.4 * hash01(i, 59),
          transmission * strength * (0.019 + 0.033 * knot), spin,
        );
      }
      const hue = f < 0.18 ? gold : i % 9 === 0 ? rose : i % 3 === 0 ? pearl : ice;
      point(
        x,
        y,
        z,
        hue,
        0.024 + 0.075 * hash01(i, 56) ** 6 + (i % 19 === 0 ? 0.22 * knot : 0),
        transmission * (0.34 + 0.37 * knot + hash01(i, 57) ** 9) * strength,
        spin,
      );
    }
  }
  if (count && model === "Original Universe") {
    ring(origin, 1.75, 0);
    for (let k = 0; k < 480; k++)
      point(Math.cos(k) * 1.75, 0, Math.sin(k) * 1.75, new T.Color(0x9ac4ff), 0.045, 0.7);
  }
  const elapsed = { value: 0 };
  const leaves = bodies.filter((b) => b.terminal).length;
  const mesh = leaves ? new T.InstancedMesh(new T.SphereGeometry(1, 48, 32), planets(T, elapsed), leaves) : null;
  const cloudRims = groups ? rimLights(T, groups, elapsed) : null;
  let cloudIndex = 0;
  let planetIndex = 0;
  const matrix = new T.Matrix4();
  centers.forEach((c: Three, i: number) => {
    const b = bodies[i],
      color = new T.Color(b.color),
      r = bodyRadius(span, b);
    if (b.terminal) {
      const size = r;
      mesh.setMatrixAt(planetIndex, matrix.makeScale(size, size, size).setPosition(c));
      mesh.setColorAt(planetIndex++, color);
      point(c.x, c.y, c.z, color, size * 3.4, 0.52);
      if (i % 3 === 1) ring(c, size * 1.48, 0.35);
      return;
    }
    cloudRims.setMatrixAt(cloudIndex, matrix.makeScale(r, r, r).setPosition(c));
    cloudRims.setColorAt(cloudIndex++, color);
    point(c.x, c.y, c.z, color, r * 1.25, 0.55);
    if (model === "Original Universe") {
      dust(c, r, Math.floor(starsPerGroup * 0.55), color, b.key);
      const burst = dandelion(b.counts, r, b.key, 1);
      burst.book.forEach(([x, y, z], j) => {
        point(c.x + x, c.y + y, c.z + z, color, 0.18, 2);
        for (const [dx, dy, dz] of burst.leaf[j]) {
          point(c.x + dx, c.y + dy, c.z + dz, color, 0.072, 1.6);
          lines.push(c.x + x, c.y + y, c.z + z, c.x + dx, c.y + dy, c.z + dz);
        }
      });
    } else dust(c, r, starsPerGroup, color, b.key);
    // Faint stars just beyond the edge keep the boundary soft in every projection.
    for (let j = 0; j < haloCount; j++) {
      const { x, y, z, radius, size } = clusterStar(model, b.key, j, haloCount, true);
      const spin = model === "Solar Galaxy" ? 0.19 : 0.055;
      point(
        c.x + r * x,
        c.y + r * y,
        c.z + r * z,
        color,
        size,
        (0.67 * (1.08 - radius)) / 0.12,
        { x: c.x, y: c.y, z: c.z, w: spin },
      );
    }
    if (model === "Cosmic Web") {
      for (const [, j] of edges.filter(([a]) => a === i)) {
        const other = centers[j];
        for (let k = 0; k < Math.min(550, 32000 / edges.length); k++) {
          const f = hash01(k, i),
            offset = Math.sin(f * Math.PI);
          const p = c.clone().lerp(other, f);
          point(
            p.x + (hash01(k, 1) - 0.5) * offset * 0.15,
            p.y + offset * 0.3,
            p.z + offset * 0.1,
            color,
            0.045,
            0.5,
          );
        }
      }
    }
  });
  for (const [a, b] of edges)
    if (centers[a] && centers[b]) web.push(...centers[a].toArray(), ...centers[b].toArray());
  if (mesh) {
    rimLights(T, leaves, elapsed, mesh);
    scene.add(mesh);
  }
  if (cloudRims) scene.add(cloudRims);
  function segments(vertices: number[], color: number, opacity: number) {
    const g = new T.BufferGeometry();
    g.setAttribute("position", new T.Float32BufferAttribute(vertices, 3));
    scene.add(new T.LineSegments(g, new T.LineBasicMaterial({ color, transparent: true, opacity })));
  }
  segments(lines, 0xa1b2dd, 0.35);
  segments(web, 0x77ddf9, 0.56);
  const geometry = new T.BufferGeometry();
  geometry.setAttribute("position", new T.BufferAttribute(pos.subarray(0, used * 3), 3));
  geometry.setAttribute("mass", new T.BufferAttribute(sizes.subarray(0, used), 1));
  geometry.setAttribute("tint", new T.BufferAttribute(colors.subarray(0, used * 3), 3));
  geometry.setAttribute("orbit", new T.BufferAttribute(orbits.subarray(0, used * 4), 4));
  const opacity = { value: 1 },
    pixels = { value: 1 };
  scene.add(
    new T.Points(
      geometry,
      new T.ShaderMaterial({
        uniforms: { pixels, elapsed, opacity },
        vertexShader,
        fragmentShader,
        transparent: true,
        blending: T.AdditiveBlending,
        depthWrite: false,
      }),
    ),
  );
  return { centers, pixels, elapsed, span, opacity };
}
// Loose stellar streams surround the observer. They never participate in picking.
function envelope(T: Three, color: string, seed: number, time: { value: number }, opacity: { value: number }) {
  const total = 15500;
  const xyz = new Float32Array(total * 3);
  const sizes = new Float32Array(total);
  for (let i = 0; i < total; i++) {
    const a = tau * hash01(i, seed + 1);
    const scatter = hash01(i, seed + 2) + hash01(i, seed + 3) - 1;
    const lat =
      i % 3 === 0
        ? Math.asin(hash01(i, seed + 4) * 2 - 1)
        : 0.53 * Math.sin(a * 2 + seed) + 0.38 * Math.cos(3 * a) + scatter * 0.52;
    const radius = 7 + hash01(i, seed + 5) * 17;
    xyz.set(
      [radius * Math.cos(a) * Math.cos(lat), radius * Math.sin(lat), radius * Math.sin(a) * Math.cos(lat)],
      i * 3,
    );
    sizes[i] = hash01(i, seed + 6);
  }
  const geometry = new T.BufferGeometry();
  geometry.setAttribute("position", new T.BufferAttribute(xyz, 3));
  geometry.setAttribute("strength", new T.BufferAttribute(sizes, 1));
  const material = new T.ShaderMaterial({
    uniforms: { tint: { value: new T.Color(color) }, time, opacity },
    transparent: true,
    depthWrite: false,
    blending: T.AdditiveBlending,
    vertexShader: `
 attribute float strength;
 uniform float time;
 varying float brightness;
 void main(){
 vec3 p=position;
 float a=(.006+.006*strength)*time;
 p.xz=mat2(cos(a),sin(a),-sin(a),cos(a))*p.xz;
 vec4 eye=modelViewMatrix*vec4(p,1.);
 gl_Position=projectionMatrix*eye;
 // Keep points tied to their local layer during the scale transition.
 float depth=max(.1,-eye.z/max(.01,length(modelMatrix[0].xyz)));
 float defocus=1.-smoothstep(1.,7.,depth);
 float shine=pow(strength,9.);
 gl_PointSize=clamp((18.+82.*shine)/depth+3.*defocus,1.3,34.);
 brightness=(.36+.64*strength)*smoothstep(.5,2.6,depth)*(1.-.78*defocus);
 }`,
    fragmentShader: `
 uniform vec3 tint;
 uniform float opacity;
 varying float brightness;
 void main(){
 vec2 p=gl_PointCoord*2.-1.;
 float r=dot(p,p);
 float center=1.-smoothstep(.016,.094,r);
 gl_FragColor=vec4(.76*(tint+.28*center),opacity*brightness*(center+.065*exp(-r*3.)));
 }`,
  });
  const stars = new T.Points(geometry, material);
  stars.layers.set(1);
  return stars;
}

interface Pose {
  azimuth: number;
  elevation: number;
  bank: number;
  radius: number;
}

export interface Flight {
  parent: Pose;
  child: Pose;
  parentTime: number;
  childTime: number;
  parentZoom: number;
  motionLevel: number;
}
interface Layer {
  span: number;
  parentKey?: number;
  zoom: number;
  progress: number;
  portrait?: Three;
  model: string;
  top: boolean;
  group: Three;
  centers: Three[];
  bodies: Body[];
  pose: Pose;
  trail: string;
  pixels: { value: number };
  elapsed: { value: number };
  opacity: { value: number };
}
function release(group: Three) {
  group.removeFromParent();
  group.traverse((obj: Three) => {
    obj.geometry?.dispose();
    obj.material?.dispose();
    if (obj.isInstancedMesh) obj.dispose?.();
  });
}
function fade(layer: Pick<Layer, "opacity" | "group">, value: number) {
  layer.opacity.value = value;
  layer.group.traverse((obj: Three) => {
    if (obj.isInstancedMesh) obj.material.uniforms.visibility.value = value;
    if (obj.isLineSegments) {
      obj.userData.baseOpacity ??= obj.material.opacity;
      obj.material.opacity = obj.userData.baseOpacity * value;
    }
  });
}
function smooth(t: number) {
  const x = Math.max(0, Math.min(1, t));
  return x * x * (3 - 2 * x);
}

// Start a connector at the illuminated limb so the line never crosses a planet.
function connector(x: number, y: number, endX: number, endY: number, radius: number) {
  const dx = endX - x,
    dy = endY - y;
  const fraction = Math.min(1, radius / Math.max(1, Math.hypot(dx, dy)));
  return `M${x + dx * fraction} ${y + dy * fraction} L${endX} ${endY}`;
}

// Project labels radially outwards. Try nearby angles if neighbours collide.
function solarLabel(
  px: number,
  py: number,
  radius: number,
  width: number,
  height: number,
  w: number,
  h: number,
  boxes: number[][],
  featured: boolean,
) {
  const angle = Math.atan2((py - h / 2) * Math.min(2, w / h), px - w / 2);
  const gap = radius + 10;
  for (const turn of [0, 0.42, -0.42, 0.86, -0.86, 1.5, -1.5, Math.PI]) {
    const dx = Math.cos(angle + turn),
      dy = Math.sin(angle + turn);
    // Offset a label by its support along the radial direction so even
    // the inner corner clears a planet when the label runs diagonally.
    const reach = gap + (Math.abs(dx) * width + Math.abs(dy) * height) / 2;
    const x = Math.max(width / 2 + 8, Math.min(w - width / 2 - 8, px + dx * reach));
    const y = Math.max(6, Math.min(h - height - 6, py + dy * reach - height / 2));
    if (
      !featured &&
      boxes.some(([a, b, s, t]) => Math.abs(a - x) < (width + s) / 2 + 8 && y < b + t + 6 && b < y + height + 6)
    )
      continue;
    const clearance = Math.hypot(
      Math.max(0, Math.abs(px - x) - width / 2),
      Math.max(0, Math.abs(py - y - height / 2) - height / 2),
    );
    if (clearance < Math.min(6, radius)) continue;
    if (!featured && clearance < radius * 0.8 && turn !== Math.PI) continue;
    return [Math.round(x), Math.round(y)];
  }
}

export default function BookSpace(props: Props) {
  const host = useRef<HTMLDivElement>(null),
    latest = useRef(props);
  const surface = useRef<Three>(null);
  const motionLevel = useRef(0);
  const sky = useRef<ReturnType<typeof starField> | null>(null);
  const activeLayer = useRef<Layer | null>(null);
  // Retain only the active branch so rewinding can reuse uploaded particle buffers.
  const ancestors = useRef(new Map<string, Layer>()).current;
  function clearAncestors() {
    ancestors.forEach((layer) => release(layer.group));
    ancestors.clear();
  }
  useEffect(
    () => () => {
      if (activeLayer.current) release(activeLayer.current.group);
      activeLayer.current = null;
      clearAncestors();
      if (sky.current) release(sky.current.stars);
      sky.current = null;
      surface.current?.dispose();
      surface.current?.domElement.remove();
      surface.current = null;
    },
    [],
  );
  const fly = useRef<(i: number) => void>(() => {});
  latest.current = props;
  const { model, bodies, edges, reset, top, trail, depth, parentKey, parentColor, flights } = props;
  const [error, setError] = useState(false);
  useEffect(() => {
    const el = host.current!;
    let gone = false,
      dispose = () => {};
    loadThree()
      .then((T) => {
        if (gone) return;
        const renderer = (surface.current ??= new T.WebGLRenderer({ antialias: false, powerPreference: "high-performance" }));
        const canvas: HTMLCanvasElement = renderer.domElement;
        canvas.setAttribute("aria-label", "Drag to orbit or pan. Scroll to zoom. Use the layer list to find every entry.");
        if (!canvas.isConnected) el.prepend(canvas);
        const scene = new T.Scene(),
          camera = new T.PerspectiveCamera(45, 1, 0.02, 200),
          map = new T.OrthographicCamera(-6, 6, 6, -6, 0.1, 100);
        map.position.set(0, 18, 0);
        map.up.set(0, 0, -1);
        map.lookAt(0, 0, 0);

        const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
        let outgoing = activeLayer.current;
        const previous = outgoing;
        const canFly = previous && previous.model === model && !previous.top && !top && (!reduced || !!latest.current.filmAudio);
        const parentTrail = (path: string) => path.split("|").slice(0, -1).join("|");
        const entering =
          !!canFly && previous.trail === parentTrail(trail) && previous.bodies.some((b) => b.key === parentKey);
        const inward = canFly && latest.current.inward?.target === trail ? latest.current.inward : undefined;
        const home = inward ?? (canFly && latest.current.home?.target === trail ? latest.current.home : undefined);
        const reversing =
          !!canFly &&
          !home &&
          trail === parentTrail(previous.trail) &&
          bodies.some((b) => b.key === previous.parentKey);
        if (outgoing && !entering && !reversing && !home) {
          release(outgoing.group);
          clearAncestors();
          outgoing = null;
        }
        const crowded = !top && (depth === 1 || depth === 2) && bodies.length >= 10;
        const prior = entering ? flights.get(model + "|" + previous.trail) : undefined;
        const shot = bookShot(
          parentKey ?? 0,
          depth,
          crowded,
          entering ? previous.pose.elevation : undefined,
          prior ? prior.child.azimuth - prior.parent.azimuth : undefined,
        );
        const wide =
          home && previous ? homeShot(previous.pose.azimuth, previous.pose.elevation, home.layers) : undefined;
        const bearing =
          wide?.azimuth ?? (depth === 0 ? -0.28 : (entering ? previous.pose.azimuth : depth * 1.67) + shot.sweep);
        // Rewind with the expanded item's timing even as the parent is being rebuilt.
        const path = reversing ? bookShot(previous.parentKey ?? 0, depth + 1, false) : shot;
        const layoutAngle = reversing ? (flights.get(model + "|" + trail)?.child.azimuth ?? bearing) : bearing;
        let cached = reversing || home ? ancestors.get(trail) : undefined;
        ancestors.delete(trail);

        if (
          cached &&
          (cached.bodies.length !== bodies.length || bodies.some((b, i) => cached!.bodies[i].key !== b.key))
        ) {
          release(cached.group);
          cached = undefined;
        }
        const clusters = cached?.group ?? new T.Group();
        scene.add(clusters);
        const { centers, pixels, elapsed, span, opacity } =
          cached ?? populate(T, clusters, bodies, model, edges, layoutAngle, top);
        if (!cached && parentKey !== undefined)
          clusters.add(envelope(T, parentColor, parentKey, elapsed, opacity));
        const pose = { azimuth: 0, elevation: 0, bank: 0, radius: 10 };
        const current: Layer = {
          group: clusters,
          span,
          centers,
          bodies,
          pose,
          trail,
          pixels,
          elapsed,
          opacity,
          parentKey,
          zoom: 1,
          progress: 1,
          model,
          top,
        };
        // Keep one high-resolution instance of the selected planet throughout reading.
        if (!top && !bodies.length && parentKey !== undefined) {
          const portrait = new T.InstancedMesh(new T.SphereGeometry(1, 96, 64), planets(T, elapsed), 1);
          portrait.setColorAt(0, new T.Color(parentColor));
          rimLights(T, 1, elapsed, portrait);
          current.portrait = portrait;
          clusters.add(portrait);
        }
        activeLayer.current = current;
        const passes =
          home?.passes.map((pass) => {
            const stored = ancestors.get(pass.trail);
            ancestors.delete(pass.trail);
            if (stored) return stored;
            const data = pass.build();
            const group = new T.Group();
            const layer = populate(T, group, data.bodies, model, data.edges, bearing, false);
            group.add(envelope(T, data.parentColor, data.parentKey, layer.elapsed, layer.opacity));
            return { ...current, ...data, ...layer, group, trail: pass.trail, portrait: undefined };
          }) ?? [];
        const parent = inward ? passes.at(-1)! : reversing ? current : outgoing;
        const child = reversing ? outgoing : current;
        const targetIndex = parent?.bodies.findIndex((b) => b.key === child?.parentKey) ?? -1;
        const destination = parent?.centers[targetIndex];
        const landing = (!home || inward) && child?.portrait && parent?.bodies[targetIndex]?.terminal;
        const field = el.parentElement!;
        const departed = props.departing.current;
        props.departing.current = null;
        const returning = (landing && reversing) || (home && outgoing?.portrait) ? departed?.panel : undefined;
        if (returning && departed) {
          returning.inert = true;
          el.append(returning);
          returning.firstElementChild!.scrollTop = departed.scroll;
        }
        // Replace just the chosen instance during the move, leaving its siblings in orbit.
        const source = landing ? parent?.group.children.find((o: Three) => o.isInstancedMesh) : undefined;
        function selectPlanet() {
          if (!source || !parent || !child) return;
          source.material.uniforms.hiddenIndex.value = parent.bodies.slice(0, targetIndex).filter(b => b.terminal).length;
          if (entering || inward) child.portrait.material.uniforms.lightOffset.value.copy(destination);
        }
        if (!inward) selectPlanet();
        function restorePlanet() {
          if (source) source.material.uniforms.hiddenIndex.value = -1;
          returning?.remove();
        }
        let revealStart: number | undefined;
        // Keep the draw order identical in both directions, including transparent stars.
        if (outgoing) {
          if (reversing) scene.remove(clusters);
          scene.add(outgoing.group);
          if (reversing) scene.add(clusters);
          elapsed.value = outgoing.elapsed.value;
        }
        const flightKey = model + "|" + (child?.trail ?? trail);
        let flight = reversing ? flights.get(flightKey) : undefined;
        const from = outgoing ? { ...outgoing.pose } : undefined;
        const fromTime = elapsed.value;
        const initialProgress = reversing ? outgoing!.progress : 0;
        // A completed visit can have a new orbit, zoom and sky time. A reversal
        // during entry must instead reuse the original curve at its current t.
        const visited = initialProgress === 1 ? flight : undefined;
        if (visited && from) {
          const azimuth = returnBearing(visited.parent.azimuth, visited.child.azimuth, from.azimuth);
          const elevation = Math.sign(from.elevation || visited.parent.elevation) * Math.abs(visited.parent.elevation);
          flight = {
            ...visited,
            child: from,
            childTime: fromTime,
            parentTime: visited.parentTime + (fromTime - visited.childTime),
            parent: { ...visited.parent, azimuth, elevation: landing ? visited.parent.elevation : elevation },
          };
        }
        const anchor = new T.Vector3();
        const originRay = new T.Vector3(),
          finalRay = new T.Vector3();
        if (home && !trail) clearAncestors();
        for (const layer of passes) scene.add(layer.group);
        const sequence = home && outgoing ? [outgoing, ...passes] : [];
        if (home && !inward) sequence.push(current);
        let flightMs = 0;
        let reached = -1;
        if (inward) {
          clusters.visible = false;
          current.progress = 0;
          const panel = field.querySelector("article");
          if (panel) panel.inert = true;
        }
        function releasePasses() {
          for (const layer of passes) release(layer.group);
          passes.length = 0;
          sequence.length = 0;
        }
        const homeScale = outgoing?.group.scale.x ?? 1;
        const homePosition = outgoing?.group.position.clone();

        const { stars, viewport } = (sky.current ??= starField(T, elapsed));
        stars.material.uniforms.elapsed = elapsed;
        scene.add(stars);
        const dust = home && passageDust(T, viewport);
        if (dust) scene.add(dust);
        camera.layers.enable(1);
        if (top) map.layers.enable(1);
        let arriving = entering || reversing || !!home;
        let notified = false;
        let settled = false;
        let homeTarget: Pose | undefined;
        const arrival = flights.get(model + "|" + trail);
        const orbitDirection = entering
          ? Math.sign(shot.sweep)
          : arrival && arrival.child.azimuth < arrival.parent.azimuth
            ? -1
            : 1;
        fly.current = (i) => {
          if (!arriving && bodies[i]) latest.current.select(i);
        };
        const buttons = Array.from(el.querySelectorAll("button[data-body]")) as HTMLButtonElement[];
        const leaders = Array.from(el.querySelectorAll<SVGPathElement>(".bv-leaders path"));
        const order = bodies.map((_, i) => i);
        // Sample across rings before filling gaps, keeping hover priority intact.
        if (crowded && bodies.length > 16) order.sort((a, b) => hash01(a, 91) - hash01(b, 91));
        const projected: number[][] = [];
        const solar = model === "Solar Galaxy";
        let settledAt = -Infinity;
        let bank = wide?.bank ?? (depth ? shot.bank : -0.095);
        let theta = bearing,
          tilt = wide?.tilt ?? (depth ? shot.tilt : 0.47),
          zoom = 1,
          targetZoom = 1,
          drag = false,
          x = 0,
          y = 0,
          moved = 0,
          frame = 0,
          panX = 0,
          panZ = 0;
        const openingMs = top ? 1450 : 2450;
        const start = performance.now();
        let last = start;
        function pick(e: PointerEvent) {
          let best = Infinity,
            index = -1;
          projected.forEach(([x, y, radius], i) => {
            const distance = Math.hypot(e.offsetX - x, e.offsetY - y);
            if (distance < radius && distance < best) {
              best = distance;
              index = i;
            }
          });
          return index;
        }
        canvas.onpointerdown = (e) => {
          if (arriving) return;
          drag = true;
          x = e.clientX;
          y = e.clientY;
          moved = 0;
          canvas.setPointerCapture(e.pointerId);
        };
        let hover = -1;
        canvas.onpointerleave = () => {
          hover = -1;
          dirty = true;
        };
        canvas.onpointermove = (e) => {
          if (!drag) {
            const i = pick(e);
            hover = i;
            dirty = true;
            canvas.style.cursor = i < 0 ? "grab" : "pointer";
            return;
          }
          const dx = e.clientX - x,
            dy = e.clientY - y;
          if (moved === 0 && Math.hypot(dx, dy) <= 5) return;
          moved += Math.abs(dx) + Math.abs(dy);
          dirty = true;
          if (top) {
            panX -= (dx * 12) / (zoom * el.clientHeight);
            panZ -= (dy * 12) / (zoom * el.clientHeight);
          } else {
            theta -= dx * 0.006;
            tilt = obliqueTilt(tilt + dy * 0.006);
          }
          x = e.clientX;
          y = e.clientY;
        };
        canvas.onpointercancel = () => {
          drag = false;
        };
        canvas.onpointerup = (e) => {
          drag = false;
          if (arriving || moved > 5) return;
          const index = pick(e);
          if (index >= 0) fly.current(index);
        };
        canvas.onwheel = (e) => {
          dirty = true;
          e.preventDefault();
          if (arriving) return;
          targetZoom = Math.min(top ? 8 : 14, Math.max(0.45, targetZoom * Math.exp(-e.deltaY * 0.001)));
          if (reduced || top) zoom = targetZoom;
        };
        let width = 0,
          height = 0;
        const v = new T.Vector3();
        const sightline = new T.Vector3(),
          right = new T.Vector3(),
          up = new T.Vector3();
        // Fit the depth of each cluster as well as its projected horizontal and vertical extent.
        function distanceToFit(angle: number, tilt: number, bank: number, aspect: number) {
          sightline.set(Math.sin(angle) * Math.cos(tilt), Math.sin(tilt), Math.cos(angle) * Math.cos(tilt));
          right.set(Math.cos(angle), 0, -Math.sin(angle)).applyAxisAngle(sightline, bank);
          up.crossVectors(sightline, right);
          // Smooth the handoff between the bodies setting the frame bounds.
          const softMax = (a: number, b: number) => {
            const blend = Math.max(0, 0.48 - Math.abs(a - b));
            return Math.max(a, b) + (blend * blend) / 1.92;
          };
          let distance = crowded ? 7.6 : 9.8;
          const focal = 1 / Math.tan((camera.fov * Math.PI) / 360);
          centers.forEach((c: Three, i: number) => {
            const margin = bodyRadius(span, bodies[i]) * 1.1;
            const horizontal = (Math.abs(c.dot(right)) + margin) / aspect;
            const vertical = Math.abs(c.dot(up)) + margin;
            distance = softMax(distance, c.dot(sightline) + focal * softMax(horizontal, vertical) * 1.08);
          });
          return distance;
        }
        let pixelRatio = 0;
        let slowFrames = 0,
          fastFrames = 0,
          appliedLevel = -1;
        // Hold a quality level across layer changes. Isolated long frames
        // (shader compilation, background tabs) should not trigger resizing.
        function motionQuality(delta: number) {
          if (delta <= 0 || delta >= 1200 || document.hidden) return;
          const threshold = motionLevel.current >= 3 ? 36 : 24;
          slowFrames = delta > threshold ? slowFrames + 1 : Math.max(0, slowFrames - 1);
          fastFrames = delta < 18 ? fastFrames + 1 : 0;
          if (slowFrames >= 6 || (slowFrames >= 3 && delta > 90)) {
            motionLevel.current = Math.min(4, motionLevel.current + (delta > 90 ? 2 : 1));
            slowFrames = 0;
          } else if (fastFrames >= 240 && !arriving) {
            motionLevel.current = Math.max(0, motionLevel.current - 1);
            fastFrames = 0;
          }
        }
        let previousSettings: Props | undefined;
        let dirty = true;
        function orient(view: Pose) {
          camera.position.set(
            Math.sin(view.azimuth) * Math.cos(view.elevation),
            Math.sin(view.elevation),
            Math.cos(view.azimuth) * Math.cos(view.elevation),
          );
          camera.lookAt(0, 0, 0);
          camera.position.multiplyScalar(view.radius);
          camera.rotateZ(view.bank);
        }
        function composeArc(
          outer: Pose,
          inner: Pose,
          destination: Three,
          u: number,
          parent: Layer,
          child: Layer,
          elapsedMs?: number,
        ) {
          // Fly one world-space curve from the eye into the selected cluster.
          // Rescale around the target as we enter to keep its interior in camera range.
          orient(outer);
          originRay.copy(camera.position).sub(destination);
          const distance = originRay.length();
          originRay.normalize();
          orient(inner);
          finalRay.set(0, 0, 1).applyQuaternion(camera.quaternion);
          const angle = originRay.angleTo(finalRay);
          const arc = approachArc(u, angle);
          let expansion = u;
          let nearLimit = 0.025 * distance;
          if (elapsedMs !== undefined) {
            const radius = bodyRadius(parent.span, parent.bodies[targetIndex]);
            // The magnification limit must still let the eye enter tiny, distant clusters.
            nearLimit = Math.min(nearLimit, radius * 0.45);
            revealStart ??= entryTime(distance, radius, angle, path.rate);
            expansion = smooth((elapsedMs - revealStart) / (flightDuration - revealStart));
            child.group.visible = expansion > 0;
            parent.group.visible = expansion < 0.82;
            fade(child, smooth(expansion / 0.62));
            fade(parent, 1 - smooth(expansion / 0.82));
          }
          // Keep scale positive even when returning from beyond the child's center.
          const extent = Math.max(1, inner.radius);
          const range = distance + (extent - distance) * u;
          anchor
            .copy(originRay)
            .multiplyScalar(arc.start)
            .addScaledVector(finalRay, arc.end)
            .normalize()
            .multiplyScalar(-range);
          orient(pose);
          anchor.add(camera.position);
          parent.group.scale.setScalar(range / Math.max(0.01, nearLimit, distance * arc.distance));
          child.group.scale.setScalar((range / extent) * (0.018 + 0.982 * expansion));
          child.group.position.copy(anchor).addScaledVector(finalRay, (extent - inner.radius) * u);
          parent.group.position.copy(anchor).addScaledVector(destination, -parent.group.scale.x);
        }
        const eye = new T.Vector3();
        const turn = new T.Quaternion();
        function framePlanet(layer: Layer, t: number, outer?: Pose) {
          const frame = planetFrame(width, height, t, layer.parentKey!);
          const { panel, approach, x, y, radius } = frame;
          const focal = height * camera.projectionMatrix.elements[5] / 2;
          const depth = 10;
          const unit = depth / focal;
          eye.set((x - width / 2) * unit, (height / 2 - y) * unit, -depth);
          let size = (radius * depth) / Math.hypot(focal, radius);
          if (outer && parent) {
            orient(outer);
            originRay.copy(destination).sub(camera.position).applyQuaternion(turn.copy(camera.quaternion).invert());
            const initialSize = bodyRadius(parent.span, parent.bodies[targetIndex]);
            size = initialSize + (size - initialSize) * approach;
            eye.lerp(originRay, 1 - approach);
            eye.y += Math.sin(Math.PI * approach) * unit * height * 0.075;
            fade(parent, frame.siblings);
            parent.group.visible = frame.siblings > 0;
            layer.opacity.value = panel;
          }
          orient(pose);
          const planet = layer.portrait;
          planet.material.uniforms.lensShift.value.set(
            ((x - width / 2) / focal) * approach,
            ((height / 2 - y) / focal) * approach,
          );
          planet.position.copy(eye).applyQuaternion(camera.quaternion).add(camera.position);
          planet.scale.setScalar(size);
          if (outer && parent) {
            parent.group.scale.setScalar(1);
            // Keep the system framed while the selected planet moves out of its orbit.
            parent.group.position.set(0, 0, 0);
          }
          framePanel(frame);
        }
        function framePanel(frame: ReturnType<typeof planetFrame>) {
          const { panel, x, y } = frame;
          const style = field.style;
          style.setProperty("--planet-width", frame.panelWidth + "px");
          style.setProperty("--planet-shift", (frame.shift * panel + (x - width / 2) * (1 - panel)) + "px");
          style.setProperty("--planet-rise", ((y - height / 2) * (1 - panel) + frame.lift) + "px");
          style.setProperty("--planet-tilt", frame.tilt + "deg");
          style.setProperty("--planet-yaw", frame.yaw + "deg");
          style.setProperty("--arrival", String(panel));
          const article = returning ?? field.querySelector("article");
          const inert = !!returning || panel < 0.95;
          if (article && article.inert !== inert) article.inert = inert;
        }
        function draw(now: number) {
          frame = requestAnimationFrame(draw);
          const w = el.clientWidth,
            h = el.clientHeight;
          if (!w || !h) return;
          const settings = latest.current;
          const moving = !top && (arriving || !settings.paused || drag || targetZoom !== zoom);
          // Avoid reallocating a canvas mid-flight. Back uses the same
          // density and sample set that was used on the way in.
          if (moving && !arriving && !reduced && previousSettings === settings) motionQuality(now - last);
          const level = moving ? (arriving && flight ? flight.motionLevel : motionLevel.current) : 0;
          const ratio = moving ? motionRatio(w, h, devicePixelRatio, level) : renderRatio(w, h, devicePixelRatio);
          if (level !== appliedLevel) {
            appliedLevel = level;
            scene.traverse((object: Three) => {
              if (!object.isPoints) return;
              const geometry = object.geometry;
              const count = geometry.attributes.position.count;
              if (!geometry.index && level >= 2) {
                // Interleave samples throughout every cloud instead of dropping entire systems.
                const indices = new Uint32Array(count);
                let k = 0;
                for (const offset of [0, 4, 2, 6, 1, 5, 3])
                  for (let j = offset; j < count; j += 7) indices[k++] = j;
                geometry.setIndex(new T.BufferAttribute(indices, 1));
              }
              const samples = [7, 7, 5, 3, 2][level];
              geometry.setDrawRange(0, Math.ceil((count * samples) / 7));
            });
          }
          if (width !== w || height !== h || ratio !== pixelRatio) {
            dirty = true;
            width = w;
            height = h;
            pixelRatio = ratio;
            renderer.setDrawingBufferSize(w, h, pixelRatio);
            renderer.getDrawingBufferSize(viewport.value);
            camera.aspect = w / h;
            camera.updateProjectionMatrix();
          }
          if (notified && settings.home) return;
          if (
            settings.paused &&
            now - start > openingMs &&
            previousSettings === settings &&
            !dirty &&
            !drag &&
            !arriving
          )
            return;
          previousSettings = settings;
          // Skip time spent in background tabs or stalled in shader compilation.
          if (arriving && settings.filmAudio && home)
            flightMs = filmFlight(settings.filmAudio.currentTime, home.layers, !!inward);
          else if (arriving && !document.hidden)
            flightMs += Math.min(180, Math.max(0, now - last));
          const dt = Math.min(64, Math.max(0, now - last));
          if (!arriving) zoom += (targetZoom - zoom) * -Math.expm1(-dt / 92);
          dirty = !arriving && Math.abs(targetZoom - zoom) > 0.0001;
          if (!dirty && !arriving) zoom = targetZoom;
          if (!drag && !settings.paused && !(settings.filmAudio && reduced) && !top && !arriving)
            theta +=
              smooth((now - settledAt) / 750) * orbitDirection * ((dt * tau) / 118000);
          if (!settings.paused && !(settings.filmAudio && reduced) && !arriving) elapsed.value += dt * 0.001;
          last = now;
          const enter = reduced || entering || reversing || home ? 0 : 1 - smooth((now - start) / openingMs);
          const frameAngle = theta - 0.44 * enter;
          const frameTilt = obliqueTilt(
            tilt - Math.sign(tilt) * 0.21 * enter + 0.095 * Math.sin(elapsed.value * 0.107),
          );
          const frameBank = bank - 0.09 * enter + 0.045 * Math.sin(elapsed.value * 0.081);
          const radius = eyeDistance(distanceToFit(frameAngle, frameTilt, frameBank, w / h) + enter * 4.5, zoom);
          const resting = { azimuth: frameAngle, elevation: frameTilt, bank: frameBank, radius };
          if (settings.filmAudio && !home && !reduced && !depth) {
            // Crane down through the opening title, then drift into the first pass.
            const push = smooth(settings.filmAudio.currentTime / 11);
            resting.radius *= 1.25 - .35 * push;
            resting.elevation = obliqueTilt(frameTilt - .18 * push);
            resting.bank -= .055 * Math.sin(push * Math.PI);
            resting.azimuth += .34 * push;
          }
          if (home && outgoing && from) {
            const play = inward && playbackFrame(flightMs, inward.layers);
            let u = play?.progress ?? homeProgress(flightMs, home.layers);
            if (settings.filmAudio && reduced) {
              // Keep still views in sync with each chapter without a moving camera.
              if (play) {
                play.passage = Math.min(1, play.reached / (home.layers - 1));
                play.planet = play.reached === home.layers ? 1 : 0;
              }
              u = u === 1 ? 1 : play ? play.reached / (home.layers + 1) : Math.floor(u * home.layers) / home.layers;
            }
            if (dust) {
              const passage = play?.passage ?? u;
              const uniforms = dust.material.uniforms;
              uniforms.distanceAlong.value = (play ? passage : 1 - passage) * home.layers;
              uniforms.intensity.value = smooth(passage * 7) * smooth((1 - passage) * 7);
              dust.visible = !reduced && uniforms.intensity.value > 0;
            }
            if (play && play.reached !== reached) {
              reached = play.reached;
              settings.onReach?.(depth - home.layers + reached);
            }
            // Interpolate one camera pose for the whole trip, including the planet approach.
            homeTarget ??= {
              azimuth: bearing,
              elevation: tilt,
              bank,
              radius: distanceToFit(bearing, tilt, bank, w / h),
            };
            pose.azimuth = from.azimuth + (homeTarget.azimuth - from.azimuth) * u;
            pose.elevation = from.elevation + (homeTarget.elevation - from.elevation) * u;
            pose.bank = flightBank(from.bank, homeTarget.bank, u, homeTarget.azimuth - from.azimuth);
            pose.radius = from.radius + (homeTarget.radius - from.radius) * u;
            if (play && !reduced) {
              // A low pass on the approach and a slow rise to frame the planet.
              // Both the offset and its velocity vanish at the cuts.
              const arc = Math.sin(Math.PI * u) ** 2;
              pose.radius *= 1 - .13 * arc;
              pose.elevation = obliqueTilt(pose.elevation - .12 * arc);
              pose.bank += .055 * arc * Math.sin(2 * Math.PI * u);
            }
            elapsed.value = fromTime + (settings.filmAudio ? (reduced ? 0 : flightMs * 0.001) : settings.paused ? 0 : flightMs * 0.001);
            if (returning && outgoing.parentKey !== undefined) {
              const remaining = Math.min(outgoing.progress, 1 - 0.43 * u * home.layers);
              if (remaining > 0.57) framePanel(planetFrame(w, h, remaining, outgoing.parentKey));
              else returning.remove();
            }
            // Pull through each system on the same clock. Only adjacent layers
            // contribute to the frame, including during the brief crossovers.
            sequence.forEach((layer, i) => {
              const state = play
                ? homeLayer(1 - play.passage, sequence.length - 1 - i, sequence.length - 1)
                : homeLayer(u, i, home.layers);
              layer.group.visible = state.opacity > 0;
              if (!layer.group.visible) return;
              layer.elapsed.value = elapsed.value;
              layer.group.position.set(0, 0, 0);
              layer.group.rotation.y = state.rotation;
              const scale = state.scale * (i === 0 ? homeScale : 1);
              layer.group.scale.setScalar(scale);
              if (i === 0) layer.group.position.copy(homePosition).multiplyScalar(state.scale);
              layer.pixels.value = renderer.getPixelRatio() * h * 1.2 * Math.sqrt(scale);
              fade(layer, state.opacity);
            });
            if (play && play.passage === 1) {
              if (!clusters.visible) selectPlanet();
              clusters.visible = true;
              current.progress = play.planet;
              framePlanet(current, play.planet, pose);
            }
            if (u === 1) {
              if (play) {
                restorePlanet();
                // Reuse these exact systems for the return flight.
                for (const layer of sequence) {
                  layer.group.removeFromParent();
                  layer.group.rotation.y = 0;
                  layer.group.scale.setScalar(1);
                  ancestors.set(layer.trail, layer);
                }
                passes.length = 0;
                sequence.length = 0;
              } else {
                releasePasses();
                release(outgoing.group);
              }
              outgoing = null;
              arriving = false;
              settledAt = now;
              theta = pose.azimuth;
              tilt = pose.elevation - 0.095 * Math.sin(elapsed.value * 0.107);
              bank = pose.bank - 0.045 * Math.sin(elapsed.value * 0.081);
            }
          } else if (outgoing && parent && child && from) {
            if (!flight) {
              flight = {
                parent: reversing ? resting : from,
                child: reversing ? from : resting,
                parentTime: fromTime,
                childTime: fromTime + (reversing || settings.paused ? 0 : flightDuration * 0.001),
                parentZoom: parent.zoom,
                motionLevel: level,
              };
              flights.set(flightKey, flight);
            }
            if (visited && revealStart === undefined && flight.parent.azimuth !== visited.parent.azimuth) {
              const outer = flight.parent;
              outer.radius = eyeDistance(distanceToFit(outer.azimuth, outer.elevation, outer.bank, w / h), flight.parentZoom);
            }
            const step = flightMs / flightDuration;
            const t = reversing ? Math.max(0, initialProgress - step) : Math.min(1, step);
            child.progress = t;
            const elapsedMs = t * flightDuration;
            const u = travel(elapsedMs / approachDuration, path.rate);
            const mix = (a: number, b: number) => a + (b - a) * u;
            pose.azimuth = mix(flight.parent.azimuth, flight.child.azimuth);
            pose.elevation = mix(flight.parent.elevation, flight.child.elevation);
            pose.bank = flightBank(
              flight.parent.bank,
              flight.child.bank,
              u,
              flight.child.azimuth - flight.parent.azimuth,
            );
            pose.radius = mix(flight.parent.radius, flight.child.radius);
            elapsed.value = flight.parentTime + (flight.childTime - flight.parentTime) * t;
            outgoing.elapsed.value = elapsed.value;
            if (landing) framePlanet(child, t, flight.parent);
            else composeArc(flight.parent, flight.child, destination, u, parent, child, elapsedMs);
            if (reversing ? t === 0 : t === 1) {
              restorePlanet();
              if (entering) {
                outgoing.group.removeFromParent();
                ancestors.set(outgoing.trail, outgoing);
              } else release(outgoing.group);
              outgoing = null;
              arriving = false;
              settledAt = now;
              current.group.visible = true;
              current.group.position.set(0, 0, 0);
              theta = pose.azimuth;
              tilt = pose.elevation - 0.095 * Math.sin(elapsed.value * 0.107);
              bank = pose.bank - 0.045 * Math.sin(elapsed.value * 0.081);
              targetZoom = zoom = reversing ? flight.parentZoom : 1;
            }
          } else Object.assign(pose, resting);
          current.zoom = zoom;
          if (current.portrait && !arriving) framePlanet(current, 1);
          else if (!bodies.length && !landing && !inward) {
            el.parentElement?.style.setProperty(
              "--arrival",
              String(
                arriving && revealStart !== undefined
                  ? smooth((current.progress * flightDuration - revealStart) / (flightDuration - revealStart))
                  : 1,
              ),
            );
          }
          orient(pose);
          function overhead(aspect: number, z: number) {
            map.left = -6 * aspect;
            map.right = 6 * aspect;
            map.zoom = z * Math.min(1, aspect);
            map.position.x = panX;
            map.position.z = panZ;
            map.updateProjectionMatrix();
          }
          if (top) overhead(w / h, zoom / (1 + enter));
          renderer.setViewport(0, 0, w, h);
          pixels.value = renderer.getPixelRatio() * h * (top ? map.zoom / 12 : 1.2) * Math.sqrt(clusters.scale.x);
          if (!home && outgoing && parent && child) {
            const units = renderer.getPixelRatio() * h * 1.2;
            parent.pixels.value = units * Math.min(2.4, Math.sqrt(parent.group.scale.x));
            child.pixels.value = units * Math.sqrt(child.group.scale.x);
          }
          const active = top ? map : camera;
          renderer.render(scene, active);
          if (settings.onHome && settings.trail === trail) {
            if (!arriving && !notified) {
              notified = true;
              settings.onHome();
            }
            return;
          }
          if (!arriving && !settled && settings.trail === trail) {
            settled = true;
            settings.onSettled?.(trail);
          }
          // No picking or label layout is needed in the middle of a flight.
          if (arriving || settings.filmAudio) {
            for (const button of buttons) if (!button.hidden) button.hidden = true;
            for (const leader of leaders) if (leader.hasAttribute("d")) leader.removeAttribute("d");
            return;
          }
          const boxes: number[][] = [];
          const rails =
            !solar && bodies.length > 1 && leaders.length > 0 && w >= 920 && w / h > 1.5 && h >= Math.ceil(bodies.length / 2) * 55;
          el.classList.toggle("bv-rails", rails);
          const priority = hover >= 0 ? [hover, ...order.filter((i) => i !== hover)] : order;
          priority.forEach((i: number) => {
            const c = centers[i];
            v.copy(c).multiply(clusters.scale).applyMatrix4(active.matrixWorldInverse);
            const pixelsPerUnit =
              (h * 0.5 * active.projectionMatrix.elements[5]) / (top ? 1 : Math.max(0.01, -v.z));
            const radius = span * clusters.scale.x * pixelsPerUnit * (bodies[i].terminal ? 0.43 : 0.59);
            v.applyMatrix4(active.projectionMatrix);
            const px = ((1 + v.x) * w) / 2,
              py = ((1 - v.y) * h) / 2;
            projected[i] = Math.abs(v.z) > 1 ? [Infinity, Infinity, 0] : [px, py, Math.max(20, radius)];
            const label = buttons[i];
            if (rails) {
              label.hidden = arriving || Math.abs(v.z) > 1 || px < 0 || px > w || py > h || py < 0;
              return;
            }
            if (!solar && leaders[i]) leaders[i].setAttribute("d", "");
            const featured = i === hover;
            const compact = w < 600;
            const cap = compact ? 5 : Math.max(9, Math.min(16, Math.floor((w * h) / 49000)));
            const inset = compact ? 8 : 14;
            const maxWidth = compact ? 144 : 210;
            const size = Math.min(maxWidth, Math.ceil(bodies[i].name.length * 8.3 + 38));
            const labelHeight = bodies[i].name.length * 8.3 + 38 > maxWidth ? 48 : 32;
            if (bodies.length === 1 && !top) {
              const limb = bodyRadius(span, bodies[i]) * pixelsPerUnit;
              const [x, y] = centeredLabel(px, py, limb, labelHeight, h);
              label.hidden = Math.abs(v.z) > 1;
              label.style.transform = `translate(${x}px,${y}px) translateX(-50%)`;
              leaders[i]?.setAttribute("d", y > py + limb ? connector(px, py, x, y, limb) : "");
              return;
            }
            if (solar) {
              const labelRadius = Math.min(radius, bodies[i].terminal ? 140 : 64);
              const visible = !arriving && Math.abs(v.z) <= 1 && px >= 0 && px <= w && py >= 0 && py <= h;
              const place =
                visible && (featured || boxes.length < cap)
                  ? solarLabel(px, py, labelRadius, size, labelHeight, w, h, boxes, featured)
                  : undefined;
              label.hidden = !place;
              if (place) {
                const [x, y] = place;
                boxes.push([x, y, size, labelHeight]);
                label.style.transform = `translate(${x}px,${y}px) translateX(-50%)`;
              }
              if (leaders[i])
                leaders[i].setAttribute(
                  "d",
                  place
                    ? connector(px, py, place[0], place[1] + labelHeight / 2, bodies[i].terminal ? radius + 2 : 0)
                    : "",
                );
              return;
            }
            const x = Math.max(size / 2 + inset, Math.min(w - size / 2 - inset, px));
            const offset = bodies[i].terminal ? radius + 9 : Math.min(radius * 0.65 + 8, 42);
            const below = py + offset,
              above = py - offset - labelHeight;
            const rows = py > h * 0.72 ? [above, below] : [below, above];
            rows.push(below + labelHeight + 8, above - labelHeight - 8);
            const row = rows.find(
              (y) =>
                y >= 4 &&
                y + labelHeight < h - 4 &&
                !boxes.some(
                  ([a, b, s, height]) =>
                    Math.abs(a - x) < (size + s) / 2 + 14 && y < b + height + 10 && b < y + labelHeight + 10,
                ),
            );
            label.hidden =
              arriving ||
              Math.abs(v.z) > 1 ||
              px < 0 ||
              px > w ||
              py > h ||
              py < 0 ||
              (!featured && (row === undefined || boxes.length >= cap));
            if (!label.hidden) {
              const y = row ?? Math.max(4, Math.min(h - labelHeight - 4, above));
              boxes.push([x, y, size, labelHeight]);
              label.style.transform =
                "translate(" + Math.round(x) + "px," + Math.round(y) + "px) translateX(-50%)";
            }
          });
          if (rails) {
            // Order the two columns by their anchors so the leaders stay apart.
            const sorted = order.slice().sort((a, b) => projected[a][0] - projected[b][0]);
            const cut = Math.ceil(sorted.length / 2);
            const columns = [sorted.slice(0, cut), sorted.slice(cut)];
            columns.forEach((column, side) => {
              const gap = Math.min(86, h / column.length);
              column.sort((a, b) => projected[a][1] - projected[b][1]);
              column.forEach((i, k) => {
                if (buttons[i].hidden) {
                  leaders[i].setAttribute("d", "");
                  return;
                }
                const [x, y] = projected[i];
                const row = h / 2 + (k - (column.length - 1) / 2) * gap;
                const end = side ? w - 228 : 228;
                const bend = side ? end - 18 : end + 18;
                buttons[i].style.transform =
                  "translate(" +
                  (side ? w - 18 : 18) +
                  "px," +
                  Math.round(row) +
                  "px) translate(" +
                  (side ? "-100%" : "0%") +
                  ",-50%)";
                leaders[i].setAttribute(
                  "d",
                  connector(x, y, bend, row, bodies[i].terminal ? projected[i][2] + 2 : 0) + " H" + end,
                );
              });
            });
          }
        }
        frame = requestAnimationFrame(draw);
        dispose = () => {
          cancelAnimationFrame(frame);
          restorePlanet();
          for (const name of ["--arrival", "--planet-width", "--planet-shift", "--planet-rise", "--planet-tilt", "--planet-yaw"])
            field.style.removeProperty(name);
          releasePasses();
          if (outgoing) release(outgoing.group);
          if (dust) release(dust);
          stars.removeFromParent();
          clusters.removeFromParent();
          canvas.onpointerdown =
            canvas.onpointermove =
            canvas.onpointerup =
            canvas.onpointerleave =
            canvas.onpointercancel =
            canvas.onwheel =
              null;
        };
      })
      .catch(() => {
        if (!gone) {
          el.parentElement?.style.setProperty("--arrival", "1");
          setError(true);
          latest.current.onHome?.();
          latest.current.onSettled?.(trail);
        }
      });
    return () => {
      gone = true;
      dispose();
    };
  }, [bodies, edges, model, reset, top, trail, depth, parentKey, parentColor, flights]);
  return (
    <div className="bv-space" ref={host}>
      {error && <p role="alert">WebGL unavailable. Choose Focus to explore the books.</p>}
      <Fragment key={JSON.stringify([model, top, trail])}>
        {(bodies.length <= 12 || model === "Solar Galaxy") && (
          <svg className="bv-leaders" aria-hidden="true">
            {bodies.map((b) => (
              <path key={b.key} stroke={b.color} />
            ))}
          </svg>
        )}
        {bodies.map((b, i) => (
          <button
            hidden
            data-body
            data-entry={i}
            key={b.key}
            style={{ "--tone": b.color } as React.CSSProperties}
            onClick={() => fly.current(i)}
          >
            <span>{b.name}</span>
          </button>
        ))}
      </Fragment>
    </div>
  );
}
