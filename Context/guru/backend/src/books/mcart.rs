//! Bennett A. McDowell, 'The ART of Trading' (Wiley 2008; research share copy), ch.18 'Pyramid Trading Points (P and MP)' printed pp.97-104:
//! the Pyramid Trading Point (PTP) trade: enter one tick beyond the apex, initial stop one tick beyond the base leg. Book id `mcart`.
//! Lane K4 (catalogue-1214, D042971; lead spot check 15 Dec 2026 found the rule). Independent reference authors/catalog-1214/k4/mcart_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mcart";
const ID: &str = "mcart_pyramid_point";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book shows Pyramid Trading Points on QQQ daily, Nasdaq 100 E-mini 1-minute and other charts; here the printed bar rule runs on daily bars of actual stocks, ETFs and indices (US and NSE) with a one-cent tick (R4 #340).",
    basis: "Bennett A. McDowell, The ART of Trading ch.18 printed pp.97-104; independent check authors/catalog-1214/k4/mcart_ref.py.",
};

const NOTE: &str = "[9 card-specific unstated choices: HELD (R4 #339 allows 4; the audit report counted 4 - MinScore filter, void condition, fills, position handling - the review count is nine)] The book prints (p.98-101): 'Bullish Pyramid Trading Point Trading Rules: Apex always points in the direction of the trend; Enter one-tick above the Apex; Initial Stop-Loss Exit one-tick below the Base-Leg'; bearish: one tick below the apex, stop one tick above the base leg; 'The minimum requirements of a bullish Pyramid Trading Point are two previous bars with higher highs and higher lows and the following two bars of lower highs and lower lows'; 'A trade exit signal is generated when prices reverse one tick past the base leg'. The book's software 'may pass on some even though they meet the minimum requirements' and separates primary from minor points; that selection is not printed. Unstated: (1) bar reading: two rising bars are bars each higher (high and low) than the bar before, the apex is the high (bearish: low) of the last rising (falling) bar and the base leg the low (high) of the second pullback bar; only the two-bar minimum pullback is modelled (the book's longer pullbacks, 'when prices pull back more than the minimum requirements you can draw the base leg', are not), and every point meeting the minimum is taken, with no primary / minor filter; (2) the entry is a stop order at apex + 1 tick working until the base leg is broken by a tick (a gap above fills at the open); (3) the exit is the stop one tick past the base leg (a gap through it fills at the open; a bar that fills the entry and reaches the stop is a stop-out), with no profit target; (4) an opposite point that fills while a trade is open closes it at that fill and reverses (stop-and-reverse; without it a trade would run until a stale base leg breaks). The nine choices in all: (1) apex = the last rising bar's high; (2) base leg = the second pullback bar's low; (3) the rising bars read bar by bar; (4) two-bar minimum pullback; (5) no primary / minor trend filter; (6) the stop entry works until the base leg breaks; (7) gap fills at the open and a same-bar stop-out; (8) no profit target; (9) stop-and-reverse on an opposite point. Daily bars and a tick of 0.01 are the data adaptation (R4 #340); on index levels near 20,000 the 0.01 tick is negligible.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pyramid Trading Point: stop entry one tick beyond the apex, stop one tick beyond the base leg", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #403, lead ruling REV-1216f): more than four unstated choices, nine in all: (1) apex = the last rising bar's high; (2) base leg = the second pullback bar's low; (3) the rising bars read bar by bar; (4) two-bar minimum pullback; (5) no primary / minor trend filter; (6) the stop entry works until the base leg breaks; (7) gap fills at the open and a same-bar stop-out; (8) no profit target; (9) stop-and-reverse on an opposite point. Code and reference (authors/catalog-1214/k4/mcart_ref.py, 0 mismatches) are kept."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The minimum requirements of a bullish Pyramid Trading Point are two previous bars with higher highs and higher lows and the following two bars of lower highs and lower lows\" (p.99-101); bearish is the mirror",
            "E|\"Enter one-tick above the Apex\" (bullish), \"Enter one-tick below the Apex\" (bearish) (p.98-99)",
            "X|\"Initial Stop-Loss Exit one-tick below the Base-Leg\" (bullish); \"one-tick above the Base-Leg\" (bearish); \"A trade exit signal is generated when prices reverse one tick past the base leg\" (p.98-99, 102)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mcart_pyramid_point", "Pyramid Trading Point", "bar pattern breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "tick", label: "Tick (printed: one tick; 0.01)", def: 0.01, min: 0.0001, max: 1., step: 0.0001 }])
}

