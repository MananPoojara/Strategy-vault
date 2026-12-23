import csv
import math
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(__file__))
import fo_daily_from_bhavcopy as fo

HEAD = "Date,ExpiryDate,Instrument,Symbol,StrikePrice,OptionType,Open,High,Low,Close,SettledPrice,Contracts,TurnOver,OpenInterest"


def test_implied_vol_round_trip():
    for call in (True, False):
        p = fo.black76(100, 105, 0.1, 0.2, call)
        assert abs(fo.implied_vol(p, 100, 105, 0.1, call) - 0.2) < 1e-6
    assert fo.implied_vol(0.0, 100, 90, 0.1, True) is None  # below intrinsic


def test_build_two_days():
    with tempfile.TemporaryDirectory() as d:
        src, out = os.path.join(d, "in"), os.path.join(d, "out")
        os.makedirs(src)
        f, k, t1 = 100.0, 100, 9 / 365
        c, p = fo.black76(f, k, t1, 0.15, True), fo.black76(f, k, t1, 0.15, False)
        day1 = [HEAD,
                f"2024-01-16,2024-01-25,FUTIDX,NIFTY,0,FUT,99,101,98,{f},{f},10,0,500",
                "2024-01-16,2024-02-29,FUTIDX,NIFTY,0,FUT,100,102,99,101,101,5,0,200",
                f"2024-01-16,2024-01-25,OPTIDX,NIFTY,{k},CE,1,1,1,{c},{c},3,0,40",
                f"2024-01-16,2024-01-25,OPTIDX,NIFTY,{k},PE,1,1,1,{p},{p},2,0,60",
                "2024-01-16,2024-01-25,OPTSTK,ACC,100,CE,1,1,1,1,1,1,0,999"]
        day2 = [HEAD, "2024-01-25,2024-01-25,FUTIDX,NIFTY,0,FUT,100,105,97,104,104,10,0,0",
                "2024-01-25,2024-02-29,FUTIDX,NIFTY,0,FUT,104,106,103,105,105,0,0,700"]
        for name, lines in (("2024-01-16.csv", day1), ("2024-01-25.csv", day2)):
            open(os.path.join(src, name), "w").write("\n".join(lines) + "\n")
        fo.build(src, out, {"NIFTY": "NIFTY 50"})
        rows = list(csv.DictReader(open(os.path.join(out, "NIFTY_50__FO.csv"))))
        a, b = rows
        assert a["EXP_NEAR"] == "20240125" and a["SESS_NEAR"] == "1" and a["SESS_EST"] == "0"
        assert float(a["FUT_OI_TOTAL"]) == 700 and float(a["FUT_NEXT_OI"]) == 200
        assert float(a["CALL_OI"]) == 40 and float(a["PUT_OI"]) == 60  # the stock option row is not counted
        # near has 1 session left (< 3): the IV switches to the next expiry, which has no options here
        assert a["ATM_IV"] == ""
        assert b["SESS_NEAR"] == "0" and float(b["CONTRACT_HIGH"]) == 105 and float(b["CONTRACT_LOW"]) == 97
        # the next contract did not trade on day 2: its close is the settle price
        assert float(b["FUT_NEXT_CLOSE"]) == 105


def test_atm_iv_on_near_expiry():
    rows = [{"ExpiryDate": "2024-02-29", "Instrument": "FUTIDX", "Symbol": "NIFTY", "StrikePrice": "0", "OptionType": "FUT",
             "Open": "1", "High": "1", "Low": "1", "Close": "100", "SettledPrice": "100", "Contracts": "5", "OpenInterest": "1"}]
    t = 44 / 365
    for k in (95, 100, 110):
        for call in (True, False):
            rows.append({"ExpiryDate": "2024-02-29", "Instrument": "OPTIDX", "Symbol": "NIFTY", "StrikePrice": str(k),
                         "OptionType": "CE" if call else "PE", "Open": "1", "High": "1", "Low": "1",
                         "Close": str(fo.black76(100, k, t, 0.12 if k == 100 else 0.5, call)), "SettledPrice": "1",
                         "Contracts": "1", "OpenInterest": "1"})
    o = fo.one_day("2024-01-16", rows, ["2024-01-16"], {})
    assert abs(o["ATM_IV"] - 12) < 1e-4 and o["SESS_EST"] == 1.
    assert not math.isnan(o["CONTRACT_HIGH"])


