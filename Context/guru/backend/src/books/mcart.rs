//! Bennett A. McDowell, 'The ART of Trading' (Wiley 2008; research share copy), ch.18 'Pyramid Trading Points (P and MP)' printed pp.97-104:
//! the Pyramid Trading Point (PTP) trade: enter one tick beyond the apex, initial stop one tick beyond the base leg. Book id `mcart`.
//! Lane K4 (catalogue-1214, D042971; lead spot check 15 Dec 2026 found the rule). Independent reference authors/catalog-1214/k4/mcart_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mcart";
const ID: &str = "mcart_pyramid_point";
const BRK: &str = "mcart_bracket_breakout";
const ONE: &str = "mcart_one_bar_reversal";
const TWO: &str = "mcart_two_bar_reversal";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book shows Pyramid Trading Points on QQQ daily, Nasdaq 100 E-mini 1-minute and other charts; here the printed bar rule runs on daily bars of actual stocks, ETFs and indices (US and NSE) with a one-cent tick (R4 #340).",
    basis: "Bennett A. McDowell, The ART of Trading ch.18 printed pp.97-104; independent check authors/catalog-1214/k4/mcart_ref.py; bracket and reversal cards ch.20 and ch.26, authors/catalog-1214/k1/mcart_ref2.py.",
};

