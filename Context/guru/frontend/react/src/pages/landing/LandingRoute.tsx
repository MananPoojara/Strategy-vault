import { lazy, Suspense } from "react";
/** Only this stub is in the main bundle; the landing page (and its figure, a separate chunk) load when #/ opens. */
const LandingPage = lazy(() => import("./LandingPage"));
const LandingAlt = lazy(() => import("./LandingAlt"));
export function LandingRoute() {
  // 22 Dec 2026: whole-page alternatives for the user to compare: /?home=wall|ledger|portraits#/ (no param = the confirmed page).
  const home = new URLSearchParams(location.search).get("home");
  if (home === "wall" || home === "ledger" || home === "portraits") return <Suspense fallback={<div className="lp-wait" role="status" aria-label="Loading" />}><LandingAlt which={home} /></Suspense>;
  return (
    <Suspense fallback={<div className="lp-wait" role="status" aria-label="Loading" />}>
      <LandingPage />
    </Suspense>
  );
}
