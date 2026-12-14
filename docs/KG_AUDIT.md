# Knowledge graph audit: indicator catalogue and entry/exit rules (Phase 0, scope v2)

**Status.** Read-only audit for the KG.md brief, rewritten 02-12-2026 after the scope changed. Nothing was built, committed, pushed or deployed.
**As of.** Every count is from the live engine `report3-20261202-1438` (`GET /api/lab/catalogue`) and the `Nandini` checkout (`d0e45c1b` plus uncommitted work), read on 02-12-2026 about 15:20 IST. Paths are relative to `Context/guru/`.

## 1. Intent

- **What:** a knowledge graph of the Indicators lab's **indicator catalogue** and the **entry/exit rules built on it**, explored as a "cosmos" with two views:
  - **Indicator view:** indicators as stars, grouped by category, linked by what they are built from.
  - **Entry/Exit view:** the same indicators linked through the rule patterns they use to enter and exit.
- **UI:** a Graph ("Cosmos") tab inside Indicators.
- **AI budget:** none. Every node and edge comes from code or data.
- **Competency questions (draft; to confirm):**
  - **CQ1.** Which indicators are built from a given one (for example everything built on EMA), and what is an indicator built from?
  - **CQ2.** Which indicators enter on the same pattern, for example "crosses above a level" at 30, or "crosses its own signal line"?
  - **CQ3.** Which indicators have no exit of their own (rule exit = none), so a strategy needs a stop or N-candle exit?
  - **CQ4.** Within a category (such as Momentum), which entry/exit patterns are used, and how many indicators use each?
  - **CQ5.** Which indicators need extra data (volume, breadth, on-chain, a second symbol), and which go on the price chart vs a pane?
  - **CQ6.** Which computed indicators have no rule of their own and use the lab's generic rule?
- **Numbers that must never be wrong:** catalogue count; computed vs listed-only; indicators with a default rule; counts per entry/exit pattern.

## 2. Entities

| # | Entity | Source of truth | Key | Enumerate | Count |
|---|---|---|---|---|---|
| N1 | Indicator | `backend/src/lab/catalogue.rs:47` `all()`; `IndicatorDef` at `catalogue.rs:21` | `id` (such as `rsi`) | `GET /api/lab/catalogue` → `indicators[]` | **1,030**: 734 computed, 296 listed only |
| N2 | Category | `IndicatorDef.category` | category name, slugged | distinct values | **28** (Momentum 166, Candlestick patterns 101, Trend 92, Moving averages 75, Volume 70 …) |
| N3 | Output | `IndicatorDef.outputs` | `<id>.<output>` | per indicator | not counted yet |
| N4 | Data need | `IndicatorDef.needs` (volume, intraday, breadth, second_symbol, fundamentals, derivatives, onchain, order_flow, order_book) | need name | fixed set of 9 | 9 kinds; 749 indicators need none |
| N5 | Placement | `IndicatorDef.placement` | `price` or `pane` | 2 values | price 207, pane 823 |
| N6 | Entry/exit rule | `frontend/react/src/features/lab/indicator-rules.ts:6` `INDICATOR_RULES` (entry, exit or null, and `tv`, a one-line source note) | indicator id + side (`entry`/`exit`) | object keys | **602** indicators with a rule; **478** of them have an exit, 124 have none |
| N7 | Generic rule (fallback) | `frontend/react/src/features/lab/defaults.ts:90` `firstRule` (line vs signal line, oscillator past its level, close vs a price line, else rising 3 bars) | indicator id + side | computed indicators without N6 | **132** |
| N8 | Rule pattern | **derived** from N6/N7 rule shapes: comparison, operator and what is compared | pattern slug (§3) | classifier over rules | about 10 entry and 10 exit shapes (§3) |
| N9 | Level | the `rhs.value` of level rules (0, 1, 25, 30, 50, 70 …) | value as text | distinct values | not counted yet |
| N10 | Ready-made exit | `frontend/react/src/features/lab/rule-tree.ts:417` `EXIT_PRESETS` (Nth green/red/up-close candle, trailing …) | preset `id` | array | **8** |

**Left out, with reasons:**
- **Book templates** (43, `backend/src/lab/templates.rs`): book methods, Manan's lane, and their listing carries no rules.
- **Users' saved strategies:** private, per account (auth service).
- **AFLs and parity runs:** the previous scope.

## 3. Rule patterns found (N8)

Counts over the 602 explicit rules:

