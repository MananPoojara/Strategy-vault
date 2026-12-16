# KG architecture (Phase 1)

Companion files: `ONTOLOGY.json` (closed vocabulary, verdict and holding rules, gate parameters), `KG_SCHEMA.md` (pack record contract), `../KG_AUDIT.md` (Phase 0 facts).

User decisions of 2 Dec 2026 applied here:
1. Strategy = variant.
2. Receipts are `vault_text` now; `book_pdf` is schema-ready.
3. The site's verdict rule, per run.
4. No decay yet.
5. Keyword styles first.
6. File pack only.
7. Undated books are excluded from chronology checks and queued.
8. Lazy 3D.
9. All 253 cards are galaxies.

Counts are measured on the live inputs (`frontend-data/library-progress.json`, `runs/int-1202f/catalogue-definitions.json`, `runs/int-1202f/captures/*/summary.json`) unless marked **estimate**.

## 1. Dataflow

```
inputs (read-only, outside git)                      builder (Context/guru/tools/graph_pipeline/, via authors/heavy)
  runs/<release>/catalogue-definitions.json  ─┐
  frontend-data/library-progress.json         ├─► build_layer_a.py ──► nodes + Layer A edges ─┐
  runs/<release>/captures/*/summary.json      │                                               │
  catalogue/authors/*.ts (git)                │                                               ▼
  docs/kg/ONTOLOGY.json (git)                ─┘   layer_b_prepare.py ──► requests.jsonl (cached prefix + pairs)
                                                     │ (batch API, outside the build; responses.jsonl kept with the pack inputs)
                                                     ▼
                                                  layer_b_ingest.py ──► Layer B candidate edges
                                                     ▼
                                                  verify_graph.py  G0…G8 ──► pass: write pack + promote CURRENT
                                                                            └─ fail: pack kept, not promoted; GATES.json says why
pack  frontend-data/kg/<pack_id>/{MANIFEST,nodes,edges,quarantine,years-queue,GATES}.json[l] + ui/
  ├─► /graph UI   (#/graph, lazy chunk; reads /data/kg/<CURRENT>/ui/*)
  └─► read-only MCP (Phase 4; reads the same pack files)
```

Rules for the pipeline:
- **No engine calls, no Postgres, no network during the build.** Layer B requests are sent by a separate, explicit step.
- Builds run through `authors/heavy`. Peak memory is about 1.5 GB **(estimate**: the Phase 1 measurement script loaded library-progress plus all 119 capture summaries under a 3 GB cap and finished).
- Code location: `Context/guru/tools/graph_pipeline/`. It is a Phase 2 deliverable; nothing is written there in Phase 1.

## 2. Layer A builder (deterministic, 0 LLM tokens)

| Step | Records | Full corpus (measured) | Notes |
|---|---|---|---|
| Author cards → `guru`/`collection` | `ONTOLOGY.guru_kind_rule` | 253 cards: 147 person, 24 collection, 3 organization (2 spelled `organization`, 1 `organisation`, normalised), 79 unprofiled | Every card is a galaxy. Collections and organizations are styled as collections. The 79 unprofiled cards stay `guru` with `profile_kind:"unprofiled"` and a review-only `kind_hint`. |
| Books, `AUTHORED` | `authors[].books[]` | 929 books; 645 with an integer year, 284 undated → `years-queue.jsonl` | `year_status: missing` for the 284 |
| Strategies, `PUBLISHED_IN`, `MEMBER_OF`, `method` | catalogue + `strategy_methods` | 5,900 strategies; 4,332 methods (live grouping; the reverted grouping will be whatever is live at build time) | `method` carries `grouping_release` |
| Rules, `HAS_RULE` | `rules[]` | 19,141 lines: E 7,156, X 6,385, F 5,142, A 449, unprefixed 9 | 199 strategies (int-1202d count) have no rule lines |
| `USES_PRIMITIVE` | ONTOLOGY `primitives` alias seed on rule lines | **seed**: 5,833 edges on 3,533 strategies (60%) | top: sma 924, calendar 486, rsi 477, donchian 374, atr 365 |
| `HAS_CONCEPT` | concept patterns; `scale_in` = any `A\|` line | seed: scale_in 335, stop_loss 2,250, trailing_stop 384, profit_target 460, limit_entry 511, time_exit 254, volatility_compression 114 | the `stop_loss` and `profit_target` patterns are broad; tuned in the pilot |
| `HAS_STYLE` (Layer A) | style patterns on `E\|` lines + name | seed: 3,260 of 5,900 tagged (55%); 2,640 unclassified → Layer B | multi-label |
| `TRADES_DIRECTION` | `direction_map` | Long/Short 3,575, Long 1,949, Short 364, other 12 (3 `Short vol` → unknown) | declared direction; trade-level direction is not in the captures |
| `run`, `HAS_RUN`, `RUN_ON`, `INSTRUMENT_IN` | `measured_backtests` ⋈ `captures/<capture_id>/summary.json[id].stats` | 47,197 runs, 0 without stats; 56 instruments; 2 markets | stats subset copied verbatim |
| `HAS_VERDICT` | `ONTOLOGY.verdict` (`runtime.js:1287`) | SIGNIFICANT 8,858; NO EDGE 29,740; THIN DATA 8,599 | 462 runs have `t_stat` null, all with trades < 30, so THIN DATA. No run has null trades. |
| `HOLDS_FOR` | `ONTOLOGY.holding_bucket` (`runtime.js:1288`) | le5 14,605; 6to20 16,624; gt20 15,968; unknown 0 | `avg_bars` null never occurs today |
| `TESTED_IN` (strategy → market) | `ONTOLOGY.market_rollup` | India 2,920 strategies (rollup SIGNIFICANT 1,466 / NO EDGE 1,136 / THIN 318); US 3,371 (1,717 / 1,400 / 254) | `post_pub_decay: {"status":"not_computed"}` |

