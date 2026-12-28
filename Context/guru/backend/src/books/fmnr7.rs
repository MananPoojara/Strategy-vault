//! Alan S. Farley, "The Master Swing Trader" (McGraw-Hill 2001; catalogue row D001545). Book id `fmnr7`. The Coiled Spring tactic as the bilateral NR7 breakout (pdf pp.238, 240, 241): "trades NR7s off the 60-minute chart or longer" (p.240), a buy stop above the NR7 high and a sell-short stop below its low, the stop at the opposite extreme,
//! "a trailing stop to lock in profit" (p.241) or a quick exit on the first expansion bar (p.240); the book calls the bilateral version "the most effective strategy" (p.238). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "fmnr7";
const ID: &str = "fmnr7_coil";
pub const TWO_B: &str = "fmnr7_2b";
pub const NR72: &str = "fmnr7_nr72";

const NOTE_NR72: &str = "[3 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf p.242): after a second NR7 in a row, buy as price rises above the 5-day congestion range, with the stop below the first NR7 bar. Choices: (1) the short side mirrors the long one; (2) the orders are live on the next bar only; (3) the exit is the trailing stop of the Coiled Spring card (the previous bar's low or high once held a bar). 'Just beyond' is one tick of 0.01 (option `tk`). The triangle around the printed example and its profit targets are not coded. Daily bars of an index, ETF or stock; one position at a time; no costs. No result is compared.";

