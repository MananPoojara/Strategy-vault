#!/usr/bin/env python3
"""Current & Past (C&P) AmiBroker databases -> dated index membership for the Indicators lab portfolio.

The research team's C&P databases (share DATABASE/Database Directory.xlsx) hold every stock that was ever in an
index, with a per-day flag in AmiBroker's Aux fields: AUX1 = 1 while the stock is in the index the database is
named for, AUX2 = 1 while it is in the NSE F&O list (C&P DATABASE only). The lab buys a stock only on days its
flag is 1 (the AFLs' `Buy = Buy AND Aux1 == 1`); a held stock that leaves the list keeps its own exit (user, 20-11-2026).

Output (outside Git): prices/<sha>.csv once per stock (date,open,high,low,close,volume,open_interest,aux1,aux2; aux2 =
the F&O flag) and index.csv, one row per universe and stock with the periods the flag was 1 ("from..to;from..to").
Prices come from the broad C&P DATABASE, which has each company's full history; an index database can start late
(BEL and TRENT start 2022-06-23 in the NIFTY 50 one). Sources are read only. Every bar AmiBroker holds is kept, as AmiBroker
has it (no vendor-hole fill: 2025-12-16 stays missing, as in AmiBroker; user, 12-12-2026); see clean() for the two exceptions.

AmiBroker native file (BROKDAt5): 0x4A0-byte header (u32 record count at byte 1180; bytes after the counted records
are left-over garbage, e.g. ABB's last 6), then 40-byte records:
  u64 packed date (year bits 52-63, month 48-51, day 43-47), f32 close, open, high, low, volume, open interest, aux1, aux2.
"""
import argparse, csv, hashlib, json, re, struct, sys
from pathlib import Path

SHARE = Path('/run/user/1000/gvfs/smb-share:server=192.168.4.50,share=share/DATABASE/Updated Data Base For Optim/Updated Till 16-10-2026')
BROAD = 'C&P DATABASE DATABASE UPDATED TILL 16-10-2026'
# universe id, database folder, aux field (1 = the index, 2 = F&O), label
UNIVERSES = [
    ('nifty50_cp', 'NIFTY 50 C&P (With Aux On - Off)_Updated Till 16-10-2026', 1, 'NIFTY 50 (members by date)'),
    ('nse500_cp', BROAD, 1, 'NSE 500 (members by date)'),
    ('fo_cp', BROAD, 2, 'F&O stocks (members by date)'),
    ('midcap100_cp', 'MIDCAP100 C&P_Updated Till  16-10-2026', 1, 'NIFTY MIDCAP 100 (members by date)'),
    ('midcapselect_cp', 'MIDCAP SELECT C&P UPDATED TILL 16-10-2026', 1, 'NIFTY MIDCAP SELECT (members by date)'),
]
# AmiBroker counts a stock in these lists only while it is in the database's watchlist AND its Aux flag is 1: a delisted or
# renamed symbol ("GSPL 110526") can keep Aux1 = 1 without being in the watchlist (Mahek BR01-05 P4; user, 16-12-2026)
WATCHLIST = {'nse500_cp': 'NSE 500 C&P'}
HEADER, RECORD, MAGIC = 0x4A0, 40, b'BROKDAt5'
COLUMNS = ['date', 'open', 'high', 'low', 'close', 'volume', 'open_interest', 'aux1', 'aux2']
INDEX = ['universe', 'label', 'ticker', 'symbol', 'path', 'first', 'last', 'bars', 'member_days', 'periods', 'price_source',
         'excluded_prefix_count', 'supplemented', 'source_sha256', 'csv_sha256']


def packed_date(v):
    return f'{(v >> 52) & 0xFFF:04d}-{(v >> 48) & 0xF:02d}-{(v >> 43) & 0x1F:02d}'


def read_native(data):
    """Rows (date, open, high, low, close, volume, oi, aux1, aux2) in file order."""
    if data[:8] != MAGIC:
        raise ValueError('not an AmiBroker BROKDAt5 file')
    count = struct.unpack_from('<I', data, HEADER - 4)[0]
    if HEADER + count * RECORD > len(data):
        raise ValueError('record count runs past the end of the file')
    out = []
    for at in range(HEADER, HEADER + count * RECORD, RECORD):
        r = data[at:at + RECORD]
        c, o, h, l, vol, oi, a1, a2 = struct.unpack('<8f', r[8:])
        out.append((packed_date(struct.unpack('<Q', r[:8])[0]), o, h, l, c, vol, oi, a1, a2))
    return out


