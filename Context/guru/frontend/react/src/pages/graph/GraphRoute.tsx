import { lazy, Suspense } from "react";
/** The only graph code in the main bundle: the page itself is a separate chunk loaded when #/graph opens. */
const GraphPage = lazy(() => import("./GraphPage"));
export function GraphRoute() {
  return (
    <Suspense fallback={<div className="empty" role="status">Loading the graph…</div>}>
      <GraphPage />
    </Suspense>
  );
}
