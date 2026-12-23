import { useEffect, useRef, useState } from "react";
import { NumField } from "./OperandEditor";
import { COPY } from "./labels";
import { directionOf, entryOrderType, withDirection } from "./execution-model";
import { setExecution } from "./spec-model";
import { Segmented } from "./ui";
import type { Catalogue, Fill, ShortSide, Spec } from "./types";
import { usesTradePrices } from "./AmiSettings";
import { accepts, Note, PORTFOLIO_NOT_YET } from "./settings/common";
import "./orders.css";

/** `part` splits the panel for the AmiBroker-style layout: "direction" (positions) above the rules, "fills" (Trades tab). */
export function ExecutionPanel({ spec, catalogue, onChange, part = "all" }: { spec: Spec; catalogue: Catalogue; onChange(spec: Spec): void; part?: "all" | "direction" | "fills" | "positions" | "options" | "circuits" }) {
  const kept = useRef<ShortSide | undefined>(undefined);
  const ex = spec.execution ?? {};
  const [timing, setTiming] = useState(ex.delay_bars !== undefined || ex.entry_on !== undefined || ex.intrabar !== undefined);
  useEffect(() => { if (ex.delay_bars !== undefined || ex.entry_on !== undefined || ex.intrabar !== undefined) setTiming(true); }, [ex.delay_bars, ex.entry_on, ex.intrabar]);
  const direction = directionOf(spec), opposite = ex.opposite ?? "reverse", fill = ex.fill ?? "next_open", exitFill = ex.exit_fill ?? fill;
  const ordered = entryOrderType(spec.entry) !== "market" || (direction === "both" && !!spec.short_side && entryOrderType(spec.short_side.entry) !== "market");
  const delayed = fill === "next_open" && exitFill === "next_open", sameBar = ex.allow_same_bar_exit ?? true;
  const fills: { value: Fill; label: string }[] = [{ value: "next_open", label: "Next open" }, { value: "close", label: "Same close" }];
  // "direction" = positions and the same-bar options; the Settings basics show "positions", More settings the "options"
  const showDirection = ["all", "direction", "positions"].includes(part), showOptions = ["all", "direction", "options"].includes(part);
  const showCircuits = part === "all" || part === "circuits";
  const showFills = part === "all" || part === "fills", ami = usesTradePrices(ex); // AmiBroker per-side prices replace fill/exit_fill/delay
  // in a portfolio, a setting is offered when the portfolio engine lists it (catalogue.portfolio.accepts)
  const refused = (key: string) => !!spec.portfolio && !accepts(catalogue, key);
  return <div className="lab-exec" data-lab-exec={part}>
    <div className="lab-row">
      {showDirection && <><span className="dfield">Positions</span>
      <Segmented label="Positions" value={direction} options={[{ value: "long", label: "Long" }, { value: "short", label: "Short" }, { value: "both", label: "Long and short", disabled: !catalogue.execution?.direction.includes("both") }]}
        onChange={(d) => { if (spec.short_side) kept.current = spec.short_side; onChange(withDirection(spec, d, kept.current, catalogue)); }} />
      {direction === "both" && <Segmented label="When the other side signals" value={opposite}
        options={[{ value: "reverse", label: "Reverse" }, { value: "exit", label: "Exit only" }, { value: "ignore", label: "Ignore" }]}
        onChange={(o) => onChange(setExecution(spec, { opposite: o === "reverse" ? undefined : o }))} />}</>}
      {showOptions && <><label className="lab-check" title={refused("allow_same_bar_exit") ? PORTFOLIO_NOT_YET : undefined}><input type="checkbox" disabled={refused("allow_same_bar_exit")} checked={sameBar}
        onChange={(e) => onChange(setExecution(spec, { allow_same_bar_exit: e.target.checked ? undefined : false }))} />Allow same bar exit / entry signal</label>
      <label className="lab-check" title={refused("reenter_on_exit_bar") ? PORTFOLIO_NOT_YET : "As an AFL bar loop that runs its sell block before its buy block: a trade that closes on a bar may be followed by a new buy on that same bar (e.g. sell and buy again at the same Close). Off: no new entry on a bar a position closed."}>
        <input type="checkbox" disabled={refused("reenter_on_exit_bar")} checked={ex.reenter_on_exit_bar === true}
        onChange={(e) => onChange(setExecution(spec, { reenter_on_exit_bar: e.target.checked ? true : undefined }))} />Re-enter on the exit bar</label></>}
      {/* the AFLs' circuit rules, in Settings › Trade, together and named as in the AFLs; off for a new strategy (most AFLs leave them out) */}
      {showCircuits && <div className="lab-row lab-circuits" role="group" aria-label="Circuits" data-lab-circuits><b className="lab-circuits-h">Circuits</b>
      <label className="lab-check" title={"No entry on a circuit close, as the AFLs: a buy skips a bar that closes at its high above the previous close (UC), a short skips one that closes at its low below it (LC)."}>
        <input type="checkbox" checked={ex.skip_entry_on_circuit === true}
        onChange={(e) => onChange(setExecution(spec, { skip_entry_on_circuit: e.target.checked ? true : false }))} />{spec.direction === "short" ? "LC: skip the short entry on a lower-circuit close" : spec.direction === "both" ? "Skip entry on a circuit close (buy: UC, short: LC)" : "UC: skip entry on an upper-circuit close"}</label>
      <label className="lab-check" title={spec.direction === "short" ? "Longs only: a short's cover is never held (the AFLs hold only a long's sell on a lower circuit)." : "A long's exit at the close on a bar that closes at its low below the previous close (a lower circuit) waits for the next close that is not locked, as the AFLs' LC. A short's cover is never held."}>
        <input type="checkbox" disabled={spec.direction === "short"} checked={ex.defer_exit_on_circuit === true}
        onChange={(e) => onChange(setExecution(spec, { defer_exit_on_circuit: e.target.checked ? true : false }))} />LC: hold a long's exit on a lower-circuit close</label>
      {(ex.skip_entry_on_circuit || ex.defer_exit_on_circuit) && <label className="dfield" title={"AFL rule: any close at the day's low (high) below (above) the previous close, as RSI_Setup_Entry's LC / UC. Real circuit only: the move must also match an NSE price band (2, 5, 10 or 20 %), so an ordinary small fall that closes at the low is not held."}>Circuit test
        <select aria-label="Circuit test" value={ex.circuit ?? "afl"} onChange={(e) => onChange(setExecution(spec, { circuit: e.target.value === "real" ? "real" : undefined }))}>
          <option value="afl">AFL rule (close at the low / high)</option>
          <option value="real">Real circuit only (2 / 5 / 10 / 20 % band)</option>
        </select></label>}</div>}
      {showFills && <>{!ordered && !ami && <label className="dfield">Entry fill<select aria-label="Entry fill" value={fill} onChange={(e) => {
        const f = e.target.value as Fill;
        onChange(setExecution(spec, { fill: f === "next_open" ? undefined : f, ...(f === "close" ? { delay_bars: undefined } : {}) }));
      }}>{fills.map((f) => <option key={f.value} value={f.value}>{f.label}</option>)}</select></label>}
      {!ami && <label className="dfield">Exit fill<select aria-label="Exit fill" value={exitFill} onChange={(e) => {
        const f = e.target.value as Fill;
        onChange(setExecution(spec, { exit_fill: f === fill ? undefined : f, ...(f === "close" ? { delay_bars: undefined } : {}) }));
      }}>{fills.map((f) => <option key={f.value} value={f.value}>{f.label}</option>)}</select></label>}
      <label className="lab-check" title={refused("bars_held_from") ? PORTFOLIO_NOT_YET : "AmiBroker AFL counts BarsSince(Buy) from the signal bar; with a next-open fill that exits one bar earlier. Close fills are not affected."}>
        <input type="checkbox" disabled={refused("bars_held_from")} checked={ex.bars_held_from === "signal"}
          onChange={(e) => onChange(setExecution(spec, { bars_held_from: e.target.checked ? "signal" : undefined }))} />Count bars held from the signal bar</label>
      <button type="button" className="dbtn sm ghost" data-lab-timing-options aria-expanded={timing} onClick={() => setTiming(!timing)}>{timing ? "▾" : "▸"} Timing options</button></>}
    </div>
    {showDirection && direction === "both" && <p className="cap">{COPY.oppositeHelp[opposite]} {COPY.bothFlat}</p>}
    {showOptions && (sameBar ? <Note data-lab-same-bar gist="Checked (default): an exit and a new entry may fill on one bar.">Except a close fill or a limit/stop order after a stop or close exit inside that bar.</Note>
      : <Note data-lab-same-bar gist="Unchecked: no entry fills on a bar where a position closed, and no position exits on its entry bar (a reversal stays one fill)." />)}
    {showFills && !ordered && !ami && ex.exit_fill === undefined && <p className="cap">Changing the entry fill also moves exits until an exit fill is chosen.</p>}
    {showFills && timing && <>
      <div className="lab-row">
        <fieldset className="lab-delay" hidden={ami} disabled={!delayed} title={delayed ? undefined : COPY.delayOnlyNextOpen}>
          <NumField label="Fill delay (bars)" value={ex.delay_bars ?? 1} min={1} max={catalogue.execution?.max_delay_bars ?? 10} step={1}
            onChange={(n) => n !== undefined && onChange(setExecution(spec, { delay_bars: n === 1 ? undefined : n }))} />
        </fieldset>
        <span className="lab-row"><span className="dfield">Enter on</span><Segmented label="Enter on" value={ex.entry_on ?? "level"} options={[{ value: "level", label: "Every bar the rules are true" }, { value: "edge", label: "Only the bar they turn true" }]}
          onChange={(v) => onChange(setExecution(spec, { entry_on: v === "level" ? undefined : v }))} /></span>
        <span className="lab-row"><span className="dfield">Same-bar order</span><Segmented label="Same-bar order" value={ex.intrabar ?? "stop_first"} options={[{ value: "stop_first", label: "Stop first" }, { value: "ohlc_path", label: "OHLC path" }]}
          onChange={(v) => onChange(setExecution(spec, { intrabar: v === "stop_first" ? undefined : v }))} /></span>
      </div>
      {!delayed && !ami && <p className="cap">{COPY.delayOnlyNextOpen}</p>}
      <p className="cap">{COPY.intrabarHelp[ex.intrabar ?? "stop_first"]}</p>
    </>}
  </div>;
}
