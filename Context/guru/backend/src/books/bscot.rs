//! Briese, "The Commitments of Traders Bible" (catalogue row D053738), Ch.9 The Trading Rules (printed pp.98-101, Table 9.1): two simple moving averages of the large-speculator (fund) COT Index on daily points, buy on the open after the fast average rises through the slow from below, reverse on the opposite cross, always in the market, no stop.
//! Live on the one COT held (S&P 500, extra_data/us/COT_138741.csv, 1986-2021; report usable from its Friday ReleaseDate, R4 #372; the older rows without a release date are gaps), run on SPX. Book id `bscot`. Lane K2, 19 Dec 2026; recounted after REV-1219u (2 counted readings). Independent reference authors/conv-1123/K2/bscot/bscot_cmp.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "bscot";
const ID: &str = "bscot_cot_ma";
const SERIES: &[&str] = &["COT_138741.NonCommLong", "COT_138741.NonCommShort"];

const NOTE: &str = "[HELD (REV-1219y, rule 0j-3): the book prints 137 S&P 500 trades in Table 9.1; this reading gives 546 on 1995-2021 and the weekly-average reading about 158, so it is not the book's; no result is published] [Declared adaptation (R4 #340) + 2 counted unstated choices (R4 #339/#400)] Printed: moving averages of the large speculator (fund) COT Index on daily points of the weekly data, the fast rising through the slow from below is a buy on the next open, the reverse a sell, always in, no stop; the S&P 500 pair is 5 and 14 (best of the pairs tried, Table 9.1: $321,200 over 137 trades, window not stated, futures dollars). Counted: (1) the COT Index look-back is the book's own 36 months, 156 weekly reports (Ch.6: the original three years; the test does not repeat it); (2) the large speculators are the non-commercial reports, net = long minus short, spreading left out. Engine conventions, not counted (R4 #493): the index is 100 x (net - lowest net) / (highest net - lowest net) over the last 156 reports and gives no signal until 156 reports have been released; a report is usable from its ReleaseDate (R4 #372, the Friday release), so the first signal bar is that day and the order fills at the next open (the book's rule); a new report is a bar where the pair changes; averages are over trading days; the first cross sets the first position; run on SPX in index points (the book trades one futures contract, so its dollars are not comparable) over the years where the COT file carries release dates (Oct 1992 to Sep 2021).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Briese COT crossover: fast over slow average of the large-speculator COT Index, always in the market", group: "Briese · The Commitments of Traders Bible (Ch.9)", session: 0,
        dir: "Long/Short", status: Status::NotTestable("HELD: the rule is coded on the held S&P 500 COT, but the book's Table 9.1 prints 137 S&P 500 trades and both the daily and the weekly reading of the 5/14 averages are far from it (546 and about 158 on 1995-2021); the reading was not found, so no result is published (R4 #484, REV-1219y)"), needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "F|\"I create two moving averages of the large speculator COT Index ... using daily data points, although the COT data changes only on a weekly basis\" (p.98); COT Index = (net - minimum net) / (maximum net - minimum net) over the look-back, three years in Ch.6",
            "E|\"Cover short and buy long on the open of the day following the faster COT moving average rising above the slower moving average from below\" (p.99)",
            "X|\"Cover long and sell short on the open of the day following the faster-moving average dropping beneath the slower-moving average from above. The model is always in the market, with no stop loss\" (p.99)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bscot", "Briese COT crossover", "fast over slow average of the large-speculator COT Index")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if true { return None; } // HELD (REV-1219y)
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast average, days (5)", 5., 2., 30., 1.), p("slow", "Slow average, days (14)", 14., 3., 60., 1.), p("weeks", "COT Index look-back, weekly reports (156)", 156., 13., 260., 1.)])
}
pub fn index_only() -> &'static str { "Briese COT crossover on the S&P 500 COT: run on the actual S&P 500 index (SPX) only, since the COT held is the S&P 500 futures one; a declared adaptation (R4 #340); UNVERIFIED" }

/// Daily position (+1/-1/0) from the COT Index averages; `net` is the per-bar net of the latest released report (NaN before any).
pub fn targets(net: &[f64], fast: usize, slow: usize, weeks: usize) -> Vec<i8> {
    let n = net.len();
    let mut rep: Vec<f64> = vec![];
    let mut idx = vec![f64::NAN; n];
    for i in 0..n {
        if !net[i].is_finite() { continue; }
        if rep.last().map_or(true, |l| *l != net[i]) { rep.push(net[i]); }
        if rep.len() >= weeks {
            let w = &rep[rep.len() - weeks..];
            let (lo, hi) = w.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, v| (a.0.min(*v), a.1.max(*v)));
            if hi > lo { idx[i] = 100.0 * (net[i] - lo) / (hi - lo); }
        }
    }
    let ma = |i: usize, m: usize| -> f64 { if i + 1 < m { return f64::NAN; } let w = &idx[i + 1 - m..=i]; if w.iter().all(|v| v.is_finite()) { w.iter().sum::<f64>() / m as f64 } else { f64::NAN } };
    let (mut st, mut pd) = (0i8, f64::NAN);
    let mut out = vec![0i8; n];
    for i in 0..n {
        let (f, s) = (ma(i, fast), ma(i, slow));
        if f.is_finite() && s.is_finite() {
            if pd.is_finite() { if pd <= 0.0 && f > s { st = 1; } else if pd >= 0.0 && f < s { st = -1; } }
            pd = f - s;
        } else { pd = f64::NAN; }
        out[i] = st;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let _ = (id, x, from, to, p); // HELD (REV-1219y): no results published
    if true { return None; }
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let (fast, slow, weeks) = (g("fast", 5.), g("slow", 14.), g("weeks", 156.));
    let (Some(l), Some(s)) = (x.series(SERIES[0]), x.series(SERIES[1])) else { return Some(vec![]) };
    let net: Vec<f64> = l.iter().zip(s).map(|(a, b)| a - b).collect();
    let tgt = targets(&net, fast, slow, weeks);
    Some(target_trades(x, &tgt, from, to, true, "fast COT average crossed the slow"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crosses_set_the_position_and_it_is_flat_before_the_first_one() {
        // weekly steps of 5 days: net rises, falls, rises again; the 2- and 3-day averages of the index cross down, then up
        let mut net = vec![];
        for w in 0..40 { let v = if w < 10 { w as f64 } else if w < 22 { 20. - w as f64 } else { w as f64 - 24. }; for _ in 0..5 { net.push(v); } }
        let t = targets(&net, 2, 3, 5);
        assert_eq!(t[0], 0);
        let (d, u) = (t.iter().position(|v| *v == -1), t.iter().position(|v| *v == 1));
        assert!(d.is_some() && u.is_some() && d < u, "{d:?} {u:?}");
    }
}
