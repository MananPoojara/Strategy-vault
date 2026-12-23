import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import delta_from_minutes as d

HEAD = "Ticker,Date,Time,Expiry Date,Open,High,Low,Close,Volume,Open Interest,Padding Flag"


def test_session_follows_the_published_rule():
    d.MIN_BARS = 1
    up, lo, hi, sh, sl, vwap, bv, sv = d.session([(10, 12, 10, 11, 100), (11, 11, 9, 9, 300), (9, 9, 9, 9, 50), (10, 10, 10, 10, 50)])
    # +100, -300, flat and same close → stays selling -50, flat but above the previous close → +50
    assert (up, lo, hi) == (150 / 500, -250 / 500, 100 / 500)
    assert (sh, sl) == (-300 / 500, 50 / 500)  # after the high's minute; after the last minute at the low
    assert abs(bv - (100 * 11 + 50 * 10) / 150 / 10) < 1e-12 and abs(vwap * 500 - (bv * 150 + sv * 350)) < 1e-9
    assert d.session([(1, 1, 1, 1, 0)]) is None


def test_each_day_uses_the_nearest_contract():
    d.MIN_BARS = 1
    with tempfile.TemporaryDirectory() as t:
        p = os.path.join(t, "X")
        os.makedirs(p)
        row = "{c},{day},09:15:00,{e},10,11,9,{close},100,0,0\n"
        for c, e, close, days in (("JAN", "2024-01-25", 11, ("2024-01-24", "2024-01-25")), ("FEB", "2024-02-29", 9, ("2024-01-24", "2024-01-25", "2024-01-29"))):
            open(os.path.join(p, c + ".csv"), "w").write(HEAD + "\n" + "".join(row.format(c=c, day=x, e=e, close=close) for x in days))
        assert d.folder((p, ["NIFTY 50"], t))[1] == 3
        got = [x.split(",")[:2] for x in open(os.path.join(t, "NIFTY_50__DELTA.csv")).read().split("\n")[1:-1]]
        assert got == [["2024-01-24", "1"], ["2024-01-25", "1"], ["2024-01-29", "0"]]


if __name__ == "__main__":
    test_session_follows_the_published_rule()
    test_each_day_uses_the_nearest_contract()
    print("ok")
