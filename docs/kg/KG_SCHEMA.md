# KG pack record contract (Phase 1)

The knowledge graph is a **generated file pack**, not database tables (user decision 6, 2 Dec 2026). This document is the record contract. The schemas are JSON Schema (draft 2020-12).

**Why JSON Schema rather than `KG_SCHEMA.sql`:**
- The records are JSONL files validated by `verify_graph.py` (G0). JSON Schema is the validator's own input.
- SQL DDL would describe tables that will never exist, and would invite the "parallel database" the brief forbids.
- No `kg_*` table is created. A later optional review table is out of scope until requested.

Closed vocabularies (node kinds, edge types, enums, aliases) live in `ONTOLOGY.json`. The schemas below reference it by name, and G3 enforces it.

## Pack layout

```
/home/server/.cache/strategy-vault-webapp/frontend-data/kg/<pack_id>/   (outside git, read-only to the app)
  MANIFEST.json        pack manifest (schema below)
  nodes.jsonl          one node per line
  edges.jsonl          one edge per line (Layer A and verified/flagged Layer B)
  quarantine.jsonl     rejected Layer B candidates and Layer A records that failed a gate
  years-queue.jsonl    undated books (decision 7), one {"book_id","author_id","title"} per line
  ui/graph.json        derived, compact UI projection (layout coords, ids, labels); rebuildable from nodes/edges
  GATES.json           verify_graph.py report (per-gate pass/fail and counts)
```

The gateway serves it at `/data/kg/<pack_id>/…` with a session check. The `/data/` route exists (`webapp/gateway/src/policy.rs:44`). `frontend-data/kg/CURRENT` is a one-line file naming the live `pack_id`, the same pattern as `live-captures/current`.

`pack_id` = `<release>-<first 8 hex of the manifest inputs digest>`, e.g. `int-1202f-3fa1c2d9`. `release` is the capture-set release (`live-captures/current/STAMP.json → release`).

## Deterministic ordering (G8)

- **Files.** UTF-8 with LF. One compact JSON object per line. Keys are sorted recursively (`json.dumps(sort_keys=True, separators=(",",":"), ensure_ascii=False)`). There is no trailing whitespace and the file ends with one LF.
- **Lines.** `nodes.jsonl` is sorted by `id`. `edges.jsonl` and `quarantine.jsonl` are sorted by `id`. Comparison is by Unicode code point, i.e. Python `sorted()` on `str`.
- **Numbers.** Floats are copied from the source JSON unchanged; the engine already rounds to 1e-6 (`main.rs:648-650` `num()`). Non-finite values are `null`, never `NaN`.
- **Arrays.** Arrays inside a record are sorted unless the order is meaningful. Rule `index` and `receipts` are ordered by `(source_kind, source_ref_id, locator)`.
- **Time.** No wall-clock time appears inside nodes or edges. `built_at` appears only in `MANIFEST.json` and is excluded from `content_sha256`.
- **Reproducibility.** Same inputs plus the same builder commit give byte-identical `nodes.jsonl` and `edges.jsonl`. G8 rebuilds and compares sha256.

## ID formats (tied to existing keys)

All ids are `<kind>:<key>`. Each key part is the existing identifier, percent-encoded (RFC 3986, unreserved `A-Za-z0-9-._~` kept). This is a no-op for almost all keys. Checked on int-1202f / live library-progress:
- variant, book and author ids all match `[a-z0-9_]+` (5,900 / 929 / 253; longest variant id 52 characters);
- **family values do not**: Stem-mode families from `family_split.rs` contain `~` and spaces, e.g. `kdta_breadth~zweig breadth thrust`;
- capture ids contain upper case and `_`, e.g. `kestner-in-RELIANCE-lkqts_mom80-connors`;
- instrument names contain spaces, `&`, `$` and parentheses (56 distinct market+instrument pairs).

`attrs`/`key` keep the raw value; only the `id` is encoded. G1 checks `id == kind + ":" + encode(key parts)`.