**Verdict.** The rule is applied per run, i.e. per (variant, capture context = instrument and settings), never per market. It matches the JS precedence exactly:
1. `trades < 30` → THIN DATA (JS `null < 30` is true; a missing key is not thin).
2. Otherwise `t_stat >= 2` → SIGNIFICANT (`null`/missing → false).
3. Otherwise NO EDGE.

**Market rollup.** It is defined for filtering only:
- SIGNIFICANT if any run in that market is SIGNIFICANT;
- otherwise NO EDGE if any run is NO EDGE;
- otherwise THIN DATA.

It also carries `verdict_counts` and `runs`, so the UI can show "3 of 11 runs significant". The run-level verdicts remain the evidence.

**Text-backed Layer A edges** carry a `vault_text` receipt pointing at `/rules/<n>`. That gives Layer A the same receipt drawer as Layer B. G4 checks these receipts too.

## 3. Layer B (batched LLM, receipt-first)

**Scope.**
- VARIANT_OF and REFINES, across methods only. Same-method siblings are already linked through `MEMBER_OF`.
- SHARES_MECHANISM and CONTRADICTS.
- FAILS_UNDER and REGIME_DEPENDENT, only when stated in the text. Drawdown-period proof is deferred, because it needs trade data that the captures do not hold.
- HAS_STYLE, only for strategies that Layer A leaves unclassified.

**Candidate generation (deterministic):**
- Pairs of strategies in different methods whose primitive sets have Jaccard ≥ 0.5 and that share a Layer A style (or are both unclassified).
- Deduplicated to one representative pair per method pair. The representative is the method's lowest catalogue-order variant.
- Capped at the k = 5 nearest methods per method.
- Book pairs come from books sharing ≥ 2 primitives.
- The LLM never chooses whom to compare.

**Request shape:**
- Static prefix, byte-identical across all requests: ONTOLOGY Layer B subset + extraction rules + the output JSON Schema. Its sha256 is recorded as `edge.model.prompt_prefix_sha256`, and the prefix is marked for prompt caching.
- Variable suffix: the two records' vault text, each line labelled with its `field_path` (`/rules/2`, `/notes`, `/gate/note`, `/gate/book`, `/claim/...`), plus `pub_year`.
- One request per pair, as a JSONL line `{custom_id, params}`, suitable for a batch API.
- Output, one JSON object: `{"custom_id", "edges":[{"type","from","to","evidence_type","receipts":[{"source_ref_id","field_path","verbatim_quote"}]}], "abstain": bool, "abstain_reason"}`.
- Abstaining is a valid answer, and the prompt asks for it when unsure.

**Ingest:**
- Responses become candidate edges with `status: review_flagged` until G4 passes.
- An `explicit` receipt with a verified quote → `verified`.
- An `inferred` receipt → `review_flagged`, even when the quote verifies. Inferred edges are drawn dashed in the UI.

Book PDFs are added later as `source_kind: "book_pdf"`, through a one-guru pilot (Connors):
- `pdftotext -layout` per `book-index.json` file, run under `authors/heavy` (OCR queue), into a read-only text cache outside git keyed by file sha256 and page;
- the locator is `{file_sha256, page, printed_page?, char_start/end, extraction}`;
- G4 resolves the page text from the cache.

Nothing in the schema changes at that point.

## 4. Gates G0–G8 (`graph_pipeline/verify_graph.py`)

All gates run on every build. A FAIL on any gate means the pack is written but **not promoted** to `frontend-data/kg/CURRENT`. Records that fail a record-level check go to `quarantine.jsonl` with `gate` and `reason_code` (codes listed in `ONTOLOGY.quarantine_reasons`). Wiring: `graph_pipeline/check.sh` runs build → verify → (promote only on pass), and is the single command the lead runs. A git pre-commit hook cannot reach the data, so it is not used.

