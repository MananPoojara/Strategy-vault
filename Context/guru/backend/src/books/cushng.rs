//! Neall Concord-Cushing, "Secrets of Trading and Making Money" (Wave59 Technologies; book id `cushng`, catalogue row D042439), Chapter 12 (printed p.123-129 of the OCR copy) and Addendum A: the
//! two-bar (and three-bar) trend-pattern system the author works through bar by bar on monthly, daily and intraday charts: after two bars of higher highs and higher lows enter long at the next
//! open with a stop at the previous bar's low, trail the stop with each bar, re-enter on the next pattern. Lane K6 (17 Dec 2026). Reference authors/conv-1214/K6/cushng_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cushng";
const ID: &str = "cushng_trend_bars";

const NOTE: &str = "[Stated worked example, 4 counted unstated choices (R4 #339/#400); the author calls it an example to explore, not a plan, and prints no result figure, so no book number is compared (#368)] Printed: 'we will enter at the opening of the bar in the direction of trend determined by the preceding two bars (trend will be a lower low and a lower hi / higher hi and higher low). If it is not a trend, we will wait until it is. Our stop will be the previous bars high or low ... We will take profit by moving a trailing stop to just above or below the previous candles high or low'; Addendum A repeats it with three bars. Counted: (1) 'just under the low' = exactly the previous bar's low or high, no space (the author says the room left changes the result); (2) a trend bar needs both a higher high and a higher low (lower both for a down trend), strictly; (3) the trailing stop moves to each completed bar's low (high) and only ever tightens; (4) a stop is filled at its level, at the open when the bar gaps through it, and a stop can fill on the entry bar itself (the author's chart shows 'stopped out in the same bar for a loss'); an entry whose open is already beyond the stop level is skipped. Labelled, not counted: three bars = two successive higher-high / higher-low comparisons (Addendum A); signals are read at the close of the bar, including the bar that stopped the last trade; a trade is never reversed by an opposite pattern, only stopped; one unit, no costs. Run on daily bars of indices, ETFs and futures (the author's charts are monthly, daily and intraday).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Two-bar trend pattern: next open entry, previous-bar stop trailed bar by bar", group: "Concord-Cushing · Secrets of Trading and Making Money", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|\"we will enter at the opening of the bar in the direction of trend determined by the preceding two bars (trend will be a lower low and a lower hi / higher hi and higher low). If it is not a trend, we will wait until it is.\" (Ch.12, printed p.123); Addendum A: three bars of higher highs / higher lows.",
            "X|\"Our stop will be the previous bars high or low ... We will take profit by moving a trailing stop to just above or below the previous candles high or low.\" (Ch.12, p.123); the example is stopped out on the entry bar when the bar reverses.",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("cushng", "Concord-Cushing trend pattern", "two-bar pattern, trailed bar stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "bars", label: "Bars in the trend pattern (printed 2; Addendum A 3)", def: 2., min: 2., max: 5., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let nb = p.get("bars").copied().unwrap_or(2.).round().max(2.) as usize;
    let mut out = Vec::new();
    let mut i = from.max(nb);
    while i < to {
        let up = (i + 1 - nb + 1..=i).all(|k| x.h[k] > x.h[k - 1] && x.l[k] > x.l[k - 1]);
        let dn = (i + 1 - nb + 1..=i).all(|k| x.h[k] < x.h[k - 1] && x.l[k] < x.l[k - 1]);
        if !(up || dn) { i += 1; continue; }
        let d: f64 = if up { 1. } else { -1. };
        let j = i + 1;
        let mut stop = if up { x.l[i] } else { x.h[i] };
        if (up && x.o[j] <= stop) || (!up && x.o[j] >= stop) { i += 1; continue; } // opens beyond the stop level: no entry
        let mut exit: Option<(usize, f64)> = None;
        for k in j..=to {
            let hit = if up { x.l[k] <= stop } else { x.h[k] >= stop };
            if hit {
                let gap = k > j && ((up && x.o[k] < stop) || (!up && x.o[k] > stop));
                exit = Some((k, if gap { x.o[k] } else { stop }));
                break;
            }
            stop = if up { stop.max(x.l[k]) } else { stop.min(x.h[k]) };
        }
        let (xi, xp, why, open) = match exit { Some((k, q)) => (k, q, "stop", false), None => (to, x.c[to], "open", true) };
        out.push(Trade { dir: d, legs: vec![Leg { i: j, px: x.o[j], w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: i, open, exits: vec![] });
        i = xi; // a pattern is read again at the close of the bar that stopped the trade
    }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "Concord-Cushing's two-bar trend pattern (Secrets of Trading and Making Money, Ch.12 and Addendum A) is shown on monthly, daily and intraday charts of futures and stocks; it runs on daily index, ETF and stock bars as a declared application",
    basis: "Concord-Cushing, Secrets of Trading and Making Money, Ch.12 and Addendum A; UNVERIFIED (the examples print no result figure)",
};
