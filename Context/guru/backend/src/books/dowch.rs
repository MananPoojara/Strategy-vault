//! Edwards, Magee and Bassetti, "Technical Analysis of Stock Trends" (9th ed.; book ids `dowch`, catalogue rows D012578 and D042147, same text), Ch.5.1 (pdf p.100, printed p.54):
//! Colby's Dow-Theory channel-breakout algorithm: enter long when INDU makes a new 9-day high and TRAN a new 39-day high; close long and enter short when INDU makes a new 22-day low and TRAN a
//! new 166-day low; cover when INDU makes a new 36-day high and TRAN a new 32-day high. Lane K4, 19 Dec 2026. Reference authors/catalog-1214/k4/dowch_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "dowch";
const ID: &str = "dowch_colby";
pub const SERIES: &[&str] = &["DJ_TRANSPORT"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] Printed (Ch.5.1, printed p.54, quoting Colby): 1 enter long when INDU rises to a new 9-trading day high and TRAN to a new 39-trading day high; 2 close long when INDU falls to a new 22-day low and TRAN to a new 166-day low; 3 enter short on the same 22-day and 166-day lows; 4 cover when INDU rises to a new 36-day high and TRAN to a new 32-day high. The book prints no result for it (it quotes the rules 'without further comment', pdf p.100), so nothing is compared (R4 #368). Ours: (1) the test is on closes, and a new N-day high is a close above the highest of the previous N closes (a low likewise); (2) the signal is on the close and the fill is the next open (engine convention); (3) a new position is taken only when flat, but a cover day may re-enter long the same day if the long test holds, and the long exit is the short entry on the same bar; (4) one unit, run on the Norgate Dow Jones Industrial Average with the Dow Jones Transportation Average ($DJT) as TRAN, both ending 2020-09-04. An ETF or other index is run as a declared application of the industrials leg with the same transport series.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Colby Dow-Theory channel breakout: INDU 9/22 and TRAN 39/166-day highs and lows, long and short", group: "Ch.5.1 · Dow Theory (Colby algorithm)", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Enter Long (Buy) when INDU rises to a new 9-trading day high and TRAN rises to a new 39-trading day high\"; \"Enter Short (Sell Short) when INDU falls to a new 22-trading day low and TRAN falls to a new 166-trading day low\" (pdf p.100)",
            "X|\"Close Long (Sell) when INDU falls to a new 22-trading day low and TRAN falls to a new 166-trading day low\"; \"Close Short (Cover) when INDU rises to a new 36-trading day high and TRAN rises to a new 32-trading day high\" (pdf p.100)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dowch_colby", "Colby Dow-Theory channel breakout", "INDU and TRAN channel breakouts")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("li", "Long entry: INDU high days (printed 9)", 9., 2., 100., 1.), p("lt", "Long entry: TRAN high days (printed 39)", 39., 2., 300., 1.),
        p("si", "Short entry and long exit: INDU low days (printed 22)", 22., 2., 100., 1.), p("st", "Short entry and long exit: TRAN low days (printed 166)", 166., 2., 400., 1.),
        p("ci", "Cover: INDU high days (printed 36)", 36., 2., 100., 1.), p("ct", "Cover: TRAN high days (printed 32)", 32., 2., 300., 1.)])
}

/// A close above (hi) or below (!hi) every one of the previous n closes.
fn brk(c: &[f64], i: usize, n: usize, hi: bool) -> bool {
    i >= n && c[i].is_finite() && c[i - n..i].iter().all(|v| v.is_finite() && if hi { c[i] > *v } else { c[i] < *v })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(2.) as usize;
    let (li, lt, si, st, ci, ct) = (g("li", 9.), g("lt", 39.), g("si", 22.), g("st", 166.), g("ci", 36.), g("ct", 32.));
    let Some(tr) = x.series("DJ_TRANSPORT") else { return Some(vec![]) };
    if tr.len() != x.c.len() { return Some(vec![]); }
    let (mut pos, mut tgt) = (0i8, vec![0i8; x.c.len()]);
    for i in 0..x.c.len() {
        let long = brk(&x.c, i, li, true) && brk(tr, i, lt, true);
        let down = brk(&x.c, i, si, false) && brk(tr, i, st, false);
        let cover = brk(&x.c, i, ci, true) && brk(tr, i, ct, true);
        if pos == 1 && down { pos = -1; } else if pos == -1 && cover { pos = 0; }
        if pos == 0 { if down { pos = -1; } else if long { pos = 1; } }
        tgt[i] = pos;
    }
    Some(target_trades(x, &tgt, from, to, true, "Colby exit"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_joint_new_high_goes_long_and_a_joint_new_low_reverses() {
        let n = 400;
        let path: Vec<f64> = (0..n).map(|i| if i < 200 { 100. + i as f64 } else { 300. - (i - 200) as f64 * 1.5 }).collect();
        let r: Vec<Row> = (0..n).map(|i| Row { ticker: "DJI".into(), date: format!("{}-{:02}-{:02}", 1990 + i / 300, 1 + (i % 300) / 25, 1 + i % 25), open: path[i], high: path[i], low: path[i], close: path[i], volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("DJ_TRANSPORT".into(), path.clone());
        let t = run(ID, &x, 0, n - 1, &Params::new()).unwrap();
        assert!(t.iter().any(|t| t.dir == 1.0) && t.iter().any(|t| t.dir == -1.0), "{t:?}");
    }
}
