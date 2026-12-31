//! Elder, "Come Into My Trading Room" (2002), book pp.259-260 (pdf 270-272): Trading Plan A, long side as printed, real US stocks.
//! R4 #1180 (row 2506). Lane K6. Reference: authors/conv-1123/k6-elopt/ref_plan.py.
use crate::books::elcim::{ema, safezone, weekly};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const PLAN: &str = "elcim_plan_a";

const NOTE: &str = "[3 unstated choices, UNVERIFIED: no result printed] (1) Average deviation: a downside swing is a run of completed weeks closing below the 26-week average; its depth is the furthest weekly low under the average, in percent; the swings that ended in the past four years (the plan's data window, 208 weeks) are averaged. No trade before four years of weekly bars. (2) A week is marked when it closes more than 75 % of that average below the 26-week average; the mark holds until the next weekly review. (3) Fill: the next day's open after the first uptick of the 22-day average; skipped if that open is already at the target or at the stop. Engine conventions: SafeZone (10 days, coefficient 2) is never lowered; the target is the latest completed week's average, renewed weekly; a day that reaches both counts as the stop. Not applied: the 2 % and 6 % money rules, the broad-market filter the book leaves as research, shorts (the plan spells out buying only).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: PLAN, name: "Trading Plan A: buy a deep dip below the weekly average, target the average", group: "Ch 8 · Trading plans", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: crate::books::elcim::BOOK,
        rules: &[
            "F|\"Mark those that have deviated from their central tendencies by more than 75% of their average deviation\" (weekly, 26-week EMA, p.259)",
            "E|\"When the weekly chart shows a downside deviation, buy the first uptick of the daily EMA\" (22-day, p.260)",
            "X|\"Place a stop using the SafeZone indicator on the daily chart and set a profit target at the weekly EMA. Recalculate your orders daily\" (p.260)",
        ],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == PLAN).then_some(("elcim_plan_a", "Elder Trading Plan A", "Stocks"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == PLAN).then(Vec::new) }

/// Per completed week: does it close more than 75 % of the average downside swing below the average? Uses earlier swings only.
fn marks(close: &[f64], low: &[f64], avg: &[f64]) -> Vec<bool> {
    let mut done: Vec<(usize, f64)> = Vec::new();
    let mut depth: Option<f64> = None;
    (0..close.len()).map(|k| {
        if !avg[k].is_finite() { return false; }
        let past: Vec<f64> = done.iter().filter(|d| d.0 + 208 > k).map(|d| d.1).collect();
        let mark = k >= 208 && !past.is_empty() && close[k] < avg[k] * (1. - 0.75 * past.iter().sum::<f64>() / past.len() as f64);
        if close[k] < avg[k] {
            depth = Some(depth.unwrap_or(0.).max((avg[k] - low[k]) / avg[k]));
        } else if let Some(d) = depth.take() {
            done.push((k, d));
        }
        mark
    }).collect()
}

/// The day's exit, stop first when both are inside the bar.
fn exit(o: f64, h: f64, l: f64, stop: f64, target: f64) -> Option<(f64, &'static str)> {
    if o <= stop { Some((o, "SafeZone stop (gap)")) }
    else if o >= target { Some((o, "weekly average target (gap)")) }
    else if l <= stop { Some((stop, if h >= target { "SafeZone stop (the target was inside the same bar)" } else { "SafeZone stop" })) }
    else if h >= target { Some((target, "weekly average target")) }
    else { None }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != PLAN { return None; }
    let week = weekly(x);
    let (mut low, mut run) = (Vec::new(), f64::INFINITY);
    for i in 0..x.c.len() {
        run = run.min(x.l[i]);
        if week.at[i] == Some(low.len()) { low.push(run); run = f64::INFINITY; }
    }
    let slow = ema(&week.close, 26);
    let marked = marks(&week.close, &low, &slow);
    let (e, stops) = (ema(&x.c, 22), safezone(x, 2.0, 10).0);
    let target = |i: usize| week.at[i].map_or(f64::NAN, |k| slow[k]);
    let mut out = Vec::new();
    let mut free = from;
    for i in from.max(2)..to {
        let up = e[i] > e[i - 1] && e[i - 1] <= e[i - 2];
        if i < free || !up || !week.at[i].is_some_and(|k| marked[k]) || !(x.c[i] < target(i)) { continue; }
        let (s, px) = (i + 1, x.o[i + 1]);
        let mut stop = stops[s];
        if !(px > stop && px < target(i)) { continue; }
        let mut done = None;
        for j in s..=to {
            stop = stop.max(stops[j]);
            if let Some((v, why)) = exit(x.o[j], x.h[j], x.l[j], stop, target(j - 1)) { done = Some((j, v, why)); break; }
        }
        let open = done.is_none();
        let (j, v, why) = done.unwrap_or((to, x.c[to], "open"));
        out.push(crate::intraday::day_trade(1., s, px, j, v, why, "open", open));
        if open { break; }
        free = j;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_week_is_marked_against_earlier_swings_only() {
        let mut close = vec![101.; 220];
        let mut low = close.clone();
        (close[100], low[100]) = (95., 90.);   // one swing, 10 % deep
        (close[210], low[210]) = (93., 93.);   // 7 % under: not past 7.5 %
        (close[215], low[215]) = (92., 92.);
        let m = marks(&close, &low, &[100.; 220]);
        assert!(!m[100] && !m[210]);
        assert!(m.iter().any(|&v| v) == m[215]);
    }

    #[test]
    fn stop_comes_first_and_signal_bar_is_the_exit_bar() {
        assert_eq!(exit(100., 111., 89., 90., 110.).map(|e| e.0), Some(90.));
        assert_eq!(exit(112., 113., 111., 90., 110.).map(|e| e.0), Some(112.));
        assert_eq!(exit(100., 101., 99., 90., 110.), None);
        assert_eq!(crate::intraday::day_trade(1., 1, 100., 5, 90., "x", "open", false).signal_i, 5);
    }
}
