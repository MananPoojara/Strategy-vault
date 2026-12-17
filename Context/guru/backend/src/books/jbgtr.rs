//! Larry B. Jacobs, 'Gann Trade Real Time' (Traders World, 2004; research share copy), 'Swing Charts' printed p.187 (pdf p.193) and 'Types of orders' (pdf p.203):
//! Gann's 3-day swing chart gives the main trend, the 1-day swing chart gives the entry, the stop sits at the last swing point. Book id `jbgtr`.
//! Lane K4 (catalogue-1214, D055226; lead audit 16 Dec 2026 found the rule). Independent reference authors/catalog-1214/k4/jbgtr_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbgtr";
const ID: &str = "jbgtr_swing_1_3";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book describes the swing-chart rule on daily, weekly and monthly charts of futures (corn) and stocks; here it runs on daily bars of actual stocks, ETFs and indices (US and NSE) (R4 #340).",
    basis: "Larry B. Jacobs, Gann Trade Real Time, Swing Charts (printed p.187) and Types of orders (pdf p.203); independent check authors/catalog-1214/k4/jbgtr_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints (pdf p.193): 'Gann's trend line indicator was a 1-day swing chart. In a rising market he keep moving his trend line up until the low of the prior day was broken. When that point was broken, he moved his trend line down until the high of the prior day was broken. The principal of his 3-day swing chart is the same ... until the low of the last 3 days is broken'; 'when the 3-day swing chart goes long use the 1-day swing chart to enter the market'; 'Stops can be placed below or above the last important swing points' (p.193) and 'Stops can be placed below the last swing bottom in the market' (p.203). Unstated: (1) the entry is the first 1-day up-turn (price above the prior day's high, a stop order filled at that high or at a gap open) on a bar where the 3-day swing is up; when the 3-day swing itself turns up on that same bar the fill is the higher of the prior day's high and the last 3 days' high, because the trend is only known once that level trades, the short side being the mirror image; a 1-day turn that happened before the 3-day swing turned is not entered late; (2) the last swing bottom (top for shorts) is the lowest low (highest high) of the latest 1-day down (up) leg, read when the 1-day swing turns, and the stop is that level; (3) the 3-day swing turning against the trade (the low of the last 3 days broken) also closes it, the exit being the higher (for shorts the lower) of the two levels, filled at the level or at a gap open; (4) the 1-day swing is re-read each day against the prior day only, an outside day turning the trend against its current direction, and a bar that enters and reaches the stop is a stop-out. The book's optional price filter (2 cents in corn) is not used. Daily bars of stocks, ETFs and indices are the data adaptation (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gann 1-day / 3-day swing charts: enter on the 1-day turn in the 3-day trend, stop at the last swing point", group: "Jacobs · Gann Trade Real Time", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The two can be combined to make a good trading system, in that when the 3-day swing chart goes long use the 1-day swing chart to enter the market\" (pdf p.193)",
            "F|\"Keep moving the trend line up on a rising market until the low of the last 3 days is broken. When that low is broken move the trend line down until the high of the last three days is broken\" (pdf p.193); 1-day: the prior day's low / high",
            "X|\"Stops can be placed below or above the last important swing points\" (pdf p.193); \"Stops can be placed below the last swing bottom in the market\" (pdf p.203)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jbgtr_swing_1_3", "Gann 1-day / 3-day swing charts", "swing chart trend")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "main", label: "Main-trend swing length in days (printed 3)", def: 3., min: 2., max: 20., step: 1. }])
}

struct Pos { dir: f64, e: usize, px: f64, level: f64 }

