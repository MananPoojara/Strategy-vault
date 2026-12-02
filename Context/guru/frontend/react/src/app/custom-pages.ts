import type { ComponentType } from "react";
import { ResearchPortal } from "../pages/ResearchPortal";
import { GraphRoute } from "../pages/graph/GraphRoute";
export interface PageRegistration {
  path: string;
  label: string;
  component: ComponentType;
  showInNavigation?: boolean;
}
/** The second developer registers new JSX pages here. Use a separate branch. */
export const customPages: PageRegistration[] = [
  { path: "/research", label: "Research", component: ResearchPortal, showInNavigation: true },
  // Lazy: only a stub is in the main bundle; the page and three.js load when #/graph opens.
  { path: "/graph", label: "Graph", component: GraphRoute, showInNavigation: true },
];