def valid(row):
    d, o, h, l, c, v = row[:6]
    ok_date = re.fullmatch(r'\d{4}-\d{2}-\d{2}', d) and 1900 <= int(d[:4]) <= 2200 and 1 <= int(d[5:7]) <= 12 and 1 <= int(d[8:]) <= 31
    nums = all(x == x and abs(x) != float('inf') for x in row[1:])
    return bool(ok_date) and nums and min(o, h, l, c) > 0 and v >= 0 and l <= h and l <= o <= h and l <= c <= h


def clean(rows):
    """Every bar AmiBroker holds, for the engine's strict loader (it refuses a file with any bad row; user, 12-12-2026).
    A bar whose open or close lies outside its low-high (old 1995-96 quotes, a few later typos) keeps its open and close and
    gets low/high widened to include them; a bar with a bad date, a date not after the previous bar, a non-positive price or
    negative volume is left out (only that bar). Returns (rows, bars left out, bars widened)."""
    out, widened = [], 0
    for r in rows:
        d, o, h, l, c = r[:5]
        lo, hi = min(o, h, l, c), max(o, h, l, c)
        w = (d, o, hi, lo, c) + tuple(r[5:])
        if not (valid(w) and all(x == x and abs(x) != float('inf') for x in r[1:])) or out and d <= out[-1][0]:
            continue
        widened += (lo, hi) != (l, h)
        out.append(w)
    return out, len(rows) - len(out), widened


assert clean([('1996-01-01', 7., 8., 7.5, 7.6, 1., 0., 0., 0.), ('1996-01-01', 1., 1., 1., 1., 1., 0., 0., 0.),
              ('1996-01-02', 0., 1., 1., 1., 1., 0., 0., 0.), ('1996-01-03', 2., float('nan'), 2., 2., 1., 0., 0., 0.),
              ('1996-01-04', 2., 2., 2., 2., 1., 0., 0., 0.)]) == \
    ([('1996-01-01', 7., 8., 7., 7.6, 1., 0., 0., 0.), ('1996-01-04', 2., 2., 2., 2., 1., 0., 0., 0.)], 3, 1)


def periods(dates, flags):
    """Runs of consecutive records whose flag is 1, as 'first..last' joined by ';'."""
    out, start, prev = [], None, None
    for d, f in zip(dates, flags):
        if f == 1 and start is None:
            start = d
        if f != 1 and start is not None:
            out.append(f'{start}..{prev}')
            start = None
        prev = d
    if start is not None:
        out.append(f'{start}..{prev}')
    return ';'.join(out)


# the start of each database folder's name in any dated drop (DATABASE/Updated Data Base For Optim/Updated Till dd-mm-yyyy)
PREFIXES = {'nifty50_cp': 'NIFTY 50 C&P', 'nse500_cp': 'C&P DATABASE', 'fo_cp': 'C&P DATABASE', 'midcap100_cp': 'MIDCAP100 C&P',
            'midcapselect_cp': 'MIDCAP SELECT C&P'}


def use_share(share):
    """Convert another dated drop: each database is found by the start of its folder name; a drop missing one (a partial
    update) stops here, so a half-updated share never replaces a complete conversion."""
    global SHARE, BROAD, UNIVERSES
    share = Path(share)
    names = sorted(p.name for p in share.iterdir() if p.is_dir())

    def find(prefix):
        hits = [n for n in names if n.upper().startswith(prefix.upper())]
        if len(hits) != 1:
            raise SystemExit(f'{share}: expected one database folder starting "{prefix}", found {hits or "none"}')
        return hits[0]
    SHARE, BROAD = share, find(PREFIXES['nse500_cp'])
    UNIVERSES = [(uid, find(PREFIXES[uid]), aux, label) for uid, _, aux, label in UNIVERSES]


def num(x):
    return repr(float(x)) if x != int(x) else f'{float(x):.1f}'


def symbols(folder):
    root = SHARE / folder
    return {p.name: p for p in sorted(root.glob('*/*')) if p.is_file() and p.parent.name not in ('Layouts', 'WatchLists') and not p.name.startswith('broker')}


def native(path):
    data = path.read_bytes()
    try:
        rows, cut, _widened = clean(read_native(data))
    except ValueError:
        return None
    return (rows, cut, hashlib.sha256(data).hexdigest()) if len(rows) >= 2 else None


