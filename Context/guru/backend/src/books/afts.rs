//! Robert Carver, "Advanced Futures Trading Strategies" (Harriman House 2023; book id `afts`; catalogue row D041291; research share copy, text layer). Strategy five "Slow trend following,
//! long only" (printed p.125-127): hold the instrument while its 64-day moving average is above its 256-day (12-month) moving average, otherwise hold nothing; strategy six (p.137): the same
//! filter, short while the fast average is below the slow one. The book scales positions for a variable risk estimate (strategies two to four); that sizing and the portfolio are not coded.
//! Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/afts_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "afts";
const L: &str = "afts_mac_long";
const LS: &str = "afts_mac_ls";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book runs the filter on back-adjusted futures prices with positions scaled to a variable risk estimate across 100+ instruments (strategies two to five, Sharpe 0.49 for strategy five on the printed S&P 500 micro future); here one instrument is traded at a fixed unit on the daily index close (SPX, NIFTY 50, NIFTYBANK price indices), so the printed S&P 500 and portfolio statistics are not reproduced (R4 #368). (1) The two averages are simple moving averages of the daily close over 64 and 256 days (the book says 'moving average ... over the last 12 months, approximately 256 business days' and a shorter one a quarter of that length, footnote 94; exponential averages are used only from strategy eight); the ratio 4 is the book's. (2) The position is taken at the close of the day the filter is on (fast above slow) and changed at the close of the day it flips; equal averages change nothing. (3) The first position is taken on the first day of the run on which the filter is on (the book is always in the state of the filter); a position held at the last bar is marked at that close. (4) No sizing: one unit, no costs (the book charges risk-adjusted costs).";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id: &'static str, name: &'static str, dir: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Carver · Advanced Futures Trading Strategies", dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, rules, notes: NOTE, claim: None };
    vec![
        mk(L, "Carver strategy five: long while the 64-day average is above the 256-day average", "Long", &[
            "F|\"we take a moving average of the back-adjusted futures price over the last 12 months, which is approximately 256 business days ... If the current price is higher than the moving average, then we are in an uptrend\"; a second, shorter average and \"a moving average crossover\" make it smoother (p.125-126)",
            "E|Hold the long position when the fast average is above the slow average (strategy five trading plan, p.127; fast length one quarter of the slow, footnote 94: 64 and 256)",
            "X|Close the position when the fast average moves below the slow average (p.126-127: \"the light grey faster moving average moves below the slower dark grey line, so we'd close our position\")",
        ]),
        mk(LS, "Carver strategy six: long above, short below the 64/256-day average crossover", "Long/Short", &[
            "F|\"Let's adapt the trend filter from strategy five to allow for the possibility of going short when the market has been trending downward for some time\" (p.137)",
            "E|Long while the fast (64-day) average is above the slow (256-day) average, short while it is below (strategy six, p.137)",
            "X|Reverse at the close on which the averages cross (p.137)",
        ]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == L || id == LS).then_some(("afts", "Carver slow trend following", "64/256-day moving average filter")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != L && id != LS { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast average days (a quarter of the slow, 64)", 64., 8., 128., 8.), p("slow", "Slow average days (12 months, 256)", 256., 32., 512., 16.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != L && id != LS) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (f, s) = (g("fast", 64.).max(2.) as usize, g("slow", 256.).max(3.) as usize);
    if s <= f { return Some(vec![]); }
    let c = &x.c;
    let sma = |t: usize, n: usize| c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    let close_out = |out: &mut Vec<Trade>, e: usize, d: f64, t: usize, why: &str, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: if open { e } else { t }, open, exits: vec![] });
    for t in from.max(s - 1)..=to {
        let (a, b) = (sma(t, f), sma(t, s));
        let want = if a > b { 1. } else if a < b { if id == LS { -1. } else { 0. } } else { match pos { Some((_, d)) => d, None => 0. } };
        match pos {
            Some((e, d)) if d != want => { close_out(&mut out, e, d, t, "fast average crossed the slow average", false); pos = if want != 0. { Some((t, want)) } else { None }; }
            None if want != 0. => pos = Some((t, want)),
            _ => {}
        }
    }
    if let Some((e, d)) = pos { close_out(&mut out, e, d, to, "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn afts_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for id in [L, LS] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
        }
    }
}
