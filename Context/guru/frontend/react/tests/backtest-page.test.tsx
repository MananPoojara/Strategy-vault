import {readFileSync} from "node:fs";
import {afterEach, expect, it, vi} from "vitest";
import {act} from "react";
import {createRoot, type Root} from "react-dom/client";
import {StrategyPage} from "../src/pages/ResearchPages";
import {sourceAccount, sourceAccountView} from "../src/services/source-account";
import {simpleAccountFixture, simpleAdmissionFixture} from "./helpers/bandy-simple-account-fixture";
import type {ViewSnapshot} from "../src/state/store";

const runtime = readFileSync("src/compat/runtime.js", "utf8");
let root: Root | undefined, host: HTMLDivElement;
afterEach(async () => {if (root) await act(async () => root!.unmount()); host?.remove(); root = undefined;});
async function mount(html: string, extra: Partial<ViewSnapshot> = {}) {
  Object.assign(globalThis, {IS_REACT_ACT_ENVIRONMENT: true});
  window.VaultRuntime = {patch: vi.fn()} as unknown as Window["VaultRuntime"];
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
  await act(async () => root!.render(<StrategyPage snapshot={{revision: 1, html, loading: false, error: null, route: null, status: "Strategy", state: {}, home: null, reading: null, ...extra} as ViewSnapshot} />));
}

it("sections follow the user's order (sheet 'Full Backtest Page Changes', points 5-28)", () => {
  const single = runtime.slice(runtime.indexOf("async function viewStrategy()"), runtime.indexOf("let RULE_VISUAL=null;"));
  const page = single.slice(single.lastIndexOf("data-settings-box"));
  const order = ["data-settings-box", "rules-box", "bookLine(cl)", "tilesHTML(tiles)", "variantRow(v,tk)", "data-price-box", "costRow(", "VaultUI.tradeHTML(", "VaultUI.detailHTML(", "stats-head", "equityBox(", "monthBox(d)", "underwaterRow(", "VaultUI.riskHTML(", "VaultUI.worstHTML(", "VaultUI.benchmarkHTML(", "optimSection("];
  const at = order.map(x => page.indexOf(x));
  expect(at.every(x => x >= 0)).toBe(true); expect(at).toEqual([...at].sort((a, b) => a - b));
});
it("every section is on the page at once, without tabs, and widgets stay where they are", async () => {
  await mount('<section class="box"><div id="c-px"></div></section><section class="box" data-tradesheet></section><section class="box"><div id="c-eq"></div></section>');
  expect(host.querySelector('[role="tab"]')).toBeNull();
  expect([...host.querySelectorAll("section")].every(x => !x.hidden)).toBe(true);
  expect(host.querySelectorAll("#c-px, #c-eq")).toHaveLength(2);
});
it("a withheld run shows its reason only", async () => {
  await mount('<section class="box" data-withheld>Data missing: membership dates unresolved</section>');
  expect(host.textContent).toContain("membership dates unresolved");
});
it("the reviewed-account notice keeps its own wording", async () => {
  const account = sourceAccount(simpleAccountFixture(), "hbiab_simple_ma25", "hbiab", "basket:us_sp500:AAPL", simpleAdmissionFixture())!;
  await mount('<div data-react-slot="source-account-notice"></div>', {strategyAccount: sourceAccountView(account)});
  const notice = host.querySelector("[data-source-account-notice]")!;
  expect(notice.textContent).toContain("100%"); expect(notice.textContent).toContain("not five bars from entry"); expect(notice.textContent).not.toMatch(/2%|6%|SafeZone|₹/);
});
