#!/usr/bin/env python3
"""G0-G8 gates for a knowledge-graph pack (docs/kg/KG_ARCHITECTURE.md section 4). Read-only on the pack and its inputs;
writes only <pack>/GATES.json (not part of the hashed outputs).

usage: verify_graph.py PACK_DIR [--previous PACK_DIR] [--pdf-text-dir DIR] [--no-write]
exit 0 = every gate passed.
"""
import argparse
import collections
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import (load_json, read_text, HERE, Tokenizer, canon, edge_id, expected_id, holding_of, json_pointer, norm_text,  # noqa: E402
                    sha256_bytes, sha256_file, verdict_of)
import build_layer_a as B  # noqa: E402

try:
    import jsonschema
except ImportError:  # pragma: no cover
    jsonschema = None

ALLOWED_ATTRS = {
    "guru": ({"profile_kind", "order", "galaxy_rank"}, {"kind_hint"}),
    "collection": ({"profile_kind", "order", "galaxy_rank"}, {"kind_hint"}),
    "book": ({"author_id", "title", "pub_year", "year_status", "progress_status", "order_in_card"}, set()),
    "strategy": ({"book_id", "method_id", "name", "variant_label", "group", "dir_raw", "status", "gate_verdict", "api_owner"}, {"claim"}),
    "method": ({"book_id", "family", "family_name", "enabled", "backtested", "grouping_release"}, set()),
    "rule": ({"variant_id", "index", "rule_kind", "text"}, set()),
    "run": ({"variant_id", "capture_id", "market", "instrument", "run_settings", "execution", "zero_cost", "stats", "verdict",
             "holding_bucket", "summary_sha256", "closed_trades", "kind"}, set()),
    "market": ({"market"}, set()),
    "instrument": ({"market", "instrument"}, set()),
}
for _k in ("primitive", "concept", "style", "holding_bucket", "direction", "verdict"):
    ALLOWED_ATTRS[_k] = ({"canonical", "definition"}, set())
EDGE_ATTRS = {
    "AUTHORED": set(), "HAS_RUN": set(), "RUN_ON": set(), "INSTRUMENT_IN": set(), "HAS_VERDICT": set(), "HOLDS_FOR": set(),
    "PUBLISHED_IN": {"pub_year", "year_status"}, "MEMBER_OF": {"grouping_release"}, "HAS_RULE": {"index", "rule_kind"},
    "TRADES_DIRECTION": {"dir_raw"}, "USES_PRIMITIVE": {"rule_indexes", "rule_kinds", "surfaces"},
    "HAS_CONCEPT": {"rule_indexes", "rule_kinds", "surfaces"}, "HAS_STYLE": {"rule_indexes", "rule_kinds", "surfaces"},
    "TESTED_IN": {"runs", "excluded_nonzero_cost", "instruments", "verdict_counts", "rollup_verdict", "significant_label", "holding_counts", "post_pub_decay"},
}
FAIL_QUARANTINE = {"G1_duplicate_id", "G1_noncanonical_id", "G2_dangling", "G2_orphan_key", "G5_alias_collision", "G4_quote_not_found", "G4_hash_mismatch"}
MAX_LIST = 25


class Gate:
    def __init__(self, name):
        self.name, self.failures, self.warnings, self.counts = name, [], [], collections.Counter()

    def fail(self, msg):
        self.counts["failures"] += 1
        if len(self.failures) < MAX_LIST:
            self.failures.append(msg)

    def warn(self, msg):
        self.counts["warnings"] += 1
        if len(self.warnings) < MAX_LIST:
            self.warnings.append(msg)

    def report(self):
        return {"pass": not self.counts["failures"], "counts": dict(sorted(self.counts.items())), "failures": self.failures, "warnings": self.warnings}


def read_jsonl(path):
    with open(path, "rb") as f:
        raw = f.read()
    return raw, [json.loads(line) for line in raw.decode("utf-8").splitlines() if line]