| Gate | Definition | Fails the pack when |
|---|---|---|
| **G0 Contract & schema** | Every line of nodes/edges/quarantine parses and validates against its JSON Schema (`KG_SCHEMA.md`). MANIFEST validates. Each file is canonical: re-serialising each line with sorted keys and compact separators reproduces it byte-for-byte; lines are sorted by `id`; UTF-8, LF, final newline. | any record invalid or non-canonical |
| **G1 Canonical identity** | `id` is unique within nodes and within edges. `id == kind + ":" + pct-encode(key parts)`. A card is exactly one of guru/collection. A book id appears under exactly one card. Edge `id == type\|from\|to`. A Layer B edge never duplicates a Layer A edge of the same type and endpoints. | any duplicate or non-canonical id |
| **G2 Referential integrity** | Every edge endpoint is a node. Every node key exists in its source: variant in catalogue, book/card in library-progress, run `(variant_id, capture_id)` in `measured_backtests`, and the capture summary contains that id. Cardinality: each strategy has exactly 1 PUBLISHED_IN, 1 MEMBER_OF and 1 TRADES_DIRECTION; each run has exactly 1 HAS_RUN, RUN_ON, HAS_VERDICT and HOLDS_FOR. Coverage equals the source counts for the scope (full: 253 / 929 / 5,900 / 47,197). | any dangling edge, orphan key, cardinality or coverage mismatch |
| **G3 Closed-world ontology** | Node kinds, edge types, endpoint kinds, attrs keys and every primitive/concept/style/holding/direction/verdict term are in `ONTOLOGY.json`. Layer A types are never produced by the LLM. Layer B types only come from ingest. | any unknown term or type, or a wrong layer |
| **G4 Verbatim grounding** | For every receipt, resolve the text: `vault_text` → the catalogue record at `field_path` (and `source_sha256` must equal the manifest input hash); `book_pdf` → cached page text for `file_sha256`/`page`. Apply `ONTOLOGY.receipt.normalisation_for_G4` to both sides (NFKC, whitespace collapsed, quote and dash mapping, case kept). The normalised quote must be a substring. Failing receipts → quarantine `G4_*`. An edge with no remaining verified receipt → quarantine. | never on its own; the ratios feed G7. Layer A text receipts must pass 100%; any Layer A G4 failure fails the pack (it is a builder bug). |
| **G5 Alias normalisation** | Every USES_PRIMITIVE/HAS_CONCEPT/HAS_STYLE edge stores `attrs.surface` (the matched span). Re-running the ONTOLOGY regexes on the surface must yield exactly that canonical. No surface form may match two canonicals of the same family (collision report). Terms proposed by the LLM that are not in the dictionary → quarantine `G5_unmapped_alias`, and are listed for dictionary review, never added automatically. | any collision or mismatch on a Layer A edge |
| **G6 Metric & temporal sanity** | Run stats outside the `ONTOLOGY.gate_params.G6` ranges are **reported as warnings, never quarantined**; the graph does not alter engine results (Phase 2 refinement). `HAS_VERDICT` and `HOLDS_FOR` are recomputed from stats and must match. `TESTED_IN` rollups are recomputed and must match. `stats.trades == measured_backtests.evidence.closed_trades` (equality not yet measured; differences are reported in Phase 2). `post_pub_decay` must be `{"status":"not_computed"}`. Chronology: REFINES needs `pub_year(from) > pub_year(to)`; VARIANT_OF needs `pub_year(from) ≥ pub_year(to)`. When either book is undated, the check is skipped, the edge is forced to `review_flagged` with reason `G6_undated`, and the book is on `years-queue.jsonl` (decision 7). | any Layer A metric, verdict or rollup mismatch; a dated chronology violation quarantines the edge (does not fail the pack) |
| **G7 Drift & ratio guard** | Per Layer B batch (when it has ≥ 20 candidates) and for the pack: `inferred_share` = Layer B edges with only inferred receipts ÷ Layer B edges kept; `quarantine_share` = quarantined candidates ÷ all candidates. Layer A drift against the previous pack: per edge type, the count change ÷ previous count. | `inferred_share > 0.30` or `quarantine_share > 0.20` (batch not merged, pack not promoted); Layer A count change with identical input hashes (must be 0); a Layer A change > 10% with changed inputs is a warning, reported in GATES.json for the lead |
| **G8 Pack reproducibility** | Rebuild from the MANIFEST inputs (Layer B from the stored `responses.jsonl`, no new LLM calls) into a temporary directory. The sha256 of nodes/edges/quarantine must equal `outputs`. Input sha256s must equal the files on disk. `pack_id` must be re-derivable. `built_at` is excluded. | any byte difference |

## 5. Pack → UI

**Pack UI projection (`ui/`).** Built deterministically by the builder:
- `ui/graph.json`: cards, books, methods, strategies and hub nodes (5,900 + 4,332 + 929 + 253 + about 80 hubs ≈ 11.5k nodes); strategy-level edges; precomputed 2D and 3D coordinates from a seeded layout (fixed seed, so G8 holds and the browser needs no layout library).
- `ui/detail/<shard>.json`: 256 shards by id hash, holding rules, runs, verdict counts and receipts for the drawer.
- Size is an **estimate**: about 3–5 MB gzip for `graph.json`, against roughly 112 MB for the library file the home page already loads.

