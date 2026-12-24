# Average 5-day z-score of the energy group of Bandy QTS Fig 17.13 / A.32 / 17.14 (p.235-237), per day.
# usage: python3 -I scripts/xlez_zscore.py <us-market-data dir> <us_data.csv> <out.csv>   (output installed as extra_data/us/XLEZ2005.csv)
# Members: all 33 issues with trades in Fig 17.14 (32 stocks of the Norgate files of 8 September 2020, plus the XLE fund from us_data.csv).
# Later tickers: ESV = VALPQ, CHK = CHKAQ, NE = NEBLQ, WFT = WFTIQ-201912, the 2001-2017 BTU = BTUUQ-201704, BHI = BKR.
# SE is left out: it has no trade in the book's 1995-2005 table.
# z = (close - mean of the last 5 closes) / population standard deviation of them (A.32). No value, and no count, on a
# member's first 4 bars or when the 5 closes are equal.
import csv, sys, math, collections
U, us, out = sys.argv[1], sys.argv[2], sys.argv[3]
NAMES = 'XTO-201006 WMB NBR BJS-201004 DVN VLO SII-201008 RDC-201904 NOV HAL KMI-200705 OXY CNX RIG SLB EOG EP-201205 BKR APC-201908 APA MUR HES MRO CVX SUN-201210 XOM COP VALPQ CHKAQ NEBLQ WFTIQ-201912 BTUUQ-201704'.split()
paths = {}
for r in csv.DictReader(open(U + '/index.csv')):
    if r['ticker'] in NAMES and r['basket'] in ('us_sp500_past', 'us_russell2000', 'us_russell2000_past'):
        paths.setdefault(r['ticker'], U + '/' + r['path'])
assert sorted(paths) == sorted(NAMES), set(NAMES) - set(paths)
series = [[(b['date'], float(b['close'])) for b in csv.DictReader(open(paths[t]))] for t in NAMES]
series.append([('-'.join(b['Date'].split('-')[::-1]), float(b['Close'])) for b in csv.DictReader(open(us)) if b['Ticker'] == 'XLE'])
assert len(series[-1]) > 5000
total, count = collections.defaultdict(list), collections.Counter()
for s in series:
    for i in range(4, len(s)):
        if s[i][0] > '2020-09-11': break  # the stock files end here
        w = [c for _, c in s[i - 4:i + 1]]
        if min(w) == max(w): continue
        m = math.fsum(w) / 5
        total[s[i][0]].append((s[i][1] - m) / math.sqrt(math.fsum((c - m) ** 2 for c in w) / 5))
with open(out, 'w') as f:
    f.write('Date,Z,Count\n')
    for d in sorted(total): f.write(f'{d},{math.fsum(total[d]) / len(total[d])!r},{len(total[d])}\n')
print(len(series), 'members', len(total), 'days', min(total), max(total))