const NOTE_2B: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pdf pp.111, 212): price breaks a prior high or low and comes back; enter against the break and ride the pullback to the first natural swing level; fade the first test only; the second test should take more bars than the decline before it. Mirror for bottoms. Choices: (1) a prior high is a bar with a higher high than the N bars on each side (N = 5, parameter), and \"reverses immediately\" means within N bars of the break; (2) entry at the close of the first bar that closes back inside; (3) stop just past the extreme of the break; (4) the first natural swing level is the lowest low (highest high) between the prior extreme and the break. Both a stop and a target inside one bar count as the stop. Options from the book: the oscillator filter (p.212-213: RSI 14 reached 70, or 30 for a bottom, within the last N bars and has turned back) and the 2B finger (pp.257-261: the break bar itself reaches through the 20-bar, 2 standard deviation Bollinger band and its open and close stay inside the old level). Not coded: the trend of the larger frame, volume, candle names, and the first-leg bar count of p.212, which has no stated start. No result is compared.";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (pdf pp.238-241): an NR7 bar (the narrowest range of the last 7 bars); the next bar a buy stop just above its high and a sell-short stop just below its low, the first one filled sets the direction and the other is cancelled; the stop is just beyond the opposite extreme; the exit is a trailing stop that locks in profit or a quick exit on the first expansion bar; the book reports 6 profitable signals out of 7 on AMCC. Chosen: (1) the trailing stop follows the previous bar's low (long) or high (short) once the trade has been held a bar, and it only moves toward the price; the other printed exit, the first expansion bar, is not used; (2) the bracket is live on the next bar only (the book mentions up to 3 bars); (3) when both orders can trade on the entry bar, a gap through a level takes that side, otherwise the level nearer the open is taken first, and the opposite extreme then stops the trade the same bar; (4) 'just beyond' is one tick of 0.01 (option `tk`), with the stop at the cancelled order's price. Declared application to daily bars of an index, ETF or stock (the book trades 60-minute and longer charts of liquid US stocks, R4 #340); one position at a time; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Coiled Spring (bilateral NR7): stop orders beyond the NR7 high and low, stop at the opposite extreme, trailing stop", group: "NR7 breakouts", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|NR7: the bar's range is the smallest of the last 7 bars; \"trades NR7s off the 60-minute chart or longer\" (pdf p.240)",
            "E|A buy stop just above the NR7 high and a sell-short stop just below its low; the first one filled sets the direction and the other is cancelled (pdf pp.238, 240)",
            "X|The stop is just beyond the opposite extreme; a trailing stop to lock in profit (pdf p.241)",
        ],
        notes: NOTE, claim: None },
    StrategyDef { id: TWO_B, name: "2B reversal: fade a broken swing high or low once price closes back inside, out at the first swing level", group: "2B reversals", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Let the price action break through key levels but don't execute in the opposite direction until it pops back across support or resistance\" (pdf p.111)",
            "F|\"fade the first test after a significant pullback but trade in the direction of the extreme on subsequent tests\" (p.111): only the first break of a level counts",
            "X|\"Ride the subsequent pullback to the first natural swing level and then exit\" (p.111)",
        ],
        notes: NOTE_2B, claim: None },
    StrategyDef { id: NR72, name: "NR7-2: two NR7 bars in a row, stop orders beyond the 5-bar range, stop beyond the first NR7", group: "NR7 breakouts", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|NR7-2, \"the second NR7 in a row\" (pdf pp.238, 362)",
            "E|\"Buy immediately or as soon as price rises above the 5-day congestion range\" (p.242)",
            "X|\"Place a stop loss below the first NR7 range\" (p.242); then a trailing stop (p.241)",
        ],
        notes: NOTE_NR72, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == NR72 { return Some((NR72, "Farley NR7-2", "second NR7 in a row, range breakout")); }
    if id == TWO_B { return Some((TWO_B, "Farley 2B reversal", "failed break of a swing level")); }
    (id == ID).then_some(("fmnr7", "Farley Coiled Spring", "bilateral NR7 breakout with trailing stop"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == TWO_B { return Some(vec![
        ParamDef { key: "n", label: "Bars on each side of a prior high or low, and the bars allowed for the close back inside", def: 5., min: 2., max: 20., step: 1. },
        ParamDef { key: "filter", label: "0 = none; 1 = RSI 14 rolled over from 70/30; 2 = 2B finger (shadow through the Bollinger band, body inside)", def: 0., min: 0., max: 2., step: 1. }]); }
    if id != ID && id != NR72 { return None; }
    Some(vec![ParamDef { key: "tk", label: "Entry and stop offset beyond the NR7 extremes, price units (one tick, 0.01)", def: 0.01, min: 0., max: 0.1, step: 0.01 }])
}

/// 2B tops on one price series: (stop, target) on each bar that closes back under a just-broken swing high. Bottoms are the tops of the mirrored series.
fn tops(o: &[f64], h: &[f64], l: &[f64], c: &[f64], n: usize, filter: i64) -> Vec<Option<(f64, f64)>> {
    let rsi = crate::connors::rsi(c, 14);
    let upper = |i: usize| {
        if i < 19 { return f64::INFINITY; }
        let w = &c[i - 19..=i];
        let m = w.iter().sum::<f64>() / 20.;
        m + 2. * (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt()
    };
    let mut out = vec![None; c.len()];
    let mut level: Option<(usize, f64)> = None; // the latest confirmed swing high not yet broken
    let mut broke: Option<(f64, usize, f64, f64)> = None; // level, break bar, extreme since, target
    for i in 0..c.len() {
        if let Some((p, lv)) = level.filter(|&(_, lv)| h[i] > lv) {
            let q = (p + 1..i).min_by(|&a, &b| l[a].total_cmp(&l[b]));
            // p.111: the test takes more bars than the decline before it
            if let Some(q) = q.filter(|&q| i - q > q - p) { broke = Some((lv, i, h[i], l[q])); }
            level = None;
        }
        if let Some((lv, v, ext, target)) = broke {
            let ext = ext.max(h[i]);
            if c[i] < lv {
                let ok = match filter {
                    1 => { let top = rsi[i.saturating_sub(n)..=i].iter().copied().fold(f64::NAN, f64::max); top >= 70. && rsi[i] < top }
                    2 => i == v && h[i] > upper(i) && o[i] < lv,
                    _ => true,
                };
                if ok && c[i] > target { out[i] = Some((ext, target)); }
                broke = None;
            } else {
                broke = (i - v < n).then_some((lv, v, ext, target));
            }
        }
        if i >= 2 * n {
            let p = i - n;
            if (p - n..=i).all(|k| k == p || h[k] < h[p]) { level = Some((p, h[p])); }
        }
    }
    out
}

fn two_b(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let n = p.get("n").copied().unwrap_or(5.).clamp(2., 20.) as usize;
    let filter = p.get("filter").copied().unwrap_or(0.) as i64;
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<_>>();
    let short = tops(&x.o, &x.h, &x.l, &x.c, n, filter);
    let long = tops(&neg(&x.o), &neg(&x.l), &neg(&x.h), &neg(&x.c), n, filter);
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64)> = None; // direction, entry bar, stop, target
    let trade = |dir: f64, e: usize, i: usize, px: f64, why: &str, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
    for i in from..=to {
        if let Some((d, e, stop, target)) = pos {
            // d = -1 short: the stop is above, the target below; d = 1 the reverse
            let (worst, best) = if d < 0. { (x.h[i], x.l[i]) } else { (x.l[i], x.h[i]) };
            if d * (worst - stop) < 0. { out.push(trade(d, e, i, if d * (x.o[i] - stop) < 0. { x.o[i] } else { stop }, "stop past the extreme of the break", false)); pos = None; }
            else if d * (best - target) >= 0. { out.push(trade(d, e, i, if d * (x.o[i] - target) > 0. { x.o[i] } else { target }, "first swing level", false)); pos = None; }
        }
        if pos.is_none() && i < to {
            match (short[i], long[i]) {
                (Some((stop, target)), None) => pos = Some((-1., i, stop, target)),
                (None, Some((stop, target))) => pos = Some((1., i, -stop, -target)),
                _ => {}
            }
        }
    }
    if let Some((d, e, ..)) = pos { out.push(trade(d, e, to, x.c[to], "open", true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == TWO_B { return (from < to && to < x.r.len()).then(|| two_b(x, from, to, p)); }
    if (id != ID && id != NR72) || from >= to || to >= x.r.len() { return None; }
    let tk = p.get("tk").copied().unwrap_or(0.01);
    let rg = |i: usize| x.h[i] - x.l[i];
    let mut out = Vec::new();
    let nr7 = |i: usize| (1..7).all(|k| rg(i) < rg(i - k));
    let two = id == NR72;
    let mut t = from.max(if two { 8 } else { 7 });
    while t < to {
        // NR7 bar t: strictly the narrowest of the last 7 bars
        if !nr7(t) || (two && !nr7(t - 1)) { t += 1; continue; }
        // order levels, then the protective stops (the coil's are the other order's level; NR7-2's sit beyond the first NR7 bar)
        let (hi, lo) = if two { (x.h[t - 4..=t].iter().fold(f64::MIN, |a, &b| a.max(b)) + tk, x.l[t - 4..=t].iter().fold(f64::MAX, |a, &b| a.min(b)) - tk) } else { (x.h[t] + tk, x.l[t] - tk) };
        let (long_stop, short_stop) = if two { (x.l[t - 1] - tk, x.h[t - 1] + tk) } else { (lo, hi) };
        let e = t + 1;
        let (lg, sh) = (x.h[e] >= hi, x.l[e] <= lo);
        let side = if lg && sh { if x.o[e] >= hi { 1. } else if x.o[e] <= lo { -1. } else if crate::intraday_ep6::ts_high_first(x.o[e], hi, lo) { 1. } else { -1. } } else if lg { 1. } else if sh { -1. } else { t += 1; continue };
        let ep = if side > 0. { x.o[e].max(hi) } else { x.o[e].min(lo) };
        let mut stop = if side > 0. { long_stop } else { short_stop };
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
    /// Invented prices: swing high 110 at bar 2, low 100 at bar 4, broken at bar 9, closed back at bar 10, first swing level 100 reached at bar 12.
    #[test]
    fn a_broken_high_that_fails_is_sold_and_covered_at_the_swing_low() {
        let hl = [(105., 103.), (106., 104.), (110., 107.), (107., 104.), (104., 100.), (105., 102.), (106., 103.), (107., 104.), (108., 105.), (111., 108.), (111., 107.), (108., 103.), (104., 99.)];
        let close = [104., 105., 108., 105., 101., 104., 105., 106., 107., 110.5, 108., 104., 100.];
        let rows: Vec<crate::Row> = hl.iter().zip(close).enumerate().map(|(i, (&(h, l), c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: c, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(TWO_B, &x, 0, rows.len() - 1, &Params::from([("n".to_string(), 2.)])).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, -1., 10, 12, 100.));
    }
    /// Invented bars: ranges shrink so bars 6 and 7 are both NR7; bar 8 breaks the 5-bar high 108 and holds above the first NR7 low.
    #[test]
    fn a_second_nr7_in_a_row_buys_the_five_bar_breakout() {
        let hl = [(112., 100.), (111., 101.), (110., 102.), (108., 102.), (108., 103.), (107., 103.), (106., 103.5), (105.5, 103.5), (110., 105.)];
        let rows: Vec<crate::Row> = hl.iter().enumerate().map(|(i, &(h, l))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: (h + l) / 2., high: h, low: l, close: (h + l) / 2., volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(NR72, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1, 1., 8, 108.01));
    }
    #[test]
    fn fmnr7_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
