"""Builder and gate tests on a small synthetic snapshot (no live data). Run: python3 -m unittest discover -s tests -v"""
import json
import os
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
PIPE = os.path.dirname(HERE)
REPO = os.path.abspath(os.path.join(PIPE, "..", "..", "..", ".."))
sys.path.insert(0, PIPE)
import build_layer_a as B  # noqa: E402
import verify_graph as V  # noqa: E402
from common import (Tokenizer, expected_id, holding_of, jsonl_bytes, median, metric_rollup, node_id, round6,  # noqa: E402
                    run_id, verdict_of)

ONTOLOGY = os.path.join(REPO, "docs", "kg", "ONTOLOGY.json")


def dump(obj, path):
    with open(path, "w", encoding="utf-8") as f:
        json.dump(obj, f)


def write(path, data):
    with open(path, "wb" if isinstance(data, bytes) else "w") as f:
        f.write(data)


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def stats(**kw):
    base = {"trades": 40, "t_stat": 1.0, "sharpe": 0.5, "cagr": 0.05, "max_dd": -0.2, "win_rate": 0.55, "avg_bars": 4}
    base.update(kw)
    return {k: v for k, v in base.items() if v != "MISSING"}


def make_fixture(root):
    run = os.path.join(root, "runs", "rel-test")
    os.makedirs(os.path.join(run, "captures", "cap-in"))
    os.makedirs(os.path.join(run, "captures", "cap-us"))
    defs = [
        {"id": "v1", "name": "RSI two dip", "group": "G", "dir": "Long", "status": "live", "book": "b1", "family": "fam a", "family_name": "Fam A",
         "variant": "v1", "rules": ["F|Close > 200-day SMA", "E|RSI(2) < 10; buy on the close", "A|Buy a 2nd unit on the close",
                                    "X|Sell on the close when RSI(2) > 70 or a stop is hit"], "notes": "p.12", "claim": None, "gate": None, "api_owner": "connors"},
        {"id": "v2", "name": "EMA trend", "group": "G", "dir": "Long/Short", "status": "live", "book": "b1", "family": "fam a", "family_name": "Fam A",
         "variant": "v2", "rules": ["E|Close crosses above the 20-day exponential moving average", "X|Exit with a stop below the entry day low"],
         "notes": "", "claim": {"trades": "10", "win": "60%", "avg": "1%", "hold": "3 days", "period": "x"}, "gate": {"verdict": "unverified"}, "api_owner": "connors"},
        {"id": "v3", "name": "Quiet", "group": "G", "dir": "Short vol", "status": "needs_data", "book": "b2", "family": "f~b c", "family_name": "F",
         "variant": "", "rules": [], "notes": "", "claim": None, "gate": None, "api_owner": "connors"},
        {"id": "z1", "name": "Other author", "group": "G", "dir": "Long", "status": "live", "book": "b9", "family": "z", "family_name": "Z",
         "variant": "", "rules": ["E|Buy"], "notes": "", "claim": None, "gate": None, "api_owner": "connors"},
    ]
    ev = lambda cap, n: {"capture_id": cap, "closed_trades": n}  # noqa: E731
    zero = {"cost": "0", "slippage": "0", "rollover": "0"}
    lp = {
        "authors": [
            {"id": "a1", "name": "Ann Example", "books": [{"id": "b1", "title": "Book One", "year": 2001, "progress_status": "BACKTESTED"},
                                                         {"id": "b2", "title": "Book Two", "year": None, "progress_status": "IN PROGRESS"}]},
            {"id": "a2", "name": "Example Software", "books": [{"id": "b9", "title": "Pack", "year": 1999, "progress_status": "BACKTESTED"}]},
        ],
        "strategy_methods": [
            {"method_id": "b1:fam a", "book_id": "b1", "author_id": "a1", "variant_ids": ["v1", "v2"], "enabled": True, "backtested": True},
            {"method_id": "b2:f~b c", "book_id": "b2", "author_id": "a1", "variant_ids": ["v3"], "enabled": False, "backtested": False},
            {"method_id": "b9:z", "book_id": "b9", "author_id": "a2", "variant_ids": ["z1"], "enabled": True, "backtested": True},
        ],
        "measured_backtests": [
            {"author_id": "a1", "variant_id": "v1", "market": "india", "instrument": "NIFTY 50", "execution": zero, "run_settings": {}, "evidence": ev("cap-in", 40)},
            {"author_id": "a1", "variant_id": "v1", "market": "us", "instrument": "S&P 500 (Norgate $SPX)", "execution": zero, "run_settings": {}, "evidence": ev("cap-us", 12)},
            {"author_id": "a1", "variant_id": "v2", "market": "india", "instrument": "NIFTY 50", "execution": {"cost": "3", "slippage": "0", "rollover": "0"}, "run_settings": {}, "evidence": ev("cap-in", 50)},
            {"author_id": "a2", "variant_id": "z1", "market": "us", "instrument": "SPY", "execution": zero, "run_settings": {}, "evidence": ev("cap-us", 30)},
        ],
    }
    dump(defs, os.path.join(run, "catalogue-definitions.json"))
    dump(lp, os.path.join(run, "library-progress.candidate.json"))
    dump({"engines_before": {"in": {"elf_sha256": "0" * 64}}}, os.path.join(run, "CAPTURE-MANIFEST.json"))
    dump([{"id": "v1", "stats": stats(t_stat=2.5)}, {"id": "v2", "stats": stats(trades=50, cagr=0.2)}, {"id": "v3", "blocked": True}],
         os.path.join(run, "captures", "cap-in", "summary.json"))
    dump([{"id": "v1", "stats": stats(trades=12, cagr=None, t_stat=None)}, {"id": "z1", "stats": stats(trades=30)}],
         os.path.join(run, "captures", "cap-us", "summary.json"))
    authors = os.path.join(root, "authors")
    os.makedirs(authors)
    write(os.path.join(authors, "a1.ts"), "export default {\n  order: 10,\n  author: { id: 'a1', name: 'Ann Example', books: [] },\n"
                                                  "  profile: {\n    \"kind\": \"organisation\", \"mastery\": [], \"summary\": \"x\"\n  }\n};\n")
    write(os.path.join(authors, "a2.ts"), "export default {\n  order: 20,\n  author: { id: 'a2', name: 'Example Software', books: [] }\n};\n")
    return {"run_dir": run, "authors_dir": authors, "ontology": ONTOLOGY, "authors": ["a1"], "stamp": None}