const NOTE: &str = "[9 card-specific unstated choices: HELD (R4 #339 allows 4; the audit report counted 4 - MinScore filter, void condition, fills, position handling - the review count is nine)] The book prints (p.98-101): 'Bullish Pyramid Trading Point Trading Rules: Apex always points in the direction of the trend; Enter one-tick above the Apex; Initial Stop-Loss Exit one-tick below the Base-Leg'; bearish: one tick below the apex, stop one tick above the base leg; 'The minimum requirements of a bullish Pyramid Trading Point are two previous bars with higher highs and higher lows and the following two bars of lower highs and lower lows'; 'A trade exit signal is generated when prices reverse one tick past the base leg'. The book's software 'may pass on some even though they meet the minimum requirements' and separates primary from minor points; that selection is not printed. Unstated: (1) bar reading: two rising bars are bars each higher (high and low) than the bar before, the apex is the high (bearish: low) of the last rising (falling) bar and the base leg the low (high) of the second pullback bar; only the two-bar minimum pullback is modelled (the book's longer pullbacks, 'when prices pull back more than the minimum requirements you can draw the base leg', are not), and every point meeting the minimum is taken, with no primary / minor filter; (2) the entry is a stop order at apex + 1 tick working until the base leg is broken by a tick (a gap above fills at the open); (3) the exit is the stop one tick past the base leg (a gap through it fills at the open; a bar that fills the entry and reaches the stop is a stop-out), with no profit target; (4) an opposite point that fills while a trade is open closes it at that fill and reverses (stop-and-reverse; without it a trade would run until a stale base leg breaks). The nine choices in all: (1) apex = the last rising bar's high; (2) base leg = the second pullback bar's low; (3) the rising bars read bar by bar; (4) two-bar minimum pullback; (5) no primary / minor trend filter; (6) the stop entry works until the base leg breaks; (7) gap fills at the open and a same-bar stop-out; (8) no profit target; (9) stop-and-reverse on an opposite point. Daily bars and a tick of 0.01 are the data adaptation (R4 #340); on index levels near 20,000 the 0.01 tick is negligible.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pyramid Trading Point: stop entry one tick beyond the apex, stop one tick beyond the base leg", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #403, lead ruling REV-1216f): more than four unstated choices, nine in all: (1) apex = the last rising bar's high; (2) base leg = the second pullback bar's low; (3) the rising bars read bar by bar; (4) two-bar minimum pullback; (5) no primary / minor trend filter; (6) the stop entry works until the base leg breaks; (7) gap fills at the open and a same-bar stop-out; (8) no profit target; (9) stop-and-reverse on an opposite point. Code and reference (authors/catalog-1214/k4/mcart_ref.py, 0 mismatches) are kept."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The minimum requirements of a bullish Pyramid Trading Point are two previous bars with higher highs and higher lows and the following two bars of lower highs and lower lows\" (p.99-101); bearish is the mirror",
            "E|\"Enter one-tick above the Apex\" (bullish), \"Enter one-tick below the Apex\" (bearish) (p.98-99)",
            "X|\"Initial Stop-Loss Exit one-tick below the Base-Leg\" (bullish); \"one-tick above the Base-Leg\" (bearish); \"A trade exit signal is generated when prices reverse one tick past the base leg\" (p.98-99, 102)"],
        notes: NOTE, claim: None }
    ,
    StrategyDef { id: BRK, name: "Bracket breakout: stop orders one tick outside a sideways channel, stop at the other side", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Look for a consolidation with at least 20 price bars\"; \"place your long trade entry one tick above the upper consolidation band and your short trade entry one tick below the lower consolidation band\" (pp.169-170)",
            "X|\"Your initial stop loss is placed one tick under the lower band and adjusted upward as market activity warrants\" (p.175); bearish is the mirror",
            "X|\"An initial stop loss is set as on the base leg of the Pyramid Trading Point\" (p.170)"],
        notes: "[4 unstated choices: (1) the bracket is the high and low of the 20 bars before the last 20, the last 20 all inside them; (2) after the fill the stop follows the base leg of each new Pyramid Trading Point in the trade direction (two rising bars then two falling, bearish mirror), only in the favourable direction; (3) the two orders stay until one fills, and no new bracket is taken while a trade is open; (4) tick 0.01.] Nearest live card is the four-week reversal rule (cov_tc_4week_reversal): that one takes every new 20-day extreme and reverses at the other; this one needs 20 quiet bars first, keeps a stop at the other band and trails by Pyramid points. The optional exit on a close and the 3 percent scalping use of the channel are not coded.", claim: None },
    StrategyDef { id: ONE, name: "One-Bar Reversal: elongated bar on rising volume, stop entry one tick beyond it", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Elongated price bar. At least one third longer than the previous five bars\"; \"higher volume than the previous two price bars\" (p.122)",
            "E|\"Go long on the next bar if prices go one tick above\" the bullish signal bar; bearish: one tick below (pp.123-124)",
            "E|The signal is void if price goes beyond the other side of the signal bar first; a new reversal bar cancels the previous one (p.123)",
            "X|Stop one tick beyond the other side of the signal bar (p.124); \"move your initial stop loss up one tick under the first pullback\" once the trend makes a new high (p.125)"],
        notes: "[4 unstated choices: (1) a bullish signal bar closes above its open (bearish below); (2) the trend before it: the bar makes a lower low (bearish: higher high) than each of the previous five bars; (3) the trail: a pullback is two falling bars after two rising bars (mirror), and the stop moves one tick under it once price makes a new high above it; (4) no profit target: the trade ends at the stop or when an opposite reversal fills (stop and reverse).] \"At least one third longer than the previous five bars\" is read as at least 4/3 of the longest of the five ranges. The book says some reversals occur on bars that are not elongated and gives this one as the highest-probability form; only that form is coded. Variants not coded: 38 to 50 percent retracement exit (pp.171-176), 5/35 oscillator filter (pp.235-242), RSI(9) 80/20 confirmation (pp.257-258).", claim: None },
    StrategyDef { id: TWO, name: "Two-Bar Reversal: a bar against its reverse, stop entry one tick beyond the signal bar", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Go long on the next price bar if prices go one tick above the signal bar\", the second bar of the pair; bearish: one tick below (p.134)",
            "E|\"Signal is voided if prices on the next price bars go below the signal bar before going above it\" (p.134)",
            "X|\"Set your initial stop loss one tick under the low of the first price bar in the bullish ART Two-Bar Reversal pattern\" (p.134); bearish is the mirror",
            "X|\"Move your initial stop loss up one tick under the first pullback\" once the trend makes a new high (p.125)"],
        notes: "[4 unstated choices: (1) the pair as drawn (pp.133-134): the first bar closes below its open, the second closes above its open and above the first bar's open, without going below the first bar's low (bearish mirror); (2) the trend before it: the first bar makes a lower low (higher high) than each of the five bars before it; (3) the trail: a pullback is two falling bars after two rising bars (mirror), and the stop moves one tick under it once price makes a new high above it; (4) no profit target: the trade ends at the stop or when an opposite reversal fills.] No volume minimum (printed, p.133).", claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some(("mcart_pyramid_point", "Pyramid Trading Point", "bar pattern breakout")),
        BRK => Some(("mcart_bracket", "Bracket breakout", "channel breakout")),
        ONE | TWO => Some(("mcart_reversal", "ART reversal bar", "bar pattern breakout")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if ![ID, BRK, ONE, TWO].contains(&id) { return None; }
    Some(vec![ParamDef { key: "tick", label: "Tick (printed: one tick; 0.01)", def: 0.01, min: 0.0001, max: 1., step: 0.0001 }])
}