**Route and navigation.**
- `customPages` gains `{path: "/graph", label: "Graph", component: GraphRoute, showInNavigation: true}` (`src/app/custom-pages.ts`).
- The tab appears after Research and before "YT Strategies" (`AppHeader.tsx:63-69`). The header, nav and theme switcher are unchanged.
- The URL is `#/graph`; `App.tsx:125` matches it with `resolveRoute(hash).path`, so `#/graph?focus=…` works with no router change.
- A custom page skips the library bootstrap (`App.tsx:128-130`), so `/graph` does not load the 112 MB library.

**Lazy loading.**
- `GraphRoute.tsx` is a few lines in the main bundle: `React.lazy(() => import("../pages/graph/GraphPage"))` inside its own `<Suspense>`. Vite emits a separate chunk, and `App.tsx` is not edited.
- The 3D Cosmos sub-tab injects `<script src="/vendor/three-0.149.min.js">` (already shipped, 608 KB) on first open and uses `window.THREE`. No npm dependency is added.
- The 2D Explorer, Path Finder and Concept Diff use SVG/canvas with the precomputed coordinates.

**Proof that the main bundle does not grow** (Phase 3 acceptance):
- Baseline: the deployed entry `assets/index-BnWz0AWS.js` is 1,594,214 bytes.
- Measure `npm run build` (via `authors/heavy`) on `Manan` HEAD and on the branch.
- Record raw and gzip sizes of every `dist/assets/*.js`, and identify the entry chunk from `dist/index.html`.
- Acceptance:
  1. entry chunk growth ≤ 2 KB raw (route stub plus registration);
  2. the entry chunk contains no `WebGLRenderer` and no GraphPage code;
  3. a new `GraphPage-*.js` chunk exists;
  4. a real-browser network log shows `three-0.149.min.js` and `GraphPage-*.js` requested only after navigating to `#/graph`, and three only after opening 3D Cosmos;
  5. a vitest test asserts that `custom-pages.ts` imports no graph module statically.
- The table goes in the Phase 3 PR.

**Theme.**
- The canvas reads `--bg --panel --card --ink --ink2 --ink3 --steel --rule --blue --chart --green --red` with `getComputedStyle` (the same approach as `runtime.js:970` `cv()`), and re-reads them on the theme switch: `html[data-theme]` changes via `runtime.js:2356`, observed with a `MutationObserver`.
- A "dark space" canvas toggle exists for 3D Cosmos only and is stored in localStorage.

**Sub-tabs.**

| Sub-tab | Content |
|---|---|
| 3D Cosmos | Galaxy toggle: the 253 cards (collections styled apart), or the 8 styles + unclassified. Hubs sit at the core: primitives, holding buckets, directions, markets, verdicts, concepts. Clicking a node opens a drawer linking to the existing pages: `#/guru/<id>`, `#/guru/<author>?view=grid&book=<book>`, `#/s/<variant>`. |
| 2D Explorer | Left: filters for kind, market, verdict (run-level or market rollup, labelled), holding bucket, direction, style. Right: edge layers (A / B) and colour-by. Solid = `verified` + `explicit` or `derived`; dashed = `inferred` or `review_flagged`. |
| Path Finder | Hub-penalised shortest path (`ONTOLOGY.path_finder`): edge cost 1, plus `ln(1 + degree)` for each primitive/concept/style/holding/direction hub passed through. **Market and Verdict hubs are excluded from paths entirely** (decision 3). Shown as hop cards with each edge's receipts; the 3D fly-through reuses the Cosmos scene. |
| Concept Diff | For a concept or primitive: each guru's strategies using it (receipts), CONTRADICTS edges, and India vs US run verdict counts. The pre/post-publication column shows "not yet computed" (decision 4). |

**Phase 3 interaction spec (user addition, 2 Dec 2026; not built yet).**
- **Visual lenses** (3D Cosmos and 2D Explorer): Galaxy/Kind (default), CAGR, Sharpe, Max DD, Win Rate, Significant %.
  - A lens maps one `rollups.<market>` field to node size, glow and colour using the theme tokens: `--green`/`--red` for sign and `--chart` for magnitude.
  - The lenses use `median_cagr`, `median_sharpe`, `median_max_dd` (closer to 0 = better), `median_win_rate` and `significant_runs/total_runs`.
  - Nodes with `total_runs = 0` render neutral (`--steel`) with "no zero-cost runs".
  - The "best" figures appear only in the drawer, labelled "single best run (optimistic)" and linked to `best_*_run`.
- **Filter sliders:** Market (India / US / All, selects the `rollups.<market>` block), Verdict (run-level counts; rollup shown with "X/Y significant"), Min CAGR, Min Sharpe, Style (multi-select), Holding period (le5 / 6to20 / gt20 from TESTED_IN `holding_counts`).
- **Filtered-out nodes are dimmed, not removed,** so the layout stays stable.
- **Transitions:** size, glow and colour morph over about 400 ms (eased); dimming and undimming animate; focusing a guru, book or strategy flies the camera to the node and opens its drawer.
  - `prefers-reduced-motion` turns the transitions and the fly-to into instant changes.
  - Animation runs on `requestAnimationFrame`, with no layout recomputation (positions are precomputed).

