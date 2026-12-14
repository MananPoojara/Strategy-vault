import { afterEach, expect, it, vi } from "vitest";
import { act, useState } from "react";
import { RuleBuilder, type RunSettings } from "../src/features/lab/RuleBuilder";
import { changedLeaves, overlay } from "../src/features/lab/settings/AnalysisSettings";
import { RUN_PREFS_DEFAULTS, resetRunPrefs, useRunPrefs } from "../src/features/lab/settings/run-prefs";
import { withMode } from "../src/features/lab/execution-model";
import { defaultSpec } from "../src/features/lab/spec-model";
import type { Catalogue, Spec } from "../src/features/lab/types";
import { catalogue7Fixture, flush, mount, unmount } from "./fixtures/lab";
import { portfolioCatalogueFixture } from "./fixtures/portfolio";

afterEach(async () => { await unmount(); act(resetRunPrefs); vi.restoreAllMocks(); });
let prefs = RUN_PREFS_DEFAULTS;
const Spy = () => { prefs = useRunPrefs(); return null; };
/** Build strategy's settings part on a strategy and test period that take each change, as the page does. */
async function page(start: Spec, catalogue: Catalogue = catalogue7Fixture) {
  const onChange = vi.fn(), onSettings = vi.fn();
  function Host() {
    const [spec, setSpec] = useState(start), [settings, setSettings] = useState<RunSettings>({ from: "", to: "", fees: "", slippage: "" });
    return <><Spy /><RuleBuilder spec={spec} catalogue={catalogue} onChange={(n) => { onChange(n); setSpec(n); }} settings={settings}
      onSettings={(p) => { onSettings(p); setSettings((s) => ({ ...s, ...p })); }} problems={[]} running={false} onRun={() => {}} onOptimize={() => {}} part="settings" /></>;
  }
  const host = await mount(<Host />);
  const q = <T extends Element = HTMLInputElement>(label: string) => [...host.querySelectorAll<T>("[aria-label]")].filter((e) => e.getAttribute("aria-label") === label);
  const one = <T extends Element = HTMLInputElement>(label: string) => q<T>(label)[0];
  const button = (sel: string) => host.querySelector<HTMLButtonElement>(sel)!;
  const click = (el: Element) => act(async () => (el as HTMLElement).click());
  const type = (el: Element, value: string) => act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, value);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
  return { host, q, one, button, click, type, onChange, onSettings, last: () => onChange.mock.calls.at(-1)![0] as Spec,
    ok: () => click(button("[data-lab-ab-ok]")), cancel: () => click(button("[data-lab-ab-cancel]")) };
}

it("edits wait in a draft: OK applies them, Cancel drops every change since the panel opened, Run and Optimize wait meanwhile", async () => {
  const p = await page(defaultSpec());
  const activate = () => p.one("Activate stops immediately"), run = () => p.button('[data-lab-action="run"]');
  expect([p.button("[data-lab-ab-ok]").disabled, run().disabled]).toEqual([true, false]);
  await p.click(activate());
  await p.type(p.one("Number of runs"), "200");
  expect(p.onChange).not.toHaveBeenCalled();
  expect(prefs.mc.runs).toBe("1000");
  expect(p.host.querySelector("[data-lab-analysis-settings]")!.hasAttribute("data-dirty")).toBe(true);
  expect([run().disabled, run().title]).toEqual([true, "Press OK or Cancel under AmiBroker settings first."]);
  expect(p.button("[data-lab-open-optimize]").disabled).toBe(true);
  await p.cancel();
  expect([activate().checked, p.one("Number of runs").value, p.button("[data-lab-ab-ok]").disabled, run().disabled]).toEqual([true, "1000", true, false]);
  await p.click(activate());
  await p.type(p.one("Number of runs"), "200");
  await p.ok();
  expect(p.last().execution).toEqual({ activate_stops_immediately: false });
  expect(p.onChange).toHaveBeenCalledTimes(1);
  expect(prefs.mc.runs).toBe("200");
  expect([activate().checked, p.button("[data-lab-ab-ok]").disabled, run().disabled]).toEqual([false, true, false]);
});

it("the Build strategy step's Run waits too while the settings step reports unapplied changes", async () => {
  const host = await mount(<RuleBuilder spec={defaultSpec()} catalogue={catalogue7Fixture} onChange={vi.fn()} settings={{ from: "", to: "", fees: "", slippage: "" }} onSettings={() => {}}
    problems={[]} running={false} onRun={() => {}} part="rules" settingsPending />);
  const run = host.querySelector<HTMLButtonElement>('[data-lab-action="run"]')!;
  expect([run.disabled, run.title]).toEqual([true, "Press OK or Cancel under AmiBroker settings first."]);
});

