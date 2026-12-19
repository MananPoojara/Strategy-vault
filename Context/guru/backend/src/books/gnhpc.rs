//! W. D. Gann, "How to Make Profits Trading in Commodities" (1942, with the 1951 additions; book id `gnhpc`; catalogue row D033632), New Rules for Trading in Commodities, "Swing trading most profitable" (printed pp.316-317, PDF p.170):
//! the 7-Day Swing Chart as a stop-and-reverse on the last swing. Lane K3, 19 Dec 2026 (engine shared with gnhpc).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gnhpc";
const ID: &str = "gnhpc_swing7";
const NOTE: &str = "[4 counted unstated readings (R4 #339/#400); engine conventions not counted (#493)] Printed (p.317): 'when the advance or decline runs for 7 calendar days or more, you would move the Swing Chart up or down ... when it reacts 7 days or more, you would move your Swing Chart down to the bottom of the reaction ... should prices decline and break the low of the previous downswing, it would be an indication that the trend has changed. Apply this same rule in a declining market' (the first rally that crosses the high of the previous upswing in a bear market is the change in trend). Printed and therefore not a reading: the day count, 'when the advance or decline runs for 7 calendar days or more' (p.317, calendar days, option days). Four counted unstated readings, one choice each (R4 #400): (1) a counter-move is recorded only if price has made a lower low (higher high) than the extreme bar; (2) swings and breaks are measured on the highs and lows, not the closes; (3) the trade fills at the broken swing level, at the open on a gap; (4) flat until the first pair of swings exists, then always in the market. A bar that breaks both swing levels takes the first break only (low before high): 7 of the 364 reversals (1.9 percent) on &ZS (#175, measured on the data, stored in authors/conv-1123/K3/gnsw/bothlevels_share.txt). Book comparison: the printed results are two 1950-51 soybean swings (July beans 219 to 321, $10,200; November beans 233 to 334, $11,050 per 10,000 bushels); the Norgate soybean series starts in 1977, so they are not reproduced and the printed profits are kept apart from ours. The exhaust-gap reversal rule of pp.171-172 is a separate rule, not coded. Lane K3, 19 Dec 2026.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann 7-day swing chart: reverse when the low or high of the previous swing is broken", group: "Gann · How to Make Profits Trading in Commodities", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"After the last downswing, when the first rally comes and crosses the high of the previous upswing in a Bear Market, it is an indication of a change in trend\" (p.317)",
            "X|\"should prices decline and break the low of the previous downswing, it would be an indication that the trend has changed. Apply this same rule in a declining market.\" (p.317)",
            "F|\"when the advance or decline runs for 7 calendar days or more, you would move the Swing Chart up or down\" (p.317)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gnhpc_swing7", "Gann 7-day swing chart", "stop and reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(|| vec![ParamDef { key: "days", label: "Calendar days of a counter-move that records a swing", def: 7., min: 3., max: 21., step: 1. }]) }
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    Some(swing_sar(x, from, to, Rule::Days(p.get("days").copied().unwrap_or(7.).round() as i64)))
}

