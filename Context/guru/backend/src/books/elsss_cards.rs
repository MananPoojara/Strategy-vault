//! Elder, "Sell and Sell Short" (2008), PDF pp.93-94 (printed 67-68): buy below value on the weekly chart, sell in the value zone.
//! R4 #1188 (row 2557). Lane K6. Reference: authors/conv-1123/k6-elsss/ref_value.py. (The catalogue-only entries are in elsss.rs.)
use crate::books::elcim::{ema, weekly};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const RALLY: &str = "elsss_value_rally";
pub const REVIEWED: &[&str] = &[RALLY];

const NOTE: &str = "[3 unstated choices, UNVERIFIED: no result printed] (1) \"The average flattens\": the 26-week average stops falling (this week not below last week, last week below the one before) while the week closes below both the 13-week and 26-week averages. (2) Target: the lower edge of the value zone (the nearer of the two weekly averages), renewed each completed week. (3) Fill: the next day's open, skipped if it is already at the target. The page prints no stop and none is added, so a position stays open until the target is reached.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: RALLY, name: "Buy below weekly value once the average flattens, sell back in the value zone", group: "Ch.4 Selling at a Target", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "elsss",
        rules: &[
            "E|\"When prices stop declining and the moving average flattens out we need to become alert to the possibility that the bear may be dead.\" (p.67)",
            "X|\"This approach to buying below value and setting the profit target in the value zone works especially well with the weekly charts.\" (p.67-68)",
        ],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == RALLY).then_some((RALLY, "Elder value-zone rally", "Buy below weekly value"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == RALLY).then(Vec::new) }

/// Week k: the slow average has just stopped falling and the week closed below both averages.
fn signal(k: usize, close: &[f64], fast: &[f64], slow: &[f64]) -> bool {
    k >= 2 && slow[k] >= slow[k - 1] && slow[k - 1] < slow[k - 2] && close[k] < slow[k] && close[k] < fast[k]
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != RALLY { return None; }
    let week = weekly(x);
    let (fast, slow) = (ema(&week.close, 13), ema(&week.close, 26));
    let target = |i: usize| week.at[i].map_or(f64::NAN, |k| fast[k].min(slow[k]));
    let mut out = Vec::new();
    let mut free = from;
    for i in from.max(1)..to {
        let Some(k) = week.at[i] else { continue };
        if i < free || week.at[i - 1] == Some(k) || !signal(k, &week.close, &fast, &slow) { continue; }
        let (s, px) = (i + 1, x.o[i + 1]);
        if !(px < target(i)) { continue; }
        let done = (s..=to).find_map(|j| {
            let t = target(j - 1);
            if x.o[j] >= t { Some((j, x.o[j], "value zone (gap)")) } else if x.h[j] >= t { Some((j, t, "value zone")) } else { None }
        });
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
    fn only_the_first_flat_week_below_value_signals() {
        let (slow, fast) = ([10., 9., 9., 9.], [9., 8.5, 8.5, 8.5]);
        assert!(signal(2, &[8.; 4], &fast, &slow));
        assert!(!signal(3, &[8.; 4], &fast, &slow)); // already flat last week
        assert!(!signal(2, &[8.7; 4], &fast, &slow)); // not below the fast average
        assert_eq!(crate::intraday::day_trade(1., 1, 8., 5, 9., "x", "open", false).signal_i, 5);
    }
}