def load_pack(pack):
    p = {"dir": pack, "manifest": load_json(os.path.join(pack, "MANIFEST.json"))}
    for f in ("nodes", "edges", "quarantine", "years-queue"):
        p[f + "_raw"], p[f] = read_jsonl(os.path.join(pack, f + ".jsonl"))
    with open(os.path.join(pack, "ui", "graph.json"), "rb") as f:
        p["ui_raw"] = f.read()
    p["ui"] = json.loads(p["ui_raw"])
    return p


def cfg_from_manifest(m):
    inp = {i["name"]: i for i in m["inputs"]}
    return {"run_dir": m["capture_run"]["path"], "authors_dir": inp["author-files"]["path"], "ontology": inp["ONTOLOGY.json"]["path"],
            "authors": (m.get("scope") or {}).get("authors") or [], "stamp": None}


# ---------------------------------------------------------------- gates

def g0(p):
    g = Gate("G0")
    if jsonschema is None:
        g.fail("jsonschema module not available")
        return g
    sch = {n: load_json(os.path.join(HERE, "schemas", f"{n}.schema.json")) for n in ("node", "edge", "quarantine", "manifest")}
    val = {n: jsonschema.Draft202012Validator(s) for n, s in sch.items()}
    for err in val["manifest"].iter_errors(p["manifest"]):
        g.fail(f"MANIFEST: {err.message}")
    for name, kind in (("nodes", "node"), ("edges", "edge"), ("quarantine", "quarantine")):
        raw, recs = p[name + "_raw"], p[name]
        lines = raw.decode("utf-8").split("\n")
        if raw and not raw.endswith(b"\n"):
            g.fail(f"{name}: no final newline")
        for i, (line, rec) in enumerate(zip(lines, recs)):
            g.counts[f"{name}_checked"] += 1
            if canon(rec) != line:
                g.fail(f"{name}:{i + 1} not canonical")
            for err in val[kind].iter_errors(rec):
                g.fail(f"{name}:{i + 1} {rec.get('id')}: {err.message[:160]}")
        ids = [r["id"] for r in recs]
        if ids != sorted(ids):
            g.fail(f"{name}: lines not sorted by id")
    if p["ui_raw"] != (canon(p["ui"]) + "\n").encode():
        g.fail("ui/graph.json not canonical")
    for rel, o in p["manifest"]["outputs"].items():
        fp = os.path.join(p["dir"], rel)
        if not os.path.exists(fp):
            g.fail(f"output missing: {rel}")
        elif sha256_file(fp) != o["sha256"]:
            g.fail(f"output hash differs from MANIFEST: {rel}")
    if sha256_bytes(canon(p["manifest"]["outputs"]).encode()) != p["manifest"]["content_sha256"]:
        g.fail("content_sha256 does not match outputs")
    return g


def g1(p):
    g = Gate("G1")
    for name in ("nodes", "edges"):
        c = collections.Counter(r["id"] for r in p[name])
        for i, n in c.items():
            if n > 1:
                g.fail(f"duplicate {name} id {i}")
    for n in p["nodes"]:
        if n["id"] != expected_id(n["kind"], n["key"]):
            g.fail(f"non-canonical id {n['id']} (expected {expected_id(n['kind'], n['key'])})")
    card = collections.Counter(n["key"] for n in p["nodes"] if n["kind"] in ("guru", "collection"))
    for k, n in card.items():
        if n > 1:
            g.fail(f"card {k} is both guru and collection")
    authored = collections.Counter(e["to"] for e in p["edges"] if e["type"] == "AUTHORED")
    for n in p["nodes"]:
        if n["kind"] == "book" and authored[n["id"]] != 1:
            g.fail(f"book {n['id']} has {authored[n['id']]} AUTHORED edges")
    a_keys = {(e["type"], e["from"], e["to"]) for e in p["edges"] if e["layer"] == "A"}
    for e in p["edges"]:
        if e["id"] != edge_id(e["type"], e["from"], e["to"]):
            g.fail(f"edge id {e['id']} != type|from|to")
        if e["layer"] == "B" and (e["type"], e["from"], e["to"]) in a_keys:
            g.fail(f"Layer B edge duplicates Layer A: {e['id']}")
    for q in p["quarantine"]:
        if q["gate"] == "G1":
            g.fail(f"quarantined {q['reason_code']}: {q['id']}")
    g.counts["nodes"], g.counts["edges"] = len(p["nodes"]), len(p["edges"])
    return g


