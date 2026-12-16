import { afterEach, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { ResearchPortal } from "../src/pages/ResearchPortal";
import { hashWith, query, readHashParams } from "../src/services/research";
import { vizRoutes } from "./helpers/share-viz-fixture";

let root: Root | undefined, host: HTMLDivElement | undefined;
afterEach(async () => {
  if (root) await act(async () => root!.unmount());
  host?.remove(); root = undefined; host = undefined; vi.unstubAllGlobals(); history.replaceState(null, "", "/");
});
const strategy = {
  key: "stc9::stc9:f1a", author: "Larry Connors", author_id: "connors", book: "Swing Trading College IX", book_id: "stc9", name: "The 4 Keys",
  site: "verified", reason: "", rules: [{ kind: "Entry", text: "Buy on the close (p.13)" }], variant: "f1a", variants: 3,
  url: "http://192.168.4.30:8180/#/s/f1a", verdict: "mismatch", verdict_by: "Asha", verdict_at: "2026-10-26T05:00:00Z", notes: 1, rule_errors: 1,
};
function api(routes: Record<string, unknown>) {
  const calls: { url: string; init?: RequestInit }[] = [];
  vi.stubGlobal("fetch", vi.fn(async (url: string, init?: RequestInit) => {
    calls.push({ url, init });
    const path = url.split("?")[0];
    const body = routes[`${init?.method || "GET"} ${path}`];
    if (body === undefined) return new Response(JSON.stringify({ error: `no route ${path}` }), { status: 404 });
    return new Response(JSON.stringify(body), { status: 200, headers: { "Content-Type": "application/json" } });
  }));
  return calls;
}
async function mount(hash: string) {
  Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
  window.VAULT_USER = { id: "u1", name: "Asha", email: "a@x", role: "researcher" };
  history.replaceState(null, "", `/${hash}`);
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
  await act(async () => root!.render(<ResearchPortal />));
  await act(async () => { await new Promise(r => setTimeout(r, 0)); });
  return host;
}

it("keeps filters in the hash and builds clean queries", () => {
  expect(query({ a: "1", b: "", c: undefined, page: 2 })).toBe("?a=1&page=2");
  expect(hashWith({ tab: "review", q: "rsi" }, "#/research?tab=progress")).toBe("#/research?tab=review&q=rsi");
  expect(hashWith({ q: undefined }, "#/research?tab=review&q=rsi")).toBe("#/research?tab=review");
  expect(readHashParams("#/research?tab=notes").get("tab")).toBe("notes");
});

const asha = { employee: { id: 1, name: "Asha" }, admin: false, ready: true };
const tick = () => act(async () => { await new Promise(r => setTimeout(r, 0)); });
function type(el: HTMLInputElement | HTMLTextAreaElement, value: string) {
  const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto, "value")!.set!.call(el, value);
  el.dispatchEvent(new Event("input", { bubbles: true }));
}

it("asks for a name and the PIN before showing anything", async () => {
  const calls = api({ "GET /api/app/research/me": { employee: null, admin: false, ready: true }, "POST /api/app/research/enter": { employee: { id: 1, name: "Manan" } } });
  const el = await mount("#/research");
  expect(el.textContent).toContain("Who is reviewing?");
  const [name, pin] = [...el.querySelectorAll<HTMLInputElement>(".rp-gate input")];
  await act(async () => { type(name, "Manan"); type(pin, "123"); });
  await act(async () => el.querySelector<HTMLFormElement>(".rp-gate")!.requestSubmit());
  const post = calls.find(c => c.init?.method === "POST")!;
  expect(JSON.parse(String(post.init!.body))).toEqual({ name: "Manan", pin: "123" });
});

