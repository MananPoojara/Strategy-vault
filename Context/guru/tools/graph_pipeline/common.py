"""Shared helpers for the Strategy Vault knowledge-graph pack (docs/kg/KG_SCHEMA.md, docs/kg/ONTOLOGY.json).

Deterministic by construction: canonical JSON, sorted records, no wall-clock time inside records.
Standard library only (jsonschema is used by verify_graph.py when available).
"""
import hashlib
import json
import math
import re
import unicodedata
from decimal import Decimal, ROUND_HALF_EVEN
from urllib.parse import quote

HERE = __import__("os").path.dirname(__import__("os").path.abspath(__file__))

# ---------------------------------------------------------------- canonical JSON / hashing

def canon(obj):
    """One canonical JSON text: sorted keys, compact separators, UTF-8, no NaN."""
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)


def load_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def read_text(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def shard_of(text):
    """FNV-1a 32-bit over UTF-8, low byte as 2 hex digits (ui/detail shard; same function in the browser, which has no
    crypto.subtle on a plain-HTTP LAN origin)."""
    h = 0x811C9DC5
    for b in text.encode("utf-8"):
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return f"{h & 0xFF:02x}"


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def sha256_file(path, chunk=1 << 20):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(chunk), b""):
            h.update(block)
    return h.hexdigest()


def jsonl_bytes(records):
    """Records sorted by id, one canonical line each, LF, final newline (empty file = b'')."""
    lines = [canon(r) for r in sorted(records, key=lambda r: r["id"])]
    return ("".join(line + "\n" for line in lines)).encode("utf-8")


def json_bytes(obj):
    return (canon(obj) + "\n").encode("utf-8")

# ---------------------------------------------------------------- ids

PREFIX = {"holding_bucket": "holding"}  # every other kind uses its own name as the prefix
KIND_OF_PREFIX = {v: k for k, v in PREFIX.items()}


def enc(part):
    """RFC 3986 percent-encoding; unreserved A-Za-z0-9-._~ kept."""
    return quote(str(part), safe="-._~")


def node_id(kind, *parts):
    return PREFIX.get(kind, kind) + ":" + ":".join(enc(p) for p in parts)


def run_id(variant_id, capture_id):
    return "run:" + enc(variant_id) + "@" + enc(capture_id)


def key_parts(kind, key):
    """Split a node's raw `key` into the parts its id is built from (KG_SCHEMA.md 'ID formats')."""
    if kind in ("method", "instrument"):
        return key.split(":", 1)
    if kind == "rule":
        v, n = key.rsplit(":", 1)
        return [v, n]
    return [key]


def expected_id(kind, key):
    if kind == "run":
        v, c = key.split("@", 1)
        return run_id(v, c)
    return node_id(kind, *key_parts(kind, key))


def edge_id(etype, frm, to):
    return f"{etype}|{frm}|{to}"

# ---------------------------------------------------------------- numbers

_Q = Decimal("0.000001")


def round6(x):
    """Round half-even to 6 decimals; -0.0 -> 0.0; None stays None. Byte-stable via Decimal(repr)."""
    if x is None:
        return None
    d = Decimal(repr(float(x))).quantize(_Q, rounding=ROUND_HALF_EVEN)
    f = float(d)
    return 0.0 if f == 0 else f


def finite(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool) and math.isfinite(x)


