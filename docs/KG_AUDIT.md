# Knowledge Graph: Phase 0 audit (read-only)

Date: 2 Dec 2026. Branch `claude/kg-1202` (from `Manan` 0e8aced3). Scope: Phase 0 of the KG and Discovery Layer brief only. Nothing was written except this file. No DB writes, container restarts, engine runs or backtests were made. The only live calls were `docker ps`, `docker inspect`, read-only `psql` SELECTs and `/healthz`.

Code paths are relative to the repo root (`Context/guru/...`). Runtime paths are absolute.

**Snapshot used for the counts.** The live site serves:
- `/home/server/.cache/strategy-vault-webapp/frontend-data/library-progress.json` (`as_of` 2026-12-02T04:56Z, installed 10:30 IST);
- the engine capture set `live-captures/current` → `sets/int-1202f-7aca5a7c-9d1b0100` (`STAMP.json`: release `int-1202f`, 242 bodies);
- its source run `claude-continuation-20261020/snapshot-refresh/runs/int-1202f/` (`catalogue-definitions.json`, `captures/<capture_id>/{summary,readiness}.json`, `CAPTURE-MANIFEST.json`).

These are generated files outside Git and must stay there.

| Live count (library-progress.json `counts`) | Value |
|---|---|
| catalogue_profiles (author/collection cards) | 253 |
| catalogue_books | 929 |
| registered_variants (engine definitions) | 5,900 |
| strategies_found (methods, **current regrouped** `book:family`) | 4,332 |
| methods with ≥1 measured result | 2,475 |
| variants with ≥1 measured result | 3,590 (India 2,920, US 3,371) |
| measured_evidence_rows (variant × context) | 47,197 (India 19,150, US 28,047) |
| identified_authors (named people registry) | 77 |

The figures of 3,715 methods (old grouping) and 2,201 with a result come from the independent audit. They are not reproducible from the live file, which already carries the 4,332 regrouping. **The method count depends on display grouping. The variant count does not.**

---

## 1. Entities: source of truth, key and how to enumerate

There is no entity database. Gurus, books, strategies, rules and results live in compiled Rust, TypeScript catalogue files and generated JSON. Postgres holds only accounts, notes and research-team verdicts (§6).

