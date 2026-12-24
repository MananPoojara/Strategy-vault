# Monthly trend breadth of the 100 most traded held stocks (card clmkb_breadth_turn, Clasing pp.93-104, note 2 pp.101-102).
# usage: python3 -I clasing_breadth.py <us-market-data dir> <out.csv>
# Stocks: current + past S&P 500 files (survivor sample, not the book's 100 largest NYSE names). Per month: rank by
# 12-month dollar volume, 30-week MA now against 9 weeks earlier, extended to a year; up = above +10%, down = below -10%.
# Only weeks that ended inside the month are read. Raw percentages; the 4-month average and the rule are in the card.
import bisect, csv, datetime as dt, sys

U, out = sys.argv[1], sys.argv[2]
FIRST, LAST = '1950-01', '2020-08'  # September 2020 is incomplete in the files (they end 2020-09-11)
ms = [f'{y}-{m:02d}' for y in range(1950, 2021) for m in range(1, 13) if f'{y}-{m:02d}' <= LAST]
past = {}
for r in csv.DictReader(open(U + '/index.csv')):
    if r['basket'] in ('us_sp500', 'us_sp500_past'):
        past[r['path']] = past.get(r['path'], True) and r['basket'] == 'us_sp500_past'
rec = {m: [] for m in ms}
month_end = {}
for p in sorted(past):
    wk, dv = {}, {}
    with open(U + '/' + p) as f:
        for b in csv.DictReader(f):
            d, c = b['date'], float(b['close'])
            m = d[:7]
            month_end[m] = max(month_end.get(m, d), d)
            wk[dt.date.fromisoformat(d).isocalendar()[:2]] = (d, c)
            dv[m] = dv.get(m, 0) + c * float(b['volume'] or 0)
    ks = sorted(wk)
    ld, cl = [wk[k][0] for k in ks], [wk[k][1] for k in ks]
    for j, m in enumerate(ms):
        i = bisect.bisect_right(ld, m + '-31') - 1
        if i < 38 or ld[i][:7] != m:
            continue
        s = (sum(cl[i - 29:i + 1]) / sum(cl[i - 38:i - 8]) - 1) * 52 / 9
        rec[m].append((sum(dv.get(x, 0) for x in ms[max(0, j - 11):j + 1]), s, past[p]))
n = 0
with open(out, 'w') as f:
    f.write('ReleaseDate,Month,Up,Down,Past\n')
    for m in ms:
        if len(rec[m]) < 100:
            continue
        top = sorted(rec[m], reverse=True)[:100]
        up, dn = sum(s > .1 for _, s, _ in top), sum(s < -.1 for _, s, _ in top)
        assert up + dn <= 100
        f.write(f"{month_end[m]},{m.replace('-', '')},{up},{dn},{sum(x for _, _, x in top)}\n")
        n += 1
print(len(past), 'files', n, 'months')
