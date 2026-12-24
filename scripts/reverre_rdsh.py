# Royal Dutch and Shell ADR daily closes for Reverre's pair (printed pp.474-480), from the Norgate ETF database of 2020-09.
# usage: python3 -I scripts/reverre_rdsh.py <dir of ami.py> <out.csv>   (output installed as extra_data/us/RDSH.csv)
# RD = Norgate RDS.A; SC (Shell Transport ADR) = RDS.B x 0.862. Both equal every price the book prints (7 dates of July 1998,
# pp.476 and 478), and the six printed 30-day ratios, deviations and z-scores of Table 10-4 follow from them to 4 decimals.
# Ends 19 Jul 2005, the last day before the two companies became one (later RDS.A / RDS.B are its two share classes).
import sys
sys.path.insert(0, sys.argv[1]); import ami
a, b = ami.read('RDS.A'), ami.read('RDS.B')
days = sorted(d for d in set(a) & set(b) if d <= '2005-07-19')
with open(sys.argv[2], 'w') as f:
    f.write('Date,RD,SC\n')
    for d in days: f.write(f'{d},{round(a[d], 6)!r},{round(b[d] * 0.862, 4)!r}\n')
print(len(days), 'days', days[0], days[-1])
for d, sc, rd in (('1998-07-08', 41.25, 53.9375), ('1998-07-17', 41.4375, 53.625), ('1998-07-20', 41.0625, 53.3125), ('1998-07-21', 40.375, 52.25),
                  ('1998-07-22', 41.0625, 53.5625), ('1998-07-23', 40.125, 51.875), ('1998-07-24', 40.125, 52.75)):
    assert abs(a[d] - rd) < .002 and abs(b[d] * 0.862 - sc) < .002, (d, a[d], b[d] * 0.862)
