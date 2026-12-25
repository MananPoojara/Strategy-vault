import Lenis from "lenis";
import "lenis/dist/lenis.css";

/** Backtest pages scroll natively: with their charts and tables the eased scroll trails behind the wheel (user, 25 Dec 2026). */
export const isBacktestPage = (hash: string): boolean => /^#\/s\//.test(hash);

/** Smooth page scrolling (Lenis) on the other pages. Off for reduced motion; inner scroll areas (tables, popups) keep native
 * scrolling; paused while a popup locks the page (body overflow hidden). */
export function startSmoothScroll(): void {
  if (typeof window === "undefined" || window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return;
  let lenis: Lenis | null = null;
  const sync = () => {
    if (isBacktestPage(location.hash)) { lenis?.destroy(); lenis = null; return; } // a stopped Lenis still blocks the wheel
    lenis ??= new Lenis({ autoRaf: true, allowNestedScroll: true, anchors: true });
    if (document.body.style.overflow === "hidden") lenis.stop(); else lenis.start();
  };
  new MutationObserver(sync).observe(document.body, { attributes: true, attributeFilter: ["style"] });
  sync();
  // A page change scrolls natively (to the top or a restored spot); drop any easing still aimed at the old page
  // so the new page is not dragged back down, and resume from where it really is.
  const onRoute = () => { lenis?.stop(); sync(); }; // stop/start each reset Lenis to the actual scroll
  window.addEventListener("hashchange", onRoute);
  window.addEventListener("popstate", onRoute);
}