it("author cards lead to book cards and strategy cards", async () => {
  api({
    "GET /api/app/research/me": asha,
    "GET /api/app/research/summary": { totals: { verified: 587, held: 810, unreviewed: 299 }, team: { verdicts: { matches: 3, mismatch: 1, unclear: 0 } } },
    "GET /api/app/research/browse": { items: [{ id: "connors", name: "Larry Connors", author: "Larry Connors", books: 25, strategies: 178, verified: 110, held: 40, unreviewed: 28, checked: 4 }] },
    "GET /api/app/research/strategies": { items: [strategy], total: 1, page: 1, size: 24, pages: 1, facets: { authors: [], books: [], reviewers: [] } },
  });
  const el = await mount("#/research");
  expect(el.textContent).toContain("Hi, Asha");
  const card = el.querySelector<HTMLAnchorElement>(".rp-grid .rp-card")!;
  expect(card.textContent).toContain("Larry Connors");
  expect(card.getAttribute("href")).toBe("#/research?author=connors");
  history.replaceState(null, "", "/#/research?author=connors&book=stc9"); dispatchEvent(new HashChangeEvent("hashchange")); await tick();
  expect(el.querySelector(".rp-s")!.textContent).toContain("The 4 Keys");
  expect(el.querySelector(".rp-s")!.textContent).toContain("Mismatch");
});

it("records a verdict and a note under the employee's name, sent by the server", async () => {
  const calls = api({
    "GET /api/app/research/me": asha,
    "GET /api/app/research/strategy": { strategy, verdict: { verdict: "mismatch", author_name: "Asha", updated_at: "2026-10-26T05:00:00Z" }, history: [], notes: [] },
    "PUT /api/app/research/verdict": { previous: "mismatch", changed: true },
    "POST /api/app/research/notes": { id: 1 },
  });
  const el = await mount(`#/research?s=${encodeURIComponent(strategy.key)}`);
  expect(el.querySelector(".rp-rules")!.textContent).toContain("Buy on the close (p.13)");
  await act(async () => [...el.querySelectorAll<HTMLButtonElement>(".rp-verdicts button")].find(b => b.textContent?.includes("Matches"))!.click());
  expect(JSON.parse(String(calls.find(c => c.init?.method === "PUT")!.init!.body))).toEqual({ key: strategy.key, verdict: "matches" });
  await act(async () => [...el.querySelectorAll<HTMLButtonElement>(".rp-noteform .rp-chips button")].find(b => b.textContent === "Rule error")!.click());
  await act(async () => type(el.querySelector<HTMLTextAreaElement>(".rp-noteform textarea")!, "Book exits at the open (p.14)"));
  await act(async () => el.querySelector<HTMLFormElement>(".rp-noteform")!.requestSubmit());
  const sent = JSON.parse(String(calls.find(c => c.init?.method === "POST")!.init!.body));
  expect(sent).toEqual({ target_type: "strategy", target_key: strategy.key, note_type: "rule_error", body: "Book exits at the open (p.14)" });
});

it("admin sees employee cards and removes one after confirming", async () => {
  const calls = api({
    "GET /api/app/research/me": { employee: null, admin: true, ready: true },
    "GET /api/app/research/employees": [{ id: 7, name: "Manan", created_at: "2026-10-26T05:00:00Z", last_seen_at: "2026-10-26T06:00:00Z", removed_at: null, checks: 12, mismatches: 2, notes: 5, rule_errors: 1 }],
    "DELETE /api/app/research/employees/7": { removed: 7 },
  });
  const el = await mount("#/research?v=team");
  expect(el.querySelector(".rp-emp")!.textContent).toContain("12 checks");
  const remove = () => [...el.querySelectorAll<HTMLButtonElement>(".rp-emp button")];
  await act(async () => remove()[0].click());
  expect(calls.some(c => c.init?.method === "DELETE")).toBe(false);
  await act(async () => remove().find(b => b.textContent?.startsWith("Yes"))!.click());
  expect(calls.some(c => c.init?.method === "DELETE" && c.url.endsWith("/employees/7"))).toBe(true);
});

