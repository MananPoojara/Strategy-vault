/** The indicator cosmos check (docs/kg/KG_ARCHITECTURE.md): builds the graph from a saved engine catalogue twice, runs every gate,
 *  writes the pack and prints the report. Skipped unless KG_CATALOGUE names the catalogue JSON (GET /api/lab/catalogue):
 *    KG_CATALOGUE=cat.json [KG_SLICE="Moving averages,Momentum"] [KG_OUT=dir] [KG_ENGINE=image] npx vitest run tests/lab-cosmos-check.test.ts
 *  A full build (no KG_SLICE) also compares the headline numbers with docs/kg/HEADLINES.json. */
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { expect, it } from "vitest";
import { buildGraph, DEFAULTS_FILE, headlines, PRESETS_FILE, RULES_FILE, stable } from "../src/features/lab/cosmos/graph";
import { ground, verify } from "../src/features/lab/cosmos/verify";
import { INDICATOR_RULES } from "../src/features/lab/indicator-rules";
import { firstRule } from "../src/features/lab/defaults";
import { EXIT_PRESETS } from "../src/features/lab/rule-tree";
import { ONTOLOGY } from "../src/features/lab/cosmos/ontology";
import type { Catalogue } from "../src/features/lab/types";
import { resolver } from "./fixtures/cosmos";

const CAT = process.env.KG_CATALOGUE;
const sha256 = (s: string) => createHash("sha256").update(s).digest("hex");
const blob = (s: string) => { const b = Buffer.from(s); return createHash("sha1").update(Buffer.concat([Buffer.from(`blob ${b.length}\0`), b])).digest("hex"); };

it.skipIf(!CAT)("cosmos check: build twice, every gate, the pack and the report", () => {
  const raw = readFileSync(CAT!, "utf8"), cat = JSON.parse(raw) as Catalogue;
  const slice = process.env.KG_SLICE?.split(",").map((s) => s.trim()).filter(Boolean);
  const presets = EXIT_PRESETS.map((p) => ({ id: p.id, label: p.label(false) }));
  const make = () => { const g = buildGraph({ indicators: cat.indicators, rules: INDICATOR_RULES, genericRule: (i) => firstRule(i, {}), presets, categories: slice }); ground(g, resolve); return g; };
  const files = { [RULES_FILE]: readFileSync("src/features/lab/indicator-rules.ts", "utf8"), [DEFAULTS_FILE]: readFileSync("src/features/lab/defaults.ts", "utf8"), [PRESETS_FILE]: readFileSync("src/features/lab/rule-tree.ts", "utf8") };
  const resolve = resolver(new Map(cat.indicators.map((i) => [i.id, i])), files);
  const g = make(), serialised = stable(g);
  const scope = new Set(g.nodes.filter((n) => n.kind === "indicator").map((n) => n.id.slice(10)));
  // the scope check is independent of the graph: the catalogue ids of the slice categories, closed under the definitions' calls
  const expectScope = new Set(cat.indicators.filter((i) => !slice || slice.includes(i.category)).map((i) => i.id));
  const ids = new Set(cat.indicators.map((i) => i.id)), defs = new Map(cat.indicators.map((i) => [i.id, i.definition ?? ""]));
  for (let grew = true; grew;) { grew = false; for (const id of [...expectScope]) for (const m of defs.get(id)!.matchAll(/\b([a-z][a-z0-9_]*)\(/g)) if (ids.has(m[1]) && !expectScope.has(m[1])) { expectScope.add(m[1]); grew = true; } }
  const computed = new Set(cat.indicators.filter((i) => i.computed && expectScope.has(i.id)).map((i) => i.id));
  const gates = verify(g, { scope: expectScope, computed, resolve, rebuild: () => stable(make()), serialised });
  const h = headlines(g);
  const counts = { nodes: Object.fromEntries(Object.keys(ONTOLOGY.node_kinds).map((k) => [k, g.nodes.filter((n) => n.kind === k).length])),
    edges: Object.fromEntries(Object.keys(ONTOLOGY.edge_types.deterministic).map((t) => [t, g.edges.filter((e) => e.type === t).length])) };
  const manifest = { ontology_version: ONTOLOGY.version, builder_version: "1", scope: slice ? { slice, indicators: scope.size } : "full",
    inputs: { catalogue_sha256: sha256(raw), engine_image: process.env.KG_ENGINE ?? "unknown", indicator_rules_blob: blob(files[RULES_FILE]), defaults_blob: blob(files[DEFAULTS_FILE]), rule_tree_blob: blob(files[PRESETS_FILE]) },
    counts, headlines: h, gates: Object.fromEntries(gates.map((r) => [r.gate, r.pass ? "pass" : "fail"])), pack_sha256: sha256(serialised) };
  if (process.env.KG_OUT) {
    mkdirSync(process.env.KG_OUT, { recursive: true });
    for (const [f, v] of [["nodes.json", g.nodes], ["edges.json", g.edges], ["quarantine.json", g.quarantine], ["manifest.json", manifest]] as const) writeFileSync(`${process.env.KG_OUT}/${f}`, stable(v));
  }
  // the report
  const lines: string[] = [`scope: ${slice ? slice.join(" + ") + ` (+ built-from closure) = ${scope.size} indicators` : `full catalogue, ${scope.size} indicators`}`,
    `nodes ${g.nodes.length}: ${JSON.stringify(counts.nodes)}`, `edges ${g.edges.length}: ${JSON.stringify(counts.edges)}`, `quarantine ${g.quarantine.length}: ${JSON.stringify(g.quarantine.slice(0, 10))}`,
    ...gates.map((r) => `${r.gate} ${r.pass ? "PASS" : "FAIL"}  ${r.detail}`), `headlines ${JSON.stringify({ ...h, H5: undefined })}`, `H5 entry ${JSON.stringify(h.H5.entry)}`, `H5 exit ${JSON.stringify(h.H5.exit)}`,
    `manifest inputs ${JSON.stringify(manifest.inputs)}`, `pack sha256 ${manifest.pack_sha256}`];
  const pick = (type: string, n: number) => g.edges.filter((e) => e.type === type).filter((_, k, a) => k % Math.max(1, Math.floor(a.length / n)) === 0).slice(0, n);
  lines.push("sample receipts:", ...[...pick("built_from", 2), ...pick("enters_on", 2), ...pick("exits_on", 1)].map((e) => `  ${e.id}  ← ${e.receipt.source_ref}  “${e.receipt.verbatim_quote.slice(0, 110)}”`));
  // 20 built_from edges for the human spot check: every k-th by a fixed stride, so the list is the same each run
  const bf = g.edges.filter((e) => e.type === "built_from"), stride = Math.max(1, Math.floor(bf.length / 20));
  lines.push("built_from spot check (20):", ...bf.filter((_, k) => k % stride === 0).slice(0, 20).map((e) => `  ${e.from.slice(10)} → ${e.to.slice(10)}   “${e.receipt.verbatim_quote}”`));
  console.log(lines.join("\n"));
  if (process.env.KG_OUT) writeFileSync(`${process.env.KG_OUT}/report.txt`, lines.join("\n") + "\n");
  expect(gates.filter((r) => !r.pass)).toEqual([]);
  if (!slice) {
    const pin = JSON.parse(readFileSync("../../../../docs/kg/HEADLINES.json", "utf8"));
    expect({ H1: h.H1_catalogue_entries, H2: h.H2, H3: h.H3, H4: h.H4, H7: h.H7_level_nodes }).toEqual({ H1: pin.H1_catalogue_entries, H2: pin.H2, H3: pin.H3, H4: pin.H4, H7: pin.H7_level_nodes });
  }
});
