/** Dropdowns of the backtest page (user 23 Dec 2026): the native <select> stays the source of truth (value, change event,
 * label); this only replaces the list the browser would open, with one that matches the page and can be searched. */
export interface PickerOption {value: string; label: string; disabled: boolean}
const SEARCH_FROM = 13;
/** shortcut: only this many rows are drawn (the US list has over 11,000); typing narrows the rest. */
export const SHOWN = 200;

/** Matches that start with the text come first, then those that contain it. */
export function matching<T extends {label: string}>(options: T[], query: string): T[] {
  const q = query.trim().toLowerCase();
  if (!q) return options;
  const starts: T[] = [], contains: T[] = [];
  for (const o of options) {
    const at = o.label.toLowerCase().indexOf(q);
    if (at === 0) starts.push(o); else if (at > 0) contains.push(o);
  }
  return [...starts, ...contains];
}

/** Years open as a grid, one decade per row (half a decade on narrow screens), so every year shows without scrolling. */
export const yearColumns = (width: number) => width < 520 ? 5 : 10;
/** First match for typed digits: "19" goes to the first 19xx year, "2011" to 2011. */
export const yearIndex = (years: string[], typed: string) => years.findIndex(y => y.startsWith(typed));

let close: ((refocus?: boolean) => void) | null = null;