def g2(p, data):
    g = Gate("G2")
    nodes = {n["id"]: n for n in p["nodes"]}
    for e in p["edges"]:
        for end in (e["from"], e["to"]):
            if end not in nodes:
                g.fail(f"dangling {e['id']} -> {end}")
    defs = {d["id"]: d for d in data["defs"]}
    lp = data["lp"]
    scope = (p["manifest"].get("scope") or {}).get("authors") or []
    ins = (lambda a: a in scope) if scope else (lambda a: True)
    authors = {a["id"]: a for a in lp["authors"]}
    books = {b["id"]: a["id"] for a in lp["authors"] for b in a["books"]}
    methods = {m["method_id"]: m for m in lp["strategy_methods"]}
    measured = {(r["variant_id"], r["evidence"]["capture_id"]): r for r in lp["measured_backtests"]}
    cap_sha = {}
    for n in p["nodes"]:
        k, key = n["kind"], n["key"]
        ok = True
        if k in ("guru", "collection"):
            ok = key in authors
        elif k == "book":
            ok = key in books
        elif k == "method":
            ok = key in methods
        elif k == "strategy":
            ok = key in defs
        elif k == "rule":
            v, i = key.rsplit(":", 1)
            ok = v in defs and int(i) < len(defs[v]["rules"]) and defs[v]["rules"][int(i)] == n["attrs"]["text"]
        elif k == "run":
            v, c = key.split("@", 1)
            ok = (v, c) in measured
            if ok:
                if c not in cap_sha:
                    cap_sha[c] = sha256_file(os.path.join(data["run_dir"], "captures", c, "summary.json"))
                if cap_sha[c] != n["attrs"]["summary_sha256"]:
                    g.fail(f"{n['id']}: capture summary hash changed")
        if not ok:
            g.fail(f"orphan key {n['id']}")
    out = collections.defaultdict(collections.Counter)
    inn = collections.defaultdict(collections.Counter)
    for e in p["edges"]:
        out[e["from"]][e["type"]] += 1
        inn[e["to"]][e["type"]] += 1
    for n in p["nodes"]:
        if n["kind"] == "strategy":
            for t in ("PUBLISHED_IN", "MEMBER_OF", "TRADES_DIRECTION"):
                if out[n["id"]][t] != 1:
                    g.fail(f"{n['id']} has {out[n['id']][t]} {t}")
            if out[n["id"]]["HAS_STYLE"] < 1:
                g.fail(f"{n['id']} has no HAS_STYLE")
        if n["kind"] == "run":
            if inn[n["id"]]["HAS_RUN"] != 1:
                g.fail(f"{n['id']} HAS_RUN in-degree {inn[n['id']]['HAS_RUN']}")
            for t in ("RUN_ON", "HAS_VERDICT", "HOLDS_FOR"):
                if out[n["id"]][t] != 1:
                    g.fail(f"{n['id']} has {out[n['id']][t]} {t}")
    kc = collections.Counter(n["kind"] for n in p["nodes"])
    s_cards = [a for a in lp["authors"] if ins(a["id"])]
    s_methods = [m for m in lp["strategy_methods"] if ins(m["author_id"])]
    s_vars = {v for m in s_methods for v in m["variant_ids"]}
    s_runs = [r for r in lp["measured_backtests"] if ins(r.get("author_id")) and r["variant_id"] in s_vars]
    expect = {"cards": len(s_cards), "book": sum(len(a["books"]) for a in s_cards), "method": len(s_methods), "strategy": len(s_vars),
              "rule": sum(len(defs[v]["rules"]) for v in s_vars if v in defs), "run": len(s_runs)}
    got = {"cards": kc["guru"] + kc["collection"], **{k: kc[k] for k in ("book", "method", "strategy", "rule", "run")}}
    orphan_runs = sum(1 for q in p["quarantine"] if q["reason_code"] == "G2_orphan_key")
    for k in expect:
        g.counts[f"expected_{k}"], g.counts[f"got_{k}"] = expect[k], got[k]
        if expect[k] != got[k] + (orphan_runs if k == "run" else 0):
            g.fail(f"coverage {k}: expected {expect[k]}, got {got[k]}")
    for q in p["quarantine"]:
        if q["gate"] == "G2":
            g.fail(f"quarantined {q['reason_code']}: {q['id']}")
    return g


