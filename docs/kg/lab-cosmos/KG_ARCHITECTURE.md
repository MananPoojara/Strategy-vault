# Indicator cosmos: architecture (Phase 1)

## 1. Dataflow

```
engine catalogue (GET /api/lab/catalogue)  ─┐
indicator-rules.ts, defaults.ts firstRule,  ├─► builder (pure TypeScript) ─► verifier G0–G8 ─► graph { nodes, edges, quarantine, manifest } ─► Cosmos tab (3D)
rule-tree.ts EXIT_PRESETS, ontology.ts   ─┘                                                          └─► scripts/kg-check (report, pack file)
```

- **One builder, two callers.**
  - The page builds the graph in the browser from the catalogue it already loads plus the bundled rule table, so the Cosmos always shows the live engine's catalogue.
  - `scripts/kg-check` runs the same module on a saved catalogue file, writes the pack and the gate report, and builds twice to prove G8.
- **No database and no new engine endpoint.** Nothing is stored except the optional pack file, which is generated output kept outside Git.
- **No model calls.** `model_derived` is empty in ontology 1.0.0.

**Files (Phase 2):**
- `frontend/react/src/features/lab/cosmos/graph.ts`: the builder.
- `cosmos/verify.ts`: the gates.
- `cosmos/classify.ts`: §4 of the schema.
- `frontend/react/scripts/kg-check.mts`.
- `docs/kg/HEADLINES.json`.
- `docs/kg/schema/*.schema.json`.

## 2. Gates (automated; the build and the test run fail on any fail)

| Gate | Check |
|---|---|
| G0 | every node, edge, quarantine entry and the manifest validate against the JSON Schemas; required fields non-null |
| G1 | every indicator node ID is a catalogue id (one to one, 1,030 nodes); categories, needs, placements, presets and patterns come from their sources or `ontology.ts`; no duplicate IDs |
| G2 | every edge endpoint exists. Per-kind counts equal the sources: indicators = catalogue length; `in_category` = indicators; `placed_on` = indicators; `enters_on` = `exits_on` = computed |
| G3 | no node kind, edge type, pattern, need or placement outside `ontology.ts`; classifier step 9 goes to quarantine and counts as a fail |
| G4 | each `verbatim_quote` is found in its source after white-space normalisation: the definition text for `built_from`, the rule JSON line in `indicator-rules.ts` for explicit rules, the `firstRule` branch line for generic ones, the preset label for presets |
| G5 | operator aliases and level canonicalisation give one ID per meaning (`>` and `>=` → `above_level`; `0.50` and `0.5` → `level:0.5`) |
| G6 | sanity. H2 parts add to H1, H3 parts to the computed count, H4 parts to the computed count, H5 per side to the computed count. `built_from` has no self-loops. Every level node has at least 5 edges |
| G7 | quarantine at most 1% of rule edges (6 cases needed new patterns in the audit, now covered). No inferred edges exist |
| G8 | two builds from the same inputs are byte-identical; the manifest hashes match the inputs |

**Every gate gets a test that feeds a deliberately broken input and expects that gate to fail.**

## 3. Cosmos tab (3D)

- **Placement:** one more entry in `LAB_TABS` (`frontend/react/src/pages/IndicatorsPage.tsx:65`): "Cosmos".
- **Lazy loading:**
  - The panel loads with `React.lazy(() => import("./cosmos/CosmosPanel"))`.
  - **three.js** (exact pinned version) lives only in that chunk.
  - Budget: main bundle +5 KB gzip at most for the loader, measured before and after.
- **Look:** dark space background in every theme, with the theme's accent colours for categories. Each indicator is a star:
  - **size:** how many indicators are built from it;
  - **brightness:** computed (bright) or listed only (dim);
  - **colour:** category.
- **Indicator view:**
  - categories are galaxies placed on a sphere (deterministic Fibonacci layout, seeded by category ID); indicators orbit their category;
  - `built_from` links are faint lines (SMA and EMA become visible hubs);
  - listed-only stars are dim and show their `note`.
- **Entry/Exit view:**
  - the 17 patterns are large stars on an inner ring, entry patterns on one side and exit patterns on the other;
  - the 13 common levels are small stars beside the level patterns;
  - each computed indicator sits between its entry pattern and its exit pattern;
  - the 8 ready-made exits cluster around `no_exit`, so the 256 indicators without an exit of their own are easy to see;
  - generic-rule indicators are marked.
- **Controls:** rotate, zoom, search an indicator, and filters for category, data need, placement and rule source. Clicking a star opens a side card with:
  - the definition, its rule and the `tv` note (as receipts);
  - "Built from" / "Used by";
  - "Open on chart" and "Use as entry", which reuse the existing lab actions.
- **Numbers first:** the H1–H7 counts in a header strip with the "as of" stamp. "How this is calculated" is collapsed beneath.
- **Checks in Phase 3:**
  - type checks and the full test suite;
  - bundle size before and after;
  - Chrome: lazy chunk in the network log, no console errors, 3 themes, phone width;
  - screenshots of both views.

## 4. `built_from` rule (deterministic, with a human spot check)

A `built_from` edge X → Y exists when X's `definition` contains Y's catalogue id followed by `(`, at a word boundary, with Y ≠ X.
- **Measured on 02-12-2026:** 466 edges from 298 indicators. Most-called: `sma` 121, `ema` 107, `highest` 46, `lowest` 46, `stdev` 30, `rsi` 20, `atr` 17.
- **Known risk:** prose that names a function without depending on it. The pilot report lists 20 random edges with their quotes for a human yes/no. If more than 1 of the 20 is wrong, the rule is tightened before Phase 3.

## 5. Pilot plan (Phase 2)

- **Slice:** categories Moving averages and Momentum: **241 indicators** (203 computed, 164 with their own rule), plus every indicator they are built from.
- **Estimated for the full graph:**
  - about 1,106 nodes: 1,030 indicators, 28 categories, 9 needs, 2 placements, 17 patterns, 13 levels, 8 presets;
  - about 4,700 edges: 1,030 + 1,030 + 297 + 466 + 734 + 734 + levels (~550) + 8.
- **Report:**
  - exact counts by kind;
  - every gate's result;
  - quarantine with reasons;
  - 5 sample receipts;
  - 3 values recomputed by hand from the raw catalogue and rule file: H3, one pattern count, one `built_from` in-degree;
  - the 20-edge spot check.
- **Not in the pilot:** the UI. It starts in Phase 3, after approval.

## 6. Risks and limits

- **Rules are long-side only.** Short rules come from the same table in mirrored form and are left for a later version.
- **The 132 generic rules** depend on `DEFAULT_LEVELS` and catalogue outputs. A catalogue change can move them; G2 and the pinned H3 catch that.
- **The Cosmos is the first lazy route**, so the loader cost is measured, not assumed.
- **three.js is a new dependency** (about 150 KB gzip, in the lazy chunk only). The exact version is pinned in `package.json`.
