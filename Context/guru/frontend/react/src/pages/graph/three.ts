/* three.js is the vendored r149 UMD build (/vendor/three-0.149.min.js). It is injected on first use of the universe only
   and never enters the application bundle. */

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type Three = any;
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