it("shared values: Initial equity, Maximum position and previous-bar equity have one box (Backtest parameters), Initial equity shown linked on General; the percent commission is BROKERAGE", async () => {
  const p = await page({ ...withMode(defaultSpec(), "money"), execution: { capital: 1e6 } });
  const linked = () => [...p.host.querySelectorAll("[data-ab-linked]")].map((e) => e.textContent);
  expect(p.q("Initial equity")).toHaveLength(1); // one box: the General tab shows the value and a link to it
  expect(linked()).toContain("10,00,000Edit in Backtest parameters");
  await p.type(p.one("Initial equity"), "500000"); // Backtest parameters, applied at once
  expect(linked()).toContain("5,00,000Edit in Backtest parameters");
  await p.type(p.one("Min. shares"), "2"); // a draft edit
  await p.type(p.one("Initial equity"), "600000");
  expect([linked()[0], p.one("Min. shares").value]).toEqual(["6,00,000Edit in Backtest parameters", "2"]); // the live value beside the kept draft
  await p.click(p.one("percent"));
  await p.type(p.one("Commission amount"), "0.1");
  expect(p.one("Brokerage (%)").value).toBe("");
  await p.ok();
  expect(p.last().execution).toEqual({ capital: 600000, limits: { min_shares: 2 }, costs: { commission: { pct: 0.1 } } });
  expect(p.one("Brokerage (%)").value).toBe("0.1");
  await p.type(p.one("Brokerage (%)"), "0.2");
  expect(p.one("Commission amount").value).toBe("0.2");

  await unmount();
  const port = await page({ ...withMode(defaultSpec(), "money"), exit: { any: [] }, execution: { capital: 1e6 }, portfolio: { universe: { basket: "nifty50" }, mode: "signals", max_open: 3 } } as Spec,
    portfolioCatalogueFixture as Catalogue);
  // no AmiBroker Portfolio tab: Maximum position and previous-bar equity have one box each, in Backtest parameters, applied at once
  expect([port.q("Max. Open Positions"), port.q("Use previous bar equity for position sizing")].map((l) => l.length)).toEqual([0, 1]);
  await port.type(port.one("Maximum position"), "5");
  await port.click(port.one("Use previous bar equity for position sizing"));
  expect(port.last().portfolio!.max_open).toBe(5);
  expect(port.last().execution!.limits).toEqual({ prev_bar_equity: true });
});

it("Report's Result list shows and Walk-Forward's dates apply on OK: the Results view and the test period", async () => {
  const p = await page(defaultSpec());
  await p.click(p.one("Summary"));
  await p.type(p.one("In-sample Start"), "01-01-2016");
  expect([prefs.report, p.onSettings.mock.calls.length]).toEqual(["trades", 0]);
  await p.ok();
  expect(prefs.report).toBe("summary");
  expect(p.onSettings).toHaveBeenLastCalledWith({ from: "2016-01-01" });
  expect(p.one("In-sample Start").value).toBe("01-01-2016");
});

it("Save downloads the settings; Load reads them into the draft for OK; a foreign file is refused", async () => {
  let saved: Blob | undefined;
  vi.spyOn(URL, "createObjectURL").mockImplementation((b) => { saved = b as Blob; return "blob:x"; });
  vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
  const p = await page(defaultSpec());
  await p.click(p.one("Activate stops immediately"));
  await p.type(p.one("Number of runs"), "200");
  await p.click([...p.host.querySelectorAll("[data-lab-ab-footer] button")].find((b) => b.textContent === "Save")!);
  const file = JSON.parse(await saved!.text());
  expect([file.kind, file.execution, file.mc.runs, file.stops.long.nbar]).toEqual(["strategy-vault-analysis-settings", { activate_stops_immediately: false }, "200", 5]);
  await p.cancel();
  const load = async (name: string, text: string) => {
    const input = p.one("Load settings file");
    Object.defineProperty(input, "files", { configurable: true, value: [new File([text], name, { type: "application/json" })] });
    await act(async () => input.dispatchEvent(new Event("change", { bubbles: true })));
    await flush();
  };
  await load("analysis-settings.json", JSON.stringify(file));
  expect(p.host.querySelector("[data-lab-ab-footer] [role=status]")!.textContent).toBe("Loaded analysis-settings.json: press OK to apply.");
  expect([p.one("Activate stops immediately").checked, p.one("Number of runs").value]).toEqual([false, "200"]);
  expect(p.onChange).not.toHaveBeenCalled();
  await p.ok();
  expect(p.last().execution).toEqual({ activate_stops_immediately: false });
  expect(prefs.mc.runs).toBe("200");
  await load("other.json", JSON.stringify({ execution: { capital: 1 } }));
  expect(p.host.querySelector("[data-lab-ab-footer] [role=status]")!.textContent).toBe("other.json is not a Strategy Vault settings file.");
  expect(p.onChange).toHaveBeenCalledTimes(1);
});

it("Help opens a short note for the tab shown; Define... explains the commission table", async () => {
  const p = await page(defaultSpec());
  await p.click([...p.host.querySelectorAll("[role=tab]")].find((t) => t.textContent === "Stops")!);
  await p.click([...p.host.querySelectorAll("[data-lab-ab-footer] button")].find((b) => b.textContent === "Help")!);
  const dialog = () => document.body.querySelector("[role=dialog]")!;
  expect(dialog().textContent).toContain("Stops settings");
  expect(dialog().querySelector("a")!.getAttribute("href")).toBe("https://www.amibroker.com/guide/w_settings.html");
  await p.click(dialog().querySelector('[aria-label="Close help"]')!);
  expect(document.body.querySelector("[role=dialog]")).toBeNull();
});

it("the draft keeps only the fields edited, laid over the live strategy", () => {
  const a = { v: 1, entry: { all: [] }, exit: { any: [] }, execution: { capital: 1, limits: { round_lot: 5 } } } as unknown as Spec;
  const b = { ...a, execution: { capital: 1, limits: {}, report: { rf_upi: 3 } } } as unknown as Spec;
  const edits = changedLeaves(a, b);
  expect(edits).toEqual([["execution.limits.round_lot", undefined], ["execution.report.rf_upi", 3]]);
  // the live strategy changed elsewhere (capital): kept, and an emptied limits object goes
  expect(overlay({ ...a, execution: { ...a.execution, capital: 9 } }, edits).execution).toEqual({ capital: 9, report: { rf_upi: 3 } });
});
