//! David Curran, "5 Indicators" (Forex Avenger Trading System, Old Tree Publishing), Bollinger Bands, "A Conservative Trade" (printed p.79, mirror p.78; bands 20 / 2 SD p.27, p.85):
//! a close outside the upper band signals a long, a buy stop one pip above the high of that candle, the protective and trailing stop a few pips below the 20-day average.
//! Book id `fxavbb`. Catalogue D044774, audit report authors/catalog-1214/audit-reads/reports/D044774.md. Lane K1 (19 Dec 2026). Independent check authors/catalog-1214/K1w/fxavbb_ref.py.
//! Daily bars on the Norgate currency futures only (pip = 0.0001 of the quote); the confirmations of the book (RSI, trend lines) are optional extras and are not coded.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fxavbb";
const ID: &str = "fxavbb_bb_breakout";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[4 counted unstated readings, one per item] (1) 'a few pips' below the 20-day average = 3 pips of 0.0001 of the quote (a parameter); (2) 'the bands widening' = the band width (4 standard deviations) is larger than the day before; (3) the buy stop (sell stop for shorts) one pip beyond the signal candle is valid for the next bar only, and the stop is tested from the bar after the entry bar (daily data cannot show whether the entry-day low came before the fill; measured on the five markets, 8 of 1,269 trades, 0.63 percent, reach the initial stop on the entry bar, under the 5 percent limit of R4 #175); (4) the trailing stop follows the 20-day average of the previous close minus (plus) the buffer, from the bar after the entry on (the entry bar's close counts, R4 #960), and never loosens. Bollinger bands 20 days, 2 standard deviations of the closes (population, p.27 and p.85); one position at a time; daily bars on the currency futures only (the book trades H1, H4 and daily charts, R4 #340 / #471). The book shows one worked chart (+13 pips, p.79) and no result table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bollinger breakout: buy stop above the high of a close outside the band, stop trailing a few pips under the 20-day average", group: "Forex Avenger · Bollinger bands",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"A close outside the upper band, candle (1), signals a potential long entry ... we immediately place a buy/stop order one pip above the high of candle (1)\" (p.79); the mirror for shorts (p.78)",
            "X|\"our protective stop is placed a few pips below the 20 SMA\" and \"a trailing stop can safely be placed a few pips below the 20 SMA\" (p.79)",
            "F|Bollinger bands 20 days, 2 standard deviations (p.27, p.85); the bands must be widening (p.79)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((ID, "Bollinger close-outside-band breakout", "buy stop above the signal candle, 20-day average trailing stop"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "buffer", label: "Pips under the 20-day average for the stop (printed: a few)", def: 3., min: 1., max: 10., step: 1. }])
}

fn trade(d: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e.saturating_sub(1), open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    // futures-only: a pip is 0.0001 of the quote (other contexts are not published, futures.rs rows)
    if crate::futures::ctx_market(x).is_none() { return Some(vec![]); }
    let buf = p.get("buffer").copied().unwrap_or(3.) * 0.0001;
    let pip = 0.0001;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let band = |t: usize| { let w = &c[t - 19..=t]; let m = w.iter().sum::<f64>() / 20.; let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt(); (m, sd) };
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64)> = None; // dir, entry bar, entry price, stop
    for t in from.max(21)..=to {
        if let Some((d, e, px, stop)) = pos {
            if t > e {
                let hit = if d > 0. { l[t] <= stop } else { h[t] >= stop };
                if hit { let xp = if d > 0. { o[t].min(stop) } else { o[t].max(stop) }; out.push(trade(d, e, px, t, xp, "trailing stop at the 20-day average", false)); pos = None; }
                else {
                    let (m, _) = band(t);
                    let ns = if d > 0. { m - buf } else { m + buf };
                    pos = Some((d, e, px, if d > 0. { stop.max(ns) } else { stop.min(ns) }));
                    continue;
                }
            } else { continue; }
        }
        // flat: the order placed after the close of t - 1 is valid on bar t
        let (m1, s1) = band(t - 1);
        let (_, s2) = band(t - 2);
        if s1 <= s2 { continue; } // the bands must be widening
        let (d, lvl) = if c[t - 1] > m1 + 2. * s1 { (1., h[t - 1] + pip) } else if c[t - 1] < m1 - 2. * s1 { (-1., l[t - 1] - pip) } else { continue };
        let hit = if d > 0. { h[t] >= lvl } else { l[t] <= lvl };
        if hit {
            let px = if d > 0. { o[t].max(lvl) } else { o[t].min(lvl) };
            // the entry bar's close already updates the trail (R4 #960)
            let (m, _) = band(t);
            let stop = if d > 0. { (m1 - buf).max(m - buf) } else { (m1 + buf).min(m + buf) };
            pos = Some((d, t, px, stop));
        }
    }
    if let Some((d, e, px, _)) = pos { out.push(trade(d, e, px, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entry_bar_close_updates_the_trail() {
        // 20 flat-ish closes, a breakout close, a fill bar that lifts the average, then a low between the two stops
        let mut r = super::super::sctraub::tests::bars(30);
        for (i, z) in r.iter_mut().enumerate() { let c = 1.0 + if i % 2 == 0 { 0.001 } else { -0.001 }; (z.open, z.high, z.low, z.close) = (c, c + 0.0005, c - 0.0005, c); z.ticker = "Euro FX (Norgate &6E)".into(); }
        let mut set = |i: usize, o: f64, h: f64, l: f64, c: f64| (r[i].open, r[i].high, r[i].low, r[i].close) = (o, h, l, c);
        set(22, 1.0, 1.03, 1.0, 1.03);
        set(23, 1.03, 1.06, 1.03, 1.06);
        set(24, 1.06, 1.06, 1.0031, 1.05);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 24, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (23, 24), "{t:?}");
        assert!(!t[0].open && t[0].exit_px > 1.0035, "stop still on the signal day's average: {:?}", t[0]);
    }
    #[test]
    fn breakout_pins_a_futures_trade_and_is_empty_elsewhere() {
        let mut r = super::super::sctraub::tests::bars(900);
        let plain = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &plain, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
        for z in r.iter_mut() { z.ticker = "Euro FX (Norgate &6E)".into(); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in t.iter() { assert!(z.exit_i >= z.legs[0].i); }
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        let f = &t[0]; let i = f.legs[0].i;
        assert!(f.legs[0].px >= x.o[i].min(x.h[i - 1] + 0.0001) - 1e-12 || f.dir < 0.); // a long fills at or above the buy stop or the gap open
        assert!(run("fxavbb_x", &x, 0, 5, &Params::new()).is_none());
    }
}