it("one person's work is grouped by day, newest first", async () => {
  api({
    "GET /api/app/research/me": asha,
    "GET /api/app/research/work": { person: "Asha", totals: { strategies: 1, matches: 1, mismatch: 0, unclear: 0, notes: 1 }, items: [
      { author: "Larry Connors", author_id: "connors", books: [{ book: "Swing Trading College IX", book_id: "stc9", strategies: [{ key: "k", name: "The 4 Keys", verdict: "matches", notes: 1, errors: 1, at: "2026-10-26T06:00:00Z" }] }] }] },
    "GET /api/app/research/timeline": { total: 2, page: 1, size: 30, pages: 1, items: [
      { kind: "note", at: "2026-10-26T06:00:00Z", who: "Asha", actor_id: "u1", action: "created", detail: "rule_error", text: "Exit differs", ref: 1, target_type: "strategy", target_key: "k", target_label: "The 4 Keys (STC IX)", backtested: null, proof: "" },
      { kind: "verdict", at: "2026-10-21T13:37:00Z", who: "Asha", actor_id: "u1", action: "set", detail: "matches", text: null, ref: 2, target_type: "strategy", target_key: "k", target_label: "The 4 Keys (STC IX)", backtested: null, proof: "" },
    ] },
  });
  const el = await mount("#/research?v=mine");
  expect(el.querySelector(".rp-work")!.textContent).toContain("Swing Trading College IX");
  expect(el.querySelector(".rp-work")!.textContent).toContain("Matches the book");
  expect([...el.querySelectorAll(".rp-day h3")].map(d => d.textContent)).toEqual(["26 Oct 2026", "21 Oct 2026"]);
  expect(el.textContent).toContain("Exit differs");
});

it("Claude's work lists platform deploys with the backtested count", async () => {
  const calls = api({
    "GET /api/app/research/me": asha,
    "GET /api/app/research/timeline": { total: 1, page: 1, size: 30, pages: 1, items: [
      { kind: "platform", at: "2026-10-26T10:58:00Z", who: "Platform", actor_id: null, action: "work_timeline", detail: "26 Oct 16:28", text: "Deploy: MAE/MFE shared formula", ref: null, target_type: null, target_key: "x", target_label: null, backtested: 587, proof: "aeb9905" },
    ] },
  });
  const el = await mount("#/research?v=claude");
  expect(calls.some(c => c.url.includes("kind=platform"))).toBe(true);
  expect(el.querySelector(".rp-claude")!.textContent).toContain("587");
  expect(el.querySelector(".rp-claude")!.textContent).toContain("Deploy: MAE/MFE shared formula");
});

const inventory = {
  schema: 1, generated_at: "2026-11-05T15:00:00+05:30",
  listing: { file: "inventory-1105.tsv", date: "2026-11-05T13:59:18+05:30", root: "\\\\192.168.4.50\\research", files: 5, bytes: 1500, folders: 4,
    folders_method: "folders listed by the same find run", top_folders: [], duplicate_copies: 1, unique_files: 4 },
  compare: { base: "inventory.tsv", base_date: "2026-11-02T10:00:00+05:30", base_files: 4, base_bytes: 1000, added: 2, removed: 1, size_changed: 0, added_bytes: 600, removed_bytes: 100, added_sample: [], removed_sample: [], changed_sample: [] },
  types: [
    { id: "book", label: "Books and other documents", group: "Reading", rule: "pdf epub", files: 3, bytes: 1000 },
    { id: "code_ts", label: "TradeStation EasyLanguage", group: "Platform code", rule: ".eld .ela", files: 2, bytes: 500 },
  ],
  kinds: [{ kind: "author", label: "Author (person)", sources: 1, files: 3, bytes: 1000, titles: 2 }, { kind: "company", label: "Company or vendor", sources: 1, files: 2, bytes: 500, titles: 1 }],
  sources: [
    { id: "author:a|cohen", kind: "author", name: "A. W. Cohen", aliases: ["A.W.Cohen"], files: 3, bytes: 1000, titles: 2, types: { book: 3 }, opened: 2, decided: 3, strategies: 4, backtested: 3, held: 1, unreviewed: 0 },
    { id: "company:omegaresearch", kind: "company", name: "=Omega Research", aliases: [], files: 2, bytes: 500, titles: 1, types: { code_ts: 2 }, opened: 0, decided: 2, strategies: 0, backtested: 0, held: 0, unreviewed: 0 },
  ],
  claude: {
    files: { total: 5 },
    batches: [{ id: "batch-h", label: "Batch H: S&C", date: "2026-11-02", records: 10, files: 3, opened: 2, title: 1, stated: 0, folder_files: 0, folder_rows: 0, paths_not_found: 0, record_files: ["authors/batch-h/H1.tsv"] }],
    ocr: [{ file: "authors/batch-h3/OCR.tsv", methods: 7, date: "2026-11-05" }],
    unmatched: { authors: ["Nobody"], strategies: 1, backtested: 1, held: 0, unreviewed: 0 },
    as_of: "2026-11-05T07:01:46+00:00", run: "int-9759952f", strategies: 5, backtested: 4, held: 1, unreviewed: 0, reasons: [{ reason: "Needs intraday data", count: 1 }],
  },
  rules: { types: "First matching rule wins.", sources: ["Author - Title names a person."], claude: ["Opened = the record says it was read."] },
};