**Deep link and "View in Graph".**
- `#/graph?focus=<node id>` (e.g. `focus=strategy:rsi2_5d`, `focus=book:stc9`, `focus=guru:connors`) selects the node and opens its drawer.
- An unknown id shows a quiet "not in the current graph pack" note.
- The links are a small anchor added to the crumb strings in `compat/runtime.js` (approved, decision 8):
  - author and book crumbs at `:1780`: `focus=book:<b.id>` when a book is selected, else `guru:<g.id>`;
  - strategy crumbs at `:1998` and the withheld page at `:1902`: `focus=strategy:<v.id>`.
- Styled as the existing `.crumbs a`.

## 6. Read-only MCP (Phase 4)

- A stdio MCP server (Python, `graph_pipeline/mcp_server.py`) that opens `frontend-data/kg/CURRENT` read-only.
- No writes, no engine, Postgres or network access.
- Six tools: `search_vault_graph`, `get_strategy_receipt`, `get_entity_network`, `compare_concept_across_gurus`, `find_strategy_path`, `trace_edge_decay`.
- `trace_edge_decay` returns `not_computed` until decay exists.
- Every answer carries `pack_id` and receipts.

## 7. Phase 2 pilot: Larry Connors (`authors: ["connors"]`)

Measured scope: 1 card, 27 books (all dated, 1995–2020), 219 methods, 394 strategies, 2,046 rule lines (F 582, E 739, X 645, A 80), 303 measured strategies, 3,944 runs on 13 instruments (2,273 US, 1,671 India), 536 strategy-market pairs. 344 strategies have a gate note, 213 a book-printed claim and 367 coding notes.

| Node kind | Pilot count |
|---|---|
| guru | 1 |
| book | 27 |
| method | 219 |
| strategy | 394 |
| rule | 2,046 |
| run | 3,944 |
| instrument / market | 13 / 2 |
| vocabulary hubs (primitive 45, concept 8, style 9, holding 4, direction 4, verdict 3) | 73 (26 primitives actually used) |
| **total** | **≈ 6,719** |

| Edge (Layer A) | Pilot count |
|---|---|
| AUTHORED | 27 |
| PUBLISHED_IN | 394 |
| MEMBER_OF | 394 |
| HAS_RULE | 2,046 |
| USES_PRIMITIVE (seed) | 813 on 336 strategies |
| HAS_CONCEPT (seed) | 321 (scale_in 67, stop_loss 130, trailing 67, limit 27, time_exit 21, vol. compression 7, target 2) |
| HAS_STYLE (seed) | 386 on 270 strategies (mean_reversion 181, volatility 83, breadth 31, breakout 28, momentum 25, pattern 18, seasonality 11, trend 9); 124 unclassified |
| TRADES_DIRECTION | 394 (Long 183, Long/Short 137, Short 71, Short vol 3 → unknown) |
| HAS_RUN / RUN_ON / HAS_VERDICT / HOLDS_FOR | 3,944 each |
| INSTRUMENT_IN | 13 |
| TESTED_IN | 536 |
| **total** | **≈ 21,100** |

Run verdicts in the pilot: NO EDGE 2,228, SIGNIFICANT 965, THIN DATA 751.

**Layer B pilot (estimates):**
- 6,489 cross-method variant pairs pass the candidate filter, which collapses to 1,666 method pairs.
- The k = 5 cap gives ≤ 1,095 pair requests, plus 124 style requests.
- About 2.3k characters of vault text per variant means roughly 1.2k variable tokens per pair request on top of a cached prefix of about 6k tokens.
- No LLM call is made without the user's go-ahead for the batch.

**Phase 2 report contents:**
- exact edge counts by type and layer;
- G0–G8 results;
- quarantine counts by reason;
- the alias and style seed hit-rates after tuning on Connors;
- a 30-edge hand sample checked by a second reviewer.

## 8. Open questions (new in Phase 1)

1. **Layer B budget and model.** Approve the batch size (≤ 1,219 requests for Connors) and say which provider or model is allowed. Layer B is optional for the Phase 2 pilot; Layer A alone is complete without it.
2. **Concept patterns.** `stop_loss` matches any "stop" (2,250 strategies), which includes buy-stop entries. Should it be narrowed to exit lines (`X|`) only? This is proposed for the pilot.
3. **Hub penalty.** Is `log(1 + degree)` acceptable for Path Finder, or should a fixed list of "hub" kinds be excluded from paths entirely?
4. **Rollup wording in the UI.** "≥1 significant run" is optimistic under multiple testing. Should the filter always show the count ("3/11 significant") next to the label?
5. **Collections.** Should the 79 unprofiled cards get profiles (a catalogue task for the lead), or stay `unprofiled` in the graph?

## 9. Phase 2 pilot result (Larry Connors, 2 Dec 2026)

