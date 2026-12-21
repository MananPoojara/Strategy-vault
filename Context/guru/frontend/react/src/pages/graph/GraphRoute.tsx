import { lazy, Suspense, useSyncExternalStore } from "react";
/** The only graph code in the main bundle: the page itself is a separate chunk loaded when #/graph opens. */
const GraphPage = lazy(() => import("./GraphPage"));
const BookAtlas = lazy(() => import("./BookAtlas"));
function subscribe(sync: () => void) {
  window.addEventListener("hashchange", sync);
  return () => window.removeEventListener("hashchange", sync);
}
function isClassic() {
  const params = new URLSearchParams(location.hash.split("?")[1]);
  return ["classic", "tab", "focus", "u", "g", "ind", "c", "from", "to", "lens", "market"].some((key) =>
    params.has(key),
  );
}
export function GraphRoute() {
  const classic = useSyncExternalStore(subscribe, isClassic);
  return (
    <Suspense
      fallback={
        <div className="empty" role="status">
          Loading the graph…
        </div>
      }
    >
      {classic ? <GraphPage /> : <BookAtlas />}
    </Suspense>
  );
}
