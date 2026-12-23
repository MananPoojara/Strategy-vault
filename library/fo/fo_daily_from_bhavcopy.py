#!/usr/bin/env python3
"""NSE F&O daily bhavcopy files → one daily F&O series file per index and stock for the Indicators lab.

Input: a folder of daily files `YYYY-MM-DD.csv` with the columns
  Date,ExpiryDate,Instrument,Symbol,StrikePrice,OptionType,Open,High,Low,Close,SettledPrice,Contracts,TurnOver,OpenInterest
(the NSE F&O bhavcopy, one row per contract). The folder is only read.

Output: `<OUT>/<TICKER spaces→_>__FO.csv` (engine extra-series format; columns become `FO.<column>`), one row per date:
  EXP_NEAR          nearest futures expiry on or after the date, as YYYYMMDD
  SESS_NEAR         trading sessions from the date to that expiry (0 on expiry day). The calendar is the input's own file
                    dates; expiries after the last file are counted in weekdays (no holiday list) and SESS_EST = 1 on those rows
  FUT_NEAR_CLOSE / FUT_NEXT_CLOSE   futures closing price, near and next expiry (the settle price when nothing traded)
  FUT_NEAR_OI / FUT_NEXT_OI / FUT_OI_TOTAL   futures open interest (contracts' units as published), near, next, all expiries
  FUT_VOL_TOTAL     futures contracts traded, all expiries
  CONTRACT_HIGH / CONTRACT_LOW      highest high / lowest low of the near contract since its first traded session in the input
  CALL_OI / PUT_OI / CALL_VOL / PUT_VOL   options open interest and contracts traded, all strikes and expiries
  ATM_IV            at-the-money implied volatility (% a year) of the near monthly expiry; the next one when SESS_NEAR < 3.
                    Strike = the traded strike nearest the same-expiry futures close with both call and put traded; IV =
                    the average of the call and put Black-76 IVs on their closing prices, forward = that futures close,
                    T = calendar days to expiry / 365, rate 0 (shortcut: no discounting; < 1% of IV for T under two months)

Usage: fo_daily_from_bhavcopy.py IN_DIR OUT_DIR [--symbol "NIFTY=NIFTY 50" ...]
       fo_daily_from_bhavcopy.py IN_DIR OUT_DIR --stocks SYMBOLS_CSV     every index the engine holds and every stock
SYMBOLS_CSV is the AmiBroker database's symbols.csv: stock prices and open interest are restated to its splits and bonuses.
OUT_DIR is the engine's <extra_data>/fo folder: a ticker's file is read when an F&O indicator runs on it.
"""
import argparse
import csv
import datetime as dt
import functools
import math
import multiprocessing
import os
import sys
from collections import defaultdict
from statistics import median

DEFAULT = {"NIFTY": "NIFTY 50", "BANKNIFTY": "NIFTYBANK"}
# the indices the engine holds; two symbols with one ticker are one index renamed by NSE
INDICES = {**DEFAULT, "CNXIT": "NIFTYIT", "NIFTYIT": "NIFTYIT", "MIDCPNIFTY": "NIFTYMIDCAPSELECT"}
REBASED = {"NIFTYIT": ("2004-05-28", 10.)}  # NSE divided the index by 10 from this session; the index file is restated
FUT, OPT = ("FUTIDX", "FUTSTK"), ("OPTIDX", "OPTSTK")
COLS = ["EXP_NEAR", "SESS_NEAR", "SESS_EST", "FUT_NEAR_CLOSE", "FUT_NEXT_CLOSE", "FUT_NEAR_OI", "FUT_NEXT_OI", "FUT_OI_TOTAL",
        "FUT_VOL_TOTAL", "CONTRACT_HIGH", "CONTRACT_LOW", "CALL_OI", "PUT_OI", "CALL_VOL", "PUT_VOL", "ATM_IV"]


def ncdf(x):
    return 0.5 * (1 + math.erf(x / math.sqrt(2)))


def black76(f, k, t, vol, call):
    s = vol * math.sqrt(t)
    d1 = (math.log(f / k) + 0.5 * s * s) / s
    d2 = d1 - s
    return f * ncdf(d1) - k * ncdf(d2) if call else k * ncdf(-d2) - f * ncdf(-d1)


def implied_vol(price, f, k, t, call):
    """Bisection on Black-76 (rate 0); None when the price is outside the no-arbitrage range."""
    intrinsic = max(f - k, 0) if call else max(k - f, 0)
    if t <= 0 or price <= intrinsic or price >= (f if call else k):
        return None
    lo, hi = 1e-4, 5.0
    for _ in range(100):
        mid = (lo + hi) / 2
        if black76(f, k, t, mid, call) > price:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