def own_prices(broad_rows, own_rows):
    """The list's own database's open/high/low/close/volume on every date it has (AmiBroker adjusts a few stocks differently per
    database: BEML, ABFRL, SIEMENS, TMPV, PCJEWELLER; Mahek BR01-05 P3/P5), the broad database's bars elsewhere scaled by the
    nearest shared date's close ratio (volume by its inverse) so the history joins without a jump. Aux flags stay the broad
    database's, so portfolio membership gates are unchanged. Returns (rows, how many bars changed)."""
    own = {r[0]: r for r in own_rows}
    first = next((r for r in broad_rows if r[0] in own and r[4] > 0), None)
    k = own[first[0]][4] / first[4] if first else 1.0
    out, changed = [], 0
    for r in broad_rows:
        o = own.get(r[0])
        if o is not None:
            if r[4] > 0 and o[4] > 0: k = o[4] / r[4]
            new = (r[0], *o[1:6], *r[6:])
        elif abs(k - 1) > 1e-6:
            new = (r[0], r[1] * k, r[2] * k, r[3] * k, r[4] * k, r[5] / k, *r[6:])
        else:
            new = r
        changed += new != r
        out.append(new)
    return out, changed


def watchlist(folder, name):
    p = SHARE / folder / 'WatchLists' / f'{name}.tls'
    return {l.strip() for l in p.read_text(encoding='utf-8', errors='replace').splitlines() if l.strip()}


def convert(out, only=None):
    out = Path(out)
    (out / 'prices').mkdir(parents=True, exist_ok=True)
    broad_files = symbols(BROAD)
    loaded, written, index = {}, {}, []

    def load(folder, name, path):
        if (folder, name) not in loaded:
            loaded[(folder, name)] = native(path)
        return loaded[(folder, name)]

    for uid, folder, aux, label in UNIVERSES:
        if only and uid not in only:
            continue
        kept = 0
        files = symbols(folder)
        listed = watchlist(folder, WATCHLIST[uid]) if uid in WATCHLIST else None
        for name, path in files.items():
            if listed is not None and name not in listed:
                continue  # not in the watchlist AmiBroker counts
            own = load(folder, name, path)
            if not own or not any(r[6 + aux] == 1 for r in own[0]):
                continue  # never in this list: not part of the universe
            rows, cut, src = own
            flags = periods([r[0] for r in rows], [r[6 + aux] for r in rows])
            # prices: the broad database's full company history when it has this stock and starts no later
            broad = load(BROAD, name, broad_files[name]) if name in broad_files else None
            price_source = folder
            if broad and broad[0][0][0] <= rows[0][0]:
                if folder == BROAD:
                    rows, cut, src, price_source = broad[0], broad[1], broad[2], BROAD
                else:
                    # the broad database's full history, with the list's own prices and volume wherever it has them
                    merged, changed = own_prices(broad[0], rows)
                    rows, cut, src = merged, broad[1], broad[2]
                    price_source = BROAD if not changed else f'{folder} (+ {BROAD} history)'

            ticker = re.sub(r'[^A-Za-z0-9&.-]', '_', name)
            if ticker not in written or written[ticker][0] != price_source:
                full = rows
                text = ','.join(COLUMNS) + '\n' + ''.join(f'{r[0]},' + ','.join(num(x) for x in r[1:]) + '\n' for r in full)
                sha = hashlib.sha256(text.encode()).hexdigest()
                rel = f'prices/{sha[:24]}.csv'
                (out / rel).write_text(text)
                written[ticker] = (price_source, rel, sha, full, 0)
            _, rel, sha, full, added = written[ticker]
            kept += 1
            index.append(dict(universe=uid, label=label, ticker=ticker, symbol=name, path=rel, first=full[0][0], last=full[-1][0],
                              bars=len(full), member_days=sum(1 for r in own[0] if r[6 + aux] == 1), periods=flags,
                              price_source=price_source, excluded_prefix_count=cut, supplemented=added, source_sha256=src, csv_sha256=sha))
        print(f'{uid}: {kept} stocks ever in the list, of {len(files)} files', file=sys.stderr)
    with (out / 'index.csv').open('w', newline='') as f:
        w = csv.DictWriter(f, INDEX)
        w.writeheader()
        w.writerows(index)
    (out / 'source.json').write_text(json.dumps({'share': str(SHARE), 'broad': BROAD, 'universes': UNIVERSES, 'vendor_hole_fill': False}, indent=1))
    return index


if __name__ == '__main__':
    a = argparse.ArgumentParser(description=__doc__)
    a.add_argument('out', help='output directory (outside Git), e.g. ~/.cache/strategy-vault-dharmil/cp-data-20261016')
    a.add_argument('--only', nargs='*', help='universe ids to convert (default: all)')
    a.add_argument('--share', help='a dated drop to convert instead of the default (…/Updated Till dd-mm-yyyy)')
    args = a.parse_args()
    if args.share:
        use_share(args.share)
    convert(args.out, set(args.only or []))
