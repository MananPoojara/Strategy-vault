//! José Luis Cárpatos, "Leones contra Gacelas: Manual Completo del Especulador" (Spanish; book id `leones`, catalogue row D049383), Part III Ch.5 section 5.1.2.2 "El triple cruce de la muerte"
//! (printed p.138-141): three exponential averages of 4, 18 and 40 periods bunch together, then all cross at about the same point; the signal is confirmed when price breaks and closes beyond the
//! nearest support (short) or resistance (long); hold until price crosses the 40-period average. Lane K6 (17 Dec 2026), HELD card (more than 4 labelled readings). Reference authors/conv-1214/K6/leones_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "leones";
const ID: &str = "leones_triple_cross";

const NOTE: &str = "[HELD: stated rule, complete in structure, but 6 labelled readings, more than the 4 allowed (R4 #468(a)); coded on the lead's 01:13 order that a complete rule is coded, linked or held-coded] Printed (p.138-139, translated): take the exponential averages of 4, 18 and 40 periods and wait until they come together at one point or are at least very close; when all cross at the same point or almost, and then confirm by breaking the nearest support or resistance, there is a triple cross of death up or down; the simple cross is not enough, the next support/resistance must break; once the signal is on, hold it until the price crosses the 40-period average, where we close (an enlarging stop). Readings: (1) 'very close' = the three averages within 1 percent of the close of each other; (2) 'all cross at about the same point' = the averages are in the order 4 below 18 below 40 (or the reverse) now and were not five bars ago, with a bunched bar among those five; (3) 'the nearest support or resistance' = the lowest low (highest high) of the 20 bars before the cross, broken by a close; (4) the confirmation must come within 10 bars of the cross, else the signal lapses, and it lapses if the 4-bar average crosses back through the 40-bar; (5) the exponential averages are seeded with the first close and use 2/(n+1); (6) entry at the close of the confirming bar, exit at the close of the first bar that closes across the 40-period average. Long and short are symmetric (the author finds it more effective down); one unit, no costs, no result is printed for the method beyond two chart examples (a stock February-October 2001, the Bund futures 23 October-2 November 2001).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Triple cross of death: 4/18/40 exponential averages bunch and cross, confirmed by a support/resistance break, exit at the 40 (HELD)", group: "Cárpatos · Leones contra Gacelas", session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #339 / #484): six counted labelled readings, more than four; the code and the independent reference are kept, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|\"Se trata de tomar tres medias exponenciales: la de 4, la de 18 y la de 40 periodos, y esperar a que se junten todas en un mismo punto ... si de repente todas las medias a la vez se cruzan en el mismo punto o casi en el mismo punto y a continuacion confirman rompiendo el soporte o resistencia mas proximo ... tenemos figura de triple cruce de la muerte\" (p.138).",
            "X|\"Una vez iniciada la senal recomiendo aguantarla hasta que la cotizacion cruza ... la media exponencial de 40, donde cerramos.\" (p.138)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("leones", "Cárpatos triple cross", "4/18/40 EMA cross, break, exit at the 40")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("bunch", "Averages within this percent of the close count as together (read as 1)", 1., 0.2, 3., 0.1),
        p("sr", "Bars before the cross for the nearest support or resistance (read as 20)", 20., 5., 60., 1.),
        p("wait", "Bars allowed for the confirming break (read as 10)", 10., 2., 30., 1.),
    ])
}

fn ema(c: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.); let mut v = Vec::with_capacity(c.len());
    for (i, &x) in c.iter().enumerate() { v.push(if i == 0 { x } else { a * x + (1. - a) * v[i - 1] }); }
    v
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (bunch, sr, wait) = (g("bunch", 1.) / 100., g("sr", 20.).round() as usize, g("wait", 10.).round() as usize);
    let n = to + 1; let c = &x.c[..n];
    let (e4, e18, e40) = (ema(c, 4), ema(c, 18), ema(c, 40));
    let order = |i: usize| -> i32 { if e4[i] < e18[i] && e18[i] < e40[i] { -1 } else if e4[i] > e18[i] && e18[i] > e40[i] { 1 } else { 0 } };
    let spread = |i: usize| -> f64 { let (a, b) = (e4[i].max(e18[i]).max(e40[i]), e4[i].min(e18[i]).min(e40[i])); (a - b) / c[i] };
    let mut out = Vec::new();
    let mut armed: Option<(i32, usize, f64)> = None; // (direction, cross bar, level to break)
    let mut i = from.max(60);
    while i < to {
        if armed.is_none() {
            let o = order(i);
            if o != 0 && order(i - 5) != o && (i - 5..=i).any(|k| spread(k) <= bunch) {
                let lo = i.saturating_sub(sr);
                let lvl = if o < 0 { x.l[lo..i].iter().cloned().fold(f64::MAX, f64::min) } else { x.h[lo..i].iter().cloned().fold(f64::MIN, f64::max) };
                armed = Some((o, i, lvl));
            }
            i += 1; continue;
        }
        let (d, ci, lvl) = armed.unwrap();
        let lapsed = i - ci > wait || (d < 0 && e4[i] > e40[i]) || (d > 0 && e4[i] < e40[i]);
        if lapsed { armed = None; continue; } // the same bar may arm a new cross
        let broke = if d < 0 { c[i] < lvl } else { c[i] > lvl };
        if broke {
            let mut ex: Option<usize> = None;
            for k in i + 1..=to { if (d < 0 && c[k] > e40[k]) || (d > 0 && c[k] < e40[k]) { ex = Some(k); break; } }
            let (xi, xp, why, open) = match ex { Some(k) => (k, c[k], "40-average cross", false), None => (to, c[to], "open", true) };
            out.push(Trade { dir: d as f64, legs: vec![Leg { i, px: c[i], w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
            armed = None; i = xi; continue;
        }
        i += 1;
    }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "Cárpatos's triple cross of death (Leones contra Gacelas, section 5.1.2.2) is stated for any market and time frame (a stock on daily bars, the Bund future on 30-minute bars); it runs on daily index, ETF and stock bars as a declared application, HELD with 6 labelled readings",
    basis: "Cárpatos, Leones contra Gacelas, section 5.1.2.2 p.138-141; HELD (6 readings, R4 #468(a)); UNVERIFIED (two chart examples only)",
};

#[cfg(test)]
mod withheld_tests { #[test] fn withheld_not_live() { assert!(matches!(super::catalogue()[0].status, crate::connors::Status::NotTestable(_))); } }