MONTHS = {m: i for i, m in enumerate(["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"], 1)}


@functools.lru_cache(maxsize=None)
def iso(d):
    """YYYY-MM-DD from YYYY-MM-DD, DD-MM-YYYY or DD-Mon-YYYY (the bhavcopy files mix them); ValueError otherwise."""
    d = d.strip()[:11]
    if len(d) >= 10 and d[4] == "-" and d[7] == "-":
        return dt.date.fromisoformat(d[:10]).isoformat()
    a, b, c = d.split("-")
    m = MONTHS[b.upper()] if b.isalpha() else int(b)
    return dt.date(int(c), m, int(a)).isoformat()


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return math.nan


def day_rows(path, symbols):
    """Index and stock futures and options rows of the wanted symbols (None = all) in one daily file."""
    out = defaultdict(list)
    with open(path, newline="") as fh:
        r = csv.reader(fh)
        head = next(r)
        ix = {h.strip(): i for i, h in enumerate(head)}
        need = ["ExpiryDate", "Instrument", "Symbol", "StrikePrice", "OptionType", "Open", "High", "Low", "Close",
                "SettledPrice", "Contracts", "OpenInterest"]
        missing = [c for c in need if c not in ix]
        if missing:
            raise ValueError(f"{path}: missing columns {missing}")
        for row in r:
            sym = row[ix["Symbol"]].strip()
            inst = row[ix["Instrument"]].strip()
            if (symbols is None or sym in symbols) and inst in FUT + OPT:
                out[sym].append({c: row[ix[c]].strip() for c in need})
    return out


def sessions_between(cal, d, e):
    """Sessions after d up to and including e on the file calendar; weekdays past its end. (count, estimated)."""
    import bisect
    last = cal[-1]
    if e <= last:
        return bisect.bisect_right(cal, e) - bisect.bisect_right(cal, d), False
    n = bisect.bisect_right(cal, last) - bisect.bisect_right(cal, d)
    x = dt.date.fromisoformat(last)
    end = dt.date.fromisoformat(e)
    while x < end:
        x += dt.timedelta(days=1)
        n += x.weekday() < 5
    return n, True


def one_day(date, rows, cal, hist):
    """The output row for one symbol and date. `hist` keeps each futures contract's running high/low across days."""
    fut = {}
    calls, puts = defaultdict(dict), defaultdict(dict)
    o = dict.fromkeys(COLS, math.nan)
    o.update(CALL_OI=0., PUT_OI=0., CALL_VOL=0., PUT_VOL=0., FUT_OI_TOTAL=0., FUT_VOL_TOTAL=0.)
    for x in rows:
        exp = iso(x["ExpiryDate"])
        vol, oi = num(x["Contracts"]), num(x["OpenInterest"])
        close = num(x["Close"]) if vol > 0 else num(x["SettledPrice"])
        close = close if close > 0 else math.nan  # a contract's first day can be listed at 0
        if x["Instrument"] in FUT:
            fut[exp] = (close, oi)
            o["FUT_OI_TOTAL"] += oi if oi == oi else 0
            o["FUT_VOL_TOTAL"] += vol if vol == vol else 0
            hi, lo = num(x["High"]), num(x["Low"])
            if vol > 0 and hi > 0 and lo > 0:
                h = hist.setdefault(exp, [hi, lo])
                h[0], h[1] = max(h[0], hi), min(h[1], lo)
        else:
            call = x["OptionType"].upper().startswith("C")
            o["CALL_OI" if call else "PUT_OI"] += oi if oi == oi else 0
            o["CALL_VOL" if call else "PUT_VOL"] += vol if vol == vol else 0
            if vol > 0:
                (calls if call else puts)[exp][num(x["StrikePrice"])] = num(x["Close"])
    ahead = sorted(e for e in fut if e >= date)
    if not ahead:
        return o
    near = ahead[0]
    o["EXP_NEAR"] = float(near.replace("-", ""))
    o["SESS_NEAR"], est = sessions_between(cal, date, near)
    o["SESS_EST"] = 1. if est else 0.
    o["FUT_NEAR_CLOSE"], o["FUT_NEAR_OI"] = fut[near]
    if len(ahead) > 1:
        o["FUT_NEXT_CLOSE"], o["FUT_NEXT_OI"] = fut[ahead[1]]
    if near in hist:
        o["CONTRACT_HIGH"], o["CONTRACT_LOW"] = hist[near]
    pick = ahead[1] if o["SESS_NEAR"] < 3 and len(ahead) > 1 else near
    f = fut[pick][0]
    both = [k for k in calls.get(pick, {}) if k in puts.get(pick, {})]
    t = (dt.date.fromisoformat(pick) - dt.date.fromisoformat(date)).days / 365
    if both and f > 0 and t > 0:
        k = min(both, key=lambda s: (abs(s - f), s))
        ivs = [implied_vol(calls[pick][k], f, k, t, True), implied_vol(puts[pick][k], f, k, t, False)]
        ivs = [v for v in ivs if v is not None]
        if ivs:
            o["ATM_IV"] = 100 * sum(ivs) / len(ivs)
    return o


