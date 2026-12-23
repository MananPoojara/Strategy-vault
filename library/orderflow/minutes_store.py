#!/usr/bin/env python3
"""Compact intraday candles for the Indicators lab: <OUT_DIR>/<TICKER>__MIN.bin (price) and, for an index, <TICKER>__FUT.bin (futures).

Sources, only read (never a rolling or continuous futures file):
  NIFTY 50, NIFTYMIDCAPSELECT   <STOCKMOCK>/stores/<NIFTY|MIDCAP>_full/underlying/spot.parquet and futures.parquet (one row per contract)
  NIFTYBANK                     <ZERODHA>/NSE_PREPARED/INDICES (spot) and NFO_PREPARED/INDICES-FUTURE/BANKNIFTY/<contract>.csv
  stocks (with futures)         <ZERODHA>/NSE_PREPARED/STOCKS (cash market)
Futures: every session uses the contract with the nearest expiry on or after that day; put-call-parity rows (synthetic) are left out.
Broken rows (a price of 0, a negative volume, a range over 30% in one minute), days that jump between two price bases, padded (untraded) minutes and anything outside 09:15-15:29 are left out, except traded minutes up to 15:44 from 2026-08-03: NSE
futures run to 15:40 since that day and to 15:45 since December 2026 (earlier 15:30 rows are summary rows, some with a whole day's volume). Indices keep 1-minute candles, stocks 5-minute candles
(the candle TradingView reads below a daily chart).

File: b"MIN1", interval byte, then per session: varint days since the previous session (first: since 1970-01-01), varint candles, and per
candle varint (minute - previous minute) / interval (first: minutes after 00:00 / interval), zigzag open - previous close, zigzag
close - open, varint high - max(open, close), varint min(open, close) - low, varint volume. Prices in paise.

Usage: minutes_store.py OUT_DIR --stockmock DIR --zerodha DIR [--only NAME ...] [--all-stocks] [--workers N]      needs duckdb
"""
import argparse
import csv
import datetime as dt
import glob
import multiprocessing
import os
import sys
from collections import defaultdict
from itertools import groupby

HERE = os.path.dirname(os.path.abspath(__file__))
SELECT = """select d, m, arg_min(o, t), max(h), min(l), arg_max(c, t), sum(v) from (
  select d, t, (t // {n}) * {n} as m, o, h, l, c, v from ({src}) where t >= 555 and (t < 930 or t < 945 and v > 0 and d >= date '2026-08-03')
    and least(o, h, l, c) > 0 and greatest(o, h, l, c) <= 1.3 * least(o, h, l, c) and coalesce(v, 0) >= 0)
  group by d, m order by d, m"""
MINUTE = "(hour(ts) * 60 + minute(ts))"


def varint(out, x):
    while x > 127:
        out.append(x & 127 | 128)
        x >>= 7
    out.append(x)


