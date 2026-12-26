//! Bill Kraft, 'Trade Your Way to Wealth: Earn Big Profits with No-Risk, Low-Risk, and Measured-Risk Strategies' (Wiley, 2008), Chapter 8 'Getting an Edge with
//! Exchange-Traded Funds', printed p.114 and Figure 8.1: the QQQQ 15-day / 30-day exponential moving average crossover, long and short. Book id `tywew`.
//! Lane K2 (catalogue 14 Dec 2026, D058172). Independent reference authors/catalog-1214/K2/tywew_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tywew";
const ID: &str = "tywew_ema15_30";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] The book prints (p.114): 'One relatively simple strategy I have employed with QQQQ is to enter the ETF when the 15-day exponential moving average crosses above the 30-day exponential moving average. I remain in the position as long as the 15-day average stays above the 30. When the 15 crosses below the 30, I sell the stock I own and can then short the stock. If I am short the stock, I wait until the 15-day moving average crosses back above the 30-day, and then I buy to cover my short position'; 'You do not need to confine yourself to the 15- and 30-day averages' (not applied: the author's own number is used). Not applied: the author's advice to 'simply abandon the play' when the ETF stops trending (no rule). Choices: (1) the order is filled at the close of the bar that completes the cross; (2) the exponential averages are seeded at the first close with the standard 2/(n+1) smoothing and a cross is a strict change of sign of the 15-day minus the 30-day average (a tie is no cross, and the first state after the seeding is not one either: the first trade is the first real change of side); (3) the short side is taken (the book says the trader 'can then short'), so the position is always in the market and every cross closes one trade and opens the other. Instrument: the actual QQQ ETF (the book's QQQQ) as the declared ETF application. UNVERIFIED: the book prints a chart (Figure 8.1), no result table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "QQQQ 15-day / 30-day exponential average crossover, stop and reverse", group: "Kraft · Trade Your Way to Wealth", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"enter the ETF when the 15-day exponential moving average crosses above the 30-day exponential moving average\"; \"When the 15 crosses below the 30, I sell the stock I own and can then short the stock\" (p.114)",
            "X|\"If I am short the stock, I wait until the 15-day moving average crosses back above the 30-day, and then I buy to cover my short position\" (p.114)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("tywew_ema15_30", "EMA 15/30 crossover", "moving average crossover")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast exponential average (printed 15)", 15., 2., 100., 1.), p("slow", "Slow exponential average (printed 30)", 30., 3., 300., 1.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for i in 0..v.len() { o.push(if i == 0 { v[0] } else { a * v[i] + (1. - a) * o[i - 1] }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (f, s) = (g("fast", 15.).round().max(1.) as usize, g("slow", 30.).round().max(2.) as usize);
    if f >= s { return Some(Vec::new()); }
    let c = &x.c;
    let (ef, es) = (ema(c, f), ema(c, s));
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    // R4 #951 (2), #930: the first state of the two averages (both seeded with the first close) is not a cross.
    let first = (0..=to).find(|&i| ef[i] != es[i]).unwrap_or(to);
    for t in from.max(first + 1)..=to {
        let (a, b) = (ef[t] - es[t], ef[t - 1] - es[t - 1]);
        let dir = if a > 0. && b <= 0. { 1. } else if a < 0. && b >= 0. { -1. } else { continue };
        if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "EMA cross".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((dir, t, c[t]));
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ema_constant_series() { assert!((ema(&[2., 2., 2.], 5)[2] - 2.).abs() < 1e-12); }
    #[test]
    fn first_state_is_no_cross() {
        let mut r = super::super::sctraub::tests::bars(600);
        for (i, b) in r.iter_mut().enumerate() { b.close = 100. + i as f64; }
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn tywew_alternates() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
