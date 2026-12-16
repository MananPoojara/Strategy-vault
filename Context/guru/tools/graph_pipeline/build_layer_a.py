#!/usr/bin/env python3
"""Layer A builder: deterministic knowledge-graph pack from existing records (0 LLM calls).

Inputs (all read-only): a snapshot-refresh run directory (catalogue-definitions.json, library-progress.candidate.json,
CAPTURE-MANIFEST.json, captures/<capture_id>/summary.json), the author card files (catalogue/authors/*.ts) and
docs/kg/ONTOLOGY.json. Output: a pack directory (docs/kg/KG_SCHEMA.md). Same inputs + same code -> same bytes.

usage: build_layer_a.py --run-dir DIR --authors-dir DIR --ontology FILE --out DIR [--author ID ...] [--stamp FILE]
"""
import argparse
import collections
import datetime
import glob
import json
import math
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import (load_json, read_text, shard_of, HERE, Tokenizer, canon, edge_id, enc, expected_id, holding_of, json_bytes, jsonl_bytes,  # noqa: E402
                    metric_rollup, node_id, norm_text, round6, rollup_verdict, run_id, sha256_bytes, sha256_file,
                    significant_label, verdict_of)

STATS_SUBSET = ("sharpe", "cagr", "max_dd", "win_rate", "trades", "t_stat", "avg_bars", "avg_hold_days", "profit_factor", "years")
RULE_KIND = {"F|": "filter", "E|": "entry", "A|": "add", "X|": "exit"}
HUB_VALUES = {"holding_bucket": ["le5", "6to20", "gt20", "unknown"], "direction": ["long", "short", "both", "unknown"],
              "verdict": ["significant", "thin_data", "no_edge"]}
HUB_LABELS = {"le5": "≤ 5 bars", "6to20": "6–20 bars", "gt20": "> 20 bars", "unknown": "Unknown", "long": "Long", "short": "Short",
              "both": "Long and short", "significant": "SIGNIFICANT", "thin_data": "THIN DATA", "no_edge": "NO EDGE"}
KIND_HINT = re.compile(r"\b(software|magazine|pack|systems?|research|inc\.?|authors|trading|group|publishing|club|letter|newsletter|team|code)\b", re.I)
QUOTE_MAX, QUOTE_MIN = 600, 8
SHARDS = 256
UI_TESTED_KEYS = ("rollup_verdict", "verdict_counts", "holding_counts", "significant_label")


# ---------------------------------------------------------------- inputs

def parse_author_file(path):
    """Read the fields the graph needs from one catalogue/authors/<id>.ts file (regex; the files are data literals)."""
    text = read_text(path)
    m = re.search(r"author:\s*\{\s*id:\s*['\"]([^'\"]+)['\"]", text)
    order = re.search(r"\border:\s*(\d+)", text)
    kind = None
    p = re.search(r"\bprofile\s*:\s*\{", text)
    if p:
        k = re.search(r"[\"']?kind[\"']?\s*:\s*[\"']([A-Za-z]+)[\"']", text[p.end():])
        kind = k.group(1) if k else None
    return {"id": m.group(1) if m else None, "order": int(order.group(1)) if order else None, "profile_kind_raw": kind,
            "file": "catalogue/authors/" + os.path.basename(path)}


def load_inputs(cfg):
    run = cfg["run_dir"]
    paths = {"catalogue-definitions.json": os.path.join(run, "catalogue-definitions.json"),
             "library-progress.json": os.path.join(run, "library-progress.candidate.json"),
             "CAPTURE-MANIFEST.json": os.path.join(run, "CAPTURE-MANIFEST.json"),
             "ONTOLOGY.json": cfg["ontology"]}
    data = {"paths": paths}
    data["defs"] = load_json(paths["catalogue-definitions.json"])
    data["lp"] = load_json(paths["library-progress.json"])
    data["capman"] = load_json(paths["CAPTURE-MANIFEST.json"])
    data["ont"] = load_json(paths["ONTOLOGY.json"])
    files = sorted(glob.glob(os.path.join(cfg["authors_dir"], "*.ts")))
    data["cards"] = {c["id"]: c for c in (parse_author_file(f) for f in files)}
    data["author_files_digest"] = sha256_bytes("".join(f"{os.path.basename(f)}:{sha256_file(f)}\n" for f in files).encode())
    data["input_hashes"] = {n: (sha256_file(p), os.path.getsize(p)) for n, p in paths.items()}
    return data