#[derive(Clone, Copy)]
struct Setup { apex: f64, base: f64, sig: usize }
struct Pos { dir: f64, e: usize, px: f64, stop: f64, sig: usize }

fn finish(p: Pos, k: usize, px: f64, why: &str) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: p.sig, open: false, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let tick = p.get("tick").copied().unwrap_or(0.01);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let (mut lg, mut sh): (Option<Setup>, Option<Setup>) = (None, None);
    let mut pos: Option<Pos> = None;
    for t in from..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        // 1. the open trade's stop
        if let Some(q) = pos.take() {
            let hit = if q.dir > 0. { l[t] <= q.stop } else { h[t] >= q.stop };
            if hit {
                let gap = if q.dir > 0. { o[t] <= q.stop } else { o[t] >= q.stop };
                let px = if gap { o[t] } else { q.stop }; out.push(finish(q, t, px, "stop"));
            } else { pos = Some(q); }
        }
        // 2. working entry orders: long first, then short
        for dir in [1., -1.] {
            let s = if dir > 0. { lg } else { sh };
            let Some(s) = s else { continue };
            let trig = if dir > 0. { s.apex + tick } else { s.apex - tick };
            let stop = if dir > 0. { s.base - tick } else { s.base + tick };
            let dead = if dir > 0. { l[t] <= stop } else { h[t] >= stop };
            let fired = if dir > 0. { h[t] >= trig } else { l[t] <= trig };
            if !fired { if dead { if dir > 0. { lg = None } else { sh = None } } continue; }
            let fill = if dir > 0. { o[t].max(trig) } else { o[t].min(trig) };
            if dir > 0. { lg = None } else { sh = None }
            if let Some(q) = pos.as_ref() { if q.dir == dir { continue; } }
            if let Some(q) = pos.take() { out.push(finish(q, t, fill, "opposite point")); }
            let np = Pos { dir, e: t, px: fill, stop, sig: s.sig };
            let hit = if dir > 0. { l[t] <= stop } else { h[t] >= stop };
            if hit { out.push(finish(np, t, stop, "stop")); } else { pos = Some(np); }
        }
        // 3. new points known at this close
        if t >= from + 4 && t >= 4 {
            let up = |i: usize| h[i] > h[i - 1] && l[i] > l[i - 1];
            let dn = |i: usize| h[i] < h[i - 1] && l[i] < l[i - 1];
            if up(t - 3) && up(t - 2) && dn(t - 1) && dn(t) { lg = Some(Setup { apex: h[t - 2], base: l[t], sig: t }); }
            if dn(t - 3) && dn(t - 2) && up(t - 1) && up(t) { sh = Some(Setup { apex: l[t - 2], base: h[t], sig: t }); }
        }
    }
    if let Some(q) = pos { let mut t = finish(q, to, c[to], "open"); t.open = true; out.push(t); }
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
    // bars 0..4: rising, rising, rising (bars 1 and 2 are the two printed rising bars), falling, falling: apex = high of bar 2, base = low of bar 4
    fn setup() -> Vec<(f64, f64, f64, f64)> {
        vec![(10., 11., 9., 10.), (11., 12., 10., 11.), (12., 14., 11., 13.), (13., 13.5, 10.5, 11.), (11., 12.5, 10., 11.)]
    }
    #[test]
    fn enters_one_tick_above_the_apex_and_stops_one_tick_below_the_base() {
        let mut v = setup();
        v.push((11., 14.5, 11., 14.)); // fills 14.01
        v.push((14., 14.2, 9.9, 10.)); // low 9.9 <= 9.99 stop
        let t = bars(&v);
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 14.01).abs() < 1e-9 && (t[0].exit_px - 9.99).abs() < 1e-9 && t[0].dir == 1.);
    }
    #[test]
    fn no_entry_when_the_base_leg_breaks_first() {
        let mut v = setup();
        v.push((11., 12., 9.5, 10.)); // base 10 broken
        v.push((10., 14.5, 9.8, 14.)); // apex pierced afterwards: the setup is dead
        assert!(bars(&v).is_empty());
    }
    #[test]
    fn gap_above_the_trigger_fills_at_the_open() {
        let mut v = setup();
        v.push((15., 16., 14.8, 15.5));
        let t = bars(&v);
        assert!((t[0].legs[0].px - 15.).abs() < 1e-9 && t[0].open);
    }
    /// Dumps the card's trades on one ticker of us_data.csv (MCART_CSV, MCART_T, MCART_DUMP) for authors/catalog-1214/k4/mcart_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("MCART_CSV"), std::env::var("MCART_T"), std::env::var("MCART_DUMP")) else { return };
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
