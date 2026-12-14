import { COPY } from "../labels";
import { NBarStop, nBarStop, ReentryDelay, withNBarStop } from "../AmiSettings";
import { defaultLevel, directionOf, entryOrderType, levelAt, levelForm, LEVELS, sideOf, toTradePrices, usesTradePrices, withLevel, type LevelForm, type LevelSlot, type SidePre } from "../execution-model";
import { NumField } from "../OperandEditor";
import { setExecution } from "../spec-model";
import { Segmented } from "../ui";
import { loadDefaultExit, withDefaultExit } from "../defaults";
import type { Catalogue, EntryLevel, Execution, ExitAtStop, Spec, StopKey } from "../types";
import { STOP_NOTES } from "../OrdersPanel";
import { accepts, Check, Group, portfolioWhy, Radio, Row } from "./common";

/** Either side enters by a limit or stop order, which fills at its own level. */
export const ordered = (spec: Spec) => entryOrderType(spec.entry) !== "market" || (!!spec.short_side && entryOrderType(spec.short_side.entry) !== "market");

const STOP_KEYS: StopKey[] = ["stop_loss", "target", "trailing", "bars"];
/** Whether the strategy has one of AmiBroker's four stops on either side, the default exit's included (what a run uses). */
export function stopsSet(spec: Spec): boolean {
  const run = withDefaultExit(spec, loadDefaultExit());
  return (["", "short_side."] as SidePre[]).some((pre) => {
    const exit = sideOf(run, pre)?.exit as Record<string, unknown> | undefined;
    return !!exit && (["stop_loss", "target", "trailing"].some((k) => exit[k] !== undefined) || nBarStop(run, pre) !== undefined);
  });
}
/** A portfolio engine that does not take the setting applies its own: stops active immediately, exits intraday (1). */
const fixed = (spec: Spec, cat: Catalogue, key: string) => !!spec.portfolio && !accepts(cat, key);
/** The Exit at stop? mode a run uses: the saved one; unsaved, the engine's intraday (1) once a stop is set (saved strategies keep their results),
 *  AmiBroker's "Exit at trade price only (0)" while none is (owner, 09-12-2026 Q6). */
export const exitAtStopOf = (spec: Spec, cat: Catalogue, k: StopKey): ExitAtStop =>
  spec.execution?.exit_at_stop?.[k] ?? (fixed(spec, cat, "exit_at_stop") || stopsSet(spec) ? 1 : 0);
/** Activate stops immediately, by the same rule: unsaved, on once a stop is set, AmiBroker's unticked while none is. */
export const activateOf = (spec: Spec, cat: Catalogue): boolean =>
  spec.execution?.activate_stops_immediately ?? (fixed(spec, cat, "activate_stops_immediately") || stopsSet(spec));
/** The first stop set on a strategy with no saved stop settings: AmiBroker's defaults (unticked, 0) are written, so what was shown is what runs. */
export function withAmiStopDefaults(prev: Spec, next: Spec, cat: Catalogue): Spec {
  if (stopsSet(prev) || !stopsSet(next)) return next;
  const ex = next.execution ?? {}, patch: Partial<Execution> = {};
  if (ex.activate_stops_immediately === undefined && !fixed(next, cat, "activate_stops_immediately")) patch.activate_stops_immediately = false;
  if (!fixed(next, cat, "exit_at_stop") && STOP_KEYS.some((k) => ex.exit_at_stop?.[k] === undefined))
    patch.exit_at_stop = { ...Object.fromEntries(STOP_KEYS.map((k) => [k, 0])), ...ex.exit_at_stop };
  return Object.keys(patch).length ? setExecution(next, patch) : next;
}