# ---------------------------------------------------------------- build

def build(cfg, data=None):
    """Return (files: {relpath: bytes}, manifest dict without built_at). Pure: no writes."""
    data = data or load_inputs(cfg)
    ont, lp, defs = data["ont"], data["lp"], data["defs"]
    scope_authors = sorted(cfg.get("authors") or [])
    in_scope = (lambda a: a in scope_authors) if scope_authors else (lambda a: True)
    cat_sha = data["input_hashes"]["catalogue-definitions.json"][0]
    release = os.path.basename(os.path.normpath(cfg["run_dir"]))
    nodes, edges, quarantine = {}, {}, []
    defs_index = {d["id"]: i for i, d in enumerate(defs)}

    def add_node(kind, key, label, attrs, source, parts=None):
        nid = expected_id(kind, key)
        if nid in nodes:
            quarantine.append({"id": f"G1|{nid}", "gate": "G1", "reason_code": "G1_duplicate_id", "record_kind": "node",
                               "record": {"kind": kind, "key": key}})
            return nid
        nodes[nid] = {"id": nid, "kind": kind, "key": key, "label": label, "layer": "A", "attrs": attrs, "source": source}
        return nid

    def add_edge(etype, frm, to, attrs=None, receipts=None):
        eid = edge_id(etype, frm, to)
        e = {"id": eid, "type": etype, "layer": "A", "from": frm, "to": to, "status": "verified", "evidence_type": "derived",
             "receipts": receipts or []}
        if attrs is not None:
            e["attrs"] = attrs
        edges[eid] = e
        return eid

    # vocabulary hubs (all of the ontology, so the pack is closed-world complete)
    for fam, kind in (("primitives", "primitive"), ("concepts", "concept"), ("styles", "style")):
        for k, spec in sorted(ont[fam].items()):
            add_node(kind, k, spec["label"], {"canonical": k, "definition": spec.get("aliases_regex") or spec.get("rule", "")},
                     {"file": "ontology", "path": f"/{fam}/{k}"})
    for kind, vals in HUB_VALUES.items():
        okey = {"holding_bucket": "holding_bucket", "direction": "direction_map", "verdict": "verdict"}[kind]
        for v in vals:
            add_node(kind, v, HUB_LABELS[v], {"canonical": v, "definition": HUB_LABELS[v]}, {"file": "ontology", "path": f"/{okey}"})

    # cards and books
    kind_rule = ont["guru_kind_rule"]
    pk_norm, node_kind = kind_rule["profile.kind -> profile_kind"], kind_rule["profile_kind -> node kind"]
    card_rank = {a["id"]: i for i, a in enumerate(sorted(lp["authors"], key=lambda a: ((data["cards"].get(a["id"]) or {}).get("order") or 0, a["id"])))}
    book_info, card_ids = {}, {}
    for ai, a in enumerate(lp["authors"]):
        card = data["cards"].get(a["id"]) or {}
        raw = card.get("profile_kind_raw")
        pkind = pk_norm.get(raw, "unprofiled") if raw else "unprofiled"
        if not in_scope(a["id"]):
            for b in a["books"]:
                book_info[b["id"]] = {"author_id": a["id"], "year": b.get("year") if isinstance(b.get("year"), int) else None}
            continue
        attrs = {"profile_kind": pkind, "order": card.get("order"), "galaxy_rank": card_rank[a["id"]]}
        if pkind == "unprofiled" and KIND_HINT.search(a["name"]):
            attrs["kind_hint"] = "collection?"
        cid = add_node(node_kind[pkind], a["id"], a["name"], attrs, {"file": "author-file", "path": card.get("file") or ""})
        card_ids[a["id"]] = cid
        for bi, b in enumerate(a["books"]):
            year = b.get("year") if isinstance(b.get("year"), int) else None
            book_info[b["id"]] = {"author_id": a["id"], "year": year}
            bid = add_node("book", b["id"], b["title"], {"author_id": a["id"], "title": b["title"], "pub_year": year,
                           "year_status": "catalogued" if year is not None else "missing", "progress_status": b.get("progress_status"),
                           "order_in_card": bi}, {"file": "library-progress.json", "path": f"/authors/{ai}/books/{bi}"})
            add_edge("AUTHORED", cid, bid)

    # methods and strategies
    method_of, scope_variants = {}, []
    for mi, m in enumerate(lp["strategy_methods"]):
        if not in_scope(m["author_id"]):
            continue
        book, fam = m["method_id"].split(":", 1)
        d0 = defs[defs_index[m["variant_ids"][0]]] if m["variant_ids"] and m["variant_ids"][0] in defs_index else {}
        add_node("method", m["method_id"], d0.get("family_name") or fam,
                 {"book_id": book, "family": fam, "family_name": d0.get("family_name") or "", "enabled": m["enabled"],
                  "backtested": m["backtested"], "grouping_release": release}, {"file": "library-progress.json", "path": f"/strategy_methods/{mi}"})
        for v in m["variant_ids"]:
            method_of[v] = m["method_id"]
            scope_variants.append(v)
    toks = {fam: Tokenizer({k: s["aliases_regex"] for k, s in ont[fam].items() if s.get("aliases_regex")}) for fam in ("primitives", "concepts", "styles")}
    dmap = ont["direction_map"]
    text_edges = collections.defaultdict(lambda: {"rule_indexes": set(), "rule_kinds": set(), "surfaces": set(), "receipts": {}})

    def receipt(vid, path, text, s, e):
        q = text if len(text) <= QUOTE_MAX else text[max(0, min(s - 200, len(text) - QUOTE_MAX)):][:QUOTE_MAX]
        if len(q) < QUOTE_MIN:
            return None
        return {"source_kind": "vault_text", "source_ref_id": node_id("strategy", vid),
                "locator": {"field_path": path, "source_sha256": cat_sha}, "verbatim_quote": q, "evidence_type": "explicit", "status": "verified"}

    def tag(etype, fam, sid, vid, text, path, rkind, idx, allowed=None):
        found, coll = toks[fam].matches(text, allowed)
        for surface, kinds in coll:
            quarantine.append({"id": f"G5|{sid}|{path}|{surface}", "gate": "G5", "reason_code": "G5_alias_collision", "record_kind": "candidate",
                               "detail": f"'{surface}' matches {kinds}", "record": {"strategy": sid, "field_path": path, "surface": surface, "canonicals": kinds}})
        for k, s, e, surface in found:
            to = node_id({"primitives": "primitive", "concepts": "concept", "styles": "style"}[fam], k)
            te = text_edges[(etype, sid, to)]
            if idx is not None:
                te["rule_indexes"].add(idx)
            te["rule_kinds"].add(rkind)
            te["surfaces"].add(surface)
            r = receipt(vid, path, text, s, e)
            if r is None:
                quarantine.append({"id": f"G0|{sid}|{path}", "gate": "G0", "reason_code": "G0_schema", "record_kind": "receipt",
                                   "detail": "rule text shorter than 8 characters; no receipt", "record": {"strategy": sid, "field_path": path, "text": text}})
            else:
                te["receipts"][path] = r

    concept_all = sorted(k for k in ont["concepts"] if ont["concepts"][k].get("aliases_regex"))
    concept_non_exit = [k for k in concept_all if k != "stop_loss"]  # decision 2: stop_loss on X| lines only
    for vid in sorted(set(scope_variants)):
        if vid not in defs_index:
            quarantine.append({"id": f"G2|{vid}", "gate": "G2", "reason_code": "G2_orphan_key", "record_kind": "node", "record": {"variant_id": vid}})
            continue
        di = defs_index[vid]
        d = defs[di]
        gate = d.get("gate") or None
        attrs = {"book_id": d["book"], "method_id": method_of[vid], "name": d["name"], "variant_label": d.get("variant") or "",
                 "group": d.get("group") or "", "dir_raw": d.get("dir") or "", "status": d.get("status"),
                 "gate_verdict": gate.get("verdict") if isinstance(gate, dict) else None, "api_owner": d.get("api_owner")}
        if d.get("claim"):
            attrs["claim"] = dict(d["claim"], kind="book_reported")
        sid = add_node("strategy", vid, d["name"], attrs, {"file": "catalogue-definitions.json", "path": f"/{di}"})
        binfo = book_info.get(d["book"], {})
        add_edge("PUBLISHED_IN", sid, node_id("book", d["book"]), {"pub_year": binfo.get("year"),
                 "year_status": "catalogued" if binfo.get("year") is not None else "missing"})
        add_edge("MEMBER_OF", sid, node_id("method", *method_of[vid].split(":", 1)), {"grouping_release": release})
        add_edge("TRADES_DIRECTION", sid, node_id("direction", dmap.get(d.get("dir"), "unknown")), {"dir_raw": d.get("dir") or ""})
        for n, line in enumerate(d["rules"]):
            pre = line[:2]
            rkind = RULE_KIND.get(pre, "unprefixed")
            rid = add_node("rule", f"{vid}:{n}", (line[2:] if pre in RULE_KIND else line) or "(empty rule line)",
                           {"variant_id": vid, "index": n, "rule_kind": rkind, "text": line}, {"file": "catalogue-definitions.json", "path": f"/{di}/rules/{n}"})
            add_edge("HAS_RULE", sid, rid, {"index": n, "rule_kind": rkind})
            path = f"/rules/{n}"
            tag("USES_PRIMITIVE", "primitives", sid, vid, line, path, rkind, n)
            tag("HAS_CONCEPT", "concepts", sid, vid, line, path, rkind, n, concept_all if pre == "X|" else concept_non_exit)
            if pre == "A|":
                te = text_edges[("HAS_CONCEPT", sid, node_id("concept", "scale_in"))]
                te["rule_indexes"].add(n)
                te["rule_kinds"].add("add")
                te["surfaces"].add("A|")
                r = receipt(vid, path, line, 0, 2)
                if r:
                    te["receipts"][path] = r
            if pre == "E|":
                tag("HAS_STYLE", "styles", sid, vid, line, path, rkind, n)
        tag("HAS_STYLE", "styles", sid, vid, d["name"], "/name", "name", None)
    for (etype, sid, to), te in text_edges.items():
        if not te["receipts"]:
            quarantine.append({"id": f"G4|{edge_id(etype, sid, to)}", "gate": "G4", "reason_code": "G4_locator_missing", "record_kind": "edge",
                               "detail": "text-backed edge without a usable receipt", "record": {"type": etype, "from": sid, "to": to}})
            continue
        add_edge(etype, sid, to, {"rule_indexes": sorted(te["rule_indexes"]), "rule_kinds": sorted(te["rule_kinds"]), "surfaces": sorted(te["surfaces"])},
                 [te["receipts"][p] for p in sorted(te["receipts"], key=_path_key)])
    # Layer A HAS_STYLE: strategies with no style edge get the 'unclassified' hub (Layer B candidates)
    styled = {e["from"] for e in edges.values() if e["type"] == "HAS_STYLE"}
    for vid in sorted(set(scope_variants)):
        sid = node_id("strategy", vid)
        if sid in nodes and sid not in styled:
            add_edge("HAS_STYLE", sid, node_id("style", "unclassified"), {"rule_indexes": [], "rule_kinds": [], "surfaces": []})

    # runs
    summaries, cap_files = {}, {}
    runs_by_strategy = collections.defaultdict(list)
    need_by_cap = collections.defaultdict(set)
    for r in lp["measured_backtests"]:
        need_by_cap[r["evidence"]["capture_id"]].add(r["variant_id"])
    for ri, r in enumerate(lp["measured_backtests"]):
        if not in_scope(r.get("author_id")) or r["variant_id"] not in defs_index or node_id("strategy", r["variant_id"]) not in nodes:
            continue
        cap = r["evidence"]["capture_id"]
        if cap not in summaries:
            f = os.path.join(cfg["run_dir"], "captures", cap, "summary.json")
            cap_files[cap] = sha256_file(f)
            want = need_by_cap[cap]
            summaries[cap] = {x["id"]: (None if x.get("stats") is None else {k: x["stats"][k] for k in STATS_SUBSET if k in x["stats"]})
                              for x in load_json(f) if x["id"] in want}
        stats_full = summaries[cap].get(r["variant_id"])
        if stats_full is None:
            quarantine.append({"id": f"G2|{run_id(r['variant_id'], cap)}", "gate": "G2", "reason_code": "G2_orphan_key", "record_kind": "node",
                               "detail": "measured row has no stats in its capture summary", "record": {"variant_id": r["variant_id"], "capture_id": cap}})
            continue
        stats = {k: stats_full[k] for k in STATS_SUBSET if k in stats_full}
        ex = r.get("execution") or {}
        zero = all(_num0(ex.get(k)) for k in ("cost", "slippage", "rollover"))
        v, h = verdict_of(stats_full), holding_of(stats_full)
        rid = add_node("run", f"{r['variant_id']}@{cap}", f"{r['variant_id']} on {r['instrument']}",
                       {"variant_id": r["variant_id"], "capture_id": cap, "market": r["market"], "instrument": r["instrument"],
                        "run_settings": r.get("run_settings") or {}, "execution": ex, "zero_cost": zero, "stats": stats, "verdict": v,
                        "holding_bucket": h, "summary_sha256": cap_files[cap], "closed_trades": r["evidence"].get("closed_trades"), "kind": "simulated"},
                       {"file": "library-progress.json", "path": f"/measured_backtests/{ri}"})
        sid = node_id("strategy", r["variant_id"])
        iid = add_node("instrument", f"{r['market']}:{r['instrument']}", r["instrument"], {"market": r["market"], "instrument": r["instrument"]},
                       {"file": "library-progress.json", "path": f"/measured_backtests/{ri}/instrument"}) if expected_id("instrument", f"{r['market']}:{r['instrument']}") not in nodes else expected_id("instrument", f"{r['market']}:{r['instrument']}")
        mid = node_id("market", r["market"])
        if mid not in nodes:
            add_node("market", r["market"], {"india": "India", "us": "US"}.get(r["market"], r["market"]), {"market": r["market"]},
                     {"file": "library-progress.json", "path": f"/measured_backtests/{ri}/market"})
        add_edge("HAS_RUN", sid, rid)
        add_edge("RUN_ON", rid, iid)
        add_edge("INSTRUMENT_IN", iid, mid)
        add_edge("HAS_VERDICT", rid, node_id("verdict", v))
        add_edge("HOLDS_FOR", rid, node_id("holding_bucket", h))
        runs_by_strategy[sid].append(rid)

    # TESTED_IN (zero-cost runs; KG_SCHEMA.md 'Metric rollups')
    for sid, rids in sorted(runs_by_strategy.items()):
        by_m = collections.defaultdict(list)
        for rid in rids:
            by_m[nodes[rid]["attrs"]["market"]].append(rid)
        for mk, mr in sorted(by_m.items()):
            add_edge("TESTED_IN", sid, node_id("market", mk), tested_in_attrs(nodes, mr))

    files = {"nodes.jsonl": jsonl_bytes(nodes.values()), "edges.jsonl": jsonl_bytes(edges.values()),
             "quarantine.jsonl": jsonl_bytes(_dedupe(quarantine))}
    years = [{"id": node_id("book", n["key"]), "book_id": n["key"], "author_id": n["attrs"]["author_id"], "title": n["attrs"]["title"]}
             for n in nodes.values() if n["kind"] == "book" and n["attrs"]["pub_year"] is None]
    files["years-queue.jsonl"] = jsonl_bytes(years)
    files.update(ui_projection(nodes, edges, runs_by_strategy, release, len(lp["authors"])))

    inputs = [{"name": n, "path": p, "sha256": data["input_hashes"][n][0], "bytes": data["input_hashes"][n][1]} for n, p in sorted(data["paths"].items())]
    inputs.append({"name": "author-files", "path": cfg["authors_dir"], "sha256": data["author_files_digest"], "bytes": len(data["cards"])})
    cap_digest = sha256_bytes("".join(f"{c}:{h}\n" for c, h in sorted(cap_files.items())).encode())
    inputs.append({"name": "captures-summary", "path": os.path.join(cfg["run_dir"], "captures"), "sha256": cap_digest, "bytes": len(cap_files)})
    inputs.sort(key=lambda i: i["name"])
    scope = {"authors": scope_authors} if scope_authors else {}
    pack_id = f"{release}-{sha256_bytes(canon({'inputs': {i['name']: i['sha256'] for i in inputs}, 'scope': scope}).encode())[:8]}"
    outputs = {k: {"sha256": sha256_bytes(v), "lines": v.count(b"\n")} for k, v in sorted(files.items())}
    counts = {"nodes": dict(sorted(collections.Counter(n["kind"] for n in nodes.values()).items())),
              "edges": dict(sorted(collections.Counter(e["type"] for e in edges.values()).items())),
              "quarantine": dict(sorted(collections.Counter(q["reason_code"] for q in _dedupe(quarantine)).items()))}
    capman = data["capman"]
    stamp = cfg.get("stamp")
    stamp_sha = None
    if stamp and os.path.exists(stamp):
        st = load_json(stamp)
        if os.path.normpath(st.get("source_run", "")) == os.path.normpath(cfg["run_dir"]):
            stamp_sha = sha256_file(stamp)
    manifest = {"pack_id": pack_id, "schema_version": 1, "ontology_version": ont["ontology_version"], "release": release,
                "capture_run": {"path": cfg["run_dir"], "stamp_sha256": stamp_sha,
                                "capture_manifest_sha256": data["input_hashes"]["CAPTURE-MANIFEST.json"][0],
                                "binary_sha256": ((capman.get("engines_before") or {}).get("in") or {}).get("elf_sha256", "")},
                "builder": {"git_commit": _git_commit(), "script": "Context/guru/tools/graph_pipeline/build_layer_a.py", "code_sha256": code_sha256()},
                "inputs": inputs, "outputs": outputs, "counts": counts, "scope": scope,
                "content_sha256": sha256_bytes(canon(outputs).encode()), "gates": {"report": "GATES.json"}}
    return files, manifest