#[derive(Clone, Copy)]
struct Setup { apex: f64, base: f64, sig: usize }
struct Pos { dir: f64, e: usize, px: f64, stop: f64, sig: usize }

fn finish(p: Pos, k: usize, px: f64, why: &str) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: p.sig, open: false, exits: vec![] }
}

/// Two bars up then two bars down ending at t (dir 1), or the mirror (dir -1): (apex, base).
fn point(x: &Ctx, t: usize, dir: f64) -> Option<(f64, f64)> {
    let (h, l) = (&x.h, &x.l);
    let step = |i: usize, d: f64| if d > 0. { h[i] > h[i - 1] && l[i] > l[i - 1] } else { h[i] < h[i - 1] && l[i] < l[i - 1] };
    if t < 4 || !(step(t - 3, dir) && step(t - 2, dir) && step(t - 1, -dir) && step(t, -dir)) { return None; }
    Some(if dir > 0. { (h[t - 2], l[t]) } else { (l[t - 2], h[t]) })
}
fn ratchet(q: &mut Pos, base: f64, tick: f64) {
    q.stop = if q.dir > 0. { q.stop.max(base - tick) } else { q.stop.min(base + tick) };
}
/// Closes the open trade if this bar reaches its stop (a gap fills at the open).
fn stop_out(x: &Ctx, t: usize, pos: &mut Option<Pos>, out: &mut Vec<Trade>) {
    let Some(q) = pos.take() else { return };
    let hit = if q.dir > 0. { x.l[t] <= q.stop } else { x.h[t] >= q.stop };
    if !hit { *pos = Some(q); return; }
    let px = if q.dir > 0. { x.o[t].min(q.stop) } else { x.o[t].max(q.stop) };
    out.push(finish(q, t, px, "stop"));
}

fn bracket(x: &Ctx, from: usize, to: usize, tick: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let max = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::MAX, f64::min);
    let mut out = Vec::new();
    let mut pos: Option<Pos> = None;
    let mut band: Option<(f64, f64, usize)> = None;
    for t in from..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        stop_out(x, t, &mut pos, &mut out);
        if let Some((up, dn, sig)) = band {
            let (buy, sell) = (up + tick, dn - tick);
            let dir = if o[t] <= sell { -1. } else if h[t] >= buy { 1. } else if l[t] <= sell { -1. } else { 0. };
            if dir != 0. {
                let (px, stop) = if dir > 0. { (o[t].max(buy), sell) } else { (o[t].min(sell), buy) };
                band = None;
                let q = Pos { dir, e: t, px, stop, sig };
                if (dir > 0. && l[t] <= stop) || (dir < 0. && h[t] >= stop) { out.push(finish(q, t, stop, "stop")); } else { pos = Some(q); }
            }
        }
        if let Some(q) = pos.as_mut() {
            if t > q.e { if let Some((_, base)) = point(x, t, q.dir) { ratchet(q, base, tick); } }
        } else if band.is_none() && t >= from + 39 {
            let (up, dn) = (max(&h[t - 39..t - 19]), min(&l[t - 39..t - 19]));
            if max(&h[t - 19..=t]) <= up && min(&l[t - 19..=t]) >= dn { band = Some((up, dn, t)); }
        }
    }
    if let Some(q) = pos { let mut t = finish(q, to, c[to], "open"); t.open = true; out.push(t); }
    out
}