/** AmiBroker "Scenario" presets: Custom = each side's price and delay (execution.prices / delays); the others set the fills and Exit at stop? of all four stops. */
const SCENARIOS: { id: string; label: string; fill?: "next_open" | "close"; stops?: ExitAtStop }[] = [
  { id: "prices", label: "Custom (consult the manual)" },
  { id: "next_open", label: "Trade next bar on open, stops exit intraday", fill: "next_open", stops: 1 },
  { id: "next_open_stops_close", label: "Trade next bar on open, stops exit at trade price", fill: "next_open", stops: 0 },
  { id: "next_open_stops_open", label: "Trade next bar on open, stops exit on next bar open", fill: "next_open", stops: 2 },
  { id: "close", label: "Trade current bar on close, stops exit intraday", fill: "close", stops: 1 },
  { id: "close_stops_close", label: "Trade current bar on close, stops exit on close", fill: "close", stops: 0 },
  { id: "close_stops_open", label: "Trade current bar on close, stops exit next bar at trade price", fill: "close", stops: 2 },
];
/** The Scenario box at the top of AmiBroker's Trades and Stops tabs (one setting, shown on both). */
export function ScenarioPreset({ spec, catalogue, onChange }: { spec: Spec; catalogue: Catalogue; onChange(spec: Spec): void }) {
  const ex = spec.execution ?? {}, locked = ordered(spec);
  const fill = ex.fill ?? "next_open", plain = (ex.exit_fill ?? fill) === fill && ex.delay_bars === undefined;
  const modes = new Set(STOP_KEYS.map((k) => exitAtStopOf(spec, catalogue, k))), stops = modes.size > 1 ? undefined : ({ 0: "_stops_close", 1: "", 2: "_stops_open" } as const)[[...modes][0]];
  const id = plain && stops !== undefined ? fill + stops : "custom";
  const current = usesTradePrices(ex) ? "prices" : SCENARIOS.some((x) => x.id === id) ? id : "custom";
  const noPrices = !!portfolioWhy(spec, catalogue, "prices") || !!portfolioWhy(spec, catalogue, "delays"), noModes = fixed(spec, catalogue, "exit_at_stop");
  return <Row label="Scenario:" className="ab-scenario" title={locked ? "The entry is a limit or stop order, which fills at its own level." : undefined}>
    <select aria-label="Scenario" value={current} disabled={locked} onChange={(e) => {
      const pick = SCENARIOS.find((x) => x.id === e.target.value);
      if (pick?.id === "prices") onChange(toTradePrices(spec));
      // Same-bar order (intrabar) is separate from the scenario and is kept
      else if (pick?.fill) onChange(setExecution(spec, { fill: pick.fill === "next_open" ? undefined : pick.fill, exit_fill: undefined, delay_bars: undefined, prices: undefined, delays: undefined,
        exit_at_stop: noModes ? undefined : Object.fromEntries(STOP_KEYS.map((k) => [k, pick.stops])) }));
    }}>
      {SCENARIOS.map((x) => <option key={x.id} value={x.id} disabled={x.id === "prices" ? noPrices : x.stops !== 1 && noModes}>{x.label}</option>)}
      {current === "custom" && <option value="custom">Mixed fills (see Strategy Vault extras)</option>}
    </select></Row>;
}

const STOPS = [
  { key: "stop_loss", legend: "Maximum loss stop", label: "Stop-loss", amount: "loss" },
  { key: "target", legend: "Profit target", label: "Target", amount: "profit" },
  { key: "trailing", legend: "Trailing stop", label: "Trailing stop", amount: "risk" },
] as const;
type Kind = "off" | LevelForm;
const KINDS: [Kind, string][] = [["off", "disabled"], ["pct", "percent"], ["points", "point"], ["profit_pct", "percent of profit"]];
const EXIT_MODES: [ExitAtStop, string][] = [[0, "Exit at trade price only (0)"], [1, "Exit intraday at stop (1)"], [2, "Exit next bar at trade price (2)"]];

/** AmiBroker Analysis settings › Stops, placed as AmiBroker: Scenario, Activate stops immediately, then the four stop boxes, each a vertical radio list,
 *  its amount, one Exit at stop? choice and its re-entry delay. One set for long and short, as AmiBroker (owner Q14): on Long and short it sets both
 *  sides; the short side's own amounts and the lab's ATR stops are under Strategy Vault extras. */