class Rules(unittest.TestCase):
    def test_verdict_matches_runtime_js(self):
        self.assertEqual(verdict_of({"trades": 29, "t_stat": 9}), "thin_data")
        self.assertEqual(verdict_of({"trades": None, "t_stat": 9}), "thin_data")       # JS null < 30 is true
        self.assertEqual(verdict_of({"t_stat": 2.5}), "significant")                     # undefined < 30 is false
        self.assertEqual(verdict_of({"trades": 30, "t_stat": 2}), "significant")
        self.assertEqual(verdict_of({"trades": 30, "t_stat": None}), "no_edge")
        self.assertEqual(verdict_of({"trades": 30}), "no_edge")
        self.assertEqual(verdict_of({"trades": 30, "t_stat": 1.99}), "no_edge")

    def test_holding(self):
        self.assertEqual([holding_of({"avg_bars": b}) for b in (5, 5.01, 20, 21)], ["le5", "6to20", "6to20", "gt20"])
        self.assertEqual(holding_of({"avg_bars": None}), "unknown")
        self.assertEqual(holding_of({}), "unknown")

    def test_median_and_rounding(self):
        self.assertEqual(median([3, 1, 2]), 2.0)
        self.assertEqual(median([1, 2, 3, 4]), 2.5)
        self.assertEqual(median([0.1, 0.2]), 0.15)
        self.assertIsNone(median([]))
        self.assertEqual(round6(0.0000005), 0.0)          # half-even
        self.assertEqual(round6(0.0000015), 0.000002)
        self.assertEqual(str(round6(-0.0000001)), "0.0")  # no negative zero

    def test_rollup_best_and_nulls(self):
        runs = [("run:b", {"cagr": 0.3, "sharpe": 1.0}, "significant"), ("run:a", {"cagr": 0.3, "sharpe": None}, "no_edge"),
                ("run:c", {"cagr": None}, "thin_data")]
        r = metric_rollup(runs)
        self.assertEqual((r["best_cagr"], r["best_cagr_run"]), (0.3, "run:a"))  # tie -> smallest run id
        self.assertEqual(r["best_sharpe_run"], "run:b")
        self.assertEqual(r["null_counts"]["cagr"], 1)
        self.assertEqual(r["null_counts"]["sharpe"], 2)
        self.assertEqual((r["significant_runs"], r["total_runs"], r["significant_label"]), (1, 3, "1/3 significant"))
        self.assertIsNone(metric_rollup([])["median_cagr"])

    def test_shard_matches_browser_fnv1a(self):
        from common import shard_of
        self.assertEqual(shard_of(""), "c5")          # FNV-1a offset basis 0x811c9dc5
        self.assertEqual(shard_of("strategy:f1a"), shard_of("strategy:f1a"))
        self.assertEqual(len({shard_of(f"strategy:s{i}") for i in range(2000)}), 256)

    def test_ids(self):
        self.assertEqual(node_id("method", "kdta_breadth", "zweig breadth thrust"), "method:kdta_breadth:zweig%20breadth%20thrust")
        self.assertEqual(expected_id("method", "b2:f~b c"), "method:b2:f~b%20c")
        self.assertEqual(expected_id("instrument", "india:basket:nifty50:RELIANCE"), "instrument:india:basket%3Anifty50%3ARELIANCE")
        self.assertEqual(run_id("v1", "kestner-in-RELIANCE-x"), "run:v1@kestner-in-RELIANCE-x")
        self.assertEqual(expected_id("holding_bucket", "le5"), "holding:le5")

    def test_tokenizer_longest_and_collision(self):
        with open(ONTOLOGY) as fh:
            ont = json.load(fh)
        t = Tokenizer({k: s["aliases_regex"] for k, s in ont["primitives"].items()})
        found, coll = t.matches("Close crosses the 20-day exponential moving average")
        self.assertEqual([f[0] for f in found], ["ema"])
        self.assertFalse(coll)
        _, coll = Tokenizer({"a": r"\bfoo\b", "b": r"\bfoo\b"}).matches("foo")
        self.assertEqual(coll, [("foo", ["a", "b"])])