**Run.**
- Command: `Context/guru/tools/graph_pipeline/check.sh <out> --author connors --previous <dev pack>`, at commit 41a11688.
- Inputs: `runs/int-1202f` (the live capture set per `STAMP.json`) and `library-progress.candidate.json` (byte-identical to the deployed `frontend-data/library-progress.json`).
- Output: `authors/kg-1202/packs/pilot/{a,b}/int-1202f-71141e94` (outside git; nothing deployed or written to `frontend-data`).
- Each build takes about 9 s, run memory-capped (3 GB), at nice 19 on 4 cores.
- 0 LLM calls.

**G8 proof.** Two independent builds are byte-identical: 205 files, outputs digest `0e162d9bf22fc66d`. The in-gate rebuild also matches.

**Gates.** All pass:

| Gate | Result |
|---|---|
| G0 | PASS (6,719 nodes, 21,214 edges, 1 quarantine line valid and canonical) |
| G1 | PASS |
| G2 | PASS (coverage 1 card, 27 books, 219 methods, 394 strategies, 2,046 rules, 3,944 runs) |
| G3 | PASS |
| G4 | PASS (2,374 of 2,374 receipts grounded) |
| G5 | PASS (1,879 surfaces, 0 collisions) |
| G6 | PASS with 1 warning: `run:f4c@claude-us-dji-full-connors` t_stat 50.33 is outside the [-50, 50] sanity range (kept, not altered); 3,944 verdicts, 536 TESTED_IN and 422 UI rollups recomputed equal; 0 closed_trades mismatches |
| G7 | PASS (no Layer B; 0 drift against the dev build with the same inputs) |
| G8 | PASS |

**Nodes:**

| Kind | Count |
|---|---|
| guru | 1 |
| book | 27 |
| method | 219 |
| strategy | 394 |
| rule | 2,046 |
| run | 3,944 |
| instrument | 13 |
| market | 2 |
| primitive | 45 |
| concept | 8 |
| style | 9 |
| holding_bucket | 4 |
| direction | 4 |
| verdict | 3 |
| **total** | **6,719** |

**Edges:**

| Type | Count |
|---|---|
| AUTHORED | 27 |
| PUBLISHED_IN | 394 |
| MEMBER_OF | 394 |
| HAS_RULE | 2,046 |
| USES_PRIMITIVE | 810 |
| HAS_CONCEPT | 315 |
| HAS_STYLE | 509 |
| TRADES_DIRECTION | 394 |
| HAS_RUN, RUN_ON, HAS_VERDICT, HOLDS_FOR | 3,944 each |
| INSTRUMENT_IN | 13 |
| TESTED_IN | 536 |
| **total** | **21,214** |

**Quarantine.** One record: `G0_schema`. The name of `ss_id_nr4` ("ID/NR4") is shorter than 8 characters, so it cannot carry a receipt; the strategy keeps its other receipts.

**Coverage (Connors, 394 strategies).**
- **Indicators:** 336 strategies (85%), 810 edges. Top: sma 180, rsi 163, vix 75, adx 58, dmi 48, donchian 47.
- **Styles:** 270 tagged (69%). mean_reversion 181, volatility 83, breadth_intermarket 31, breakout 27, momentum 25, pattern 18, seasonality 11, trend_following 9. 124 unclassified (Layer B candidates).
- **Concepts:** scale_in 67, stop_loss 124 (X| only), trailing_stop 67, limit_entry 27, time_exit 21, volatility_compression 7, profit_target 2.
- **Direction:** long 183, both 137, short 71, unknown 3.
- **Runs:**
  - verdicts: NO EDGE 2,228, SIGNIFICANT 965, THIN DATA 751;
  - holding: le5 2,921, 6to20 964, gt20 59;
  - all 3,944 runs are zero-cost.
- **TESTED_IN rollups:** US SIGNIFICANT 156 / NO EDGE 88 / THIN 20; India SIGNIFICANT 81 / NO EDGE 149 / THIN 42.

**Rollup spot-checks.** Recomputed from the raw run files (library-progress rows + `captures/*/summary.json`) with independent code:
- `guru:connors` (all markets), `book:stc9` (India) and `strategy:rsi2_5d` (US) match on total and significant runs, best values and best-run ids.
- Three medians differ in the last digit from a naive float recomputation. All three are exact half-way ties for even counts, e.g. 0.004073 and 0.004136 → 0.0041045. The pack rounds the exact mean half-to-even (0.004104) as specified; float arithmetic gives 0.0041045000000000005 → 0.004105. This is the intended byte-stable rule.

**Size.**

| Part | Size |
|---|---|
| Whole pack | 15 MB |
| nodes.jsonl | 4.8 MB |
| edges.jsonl | 6.5 MB |
| ui/graph.json | 681 KB raw / 78 KB gzip |
| ui/detail | 200 shards, 3.0 MB |

Full-corpus extrapolation (**estimate**, scaled by runs and by UI node count): about 180 MB raw pack, `ui/graph.json` about 12 MB raw / 1.4 MB gzip. That is below the Phase 1 estimate of 3–5 MB gzip.

**Against the Phase 1 estimates:**
- Nodes: 6,719, exactly as estimated.
- Edges: 21,214 against about 21,100.
  - The estimate left out the 124 `HAS_STYLE → unclassified` edges.
  - Leftmost-longest span resolution removed 3 primitive edges (e.g. "average true range" is now atr only, not atr and true_range) and 1 style label.
  - Restricting stop_loss to X| lines removed 6 edges (130 → 124).