export function StopsTab({ spec, catalogue, onChange }: { spec: Spec; catalogue: Catalogue; onChange(spec: Spec): void }) {
  const ex = spec.execution ?? {}, dir = directionOf(spec), both = dir === "both";
  const sides: [SidePre, boolean][] = both ? [["", false], ["short_side.", true]] : [["", dir === "short"]];
  const not = (key: string) => portfolioWhy(spec, catalogue, key);
  const change = (next: Spec) => onChange(withAmiStopDefaults(spec, next, catalogue));
  const put = (slot: LevelSlot, d: ((short: boolean) => EntryLevel) | EntryLevel | undefined) =>
    change(sides.reduce((s, [pre, short]) => withLevel(s, pre, slot, typeof d === "function" ? d(short) : d), spec));
  const setBars = (n: number | undefined) => change(sides.reduce((s, [pre]) => withNBarStop(s, pre, n), spec));
  const reentry = (k: "stop_loss" | "target" | "trailing" | "bars", label: string) => <Row label="Re-entry delay:" title={not("reentry")}>
    <ReentryDelay spec={spec} stop={k} label={`${label} re-entry delay`} hideLabel disabled={!!not("reentry")} onChange={onChange} /></Row>;
  const nbar = nBarStop(spec, "");
  return <div className="ab-tab" data-lab-stops-tab>
    <ScenarioPreset spec={spec} catalogue={catalogue} onChange={onChange} />
    <Check label="Activate stops immediately (trigger stops AFTER regular signals)" aria="Activate stops immediately" checked={activateOf(spec, catalogue)}
      title={not("activate_stops_immediately") ?? "Ticked: a stop can trigger on the entry bar when the entry fills at the open or as a limit/stop order. Unticked (AmiBroker's default): stops are first checked on the bar after the entry bar."}
      onChange={not("activate_stops_immediately") ? undefined : (on) => onChange(setExecution(spec, { activate_stops_immediately: on }))} />
    {STOPS.map(({ key, legend, label, amount }) => {
      const slot = `exit.${key}` as LevelSlot, value = levelAt(spec, "", slot), form = levelForm(value), bounds = LEVELS[slot];
      const kind: Kind | null = value === undefined ? "off" : form === "pct" || form === "points" || form === "profit_pct" ? form : null; // ATR or a kept level: none of AmiBroker's
      const v = value as Record<string, number> | undefined, field = kind === "off" || kind === null ? null : kind;
      return <Group key={key} title={legend} className="ab-stop" data-lab-stop={key}>
        <div className="ab-stack" role="radiogroup" aria-label={`${label} type`}>
          {KINDS.filter(([k]) => k !== "profit_pct" || bounds.profitPct).map(([k, text]) =>
            <Radio key={k} name={`ab-${key}`} label={text} checked={kind === k} onPick={() => put(slot, k === "off" ? undefined : (short) => defaultLevel(slot, k, short))} />)}
        </div>
        <div className="ab-stop-right">
          <select aria-label={`${label} exit mode`} value={exitAtStopOf(spec, catalogue, key)} disabled={!!not("exit_at_stop")} title={not("exit_at_stop") ?? STOP_NOTES.modes}
            onChange={(e) => onChange(setExecution(spec, { exit_at_stop: { ...ex.exit_at_stop, [key]: Number(e.target.value) as ExitAtStop } }))}>
            {EXIT_MODES.map(([m, text]) => <option key={m} value={m}>{text}</option>)}
          </select>
          <div className="ab-stop-amounts">
            <Row label={`${amount}:`} title={kind === null ? (form === "atr" ? "An ATR stop: set under Strategy Vault extras." : `${COPY.keptAsIs} ${JSON.stringify(value)}`) : undefined}>
              <NumField hideLabel label={`${label} ${amount}`} value={field ? v?.[field] : undefined} placeholder="0" disabled={!field}
                min={field === "profit_pct" ? 1 : 0} max={field === "pct" ? bounds.maxPct : field === "profit_pct" ? 99 : 1e9} step={field === "profit_pct" ? 1 : 0.1}
                onChange={(n) => n !== undefined && field && put(slot, { [field]: n } as EntryLevel)} /></Row>
            {reentry(key, label)}
          </div>
        </div>
        {kind === null && form !== "atr" && <span className="lab-kept ab-wide">{COPY.keptAsIs} <code>{JSON.stringify(value)}</code></span>}
      </Group>;
    })}
    <Group title="N-bar stop" className="ab-stop" data-lab-stop="n_bar">
      <div className="ab-stack" role="radiogroup" aria-label="N-bar stop type">
        <Radio name="ab-nbar" label="disabled" checked={nbar === undefined} onPick={() => setBars(undefined)} />
        <Radio name="ab-nbar" label="bars" checked={nbar !== undefined} onPick={() => setBars(nbar ?? 5)} />
      </div>
      <div className="ab-stop-right">
        <Check label="Has priority" checked={!!ex.nbar_has_priority} title={not("nbar_has_priority") ?? STOP_NOTES.nbar}
          onChange={not("nbar_has_priority") ? undefined : (on) => onChange(setExecution(spec, { nbar_has_priority: on || undefined }))} />
        <div className="ab-stop-amounts">
          <Row label="bars:"><NumField hideLabel label="N-bar stop bars" value={nbar} min={1} max={1000} step={1} placeholder="0" disabled={nbar === undefined}
            onChange={(n) => n !== undefined && setBars(n)} /></Row>
          {reentry("bars", "N-bar")}
        </div>
      </div>
    </Group>
    <Group title="Strategy Vault extras" className="ab-extras" data-lab-sv-extras="stops">
      {/* the lab's ATR stops (the Exit card's ATR), on both sides */}
      {STOPS.map(({ key, legend, label }) => {
        const slot = `exit.${key}` as LevelSlot, v = levelAt(spec, "", slot) as Record<string, number> | undefined, atr = levelForm(v) === "atr";
        return <div className="ab-f" key={key}>
          <Check label={`${legend} by ATR`} checked={atr} onChange={(on) => put(slot, on ? { atr: 2, atr_length: 14 } : undefined)} />
          {atr && <><NumField label={`${label} ATR ×`} value={v!.atr} min={0} max={50} step={0.25} onChange={(n) => n !== undefined && put(slot, { atr: n, atr_length: v!.atr_length ?? 14 })} />
            <NumField label={`${label} ATR length`} value={v!.atr_length ?? 14} min={1} max={500} step={1} onChange={(n) => n !== undefined && put(slot, { atr: v!.atr, atr_length: n })} /></>}
        </div>;
      })}
      {/* Long and short: the short side may keep its own amounts (owner Q14) */}
      {both && <div className="ab-short-stops" data-lab-short-stops>
        <p className="cap">Short side's own stops (the boxes above set both sides):</p>
        {STOPS.map(({ key, label, amount }) => <StopAmount key={key} spec={spec} stop={key} label={`Short ${label.toLowerCase()}`} amount={amount} onChange={change} />)}
        <div className="lab-row">
          <Segmented label="Short N-bar stop type" value={nBarStop(spec, "short_side.") !== undefined ? "bars" : "off"} options={[{ value: "off", label: "Disabled" }, { value: "bars", label: "Bars" }]}
            onChange={(k) => change(withNBarStop(spec, "short_side.", k === "bars" ? 5 : undefined))} />
          {nBarStop(spec, "short_side.") !== undefined && <NBarStop spec={spec} pre="short_side." label="Short bars" onChange={change} />}
        </div>
      </div>}
    </Group>
  </div>;
}