def g3(p, ont):
    g = Gate("G3")
    nodes = {n["id"]: n for n in p["nodes"]}
    ok_kinds = set(ont["node_kinds"])
    vocab = {"primitive": set(ont["primitives"]), "concept": set(ont["concepts"]), "style": set(ont["styles"]),
             "holding_bucket": set(B.HUB_VALUES["holding_bucket"]), "direction": set(B.HUB_VALUES["direction"]), "verdict": set(B.HUB_VALUES["verdict"])}
    for n in p["nodes"]:
        if n["kind"] not in ok_kinds:
            g.fail(f"unknown kind {n['kind']}")
            continue
        req, opt = ALLOWED_ATTRS[n["kind"]]
        keys = set(n["attrs"])
        if not req <= keys or keys - req - opt:
            g.fail(f"{n['id']} attrs {sorted(keys ^ req)} outside contract")
        if n["kind"] in vocab and n["key"] not in vocab[n["kind"]]:
            g.fail(f"unknown term {n['id']}")
    for e in p["edges"]:
        spec = ont["edge_types"].get(e["type"])
        if not spec:
            g.fail(f"unknown edge type {e['type']}")
            continue
        if e["layer"] not in spec["layer"].split("|"):
            g.fail(f"{e['id']} layer {e['layer']} not allowed for {e['type']}")
        fk, tk = nodes.get(e["from"], {}).get("kind"), nodes.get(e["to"], {}).get("kind")
        if fk not in spec["from"] or tk not in spec["to"]:
            g.fail(f"{e['id']} endpoints {fk}->{tk} not allowed")
        if e["layer"] == "A" and set(e.get("attrs") or {}) != EDGE_ATTRS.get(e["type"], set()):
            g.fail(f"{e['id']} attrs {sorted(e.get('attrs') or {})} outside contract")
        if e["layer"] == "B" and spec["layer"] == "A":
            g.fail(f"{e['id']} Layer A type produced by Layer B")
    g.counts["edges"] = len(p["edges"])
    return g


def g4(p, data, pdf_dir=None):
    g = Gate("G4")
    defs = {d["id"]: d for d in data["defs"]}
    cat_sha = {i["name"]: i["sha256"] for i in p["manifest"]["inputs"]}["catalogue-definitions.json"]
    for e in p["edges"]:
        for r in e["receipts"]:
            g.counts["receipts"] += 1
            loc = r["locator"]
            try:
                if r["source_kind"] == "vault_text":
                    if loc["source_sha256"] != cat_sha:
                        raise ValueError("G4_hash_mismatch")
                    text = json_pointer(defs[r["source_ref_id"].split(":", 1)[1]], loc["field_path"])
                else:
                    f = pdf_dir and os.path.join(pdf_dir, loc["file_sha256"], f"{loc['page']}.txt")
                    if not f or not os.path.exists(f):
                        raise ValueError("G4_locator_missing")
                    text = read_text(f)
            except (KeyError, IndexError, ValueError) as ex:
                code = str(ex) if str(ex).startswith("G4_") else "G4_locator_missing"
                g.fail(f"{e['id']}: {code}") if e["layer"] == "A" else g.warn(f"{e['id']}: {code}")
                continue
            if not isinstance(text, str) or norm_text(r["verbatim_quote"]) not in norm_text(text):
                g.fail(f"{e['id']}: G4_quote_not_found") if e["layer"] == "A" else g.warn(f"{e['id']}: G4_quote_not_found")
            else:
                g.counts["verified"] += 1
    for q in p["quarantine"]:
        if q["gate"] == "G4":
            g.warn(f"quarantined {q['reason_code']}: {q['id']}")
    return g