class Patterns(unittest.TestCase):
    """Ontology v3 pattern fixes (user decision, 2 Dec 2026)."""
    @classmethod
    def setUpClass(cls):
        ont = load(ONTOLOGY)
        cls.styles = Tokenizer({k: s["aliases_regex"] for k, s in ont["styles"].items() if s.get("aliases_regex")})
        cls.prims = Tokenizer({k: s["aliases_regex"] for k, s in ont["primitives"].items()})

    def surface(self, tok, text, canon):
        return [s for k, _, _, s in tok.matches(text)[0] if k == canon]

    def test_threshold_whole_number(self):
        self.assertEqual(self.surface(self.styles, "E|The Weekly 2-period RSI of the stock is below 20.", "mean_reversion"),
                         ["RSI of the stock is below 20"])

    def test_threshold_decimal(self):
        self.assertEqual(self.surface(self.styles, "E|RSI(2) below 2.5; buy on the close", "mean_reversion"), ["RSI(2) below 2.5"])
        self.assertEqual(self.surface(self.styles, "E|RSI(4) above 75.5", "mean_reversion"), ["RSI(4) above 75.5"])

    def test_may_is_a_month(self):
        self.assertEqual(self.surface(self.prims, "E|Buy on the first trading day of May", "calendar"), ["May"])
        self.assertEqual(self.surface(self.prims, "X|You may exit early", "calendar"), [])
        self.assertEqual(self.surface(self.prims, "E|Hold from November to April", "calendar"), ["November", "April"])