def median(values):
    """Median of finite numbers; even count = mean of the two middle values (exact in Decimal), then round6."""
    v = sorted(values)
    n = len(v)
    if not n:
        return None
    if n % 2:
        return round6(v[n // 2])
    return round6((Decimal(repr(float(v[n // 2 - 1]))) + Decimal(repr(float(v[n // 2])))) / 2)

# ---------------------------------------------------------------- verdict / holding (runtime.js:1287-1289)

def verdict_of(stats):
    """runtime.js:1287  s.trades < 30 ? THIN DATA : s.t_stat >= 2 ? SIGNIFICANT : NO EDGE  (JS coercion kept:
    null < 30 is true; a missing key (undefined) < 30 is false; null/undefined >= 2 is false)."""
    if "trades" in stats:
        t = stats["trades"]
        if t is None or t < 30:
            return "thin_data"
    ts = stats.get("t_stat")
    if ts is not None and ts >= 2:
        return "significant"
    return "no_edge"


def holding_of(stats):
    """runtime.js:1288 buckets by avg_bars; null or missing avg_bars -> 'unknown' (pack rule, ONTOLOGY.holding_bucket)."""
    b = stats.get("avg_bars")
    if b is None:
        return "unknown"
    if b <= 5:
        return "le5"
    if b <= 20:
        return "6to20"
    return "gt20"


def rollup_verdict(counts):
    if counts.get("significant", 0):
        return "significant"
    if counts.get("no_edge", 0):
        return "no_edge"
    return "thin_data"


def significant_label(sig, total):
    return f"{sig}/{total} significant"

# ---------------------------------------------------------------- metric rollups (KG_SCHEMA.md 'Metric rollups')

ROLLUP_METRICS = ("cagr", "sharpe", "max_dd", "win_rate")


def metric_rollup(runs):
    """runs: list of (run_id, stats, verdict) for ONE market selection, zero-cost runs only."""
    out = {"total_runs": len(runs), "significant_runs": sum(1 for _, _, v in runs if v == "significant")}
    out["significant_label"] = significant_label(out["significant_runs"], out["total_runs"])
    nulls = {}
    for m in ROLLUP_METRICS:
        vals = [(s.get(m), rid) for rid, s, _ in runs]
        good = [(x, rid) for x, rid in vals if finite(x)]
        nulls[m] = len(vals) - len(good)
        out[f"median_{m}"] = median([x for x, _ in good])
        if m in ("cagr", "sharpe"):
            if good:
                best = sorted(good, key=lambda p: (-p[0], p[1]))[0]  # highest value; ties -> smallest run id
                out[f"best_{m}"] = round6(best[0])
                out[f"best_{m}_run"] = best[1]
            else:
                out[f"best_{m}"] = None
                out[f"best_{m}_run"] = None
    out["null_counts"] = nulls
    return out


# ---------------------------------------------------------------- text normalisation (G4)

_QUOTES = str.maketrans({"’": "'", "‘": "'", "“": '"', "”": '"', "–": "-", "—": "-"})
_WS = re.compile(r"\s+", re.UNICODE)


def norm_text(s):
    return _WS.sub(" ", unicodedata.normalize("NFKC", s).translate(_QUOTES)).strip()


def json_pointer(obj, pointer):
    if pointer == "":
        return obj
    cur = obj
    for raw in pointer.lstrip("/").split("/"):
        tok = raw.replace("~1", "/").replace("~0", "~")
        if isinstance(cur, list):
            cur = cur[int(tok)]
        else:
            cur = cur[tok]
    return cur

# ---------------------------------------------------------------- alias tokenizer (G5)

class Tokenizer:
    """Leftmost-longest span resolution over a family of canonical patterns (primitives, concepts or styles).
    Every pattern is searched with re.finditer; candidate spans are taken left to right, the longest first;
    a span overlapping an already taken span is dropped. Equal span and length from two canonicals = collision."""

    def __init__(self, patterns):
        self.patterns = {k: re.compile(rx, re.I) for k, rx in sorted(patterns.items())}

    def matches(self, text, allowed=None):
        cands = []
        for k, rx in self.patterns.items():
            if allowed is not None and k not in allowed:
                continue
            for m in rx.finditer(text):
                if m.end() > m.start():
                    cands.append((m.start(), -(m.end() - m.start()), k, m.end()))
        cands.sort()
        taken, collisions, out = [], [], []
        i = 0
        while i < len(cands):
            s, negl, k, e = cands[i]
            same = [c for c in cands[i:] if c[0] == s and c[1] == negl]
            i += len(same)
            if any(not (e <= ts or s >= te) for ts, te in taken):
                continue
            kinds = sorted({c[2] for c in same})
            taken.append((s, e))
            if len(kinds) > 1:
                collisions.append((text[s:e], kinds))
                continue
            out.append((k, s, e, text[s:e]))
        return out, collisions

    def full_span(self, surface, allowed=None):
        """Canonicals whose match covers the whole surface (after leftmost-longest resolution)."""
        found, coll = self.matches(surface, allowed)
        if coll:
            return None, coll
        whole = [k for k, s, e, _ in found if s == 0 and e == len(surface)]
        return (whole[0] if len(whole) == 1 else None), []