| Kind | Id | Existing key and source |
|---|---|---|
| `guru` | `guru:<author_id>` | `author.id`, `catalogue/authors/<id>.ts` and `library-progress.json → authors[].id` |
| `collection` | `collection:<author_id>` | same key; kind decided by normalised `profile.kind` (ONTOLOGY `guru_kind_rule`) |
| `book` | `book:<book_id>` | `authors[].books[].id` |
| `strategy` | `strategy:<variant_id>` | `StrategyDef.id` (`connors.rs:705`), `catalogue-definitions.json[].id`, URL `#/s/<id>` |
| `method` | `method:<book_id>:<family>` | `strategy_methods[].method_id` (`library-progress.ts:19`). **Release-scoped**: it follows the live grouping. |
| `rule` | `rule:<variant_id>:<n>` | n = 0-based index into `StrategyDef.rules` for that variant |
| `run` | `run:<variant_id>@<capture_id>` | `measured_backtests[]`, unique on `(variant_id, evidence.capture_id)` (0 duplicates in 47,197) |
| `market` | `market:india` / `market:us` | `measured_backtests[].market` |
| `instrument` | `instrument:<market>:<pct-encoded instrument>` | `measured_backtests[].instrument`, e.g. `instrument:india:NIFTY%2050` |
| `primitive` | `primitive:<canonical>` | ONTOLOGY `primitives` keys |
| `concept` | `concept:<canonical>` | ONTOLOGY `concepts` keys |
| `style` | `style:<canonical>` | ONTOLOGY `styles` keys |
| `holding_bucket` | `holding:<le5\|6to20\|gt20\|unknown>` | ONTOLOGY `holding_bucket` |
| `direction` | `direction:<long\|short\|both\|unknown>` | ONTOLOGY `direction_map` |
| `verdict` | `verdict:<significant\|thin_data\|no_edge>` | ONTOLOGY `verdict` |

The edge id is `<type>|<from>|<to>`. For Layer B edges with several distinct candidate receipts the id stays the same, and the receipts accumulate in `receipts[]`.

## JSON Schemas

