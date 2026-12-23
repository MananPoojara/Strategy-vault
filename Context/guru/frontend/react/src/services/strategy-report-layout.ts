import type {Element} from "html-react-parser";

/** Tabs of the separate Pristine report; the full backtest page shows its sections one below the other. */
export const REPORT_TABS = [
  {id: "equity", label: "Equity Curve", anchor: "c-eq"},
  {id: "drawdown", label: "Drawdown", anchor: "c-dd"},
  {id: "monthly", label: "Monthly Returns", anchor: "heatbox"},
  {id: "yearly", label: "Yearly Returns", anchor: "c-yr"},
  {id: "signals", label: "Price & Signals", anchor: "c-px"},
  {id: "positions", label: "Tradelist", anchor: null},
] as const;
export type ReportTabId = typeof REPORT_TABS[number]["id"];

// Parser bundles can use separate domhandler constructors; identify their shared
// node format rather than depending on cross-bundle instanceof identity.
export function isMarkupElement(node: {type: string} | null): node is Element {
  return !!node && ["tag", "script", "style"].includes(node.type);
}
