"""R4 #688: <T>.FUT1.rolls.csv = the two contracts' closes on every expiry day, from the NSE F&O bhavcopies.
usage: build_rolls.py <bhavcopy dir> <intraday dir holding <T>.FUT1.days.csv> <out dir>
Rows are labelled with the expiry dates of days.csv (the exchange re-dates a contract by a day or so: same contract).

Nightly (R4 #703): run with out dir = the intraday dir. The bhavcopies are read only when days.csv holds an expiry the file does not know; a file
is rewritten only to ADD rows (temp file + rename; the newest row's new expiry may be re-dated by a few days). If an older row would change,
a pair is missing or the file cannot be built, it stays as it is, an "ALERT" line is printed and the exit code is 1.
"ALERT" (exit 0) also when 8 weekdays or fewer are left until the last pair's new contract expires (at least 5 trading sessions with up to 3 NSE
holidays in them; R4 #732), or it has expired: the FUT1 data needs restaging."""
import csv, os, sys, datetime as dt
SRC, INTRA, OUT = sys.argv[1:4]
D = dt.date.fromisoformat
def day(s):
    for f in ('%Y-%m-%d', '%d-%m-%Y', '%d-%b-%Y', '%d/%m/%Y'):
        try: return dt.datetime.strptime(s.strip(), f).date().isoformat()
        except ValueError: pass
    raise ValueError(s)
def load(d, sym):
    for back in range(6):   # expiry day without a file: the last session before it
        q = (D(d) - dt.timedelta(back)).isoformat(); p = os.path.join(SRC, q + '.csv')
        if os.path.exists(p): break
    else: return d, {}
    with open(p, errors='replace') as f:
        r = csv.reader(f); ix = {k.strip(): i for i, k in enumerate(next(r))}
        return q, {day(v[ix['ExpiryDate']]): v[ix['Close']].strip() for v in r if v[ix['Instrument']].strip() == 'FUTIDX' and v[ix['Symbol']].strip() == sym}
def near(a, b): return abs((D(a) - D(b)).days) <= 5
failed = 0
for t, sym in (('NIFTY_50', 'NIFTY'), ('NIFTYBANK', 'BANKNIFTY')):
    held = sorted({r['expiry'] for r in csv.DictReader(open(f'{INTRA}/{t}.FUT1.days.csv'))})
    path = f'{OUT}/{t}.FUT1.rolls.csv'
    old = list(csv.reader(open(path))) if os.path.exists(path) else []
    def stale(end):
        # shortcut: no NSE holiday calendar here; 8 weekdays keep >= 5 sessions while no more than 3 of them are holidays
        now = dt.date.today()
        left = sum((now + dt.timedelta(k)).weekday() < 5 for k in range(1, (D(end) - now).days + 1))
        if left <= 8: print('ALERT', t, 'the last pair runs out on', end, f'({left} weekdays left) - restage the FUT1 files and run build_rolls.py')
    if len(old) > 1 and set(held) <= {x for r in old[1:] for x in r[1:3]}:
        stale(old[-1][2]); continue
    label = lambda x: next((h for h in held if near(h, x)), x)
    e, rows = held[0], []
    while e < held[-1] and not near(e, held[-1]):
        q, px = load(e, sym)
        live = sorted(x for x in px if x >= e or near(x, e))
        live = [x for x in live if (D(x) - D(q)).days >= 0]
        if len(live) < 2 or not near(live[0], e): print('ALERT NO PAIR', t, e, q, live[:3]); failed += 1; break
        n = label(live[1])
        rows.append((q, e, n, px[live[0]], px[live[1]], q + '.csv')); e = n
    table = [['date', 'old_expiry', 'new_expiry', 'old_close', 'new_close', 'source']] + [list(r) for r in rows]
    def same(a, b): return a == b or (a is old[-1] and a[:2] + a[3:] == b[:2] + b[3:] and near(a[2], b[2]))
    if len(table) < max(len(old), 2) or not all(map(same, old, table)):
        print('ALERT', t, 'rolls file NOT written: an old row would change or a pair is missing'); failed += 1; continue
    if table != old:
        with open(path + '.tmp', 'w', newline='') as f: csv.writer(f, lineterminator='\n').writerows(table)
        os.replace(path + '.tmp', path)
    stale(table[-1][2])
    print(t, len(rows), 'links', rows[0][1], '->', rows[-1][2], '| days.csv expiries', len(held), 'not reached:', sorted(set(held) - {r[1] for r in rows} - {r[2] for r in rows}))
sys.exit(1 if failed else 0)
