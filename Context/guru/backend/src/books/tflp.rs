//! "Trend Following Manifesto: Long-Term Equity Anticipation Securities (LEAPS)", the LEAPS module of trendfollowing.com (catalogue row D072699; LEAPS_2.pdf pp.31-32, 38-47, 79-82 and LEAPS_1.pdf pp.29-30, 36-44). Book id `tflp`. The stock leg of the module: "Use all existing Turtle Rules when trading LEAPs. Entry and exit signals should be based on moves of the
//! underlying stock. If you enter using a 55-day high or low then look for the 55-day breakout" (pdf p.31); 2 percent risk with a 3 ATR stop, "Add unit at: Each ATR up", exit on the 20-day low made (LEAPS_1 pp.36-44). The LEAPS purchase itself needs option chains and is not run. Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tflp";
const ID: &str = "tflp_turtle55";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (LEAPS_2 pdf p.31-32, LEAPS_1 pdf pp.36-44): signals come from the underlying stock; the entry is the 55-day high (short: 55-day low); the position size is 2 percent of equity divided by 3 ATR (10-day ATR, rounded down); a unit is added each ATR up from the last entry; the stop is 3 ATR below the latest unit entry; the exit is the 20-day low made (short: the 20-day high) or the stop; the LEAP (a call when long, a put when short) is bought at the signal. Only the stock leg is run: the LEAPS contracts need option chains the vault does not hold, so the card shows what the underlying signals earn, not the LEAPS result (declared, R4 #340). Chosen: (1) at most 4 units (the Turtle default, the examples show 4 to 5 adds) and the 20-day exit channel of the LEAPS_1 examples (LEAPS_2 only says 'Turtle rules'); (2) the stop multiple 3 ATR and the add spacing 1 ATR of the LEAPS_1 examples (other examples use 2 or 5 and 0.5), the stop of every unit moved to the latest entry less 3 ATR; (3) ATR = Wilder's 10-day average true range, taken at the signal bar and held for the trade (the book does not say which smoothing); (4) fills: buy stops at the level (the open when gapped through), the exit and stop orders at their level or the gapped open, a stop checked before any add on the same bar, one position at a time and no re-entry on the exit bar. A unit's weight is 2 percent x price / (3 ATR) of equity (unrounded) capped at 1/(maximum units), so the position never exceeds 100 percent of equity (no leverage; the engine refuses more; declared); no costs. Sibling: covel cov_turtle_s2 (2N stop, 1/2 N adds). A bar that breaks both the 55-day high and low is taken long.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "LEAPS module Turtle stock leg: 55-day breakout, 2 percent / 3 ATR units, add each ATR, 3 ATR stop, 20-day exit", group: "Trend following LEAPS", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"If you enter using a 55-day high or low then look for the 55-day breakout on the price of the underlying stock\" (LEAPS_2 pdf p.31)",
            "A|2 percent risk over a 3 ATR stop (10-day ATR) sets the unit; \"Add unit at: Each ATR up\" (LEAPS_1 pdf pp.36, 44)",
            "X|The stop is 3 ATR below the latest unit entry; \"Exit: 20 day low\" (LEAPS_1 pdf pp.42-44)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("tflp", "Trend Following LEAPS module", "Turtle 55/20 stock leg with ATR units")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("en", "Entry breakout, days (book 55)", 55., 20., 100., 5.), p("ex", "Exit channel, days (LEAPS_1 examples 20)", 20., 10., 55., 5.), p("units", "Maximum units", 4., 1., 5., 1.), p("stop", "Stop, ATR below the latest entry", 3., 2., 5., 1.), p("add", "Add spacing, ATR", 1., 0.5, 1., 0.5)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (en, ex, units, stopm, addm) = (g("en", 55.).round() as usize, g("ex", 20.).round() as usize, g("units", 4.).round() as usize, g("stop", 3.), g("add", 1.));
    let n = to + 1;
    let tr = |i: usize| (x.h[i] - x.l[i]).max((x.h[i] - x.c[i - 1]).abs()).max((x.l[i] - x.c[i - 1]).abs());
    let mut atr = vec![f64::NAN; n];
    if n > 11 { atr[10] = (1..=10).map(tr).sum::<f64>() / 10.; for i in 11..n { atr[i] = (atr[i - 1] * 9. + tr(i)) / 10.; } }
    let hh = |i: usize, k: usize| x.h[i + 1 - k..=i].iter().cloned().fold(f64::MIN, f64::max);
    let ll = |i: usize, k: usize| x.l[i + 1 - k..=i].iter().cloned().fold(f64::MAX, f64::min);
    let mut out = Vec::new();
    let mut t = from.max(en.max(ex) + 2);
    while t <= to {
        let (hi, lo) = (hh(t - 1, en), ll(t - 1, en));
        let side = if x.h[t] >= hi { 1. } else if x.l[t] <= lo { -1. } else { t += 1; continue };
        if !atr[t - 1].is_finite() { t += 1; continue; }
        let nn = atr[t - 1];
        let w = |fill: f64| (0.02 * fill / (stopm * nn)).min(1. / units as f64);
        let ep = if side > 0. { x.o[t].max(hi) } else { x.o[t].min(lo) };
        let mut legs = vec![Leg { i: t, px: ep, w: w(ep) }];
        let mut last = ep;
        let mut done: Option<(usize, f64, &str)> = None;
        let mut j = t;
        while j <= to {
            let stop = last - side * stopm * nn;
            let chan = if side > 0. { ll(j - 1, ex) } else { hh(j - 1, ex) };
            let (lvl, why) = if side > 0. { if chan > stop { (chan, "20-day low") } else { (stop, "stop") } } else if chan < stop { (chan, "20-day high") } else { (stop, "stop") };
            let hit = if side > 0. { x.l[j] <= lvl } else { x.h[j] >= lvl };
            if hit { let px = if j == t { lvl } else if side > 0. { x.o[j].min(lvl) } else { x.o[j].max(lvl) }; done = Some((j, px, why)); break; }
            if j > t {
                while legs.len() < units && (if side > 0. { x.h[j] >= last + addm * nn } else { x.l[j] <= last - addm * nn }) {
                    let lvl = last + side * addm * nn;
                    let fill = if side > 0. { x.o[j].max(lvl) } else { x.o[j].min(lvl) };
                    legs.push(Leg { i: j, px: fill, w: w(fill) }); last = fill;
                }
            }
            j += 1;
        }
        let tr_ = match done {
            Some((jj, px, why)) => { t = jj + 1; Trade { dir: side, legs, exit_i: jj, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: jj, open: false, exits: vec![] } }
            None => { let tt = Trade { dir: side, legs, exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "stop", signal_i: to, open: true, exits: vec![] }; t = to + 1; tt }
        };
        out.push(tr_);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tflp_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| (t.dir == 1. || t.dir == -1.) && t.legs.len() <= 4));
    }
}