fn finish(p: &Pos, k: usize, px: f64, why: &str, open: bool) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: p.e, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let n3 = p.get("main").copied().unwrap_or(3.).round().max(2.) as usize;
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let mut out = Vec::new();
    let (mut t1, mut t3) = (0i8, 0i8);
    let (mut leg_lo, mut leg_hi) = (f64::NAN, f64::NAN);
    let (mut bottom, mut top) = (f64::NAN, f64::NAN);
    let mut pos: Option<Pos> = None;
    for t in from.max(n3)..=to {
        if ![o[t], h[t], l[t]].iter().all(|v| v.is_finite()) { continue; }
        let h3 = (1..=n3).map(|k| h[t - k]).fold(f64::MIN, f64::max);
        let l3 = (1..=n3).map(|k| l[t - k]).fold(f64::MAX, f64::min);
        // stop / main-trend exit of an open trade, levels known before this bar
        let mut exited = false;
        if let Some(q) = pos.as_ref() {
            let lvl = if q.dir > 0. { q.level.max(l3) } else { q.level.min(h3) };
            let hit = if q.dir > 0. { l[t] <= lvl } else { h[t] >= lvl };
            if hit {
                let gap = if q.dir > 0. { o[t] <= lvl } else { o[t] >= lvl };
                out.push(finish(q, t, if gap { o[t] } else { lvl }, "stop", false));
                pos = None; exited = true;
            }
        }
        // swing trends
        let (up1, dn1) = (h[t] > h[t - 1], l[t] < l[t - 1]);
        let mut flip1 = 0i8;
        match t1 {
            0 => { if up1 && !dn1 { t1 = 1; flip1 = 1; leg_hi = h[t]; } else if dn1 && !up1 { t1 = -1; flip1 = -1; leg_lo = l[t]; } }
            1 => { if dn1 { t1 = -1; flip1 = -1; top = leg_hi; leg_lo = l[t]; } else { leg_hi = leg_hi.max(h[t]); } }
            _ => { if up1 { t1 = 1; flip1 = 1; bottom = leg_lo; leg_hi = h[t]; } else { leg_lo = leg_lo.min(l[t]); } }
        }
        let t3_before = t3;
        let (up3, dn3) = (h[t] > h3, l[t] < l3);
        match t3 { 0 => { if up3 && !dn3 { t3 = 1 } else if dn3 && !up3 { t3 = -1 } } 1 => { if dn3 { t3 = -1 } } _ => { if up3 { t3 = 1 } } }
        if pos.is_none() && !exited {
            if t3 == 1 && flip1 == 1 && bottom.is_finite() {
                // lookahead fix (REV-1216e): when the 3-day swing turns up on this very bar, it only turns once price passes the last 3 days' high, so the buy cannot fill below that level
                let fill = if t3_before == 1 { o[t].max(h[t - 1]) } else { o[t].max(h[t - 1]).max(h3) };
                let q = Pos { dir: 1., e: t, px: fill, level: bottom };
                if l[t] <= bottom.max(l3) { let lv = bottom.max(l3); out.push(finish(&q, t, lv, "stop", false)); } else { pos = Some(q); }
            } else if t3 == -1 && flip1 == -1 && top.is_finite() {
                let fill = if t3_before == -1 { o[t].min(l[t - 1]) } else { o[t].min(l[t - 1]).min(l3) };
                let q = Pos { dir: -1., e: t, px: fill, level: top };
                if h[t] >= top.min(h3) { let lv = top.min(h3); out.push(finish(&q, t, lv, "stop", false)); } else { pos = Some(q); }
            }
        }
        // a new swing point replaces the open trade's stop level (the latest 1-day leg)
        if let Some(q) = pos.as_mut() { if q.dir > 0. && bottom.is_finite() { q.level = q.level.max(bottom); } if q.dir < 0. && top.is_finite() { q.level = q.level.min(top); } }
    }
    if let Some(q) = pos { out.push(finish(&q, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn bars(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn enters_on_the_one_day_up_turn_in_a_three_day_uptrend_and_stops_at_the_swing_bottom() {
        // bars 0-3 fall (1-day down leg, bottom 6), bar 4 breaks the prior high (1-day up; 3-day high of bars 1-3 is 9.8 -> the 3-day swing turns up on the same bar, so the fill is 9.8, not the prior high 8.0)
        let v = [(10., 10.5, 9., 9.5), (9.5, 9.8, 8., 8.5), (8.5, 9.0, 7., 7.5), (7.5, 8.0, 6., 6.5), (6.6, 10., 6.4, 9.9), (9.9, 11., 9.5, 10.8), (10.8, 10.9, 5.5, 6.)];
        let t = bars(&v);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i), (1., 4));
        assert!((t[0].legs[0].px - 9.8).abs() < 1e-9); // the last 3 days' high: the 3-day trend is only known once it trades
        assert!(t[0].reason == "stop" && t[0].exit_i == 6);
    }
    /// Dumps the card's trades on one ticker of us_data.csv (JBGTR_CSV, JBGTR_T, JBGTR_DUMP) for authors/catalog-1214/k4/jbgtr_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("JBGTR_CSV"), std::env::var("JBGTR_T"), std::env::var("JBGTR_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