def encode(rows, interval):
    """rows (date, minute, open, high, low, close, volume) in time order → file bytes."""
    out = bytearray(b"MIN1") + bytes([interval])
    day0, prev, paise, zz = dt.date(1970, 1, 1), 0, lambda x: round(x * 100), lambda x: x * 2 if x >= 0 else -x * 2 - 1
    for day, g in groupby(rows, key=lambda r: r[0]):
        g, last = list(g), 0
        # real crashes range over 50% too (ADANIENT Feb 2023), but without a 25% jump between two candles
        if max(r[3] for r in g) > 1.5 * min(r[4] for r in g) and any(max(a[5], b[2]) > 1.25 * min(a[5], b[2]) for a, b in zip(g, g[1:])):
            continue
        varint(out, (day - day0).days)
        day0 = day
        varint(out, len(g))
        for _, m, o, h, l, c, v in g:
            o, h, l, c = paise(o), paise(h), paise(l), paise(c)
            h, l = max(h, o, c), min(l, o, c)
            varint(out, (m - last) // interval)
            varint(out, zz(o - prev))
            varint(out, zz(c - o))
            varint(out, h - max(o, c))
            varint(out, min(o, c) - l)
            varint(out, int(v or 0))
            last, prev = m, c
    return bytes(out)


def build(job):
    import duckdb
    name, src, files, interval, out = job
    try:
        c = duckdb.connect()
        c.execute("SET threads=2")
        c.execute("SET memory_limit='1200MB'")
        rows = c.execute(SELECT.format(n=interval, src=src), files).fetchall()
        if not rows:
            return f"{name}: no candles"
        data = encode(rows, interval)
        with open(out + ".tmp", "wb") as fh:
            fh.write(data)
        os.replace(out + ".tmp", out)
        return f"{name}: {rows[0][0]}..{rows[-1][0]} {len({r[0] for r in rows})} sessions {len(rows)} candles {len(data) / 1e6:.1f} MB"
    except Exception as e:  # one broken file must not stop the others
        return f"{name}: FAILED {type(e).__name__} {str(e)[:200]}"


def parquet(kind):
    if kind == "spot":
        return f"select ts::date d, {MINUTE} t, coalesce(open, close) o, coalesce(high, close) h, coalesce(low, close) l, close c, 0 v from read_parquet(?) where close > 0"
    # {real}: the MIDCAP store has no synthetic column
    return f"""select ts::date d, {MINUTE} t, open o, high h, low l, close c, volume v from read_parquet(?)
      where not padded and {{real}} qualify expiry = min(expiry) over (partition by ts::date)"""


# one share file per period; the newer file wins where both have a candle
CSV = """select "Date"::date d, (hour("Time"::time) * 60 + minute("Time"::time)) t, "Open" o, "High" h, "Low" l, "Close" c, "Volume" v
  from read_csv(?, header=true, union_by_name=true, filename=true, types={'Date':'VARCHAR','Time':'VARCHAR','Expiry Date':'VARCHAR',
  'Open':'DOUBLE','High':'DOUBLE','Low':'DOUBLE','Close':'DOUBLE','Volume':'DOUBLE','Padding Flag':'INTEGER'})
  where "Padding Flag" = 0 """


def jobs(a):
    sm = lambda k, f: os.path.join(a.stockmock, "stores", k + "_full", "underlying", f)
    path = lambda t, k: os.path.join(a.out_dir, t.replace(" ", "_") + f"__{k}.bin")
    for k, t, real in (("NIFTY", "NIFTY 50", "not synthetic"), ("MIDCAP", "NIFTYMIDCAPSELECT", "true")):
        yield t, parquet("spot"), [sm(k, "spot.parquet")], 1, path(t, "MIN")
        yield t + " futures", parquet("fut").format(real=real), [sm(k, "futures.parquet")], 1, path(t, "FUT")
    nse, fut = os.path.join(a.zerodha, "NSE_PREPARED"), os.path.join(a.zerodha, "NFO_PREPARED", "INDICES-FUTURE", "BANKNIFTY")
    pair = lambda d, s: [f for f in (os.path.join(nse, d, "OLD", s + "_OLD.csv"), os.path.join(nse, d, s + ".csv")) if os.path.exists(f)]
    newest = " qualify row_number() over (partition by d, t order by contains(filename, '_OLD')) = 1"
    yield "NIFTYBANK", CSV + newest, [pair("INDICES", "NIFTY BANK")], 1, path("NIFTYBANK", "MIN")
    yield "NIFTYBANK futures", CSV + ' and "Date" <= "Expiry Date" qualify "Expiry Date" = min("Expiry Date") over (partition by "Date")', \
        [sorted(glob.glob(os.path.join(glob.escape(fut), "*.csv")))], 1, path("NIFTYBANK", "FUT")
    names = defaultdict(list)
    with open(os.path.join(HERE, "..", "fo", "stock_names.csv"), newline="") as fh:
        for r in csv.DictReader(fh):
            names[r["nse_symbol"]].append(r["engine_ticker"])
    fno = os.path.join(a.zerodha, "NFO_PREPARED", "STOCKS-FUTURE")
    for f in sorted(glob.glob(os.path.join(glob.escape(nse), "STOCKS", "*.csv"))):
        s = os.path.basename(f)[:-4]
        if not (a.all_stocks or os.path.isdir(os.path.join(fno, s))):
            continue
        for t in names.get(s, [s]):
            yield t, CSV + newest, [pair("STOCKS", s)], 5, path(t, "MIN")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("out_dir")
    p.add_argument("--stockmock", required=True)
    p.add_argument("--zerodha", required=True)
    p.add_argument("--only", nargs="*")
    p.add_argument("--all-stocks", action="store_true", help="every share with minute candles, not only those with futures")
    p.add_argument("--workers", type=int, default=3)
    a = p.parse_args()
    os.makedirs(a.out_dir, exist_ok=True)
    todo = [j for j in jobs(a) if not a.only or j[0].removesuffix(" futures") in a.only]
    with multiprocessing.Pool(a.workers) as pool:
        failed = 0
        for line in pool.imap_unordered(build, todo):
            failed += "FAILED" in line or "no candles" in line
            print(line, flush=True)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
