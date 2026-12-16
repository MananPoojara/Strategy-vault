# Indicator cosmos: graph schema (Phase 1)

The ontology is `Context/guru/frontend/react/src/features/lab/cosmos/ontology.ts`, version 1.0.0. This file fixes record shapes, IDs, ordering and the definition of every number the UI shows.

## 1. Records

**Node**
```json
{ "id": "indicator:rsi", "kind": "indicator", "name": "RSI · Relative Strength Index",
  "attrs": { "category": "Momentum", "placement": "pane", "computed": true, "outputs": ["rsi"], "rule_source": "explicit" } }
```

**Edge** (every edge carries a receipt)
```json
{ "id": "built_from|indicator:hma|indicator:wma", "type": "built_from", "from": "indicator:hma", "to": "indicator:wma",
  "attrs": {},
  "receipt": { "source_ref": "catalogue:indicators[hma].definition", "verbatim_quote": "wma(2·wma(n/2) − wma(n), √n)",
               "source_kind": "engine_catalogue", "evidence_type": "explicit", "status": "verified" } }
```

**Quarantine entry:** the edge or node that failed, plus `gate` (such as `G4`) and `reason`. It never enters the graph.

**Manifest**
```json
{ "ontology_version": "1.0.0", "builder_version": "1",
  "inputs": { "catalogue_sha256": "…", "engine_image": "report3-20261202-1438",
              "indicator_rules_blob": "<git blob sha>", "defaults_blob": "…", "rule_tree_blob": "…" },
  "built_at": "<ISO time>", "counts": { … §5 … }, "gates": { "G0": "pass", … }, "pack_sha256": "…" }
```

JSON Schemas for the four records go in `docs/kg/schema/*.schema.json` in Phase 2. Gate G0 validates against them.

## 2. IDs (tied to existing keys)

| Kind | ID | Source key |
|---|---|---|
| indicator | `indicator:<id>` | catalogue `id`, unchanged |
| category | `category:<slug>` | catalogue `category`: lower case; runs of characters other than a–z and 0–9 become `-`, trimmed (for example `category:bands-channels`) |
| data_need | `need:<key>` | key of `needs` |
| placement | `placement:price` / `placement:pane` | `placement` |
| rule_pattern | `pattern:<slug>` | slug from `ontology.ts` `rule_patterns` |
| level | `level:<v>` | `rhs.value` written as the shortest decimal that reads back to the same number (`0`, `0.5`, `-1`, `70`) |
| exit_preset | `exit_preset:<id>` | `EXIT_PRESETS[].id` |

**Edge ID:** `<type>|<from>|<to>`. `enters_on` and `exits_on` are unique per indicator, and `uses_level` IDs add `|<side>`.

## 3. Ordering and number formatting (byte-stable)

- **Ordering:** nodes are sorted by `id`; edges by `type`, then `from`, then `to`, then `id`. Object keys are written in sorted order.
- **Numbers:** integers as integers. Levels as their canonical decimal string, both in IDs and in `attrs.level`, so no floating-point text drift.
- **Text:** copied byte for byte from the source (definitions, names, `tv` notes); no trimming except the one whitespace normalisation that G4 states (runs of white space become one space).
- **Serialisation:** UTF-8, `\n` line ends, two-space indent, trailing newline. Identical inputs give byte-identical output (G8).

## 4. Rule-pattern classifier (deterministic)

The input is one rule node `n` for indicator `X` and a side. The first match wins:

| # | Condition | Pattern | Attributes |
|---|---|---|---|
| 1 | `n` is null (exit only) | `no_exit` | |
| 2 | `n.op` is `rising` / `falling` | `rising_bars` / `falling_bars` | `bars` |
| 3 | `n.then` | `sequence` | |
| 4 | `n.any` | `any_of` | |
| 5 | `n.rhs.value` is set | operator alias + `_level` (cross_above, cross_below, equals, above, below) | `level` |
| 6 | `n.lhs` is a price source and `n.rhs.s == X` | `price_` + operator alias (`cross_above` / `cross_below` / `above` / `below`) + `_line` | `output` = `n.rhs.out` |
| 7 | `n.lhs.s == X` and `n.rhs.s == X` | `cross_above_own_output` / `cross_below_own_output` | `output` |
| 8 | `n.lhs.s == X`, `n.rhs` is a price source, operator `=` | `equals_price` | |
| 9 | anything else | **quarantine** (G3) | |

- **Generic rules:** `firstRule` (`defaults.ts:90`) is run for each computed indicator without an `INDICATOR_RULES` entry. The result goes through the same classifier with `rule_source = generic`, and its exit is `no_exit`.
- **Short rules:** these are out of scope in 1.0. The graph covers the long entry/exit rules the lab offers by default.

## 5. Numbers shown, with definitions

Every number is stamped "as of: catalogue `<sha256[:12]>`, engine `<image>`, built `<time>`".

| ID | Number | Definition | Value as of 02-12-2026 |
|---|---|---|---|
| H1 | Catalogue entries | `indicators[]` length | 1,030 |
| H2 | Computed / listed only | `computed == true` / `false`; disjoint, they add up to H1 | 734 / 296 |
| H3 | Own rule / generic rule | computed with an `INDICATOR_RULES` key / computed without; disjoint, they add up to H2's computed | 602 / 132 |
| H4 | Has an exit / no exit | computed whose exit pattern is not `no_exit` / is `no_exit`; they add up to 734 | 478 / 256 (124 own rules with no exit + 132 generic) |
| H5 | Per-pattern counts | `enters_on` (and `exits_on`) edges per pattern, split by `rule_source`; per side they add up to 734 | Phase 2 |
| H6 | Built-from links | `built_from` edges (§4 of `KG_ARCHITECTURE.md`) | 466 (from 298 indicators), first measurement |
| H7 | Level nodes | distinct canonical levels with at least 5 rule edges (`level_node_min_uses`) | 13 |

- **Pinned headlines:** H1–H4 and H7 are pinned in `docs/kg/HEADLINES.json`. The check fails when a build changes one of them unless that file is updated in the same change (human sign-off).
- **Not shown as numbers:**
  - the `ab` and `tv` platform names (attributes, not checks);
  - any "parity" claim;
  - medians and "best" (no metric in scope needs them).