| Brief entity | Source of truth | Stable key | Enumerate via |
|---|---|---|---|
| **Guru / Collection** | `frontend/react/src/catalogue/authors/<id>.ts` (one file per card, 253). Loaded by `catalogue/author-files.ts:17-19`, exposed as `LIB` (`compat/catalogue.js:4`). | `author.id`, e.g. `connors`, `lwilliams`, `kaufman`, `scart` ("Stocks & Commodities authors") | `library-progress.json` → `authors[]` (253), or the `.ts` files |
| Guru vs Collection flag | `profile.kind` in the same file: `person` 147, `collection` 24, `organization` 2, `organisation` 1 (spelling inconsistent); **79 cards have no profile** | n/a | same |
| Named people (co-authors) | `library-progress.json` → `author_identity_registry` (77 canonical names) | name string only, no id | same |
| **Book / Course** | `author.books[]` inside the author file. Each book belongs to exactly one card (0 shared ids). | `book.id`, e.g. `stc9`, `ststw`. Unique across the 929. | `library-progress.json` → `authors[].books[]` |
| pub_year | `book.year`. **645 of 929 have an integer; 284 are null.** 529 of the 734 measured books have a year. `runtime.js:974` `BOOKCTX` overrides windows and years for some Connors books; `services/book-context.ts:2-11` is the resolver. | n/a | same |
| **Strategy (method)** | Display grouping `family_of(id)` (`backend/src/connors.rs:931-981`), then `family_split::apply` (`backend/src/family_split.rs:490`). The key is built in `frontend/react/src/services/library-progress.ts:19`. | `method_id = "<book>:<family or id>"`, e.g. `stc9:keys4`. **Changes when grouping changes** (Q526 commits: "ids, rules, notes, results unchanged"). | `library-progress.json` → `strategy_methods[]` (4,332, with `variant_ids[]`, `enabled`, `backtested`) |
| **Variant (definition)** | `StrategyDef` (`backend/src/connors.rs:703-719`), compiled from `backend/src/books/*.rs` (859 files; `build.rs` generates the list, with `books/ORDER.txt` frozen first). Served by `catalogue_json` (`main.rs:695-722`). | `StrategyDef.id`, e.g. `f1a`, `rsi2_5d`. Unique (5,900), URL `#/s/<id>`. | `runs/<release>/catalogue-definitions.json` (full JSON), or `GET /api/{in,us}/guru/{connors,ross,chande,pristine}/strategies` |
| **Rules** | `StrategyDef.rules: &[&str]`, prefixed `F\|` filter, `E\|` entry, `A\|` add / scale-in, `X\|` exit. The UI maps them at `runtime.js:1372` (`RTAG`). | none. Positional: `(<variant_id>, index)`. | int-1202d defs: E 7,140, X 6,374, F 5,142, A 449, 9 unprefixed; **199 variants have no rules** |
| **BacktestRun** | `library-progress.json` → `measured_backtests[]` (pointer and provenance only: `closed_trades`, hashes). **Metrics** are in `runs/<release>/captures/<capture_id>/summary.json` → `[{id, stats{…}}]`. The live engine serves the same bodies from `live-captures/current/bodies/*.json` (`INDEX.json` key = API URL). | `(variant_id, evidence.capture_id)`: 0 duplicates in 47,197 rows. 119 capture ids, e.g. `india-index-full-connors`, `claude-us-fut-es-full`. | join `measured_backtests` to `captures/<capture_id>/summary.json` by `id` |
| Market (India/US) | `measured_backtests[].market` ∈ {`india`,`us`}, plus `instrument` (NIFTY 50, NIFTYBANK, NIFTYMIDCAP100, `basket:nifty50:RELIANCE`, SPY, SPX, Norgate futures …). The engine region is `in`/`us`. | `market`, `market:instrument` | `library-progress.json` → `contexts[]` (121) |
| Pre/post-publication split | **Not stored.** It is computed in the browser on request (see §3). | none | none |

Further points:
- The engine's `/api/gurus` (`main.rs:2240-2249`) returns only 4 **API owners** (`connors`, `ross`, `chande`, `pristine`). `api_owner` is a routing bucket: `connors` owns 5,826 of the definitions across hundreds of authors (`guru_catalogue`, `main.rs:675-681`). It is **not** the Guru. Variant→book is `StrategyDef.book`; book→author comes only from the author files.
- Five catalogue books have no definitions. Every definition's `book` exists in the catalogue (0 orphans; checked on the int-1202d defs).
- The `group` field (chapter or section label, 2,799 distinct values), `session`, `dir`, `needs_*`, `instrument_policy`, `gate` and `claim` are attributes on the variant.

**Recommendation for the "Strategy" node: use the variant (`StrategyDef.id`) as the primary key, `strategy:<variant_id>`.**
- It is the only key that is unique, survives regrouping, owns the rules, notes, claim and gate, keys every result row, and has a page.
- Model the method as a derived grouping node `method:<book_id>:<family>` with a release-scoped `MEMBER_OF` edge. Rebuild it every pack. Never use it as a receipt or result key.
- Consequence: intra-method VARIANT_OF is deterministic (Layer A, same `family`). Layer B VARIANT_OF/REFINES is only needed across methods and books.
- Caveat: the research-portal verdicts in Postgres are keyed by method (`<author>::<book>:<family>`, e.g. `stc9::stc9:busted`, from `frontend-data/research-progress.json → strategies[].key`). They orphan when grouping changes; `webapp/auth/src/research.mjs:255` already shows "No longer on the site".

Proposed node ids (Phase 1 to confirm): `guru:<author_id>`, `book:<book_id>`, `strategy:<variant_id>`, `method:<book_id>:<family>`, `rule:<variant_id>#<n>` (kind F/E/A/X), `run:<variant_id>@<capture_id>`, `market:india|us`, `instrument:<market>:<ticker>`.

## 2. Text available for G4 verbatim grounding

