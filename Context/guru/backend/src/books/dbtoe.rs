//! Guido J. Deboeck (ed.), "Trading on the Edge: Neural, Genetic, and Fuzzy Systems for Chaotic Financial Markets" (Wiley 1994; catalogue row D056795). Book id `dbtoe`. Introduction (pdf p.13, printed p.xxvii), Rule 1 "Single Moving Trend": "IF MOV (t...t - n) >= MOV(t...t-m) THEN GO LONG ELSE GO SHORT where MOV is a moving average and n < m (e.g., n = 10 and m = 40)." Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "dbtoe";
const ID: &str = "dbtoe_single_trend";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (Introduction, pdf p.13, Rule 1 Single Moving Trend): go long when the n-day moving average is at or above the m-day moving average, otherwise go short, with n = 10 and m = 40 as the example. Chosen: (1) the moving average is the simple average (the rule says only 'a moving average'); (2) the price is the close; (3) the state is read at each close and the position changes at the next open, always in the market (the first position is taken at the first open of the run); (4) any daily series: run on index and ETF daily bars (the book's examples are daily; declared application, R4 #340). The book's other introduction rules (composite moving trend, channel breakout with unstated length, RSI, stochastic, volatility) and its neural, genetic and fuzzy systems are not coded: their weights, membership functions and extracted rules are not printed. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Single Moving Trend: long when the 10-day average is at or above the 40-day average, otherwise short, always in", group: "Introduction rules", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Rule 1: Single Moving Trend. IF MOV(t...t-n) >= MOV(t...t-m) THEN GO LONG ELSE GO SHORT where MOV is a moving average and n < m (e.g., n = 10 and m = 40)\" (pdf p.13)",
            "E|Long when the 10-day average is at or above the 40-day average (pdf p.13)",
            "X|Otherwise go short: the opposite state reverses the position (pdf p.13)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dbtoe", "Deboeck introduction rules", "single moving trend, always in")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Short average, days (book example 10)", 10., 3., 50., 1.), p("m", "Long average, days (book example 40)", 40., 10., 200., 5.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (a, b) = (p.get("n").copied().unwrap_or(10.).round() as usize, p.get("m").copied().unwrap_or(40.).round() as usize);
    if a >= b { return None; }
    let n = to + 1;
    let sma = |k: usize| { let mut o = vec![f64::NAN; n]; let mut s = 0.; for i in 0..n { s += x.c[i]; if i >= k { s -= x.c[i - k]; } if i + 1 >= k { o[i] = s / k as f64; } } o };
    let (f, s) = (sma(a), sma(b));
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None;
    for t in from.max(b)..to {
        let dir = if f[t] >= s[t] { 1. } else { -1. };
        let e = t + 1;
        match pos { None => pos = Some((dir, e, x.o[e])), Some((d, ei, ep)) if d != dir => { out.push(day_trade(d, ei, ep, e, x.o[e], "opposite state", "open", false)); pos = Some((dir, e, x.o[e])); } _ => {} }
    }
    if let Some((d, ei, ep)) = pos { out.push(day_trade(d, ei, ep, to, x.c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dbtoe_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
