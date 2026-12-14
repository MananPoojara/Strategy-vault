import { Children, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { modeOf, moneyBlocked, supportsMoney, type InstrumentContext } from "../execution-model";
import type { Catalogue, Spec } from "../types";

/** The one reason beside an AmiBroker option the lab engine does not offer (the same words on every tab). */
export const NOT_IN_LAB = "Not available in the lab yet";
export const CASH_ONLY = "Needs money mode: a stock, ETF, index or futures contract (see Backtest parameters).";
/** The full reason is under Backtest parameters; repeated beside every cash field it would drown the tab. */
export const CASH_BLOCKED = "Needs money mode, which this instrument cannot use (see Backtest parameters).";
export const ONE_INSTRUMENT = "One instrument only: not used in a portfolio.";
/** A setting the portfolio engine does not list in catalogue.portfolio.accepts. */
export const PORTFOLIO_NOT_YET = "The portfolio engine does not take this yet.";

/** Whether the portfolio engine takes an execution setting (catalogue.portfolio.accepts). */
export const accepts = (cat: Catalogue, key: string) => !!cat.portfolio?.accepts?.includes(key);
/** Why a setting is greyed in a portfolio (null on one instrument, or when the portfolio engine takes it). */
export const portfolioWhy = (spec: Spec, cat: Catalogue, key: string): string | null => spec.portfolio && !accepts(cat, key) ? PORTFOLIO_NOT_YET : null;

// ---- AmiBroker's Analysis settings, in the page's own card style (critique 09-12-2026): flat groups, a row per field (label left, control right),
// the reason a control is greyed said on screen once per group, AmiBroker options the lab never uses folded away, a value set elsewhere linked to it

/** The distinct reasons the greyed controls inside `el` are off: each control's nearest `title` inside `el`. Folded "not used" options and
 *  always-on boxes say their own reason, so they are left out unless `all`. */
const greyedReasons = (el: HTMLElement | null, all = false) => !el ? "" : [...new Set([...el.querySelectorAll<HTMLElement>("input:disabled, select:disabled, button:disabled")]
  .filter((c) => all || !c.closest(".ab-unused, [data-ab-always]"))
  // a button's own title names its action ("Open calendar"), not why it is off: its reason is on a holder
  .map((c) => { const t = (c.tagName === "BUTTON" ? c.parentElement : c)?.closest<HTMLElement>("[title]"); return t && el.contains(t) ? t.title : ""; })
  .filter(Boolean))].join("\n");
/** Re-reads the reasons after every render; state changes only when they do. */
const useReasons = <T extends HTMLElement>(all = false) => {
  const ref = useRef<T>(null), [why, setWhy] = useState("");
  useLayoutEffect(() => { const next = greyedReasons(ref.current, all); if (next !== why) setWhy(next); });
  return [ref, why ? why.split("\n") : []] as const;
};
const Reasons = ({ list }: { list: string[] }) => list.length ? <p className="ab-why" data-ab-why>{list.map((r) => <span key={r}>{r}</span>)}</p> : null;

export const Group = ({ title, children, className, disabled, tip, ...data }: { title: ReactNode; children: ReactNode; className?: string; disabled?: boolean; /** the tooltip */ tip?: string | null }
  & { [k: `data-${string}`]: string | boolean | undefined }) => {
  const [ref, why] = useReasons<HTMLFieldSetElement>();
  return <fieldset ref={ref} className={className ? `ab-group ${className}` : "ab-group"} disabled={disabled} title={tip ?? undefined} {...data}>
    <legend>{title}</legend><Reasons list={why} />{children}</fieldset>;
};
/** AmiBroker's label without its trailing colon: the page's other labels have none. */
const bare = (label: ReactNode) => typeof label === "string" ? label.replace(/:$/, "") : label;
/** A row: the label then the control(s); `title` explains a greyed control (the group shows it); `always` marks a value the lab always uses. */
export const Row = ({ label, title, children, className, always }: { label?: ReactNode; title?: string | null | false; children?: ReactNode; className?: string; always?: boolean }) =>
  <div className={className ? `ab-f ${className}` : "ab-f"} title={title || undefined} data-ab-always={always || undefined}>{label !== undefined && <span className="ab-l">{bare(label)}</span>}{children}
    {always && <Hint>always</Hint>}</div>;
/** A box; `always`: ticked and fixed, labelled so rather than shown as one more greyed control. */
export const Check = ({ label, checked, onChange, disabled, title, aria, always }: { label: ReactNode; checked: boolean; onChange?(on: boolean): void; disabled?: boolean; title?: string | null | false; aria?: string; always?: boolean }) =>
  <label className="ab-c" title={title || undefined} data-ab-always={always || undefined}><input type="checkbox" aria-label={aria ?? (typeof label === "string" ? label : undefined)} checked={always || checked} disabled={always || disabled || !onChange}
    onChange={(e) => onChange?.(e.target.checked)} /> {label}{always && <Hint>always on</Hint>}</label>;
export const Radio = ({ name, label, checked, onPick, disabled, title }: { name: string; label: string; checked: boolean; onPick(): void; disabled?: boolean; title?: string | null | false }) =>
  <label className="ab-c" title={title || undefined}><input type="radio" name={name} aria-label={label} checked={checked} disabled={disabled} onChange={onPick} /> {label}</label>;
/** AmiBroker options the lab has no use for, folded at the end of their group in AmiBroker's order, so the window still matches AmiBroker's. */
export const Unused = ({ children }: { children: ReactNode }) => {
  const [ref, why] = useReasons<HTMLDetailsElement>(true);
  return <details ref={ref} className="ab-unused" data-ab-unused>
    <summary>Not used by Strategy Vault ({Children.toArray(children).length})</summary><Reasons list={why} />{children}</details>;
};
/** A setting that already has a box elsewhere on the page: shown here in AmiBroker's place with its value, edited in that one box. `target`: the box's aria-label. */
export const Linked = ({ label, value, target, where }: { label: string; value: ReactNode; target: string; where: string }) =>
  <Row label={label}><span className="ab-linked" data-ab-linked><span className="ab-ro">{value}</span>
    <button type="button" className="ab-link" onClick={() => {
      const box = document.querySelector<HTMLElement>(`[aria-label="${target}"]`);
      box?.scrollIntoView({ block: "center", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
      box?.focus({ preventScroll: true });
    }}>Edit in {where}</button></span></Row>;
/** AmiBroker's grey hint beside a field, "(zero means no maximum)". */
export const Hint = ({ children }: { children: ReactNode }) => <span className="ab-hint">{children}</span>;

/** The short plain-English reason beside an option that is visible but off; nothing when it applies. */
export const Why = ({ text, title }: { text?: string | null | false; title?: string }) => text ? <span className="cap" data-lab-why title={title}>{text}</span> : null;

/** A long explanation folded behind its one-line gist; `data-*` attributes go on the fold so tests and styles find the whole note. */
export const Note = ({ gist, children, ...data }: { gist: ReactNode; children?: ReactNode } & { [k: `data-${string}`]: string | boolean }) => children
  ? <details className="lab-note" {...data}><summary className="cap">{gist}</summary><p className="cap">{children}</p></details>
  : <p className="cap" {...data}>{gist}</p>;

/** A labelled group inside a settings tab: the label in a left column so related controls read as one block.
 *  `why`: the reasons its greyed fields are off, said once for the group (duplicates and empties dropped) instead of on every row. */
export const SettingGroup = ({ title, why = [], children }: { title: string; why?: (string | null | false | undefined)[]; children: ReactNode }) => {
  const reasons = [...new Set(why.filter((w): w is string => !!w))];
  return <section className="lab-sgroup" aria-label={title}><h4>{title}</h4><div>
    {reasons.length > 0 && <p className="cap lab-sgroup-why">Greyed out: {reasons.map((r) => <Why key={r} text={r} />)}</p>}
    {children}</div></section>;
};

/** Why a cash-only field is off: null in money mode, where it stays editable even when blocked so a loaded value can be fixed (the run reports the block). */
export const cashWhy = (spec: Spec, catalogue: Catalogue, instrument: InstrumentContext): string | null => modeOf(spec) === "money" ? null
  : moneyBlocked(instrument, spec) ? CASH_BLOCKED : !supportsMoney(catalogue, instrument.kind) ? "Money mode is not supported by this engine yet." : CASH_ONLY;