| Text | Where | Coverage | Notes |
|---|---|---|---|
| Rule lines (plain-language restatement of book rules) | `StrategyDef.rules` → catalogue JSON | 5,692 of 5,891 variants (int-1202d defs) | Written by the team, **not book quotes**. Grounding against them proves "the vault says", not "the book says". |
| Coding notes | `StrategyDef.notes` → catalogue `notes`; also `research-progress.json → strategies[].coding_notes` (3,919 of 4,332) | 5,417 non-empty (int-1202d) | Often cite pages, e.g. "Session 8 pp.10–12". 4,493 variants have a page-style citation in rules or notes. |
| Verifier notes | `backend/src/gate.rs`: `struct G {id, verdict, reason, book, ours, …}` (`gate.rs:7`, about 4,048 entries, lookup `gate.rs:4130`) → catalogue `gate` | 3,950 variants have a gate row | `book` = printed figures with page and table; `ours` = our reproduction; `reason` = lane and decision log. |
| Held/admission reasons | `instrument_policy.rs` (`held_reason` :1523, `metadata_json` :1688), `readiness.rs` (`structural_issue` :739) | per variant | Policy text, not source text. |
| Book-reported figures | `StrategyDef.claim {trades, win, avg, hold, period}` (`connors.rs:694-701`) | 1,618 variants | Strings as printed. Keep separate from simulated results. |
| Book summaries | `frontend-data/book-summaries.json` (838 books) and author-file `blurb` | 838 / 922 | Paraphrases "in our own words" from publisher pages. **Not verbatim book text.** |
| Author profiles | `profile.summary` in the author files, with cited public URLs | 174 | Public-source paraphrase. |
| Source and evidence docs | `library/*` (118 files; 29 .md, e.g. `library/connors/VERIFICATION-STATUS.md`), `frontend-data/book-categories.json` (evidence paths) | partial | In git; summaries only. |
| Team notes | Postgres `research_notes` (`body`), `vault_notes` | 31 strategy notes | Human notes, not sources. |
| **Book PDFs** | `/home/server/.cache/strategy-vault-webapp/books` (8.5 GB). Index: `book-index.json` (2,365 files: 1,897 pdf, 394 doc, 69 djvu, 3 docx, 2 epub; sha256 per file). Mounted read-only into auth (`compose.yaml` auth volumes) and streamed as `/api/app/books/files/…`. | about 188 author folders | **No extracted-text corpus exists.** `pdftotext` is installed. Scanned PDFs, djvu and doc need OCR. Ad-hoc page images and OCR exist only for 14 conversion jobs (`claude-continuation-20261020/jobs/*.convert/{pages,ocr}`). `research-share-library.json` reports the original research share as `inactive_research_mount_unavailable`. |

Implication for G4: the brief's "verbatim_quote from the source" can only be checked against book text if a **read-only text extraction cache** is built outside git: one file per `book-index` sha256, page-addressed, with OCR flagged. Until then, receipts can ground only against the vault's own text (rules, notes, gate). That must be labelled `evidence_type` / `source_ref` = vault text, not book. Page citations exist only as free text inside notes and gate reasons. No structured `(book, page)` field exists.

## 3. Metrics, verdicts, decay

Metrics are computed in `backend/src/main.rs` `stats()` (:484-620) and captured per context in `summary.json → stats`:

| Brief | Real key | Notes |
|---|---|---|
| sharpe | `stats.sharpe` (:534, daily, √252, rf 0) | also `gross_sharpe`, `sortino` |
| cagr | `stats.cagr` (:532) | fraction; `bh_cagr` = buy and hold |
| max_dd | `stats.max_dd` (:536) | negative fraction; `max_dd_days` |
| win_rate | `stats.win_rate` (:545) | fraction |
| trades | `stats.trades` (:544) | `measured_backtests[].evidence.closed_trades` also has it |
| (holding) | `stats.avg_bars` (:561), `avg_hold_days` | per context |
| (significance) | `stats.t_stat` (:559) | |

