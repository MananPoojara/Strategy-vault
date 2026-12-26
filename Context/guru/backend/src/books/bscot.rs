//! Briese, "The Commitments of Traders Bible" (catalogue row D053738), Ch.9 The Trading Rules (printed pp.98-101, Table 9.1): two simple moving averages of the large-speculator (fund) COT Index on daily points, buy on the open after the fast average rises through the slow from below, reverse on the opposite cross, always in the market, no stop.
//! Live on SPY at its own open (R4 #799: the &SP opens from August 1995 are not pit opens, #330) with the S&P 500 futures COT (extra_data/us/COT_138741.csv; each report used from its ReleaseDate, R4 #372; rows without one are gaps). Book id `bscot`. Lane K2 coded it, held on the trade count (REV-1219y); lane K4 (25 Dec 2026) re-read p.97-98: the printed window is about seven years from 2000. Reference: authors/code-1123/k4bscot/ref_spy.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "bscot";
const ID: &str = "bscot_cot_ma";
const SERIES: &[&str] = &["COT_138741.NonCommLong", "COT_138741.NonCommShort", "COT_138741.OpenInterest"];

const NOTE: &str = "The author's own warning: the rule is 'not intended for actual trading' (p.100; no stop loss, not statistically verified), and Table 9.1 shows the best pair of averages picked for each market. [4 counted unstated choices (R4 #339); unverified] Printed (pp.97-101): two moving averages of the large-speculator COT Index on daily points of the weekly data, aligned to the day of each release; the fast rising through the slow is a buy on the next open, the reverse a sell short, always in, no stop; S&P 500 pair 5 and 14. Counted: (1) the COT Index look-back is the book's 36 months of Ch.6, taken as 156 weekly reports; (2) the large speculators are the CFTC non-commercial traders; (3) their net position is long minus short, spreads left out; (4) the moving averages are simple. Reports released on one day (1997, 2001, 2013) count once, as the latest of them. Declared, not counted: the book tests S&P 500 futures; this card trades SPY at SPY's own open (R4 #799), because from August 1995 the open of the futures series held here is not the trading-pit open (R4 #330) and every signal comes after that; the signal is still the S&P 500 futures COT; the book uses the futures-and-options combined report, held here is the futures-only report; release timing differs (the held reports are released on Fridays, or the next working day; the book's combined report came every one to two weeks until October 2000 and on Mondays from then to January 2002, p.98); no commission or slippage beyond the run's settings. Table 9.1 prints $321,200 over 137 trades on the future for about seven years from 2000; the page gives no end date. SPY prices are without dividends. Figures are the engine's closed trades. SPY, 2000 to 2006: 144 closed trades, 56.3% winners, +0.23% a trade; one more trade open at the end (+0.18%); +29.7% compounded including it. SPY, 13 Nov 1995 to 19 Nov 2021: 543 closed trades, 49.9% winners, -0.03% a trade; one more open at the end (+7.4%); -37.4% compounded including it. The run ends there because the full-size S&P 500 future was delisted and its last report held was released on 17 Sep 2021. Sensitivity on the futures series, 2000 to 2006, not offered as a result: +250.1 points ($62,525 at $250) filled at the stored open, -261.6 points filled at the close of the fill day; neither reaches the printed profit, so the profit is NOT reproduced and no explanation was found. The book says that 'applying these trading rules to data prior to 2000 shows only marginally profitable results' (pp.102-103).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Briese COT crossover: fast over slow average of the large-speculator COT Index, always in the market", group: "Briese · The Commitments of Traders Bible (Ch.9)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "F|\"I create two moving averages of the large speculator COT Index ... using daily data points, although the COT data changes only on a weekly basis\" (p.99); COT Index = (net - minimum net) / (maximum net - minimum net) over the look-back, three years in Ch.6",
            "E|\"Cover short and buy long on the open of the day following the faster COT moving average rising above the slower moving average from below\" (p.100)",
            "X|\"Cover long and sell short on the open of the day following the faster-moving average dropping beneath the slower-moving average from above. The model is always in the market, with no stop loss\" (p.100)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bscot", "Briese COT crossover", "fast over slow average of the large-speculator COT Index")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast average, days (5)", 5., 2., 30., 1.), p("slow", "Slow average, days (14)", 14., 3., 60., 1.), p("weeks", "COT Index look-back, weekly reports (156)", 156., 13., 260., 1.)])
}
/// COT Index per bar. `rows` is (long, short, open interest) of the latest released report (NaN before any); a change in any of
/// the three starts a new report, so a report with an unchanged net still counts in the look-back.
pub fn cot_index(rows: &[[f64; 3]], weeks: usize) -> Vec<f64> {
    let (mut rep, mut last): (Vec<f64>, _) = (vec![], None);
    let mut idx = vec![f64::NAN; rows.len()];
    for (i, row) in rows.iter().enumerate() {
        if !row.iter().all(|v| v.is_finite()) { continue; }
        let net = row[0] - row[1];
        if last != Some(row) { last = Some(row); rep.push(net); }
        if rep.len() >= weeks {
            let w = &rep[rep.len() - weeks..];
            let (lo, hi) = w.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, v| (a.0.min(*v), a.1.max(*v)));
            if hi > lo { idx[i] = 100.0 * (net - lo) / (hi - lo); }
        }
    }
    idx
}
/// Daily position (+1/-1/0) from the COT Index averages.
pub fn targets(rows: &[[f64; 3]], fast: usize, slow: usize, weeks: usize) -> Vec<i8> {
    let n = rows.len();
    let idx = cot_index(rows, weeks);
    let ma = |i: usize, m: usize| -> f64 { if i + 1 < m { return f64::NAN; } let w = &idx[i + 1 - m..=i]; if w.iter().all(|v| v.is_finite()) { w.iter().sum::<f64>() / m as f64 } else { f64::NAN } };
    let (mut st, mut pd) = (0i8, f64::NAN);
    let mut out = vec![0i8; n];
    for i in 0..n {
        let (f, s) = (ma(i, fast), ma(i, slow));
        if f.is_finite() && s.is_finite() {
            // equal averages are a touch, not a cross: snap float noise (a flat index gives exactly equal averages)
            let d = if (f - s).abs() < 1e-9 { 0.0 } else { f - s };
            if pd.is_finite() { if pd <= 0.0 && d > 0.0 { st = 1; } else if pd >= 0.0 && d < 0.0 { st = -1; } }
            pd = d;
        } else { pd = f64::NAN; }
        out[i] = st;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let (fast, slow, weeks) = (g("fast", 5.), g("slow", 14.), g("weeks", 156.));
    let (past, y) = super::history(x, SERIES)?; // R4 #933
    let mut rows: Vec<[f64; 3]> = vec![];
    // the history holds one row per release; the averages are on daily points, so each report is repeated on the weekdays up to the next
    // shortcut: exchange holidays count as days in the history; use a real daily calendar if the first crosses ever need it
    let dates: Vec<i64> = super::full_series(SERIES[0]).map_or(vec![], |m| m.keys().take(past).map(|d| crate::release::days(d)).collect());
    for (k, &d) in dates.iter().enumerate() {
        let next = dates.get(k + 1).copied().unwrap_or_else(|| crate::release::days(&x.r[0].date));
        rows.extend((d..next).filter(|n| (n + 3).rem_euclid(7) < 5).map(|_| [y[0][k], y[1][k], y[2][k]]));
    }
    let daily = rows.len();
    rows.extend((past..y[0].len()).map(|i| [y[0][i], y[1][i], y[2][i]]));
    let mut tgt = targets(&rows, fast, slow, weeks);
    let before = daily.checked_sub(1).map_or(0, |i| tgt[i]);
    let mut tgt = tgt.split_off(daily);
    if before != 0 && tgt[0] == before { super::rbtie::drop_first_state(&mut tgt, 0); } // R4 #926
    Some(target_trades(x, &tgt, from, to, true, "fast COT average crossed the slow"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crosses_set_the_position_and_it_is_flat_before_the_first_one() {
        // weekly steps of 5 days: net rises, falls, rises again; the 2- and 3-day averages of the index cross down, then up
        let mut net = vec![];
        for w in 0..40 { let v = if w < 10 { w as f64 } else if w < 22 { 20. - w as f64 } else { w as f64 - 24. }; for _ in 0..5 { net.push([v, 0., w as f64]); } }
        let t = targets(&net, 2, 3, 5);
        assert_eq!(t[0], 0);
        let (d, u) = (t.iter().position(|v| *v == -1), t.iter().position(|v| *v == 1));
        assert!(d.is_some() && u.is_some() && d < u, "{d:?} {u:?}");
    }
    #[test]
    fn a_report_with_an_unchanged_net_still_counts_in_the_look_back() {
        // nets 0, 10, 10, 5 (open interest tells the two 10s apart): the last 3 reports are 10, 10, 5, so 5 is the low (0, not 50)
        let rows = [[0., 0., 1.], [10., 0., 2.], [10., 0., 3.], [10., 0., 3.], [5., 0., 4.]];
        assert_eq!(cot_index(&rows, 3)[4], 0.0);
    }
}