def g5(p, ont):
    g = Gate("G5")
    nodes = {n["id"]: n for n in p["nodes"]}
    fam = {"USES_PRIMITIVE": "primitives", "HAS_CONCEPT": "concepts", "HAS_STYLE": "styles"}
    toks = {f: Tokenizer({k: s["aliases_regex"] for k, s in ont[f].items() if s.get("aliases_regex")}) for f in fam.values()}
    for e in p["edges"]:
        if e["type"] not in fam:
            continue
        canon_key = nodes[e["to"]]["key"]
        for s in e["attrs"]["surfaces"]:
            g.counts["surfaces"] += 1
            if e["type"] == "HAS_CONCEPT" and canon_key == "scale_in":
                if s != "A|":
                    g.fail(f"{e['id']}: scale_in surface {s!r}")
                continue
            got, coll = toks[fam[e["type"]]].full_span(s)
            if coll:
                g.fail(f"{e['id']}: surface {s!r} collides {coll}")
            elif got != canon_key:
                g.fail(f"{e['id']}: surface {s!r} resolves to {got}, not {canon_key}")
    for q in p["quarantine"]:
        if q["reason_code"] == "G5_alias_collision":
            g.fail(f"alias collision: {q['detail']}")
        elif q["gate"] == "G5":
            g.warn(f"{q['reason_code']}: {q['id']}")
    return g