def tested_in_attrs(nodes, rids):
    zero = [r for r in rids if nodes[r]["attrs"]["zero_cost"]]
    vc = collections.Counter(nodes[r]["attrs"]["verdict"] for r in zero)
    hc = collections.Counter(nodes[r]["attrs"]["holding_bucket"] for r in zero)
    vcounts = {k: vc.get(k, 0) for k in ("significant", "no_edge", "thin_data")}
    return {"runs": len(zero), "excluded_nonzero_cost": len(rids) - len(zero),
            "instruments": len({nodes[r]["attrs"]["instrument"] for r in zero}), "verdict_counts": vcounts,
            "rollup_verdict": rollup_verdict(vcounts) if zero else None,
            "significant_label": significant_label(vcounts["significant"], len(zero)),
            "holding_counts": {k: hc.get(k, 0) for k in ("le5", "6to20", "gt20", "unknown")},
            "post_pub_decay": {"status": "not_computed"}}


def market_rollups(nodes, rids):
    """{india, us, all} -> metric_rollup over zero-cost runs."""
    zero = [nodes[r] for r in sorted(rids) if nodes[r]["attrs"]["zero_cost"]]
    out = {}
    for mk in ("india", "us", "all"):
        sel = [(n["id"], n["attrs"]["stats"], n["attrs"]["verdict"]) for n in zero if mk == "all" or n["attrs"]["market"] == mk]
        out[mk] = metric_rollup(sel)
    out["excluded_nonzero_cost"] = sum(1 for r in rids if not nodes[r]["attrs"]["zero_cost"])
    return out


