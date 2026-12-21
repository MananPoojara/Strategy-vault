import type { ComponentType } from "react";
import { ResearchPortal } from "../pages/ResearchPortal";
import { GraphRoute } from "../pages/graph/GraphRoute";
import { LandingRoute } from "../pages/landing/LandingRoute";
export interface PageRegistration {
  path: string;
  label: string;
  component: ComponentType;
  showInNavigation?: boolean;
  /** The page reads the catalogue and library progress, so the vault starts loading behind it. */
  needsVault?: boolean;
}
/** The second developer registers new JSX pages here. Use a separate branch. */
export const customPages: PageRegistration[] = [
  // UI 16 Dec 2026 (user-confirmed design home-concepts/reader/home.html): the landing page at #/; the library is #/gurus.
  { path: "/", label: "Home", component: LandingRoute, needsVault: true },
  { path: "/research", label: "Research", component: ResearchPortal, showInNavigation: true },
  // Lazy: only a stub is in the main bundle; the page and three.js load when #/graph opens.
  { path: "/graph", label: "Graph", component: GraphRoute, showInNavigation: true },
];
