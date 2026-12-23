# Advance/decline counts of the CURRENT (8 Sep 2020) S&P 500 members, per day (Bandy QTS Fig 17.9, p.231-232).
# usage: python3 -I scripts/sp500cur_ad.py <us-market-data dir> <out.csv>   (output installed as extra_data/us/SP500CUR_AD.csv)
# Source: the held Norgate US daily files (export of 8 September 2020), index.csv basket us_sp500, index.csv sha256 3660d564...
# Built 24 Dec 2026: 505 members, 17,789 days, output sha256 855fef19...
import csv, sys, collections
U, out = sys.argv[1], sys.argv[2]
adv, dec, cnt = collections.Counter(), collections.Counter(), collections.Counter()
n = 0
for r in csv.DictReader(open(U + '/index.csv')):
    if r['basket'] != 'us_sp500': continue
    n += 1; prev = None
    for b in csv.DictReader(open(U + '/' + r['path'])):
        d, c = b['date'], float(b['close'])
        cnt[d] += 1
        if prev is not None: adv[d] += c > prev; dec[d] += c < prev
        prev = c
with open(out, 'w') as f:
    f.write('Date,Advances,Declines,Count\n')
    for d in sorted(cnt): f.write(f'{d},{adv[d]},{dec[d]},{cnt[d]}\n')
print(n, 'members', len(cnt), 'days', min(cnt), max(cnt))
assert all(adv[d] + dec[d] <= cnt[d] for d in cnt)