**Seed-tuning notes for the full run** (no gate impact):
- Style surfaces stop at the first digit of a threshold ("RSI … below 2" from "below 20"). The receipt quote is the whole line, so this is cosmetic.
- The `calendar` primitive's month alternation lacks grouping and May.

## 10. Full-corpus Layer A pack and Phase 3 UI (2 Dec 2026)

### Full pack

- Built with ontology v3. Thresholds now match `\d+(?:\.\d+)?`; month names are a grouped alternation including May, matched case-sensitively so the verb "may" is not taken as a month.
- Command: `check.sh <out>` (full scope), about 100 s per build, peak about 1.9 GB RSS, run memory-capped.
- Pack: `authors/kg-1202/packs/full/a/int-1202f-75c7c4d1`, outside git, not deployed.
- **G8:** two builds are byte-identical (261 files, outputs digest `7aa3583b28e4f5d9`).

**Gates.** All pass:

| Gate | Result |
|---|---|
| G0 | PASS (77,883 nodes, 249,307 edges) |
| G1 | PASS |
| G2 | PASS (253 cards, 929 books, 4,332 methods, 5,900 strategies, 19,141 rules, 47,197 runs: all equal to the sources) |
| G3 | PASS |
| G4 | PASS (19,639 of 19,639 receipts) |
| G5 | PASS (17,310 surfaces, 0 collisions) |
| G6 | PASS with 32 range warnings (30 t_stat beyond ±50, kept as warnings per decision; 2 Sharpe beyond ±10, e.g. `acbff_mega_1min` on US index captures); 6,291 TESTED_IN and 7,082 UI roll-ups recomputed equal; 284 undated books queued |
| G7 | PASS (0 drift against the previous full build with the same inputs) |
| G8 | PASS |

**Quarantine.** One record (`G0_schema`: the 6-character name "ID/NR4" cannot carry a receipt).

**Nodes:**

| Kind | Count |
|---|---|
| guru | 226 |
| collection | 27 |
| book | 929 |
| method | 4,332 |
| strategy | 5,900 |
| rule | 19,141 |
| run | 47,197 |
| instrument | 56 |
| market | 2 |
| primitive | 45 |
| concept | 8 |
| style | 9 |
| holding_bucket | 4 |
| direction | 4 |
| verdict | 3 |

**Edges:**

| Type | Count |
|---|---|
| AUTHORED | 929 |
| PUBLISHED_IN | 5,900 |
| MEMBER_OF | 5,900 |
| HAS_RULE | 19,141 |
| USES_PRIMITIVE | 5,782 |
| HAS_CONCEPT | 3,866 |
| HAS_STYLE | 6,754 |
| TRADES_DIRECTION | 5,900 |
| HAS_RUN, RUN_ON, HAS_VERDICT, HOLDS_FOR | 47,197 each |
| INSTRUMENT_IN | 56 |
| TESTED_IN | 6,291 |

**Hand-checks.** Recomputed from the raw run files with independent code; all 10 fields match on each:
- India guru: `guru:connors`, India, 209/1,671 significant.
- US book: `book:msws`, US, 28/1,255.
- Collection: `collection:t2wgrp`, all markets, 835/5,308.

**Size.**
- Pack: 169 MB.
- `ui/graph.json`: 12.4 MB raw, **1.32 MB gzip** (limit 3 MB). The gateway compresses `/data/`.

### Phase 3 UI

The Graph tab is registered in `src/app/custom-pages.ts`. The main bundle holds only `GraphRoute.tsx`, a stub with `React.lazy`.

| File | Contents |
|---|---|
| `src/pages/graph/GraphPage.tsx` | Page shell (chunk): tabs, market, lens and lens legend, search, filters, drawer, "How this is calculated" (closed) |
| `src/pages/graph/parts.tsx` | Shared parts |
| `src/pages/graph/Cosmos.tsx` | Its own chunk; injects `/vendor/three-0.149.min.js` on first open |
| `src/pages/graph/Explorer.tsx` | 2D Explorer |
| `src/pages/graph/PathFinder.tsx` | Path Finder |
| `src/pages/graph/ConceptDiff.tsx` | Concept Diff |
| `src/pages/graph/Graph.css` | Inlined into the chunk |
| `src/services/graph/{model,visual,data}.ts` | Pure logic, tested in `tests/graph-model.test.ts` |
| `compat/runtime.js` | "View in Graph" crumb links on author/book pages (`head`, ≈1782) and strategy pages (`crumbs`, ≈2000; the withheld page at ≈1902 reuses these crumbs) |
| `src/styles.css` | One rule for the crumb link |

**Data.** `/data/kg/CURRENT` then `/data/kg/<pack_id>/ui/graph.json`, plus per-strategy `ui/detail/<fnv1a>.json` shards.

**Bundle sizes** (`vite build`; baseline = `Manan` frontend, identical to the deployed `index-BnWz0AWS.js`):

