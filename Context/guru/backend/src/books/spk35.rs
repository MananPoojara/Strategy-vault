//! 'The Spike-35 System' (Hamon, 2nd edition 1999; research share USB HDD 1/TradeStation Systems & Indicators/Dual Thrust System (tradefutures.com)/Side1-20.pdf),
//! printed pp.2-18: High-points and Low-points with a per-commodity variance amount, two change-of-trend rules, the always-in-the-trend entry, exit and re-entry rules.
//! Book id `spk35`. Lane K1 (catalogue-1214, D049842). Independent reference authors/conv-1123/K1/cat1214/spk35_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "spk35";
const ID: &str = "spk35_core";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pp.3-18): a High-point (HIP) is a day whose high is at least the commodity's variance amount (Table I) above the highs on each side, the pattern need not take three days, 'as long as the variance amounts, front and back, are met before a new high occurs', equal highs are no problem, a high 'exactly the variance amount' above is valid, two HIPs need more than one day between them, a later HIP with a higher high disqualifies an earlier one only one day away; the Low-point (LOP) is the mirror; change of trend 1: a close above the two previous HIPs (below the two previous LOPs), equal is not a change; change of trend 2 (Thirteen Day Rule): a close above the highest (below the lowest) of the previous 13 closes, equal is not a change; entry at that close (market-on-close); exit: stop at the lower (higher if short) of the two previous closes, market-if-touched so a touch exits; re-entry in the direction of the last trend, without a change of trend, when price penetrates the highest (lowest) of the four previous closes (MIT), or in a tight congestion (four closes within the variance amount) the highest high (lowest low) of the previous four days; the nearer of the two entry levels is used. Choices: (1) a HIP is confirmed on the first bar whose high is the variance amount below the peak, with the peak the highest high of the run since the last higher high (the earliest of equal highs) and the left side met by an earlier bar in that run at least the variance amount lower; (2) no position before the first change of trend, and a change of trend while in the opposite position closes it at that close and reverses; (3) an exit bar is not also a re-entry bar (re-entry is looked for from the next bar); (4) 'more than one day between two HIPs' is read as at least two bars between them, the higher of two closer HIPs is kept. Adaptation: Table I variance points are converted to the Norgate price units (corn 8 points of 1/8 cent = 1.0, oats / soybeans / wheat 2.0 cents, gold 2.00 dollars, T-bonds 8/32 = 0.25) and the system runs on the Norgate continuous contracts (declared #340). Gaps fill at the open (engine-wide default). UNVERIFIED: the book prints trade charts only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Spike-35: HIP/LOP change of trend, thirteen-day rule, two-close exit, four-close re-entry", group: "Hamon · Spike-35", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|HIP: a high at least the variance amount above the highs on each side before a new high occurs (LOP mirror); two HIPs need more than one day between them (pp.3-7)",
            "E|Change of trend: a close above the two previous HIPs (below the two previous LOPs) or beyond the previous 13 closes; enter at that close (pp.7-14)",
            "X|Exit when price touches the lower (higher) of the two previous closes (MIT); re-enter with the trend when the highest (lowest) of the four previous closes is penetrated (pp.15-18)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("spk35_core", "Spike-35", "HIP/LOP trend system")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("variance", "Variance amount (0 = the printed Table I value for the market, in price units)", 0., 0., 1000., 0.25), p("days", "Thirteen Day Rule length (printed 13)", 13., 5., 30., 1.)])
}