fn reversal(x: &Ctx, from: usize, to: usize, tick: f64, two: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let vol = |i: usize| x.r[i].volume.unwrap_or(f64::NAN);
    let mut out = Vec::new();
    let mut pos: Option<Pos> = None;
    let mut order: Option<(f64, f64, Setup)> = None; // direction, void price, levels (apex = entry side, base = stop side)
    let mut pull: Option<(f64, f64)> = None; // pullback waiting for a new extreme
    for t in from..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        stop_out(x, t, &mut pos, &mut out);
        if let Some((dir, void, s)) = order {
            let (trig, stop) = (s.apex + dir * tick, s.base - dir * tick);
            let dead = if dir > 0. { l[t] < void } else { h[t] > void };
            let stopped = if dir > 0. { l[t] <= stop } else { h[t] >= stop };
            if if dir > 0. { h[t] >= trig } else { l[t] <= trig } {
                order = None;
                if pos.as_ref().map_or(true, |q| q.dir != dir) {
                    let fill = if dir > 0. { o[t].max(trig) } else { o[t].min(trig) };
                    if let Some(q) = pos.take() { out.push(finish(q, t, fill, "opposite reversal")); }
                    let q = Pos { dir, e: t, px: fill, stop, sig: s.sig };
                    pull = None;
                    if stopped { out.push(finish(q, t, stop, "stop")); } else { pos = Some(q); }
                }
            } else if dead { order = None; }
        }
        if let Some(q) = pos.as_mut() {
            if let Some((apex, base)) = pull {
                if (q.dir > 0. && h[t] > apex) || (q.dir < 0. && l[t] < apex) { ratchet(q, base, tick); pull = None; }
            }
            if t > q.e { if let Some(p) = point(x, t, q.dir) { pull = Some(p); } }
        }
        let first = if two { 6 } else { 5 };
        if t < from + first || t < first { continue; }
        // the extreme bar: the signal bar itself (1B) or the bar before it (2B)
        let e = if two { t - 1 } else { t };
        if !two {
            let longest = (t - 5..t).map(|i| h[i] - l[i]).fold(0., f64::max);
            if !(h[t] - l[t] > 0. && h[t] - l[t] >= longest * 4. / 3. && vol(t) > vol(t - 1) && vol(t) > vol(t - 2)) { continue; }
        }
        for dir in [1., -1.] {
            let body = |i: usize| (c[i] - o[i]) * dir;
            let extreme = (e - 5..e).all(|i| if dir > 0. { l[e] < l[i] } else { h[e] > h[i] });
            let inside = if dir > 0. { l[t] >= l[e] } else { h[t] <= h[e] };
            let pair = !two || (body(e) < 0. && (c[t] - o[e]) * dir > 0. && inside);
            if body(t) > 0. && extreme && pair {
                let apex = if dir > 0. { h[t] } else { l[t] };
                let base = if dir > 0. { l[e] } else { h[e] };
                // void: one tick beyond the signal bar's other side
                let void = if dir > 0. { l[t] - tick / 2. } else { h[t] + tick / 2. };
                order = Some((dir, void, Setup { apex, base, sig: t }));
            }
        }
    }
    if let Some(q) = pos { let mut t = finish(q, to, c[to], "open"); t.open = true; out.push(t); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ![ID, BRK, ONE, TWO].contains(&id) { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let tick = p.get("tick").copied().unwrap_or(0.01);
    if id == BRK { return Some(bracket(x, from, to, tick)); }
    if id == ONE || id == TWO { return Some(reversal(x, from, to, tick, id == TWO)); }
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
    fn go(id: &str, v: &[(f64, f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("d{i:03}"), open: b.0, high: b.1, low: b.2, close: b.3, volume: Some(b.4) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(id, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn bracket_buys_above_the_band_after_twenty_quiet_bars() {
        let mut v = vec![(10., 11., 9., 10., 1.); 40];
        v.push((10., 12., 10., 11.5, 1.));
        let t = go(BRK, &v);
        assert!(t.len() == 1 && t[0].dir == 1. && (t[0].legs[0].px - 11.01).abs() < 1e-9 && t[0].open);
    }
    #[test]
    fn one_bar_reversal_buys_one_tick_above_an_elongated_low_bar() {
        let mut v = vec![(10., 10.5, 9.5, 10., 100.); 5];
        v.push((9., 10.6, 8.6, 10.4, 200.));
        v.push((10.4, 11., 10., 10.8, 100.));
        let t = go(ONE, &v);
        assert!(t.len() == 1 && (t[0].legs[0].px - 10.61).abs() < 1e-9 && t[0].open);
    }
    #[test]
    fn two_bar_reversal_stops_under_the_first_bar() {
        let mut v = vec![(10., 10.5, 9.5, 10., 1.); 5];
        v.push((10., 10.1, 8., 8.5, 1.));
        v.push((8.4, 10.3, 8.2, 10.2, 1.));
        v.push((10.2, 10.6, 10., 10.4, 1.));
        v.push((10.4, 10.5, 7.9, 8., 1.));
        let t = go(TWO, &v);
        assert!(t.len() == 1 && (t[0].legs[0].px - 10.31).abs() < 1e-9 && (t[0].exit_px - 7.99).abs() < 1e-9);
    }
    /// Dumps the card's trades on one ticker of us_data.csv (MCART_CSV, MCART_T, MCART_DUMP) for authors/catalog-1214/k4/mcart_ref.py.
    #[test]
    fn dump_real() {
        let id = std::env::var("MCART_ID").unwrap_or(ID.into());
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("MCART_CSV"), std::env::var("MCART_T"), std::env::var("MCART_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: c.get(6).and_then(|v| v.parse().ok()) });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(&id, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
