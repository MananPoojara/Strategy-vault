//! Robert Koppel, "The Mentally Tough Online Trader" (2000; catalogue row D054019). Book id `kpidb`. Part 3 (pdf pp.202, 213, 221 (the audit puts the printed page 25 below the pdf page; the book index lists inside days at 173 and 183-84)): "An inside day (ID) is one in which the day's range is below the high and above the low of the previous day's range ... should be traded by buying the
//! breakout above the previous day's high and selling a breakout below the previous day's low" (the high and low of the day that is the inside day "works well", with the opposite extreme as the stop: "This market should not trade below the ID low"). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "kpidb";
const ID: &str = "kpidb_inside_day";

const NOTE: &str = "[4 counted unstated choices (#339/#400), borderline: the book gives no profit exit] Printed: an inside day (high below and low above the previous day's); trade the breakout the next day, buying above the inside day's high and selling below its low; the high and low of the inside day 'work well' and a failure of the move is the opportunity to turn around; the market 'should not trade below the ID low'. Chosen: (1) the profit exit is the close of the entry day (the book presents these as day-trading set-ups and states no target); (2) the opposite extreme of the inside day is the stop and the position is not reversed (the turn-around is described as an opportunity, not a rule); (3) entries are stop orders at the exact inside-day high (long) or low (short) valid for the next day only, filled at the level or at the open when it gapped through it (option `off` adds cents beyond the level, default 0); (4) when both extremes are reached in the entry day the one nearer the open is taken first, then the other extreme is the stop (a gap through a level takes that side). Declared application of the book's stock rule to daily bars of an index, ETF or stock (R4 #340); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Inside-day breakout: buy above the inside day's high or sell below its low next day, stop at the opposite extreme, out at the close", group: "Inside days", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"An inside day (ID) is one in which the day's range is below the high and above the low of the previous day's range\" (pdf p.202)",
            "E|\"... should be traded by buying the breakout above the previous day's high and selling a breakout below the previous day's low\"; the high and low of the inside day \"works well\" (pdf pp.202, 213)",
            "X|\"This market should not trade below the ID low\" (pdf p.221): the opposite extreme is the stop; the book states no profit target",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("kpidb", "Koppel inside-day breakout", "inside-day high/low breakout, opposite extreme stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "off", label: "Entry beyond the inside-day extreme, price units (book: at the extreme)", def: 0., min: 0., max: 0.1, step: 0.01 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let off = p.get("off").copied().unwrap_or(0.);
    let mut out = Vec::new();
    for t in from.max(1)..to {
        if !(x.h[t] < x.h[t - 1] && x.l[t] > x.l[t - 1]) { continue; }
        let e = t + 1;
        let (hi, lo) = (x.h[t] + off, x.l[t] - off);
        let (lh, sh) = (x.h[e] >= hi, x.l[e] <= lo);
        let side = if lh && sh { if x.o[e] >= hi { 1. } else if x.o[e] <= lo { -1. } else if crate::intraday_ep6::ts_high_first(x.o[e], hi, lo) { 1. } else { -1. } } else if lh { 1. } else if sh { -1. } else { continue };
        let (ep, stop) = if side > 0. { (x.o[e].max(hi), x.l[t]) } else { (x.o[e].min(lo), x.h[t]) };
        let stopped = if side > 0. { x.l[e] <= stop } else { x.h[e] >= stop };
        let (xp, why) = if stopped { (stop, "stop at the opposite extreme") } else { (x.c[e], "close") };
        out.push(day_trade(side, e, ep, e, xp, why, "stop", false));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// R4 #974 (invented prices): 128.17 is midway between 128.51 and 127.83, but float says nearer the low.
    #[test]
    fn an_open_midway_takes_the_long_side_despite_rounding() {
        let mut b = vec![(128.0, 128.62, 127.77, 128.54), (127.98, 128.51, 127.83, 128.45), (128.17, 129.02, 127.64, 128.79)];
        let rows: Vec<crate::Row> = b.drain(..).enumerate().map(|(i, (o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        assert_eq!(run(ID, &x, 0, 2, &Params::new()).unwrap()[0].dir, 1.);
    }
    #[test]
    fn kpidb_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