def one_file(job):
    """(date, {symbol: (instrument kind, row, {expiry: [day high, day low]})}) of one daily file; runs in a worker process."""
    path, symbols, cal = job
    date = os.path.basename(path)[:10]
    out = {}
    for sym, rows in day_rows(path, symbols).items():
        day = {}
        out[sym] = (rows[0]["Instrument"][3:], one_day(date, rows, cal, day), [(e, *hl) for e, hl in day.items()])
    return date, out


def write(path, rows):
    with open(path, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["Date"] + COLS)
        for date, o in rows:
            w.writerow([date] + ["" if (isinstance(o[c], float) and math.isnan(o[c])) else
                                 (f"{o[c]:.0f}" if c in ("EXP_NEAR",) else f"{o[c]:.6g}") for c in COLS])
    print(f"{path}: {len(rows)} rows", file=sys.stderr)


def change_at(w, x, y):
    """Where in w the level goes from x to y (least absolute error)."""
    cost = sum(abs(v - y) for v in w if v is not None)
    best = (cost, 0)
    for n, v in enumerate(w, 1):
        if v is not None:
            cost += abs(v - x) - abs(v - y)
        best = min(best, (cost, n))
    return best[1]


def price_factors(dates, expiries, fut, close):
    """NSE price ÷ the stock file's price per row: NSE files are as traded, stock files are restated for splits, bonuses
    and demergers. Futures settle at the stock's close on expiry day, so those days give the factor; a change of 4% or
    more between them is a corporate action, dated by the daily futures/stock ratio."""
    lk = [math.log(f / c) if f == f and c and f > 0 and c > 0 else None for f, c in zip(fut, close)]
    known = [i for i, v in enumerate(lk) if v is not None]
    if not known:
        return [1.] * len(dates)
    level = lambda s: median(lk[i] for i in s)
    last = median(lk[i] for i in known[-5:])
    segs = []
    for i in (i for i in known if dates[i] == expiries[i]):
        if segs and abs(lk[i] - level(segs[-1][-6:])) < .04:
            segs[-1].append(i)
        else:
            segs.append([i])
    n = 1
    while n < len(segs):  # one expiry off neighbours that agree is a volatile day, not a corporate action
        end = n + 1 == len(segs)
        if len(segs[n]) == 1 and (abs(last - level(segs[n])) >= .04 if end else abs(level(segs[n - 1]) - level(segs[n + 1])) < .04):
            segs[n - 1] += [] if end else segs[n + 1]
            del segs[n:n + 2]
        else:
            n += 1
    lv = [level(s) for s in segs] or [last]
    lv = [0. if abs(x) < .01 else x for x in lv]
    out = [lv[0]] * len(dates)
    moves = [(a[-1] + 1, b[0] + 1, x, y) for a, b, x, y in zip(segs, segs[1:], lv, lv[1:])]
    if segs and abs(last - lv[-1]) >= .04 and len([i for i in known if i > segs[-1][-1]]) >= 3:
        moves.append((segs[-1][-1] + 1, len(dates), lv[-1], last))
    for i, j, x, y in moves:
        i += change_at(lk[i:j], x, y)
        out[i:] = [y] * (len(dates) - i)
    return [math.exp(x) for x in out]


def closes(path):
    with open(path, newline="") as fh:
        r = csv.reader(fh)
        head = [h.strip().lower() for h in next(r)]
        c = head.index("close")
        return {row[0]: num(row[c]) for row in r if row}


