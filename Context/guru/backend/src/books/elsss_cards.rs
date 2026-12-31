//! Elder, "Sell and Sell Short" (2008), PDF pp.93-94 (printed 67-68): buy below value on the weekly chart, sell in the value zone.
//! R4 #1188 (row 2557). Lane K6. Reference: authors/conv-1123/k6-elsss/ref_value.py. (The catalogue-only entries are in elsss.rs.)
use crate::books::elcim::{ema, weekly};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const RALLY: &str = "elsss_value_rally";
pub const REVIEWED: &[&str] = &[RALLY];

const NOTE: &str = "[4 unstated choices, UNVERIFIED: no result printed] (1) \"The average flattens\": the 26-week average was falling and this completed week is not below the week before. (2) Entry on the daily chart (the page: decide on the weekly chart, act on the daily): the first daily close below both the 13-week and 26-week averages before the 26-week average falls again, one buy for each turn. (An exponential average cannot stop falling in a week that closes below it.) (3) Target: the lower edge of the value zone (the nearer of the two weekly averages), renewed each completed week. (4) Fill: the next day's open, skipped if it is already at the target. The page prints no stop and none is added, so a position stays open until the target is reached.";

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

/// Armed at week k: Some(true) the slow average has just stopped falling, Some(false) it falls again, None no change.
fn turn(k: usize, slow: &[f64]) -> Option<bool> {
    if k < 2 { return None; }
    if slow[k] < slow[k - 1] { Some(false) } else if slow[k - 1] < slow[k - 2] { Some(true) } else { None }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != RALLY { return None; }
    let week = weekly(x);
    let (fast, slow) = (ema(&week.close, 13), ema(&week.close, 26));
    let target = |i: usize| week.at[i].map_or(f64::NAN, |k| fast[k].min(slow[k]));
    let mut out = Vec::new();
    let (mut free, mut armed) = (from, false);
    for i in 1..to {
        let Some(k) = week.at[i] else { continue };
        if week.at[i - 1] != Some(k) { armed = turn(k, &slow).unwrap_or(armed); }
        if i < free || !armed || !(x.c[i] < target(i)) { continue; }
        let (s, px) = (i + 1, x.o[i + 1]);
        if !(px < target(i)) { continue; }
        armed = false;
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
    fn the_average_arms_when_it_stops_falling_and_disarms_when_it_falls() {
        let slow = [10., 9., 9., 9.5, 9.4];
        assert_eq!((turn(2, &slow), turn(3, &slow), turn(4, &slow)), (Some(true), None, Some(false)));
        assert_eq!(crate::intraday::day_trade(1., 1, 8., 5, 9., "x", "open", false).signal_i, 5);
    }
}
