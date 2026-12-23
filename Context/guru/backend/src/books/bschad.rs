//! Brian Schad, "The 3 Dimensional Trading Breakthrough" (catalogue D001483), pp.78-79 and 84-85: volatility expansion breakout in the direction of the
//! 10-week (50-day) average, after a %R pullback. Rule and the four labelled choices: R4 #539. Lane K4 (23 Dec 2026). Independent check
//! authors/code-1123/k4schad/schad_ref.py.
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bschad";
pub const ID: &str = "bschad_vol_expansion";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[4 counted unstated readings, one per item] (1) market: the book trades futures and names many, so the card runs on any futures contract held; (2) size: one unit; (3) when one day reaches both the entry level and the opposite level, the entry is taken to come first and the trade ends at the opposite level that day (the worse order); (4) when the 50-day average turns against the trade, the exit is at the next open. Declared adaptation (#340): the book insures each futures position with an option; the author also allows short-term swing trading with protective stops instead, and only that is run (no option is bought). The book's 'Ooops' gap entry is a separate rule and is not mixed in. Engine-wide (labelled, not counted): 'trending' = three values of the average each above (below) the one before; no second entry on the day a trade ends; no costs. The book prints no results table. UNVERIFIED.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Schad volatility expansion breakout: with the 10-week average, after a %R pullback, buy (sell) a stop 70% of yesterday's range from the open", group: "Schad · The 3 Dimensional Trading Breakthrough",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"If the 10-week moving average is trending higher, I will take ONLY 'long' trades\"; 'a 50-day moving average is synonymous with a 10-week moving average'; 'at least THREE ... Units of Time' to determine the trend (p.84)",
            "F|\"the optimum time to look for such signals is when the %R is ... in the lower 25th percentile of closes in the past ten days\"; mirrored for shorts (p.85)",
            "E|\"I will use a default percentage of 70% of the previous day's range for volatility expansion breakouts\", measured from the day session open (p.78)",
            "X|\"a volatility expansion breakout in the opposite direction can likewise get a trader out of that position\" (p.79)",
            "X|\"If ... the 10-week moving average were to change direction on me, my recourse of action would be to simply look to offset/reverse my position\" (p.84)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    reviewed(id).then_some((ID, "Schad volatility expansion breakout", "50-day trend, 10-close %R, 70% of range"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![
        p("pct", "Percent of the prior day's range (printed default 70; also 55, 110, 150)", 70., 20., 200., 5.),
        p("ma", "Trend average, days (printed 50 = 10 weeks)", 50., 10., 200., 5.),
        p("look", "%R closes (printed 10)", 10., 3., 40., 1.),
        p("zone", "%R zone % (printed 25)", 25., 5., 50., 5.),
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
    let (pct, n, look, zone) = (g("pct") / 100., g("ma").round().max(2.) as usize, g("look").round().max(2.) as usize, g("zone") / 100.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let m = sma(c, n);
    let trade = |d: f64, e: usize, ep: f64, xi: usize, xp: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e - 1, open, exits: vec![] };
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None; // direction, entry bar, entry price
    for t in from.max(n + 2).max(look).max(1)..=to {
        let k = pct * (h[t - 1] - l[t - 1]);
        if let Some((d, e, ep)) = cur {
            let turned = d * (m[t - 1] - m[t - 2]) < 0.;
            let stop = o[t] - d * k;
            if turned { out.push(trade(d, e, ep, t, o[t], "the average turned", false)); cur = None; }
            else if k > 0. && if d > 0. { l[t] <= stop } else { h[t] >= stop } { out.push(trade(d, e, ep, t, stop, "opposite expansion level", false)); cur = None; }
            continue;
        }
        if !(k > 0.) || !m[t - 3].is_finite() { continue; }
        let d = if m[t - 1] > m[t - 2] && m[t - 2] > m[t - 3] { 1. } else if m[t - 1] < m[t - 2] && m[t - 2] < m[t - 3] { -1. } else { continue };
        let w = &c[t - look..t];
        let (lo, hi) = (w.iter().copied().fold(f64::MAX, f64::min), w.iter().copied().fold(f64::MIN, f64::max));
        if !(hi > lo) { continue; }
        let r = (c[t - 1] - lo) / (hi - lo);
        if (d > 0. && r > zone) || (d < 0. && r < 1. - zone) { continue; }
        let (level, other) = (o[t] + d * k, o[t] - d * k);
        if !(if d > 0. { h[t] >= level } else { l[t] <= level }) { continue; }
        if if d > 0. { l[t] <= other } else { h[t] >= other } { out.push(trade(d, t, level, t, other, "both levels on the entry day", false)); }
        else { cur = Some((d, t, level)); }
    }
    if let Some((d, e, ep)) = cur { out.push(trade(d, e, ep, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_sides_trade_and_earlier_trades_ignore_later_bars() {
        let r = super::super::sctraub::tests::bars(2000);
        let x = Ctx::new(&r, &r, &[]);
        let p = Params::from([("pct".to_string(), 30.0)]);
        let closed = |to| run(ID, &x, 0, to, &p).unwrap().into_iter().filter(|t| !t.open).map(|t| (t.legs[0].i, t.exit_i, t.dir as i8)).collect::<Vec<_>>();
        let (full, cut) = (closed(1999), closed(999));
        assert!(full.len() > 5 && full.iter().any(|t| t.2 > 0) && full.iter().any(|t| t.2 < 0));
        assert_eq!(cut[..], full[..cut.len()]);
        assert!(run("bschad_x", &x, 0, 5, &p).is_none());
    }
}
