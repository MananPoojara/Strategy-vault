//! Andrew Pole, "Statistical Arbitrage: Algorithmic Trading Insights and Techniques" (book id `polesa`, catalogue row D058690), Ch.3 "Rule 2" (printed pp.38-44, 60, 65): the pair spread
//! is the daily closing price DIFFERENCE in dollars (Continental Airlines minus AMR, one share each); the limits are recalculated daily over the last 60 days: sell (short) the spread at
//! `max - 20 percent of the range`, buy it at `min + 20 percent of the range`; Rule 2 reverses at the limit ("a position was always held"). Two-leg spread account (spread.rs).
//! Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/polesa_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "polesa";
const ID: &str = "polesa_cal_amr";
pub const IDS: &[&str] = &[ID];
pub fn is_spread(id: &str) -> bool { IDS.contains(&id) }

/// The book's pair, from the vault's own basket files (Norgate delisted names): Continental Airlines (CAL-201009, Russell 2000 past) and AMR Corp (AAMRQ-201312, S&P 500 past).
const LEGS: [(&str, &str, &str); 2] = [("CAL", "us_russell2000_past", "CAL-201009"), ("AMR", "us_sp500_past", "AAMRQ-201312")];
fn key(sym: &str) -> String { format!("POLE.{sym}.Close") }
pub fn pair_series(cat: &crate::baskets::Catalogue) -> Vec<((String, String), std::collections::BTreeMap<String, f64>)> {
    let mut out = Vec::new();
    for (sym, basket, ticker) in LEGS {
        let bk = format!("basket:{basket}:{ticker}");
        if !cat.contains(&bk) { continue; }
        match cat.adjusted_rows(&bk) {
            Ok(rows) => out.push((("SPY".to_string(), key(sym)), rows.into_iter().map(|r| (r.date, r.close)).collect())),
            Err(e) => eprintln!("warning: polesa stock {bk} not loaded: {e}"),
        }
    }
    out
}

const NOTE: &str = "[Stated rule with a printed result, audit row D058690 (rules_found, lead 05:56 order, R4 #474); 3 counted unstated choices (R4 #339/#400)] Printed (Ch.3 pp.38-44, 60, 65): 'Rule 2': spread = the daily closing price difference in dollars, Continental (CAL) minus AMR, adjusted closes; the upper boundary 'short the spread' is the maximum spread minus 20 percent of the range, the lower boundary 'buy the spread' is the minimum spread plus 20 percent of the range, both over a look-back of three months (60 days, pp.60, 65); Rule 2 replaces the exit by a reversal ('reverse the long and short positions'), 'a position was always held'. The book reports 19 trades, 15 winners and 4 losers on CAL-AMR 2000-2003, ignoring the first quarter of 2000 because the limits are computed on insufficient data (p.44). Counted readings: (1) one share of each stock (the dollar spread implies it but does not say it), so a long spread is long one CAL and short one AMR and the trade return is the dollar spread move over the gross entry value of the two legs; (2) fills at the signal day's close (the book gives no fill bar); (3) costs are the vault's setting per side on each leg's value (the book prints none). Window and margin are parameters (60 and 20). The dollar spread is formed on the vault's split-adjusted closes, so windows before the last split (all of 1999-2003 for stocks that later split) use split-adjusted dollars, not the prices the book printed; the book's own count is still reproduced. The vault's CAL and AMR files are the Norgate delisted-name files (CAL-201009, AAMRQ-201312) joined by exact date on the SPY calendar. Run on the SPY calendar from 2000-04-03 to 2003-12-31 the rule closes 19 trades, 15 winners and 4 losers: the book's count, reproduced (reference authors/conv-1214/K6/polesa_ref.py, 0 mismatches). The first campaign is state-dependent: the position is flat until the first limit is touched after the start date.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pair spread reversal with 60-day automatic range calibration (Continental / AMR)", group: "Pole · Statistical Arbitrage (Ch.3 Rule 2)", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: crate::connors::claim("19", "79%", "-", "-", "CAL-AMR 2000-2003: 19 trades, 15 winners, 4 losers (p.44)"), rules: &[
            "F|Spread = Continental minus AMR daily closing price difference in dollars; limits over the last 60 days: upper = max - 20% of the range, lower = min + 20% of the range (pp.43-44, 60, 65).",
            "E|Short the spread when it reaches the upper limit, buy it when it reaches the lower limit (p.44).",
            "X|Rule 2: reverse the long and short positions at the opposite limit; a position was always held (p.39).",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { is_spread(id).then_some(("polesa", "Pair spread reversal", "Rule 2")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    is_spread(id).then(|| vec![ParamDef { key: "n", label: "Look-back window (days; book 60)", def: 60., min: 10., max: 250., step: 5. },
        ParamDef { key: "pct", label: "Margin inside the range (percent; book 20)", def: 20., min: 0., max: 45., step: 5. }])
}
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    is_spread(id).then(|| rule2(x, from, to, p))
}

fn rule2(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: this pairs rule trades two actual stocks (Continental Airlines and AMR) and runs only on the SPY calendar; the index is the calendar and the benchmark, never a stand-in for the stocks".into());
    }
    let miss = |s: &str| format!("needs_data: the {s} stock prices are not loaded in this engine; no price is filled in");
    let (a, b) = (x.series(&key("CAL")).ok_or_else(|| miss("Continental Airlines (CAL-201009)"))?, x.series(&key("AMR")).ok_or_else(|| miss("AMR Corp (AAMRQ-201312)"))?);
    let (n, margin) = (num(p, "n", 60.).round().max(2.) as usize, num(p, "pct", 20.) / 100.);
    let j = spread::joint(&[a, b, &x.c]);
    let s: Vec<f64> = j.iter().map(|&i| a[i] - b[i]).collect();
    let legs = [Leg { qty: 1., px: a, base: a, mult: 1. }, Leg { qty: -1., px: b, base: b, mult: 1. }];
    let mut out = Vec::new();
    let (mut dir, mut ke) = (0i8, 0usize);
    let mk = |k0: usize, xi: usize, d: i8, why: String, open: bool| spread::position(&legs, d as f64, j[k0], xi, why, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[j[k0]].date));
    for (k, &i) in j.iter().enumerate() {
        if i > to { break; }
        if i < from || k + 1 < n { continue; }
        let w = &s[k + 1 - n..=k];
        let (mx, mn) = (w.iter().cloned().fold(f64::MIN, f64::max), w.iter().cloned().fold(f64::MAX, f64::min));
        let r = mx - mn;
        let new: i8 = if s[k] >= mx - margin * r { -1 } else if s[k] <= mn + margin * r { 1 } else { dir };
        if new != dir {
            if dir != 0 { out.push(mk(ke, i, dir, format!("reversed at the {} close: spread {:.2} reached the {} limit", x.r[i].date, s[k], if new < 0 { "upper" } else { "lower" }), false)?); }
            dir = new; ke = k;
        }
    }
    if dir != 0 {
        let xi = j.partition_point(|&i| i <= to).checked_sub(1).map(|q| j[q]).unwrap_or(j[ke]);
        out.push(mk(ke, xi, dir, "still open at the last bar (marked at its close)".into(), true)?);
    }
    Ok(out)
}
