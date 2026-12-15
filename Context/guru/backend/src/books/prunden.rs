//! Hank Pruden, "The Three Skills of Top Trading" (Wiley 2007; book id `prunden`, catalogue row D056726), Chapter 1 Appendix A "A Primary Trend Projector" (PDF p.42, "A Mechanical
//! Trading System", Figure 1.6): "a bull market is in force when at least two of the three Dow averages (industrials, transportation, utilities) are above their rising 200-day moving
//! average lines, and vice versa for bear markets. Anything in between is a trading range signal." and "trade in sympathy with the primary trend of the market". Lane K6 (15 Dec 2026).
//! Reference authors/conv-1214/K6/prunden_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "prunden";
const ID: &str = "prunden_ptp";
pub const SERIES: &[&str] = &["DJ_TRANSPORT", "DJ_UTILITY"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] The book prints the classification rule in words and no result, so nothing is compared (R4 #368). The card runs on the Dow Jones Industrial Average with the Norgate $DJT and $DJU series. (1) 'Rising' 200-day average = today's 200-day simple average of closes above its value 20 sessions earlier ('falling' the mirror); an average is 'above/below its line' when its close is above/below the 200-day average. (2) Bull = at least two of the three averages above a rising line, bear = at least two below a falling line, both tests failing = trading range; an average that is above a falling line (or below a rising one) counts for neither side. (3) 'Trade in sympathy with the primary trend' = long the Dow in a bull market, short in a bear market, flat in a trading range (the book's long/short at the turning points of a range, the intermediate-low timing and the Dow-Theory zigzag confirmation of p.42-43 are chart judgement and not coded). (4) The state is read at the close and the position changes at the next open; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Primary Trend Projector: long when two of three Dow averages are above a rising 200-day line, short when two are below a falling one, else flat", group: "Three Skills of Top Trading · Appendix A", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|\"a bull market is in force when at least two of the three Dow averages (industrials, transportation, utilities) are above their rising 200-day moving average lines, and vice versa for bear markets\" (PDF p.42)",
            "F|\"Anything in between is a trading range signal\" (PDF p.42)",
            "E|\"trade in sympathy with the primary trend of the market\": long in a bull market, short in a bear market (PDF p.43)",
            "X|the position is closed when the state leaves bull (or bear): a trading-range signal means flat",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("prunden_ptp", "Primary Trend Projector", "two of three Dow averages vs the rising 200-day")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("ma", "Moving average days (printed 200)", 200., 20., 400., 5.), p("slope", "Rising/falling look-back, sessions (unstated, 20)", 20., 1., 60., 1.)])
}

/// +1 above a rising line, -1 below a falling line, 0 otherwise or while any close in the windows is missing (NaN: the Norgate files end on 2020-09-04).
fn side(c: &[f64], ma: usize, slope: usize) -> Vec<i8> {
    let mut m = vec![f64::NAN; c.len()];
    for i in ma - 1..c.len() { m[i] = c[i + 1 - ma..=i].iter().sum::<f64>() / ma as f64; }
    (0..c.len()).map(|i| if i < ma - 1 + slope || !(c[i].is_finite() && m[i].is_finite() && m[i - slope].is_finite()) { 0 } else if c[i] > m[i] && m[i] > m[i - slope] { 1 } else if c[i] < m[i] && m[i] < m[i - slope] { -1 } else { 0 }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (ma, sl) = (g("ma", 200.).round().max(2.) as usize, g("slope", 20.).round().max(1.) as usize);
    let (Some(tr), Some(ut)) = (x.series("DJ_TRANSPORT"), x.series("DJ_UTILITY")) else { return Some(vec![]) };
    if tr.len() != x.c.len() || ut.len() != x.c.len() { return Some(vec![]); }
    let (a, b, c) = (side(&x.c, ma, sl), side(tr, ma, sl), side(ut, ma, sl));
    let tgt: Vec<i8> = (0..x.c.len()).map(|i| { let up = [a[i], b[i], c[i]].iter().filter(|&&v| v == 1).count(); let dn = [a[i], b[i], c[i]].iter().filter(|&&v| v == -1).count(); if up >= 2 { 1 } else if dn >= 2 { -1 } else { 0 } }).collect();
    Some(target_trades(x, &tgt, from, to, true, "primary trend changed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn two_of_three_rising_goes_long_then_flat() {
        let n = 400;
        let r: Vec<Row> = (0..n).map(|i| Row { ticker: "DJI".into(), date: format!("{}-{:02}-{:02}", 2000 + i / 300, 1 + (i % 300) / 25, 1 + i % 25), open: 100., high: 100., low: 100., close: 100., volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let up: Vec<f64> = (0..n).map(|i| 100. + i as f64).collect();
        x.o = up.clone(); x.c = up.clone(); x.h = up.clone(); x.l = up.clone();
        x.extra.insert("DJ_TRANSPORT".into(), up.clone());
        x.extra.insert("DJ_UTILITY".into(), (0..n).map(|i| 100. - 0.1 * i as f64).collect());
        let t = run(ID, &x, 0, n - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].dir, 1.0);
        assert_eq!(t[0].legs[0].i, 220); // first bar with a 200-day line and a 20-bar slope is 219; filled at the next open
    }
}