These keys appear in all 45 stat fields where a row has `stats`. Some rows are `blocked`, carrying `readiness` but no stats, and Pristine and unit-exposure reports have their own report shapes. All captures use `cost=0, slippage=0` except 2 rows. The figures are simulated on the stated instrument, not book reproduction (`measured_backtests[].qualification`).

**Verdicts.** SIGNIFICANT / THIN DATA / NO EDGE **exist only as a client-side label**: `runtime.js:1287` `verdictOf` gives `trades < 30` → THIN DATA, else `t_stat ≥ 2` → SIGNIFICANT, else NO EDGE. Legend at `runtime.js:1538`; "Significant" tab at `:1273`. The label is not stored and is per (variant, context), not per strategy. Three other "verdict" vocabularies exist and must not be conflated with it:
- catalogue gate verdict `unverified` / `withheld` / `table_compared` (source-vs-ours comparison, `main.rs:719`);
- catalogue status `live` / `needs_data` / `not_testable`; book progress `BACKTESTED` / `IN PROGRESS` / `NOT BACKTESTED`;
- research-team verdicts in Postgres `research_verdicts.verdict` (`matches` 22, `unclear` 9, `mismatch` 1, implicit `not_checked`).

**HoldingBucket.** It matches an existing rule exactly: `runtime.js:1288-1289` `holdOf` (≤5 / 6–20 / >20 bars by `avg_bars`). It is per context.

**Pre/post-publication decay: not stored anywhere.** The "Still working?" tab and the Before/After book period toggle (`runtime.js:1263-1270`, `:976-981`, `:1881-1887`) call the engine live with `from = <PUB>-01-01`. Captures are full-history: 75 of 121 contexts have no window, and the rest are fixed book windows. A stored `post_pub_decay` would need new engine summary runs per (owner × context × distinct pub_year window). That is a corpus-scale backtest, needing the user's approval and the heavy lane. It is only possible for the 645 books with a year.

**Brief terms with no real counterpart:** `post_pub_decay` (not computed); `verdict` as a stored field (UI-only); Concept hubs "Volatility Compression" and "Post-Pub Decay" (no tag); Strategy Styles taxonomy (none, §4); `pub_year` for 284 books (null); `Market: US` as one context (it is 70+ instruments); "Guru" as engine owner (no; §1).

## 4. Layer A feasibility

**USES_PRIMITIVE from Rust code: only partly deterministic.**
- Rules run inside per-book `run(id, …)` `match` arms. Example: `books/mkits.rs:474+` calls `stoch`, `sma`, `macd`, `ema`, `ci`, `sar`. These are dispatched by the `books!` macro (`books/mod.rs:12-42`).
- A `syn` (or tree-sitter) pass over literal match arms could map id → called functions. **Only 3,571 of 5,891 ids appear as literal match-arm strings.** The rest are generated: parameter grids, prefixes, `format!`, shared helpers and closures.
- Indicator functions are re-implemented per book with differing names: 37 `rsi` implementations; `hhv`/`highest`; `ema`/`ema0`/`ema_ms`/`ema_first`. An alias table (G5) is needed either way.
- Recommended deterministic source: a **closed-lexicon parse of the `F|E|A|X` rule lines**. The receipt is the rule line itself. Use the code-call pass only as a cross-check. A crude 20-term lexicon already hits 2,341 of 5,891 variants; the 199 rule-less variants get no edge.
- Concept "Scale-In" is exact: any `A|` line (449 lines).

**Holding period: yes**, from `stats.avg_bars` per run, with the existing `holdOf` thresholds. Strategy-level HOLDS_FOR needs an aggregation rule, e.g. a designated primary context or the median over contexts.

**Direction: yes**, from the declared catalogue `dir`. Values to normalise: `Long/Short` 3,568, `Long` 1,947, `Short` 364, plus 6 rare spellings (`Long (short mirror)`, `Short vol`, `Long or Short`, `Both`, `Short/Long`). Trade-level `Trade.dir` (`connors.rs:518`) is only in `/run` responses. Captures hold no trade lists, so deriving direction from trades would need per-variant runs.