### node

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "kg/node.schema.json",
  "type": "object",
  "additionalProperties": false,
  "required": ["id", "kind", "key", "label", "layer", "attrs", "source"],
  "properties": {
    "id":    {"type": "string", "pattern": "^[a-z_]+:[A-Za-z0-9_.~:%@\\-]+$"},
    "kind":  {"enum": ["guru","collection","book","strategy","method","rule","run","market","instrument","primitive","concept","style","holding_bucket","direction","verdict"]},
    "key":   {"type": "string", "description": "the existing key the id was built from, unchanged"},
    "label": {"type": "string", "minLength": 1},
    "layer": {"const": "A", "description": "every node is deterministic; Layer B adds only edges"},
    "attrs": {"type": "object", "description": "kind-specific, see attrs by kind"},
    "source": {"$ref": "#/$defs/source_ref"}
  },
  "$defs": {
    "source_ref": {
      "type": "object", "additionalProperties": false,
      "required": ["file", "path"],
      "properties": {
        "file": {"enum": ["catalogue-definitions.json","library-progress.json","author-file","captures-summary","ontology"]},
        "path": {"type": "string", "description": "JSON pointer (RFC 6901) or, for author-file, catalogue/authors/<id>.ts#books/<n>"}
      }
    }
  }
}
```

Attrs by kind (G0 checks the required keys; other keys are rejected):

| kind | required attrs | optional |
|---|---|---|
| guru/collection | `profile_kind` (normalised: `person`, `collection`, `organization`, `unprofiled`), `order` | `name_aliases[]` |
| book | `author_id`, `title`, `pub_year` (int or null), `year_status` (`catalogued`\|`missing`), `progress_status` | `categories[]` |
| strategy | `book_id`, `method_id`, `name`, `variant_label`, `group`, `dir_raw`, `status` (`live`\|`needs_data`\|`not_testable`), `gate_verdict` (`unverified`\|`withheld`\|`table_compared`\|null), `api_owner` | `claim` {trades, win, avg, hold, period}: book-printed strings, `kind:"book_reported"` |
| method | `book_id`, `family`, `family_name`, `enabled`, `backtested`, `grouping_release` | |
| rule | `variant_id`, `index`, `rule_kind` (`filter`\|`entry`\|`add`\|`exit`\|`unprefixed`), `text` | |
| run | `variant_id`, `capture_id`, `market`, `instrument`, `run_settings`, `stats` (the subset below), `verdict`, `holding_bucket`, `summary_sha256`, `kind:"simulated"` | `post_pub` (reserved, see edge `TESTED_IN`) |
| market/instrument | `market` | `instrument` |
| primitive/concept/style/holding_bucket/direction/verdict | `canonical`, `definition` | |

The run `stats` subset is copied verbatim from `captures/<capture_id>/summary.json → [id].stats`: `sharpe`, `cagr`, `max_dd`, `win_rate`, `trades`, `t_stat`, `avg_bars`, `avg_hold_days`, `profit_factor`, `years`. Values are number or null.

### edge

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "kg/edge.schema.json",
  "type": "object",
  "additionalProperties": false,
  "required": ["id", "type", "layer", "from", "to", "status", "evidence_type", "receipts"],
  "properties": {
    "id":   {"type": "string"},
    "type": {"type": "string", "description": "ONTOLOGY.edge_types key"},
    "layer": {"enum": ["A", "B"]},
    "from": {"type": "string"}, "to": {"type": "string"},
    "attrs": {"type": "object"},
    "status": {"enum": ["verified", "review_flagged"]},
    "evidence_type": {"enum": ["explicit", "inferred", "derived"],
      "description": "derived = Layer A (computed from records); explicit/inferred = Layer B"},
    "receipts": {"type": "array", "items": {"$ref": "#/$defs/receipt"}},
    "model": {"type": "object", "description": "Layer B only: {name, batch_id, prompt_prefix_sha256}"}
  },
  "allOf": [
    {"if": {"properties": {"layer": {"const": "B"}}}, "then": {"properties": {"receipts": {"minItems": 1}}, "required": ["model"]}},
    {"if": {"properties": {"layer": {"const": "A"}}}, "then": {"properties": {"evidence_type": {"const": "derived"}, "status": {"const": "verified"}}}}
  ],
  "$defs": {
    "receipt": {
      "type": "object", "additionalProperties": false,
      "required": ["source_kind", "source_ref_id", "locator", "verbatim_quote", "evidence_type", "status"],
      "properties": {
        "source_kind": {"enum": ["vault_text", "book_pdf"]},
        "source_ref_id": {"type": "string",
          "description": "vault_text: the node id that owns the text (strategy:<id> or rule:<id>:<n>); book_pdf: sha256:<64 hex> of the file in book-index.json"},
        "locator": {"oneOf": [
          {"type": "object", "additionalProperties": false, "required": ["field_path", "source_sha256"],
           "properties": {
             "field_path": {"type": "string", "description": "JSON pointer into the catalogue-definitions.json record, e.g. /rules/2, /notes, /gate/note, /gate/book, /claim/win"},
             "source_sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$", "description": "sha256 of catalogue-definitions.json used"}}},
          {"type": "object", "additionalProperties": false, "required": ["file_sha256", "page"],
           "properties": {
             "file_sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$"},
             "page": {"type": "integer", "minimum": 1, "description": "1-based physical page of the extracted text"},
             "printed_page": {"type": ["string", "null"]},
             "char_start": {"type": "integer", "minimum": 0}, "char_end": {"type": "integer", "minimum": 0},
             "extraction": {"type": "object", "required": ["tool", "tool_version", "ocr"],
               "properties": {"tool": {"enum": ["pdftotext", "ocr"]}, "tool_version": {"type": "string"}, "ocr": {"type": "boolean"}}}}}
        ]},
        "verbatim_quote": {"type": "string", "minLength": 8, "maxLength": 600},
        "evidence_type": {"enum": ["explicit", "inferred"]},
        "status": {"enum": ["verified", "review_flagged", "rejected"]},
        "gate_notes": {"type": "array", "items": {"type": "string"}}
      },
      "allOf": [
        {"if": {"properties": {"source_kind": {"const": "vault_text"}}}, "then": {"properties": {"locator": {"required": ["field_path", "source_sha256"]}}}},
        {"if": {"properties": {"source_kind": {"const": "book_pdf"}}}, "then": {"properties": {"locator": {"required": ["file_sha256", "page"]}}}}
      ]
    }
  }
}
```

Notes:
- Layer A edges carry `receipts: []` unless the edge rests on text (USES_PRIMITIVE, HAS_CONCEPT, HAS_STYLE). Those carry one `vault_text` receipt: the rule line, with `evidence_type` `explicit`. The receipt-level `evidence_type` describes the quote; the edge-level `derived` describes the method.
- A receipt with `status: rejected` never appears in `edges.jsonl`. It goes to quarantine.
- `book_pdf` is accepted by the schema now and is not produced until the Connors PDF pilot (decision 2). G4 already implements both lookups.