| File | Before | After |
|---|---|---|
| entry `index-*.js` | 1,594,214 B (489,107 gzip) | 1,596,231 B (489,871 gzip): **+2,017 B raw, +764 B gzip** |
| `GraphPage-*.js` (lazy) | – | 52.8 kB (17.3 kB gzip) |
| `Cosmos-*.js` (lazy) | – | 9.3 kB (4.1 kB gzip) |
| `/vendor/three-0.149.min.js` | 608 kB, already shipped | unchanged, loaded only by Cosmos |

The entry contains no three.js and no graph page code (checked by grep). About 1.3 kB of the growth is Vite's standard dynamic-import helper, because this is the app's first lazy import. The page CSS is inlined in the chunk so the helper does not also need a CSS preload.

**Real-browser check.** `ui-check/preview-server.mjs` serves the built `dist/` and the pack locally with a stub account (127.0.0.1 only). `ui-check/browser-check.mjs` drives Chromium with SwiftShader software GL.
- **Network:** nothing graph-related before `#/graph`. Opening `#/graph?tab=explorer` loads the GraphPage chunk, `CURRENT` and `ui/graph.json`, but no three.js. Opening 3D Cosmos then loads the Cosmos chunk and three.js.
- **Console:** 0 errors.
- **Phones (390 px):** no horizontal page scroll on any sub-tab. The existing top nav already overflowed at this width; the Graph tab adds one item and the header was not changed.
- **Frame rate** (software rendering, so a lower bound):
  - 3D Cosmos with all 11.5k nodes: 31–42 fps, also during lens morphs. No level-of-detail was needed.
  - 2D Explorer: the JS draw takes 6.9 ms median per frame (p90 18 ms). Measured panning in headless software raster: 12–20 fps. It redraws only on change.

**Screenshots** (light = aqua, dark = midnight) are in `claude-continuation-20261020/deliverables-staging/kg/`: every sub-tab, a focused drawer, lenses, dark space, the path fly-through and four phone views; plus `browser-report.json`.

**Not done / deviations.**
- The "View in Graph" crumbs were not exercised in the browser: those pages need the engine API, which the local preview does not run. The links are template-string edits only.
- Nothing is deployed. Release needs `frontend-data/kg/<pack_id>/` and `frontend-data/kg/CURRENT` installed by the lead.
- Concept Diff's Sharpe column is a median of strategy medians and is labelled as such. Exact pooled run medians per concept would need run-level data in the UI pack.

### Universe redesign (2 Dec 2026, branch `claude/graph-style-1202`, not released)

The user found the Phase 3 page too busy. The look and interaction were redesigned. The data, the pack, the roll-ups, the path rules and the verification are unchanged. The principles are in `docs/kg/STYLE-NOTES.md`.

- **One primary view, the universe** (`pages/graph/Universe.tsx`, a lazy chunk; three.js r149 is still injected only when it opens). It has its own night canvas in every theme, with colours from the theme tokens (`services/graph/universe.ts` `spaceColors`). Nodes are additive glow sprites (one `Points` draw call): size encodes importance, there is gentle depth fade and a slow idle drift. The hub core is spread by `CORE_SCALE` for legibility; the pack positions are otherwise unchanged.
- **Edges are never all drawn.** The view draws the hovered or focused neighbourhood (capped at 600 links, strongest first), the path trail, and faint galaxy → hub threads (each galaxy's top 3 core hubs).
- **Hover:** dims the rest, lights the neighbourhood and shows a tooltip such as "34 strategies · 12/40 significant".
- **Click or tap:** the camera flies to the node and a compact card opens with 3–4 key numbers, the single best run (labelled optimistic), "Open page", "Path from here" and an expandable "All figures and links" (the former drawer content).
- **Search:** press `/` or use the box at the top left; the camera flies to the pick.
- **Find a path:** a floating panel. `tab=path` now means the universe with this panel open. The route is drawn as a glowing trail with flowing light, beside hop cards with receipts. `findPath` is unchanged: hubs are penalised, and Market and Verdict are excluded.
- **Lenses:** one segmented control in the bottom dock, plus Market. A lens morphs colour, size and glow over about 400 ms. Filters live behind one "Filters" button.
- **2D Explorer and Concept Diff** are secondary tabs with the previous toolbar and filters. The 3D Cosmos tab, the separate Path Finder tab and the "Dark space" toggle were removed.
- **Accessibility:**
  - Keyboard: arrows orbit, `+`/`-` zoom, `0` resets, `/` searches and `Escape` steps back.
  - Pause-motion button; reduced motion gives a still scene with instant transitions.
  - An `aria-live` line names the focused node; the card is the text alternative.
- **Touch:** one finger orbits, a pinch zooms and a tap acts as hover plus focus. On phones the card is a bottom sheet.
- **Tests:** `tests/graph-universe.test.ts` covers importance and sizes, neighbourhood sets, dimming, the tooltip and card numbers, search ranking, lens colours and sizes, the path trail and framing, galaxy threads, canvas colours and the lazy-route guard.