# ---------------------------------------------------------------- UI projection

def _fib_sphere(i, n, radius):
    if n <= 1:
        return (0.0, 0.0, 0.0) if radius == 0 else (radius, 0.0, 0.0)
    y = 1 - (i / (n - 1)) * 2
    r = math.sqrt(max(0.0, 1 - y * y))
    th = math.pi * (3 - math.sqrt(5)) * i
    return (math.cos(th) * r * radius, y * radius, math.sin(th) * r * radius)


def _ring(cx, cy, cz, i, n, radius, tilt=0.0):
    a = 2 * math.pi * i / max(n, 1)
    return (cx + radius * math.cos(a), cy + radius * math.sin(a) * math.cos(tilt), cz + radius * math.sin(a) * math.sin(tilt))


def ui_projection(nodes, edges, runs_by_strategy, release, total_cards):
    """ui/graph.json (cards, books, methods, strategies, hubs; strategy-level edges; layouts; rollups) + ui/detail shards."""
    keep_kinds = ("guru", "collection", "book", "method", "strategy", "primitive", "concept", "style", "holding_bucket", "direction",
                  "verdict", "market")
    ids = sorted(n for n in nodes if nodes[n]["kind"] in keep_kinds)
    pos3, pos2 = {}, {}
    cards = sorted((n for n in ids if nodes[n]["kind"] in ("guru", "collection")), key=lambda n: nodes[n]["attrs"]["galaxy_rank"])
    hubs = [n for n in ids if nodes[n]["kind"] in ("primitive", "concept", "style", "holding_bucket", "direction", "verdict", "market")]
    for i, h in enumerate(hubs):
        pos3[h] = _fib_sphere(i, len(hubs), 60.0)
        pos2[h] = (60.0 * math.cos(2 * math.pi * i / len(hubs)), 60.0 * math.sin(2 * math.pi * i / len(hubs)), 0.0)
    books_of = collections.defaultdict(list)
    for e in edges.values():
        if e["type"] == "AUTHORED":
            books_of[e["from"]].append(e["to"])
    strat_of_book, meth_of_book = collections.defaultdict(list), collections.defaultdict(set)
    for e in edges.values():
        if e["type"] == "PUBLISHED_IN":
            strat_of_book[e["to"]].append(e["from"])
        if e["type"] == "MEMBER_OF":
            meth_of_book[node_id("book", nodes[e["to"]]["attrs"]["book_id"])].add(e["to"])
    for c in cards:
        rank = nodes[c]["attrs"]["galaxy_rank"]
        cx, cy, cz = _fib_sphere(rank, total_cards, 600.0)
        pos3[c] = (cx, cy, cz)
        g = 2.399963229728653 * rank
        px, py = 40.0 * math.sqrt(rank + 4) * math.cos(g) * 4, 40.0 * math.sqrt(rank + 4) * math.sin(g) * 4
        pos2[c] = (px, py, 0.0)
        bl = sorted(books_of[c], key=lambda b: nodes[b]["attrs"]["order_in_card"])
        for bi, b in enumerate(bl):
            pos3[b] = _ring(cx, cy, cz, bi, len(bl), 70.0, tilt=0.6)
            pos2[b] = _ring(px, py, 0.0, bi, len(bl), 70.0)
            ms = sorted(meth_of_book[b])
            for mi, m in enumerate(ms):
                pos3[m] = _ring(*pos3[b], mi, len(ms), 10.0, tilt=1.1)
                pos2[m] = _ring(pos2[b][0], pos2[b][1], 0.0, mi, len(ms), 10.0)
            ss = sorted(strat_of_book[b])
            for si, s in enumerate(ss):
                pos3[s] = _ring(*pos3[b], si, len(ss), 18.0, tilt=0.3 + (si % 3) * 0.5)
                pos2[s] = _ring(pos2[b][0], pos2[b][1], 0.0, si, len(ss), 18.0)
    runs_of = collections.defaultdict(list)
    for s, rs in runs_by_strategy.items():
        runs_of[s] = rs
    book_runs = collections.defaultdict(list)
    for b, ss in strat_of_book.items():
        for s in ss:
            book_runs[b].extend(runs_of.get(s, []))
    card_runs = {c: [r for b in books_of[c] for r in book_runs.get(b, [])] for c in cards}
    style_of = collections.defaultdict(list)
    hold_dir = {}
    for e in edges.values():
        if e["type"] == "HAS_STYLE":
            style_of[e["from"]].append(nodes[e["to"]]["key"])
        if e["type"] == "TRADES_DIRECTION":
            hold_dir[e["from"]] = nodes[e["to"]]["key"]
    tested_of = collections.defaultdict(dict)
    for e in edges.values():
        if e["type"] == "TESTED_IN":
            t = e["attrs"]
            tested_of[e["from"]][nodes[e["to"]]["key"]] = {k: t[k] for k in UI_TESTED_KEYS}
    out_nodes = []
    for n in ids:
        nd = nodes[n]
        rec = {"id": n, "kind": nd["kind"], "label": nd["label"], "p3": [round(x, 2) + 0.0 for x in pos3.get(n, (0.0, 0.0, 0.0))],
               "p2": [round(x, 2) + 0.0 for x in pos2.get(n, (0.0, 0.0, 0.0))[:2]]}
        if nd["kind"] in ("guru", "collection"):
            rec["galaxy"] = n
            rec["profile_kind"] = nd["attrs"]["profile_kind"]
            rec["rollups"] = market_rollups(nodes, card_runs[n])
        elif nd["kind"] == "book":
            rec["galaxy"] = node_id("guru" if node_id("guru", nd["attrs"]["author_id"]) in nodes else "collection", nd["attrs"]["author_id"])
            rec["pub_year"] = nd["attrs"]["pub_year"]
            rec["rollups"] = market_rollups(nodes, book_runs.get(n, []))
        elif nd["kind"] in ("strategy", "method"):
            b = node_id("book", nd["attrs"]["book_id"])
            rec["book"] = b
            if nd["kind"] == "strategy":
                rec["styles"] = sorted(style_of[n])
                rec["direction"] = hold_dir.get(n)
                rec["rollups"] = market_rollups(nodes, runs_of.get(n, []))
                if tested_of.get(n):
                    rec["tested"] = tested_of[n]
        out_nodes.append(rec)
    ui_types = ("AUTHORED", "PUBLISHED_IN", "MEMBER_OF", "USES_PRIMITIVE", "HAS_CONCEPT", "HAS_STYLE", "TRADES_DIRECTION", "TESTED_IN")
    index = {r["id"]: i for i, r in enumerate(out_nodes)}
    ui_edges = sorted([ui_types.index(e["type"]), index[e["from"]], index[e["to"]], 1 if e["evidence_type"] in ("explicit", "derived") and e["status"] == "verified" else 0]
                      for e in edges.values() if e["type"] in ui_types and e["from"] in index and e["to"] in index)
    graph = {"format": 1, "release": release, "edge_types": list(ui_types), "edge_tuple": ["type_index", "from_index", "to_index", "solid"],
             "nodes": out_nodes, "edges": ui_edges, "rollup_definition": "docs/kg/KG_SCHEMA.md#metric-rollups"}
    files = {"ui/graph.json": json_bytes(graph)}
    shards = collections.defaultdict(dict)
    rules_of, receipts_of = collections.defaultdict(list), collections.defaultdict(dict)
    for e in edges.values():
        if e["type"] == "HAS_RULE":
            rules_of[e["from"]].append(nodes[e["to"]])
        if e["receipts"]:
            receipts_of[e["from"]][e["id"]] = e["receipts"]
    for n in ids:
        if nodes[n]["kind"] != "strategy":
            continue
        det = {"rules": [{"index": r["attrs"]["index"], "kind": r["attrs"]["rule_kind"], "text": r["attrs"]["text"]} for r in sorted(rules_of[n], key=lambda r: r["attrs"]["index"])],
               "runs": [{"id": r, "instrument": nodes[r]["attrs"]["instrument"], "market": nodes[r]["attrs"]["market"], "verdict": nodes[r]["attrs"]["verdict"],
                         "holding": nodes[r]["attrs"]["holding_bucket"], "zero_cost": nodes[r]["attrs"]["zero_cost"], **nodes[r]["attrs"]["stats"]} for r in sorted(runs_of.get(n, []))],
               "receipts": receipts_of.get(n, {})}
        shards[shard_of(n)][n] = det
    for sh, body in sorted(shards.items()):
        files[f"ui/detail/{sh}.json"] = json_bytes(body)
    return files


