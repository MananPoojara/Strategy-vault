//! Edwards, Magee and Bassetti, "Technical Analysis of Stock Trends" (9th ed.; book ids `dowch`, catalogue rows D012578 and D042147, same text), Ch.5.1 (pdf p.100, printed p.54):
//! Colby's Dow-Theory channel-breakout algorithm: enter long when INDU makes a new 9-day high and TRAN a new 39-day high; close long and enter short when INDU makes a new 22-day low and TRAN a
//! new 166-day low; cover when INDU makes a new 36-day high and TRAN a new 32-day high. Lane K4, 19 Dec 2026. Reference authors/catalog-1214/k4/dowch_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "dowch";
const ID: &str = "dowch_colby";
pub const SERIES: &[&str] = &["DJ_TRANSPORT"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] Printed (Ch.5.1, printed p.54, quoting Colby): 1 enter long when INDU rises to a new 9-trading day high and TRAN to a new 39-trading day high; 2 close long when INDU falls to a new 22-day low and TRAN to a new 166-day low; 3 enter short on the same 22-day and 166-day lows; 4 cover when INDU rises to a new 36-day high and TRAN to a new 32-day high. The book prints no result for it (it quotes the rules 'without further comment', pdf p.100), so nothing is compared (R4 #368). Ours: (1) the test is on closes, and a new N-day high is a close above the highest of the previous N closes (a low likewise); (2) the signal is on the close and the fill is the next open (engine convention); (3) after a cover the card is flat and takes a new entry only from the next bar's signal, never on the cover bar (the long exit and the short entry are one printed condition, so they happen together); (4) one unit, run on the Norgate Dow Jones Industrial Average with the Dow Jones Transportation Average ($DJT) as TRAN, both ending 2020-09-04, DJI only. The 150-day moving average rule of Ch.36 Fig.227 (pdf p.557, same text in D012578 and D042147) is the card mgsys_ma150 (D055460); it is not recoded here. Independent reference: authors/catalog-1214/k4/dowch_ref.py. Missing transport bars: a day on which the DJT file has no bar is NaN in the transport series and a NaN inside a window blocks that signal (the 166-day low waits until the window is clean).";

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
        if pos == 1 && down { pos = -1; } else if pos == -1 { if cover { pos = 0; } } else if pos == 0 { if down { pos = -1; } else if long { pos = 1; } }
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
    /// K4_DJI=<DJI csv> K4_DJT=<DJT csv> K4_DUMP=<out>: Norgate files, trades for authors/catalog-1214/k4/dowch_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(a), Ok(b)) = (std::env::var("K4_DUMP"), std::env::var("K4_DJI"), std::env::var("K4_DJT")) else { return };
        let rd = |f: String| -> Vec<(String, f64, f64, f64, f64)> { std::fs::read_to_string(f).unwrap().lines().skip(1).map(|l| { let c: Vec<f64> = l.split(',').skip(3).take(4).map(|v| v.trim_matches('"').parse().unwrap()).collect(); let d = l.split(',').next().unwrap().trim_matches('"'); (format!("{}-{}-{}", &d[0..4], &d[4..6], &d[6..8]), c[0], c[1], c[2], c[3]) }).collect() };
        let (ji, jt) = (rd(a), rd(b));
        let tm: std::collections::HashMap<&str, f64> = jt.iter().map(|r| (r.0.as_str(), r.4)).collect();
        let rows: Vec<Row> = ji.iter().filter(|r| tm.contains_key(r.0.as_str())).map(|r| Row { ticker: "DJI".into(), date: r.0.clone(), open: r.1, high: r.2, low: r.3, close: r.4, volume: None }).collect();
        let tr: Vec<f64> = rows.iter().map(|r| tm[r.date.as_str()]).collect();
        let mut x = Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DJ_TRANSPORT".into(), tr);
        let mut s = String::new();
        for t in run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap().into_iter().filter(|t| !t.open) { s += &format!("{}\t{}\t{}\t{:.6}\t{:.6}\n", t.dir, rows[t.legs[0].i].date, rows[t.exit_i].date, t.legs[0].px, t.exit_px); }
        std::fs::write(out, s).unwrap();
    }
}
