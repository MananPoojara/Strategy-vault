import { lazy, Suspense } from "react";
/** Only this stub is in the main bundle; the landing page (and its figure, a separate chunk) load when #/ opens. */
const LandingPage = lazy(() => import("./LandingPage"));
const LandingAlt = lazy(() => import("./LandingAlt"));
export function LandingRoute() {
  // 22 Dec 2026 (user): the cover-wall page is the default. The previous page stays at /?home=old#/ (and its looks at ?look=a|b|c).
  const q = new URLSearchParams(location.search), old = q.get("home") === "old" || q.has("look");
  return (
    <Suspense fallback={<div className="lp-wait" role="status" aria-label="Loading" />}>
      {old ? <LandingPage /> : <LandingAlt which="wall" />}
    </Suspense>
  );
}