def finish(ticker, rows, price_file):
    """Rows in date order, prices and open interest in the stock file's units, and the near contract's running high/low."""
    rows.sort(key=lambda r: r[0])
    ks = [1.] * len(rows)
    if price_file:
        px = closes(price_file)
        exp = [f"{e[:4]}-{e[4:6]}-{e[6:]}" for e in (f"{o['EXP_NEAR']:.0f}" for _, o, _ in rows)]
        ks = price_factors([d for d, _, _ in rows], exp, [o["FUT_NEAR_CLOSE"] for _, o, _ in rows], [px.get(d) for d, _, _ in rows])
    elif ticker in REBASED:
        day, k = REBASED[ticker]
        ks = [k if d < day else 1. for d, _, _ in rows]
    hist = {}
    for (_, o, hl), k in zip(rows, ks):
        for exp, hi, lo in hl:
            h = hist.setdefault(exp, [hi / k, lo / k])
            h[0], h[1] = max(h[0], hi / k), min(h[1], lo / k)
        if o["EXP_NEAR"] == o["EXP_NEAR"]:
            e = f"{o['EXP_NEAR']:.0f}"
            o["CONTRACT_HIGH"], o["CONTRACT_LOW"] = hist.get(f"{e[:4]}-{e[4:6]}-{e[6:]}", (math.nan, math.nan))
        for c in ("FUT_NEAR_CLOSE", "FUT_NEXT_CLOSE"):
            o[c] /= k
        for c in ("FUT_NEAR_OI", "FUT_NEXT_OI", "FUT_OI_TOTAL", "CALL_OI", "PUT_OI"):
            o[c] *= k
    return [(d, o) for d, o, _ in rows], sorted({round(k, 4) for k in ks})


def build(in_dir, out_dir, symbols, prices=None, names=None, workers=1):
    """`symbols`: NSE index symbol → engine ticker. With `prices` (stock ticker → price file), every stock too;
    `names`: NSE stock symbol → the engine tickers it is, where they differ."""
    files = sorted(f for f in os.listdir(in_dir) if f.endswith(".csv") and len(f) == 14)
    cal = [f[:10] for f in files]
    jobs = ((os.path.join(in_dir, f), frozenset(symbols) if prices is None else None, cal) for f in files)
    out, unknown = defaultdict(dict), set()
    with multiprocessing.Pool(workers) as pool:
        for n, (date, day) in enumerate(pool.imap(one_file, jobs, chunksize=4)):
            for sym, (kind, o, hl) in day.items():
                stock = kind != "IDX"
                for ticker in (names or {}).get(sym, [sym]) if stock else [symbols[sym]] if sym in symbols else []:
                    if stock and ticker not in prices:
                        unknown.add(sym)
                    elif sym == ticker or date not in out[stock, ticker]:  # both names on one day: its own name wins
                        out[stock, ticker][date] = (date, dict(o), hl)
            if n % 500 == 0:
                print(f"{date} {n}/{len(files)}", file=sys.stderr, flush=True)
    os.makedirs(out_dir, exist_ok=True)
    for (stock, ticker), rows in sorted(out.items()):
        rows, ks = finish(ticker, list(rows.values()), prices[ticker] if stock else None)
        write(os.path.join(out_dir, ticker.replace(" ", "_") + "__FO.csv"), rows)
        if ks != [1.]:
            print(f"  {ticker}: price factors {ks}", file=sys.stderr)
    if unknown:
        print(f"no price file, skipped: {sorted(unknown)}", file=sys.stderr)


def stock_prices(index):
    """Ticker → price file from an AmiBroker database's symbols.csv (db, ticker, path); the cash database first."""
    out = {}
    with open(index, newline="") as fh:
        for r in sorted(csv.DictReader(fh), key=lambda r: r["db"] != "cp"):
            out.setdefault(r["ticker"], os.path.join(os.path.dirname(index), r["path"]))
    return out


def stock_names():
    out = defaultdict(list)
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "stock_names.csv"), newline="") as fh:
        for r in csv.DictReader(fh):
            out[r["nse_symbol"]].append(r["engine_ticker"])
    return dict(out)


def main():
    a = argparse.ArgumentParser()
    a.add_argument("in_dir")
    a.add_argument("out_dir")
    a.add_argument("--symbol", action="append", help="NSE symbol=engine ticker, e.g. NIFTY=NIFTY 50")
    a.add_argument("--stocks", metavar="SYMBOLS_CSV", help="every index and stock; the AmiBroker database's symbols.csv")
    a.add_argument("--workers", type=int, default=max(1, (os.cpu_count() or 2) // 2))
    args = a.parse_args()
    symbols = dict(s.split("=", 1) for s in args.symbol) if args.symbol else INDICES if args.stocks else DEFAULT
    build(args.in_dir, args.out_dir, symbols, *((stock_prices(args.stocks), stock_names()) if args.stocks else (None, None)), args.workers)


if __name__ == "__main__":
    main()
