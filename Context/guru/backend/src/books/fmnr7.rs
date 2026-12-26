//! Alan S. Farley, "The Master Swing Trader" (McGraw-Hill 2001; catalogue row D001545). Book id `fmnr7`. The Coiled Spring tactic as the bilateral NR7 breakout (pdf pp.238, 240, 241): "trades NR7s off the 60-minute chart or longer" (p.240), a buy stop above the NR7 high and a sell-short stop below its low, the stop at the opposite extreme,
//! "a trailing stop to lock in profit" (p.241) or a quick exit on the first expansion bar (p.240); the book calls the bilateral version "the most effective strategy" (p.238). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "fmnr7";
const ID: &str = "fmnr7_coil";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (pdf pp.238-241): an NR7 bar (the narrowest range of the last 7 bars); the next bar a buy stop just above its high and a sell-short stop just below its low, the first one filled sets the direction and the other is cancelled; the stop is just beyond the opposite extreme; the exit is a trailing stop that locks in profit or a quick exit on the first expansion bar; the book reports 6 profitable signals out of 7 on AMCC. Chosen: (1) the trailing stop follows the previous bar's low (long) or high (short) once the trade has been held a bar, and it only moves toward the price; the other printed exit, the first expansion bar, is not used; (2) the bracket is live on the next bar only (the book mentions up to 3 bars); (3) when both orders can trade on the entry bar, a gap through a level takes that side, otherwise the level nearer the open is taken first, and the opposite extreme then stops the trade the same bar; (4) 'just beyond' is one tick of 0.01 (option `tk`), with the stop at the cancelled order's price. Declared application to daily bars of an index, ETF or stock (the book trades 60-minute and longer charts of liquid US stocks, R4 #340); one position at a time; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Coiled Spring (bilateral NR7): stop orders beyond the NR7 high and low, stop at the opposite extreme, trailing stop", group: "NR7 breakouts", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|NR7: the bar's range is the smallest of the last 7 bars; \"trades NR7s off the 60-minute chart or longer\" (pdf p.240)",
            "E|A buy stop just above the NR7 high and a sell-short stop just below its low; the first one filled sets the direction and the other is cancelled (pdf pp.238, 240)",
            "X|The stop is just beyond the opposite extreme; a trailing stop to lock in profit (pdf p.241)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fmnr7", "Farley Coiled Spring", "bilateral NR7 breakout with trailing stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "tk", label: "Entry and stop offset beyond the NR7 extremes, price units (one tick, 0.01)", def: 0.01, min: 0., max: 0.1, step: 0.01 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let tk = p.get("tk").copied().unwrap_or(0.01);
    let rg = |i: usize| x.h[i] - x.l[i];
    let mut out = Vec::new();
    let mut t = from.max(7);
    while t < to {
        // NR7 bar t: strictly the narrowest of the last 7 bars
        if !(1..7).all(|k| rg(t) < rg(t - k)) { t += 1; continue; }
        let (hi, lo) = (x.h[t] + tk, x.l[t] - tk);
        let e = t + 1;
        let (lg, sh) = (x.h[e] >= hi, x.l[e] <= lo);
        let side = if lg && sh { if x.o[e] >= hi { 1. } else if x.o[e] <= lo { -1. } else if crate::intraday_ep6::ts_high_first(x.o[e], hi, lo) { 1. } else { -1. } } else if lg { 1. } else if sh { -1. } else { t += 1; continue };
        let ep = if side > 0. { x.o[e].max(hi) } else { x.o[e].min(lo) };
        let mut stop = if side > 0. { lo } else { hi };
        let mut done: Option<(usize, f64)> = None;
        let mut j = e;
        while j <= to {
            if j > e { if side > 0. { stop = stop.max(x.l[j - 1]); } else { stop = stop.min(x.h[j - 1]); } }
            let hit = if side > 0. { x.l[j] <= stop } else { x.h[j] >= stop };
            if hit { let px = if j == e { stop } else if side > 0. { x.o[j].min(stop) } else { x.o[j].max(stop) }; done = Some((j, px)); break; }
            j += 1;
        }
        match done {
            Some((jj, px)) => { out.push(day_trade(side, e, ep, jj, px, "stop", "stop", false)); t = jj + 1; }
            None => { out.push(day_trade(side, e, ep, to, x.c[to], "open", "stop", true)); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// R4 #974 (invented prices): 32.65 is midway between the two orders 32.82 and 32.48, but float says nearer the lower.
    #[test]
    fn an_open_midway_takes_the_long_side_despite_rounding() {
        let mut b = [vec![(32.6, 33.2, 32.2, 32.6); 7], vec![(32.73, 32.81, 32.49, 32.63), (32.65, 32.84, 32.41, 32.82)]].concat();
        let rows: Vec<crate::Row> = b.drain(..).enumerate().map(|(i, (o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        assert_eq!(run("fmnr7_coil", &x, 0, 8, &Params::new()).unwrap()[0].dir, 1.);
    }
    #[test]
    fn fmnr7_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