def g6(p, ont):
    g = Gate("G6")
    rng = ont["gate_params"]["G6"]
    nodes = {n["id"]: n for n in p["nodes"]}
    out = collections.defaultdict(list)
    for e in p["edges"]:
        out[e["from"]].append(e)
    for n in p["nodes"]:
        if n["kind"] != "run":
            continue
        a, s = n["attrs"], n["attrs"]["stats"]
        g.counts["runs"] += 1
        for k in ("sharpe", "cagr", "max_dd", "win_rate", "t_stat"):
            v = s.get(k)
            if v is not None and not (rng[k][0] <= v <= rng[k][1]):
                g.counts[f"range_{k}"] += 1
                g.warn(f"{n['id']}: {k}={v} outside {rng[k]}")
        if s.get("trades") is not None and (s["trades"] < 0 or int(s["trades"]) != s["trades"]):
            g.fail(f"{n['id']}: trades={s['trades']}")
        if s.get("avg_bars") is not None and s["avg_bars"] < 0:
            g.fail(f"{n['id']}: avg_bars={s['avg_bars']}")
        if verdict_of(s) != a["verdict"]:
            g.fail(f"{n['id']}: verdict {a['verdict']} != rule {verdict_of(s)}")
        if holding_of(s) != a["holding_bucket"]:
            g.fail(f"{n['id']}: holding {a['holding_bucket']} != rule {holding_of(s)}")
        tgt = {e["type"]: nodes[e["to"]]["key"] for e in out[n["id"]]}
        if tgt.get("HAS_VERDICT") != a["verdict"] or tgt.get("HOLDS_FOR") != a["holding_bucket"]:
            g.fail(f"{n['id']}: verdict/holding edge differs from attrs")
        if a.get("closed_trades") is not None and s.get("trades") is not None and a["closed_trades"] != s["trades"]:
            g.counts["closed_trades_mismatch"] += 1
            g.warn(f"{n['id']}: closed_trades {a['closed_trades']} != stats.trades {s['trades']}")
    runs_of = collections.defaultdict(list)
    for e in p["edges"]:
        if e["type"] == "HAS_RUN":
            runs_of[e["from"]].append(e["to"])
    for e in p["edges"]:
        if e["type"] == "TESTED_IN":
            mk = nodes[e["to"]]["key"]
            rids = [r for r in runs_of[e["from"]] if nodes[r]["attrs"]["market"] == mk]
            if canon(B.tested_in_attrs(nodes, rids)) != canon(e["attrs"]):
                g.fail(f"{e['id']}: TESTED_IN rollup differs from recomputation")
            if e["attrs"]["post_pub_decay"] != {"status": "not_computed"}:
                g.fail(f"{e['id']}: post_pub_decay must be not_computed")
            g.counts["tested_in"] += 1
    # ui rollups recomputed from run nodes via the graph (card -> book -> strategy -> run)
    strat_of_book = collections.defaultdict(list)
    books_of = collections.defaultdict(list)
    for e in p["edges"]:
        if e["type"] == "PUBLISHED_IN":
            strat_of_book[e["to"]].append(e["from"])
        if e["type"] == "AUTHORED":
            books_of[e["from"]].append(e["to"])
    for un in p["ui"]["nodes"]:
        if "rollups" not in un:
            continue
        k = un["kind"]
        if k == "strategy":
            rids = runs_of[un["id"]]
        elif k == "book":
            rids = [r for s in strat_of_book[un["id"]] for r in runs_of[s]]
        else:
            rids = [r for b in books_of[un["id"]] for s in strat_of_book[b] for r in runs_of[s]]
        if k == "strategy":
            want = {nodes[e["to"]]["key"]: {x: e["attrs"][x] for x in B.UI_TESTED_KEYS} for e in out[un["id"]] if e["type"] == "TESTED_IN"}
            if canon(want) != canon(un.get("tested", {})):
                g.fail(f"ui tested block differs from TESTED_IN: {un['id']}")
        if canon(B.market_rollups(nodes, rids)) != canon(un["rollups"]):
            g.fail(f"ui rollup differs from recomputation: {un['id']}")
        g.counts["ui_rollups"] += 1
    for e in p["edges"]:
        if e["type"] in ("REFINES", "VARIANT_OF"):
            g.counts["chronology_checked"] += 1  # Layer B only; none in a Layer A pack
    undated = sorted(n["id"] for n in p["nodes"] if n["kind"] == "book" and n["attrs"]["pub_year"] is None)
    if undated != sorted(r["id"] for r in p["years-queue"]):
        g.fail("years-queue.jsonl differs from the undated books")
    g.counts["undated_books"] = len(undated)
    return g


