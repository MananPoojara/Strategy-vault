//! Jenkins, "The Geometry of Stock Market Profits" (Traders Press; catalogue row D042491), Trading Tip No.2 "Buy and sell reversal bar signals" (printed pp.123-124, audit report audit-reads/reports/D042491.md).
//! Book id `jkgmp`. Lane K2, 19 Dec 2026. Independent reference authors/conv-1123/K2/jkgmp/jkgmp_cmp.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "jkgmp";
const ID: &str = "jkgmp_reversal_bar";

const NOTE: &str = "[Declared reading, 4 counted unstated choices, listed singly (R4 #339/#400)] Printed (p.123-124): an uptrend is a series of bars each with a higher high and a higher low than the day before; the sell signal comes when \"that bar or the subsequent bar\" (the bar after the highest bar, or the one after it, no later) with no higher high and a lower low than the day before \"goes lower than the low of the highest bar recorded in the move so far\"; then sell the longs, go short and put the stop at \"the highest reading on the high bar\"; buy signals are the mirror (stop at the extreme low). Counted: (1) the minimum length of the run is 5 bars (the book's example has six and speaks of \"5, 6, 7 days in a row\"); (2) a bar that makes a higher high than the highest bar without being one more up bar (an outside or reversing bar) cancels the signal; (3) the stop is the high (low) of the highest (lowest) bar, not the book's other two stops (50% of its range, its low); (4) the position is flat after the stop until the next signal (the book only says to reverse on the opposite signal). A further signal in the direction already held is ignored: entry and stop stay (p.124 gives only the opposite signal). Engine conventions, not counted (R4 #493): the signal fills at the broken low (high), or at the open when the bar gaps through it; a stop is filled at its price or the open when gapped; a bar touching the stop on the entry bar itself stops out at once (#175 same-bar). No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Jenkins reversal bar: short on the break of the low of the highest bar of an up-run, long on the break of the high of the lowest bar of a down-run", group: "Jenkins · Geometry of Stock Market Profits (Tip 2)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"A trend, such as a uptrend, is usually defined by each of our bars where each day the high of today's bar is higher than the preceding day's high, and the low on today's bar is higher than the preceding day's low\" (p.123)",
            "E|\"The sell signal occurs when that bar or the subsequent bar goes lower than the low of the highest bar recorded in the move so far ... sell out your longs, go short the market\"; buy: \"when you go higher than the high on the lowest bar ... the buy signal is generated. This is when you go long the market\" (p.124)",
            "X|stop \"at the highest reading on the high bar\" (for a buy, \"the extreme low as your stop out point\"); the opposite signal reverses (p.124)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jkgmp", "Jenkins reversal bar", "run of higher highs and higher lows, then the break of the low of the highest bar")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "run", label: "Bars in the run before the signal counts (5)", def: 5., min: 2., max: 15., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let run = p.get("run").copied().unwrap_or(5.).round().max(2.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = vec![];
    // position: (dir, entry bar, entry px, stop, signal bar)
    let mut pos: Option<(f64, usize, f64, f64, usize)> = None;
    let (mut upn, mut dnn) = (0usize, 0usize);
    let (mut ua, mut da): (Option<usize>, Option<usize>) = (None, None); // highest bar of an up-run, lowest bar of a down-run
    for i in 1..=to {
        // 1. the stop of the position held from an earlier bar
        if let Some((d, e, ep, st, sg)) = pos {
            if i > e {
                let hit = if d < 0. { h[i] >= st } else { l[i] <= st };
                if hit {
                    let px = if d < 0. { o[i].max(st) } else { o[i].min(st) };
                    out.push(mk(d, e, ep, "limit", i, px, "stop at the extreme of the signal bar", false, sg));
                    pos = None;
                }
            }
        }
        // 2. a signal
        let mut fired = false;
        if i >= from {
            if let Some(a) = ua {
                if h[i] <= h[a] && l[i] < l[a] && l[i] < l[i - 1] && pos.map_or(false, |p| p.0 == -1.) {
                    ua = None; // #563: only the opposite signal acts on a held position (pp.123-124)
                } else if h[i] <= h[a] && l[i] < l[a] && l[i] < l[i - 1] {
                    let px = o[i].min(l[a]);
                    if let Some((d, e, ep, _, sg)) = pos.take() { out.push(mk(d, e, ep, "limit", i, px, "opposite reversal-bar signal", false, sg)); }
                    pos = Some((-1., i, px, h[a], i)); fired = true; ua = None;
                }
            }
            if !fired { if let Some(a) = da {
                if l[i] >= l[a] && h[i] > h[a] && h[i] > h[i - 1] && pos.map_or(false, |p| p.0 == 1.) {
                    da = None; // #563: only the opposite signal acts on a held position (pp.123-124)
                } else if l[i] >= l[a] && h[i] > h[a] && h[i] > h[i - 1] {
                    let px = o[i].max(h[a]);
                    if let Some((d, e, ep, _, sg)) = pos.take() { out.push(mk(d, e, ep, "limit", i, px, "opposite reversal-bar signal", false, sg)); }
                    pos = Some((1., i, px, l[a], i)); da = None; fired = true;
                }
            } }
            // the entry bar itself touching the stop (#175)
            if fired { if let Some((d, e, ep, st, sg)) = pos {
                if (d < 0. && h[i] >= st) || (d > 0. && l[i] <= st) {
                    out.push(mk(d, e, ep, "limit", i, st, "stop on the entry bar", false, sg)); pos = None;
                }
            } }
        }
        // 3. the runs
        upn = if h[i] > h[i - 1] && l[i] > l[i - 1] { upn + 1 } else { 0 };
        dnn = if h[i] < h[i - 1] && l[i] < l[i - 1] { dnn + 1 } else { 0 };
        if upn >= run { ua = Some(i); } else if let Some(a) = ua { if h[i] > h[a] || i >= a + 2 { ua = None; } } // the book's window: that bar or the subsequent bar
        if dnn >= run { da = Some(i); } else if let Some(a) = da { if l[i] < l[a] || i >= a + 2 { da = None; } }
    }
    let _ = c;
    // a position still open at `to` is marked at the last close
    if let Some((d, e, ep, _, sg)) = pos { out.push(mk(d, e, ep, "limit", to, c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    // the signal logic is checked against the independent Python reference on real index data (authors/conv-1123/K2/jkgmp)
    // hand-built run: 5 up bars (higher high and higher low), then the break on the bar after the highest bar and one a bar later
    fn ctx(b: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> { b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "SPX".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect() }
    fn sells(b: &[(f64, f64, f64, f64)]) -> Vec<super::Trade> { let r = ctx(b); let x = super::Ctx::new(&r, &r, &[]); super::run("jkgmp_reversal_bar", &x, 0, r.len() - 1, &super::Params::default()).unwrap() }
    const UP: [(f64, f64, f64, f64); 6] = [(10., 11., 9., 10.), (11., 12., 10., 11.), (12., 13., 11., 12.), (13., 14., 12., 13.), (14., 15., 13., 14.), (15., 16., 14., 15.)];
    #[test] fn break_on_the_next_bar_sells_at_the_low_of_the_highest_bar() {
        let mut b = UP.to_vec(); b.push((15., 15.5, 13.5, 14.)); b.push((14., 14.5, 13., 13.)); // bar 6 lower low than 14, no higher high: sell at 14
        let t = sells(&b); assert_eq!(t.len(), 1); assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (-1., 6, 14.));
    }
    #[test] fn break_one_bar_later_still_counts_but_two_later_does_not() {
        let mut b = UP.to_vec(); b.push((15.5, 15.9, 14.5, 15.)); b.push((15., 15.5, 13.5, 14.)); // inside bar, then the break
        assert_eq!(sells(&b).len(), 1);
        let mut c = UP.to_vec(); c.push((15.5, 15.9, 14.5, 15.)); c.push((15.2, 15.8, 14.2, 15.)); c.push((15., 15.5, 13.5, 14.)); // the break comes two bars late
        assert_eq!(sells(&c).len(), 0);
    }
    #[test] fn a_second_sell_signal_while_short_is_ignored() {
        let mut b = UP.to_vec(); b.push((15., 15.5, 13.5, 14.)); // sell at 14, stop 16
        for k in 0..5 { let k = k as f64; b.push((12.5 + k * 0.2, 13. + k * 0.2, 12. + k * 0.2, 12.5 + k * 0.2)); } // a second up-run below the stop
        b.push((13., 13.5, 12., 12.5)); // its break: another sell signal
        let t = sells(&b); assert_eq!(t.len(), 1); assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].open), (6, 14., true));
    }
    #[test] fn id_is_registered() { assert_eq!(super::catalogue()[0].id, "jkgmp_reversal_bar"); }
}
