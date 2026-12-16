//! Colin Alexander, 'The Streetsmart Guide to Timing the Stock Market: When to Buy, Sell, and Sell Short' (Wiley / McGraw-Hill; research share Manan Pujara/Book-to-rust/Books/Colin Alexander/),
//! Chapter 'On Balance Volume (OBV): Some Innovative Uses' (printed pp.92-94, pdf pages 107-109): OBV 1 against a ten-month average of OBV (OBV 10) on the monthly chart; interpretation rule 3:
//! 'OBV gives a buy signal when OBV 1 crosses the rising OBV 10. A downside crossover constitutes a sell signal when OBV 10 is pointing down.' Book id `csgts`.
//! Lane K4 (catalogue 14 Dec 2026, D039296, a re-read of an 'unreadable' book). Independent reference authors/catalog-1214/k4/csgts_ref.py.
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "csgts";
const ID: &str = "csgts_obv_monthly";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints (printed p.92): 'each day's total trading volume is added to the cumulative sum when the closing price is higher than the close of the previous day. When the closing price is lower, the day's volume is subtracted' (OBV), and (p.93) 'plotting the OBV line (OBV 1) together with a ten-bar moving average of OBV (OBV 10)' on the monthly chart, with interpretation rule 3: 'OBV gives a buy signal when OBV 1 crosses the rising OBV 10. A downside crossover constitutes a sell signal when OBV 10 is pointing down.' Rule 4 (a new upturn of OBV 1 above a rising OBV 10), rules 1-2, 5-8 (zigzag, rounding and divergence patterns) and rule 9 (the weekly and daily OBV 'should normally confirm' the monthly signal) are chart judgements and are not coded. Choices: (1) the monthly chart is the calendar months of the stock's own series, OBV 1 is the cumulative OBV at the month's last bar, OBV 10 its ten-month simple average, a signal is judged at the month's last close and filled there (the series' final month is judged at its last available bar); (2) 'crosses' = OBV 1 at or below OBV 10 at the previous month end and above it now (and the mirror), 'rising' / 'pointing down' = OBV 10 above / below its value a month earlier; (3) OBV is accumulated from the first bar of the series with the series volume, an unchanged close adds nothing; (4) after a buy signal the position is long and after a sell signal short (stop and reverse; the book says to short on the monthly OBV sell signal, p.94 rule 9), the first position is taken on the first signal. The book prints no trade list or performance for the rule (General Electric is shown as a chart), so nothing can be compared with the book.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Monthly OBV 1 crossing its rising ten-month OBV average: buy, sell and reverse", group: "Streetsmart Guide to Timing the Stock Market", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"plotting the OBV line (OBV 1) together with a ten-bar moving average of OBV (OBV 10)\" on the monthly chart; OBV adds each day's volume when the close is higher than the previous close and subtracts it when lower (pp.92-93)",
            "E|\"OBV gives a buy signal when OBV 1 crosses the rising OBV 10\" (p.93, rule 3); the mirror, a sell (short) signal, at the downside crossover \"when OBV 10 is pointing down\"",
            "X|\"A downside crossover constitutes a sell signal when OBV 10 is pointing down\" (p.93): the long is closed at the sell signal and the position reverses; the book's chart-pattern rules and the weekly / daily confirmation are not coded"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("csgts_obv", "Monthly OBV crossover", "volume trend")) }
pub fn params(_id: &str) -> Option<Vec<crate::connors::ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() || !x.has_volume { return Some(Vec::new()); }
    let n = x.r.len();
    let c = &x.c;
    // cumulative OBV, month-end bar indices
    let mut obv = vec![0.0; n];
    for i in 1..n {
        let v = x.r[i].volume.unwrap_or(0.0).max(0.0);
        obv[i] = obv[i - 1] + if c[i] > c[i - 1] { v } else if c[i] < c[i - 1] { -v } else { 0.0 };
    }
    let mut me: Vec<usize> = Vec::new(); // month-end bars
    for i in 0..n { if i + 1 == n || x.r[i].date[..7] != x.r[i + 1].date[..7] { me.push(i); } }
    let m = me.len();
    let o1: Vec<f64> = me.iter().map(|&i| obv[i]).collect();
    let mut o10 = vec![f64::NAN; m];
    for k in 9..m { o10[k] = o1[k - 9..=k].iter().sum::<f64>() / 10.0; }
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for k in 10..m {
        let t = me[k];
        // the last month end can be a partial month: only complete months (the series' final bar is the last of its month in the data)
        if t < from || t > to { continue; }
        let up = o1[k - 1] <= o10[k - 1] && o1[k] > o10[k] && o10[k] > o10[k - 1];
        let dn = o1[k - 1] >= o10[k - 1] && o1[k] < o10[k] && o10[k] < o10[k - 1];
        let dir = if up { 1.0 } else if dn { -1.0 } else { continue };
        if let Some((d, e)) = cur {
            if d == dir { continue; }
            out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i: t, exit_px: c[t], reason: "OBV crossover".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
        }
        cur = Some((dir, t));
    }
    if let Some((d, e)) = cur {
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csgts_alternates() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i == w[0].exit_i && w[1].dir == -w[0].dir); }
    }
}