/// Shared swing-chart stop-and-reverse (gnhpc 7-day and gnyw 9-point charts). `Pct(t)`: a reaction or rally of t (fraction of the extreme) records a swing; `Days(n)`: a counter-move of n calendar days
/// that has made a lower low (higher high) than the extreme bar records a swing. The trend changes when the low of the previous downswing is broken (short) or the high of the previous upswing is crossed (long); fill at that
/// level, at the open on a gap; flat until the first swing pair exists; the open trade is closed at the last close.
#[derive(Clone, Copy)]
pub enum Rule { Pct(f64), Days(i64) }
pub fn swing_sar(x: &Ctx, from: usize, to: usize, rule: Rule) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let day = |i: usize| crate::books::sctraub::days(&x.r[i].date);
    let mk = |dir: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool| Trade { dir, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] };
    let mut out = Vec::new();
    let mut mode = 0i8;
    let (mut hi, mut hi_i, mut rl, mut rl_i) = (f64::NAN, 0usize, f64::MAX, 0usize);
    let (mut lo, mut lo_i, mut rh, mut rh_i) = (f64::NAN, 0usize, f64::MIN, 0usize);
    let (mut last_top, mut last_bot) = (f64::NAN, f64::NAN);
    let mut pos: Option<(f64, usize, f64)> = None;
    for i in from..=to {
        if ![o[i], h[i], l[i], c[i]].iter().all(|v| v.is_finite()) { continue; }
        // trend change on a level known before this bar
        let dir = pos.map(|q| q.0).unwrap_or(0.);
        let flip = if last_bot.is_finite() && l[i] < last_bot && dir >= 0. { Some((-1., if o[i] < last_bot { o[i] } else { last_bot })) }
            else if last_top.is_finite() && h[i] > last_top && dir <= 0. { Some((1., if o[i] > last_top { o[i] } else { last_top })) } else { None };
        if let Some((d, px)) = flip {
            if let Some((qd, e, ep)) = pos { out.push(mk(qd, e, ep, i, px, "swing reversal", false)); }
            pos = Some((d, i, px));
        }
        // record the bar in the swing chart
        if hi.is_nan() { hi = h[i]; hi_i = i; lo = l[i]; lo_i = i; rl = f64::MAX; rh = f64::MIN; }
        else {
            if mode >= 0 { if h[i] > hi { hi = h[i]; hi_i = i; rl = f64::MAX; } else if l[i] < rl { rl = l[i]; rl_i = i; } }
            if mode <= 0 { if l[i] < lo { lo = l[i]; lo_i = i; rh = f64::MIN; } else if h[i] > rh { rh = h[i]; rh_i = i; } }
        }
        let up_conf = |lo: f64, lo_i: usize, rh: f64| rh > f64::MIN && match rule { Rule::Pct(t) => rh >= lo * (1. + t), Rule::Days(n) => day(i) - day(lo_i) >= n && rh > h[lo_i] };
        let dn_conf = |hi: f64, hi_i: usize, rl: f64| rl < f64::MAX && match rule { Rule::Pct(t) => rl <= hi * (1. - t), Rule::Days(n) => day(i) - day(hi_i) >= n && rl < l[hi_i] };
        if mode <= 0 && up_conf(lo, lo_i, rh) {
            last_bot = lo; mode = 1; hi = rh; hi_i = rh_i; rl = f64::MAX;
            for j in hi_i + 1..=i { if l[j] < rl { rl = l[j]; rl_i = j; } }
        } else if mode >= 0 && dn_conf(hi, hi_i, rl) {
            last_top = hi; mode = -1; lo = rl; lo_i = rl_i; rh = f64::MIN;
            for j in lo_i + 1..=i { if h[j] > rh { rh = h[j]; rh_i = j; } }
        }
    }
    if let Some((d, e, ep)) = pos { out.push(mk(d, e, ep, to, c[to], "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn rows(v: &[(f64, f64)]) -> Vec<crate::Row> { v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: (b.0 + b.1) / 2., high: b.0, low: b.1, close: (b.0 + b.1) / 2., volume: None }).collect() }
    #[test]
    fn a_pct_swing_records_both_swings_then_reverses_on_the_break_of_the_previous_low() {
        // up to 120, a 10 percent reaction to 100 (swing top 120), a rally to 130 (swing bottom 100), then a break of 100 reverses to short at 100
        let r = rows(&[(100., 98.), (110., 105.), (120., 115.), (118., 108.), (110., 100.), (125., 112.), (130., 120.), (125., 115.), (110., 104.), (100., 95.), (96., 90.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = swing_sar(&x, 0, r.len() - 1, Rule::Pct(0.10));
        assert!(!t.is_empty() && t.iter().any(|q| q.dir < 0. && (q.legs[0].px - 97.5).abs() < 1e-9 && q.exit_i == 10));
    }
    #[test]
    fn the_seven_day_card_runs_and_is_flat_before_two_swings() {
        let r = rows(&[(10., 9.), (11., 10.), (12., 11.)]);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, 2, &BTreeMap::new()).unwrap().is_empty());
        assert!(run("x", &x, 0, 2, &BTreeMap::new()).is_none());
    }
}