| Pattern | Entry | Exit |
|---|---|---|
| crosses above a level | 185 | 12 |
| crosses below a level | 11 | 183 |
| equals a level (signal flag such as `= 1`) | 165 | 53 |
| price crosses above the indicator's line | 104 | – |
| price crosses below the indicator's line | 2 | 100 |
| crosses its own other output (signal line, fast/slow) | 64 | 64 |
| rising 3 bars / falling 3 bars | 51 | 51 |
| `>=` / `>` / `<` a level | 8 / 5 / – | 4 / 3 / 1 |
| sequence (`then`) | 1 | – |
| no exit | – | 124 |

No default rule refers to a *different* indicator (0 found). Every rule uses the indicator itself, price or a constant.

## 4. Indicator-to-indicator links (Indicator view)

- **`built_from`**: 298 indicators' `definition` text calls another catalogue indicator by its id, such as `hma` → `ema`, `wma`, giving **466 links**.
  - **Receipt:** the definition text itself (for example "hma = wma(2·wma(n/2) − wma(n), √n)"). The verifier checks the called name is present in that text (gate G4).
  - **Most-used building blocks:** `sma` 121, `ema` 107, `highest` 46, `lowest` 46, `stdev` 30, `rsi` 20, `atr` 17.
  - **Risk:** prose can name a function that isn't a dependency. The pilot (Phase 2) lists 20 random links for a human check.
- **Category, placement and data needs** give clusters, not edges between indicators.
- **Platform names** (`ab`, `tv` fields: the equivalent indicator's name on AmiBroker or TradingView) are attributes, **not** parity checks.

## 5. Free text for receipts

- `IndicatorDef.definition` (formula prose) and `note` (why an entry is listed only).
- `INDICATOR_RULES[id].tv`: where each default rule comes from ("MovingAvg Cross strategy: long when the close crosses above …").

Both are code, so receipts are exact substrings at a file and line.

## 6. Frontend

- **Indicators tabs:** `LAB_TABS` at `frontend/react/src/pages/IndicatorsPage.tsx:65`; a "Cosmos" tab is one more entry.
- **Routing:** hash (`frontend/react/src/app/routes.ts:18`).
- **Theme:** CSS variables (`frontend/react/src/styles.css:2`), 17 `data-theme` variants.
- **Bundle:** one chunk, 2,299 KB / **677 KB gzip**; **no code splitting yet**.
- **Libraries:** none for charts, graphs or 3D (only react, react-dom, html-react-parser, lenis). The Cosmos tab would be the first lazy-loaded page; its loader's cost on the main bundle must be measured.

## 7. Storage recommendation

A generated, read-only **file pack** (`nodes.json`, `edges.json`, `manifest.json`), built deterministically from the catalogue (engine) and `indicator-rules.ts` (frontend source).
- **Inputs:** pinned by hash (engine image tag and the git blob of the rules file).
- **Where it lives:** outside Git, as generated output.
- **How it is served:** by the engine on an allowed path (as Sectors uses `lab/scan` with a mode), or, since everything is static, as an asset of the lazy Cosmos chunk (Q4).

No new database.

## 8. Terms with no counterpart in code

- **"Cosmos":** no existing view; needs a choice of 2D or 3D (Q1).
- **"Entry/exit pattern":** not stored; derived by a deterministic classifier (§3), whose rules must be written down (G5-style aliases: `crosses_above` level 0 = "zero-line cross").

## 9. Open questions (each with a recommended default)

1. **Cosmos style:** Default: 3D, with three.js loaded only on the Cosmos tab (about 150 KB gzip in its own chunk; main bundle +5 KB at most). Alternative: 2D canvas, no new library.
2. **Indicators without a rule of their own** (132 computed, 296 listed only): Default: show all 1,030 as stars. The 132 are linked through the generic rule, marked "generic". The 296 are dim, with no entry/exit links, and their note says why.
3. **Level detail:** Default: pattern nodes carry the level as an edge attribute (for example RSI → "crosses above a level" at 30). Common levels (0, 50, 30/70, 20/80, 25) also get their own small nodes in the Entry/Exit view.
4. **Serving:** Default: build the pack at frontend build time into the lazy Cosmos chunk (no engine change, no gateway allowlist change).
5. **Rebuild check:** Default: the build fails if a headline count (1,030 / 734 / 602 / 478 / per-pattern counts) changes without the definitions file being updated in the same change.