# ---------------------------------------------------------------- helpers

def _path_key(p):
    return [int(x) if x.isdigit() else x for x in p.strip("/").split("/")]


def _num0(x):
    try:
        return float(x) == 0
    except (TypeError, ValueError):
        return x in (None, "")


def _dedupe(q):
    seen = {}
    for r in q:
        seen.setdefault(r["id"], r)
    return list(seen.values())


def code_sha256():
    files = sorted(glob.glob(os.path.join(HERE, "*.py")) + glob.glob(os.path.join(HERE, "schemas", "*.json")))
    return sha256_bytes("".join(f"{os.path.relpath(f, HERE)}:{sha256_file(f)}\n" for f in files).encode())


def _git_commit():
    try:
        out = subprocess.run(["git", "-C", HERE, "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
        dirty = subprocess.run(["git", "-C", HERE, "status", "--porcelain", "--", "."], capture_output=True, text=True).stdout.strip()
        return out + ("+dirty" if dirty else "")
    except (OSError, subprocess.CalledProcessError):
        return "unknown"


def write_pack(out_dir, files, manifest, built_at=None):
    os.makedirs(out_dir, exist_ok=True)
    for rel, b in files.items():
        p = os.path.join(out_dir, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "wb") as f:
            f.write(b)
    m = dict(manifest, built_at=built_at or datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"))
    with open(os.path.join(out_dir, "MANIFEST.json"), "wb") as f:
        f.write((json.dumps(m, sort_keys=True, indent=1, ensure_ascii=False) + "\n").encode())


def cli_cfg(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--run-dir", required=True)
    ap.add_argument("--authors-dir", required=True)
    ap.add_argument("--ontology", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--author", action="append", default=[])
    ap.add_argument("--stamp")
    a = ap.parse_args(argv)
    return {"run_dir": os.path.abspath(a.run_dir), "authors_dir": os.path.abspath(a.authors_dir), "ontology": os.path.abspath(a.ontology),
            "authors": a.author, "stamp": a.stamp and os.path.abspath(a.stamp)}, os.path.abspath(a.out)


def main(argv=None):
    cfg, out = cli_cfg(argv)
    files, manifest = build(cfg)
    final = os.path.join(out, manifest["pack_id"])
    write_pack(final, files, manifest)
    print(final)
    return 0


if __name__ == "__main__":
    sys.exit(main())