def test_all_builds_stocks_and_joins_a_renamed_index():
    with tempfile.TemporaryDirectory() as d:
        src, out = os.path.join(d, "in"), os.path.join(d, "out")
        os.makedirs(src)
        row = "{},2024-01-25,{},{},0,FUT,1,{},{},100,100,10,0,500"
        for day, idx, hi, lo in (("2024-01-16", "CNXIT", 120, 90), ("2024-01-17", "NIFTYIT", 110, 95)):
            lines = [HEAD, row.format(day, "FUTIDX", idx, hi, lo), row.format(day, "FUTSTK", "M&M", hi, lo),
                     row.format(day, "FUTIDX", "DJIA", hi, lo)]
            open(os.path.join(src, day + ".csv"), "w").write("\n".join(lines) + "\n")
        px = os.path.join(d, "mm.csv")
        open(px, "w").write("Date,Open,High,Low,Close\n2024-01-16,100,100,100,100\n2024-01-17,100,100,100,100\n")
        fo.build(src, out, fo.INDICES, {"M&M": px}, {}, workers=2)
        assert sorted(os.listdir(out)) == ["M&M__FO.csv", "NIFTYIT__FO.csv"]
        for f in ("NIFTYIT__FO.csv", "M&M__FO.csv"):
            rows = list(csv.DictReader(open(os.path.join(out, f))))
            assert len(rows) == 2 and (rows[1]["CONTRACT_HIGH"], rows[1]["CONTRACT_LOW"]) == ("120", "90")  # since the first session


def test_a_split_and_a_rename_give_one_series_in_the_stock_files_units():
    days = [f"2024-0{m}-{x:02d}" for m in (1, 2, 3) for x in (5, 15, 25)]
    with tempfile.TemporaryDirectory() as d:
        src, out, px = os.path.join(d, "in"), os.path.join(d, "out"), os.path.join(d, "px.csv")
        os.makedirs(src)
        open(px, "w").write("Date,Open,High,Low,Close\n" + "".join(f"{x},50,50,50,50\n" for x in days))
        for x in days:
            split = x >= "2024-02-15"  # 1:2 in the middle of the February contract, and a new symbol from the same day
            c, oi = (50, 2000) if split else (100, 1000)
            row = f"{x},{x[:8]}25,FUTSTK,{'NEW' if split else 'OLD'},0,FUT,{c},{c * 1.1},{c * .9},{c},{c},10,0,{oi}"
            open(os.path.join(src, x + ".csv"), "w").write(HEAD + "\n" + row + "\n")
        fo.build(src, out, {}, {"NEW": px}, {"OLD": ["NEW"]}, workers=1)
        assert os.listdir(out) == ["NEW__FO.csv"]
        rows = list(csv.DictReader(open(os.path.join(out, "NEW__FO.csv"))))
        assert [r["Date"] for r in rows] == days
        assert {(r["FUT_NEAR_CLOSE"], r["FUT_NEAR_OI"], r["CONTRACT_HIGH"], r["CONTRACT_LOW"]) for r in rows} == {("50", "2000", "55", "45")}


def test_one_volatile_expiry_is_not_a_corporate_action():
    e = [f"2024-{m:02d}-25" for m in range(1, 7)]
    assert fo.price_factors(e, e, [100, 100, 106, 100, 100, 100], [100] * 6) == [1.] * 6
    assert fo.price_factors(e, e, [200, 200, 200, 100, 100, 100], [100] * 6) == [math.exp(math.log(2))] * 3 + [1.] * 3


def test_a_zero_listing_price_is_blank_and_a_rebased_index_is_restated():
    x = dict(ExpiryDate="2004-06-24", Instrument="FUTIDX", Open="0", High="0", Low="0", Close="0", SettledPrice="0", Contracts="0", OpenInterest="0")
    assert math.isnan(fo.one_day("2004-05-27", [x], ["2004-05-27"], {})["FUT_NEAR_CLOSE"])
    o = {**dict.fromkeys(fo.COLS, 1000.), "EXP_NEAR": math.nan}
    rows, _ = fo.finish("NIFTYIT", [(d, dict(o), []) for d in ("2004-05-27", "2004-05-28")], None)
    assert [r["FUT_NEAR_CLOSE"] for _, r in rows] == [100., 1000.]