### quarantine

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "kg/quarantine.schema.json",
  "type": "object", "additionalProperties": false,
  "required": ["id", "gate", "reason_code", "record_kind", "record"],
  "properties": {
    "id": {"type": "string", "description": "<gate>|<record id or candidate hash>"},
    "gate": {"enum": ["G0","G1","G2","G3","G4","G5","G6","G7"]},
    "reason_code": {"type": "string", "description": "ONTOLOGY.quarantine_reasons key"},
    "detail": {"type": "string"},
    "record_kind": {"enum": ["node", "edge", "receipt", "candidate"]},
    "record": {"type": "object", "description": "the rejected record exactly as produced"}
  }
}
```

### manifest

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "kg/manifest.schema.json",
  "type": "object", "additionalProperties": false,
  "required": ["pack_id", "schema_version", "ontology_version", "release", "capture_run", "builder", "inputs", "outputs", "counts", "content_sha256", "built_at", "gates"],
  "properties": {
    "pack_id": {"type": "string"},
    "schema_version": {"const": 1},
    "ontology_version": {"type": "string"},
    "release": {"type": "string", "description": "live-captures/current/STAMP.json → release, e.g. int-1202f"},
    "capture_run": {"type": "object", "required": ["path", "stamp_sha256", "capture_manifest_sha256", "binary_sha256"],
      "properties": {"path": {"type": "string"}, "stamp_sha256": {"type": "string"}, "capture_manifest_sha256": {"type": "string"}, "binary_sha256": {"type": "string"}}},
    "builder": {"type": "object", "required": ["git_commit", "script"], "properties": {"git_commit": {"type": "string"}, "script": {"type": "string"}}},
    "inputs": {"type": "array", "items": {"type": "object", "required": ["name", "path", "sha256", "bytes"],
      "properties": {"name": {"enum": ["catalogue-definitions.json","library-progress.json","CAPTURE-MANIFEST.json","ONTOLOGY.json","author-files","captures-summary","layer-b-batch"]},
      "path": {"type": "string"}, "sha256": {"type": "string"}, "bytes": {"type": "integer"}}}},
    "outputs": {"type": "object", "description": "file name → {sha256, lines}", "additionalProperties": {"type": "object", "required": ["sha256", "lines"]}},
    "counts": {"type": "object", "description": "nodes by kind, edges by type and layer, quarantine by gate/reason"},
    "scope": {"type": "object", "description": "pilot filter, e.g. {\"authors\": [\"connors\"]}; empty = full corpus"},
    "content_sha256": {"type": "string", "description": "sha256 over the outputs map (built_at excluded)"},
    "built_at": {"type": "string", "format": "date-time"},
    "gates": {"type": "object", "description": "G0–G8 → {pass: bool, counts}"}
  }
}
```

`inputs` for `author-files` is a sha256 over the sorted `(path, sha256)` list of `catalogue/authors/*.ts` at the builder commit. `captures-summary` is the same construction over the `captures/<id>/summary.json` files actually read.

## Phase 2 additions (2 Dec 2026)

**Machine copies of the schemas.** `Context/guru/tools/graph_pipeline/schemas/{node,edge,quarantine,manifest}.schema.json` are the files G0 validates with. They match the blocks above, with three Phase 2 refinements:
- `manifest.builder.code_sha256` is required. It is the sha256 over the pipeline's `*.py` and `schemas/*.json`; G8 refuses to compare a pack built by different code.
- `manifest.scope` is required (`{}` = full corpus).
- `capture_run.stamp_sha256` may be null when the run is not the live capture set.

**Layer A receipts.** USES_PRIMITIVE, HAS_CONCEPT and HAS_STYLE edges carry one `vault_text` receipt per matching text unit:
- `source_ref_id` is `strategy:<id>`;
- `field_path` is `/rules/<n>` or `/name`;
- `verbatim_quote` is the whole rule line, or a 600-character window around the match when the line is longer;
- `attrs.surfaces` lists the matched spans that G5 re-resolves.

Text shorter than 8 characters cannot carry a receipt (schema `minLength`). It is logged in quarantine as `G0_schema` (record_kind `receipt`), and the edge keeps its other receipts. A text-backed edge left with no receipt is quarantined (`G4_locator_missing`). A strategy with no style match gets one `HAS_STYLE → style:unclassified` edge with no receipt (the Layer B candidate list).

**Span resolution (G5).** Matching is leftmost-longest within one family per text unit (`ONTOLOGY.span_resolution`), so "exponential moving average" is `ema`, not `sma`. G5 re-runs the resolver on each stored surface alone and requires exactly the edge's canonical. Two canonicals on the identical span are an alias collision, which is quarantined and fails G5.

`stop_loss` is matched on `X|` lines only (decision 2). `scale_in` is any `A|` line, with stored surface `A|`.