def g7(p, previous=None):
    g = Gate("G7")
    par = p["ont"]["gate_params"]["G7"]
    lb = [e for e in p["edges"] if e["layer"] == "B"]
    cands = len(lb) + sum(1 for q in p["quarantine"] if q["record_kind"] == "candidate" and q["gate"] != "G5")
    g.counts["layer_b_edges"], g.counts["layer_b_candidates"] = len(lb), cands
    if lb:
        inferred = sum(1 for e in lb if all(r["evidence_type"] == "inferred" for r in e["receipts"]))
        if len(lb) >= par["min_batch_for_ratio"] and inferred / len(lb) > par["max_inferred_share"]:
            g.fail(f"inferred share {inferred / len(lb):.3f} > {par['max_inferred_share']}")
    lbq = sum(1 for q in p["quarantine"] if q["record_kind"] == "candidate" and q["gate"] in ("G4", "G6") and q["record"].get("layer") == "B")
    if cands >= par["min_batch_for_ratio"] and lb and lbq / cands > par["max_quarantine_share"]:
        g.fail(f"quarantine share {lbq / cands:.3f} > {par['max_quarantine_share']}")
    if previous:
        pm = load_json(os.path.join(previous, "MANIFEST.json"))
        same_inputs = {i["name"]: i["sha256"] for i in pm["inputs"]} == {i["name"]: i["sha256"] for i in p["manifest"]["inputs"]}
        prev, cur = pm["counts"]["edges"], p["manifest"]["counts"]["edges"]
        for t in sorted(set(prev) | set(cur)):
            a, b = prev.get(t, 0), cur.get(t, 0)
            if a != b and same_inputs:
                g.fail(f"Layer A drift with identical inputs: {t} {a} -> {b}")
            elif a and abs(b - a) / a > par["layer_a_drift_flag_share"]:
                g.warn(f"Layer A drift {t}: {a} -> {b}")
        g.counts["compared_with_previous"] = 1
    return g


def g8(p, data):
    g = Gate("G8")
    m = p["manifest"]
    for i in m["inputs"]:
        if i["name"] in ("author-files", "captures-summary"):
            continue
        if sha256_file(i["path"]) != i["sha256"]:
            g.fail(f"input changed on disk: {i['name']}")
    if B.code_sha256() != m["builder"]["code_sha256"]:
        g.fail("builder code differs from the code that built the pack")
    files, man2 = B.build(cfg_from_manifest(m), data)
    if man2["pack_id"] != m["pack_id"]:
        g.fail(f"pack_id {man2['pack_id']} != {m['pack_id']}")
    for rel, b in sorted(files.items()):
        g.counts["outputs_rebuilt"] += 1
        if sha256_bytes(b) != m["outputs"].get(rel, {}).get("sha256"):
            g.fail(f"rebuild differs: {rel}")
    if set(files) != set(m["outputs"]):
        g.fail("rebuild produced a different file set")
    if man2["inputs"] != m["inputs"]:
        g.fail("rebuild saw different input hashes (author files or capture summaries changed)")
    return g


def verify(pack, previous=None, pdf_dir=None):
    p = load_pack(pack)
    cfg = cfg_from_manifest(p["manifest"])
    data = B.load_inputs(cfg)
    data["run_dir"] = cfg["run_dir"]
    p["ont"] = data["ont"]
    gates = [g0(p), g1(p), g2(p, data), g3(p, data["ont"]), g4(p, data, pdf_dir), g5(p, data["ont"]), g6(p, data["ont"]), g7(p, previous), g8(p, data)]
    rep = {"pack_id": p["manifest"]["pack_id"], "pass": all(not g.counts["failures"] for g in gates), "gates": {g.name: g.report() for g in gates},
           "quarantine": dict(sorted(collections.Counter(q["reason_code"] for q in p["quarantine"]).items()))}
    return rep


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("pack")
    ap.add_argument("--previous")
    ap.add_argument("--pdf-text-dir")
    ap.add_argument("--no-write", action="store_true")
    a = ap.parse_args(argv)
    rep = verify(os.path.abspath(a.pack), a.previous, a.pdf_text_dir)
    if not a.no_write:
        with open(os.path.join(a.pack, "GATES.json"), "w") as f:
            f.write(json.dumps(rep, indent=1, sort_keys=True, ensure_ascii=False) + "\n")
    for name, r in rep["gates"].items():
        print(f"{name} {'PASS' if r['pass'] else 'FAIL'} {json.dumps(r['counts'], sort_keys=True)}")
        for f in r["failures"][:5]:
            print("   fail:", f)
    print("quarantine", json.dumps(rep["quarantine"], sort_keys=True))
    print("ALL PASS" if rep["pass"] else "FAILED")
    return 0 if rep["pass"] else 1


if __name__ == "__main__":
    sys.exit(main())
