//! Stuart Evens, "Bollinger Bands" (Stocks & Commodities V17:3, Mar 1999), as the TechniFilter Plus strategy 'BBandRSI' printed in the issue's Traders' Tips (pp.146-148; research share
//! Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V17/C03/024TIPS.pdf). Book id `evbb`.
//! Always invested: the low at or under the lower Bollinger band (20, 2) with RSI(20) under 30 reverses to long at the next open; the high at or over the upper band with RSI above 70 reverses to
//! short at the next open. Lane K1 (3 Dec 2026, Q554 tier A, row A2493). Independent reference authors/conv-1123/K1/q554/evbb_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "evbb";
const ID: &str = "evbb_rsi";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The Traders' Tips page (V17:3) prints the TechniFilter Plus strategy 'BBandRSI' for Stuart Evens' Bollinger Bands article: [2] RSI(20); [3] TopBand(20, 2) = average of the close plus 2 x the close's standard deviation over 20 bars; [4] BotBand(20, 2) = average minus 2 x standard deviation; r1 'reverse short to long 1 on Next Open at signal ([Low] <= [BotBand]) and (RSI < 30)'; r2 'reverse long to short 1 on Next Open at signal ([High] >= [TopBand]) and (RSI > 70)'; position limit 1; 'the strategy is always invested'. Choices: (1) the standard deviation is the population one (divisor 20; the page does not name the TechniFilter operator's divisor); (2) RSI is Wilder's, seeded with the plain average of the first 20 changes; (3) a reverse signal while flat (before the first signal) opens a position in that direction, and a signal on the last bar is not traded. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Evens Bollinger Bands with RSI confirmation: low under the lower band and RSI(20) under 30 = long, high over the upper band and RSI over 70 = short, next open", group: "Evens · Bollinger Bands (S&C V17:3)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|TopBand = Average(C, 20) + 2 x StdDev(C, 20); BotBand = Average(C, 20) - 2 x StdDev(C, 20); RSI(20)",
            "E|\"r1: reverse short to long 1 on Next Open at signal ([Low] <= [BotBand]) & (RSI < 30); r2: reverse long to short 1 on Next Open at signal ([High] >= [TopBand]) & (RSI > 70)\"",
            "X|No separate exit: the opposite signal reverses the position (always invested)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("evbb_rsi", "Evens Bollinger band with RSI confirmation", "band touch and RSI extreme")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("len", "Bollinger length (printed 20)", 20., 5., 60., 1.), p("k", "Band width in standard deviations (printed 2)", 2., 1., 4., 0.1), p("rlen", "RSI length (printed 20)", 20., 2., 50., 1.), p("lo", "RSI under (printed 30)", 30., 10., 50., 1.), p("hi", "RSI over (printed 70)", 70., 50., 90., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, k, rl, lo, hi) = (g("len", 20.).round() as usize, g("k", 2.), g("rlen", 20.).round() as usize, g("lo", 30.), g("hi", 70.));
    let m = x.c.len();
    let r = super::sarsi::rsi(&x.c, rl);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for t in from.max(n - 1).max(rl)..to {
        let w = &x.c[t + 1 - n..=t];
        let mean = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n as f64).sqrt();
        let (top, bot) = (mean + k * sd, mean - k * sd);
        let d = if x.l[t] <= bot && r[t] < lo { 1.0 } else if x.h[t] >= top && r[t] > hi { -1.0 } else { continue };
        let f = t + 1;
        if let Some((cd, e)) = cur { if cd == d { continue; } out.push(Trade { dir: cd, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: f, exit_px: x.o[f], reason: "Reversal".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((d, f));
    }
    let _ = m;
    if let Some((d, e)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evbb_alternates() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