/// Table I variance converted to Norgate price units.
fn variance(sym: &str) -> Option<f64> {
    Some(match sym { "&ZC" => 1.0, "&ZW" => 2.0, "&ZS" => 2.0, "&ZO" => 2.0, "&GC" => 2.0, "&ZB" => 0.25, _ => return None })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let mut v = g("variance", 0.);
    if v <= 0. { match crate::futures::ctx_market(x).and_then(|m| variance(m.sym)) { Some(t) => v = t, None => return Some(Vec::new()) } } // no Table I value for this market: no trades
    let nd = g("days", 13.).round().max(2.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = to + 1;
    let mut hips: Vec<(usize, f64)> = Vec::new(); // confirmed HIPs in confirmation order: (peak bar, price)
    let mut lops: Vec<(usize, f64)> = Vec::new();
    let (mut hp, mut lp): (Option<usize>, Option<usize>) = (None, None); // current peak candidate
    let (mut hdone, mut ldone) = (false, false);
    let mut trend = 0i8;
    let mut can_re = false;
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry px
    let mut out = Vec::new();
    for i in 0..n {
        let mut exited_now = false;
        // 1. resting orders from the previous close
        if i >= 4 {
            if let Some((d, e, ep)) = pos {
                if i > e {
                    let lvl = if d > 0. { c[i - 1].min(c[i - 2]) } else { c[i - 1].max(c[i - 2]) };
                    let hit = if d > 0. { l[i] <= lvl } else { h[i] >= lvl };
                    if hit {
                        let px = if d > 0. { o[i].min(lvl) } else { o[i].max(lvl) };
                        out.push(mk(d, e, ep, "close", i, px, "two-close stop", false, i)); pos = None; can_re = true; exited_now = true;
                    }
                }
            }
            if pos.is_none() && !exited_now && can_re && trend != 0 && i >= from {
                let d = trend as f64;
                let cong = (1..=4).all(|k| (c[i - k] - c[i - 1]).abs() <= v) && (1..=4).all(|k| (c[i - k] - c[i - 4]).abs() <= v) && {
                    let mx = (1..=4).map(|k| c[i - k]).fold(f64::MIN, f64::max); let mn = (1..=4).map(|k| c[i - k]).fold(f64::MAX, f64::min); mx - mn <= v };
                let lvl = if cong { if d > 0. { (1..=4).map(|k| h[i - k]).fold(f64::MIN, f64::max) } else { (1..=4).map(|k| l[i - k]).fold(f64::MAX, f64::min) } }
                          else if d > 0. { (1..=4).map(|k| c[i - k]).fold(f64::MIN, f64::max) } else { (1..=4).map(|k| c[i - k]).fold(f64::MAX, f64::min) };
                let hit = if d > 0. { h[i] >= lvl } else { l[i] <= lvl };
                if hit { let px = if d > 0. { o[i].max(lvl) } else { o[i].min(lvl) }; pos = Some((d, i, px)); can_re = false; }
            }
        }
        // 2. HIP / LOP bookkeeping at the close of bar i
        // high side
        match hp {
            Some(pk) if h[i] > h[pk] => { hp = Some(i); hdone = false; }
            Some(pk) => {
                if !hdone && h[pk] - h[i] >= v {
                    // left side: a bar before pk in the run (no higher high) at least v lower
                    let mut ok = false; let mut k = pk;
                    while k > 0 { k -= 1; if h[k] > h[pk] { break; } if h[pk] - h[k] >= v { ok = true; break; } }
                    if ok { hdone = true; add_point(&mut hips, pk, h[pk], true); }
                }
            }
            None => { hp = Some(i); }
        }
        match lp {
            Some(pk) if l[i] < l[pk] => { lp = Some(i); ldone = false; }
            Some(pk) => {
                if !ldone && l[i] - l[pk] >= v {
                    let mut ok = false; let mut k = pk;
                    while k > 0 { k -= 1; if l[k] < l[pk] { break; } if l[k] - l[pk] >= v { ok = true; break; } }
                    if ok { ldone = true; add_point(&mut lops, pk, l[pk], false); }
                }
            }
            None => { lp = Some(i); }
        }
        // 3. change of trend at the close of bar i
        let nh = hips.iter().filter(|(b, _)| *b + 0 < i).count(); // HIPs confirmed before today
        let _ = nh;
        let ph: Vec<f64> = hips.iter().rev().take(2).map(|(_, px)| *px).collect();
        let pl: Vec<f64> = lops.iter().rev().take(2).map(|(_, px)| *px).collect();
        let (mut up, mut dn) = (false, false);
        if ph.len() == 2 && c[i] > ph[0].max(ph[1]) { up = true; }
        if pl.len() == 2 && c[i] < pl[0].min(pl[1]) { dn = true; }
        if i >= nd {
            let mx = (1..=nd).map(|k| c[i - k]).fold(f64::MIN, f64::max);
            let mn = (1..=nd).map(|k| c[i - k]).fold(f64::MAX, f64::min);
            if c[i] > mx { up = true; }
            if c[i] < mn { dn = true; }
        }
        if up != dn {
            let nt: i8 = if up { 1 } else { -1 };
            if nt != trend {
                trend = nt; can_re = false;
                if let Some((d, e, ep)) = pos.take() { out.push(mk(d, e, ep, "close", i, c[i], "change of trend", false, i)); }
                if i >= from { pos = Some((nt as f64, i, c[i])); }
            }
        }
    }
    if let Some((d, e, ep)) = pos { out.push(mk(d, e, ep, "close", to, c[to], "open", true, to)); }
    Some(out)
}

/// Add a confirmed point; two points must have more than one day between them: of two closer points the more extreme one is kept.
fn add_point(v: &mut Vec<(usize, f64)>, bar: usize, px: f64, high: bool) {
    if let Some(&(pb, pp)) = v.last() {
        if bar < pb + 3 {
            let better = if high { px > pp } else { px < pp };
            if better { v.pop(); v.push((bar, px)); }
            return;
        }
    }
    v.push((bar, px));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn point_spacing_keeps_the_more_extreme() {
        let mut v = vec![(10, 100.)];
        add_point(&mut v, 11, 101., true);
        assert_eq!(v, vec![(11, 101.)]);
        add_point(&mut v, 14, 99., true);
        assert_eq!(v.len(), 2);
    }
    #[test]
    fn unknown_market_makes_no_trades() {
        let r: Vec<Row> = (0..30).map(|i| Row { ticker: "T".into(), date: format!("2000-01-{:02}", 1 + i % 28), open: 1., high: 1., low: 1., close: 1., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, 29, &Params::new()).unwrap().is_empty());
    }
}