## Metric rollups

Rollups appear in `ui/graph.json → nodes[].rollups` for kinds `guru`, `collection`, `book` and `strategy`, and in `edges.jsonl → TESTED_IN.attrs` (verdict and holding counts only). They are computed by `market_rollups()` / `metric_rollup()` in `common.py` and `build_layer_a.py`, and G6 recomputes every one.

| Item | Definition |
|---|---|
| Run set of a node | Strategy: its runs (`HAS_RUN`). Book: the runs of its strategies (`PUBLISHED_IN`). Guru/collection: the runs of all its books. |
| Which runs count | **Zero-cost runs only**: `measured_backtests[].execution` `cost`, `slippage` and `rollover` all numerically 0. Other runs remain run nodes with their own verdict; the count appears as `excluded_nonzero_cost`. |
| Markets | `india`, `us` (`run.attrs.market`) and `all` (both). Each has the same fields. |
| `total_runs` | Number of counted runs, including runs whose metric is null. |
| `significant_runs`, `significant_label` | Counted runs whose verdict is SIGNIFICANT; the label is the string `"<significant_runs>/<total_runs> significant"` (decision 4: always shown with any rollup verdict). |
| Nulls / NaN | The engine writes non-finite values as `null` (`main.rs:648-650`). A null or missing metric is excluded from that metric's median and best, and counted in `null_counts.<metric>`. |
| `median_cagr`, `median_sharpe`, `median_max_dd`, `median_win_rate` | Median of the non-null values. For an even count it is the arithmetic mean of the two middle values, computed exactly in `Decimal` from each float's `repr`, then rounded. With no values it is `null`. |
| `best_cagr`, `best_sharpe` | **The single best run** (highest value): an optimistic, cherry-picked number and not a property of the strategy. Ties go to the lexicographically smallest run id. `best_cagr_run` / `best_sharpe_run` store that run's id so the UI can link it. With no values both are `null`. |
| `max_dd` sign | The engine convention is kept: a negative fraction of peak equity (−0.58 = a 58% drawdown; 0 = none). The median is taken on these negative numbers, so closer to 0 is better. There is no "best max_dd". |
| `win_rate`, `cagr` | Fractions (0.55 = 55%, 0.08 = 8% a year), as the engine writes them. |
| Rounding and formatting | Every rollup number is rounded half-to-even to 6 decimals (`Decimal(repr(x)).quantize(1e-6)`), `-0.0` is written as `0.0`, and JSON is written canonically (sorted keys, compact separators). Medians and bests are recomputed from the stored run stats, which the engine already rounds to 1e-6, so G8 rebuilds byte-identically. |
| TESTED_IN | Same zero-cost run set, per market: `runs`, `excluded_nonzero_cost`, `instruments`, `verdict_counts`, `rollup_verdict` (SIGNIFICANT if any counted run is significant, else NO EDGE if any is no-edge, else THIN DATA; `null` with no counted run), `significant_label`, `holding_counts`, `post_pub_decay: {"status":"not_computed"}`. |

## ui/graph.json

`{"format":1, "release", "edge_types":[…], "edge_tuple":["type_index","from_index","to_index","solid"], "nodes":[…], "edges":[[…]], "rollup_definition"}`.

Nodes:
- kinds guru, collection, book, method, strategy and the hub vocabularies (rule and run nodes are left out);
- `p3` (x, y, z) and `p2` (x, y): a deterministic layout rounded to 2 decimals. Cards sit on a Fibonacci sphere by global catalogue rank, so a card keeps its place between the pilot and the full pack; books, methods and strategies sit on rings around their card;
- `galaxy`, `profile_kind`, `pub_year`, `book`, `styles`, `direction` and `rollups` where relevant. Strategy nodes also carry `tested.{india,us}` = `{rollup_verdict, verdict_counts, holding_counts, significant_label}` copied from their TESTED_IN edges (used by the verdict and holding filters; G6 checks equality).

Edges are integer tuples, sorted. `solid = 1` for verified explicit/derived edges, else 0.

`ui/detail/<xx>.json` (xx = the low byte of FNV-1a-32 over the UTF-8 strategy id, as 2 hex digits; `shard_of()` in `common.py`, `shardOf()` in the frontend. Not sha256, because `crypto.subtle` is unavailable on the plain-HTTP LAN origin) holds each strategy's rules, runs (stats, verdict, holding, zero_cost) and receipts, keyed by strategy id, for the drawer.