class Pack(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.mkdtemp()
        cls.cfg = make_fixture(cls.tmp)
        files, man = B.build(cls.cfg)
        cls.pack = os.path.join(cls.tmp, "pack")
        B.write_pack(cls.pack, files, man, built_at="2026-01-01T00:00:00Z")
        cls.files, cls.man = files, man

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp)

    def nodes(self):
        return {n["id"]: n for n in V.read_jsonl(os.path.join(self.pack, "nodes.jsonl"))[1]}

    def edges(self):
        return {e["id"]: e for e in V.read_jsonl(os.path.join(self.pack, "edges.jsonl"))[1]}

    def test_all_gates_pass(self):
        rep = V.verify(self.pack)
        self.assertTrue(rep["pass"], json.dumps({k: v["failures"] for k, v in rep["gates"].items() if not v["pass"]}, indent=1))

    def test_deterministic(self):
        files2, man2 = B.build(self.cfg)
        self.assertEqual(files2, self.files)
        self.assertEqual(man2["pack_id"], self.man["pack_id"])

    def test_scope_and_kinds(self):
        n = self.nodes()
        self.assertEqual(n["collection:a1"]["attrs"]["profile_kind"], "organization")  # organisation normalised
        self.assertNotIn("guru:a2", n)  # out of scope
        self.assertIn("method:b2:f~b%20c", n)
        self.assertEqual(n["book:b2"]["attrs"]["year_status"], "missing")
        yq = V.read_jsonl(os.path.join(self.pack, "years-queue.jsonl"))[1]
        self.assertEqual([r["book_id"] for r in yq], ["b2"])
        self.assertEqual(n["run:v1@cap-us"]["attrs"]["verdict"], "thin_data")
        self.assertFalse(n["run:v2@cap-in"]["attrs"]["zero_cost"])

    def test_unprofiled_hint(self):
        cfg = dict(self.cfg, authors=["a2"])
        files, _ = B.build(cfg)
        n = {json.loads(l)["id"]: json.loads(l) for l in files["nodes.jsonl"].decode().splitlines()}
        self.assertEqual(n["guru:a2"]["attrs"]["profile_kind"], "unprofiled")
        self.assertEqual(n["guru:a2"]["attrs"]["kind_hint"], "collection?")

    def test_text_edges(self):
        e = self.edges()
        self.assertIn("USES_PRIMITIVE|strategy:v1|primitive:rsi", e)
        self.assertIn("USES_PRIMITIVE|strategy:v2|primitive:ema", e)
        self.assertNotIn("USES_PRIMITIVE|strategy:v2|primitive:sma", e)  # longest match wins
        self.assertIn("HAS_CONCEPT|strategy:v1|concept:scale_in", e)
        sl = e["HAS_CONCEPT|strategy:v1|concept:stop_loss"]
        self.assertEqual(sl["attrs"]["rule_kinds"], ["exit"])  # decision 2: X| lines only
        self.assertIn("HAS_STYLE|strategy:v1|style:mean_reversion", e)
        self.assertIn("HAS_STYLE|strategy:v3|style:unclassified", e)
        r = e["USES_PRIMITIVE|strategy:v1|primitive:rsi"]["receipts"][0]
        self.assertEqual(r["locator"]["field_path"], "/rules/1")
        self.assertEqual(r["source_kind"], "vault_text")

    def test_rollups(self):
        ui = load(os.path.join(self.pack, "ui", "graph.json"))
        nodes = {u["id"]: u for u in ui["nodes"]}
        b1 = nodes["book:b1"]["rollups"]
        self.assertEqual(b1["excluded_nonzero_cost"], 1)          # v2 run had cost 3
        self.assertEqual(b1["all"]["total_runs"], 2)
        self.assertEqual(b1["all"]["null_counts"]["cagr"], 1)
        self.assertEqual(b1["all"]["median_cagr"], 0.05)
        self.assertEqual(b1["india"]["significant_label"], "1/1 significant")
        self.assertEqual(nodes["strategy:v1"]["tested"]["us"]["significant_label"], "0/1 significant")
        self.assertEqual(nodes["strategy:v1"]["tested"]["india"]["verdict_counts"]["significant"], 1)
        t = self.edges()["TESTED_IN|strategy:v1|market:us"]["attrs"]
        self.assertEqual((t["rollup_verdict"], t["significant_label"]), ("thin_data", "0/1 significant"))
        self.assertEqual(t["post_pub_decay"], {"status": "not_computed"})

    # ---- each gate must catch its own failure
    def tampered(self, fn, which="edges"):
        d = os.path.join(self.tmp, "t-" + self._testMethodName)
        shutil.copytree(self.pack, d)
        path = os.path.join(d, which + ".jsonl")
        recs = V.read_jsonl(path)[1]
        recs = fn(recs)
        write(path, jsonl_bytes(recs))
        return V.verify(d)["gates"]

    def test_g4_catches_bad_quote(self):
        def f(recs):
            for e in recs:
                if e["receipts"]:
                    e["receipts"][0]["verbatim_quote"] = "this text is not in the record"
                    break
            return recs
        g = self.tampered(f)
        self.assertFalse(g["G4"]["pass"])
        self.assertFalse(g["G0"]["pass"])  # output hash no longer matches MANIFEST

    def test_g2_catches_dangling(self):
        g = self.tampered(lambda r: r + [dict(r[0], id="AUTHORED|collection:a1|book:nope", to="book:nope")])
        self.assertFalse(g["G2"]["pass"])

    def test_g1_catches_noncanonical(self):
        def f(recs):
            recs[0]["id"] = recs[0]["id"] + "x"
            return recs
        self.assertFalse(self.tampered(f, "nodes")["G1"]["pass"])

    def test_g3_catches_unknown_term(self):
        def f(recs):
            for n in recs:
                if n["kind"] == "primitive":
                    n["key"], n["id"] = "magic", "primitive:magic"
                    break
            return recs
        self.assertFalse(self.tampered(f, "nodes")["G3"]["pass"])

    def test_g5_catches_wrong_surface(self):
        def f(recs):
            for e in recs:
                if e["type"] == "USES_PRIMITIVE":
                    e["attrs"]["surfaces"] = ["MACD"]
                    break
            return recs
        self.assertFalse(self.tampered(f)["G5"]["pass"])

    def test_g6_catches_verdict_mismatch(self):
        def f(recs):
            for n in recs:
                if n["kind"] == "run":
                    n["attrs"]["verdict"] = "significant" if n["attrs"]["verdict"] != "significant" else "no_edge"
                    break
            return recs
        self.assertFalse(self.tampered(f, "nodes")["G6"]["pass"])

    def test_g7_drift_with_same_inputs(self):
        d = os.path.join(self.tmp, "prev")
        shutil.copytree(self.pack, d)
        m = load(os.path.join(d, "MANIFEST.json"))
        m["counts"]["edges"]["HAS_RULE"] += 5
        dump(m, os.path.join(d, "MANIFEST.json"))
        self.assertFalse(V.verify(self.pack, previous=d)["gates"]["G7"]["pass"])

    def test_g8_catches_changed_input(self):
        d = os.path.join(self.tmp, "g8")
        shutil.copytree(self.tmp, d, ignore=shutil.ignore_patterns("t-*", "g8", "prev"))
        m = load(os.path.join(d, "pack", "MANIFEST.json"))
        swap = lambda s: s.replace(self.tmp, d) if isinstance(s, str) else s  # noqa: E731
        m["capture_run"]["path"] = swap(m["capture_run"]["path"])
        for i in m["inputs"]:
            i["path"] = swap(i["path"])
        dump(m, os.path.join(d, "pack", "MANIFEST.json"))
        cat = os.path.join(d, "runs", "rel-test", "catalogue-definitions.json")
        defs = load(cat)
        defs[0]["rules"][1] = "E|RSI(2) < 5; buy on the close"
        dump(defs, cat)
        self.assertFalse(V.verify(os.path.join(d, "pack"))["gates"]["G8"]["pass"])


if __name__ == "__main__":
    unittest.main()