async function settle(n = 12) { for (let i = 0; i < n; i++) await act(async () => { await new Promise(r => setTimeout(r, 0)); }); }
/** The breakdown is a lazy chunk: wait (up to 5 s) until its first section has rendered. */
async function breakdown(el: HTMLElement) {
  for (let i = 0; i < 250 && !el.querySelector("[data-sb-matrix]"); i++) await act(async () => { await new Promise(r => setTimeout(r, 20)); });
  await settle();
  return el.querySelector("[data-share-breakdown]")!;
}
const click = async (el: Element | null | undefined) => { expect(el).toBeTruthy(); await act(async () => { el!.dispatchEvent(new MouseEvent("click", { bubbles: true })); }); await settle(); };
const byText = (root: ParentNode, sel: string, text: string) => [...root.querySelectorAll(sel)].find(e => e.textContent?.includes(text));

it("admin sees the research share as one breakdown: files to resources, no contradicting old numbers", async () => {
  const calls = api({ "GET /api/app/research/me": { employee: null, admin: true, ready: true }, "GET /api/app/research/share": inventory, ...vizRoutes });
  const el = await mount("#/research?v=share");
  await breakdown(el);
  expect(calls.some(c => c.url.endsWith("/share"))).toBe(true);
  expect([...el.querySelectorAll(".rp-bar nav a")].map(a => a.textContent)).toContain("Research share");
  expect(el.querySelector(".rp-stats")!.textContent).toContain("Files");
  expect(el.querySelector(".rp-check.bad")).toBeNull();
  // removed: the file-level author/source tallies, the files-opened tally and the ledger-entry panel (they contradicted the resource count)
  for (const gone of ["files opened", "Named authors (people)", "Unnamed sources", "Author (person)", "ledger entries are decided", "between", "estimate"]) expect(el.textContent).not.toContain(gone);
  expect(el.textContent).not.toMatch(/\b(3,884|10,860|4,332|2,475|2,686|1,780|14,425|14,896)\b/); // Q534: the contradicting figures never reappear on the share tab
  expect(el.querySelector(".rp-sources, .rp-pie, .rp-st")).toBeNull();
  const b = el.querySelector("[data-share-breakdown]")!;
  expect(b.querySelector("[data-counts-as-of]")!.textContent).toContain("int-test");
  expect(b.querySelector("[data-counts-as-of]")!.textContent).toContain("count_files.py");
  const fall = [...b.querySelectorAll(".sb-fall-row")].map(r => r.textContent);
  expect(fall[0]).toContain("6"); expect(fall[1]).toContain("−1"); expect(fall[3]).toContain("−1"); expect(fall[4]).toContain("=4");
  expect(fall[5]).toContain("4 files → 3 resources");
  expect(b.querySelectorAll(".sb-band").length).toBe(3);   // Book→converted, Article→no rule, Non-convertible→no status
  expect(b.querySelector(".sb-funnel .rp-check.ok")).toBeTruthy();
  await click(byText(b, ".sb-node", "Converted (live backtest)"));
  const list = b.querySelector("[data-sb-list]")!;
  expect(list.querySelectorAll("tbody tr").length).toBe(1);
  expect(list.textContent).toContain("Books/Cohen - PF");
  expect(list.querySelector(".rp-check.bad")).toBeNull();
});