**Style (mean reversion, breakout…): no existing taxonomy.**
- `group` is 2,799 free-text chapter labels.
- `book-categories.json` has only `rule_based` / `psychology` / `money_management` (371 books).
- A deterministic style needs a new closed keyword rule set over name, group and rules, with an "unclassified" bucket. Otherwise it becomes Layer B (receipt-backed).

## 5. Frontend

- **Routing.** Hash routes in `src/app/routes.ts:17-44` (`#/`, `#/strategies`, `#/saved`, `#/guru/<id>`, `#/s/<id>`, `#/o/<id>`, `#/source/<id>`). There is **no book route**: a book is `#/guru/<author>?view=grid&book=<book_id>` (`runtime.js:1998`).
- **Custom pages.** Registered in `src/app/custom-pages.ts:10-12` (Research is the example). `App.tsx:125-130` matches `resolveRoute(hash).path`, so `#/graph?focus=<id>` resolves to `/graph`. A custom page skips `VaultRuntime.bootstrap`: it "brings its own data" and does not load the roughly 112 MB library.
- **Nav bar.** `src/components/AppHeader.tsx:36-73`: Guru's, All strategies, Saved, then the custom pages (`:63-69`, `showInNavigation`), then the disabled "YT Strategies soon".
  - A `{path:"/graph", label:"Graph", showInNavigation:true}` registration places the tab after Research and before YT Strategies. No header rewrite is needed.
  - Note that the brief's `/graph` is in practice `#/graph`.
- **"View in Graph" hook.** Author, book and strategy pages are HTML strings from `compat/runtime.js`: author or book crumbs at `:1780`, strategy crumbs at `:1998`, withheld page at `:1902`. `ResearchMarkup` supports `data-react-slot` placeholders (`components/ResearchMarkup.tsx:48-54`). The smallest hook is one slot or anchor added to those crumb strings. That is an edit to runtime.js, so it needs the lead's sign-off.
- **Theme.** Tokens are CSS custom properties in `src/styles.css`: base `:2-3`, `:151`, `:263`; per theme `:264-270`, `:437-440`, `:607-613`.
  - Tokens: `--bg --panel --card --ink --ink2 --ink3 --steel --rule --blue --blue-soft --chart --bh --green --red --thead --hover`.
  - Nine themes are listed at `AppHeader.tsx:6-16`. `midnight` is the only dark theme (`color-scheme:dark`, `:613`).
  - The switcher calls `VaultRuntime.changeTheme` → `runtime.js:2356` `setTheme`, which sets `html[data-theme]` (steel = no attribute) and saves to account settings.
  - A canvas should read the tokens with `getComputedStyle`, as `runtime.js` `cv()` does at `:970`.
- **Libraries.** `package.json`: react 19.3, react-dom, html-react-parser, lenis. There are **no chart or 3D npm dependencies**. Globals are loaded by `index.html`: `vendor/lightweight-charts-4.2.0.js` and `vendor/motion-12.js`. `vendor/three-0.149.min.js` (608 KB) is vendored but used only by the historical `frontend/book-masterworks.html`; the React app does not use it.
- **Bundle.** There is a single Vite chunk; the deployed `assets/index-BnWz0AWS.js` is 1.59 MB, already over `chunkSizeWarningLimit: 750` (`vite.config.ts:48`). There is no code splitting today. The 3D view should be a lazy `import()` chunk (or a lazy `<script>` of the vendored three), and the graph pack should be fetched on demand from `/data/`. That route is static, session-gated and revalidated (`webapp/gateway/src/policy.rs:44`).

## 6. Postgres and where the graph should live

`vault` DB (`webapp/db/001-app.sql`, `002-research.sql`, applied by `webapp/auth/src/bootstrap.mjs:9`, plus better-auth tables):

| Table | PK | Purpose |
|---|---|---|
| `user`, `session`, `account`, `verification` | better-auth ids | auth |
| `vault_settings` | `user_id` | theme, lastView |
| `vault_notes` / `vault_note_history` | `note_key` / `id` | engine-side notes |
| `vault_annotations` | `entity_key` | empty |
| `vault_audit` | `id` | audit |
| `research_notes` / `research_note_history` | `id` (bigserial); target `(target_type ∈ strategy/book/author/general, target_key)` | team notes |
| `research_verdicts` / `research_verdict_history` | `strategy_key` (method key) / `id` | team rule checks |
| `research_platform_events` | `event_key` | timeline (627 rows) |
| `research_employees` | `id` | PIN users |

