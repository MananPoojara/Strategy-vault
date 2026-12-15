//! Cecil Robles, 'The Forex Secret: Learn How to Combat the Ever-Shrinking Dollar' (e-book, Sniper FX; research share USB HDD 2/tRADING KNO-2/.../The Forex Secret),
//! Chapter 6 Trading Methods: the Contrarian (CCI) Trade, printed pp.110-111 (rules for trading long and short). Book id `frxsec`. Lane K1 (catalogue-1214, D053753).
//! Independent reference authors/conv-1123/K1/cat1214/frxsec_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "frxsec";
const ID: &str = "frxsec_cci";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (Ch.6 pp.110-111): CCI oscillator with a standard input of 20 on the daily and hourly charts; find the last time the CCI read above +100 before dropping back below it and mark its peak; when the CCI trades back above +100 and its value exceeds the prior reading, go long at market at the close of the candle; the stop is the low of that candle; when the position has moved in favour by the amount of the original stop, take profit on half and move the stop to breakeven; take profit on the rest when the position has moved two times the stop; the short side is the mirror (-100, the candle high). Not applied: the general rules (no entry after a 300+ pip one-candle move or a news spike, 4-hour/daily/weekly trend walls), which are judgement. Choices: (1) CCI = (typical price - 20-bar mean of typical price) / (0.015 x mean deviation) with typical price (H+L+C)/3 (the book gives only the input 20); (2) the signal is the first close of an excursion above +100 whose value exceeds the peak of the previous completed excursion, once per excursion (the text says 'trades back above +100 and its value exceeds the prior reading'); (3) only the daily chart is run (the book says daily and hourly); (4) a bar that reaches both the stop and a target is resolved as the stop first (the order inside a bar is unknown), and the half exit and the second stop move are checked from the bar after entry. Adaptation: Norgate continuous currency futures (the book trades spot forex pairs; R4 #340). UNVERIFIED: the book prints no result for this trade.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Contrarian CCI trade: CCI(20) back above +100 and above its prior peak, candle-low stop, half at 1R, rest at 2R", group: "Robles · The Forex Secret", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|CCI(20); mark the peak of the last excursion above +100 (below -100 for shorts) (p.110)",
            "E|When the CCI trades back above +100 and its value exceeds the prior reading, go long at the close of the candle; short mirror (p.110)",
            "X|Stop at the candle low (high); half off at 1 x the stop with the stop to breakeven; the rest at 2 x the stop (p.110-111)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("frxsec_cci", "Robles CCI trade", "momentum-peak CCI breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "CCI length (printed 20)", 20., 5., 60., 1.), p("level", "CCI level (printed 100)", 100., 50., 200., 10.), p("r2", "Final target in multiples of the stop (printed 2)", 2., 1., 4., 0.5)])
}

fn cci(h: &[f64], l: &[f64], c: &[f64], n: usize) -> Vec<f64> {
    let tp: Vec<f64> = (0..c.len()).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
    let mut out = vec![f64::NAN; c.len()];
    for i in n - 1..c.len() {
        let w = &tp[i + 1 - n..=i];
        let m = w.iter().sum::<f64>() / n as f64;
        let md = w.iter().map(|v| (v - m).abs()).sum::<f64>() / n as f64;
        out[i] = if md > 0. { (tp[i] - m) / (0.015 * md) } else { 0. };
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, lv, r2) = (g("n", 20.).round().max(2.) as usize, g("level", 100.), g("r2", 2.));
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let q = cci(h, l, c, n);
    let mut out = Vec::new();
    // excursion state per side: (in excursion, running peak, previous completed peak, signalled in this excursion)
    let mut up = (false, f64::MIN, f64::NAN, false);
    let mut dn = (false, f64::MAX, f64::NAN, false);
    // position: dir, entry bar, entry px, stop, risk, half taken (bar, px)
    let mut pos: Option<(f64, usize, f64, f64, f64, Option<(usize, f64)>)> = None;
    for i in 0..=to {
        if q[i].is_nan() { continue; }
        // manage the open position on bar i (entry bar excluded)
        if let Some((d, e, ep, stop, rk, half)) = pos {
            if i > e {
                let (t1, t2) = (ep + d * rk, ep + d * r2 * rk);
                let hit_stop = if d > 0. { l[i] <= stop } else { h[i] >= stop };
                if hit_stop {
                    let px = if d > 0. { stop.min(x.o[i]) } else { stop.max(x.o[i]) };
                    let mut t = mk(d, e, ep, "close", i, px, if half.is_some() { "stop at breakeven" } else { "stop" }, false, i);
                    if let Some((hi, hp)) = half { t.exits = vec![(hi, hp, 0.5), (i, px, 0.5)]; t.exit_px = 0.5 * hp + 0.5 * px; }
                    out.push(t); pos = None;
                } else {
                    let mut hf = half;
                    if hf.is_none() && (if d > 0. { h[i] >= t1 } else { l[i] <= t1 }) { hf = Some((i, t1)); }
                    let st = if hf.is_some() { ep } else { stop };
                    // the second target may also be reached on the same bar as the first
                    if hf.is_some() && (if d > 0. { h[i] >= t2 } else { l[i] <= t2 }) {
                        let (hi, hp) = hf.unwrap();
                        let mut t = mk(d, e, ep, "close", i, t2, "2R target", false, i);
                        t.exits = vec![(hi, hp, 0.5), (i, t2, 0.5)]; t.exit_px = 0.5 * hp + 0.5 * t2;
                        out.push(t); pos = None;
                    } else { pos = Some((d, e, ep, st, rk, hf)); }
                }
            }
        }
        // excursions and signals at the close of bar i
        let v = q[i];
        for side in [1.0f64, -1.0] {
            let st = if side > 0. { &mut up } else { &mut dn };
            let beyond = if side > 0. { v > lv } else { v < -lv };
            if beyond {
                if !st.0 { st.0 = true; st.3 = false; st.1 = if side > 0. { f64::MIN } else { f64::MAX }; }
                let exceeds = !st.2.is_nan() && (if side > 0. { v > st.2 } else { v < st.2 });
                if exceeds && !st.3 && pos.is_none() && i >= from && i < to {
                    let (stop, ep) = (if side > 0. { l[i] } else { h[i] }, c[i]);
                    let rk = (ep - stop).abs();
                    if rk > 0. { pos = Some((side, i, ep, stop, rk, None)); st.3 = true; }
                }
                st.1 = if side > 0. { st.1.max(v) } else { st.1.min(v) };
            } else if st.0 { st.0 = false; st.2 = st.1; }
        }
    }
    if let Some((d, e, ep, _, _, half)) = pos {
        let mut t = mk(d, e, ep, "close", to, c[to], "open", true, to);
        if let Some((hi, hp)) = half { t.exits = vec![(hi, hp, 0.5), (to, c[to], 0.5)]; t.exit_px = 0.5 * hp + 0.5 * c[to]; }
        out.push(t);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cci_of_a_constant_series_is_zero() {
        let v = vec![10.; 30];
        let q = cci(&v, &v, &v, 20);
        assert!(q[19..].iter().all(|x| *x == 0.));
    }
    #[test]
    fn cci_sign_follows_the_move() {
        let c: Vec<f64> = (0..30).map(|i| 10. + i as f64).collect();
        let q = cci(&c, &c, &c, 20);
        assert!(q[29] > 100.);
    }
}