const SHORT_KINDS: { value: Kind | "kept"; label: string }[] = [{ value: "off", label: "Disabled" }, { value: "pct", label: "Percent" }, { value: "points", label: "Point" },
  { value: "profit_pct", label: "Percent of profit" }, { value: "atr", label: "ATR" }];
/** The short side's own stop: disabled / percent / point (/ percent of profit) / ATR and its amount. */
function StopAmount({ spec, stop, label, amount, onChange }: { spec: Spec; stop: "stop_loss" | "target" | "trailing"; label: string; amount: string; onChange(spec: Spec): void }) {
  const pre: SidePre = "short_side.", slot = `exit.${stop}` as const, value = levelAt(spec, pre, slot), form = levelForm(value), bounds = LEVELS[slot];
  const kept = value !== undefined && (!form || form === "at"); // a level this tab cannot edit is shown as is, never rewritten
  const put = (d: EntryLevel | undefined) => onChange(withLevel(spec, pre, slot, d));
  const v = value as Record<string, number> | undefined;
  return <div className="lab-row">
    <Segmented label={`${label} type`} value={kept ? "kept" : form ?? "off"} options={SHORT_KINDS.filter((k) => k.value !== "profit_pct" || bounds.profitPct)}
      onChange={(k) => put(k === "off" || k === "kept" ? undefined : defaultLevel(slot, k, true))} />
    {kept ? <span className="lab-kept">{COPY.keptAsIs} <code>{JSON.stringify(value)}</code></span> : v && <>
      {form === "pct" && <NumField label={`${label} ${amount} (%)`} value={v.pct} min={0} max={bounds.maxPct} step={0.1} onChange={(n) => n !== undefined && put({ pct: n })} />}
      {form === "points" && <NumField label={`${label} ${amount} (points)`} value={v.points} min={0} max={1e9} step={0.1} onChange={(n) => n !== undefined && put({ points: n })} />}
      {form === "profit_pct" && <NumField label={`${label} ${amount} (% of profit)`} value={v.profit_pct} min={1} max={99} step={1} onChange={(n) => n !== undefined && put({ profit_pct: n })} />}
      {form === "atr" && <><NumField label={`${label} ATR ×`} value={v.atr} min={0} max={50} step={0.25} onChange={(n) => n !== undefined && put({ atr: n, atr_length: v.atr_length ?? 14 })} />
        <NumField label={`${label} ATR length`} value={v.atr_length ?? 14} min={1} max={500} step={1} onChange={(n) => n !== undefined && put({ atr: v.atr, atr_length: n })} /></>}
    </>}
  </div>;
}
