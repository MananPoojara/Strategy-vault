#!/usr/bin/env python3
"""Estimated daily buy/sell volume from 1-minute futures candles → one small file per index and stock for the Indicators lab.

ESTIMATE, not trades: no minute file says who bought or sold. Each minute's whole volume counts as buying when it closes above
its open and as selling when it closes below; a flat minute is compared with the previous minute's close and otherwise keeps the
previous side (TradingView's published Volume Delta rule, help article 43000725057, on 1-minute intrabars).

Input: IN_DIR/INDICES-FUTURE/<SYMBOL>/<contract>.csv and IN_DIR/STOCKS-FUTURE/<SYMBOL>/<contract>.csv with the columns
  Ticker,Date,Time,Expiry Date,Open,High,Low,Close,Volume,...   (only read). Each day uses the nearest-expiry contract.
Output: OUT_DIR/<TICKER spaces→_>__DELTA.csv, one row per session. All values are relative, so they carry over to the
instrument's own daily bar (its volume and its split-adjusted price):
  UP                      buying share of the volume, 0..1 (selling = 1 - UP)
  MIN / MAX               lowest and highest running delta at a minute's end, ÷ volume (the session starts at 0)
  SINCE_HIGH / SINCE_LOW  delta of the minutes after the last minute that touched the session high / low, ÷ volume
  VWAP / BUY_VWAP / SELL_VWAP   volume-weighted (H+L+C)/3 of all, buying and selling minutes ÷ the session's last close

Usage: delta_from_minutes.py IN_DIR OUT_DIR [--workers N]      OUT_DIR is the engine's <extra_data>/delta folder.
"""
import argparse
import csv
import glob
import multiprocessing
import os
import sys
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
INDICES = {"NIFTY": ["NIFTY 50"], "BANKNIFTY": ["NIFTYBANK"], "MIDCPNIFTY": ["NIFTYMIDCAPSELECT"]}
COLS = ["UP", "MIN", "MAX", "SINCE_HIGH", "SINCE_LOW", "VWAP", "BUY_VWAP", "SELL_VWAP"]
MIN_BARS = 100  # a session with fewer traded minutes gets no estimate (muhurat and broken sessions)


def session(bars):
    """[(open, high, low, close, volume)] in time order → the COLS values, or None."""
    bars = [b for b in bars if b[4] > 0]
    if len(bars) < MIN_BARS:
        return None
    run, side, prev, path, vol, pv = 0., 1, None, [], [0., 0.], [0., 0.]
    for o, h, l, c, v in bars:
        side = 1 if c > o else -1 if c < o else side if prev is None or c == prev else 1 if c > prev else -1
        run += side * v
        path.append(run)
        vol[side < 0] += v
        pv[side < 0] += v * (h + l + c) / 3
        prev = c
    total, hi, lo = sum(vol), max(b[1] for b in bars), min(b[2] for b in bars)
    since = lambda k, x: run - path[max(i for i, b in enumerate(bars) if b[k] == x)]
    return [vol[0] / total, min(0., *path) / total, max(0., *path) / total, since(1, hi) / total, since(2, lo) / total,
            sum(pv) / total / prev, pv[0] / vol[0] / prev if vol[0] else None, pv[1] / vol[1] / prev if vol[1] else None]


def contract(job):
    """{date: values} of one contract file for the sessions after `start` (the previous contract's expiry) to its own expiry."""
    path, start = job
    days, expiry = defaultdict(list), ""
    with open(path, newline="") as fh:
        r = csv.reader(fh)
        head = next(r)
        d, t, e, o, h, l, c, v = (head.index(x) for x in ("Date", "Time", "Expiry Date", "Open", "High", "Low", "Close", "Volume"))
        for row in r:
            if row[d] > start and row[d] <= row[e]:
                days[row[d]].append((row[t], float(row[o]), float(row[h]), float(row[l]), float(row[c]), float(row[v] or 0)))
    return {day: s for day, b in days.items() if (s := session([x[1:] for x in sorted(b)]))}


def expiry_of(path):
    with open(path, newline="") as fh:
        r = csv.reader(fh)
        i = next(r).index("Expiry Date")
        return next(r, [""] * (i + 1))[i]


def folder(job):
    path, tickers, out_dir = job
    files = sorted((expiry_of(f), f) for f in glob.glob(os.path.join(glob.escape(path), "*.csv")))
    out, start = {}, ""
    for expiry, f in files:
        if expiry:
            out.update(contract((f, start)))
            start = expiry
    for ticker in tickers if out else []:
        with open(os.path.join(out_dir, ticker.replace(" ", "_") + "__DELTA.csv"), "w", newline="") as fh:
            w = csv.writer(fh, lineterminator="\n")
            w.writerow(["Date"] + COLS)
            w.writerows([day] + ["" if x is None else f"{x:.6g}" for x in out[day]] for day in sorted(out))
    return os.path.basename(path), len(out), min(out, default=""), max(out, default="")


def main():
    a = argparse.ArgumentParser()
    a.add_argument("in_dir")
    a.add_argument("out_dir")
    a.add_argument("--workers", type=int, default=max(1, (os.cpu_count() or 2) // 2))
    args = a.parse_args()
    names = defaultdict(list)
    with open(os.path.join(HERE, "..", "fo", "stock_names.csv"), newline="") as fh:
        for r in csv.DictReader(fh):
            names[r["nse_symbol"]].append(r["engine_ticker"])
    os.makedirs(args.out_dir, exist_ok=True)
    root = lambda k: sorted(glob.glob(os.path.join(glob.escape(args.in_dir), k, "*")))
    jobs = [(p, INDICES[os.path.basename(p)], args.out_dir) for p in root("INDICES-FUTURE") if os.path.basename(p) in INDICES]
    jobs += [(p, names.get(os.path.basename(p), [os.path.basename(p)]), args.out_dir) for p in root("STOCKS-FUTURE") if os.path.isdir(p)]
    with multiprocessing.Pool(args.workers) as pool:
        for sym, n, first, last in pool.imap_unordered(folder, jobs):
            print(f"{sym}: {n} sessions {first}..{last}", file=sys.stderr, flush=True)


if __name__ == "__main__":
    main()