it("research share explorer: any folder's files, as Explorer counts them, and how they reduce", async () => {
  api({ "GET /api/app/research/me": { employee: null, admin: true, ready: true }, "GET /api/app/research/share": inventory, ...vizRoutes });
  const el = await mount("#/research?v=share");
  await breakdown(el);
  const ex = el.querySelector("[data-sb-explorer]")!;
  expect(ex.querySelector(".sb-kpis")!.textContent).toContain("6");
  await click(byText(ex, ".sb-tname", "Books"));
  const kp = [...ex.querySelectorAll(".sb-kpis b")].map(x => x.textContent);
  expect(kp).toEqual(["5", "2"]);
  expect(ex.querySelector(".sb-sent")!.textContent).toContain("4 PDF = 2 parts of 1 resource + 1 that is a resource + 1 duplicate copy");
  expect(ex.querySelector(".sb-legend")!.textContent).toContain("2 resources");
  expect([...ex.querySelectorAll(".rp-check.ok")].some(c => c.textContent?.includes("Recounted in your browser"))).toBe(true);
  expect(location.hash).toContain("f=Books");
  await click(byText(ex, ".sb-copies button", "duplicate"));
  expect(ex.querySelector(".sb-copies")!.textContent).toContain("same name and size as files in Books");
  await click(byText(ex, ".sb-subs button", "Cohen - PF"));
  expect([...ex.querySelectorAll(".sb-kpis b")].map(x => x.textContent)).toEqual(["2", "2"]);
  await click(byText(ex, "button", "List the 1 resource"));
  expect(ex.querySelector("[data-sb-list]")!.textContent).toContain("A. W. Cohen");
  const paste = ex.querySelector<HTMLInputElement>(".sb-paste input")!;
  await act(async () => type(paste, "\\\\192.168.4.50\\research\\books\\copies"));
  await act(async () => ex.querySelector<HTMLFormElement>(".sb-paste")!.requestSubmit()); await settle();
  expect([...ex.querySelectorAll(".sb-kpis b")].map(x => x.textContent)).toEqual(["1", "1"]);
  expect(ex.querySelector(".sb-legend")!.textContent).toContain("Duplicate copies 1");
});

it("research share matrix and authors: every number opens its list", async () => {
  api({ "GET /api/app/research/me": { employee: null, admin: true, ready: true }, "GET /api/app/research/share": inventory, ...vizRoutes });
  const el = await mount("#/research?v=share");
  await breakdown(el);
  const m = el.querySelector("[data-sb-matrix]")!;
  expect(m.querySelector(".rp-check.ok")).toBeTruthy();
  await click(m.querySelector("tbody tr:nth-child(5) td:nth-child(3) button"));   // no testable rule x Article
  expect(m.querySelector("[data-sb-list]")!.textContent).toContain("Books/a.pdf");
  await click(byText(m, "button", "how decided"));
  await click(byText(m, ".sb-subrow", "title/path")!.querySelector("td:nth-child(3) button"));
  expect(m.querySelector("[data-sb-list] tbody")!.textContent).toContain("Books/a.pdf");
  // catalogue-book matches: the lower-confidence ones open as a list and carry the flag
  expect(m.querySelector(".sb-catline")!.textContent).toContain("1 resources hold one");
  await click(byText(m, ".sb-catline button", "lower confidence"));
  const low = m.querySelector("[data-sb-list]")!;
  expect(low.querySelectorAll("tbody tr").length).toBe(1);
  expect(low.querySelector(".sb-cat")!.textContent).toContain("catalogue book abc · found by name search");
  expect(low.querySelector(".sb-low")!.textContent).toBe("lower-confidence match");
  expect(low.querySelector(".rp-check.bad")).toBeNull();
  const au = el.querySelector("[data-sb-authors]")!;
  expect(au.querySelector(".rp-check.ok")).toBeTruthy();
  await click(byText(au, ".sb-src button", "x.zip"));
  const rows = au.querySelectorAll("[data-sb-list] tbody tr");
  expect(rows.length).toBe(1); expect(rows[0].textContent).toContain("x.zip");
});

it("an employee does not see the research share tab or its data", async () => {
  const calls = api({ "GET /api/app/research/me": asha, "GET /api/app/research/summary": { totals: {}, team: { verdicts: {} } }, "GET /api/app/research/browse": { items: [] } });
  const el = await mount("#/research?v=share");
  expect([...el.querySelectorAll(".rp-bar nav a")].map(a => a.textContent)).not.toContain("Research share");
  expect(calls.some(c => c.url.includes("/share"))).toBe(false);
  expect(el.querySelector(".rp-share")).toBeNull();
});