There are **no tables for gurus, books, strategies, rules or results**, so no foreign key from `kg_*` to an existing PK is possible. The container is limited to 0.5 CPU and 512 MB (`compose.yaml`).

**Recommendation: a generated file pack is the graph. That is not a parallel database, because it is derived and reproducible like library-progress.json.**
- Location: `frontend-data/kg/<release>/` (nodes.jsonl, edges.jsonl, quarantine.jsonl, MANIFEST.json with input sha256s: catalogue-definitions, library-progress, CAPTURE-MANIFEST, ONTOLOGY). It is outside git, served at `/data/kg/…` and pinned to the capture release, which is what G8 needs.
- Postgres would get **at most one** small additive table: human review state for Layer B receipts (`kg_review(edge_key text PK, status, actor, at)`, text keys, like `research_verdicts`). It is optional and needs the user's choice.
- `KG_SCHEMA.sql` in Phase 1 should therefore describe the pack's record contract, plus that optional table.

## 7. Mismatches and open questions

Mismatches between the brief and the codebase:
1. "DB tables and PKs for Gurus/Books/Strategies/Rules/BacktestRuns": none exist. The sources are Rust, TypeScript and generated JSON (§1).
2. "2,686 books" is wrong. The site has 929 catalogue books; `research-progress.json` lists 5,009 share source units, not distinct books.
3. "Strategy" is ambiguous: 4,332 methods (in flux), 3,715 under the old grouping, or 5,900 variants.
4. Verdicts are a UI label, not data. Post-publication metrics are not stored. "Rules" are team restatements, not verbatim book text.
5. pub_year is missing for 284 books, and `year` may be an edition year (e.g. Chande 1997 "supplied partial edition"). G6 chronology is unreliable there.
6. "India/Nifty 50, US" markets are 121 instrument contexts. AGENTS.md forbids treating an index as a stock universe, so TESTED_IN must carry the instrument, not just the market.
7. The 3D library is not in the React build: only the vendored three r149. There is no 2D graph library.
8. `/graph` is `#/graph`. The book page is not a route.
9. The deployed `library-progress.json` carries `approved:false`, `live:false` and `release.status: LOCAL_PRIVATE_NOT_DEPLOYED` (copied from the candidate), although it is installed. Unverified what the lead intends these flags to mean.

Questions for the user before Phase 1:
1. **Strategy node**: confirm variant id as PK, with method as a derived grouping. Should the pack follow whichever grouping is live (3,715 after the revert)?
2. **Grounding target**: may we build a read-only, out-of-git text extraction cache of the book PDFs (pdftotext, OCR flagged) for G4? Or should Layer B receipts ground only against vault text (rules, notes, gate) and say so?
3. **Verdict**: adopt the UI rule (`trades<30` → THIN DATA, `t≥2` → SIGNIFICANT, else NO EDGE) per (variant, context)? Which context(s) decide a strategy-level verdict?
4. **Post-pub decay**: approve new windowed engine runs (heavy lane, bounded) for books with a year, or drop TESTED_IN.post_pub_decay and the Concept Diff pre/post panel for now?
5. **Style galaxy**: a deterministic keyword taxonomy (closed list plus "unclassified"), or Layer B with receipts?
6. **Storage**: file pack under `frontend-data/kg/` (recommended), plus the optional `kg_review` table in Postgres or not?
7. **Missing years**: leave 284 books undated (excluded from chronology gates), or research years, which would be a catalogue change for the lead?
8. **Frontend edits**: allow a small runtime.js crumb edit for "View in Graph", and adding a lazy 3D dependency (vendored three r149 vs an npm package)?
9. **Guru galaxy**: group by catalogue card (`author.id`, 253, including collections like `scart`) or by the 77 named-people registry?