function open(select: HTMLSelectElement) {
  close?.();
  const all: PickerOption[] = [...select.options].filter(o => o.value !== "" || select.options.length < SEARCH_FROM)
    .map(o => ({value: o.value, label: o.text, disabled: o.disabled}));
  const years = select.dataset.metricYear !== undefined, columns = yearColumns(innerWidth);
  const searchable = !years && all.length >= SEARCH_FROM;
  const panel = document.createElement("div"), list = document.createElement("ul"), foot = document.createElement("p"), input = document.createElement("input");
  panel.className = "vpick"; list.id = "vpick-list"; list.tabIndex = -1; list.setAttribute("role", "listbox");
  const name = select.getAttribute("aria-label") || select.labels?.[0]?.innerText.split("\n")[0] || "Options";
  list.setAttribute("aria-label", name);
  if (searchable) {
    input.type = "text"; input.placeholder = `Search ${all.length.toLocaleString("en-IN")} names`; input.autocomplete = "off"; input.spellcheck = false;
    input.setAttribute("role", "combobox"); input.setAttribute("aria-label", `Search ${name}`); input.setAttribute("aria-controls", list.id); input.setAttribute("aria-expanded", "true");
    panel.append(input);
  }
  if (years) { panel.classList.add("years"); list.style.gridTemplateColumns = `repeat(${columns},1fr)`; }
  panel.append(list, foot); document.body.append(panel);
  const focusable = searchable ? input : list;
  let rows: PickerOption[] = [], active = 0, typed = "", typedAt = 0;
  const ends = years ? [...document.querySelectorAll<HTMLSelectElement>("[data-metric-year]")].map(s => +s.value) : [];
  const mark = (i: number) => {
    active = Math.max(0, Math.min(rows.length - 1, i));
    [...list.children].forEach((li, n) => li.classList.toggle("on", n === active));
    const li = list.children[active] as HTMLElement | undefined;
    li?.scrollIntoView?.({block: "nearest"});
    if (li) focusable.setAttribute("aria-activedescendant", li.id); else focusable.removeAttribute("aria-activedescendant");
  };
  const draw = () => {
    const found = matching(all, input.value); rows = found.slice(0, SHOWN);
    // Keep the current choice in view when the list opens, even when it sits past the drawn rows.
    const chosen = found.find(o => o.value === select.value);
    if (!input.value && chosen && !rows.includes(chosen)) rows = [chosen, ...rows.slice(0, SHOWN - 1)];
    list.replaceChildren(...rows.map((o, i) => {
      const li = document.createElement("li"); li.id = `vpick-${i}`; li.setAttribute("role", "option"); li.textContent = o.label;
      li.setAttribute("aria-selected", String(o.value === select.value)); if (o.disabled) li.setAttribute("aria-disabled", "true");
      if (years) { if (!i) li.style.gridColumnStart = String(+o.value % columns + 1); li.classList.toggle("in", +o.value >= Math.min(...ends) && +o.value <= Math.max(...ends)); }
      return li;
    }));
    foot.textContent = !found.length ? "No match" : found.length > rows.length ? `First ${rows.length} of ${found.length.toLocaleString("en-IN")}. Type to narrow.` : "";
    foot.hidden = !foot.textContent;
    mark(input.value ? 0 : rows.findIndex(o => o.value === select.value));
  };
  const place = () => {
    const r = select.getBoundingClientRect(), width = years ? Math.min(columns * 48 + 14, innerWidth - 16) : Math.max(r.width, searchable ? 240 : 0), below = innerHeight - r.bottom - 12;
    const need = years ? Math.ceil((all.length + 9) / columns) * 36 + 14 : 240, up = below < need && r.top > below;
    Object.assign(panel.style, {width: `${width}px`, left: `${Math.max(8, Math.min(r.left, innerWidth - width - 8))}px`, maxHeight: `${Math.min(years ? 440 : 360, up ? r.top - 12 : below)}px`,
      top: up ? "auto" : `${r.bottom + 6}px`, bottom: up ? `${innerHeight - r.top + 6}px` : "auto"});
    panel.classList.toggle("up", up);
  };
  const choose = (o?: PickerOption) => {
    if (!o || o.disabled) return;
    close?.(true);
    // The page may have redrawn while the list was open: the choice then belongs to the select that took its place.
    const live = select.isConnected ? select : select.id ? document.getElementById(select.id) as HTMLSelectElement | null : null;
    if (!live || o.value === live.value) return;
    live.value = o.value;
    live.dispatchEvent(new Event("input", {bubbles: true})); live.dispatchEvent(new Event("change", {bubbles: true}));
  };
  const at = (e: Event) => [...list.children].indexOf((e.target as Element).closest("li") as Element);
  const onKey = (e: KeyboardEvent) => {
    const row = years ? columns : 1;
    const step = ({ArrowDown: row, ArrowUp: -row, PageDown: 8, PageUp: -8, ...(years && {ArrowRight: 1, ArrowLeft: -1})} as Record<string, number>)[e.key];
    if (step) mark(active + step);
    else if (e.key === "Home" && !searchable) mark(0);
    else if (e.key === "End" && !searchable) mark(rows.length - 1);
    else if (e.key === "Enter" || e.key === " " && !searchable) choose(rows[active]);
    else if (e.key === "Escape" || e.key === "Tab") close?.(true);
    else if (years && /^\d$/.test(e.key)) {
      typed = (e.timeStamp - typedAt < 1500 && typed.length < 4 ? typed : "") + e.key; typedAt = e.timeStamp;
      const i = yearIndex(rows.map(o => o.value), typed); if (i >= 0) mark(i);
    } else if (!searchable && e.key.length === 1) { const i = rows.findIndex(o => o.label.toLowerCase().startsWith(e.key.toLowerCase())); if (i >= 0) mark(i); }
    else { e.stopPropagation(); return; }
    e.preventDefault(); e.stopPropagation();
  };
  const outside = (e: Event) => { if (!panel.contains(e.target as Node) && e.target !== select) close?.(); };
  const scrolled = (e: Event) => { if (!panel.contains(e.target as Node)) close?.(); };
  const resized = () => close?.();
  close = refocus => {
    close = null; panel.remove(); select.removeAttribute("data-open");
    removeEventListener("keydown", onKey, true); removeEventListener("pointerdown", outside, true); removeEventListener("scroll", scrolled, true); removeEventListener("resize", resized);
    if (refocus && select.isConnected) select.focus();
  };
  input.addEventListener("input", draw);
  list.addEventListener("pointermove", e => { const i = at(e); if (i >= 0 && i !== active) { active = i; [...list.children].forEach((li, n) => li.classList.toggle("on", n === i)); focusable.setAttribute("aria-activedescendant", `vpick-${i}`); } });
  list.addEventListener("click", e => { const i = at(e); if (i >= 0) choose(rows[i]); });
  // On window, so an open list handles Escape and Tab before the settings popup does.
  addEventListener("keydown", onKey, true); addEventListener("pointerdown", outside, true); addEventListener("scroll", scrolled, true); addEventListener("resize", resized);
  select.setAttribute("data-open", ""); place(); draw(); focusable.focus({preventScroll: true});
}

/** Phones keep their own full-screen list unless it is too long to scroll. */
const ours = (target: EventTarget | null): HTMLSelectElement | null => {
  const s = target instanceof HTMLSelectElement ? target : null;
  if (!s || s.disabled || s.multiple || s.matches(":disabled") || !document.querySelector("[data-settings-box]")) return null;
  return matchMedia("(pointer: fine)").matches || s.options.length >= SEARCH_FROM ? s : null;
};
export function installPicker() {
  document.addEventListener("mousedown", e => {
    const s = ours(e.target); if (!s || e.button) return;
    e.preventDefault(); if (s.hasAttribute("data-open")) close?.(true); else open(s);
  });
  document.addEventListener("keydown", e => {
    const s = ours(e.target);
    if (s && !close && [" ", "Enter", "ArrowDown", "ArrowUp"].includes(e.key)) { e.preventDefault(); open(s); }
  });
  addEventListener("hashchange", () => close?.());
}
