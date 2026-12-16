//! Samir Elias, 'Explosive Stock Trading Strategies' (Lovoc Group, 2011), Chapter 6 'Explosive Profits Trading Signal Price Bars' (printed pp.111-126):
//! primary / secondary bullish and bearish reversal-bar signals located by the ENV(10, 5) moving-average envelope and confirmed by Williams %R(14) at -50.
//! Book id `eesst`. Lane K2 (catalogue 15 Dec 2026, D013508). Reference authors/catalog-1214/K2/eesst_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "eesst";
const ID: &str = "eesst_signal_bars";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) Entries and exits ordered 'the next day' are made at that day's open (the book assumes 'an entry near the average of the trigger day's price range', which is only known after the day, so the card does not use it). (2) The stop is placed exactly at the reference day's low (long) or high (short) - the book says 'below' / 'above' with no distance - and is filled at that price, or at the open when the day opens beyond it. (3) Williams %R is computed with the formula as printed on p.113: (highest close over 14 days - close) / (highest high - lowest low) x -100. (4) 'The signal bar appears after the stock trades below the lower boundary and re-enters it' (secondary signal) is taken as: the previous bar closed below its own lower envelope boundary and the signal bar closes between the lower boundary and the SMA(10); mirrored for the upper boundary. The reversal bar uses the definition on p.112 ('closes at or above' the prior close for a bullish bar, 'at or below' for a bearish bar). A new primary signal in the direction already held is ignored; after a stop the card is flat until the next primary signal.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Signal price bars: ENV(10, 5) reversal bars with Williams %R(14), swing reversals", group: "Elias · Explosive Stock Trading Strategies", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|primary bullish bar (p.124): \"The stock trades below the prior day's low but closes above its close; the signal bar is either totally or partially below the lower Moving Average Envelope ENV(10, 5) boundary; the Williams %R reading corresponding to the signal day is below -50\" - enter long the next day, reversing any short; mirrored for the primary bearish bar (above the prior high, above the upper boundary, %R above -50)",
            "X|stop: \"A stop is set below the reference day's low. The reference day being the day prior to the price signal bar day\" (above the reference day's high for shorts)",
            "X|secondary bar (p.124-125): a reversal bar that re-enters the envelope after trading outside it and closes between the boundary and the middle curve is \"a next day exit from a short (long) position without entering a long (short) position\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("eesst_signal_bars", "Signal price bars", "reversal bar")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("len", "Envelope SMA length (printed 10)", 10., 5., 50., 1.), p("pct", "Envelope percent (printed 5)", 5., 1., 15., 0.5), p("wr", "Williams %R length (printed 14)", 14., 5., 50., 1.), p("lvl", "Williams %R level (printed -50)", -50., -90., -10., 5.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, pc, wn, lvl) = (g("len", 10.).round() as usize, g("pct", 5.) / 100., g("wr", 14.).round() as usize, g("lvl", -50.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let warm = n.max(wn) + 1;
    let sma = |t: usize| c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let wr = |t: usize| {
        let hc = c[t + 1 - wn..=t].iter().cloned().fold(f64::MIN, f64::max);
        let hh = h[t + 1 - wn..=t].iter().cloned().fold(f64::MIN, f64::max);
        let ll = l[t + 1 - wn..=t].iter().cloned().fold(f64::MAX, f64::min);
        (hc - c[t]) / (hh - ll) * -100.
    };
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64)> = None; // dir, entry bar, entry px, stop
    // pending order decided at the previous close: (enter dir or 0, stop, exit only)
    let mut pend: Option<(f64, f64)> = None; // (dir, stop); dir 0 = exit only
    let close_out = |pos: &mut Option<(f64, usize, f64, f64)>, out: &mut Vec<Trade>, t: usize, px: f64, why: &str| {
        if let Some((d, e, ep, _)) = pos.take() { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: e - 1, open: false, exits: vec![] }); }
    };
    for t in from.max(warm)..=to {
        if let Some((d, stop)) = pend.take() {
            match pos { Some((pd, ..)) if d == 0. || pd != d => close_out(&mut pos, &mut out, t, o[t], if d == 0. { "secondary signal bar" } else { "reversal" }), _ => {} }
            if d != 0. && pos.is_none() { pos = Some((d, t, o[t], stop)); }
        }
        if let Some((d, _, _, stop)) = pos {
            let hit = if d > 0. { l[t] <= stop } else { h[t] >= stop };
            if hit { let px = if d > 0. { stop.min(o[t]) } else { stop.max(o[t]) }; close_out(&mut pos, &mut out, t, px, "stop at the reference-day extreme"); }
        }
        if t == to { break; }
        let (m, wrt) = (sma(t), wr(t));
        let (up, lo) = (m * (1. + pc), m * (1. - pc));
        let bull = l[t] < l[t - 1] && c[t] >= c[t - 1];
        let bear = h[t] > h[t - 1] && c[t] <= c[t - 1];
        let prim_bull = bull && l[t] < lo && wrt < lvl;
        let prim_bear = bear && h[t] > up && wrt > lvl;
        let (mp, lp, upp) = (sma(t - 1), sma(t - 1) * (1. - pc), sma(t - 1) * (1. + pc));
        let _ = mp;
        let sec_bull = bull && !prim_bull && c[t - 1] < lp && c[t] >= lo && c[t] <= m;
        let sec_bear = bear && !prim_bear && c[t - 1] > upp && c[t] <= up && c[t] >= m;
        if prim_bull { if !matches!(pos, Some((1., ..))) { pend = Some((1., l[t - 1])); } }
        else if prim_bear { if !matches!(pos, Some((-1., ..))) { pend = Some((-1., h[t - 1])); } }
        else if sec_bull && matches!(pos, Some((-1., ..))) { pend = Some((0., 0.)); }
        else if sec_bear && matches!(pos, Some((1., ..))) { pend = Some((0., 0.)); }
    }
    if let Some((d, e, ep, _)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "eesst",
    label: "The chapter shows the signal price bars on US stocks (Momenta Pharmaceuticals, Chelsea Therapeutics); runs on actual stocks, indices and ETFs, US and India, are a declared application, not the author's test.",
    basis: "Samir Elias, Explosive Stock Trading Strategies (2011), Chapter 6 (printed pp.111-126): reversal-bar definition p.112, ENV(10, 5) and Williams %R(14) p.114-116, primary and secondary bullish and bearish signal bars pp.123-125, stop at the reference day's extreme.",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runs_and_trades_do_not_overlap() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
