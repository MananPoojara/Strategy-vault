//! David Bromley, "The Ten Golden Rules of the Winning Traders" (MODUS Trading 2006; D057588), pp.9-17 and 90-91: two rules the book states and walks through on dated British Pound futures prices.
//! (1) "his trading rules were simple - enter the market on a 20 day high and exit on a 10 day low" (p.9): "The first 20 day high occurs on 12th September, so you enter the market on the opening of the following market day, which is 15th September" (p.11); "On the 4th November, there was a 10 day low, so ... he would have left the market on the opening of 5th November" (p.13).
//! (2) the DMAC with 30 and 60 day averages: "the DMAC would have got you in the market on 1st October 2003 and out on 2nd April 2004" (p.17), defined pp.90-91 as a reversal of the position each time the short average crosses the long one.
//! Book id `bmtgr`. Lane K5 (16 Dec 2026). Two cards on the Norgate continuous British Pound (futures.rs CARDS_K5BT). The Bromley 60/120 DMAC with a 2 ATR stop of `bmsos` is a different parameter set and market.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "bmtgr";
pub const BRK: &str = "bmtgr_break20_10";
pub const DMAC: &str = "bmtgr_dmac30_60";
pub fn reviewed(id: &str) -> bool { id == BRK || id == DMAC }

const NOTE_BRK: &str = "[Printed system with dated examples; unverified] \"enter the market on a 20 day high and exit on a 10 day low\" (p.9); the fills are at the open of the next market day (pp.11, 13). Long only, as in every worked example. 4 unstated choices (R4 #339), each a labelled reading: (1) the 20-day high and 10-day low are of the daily closes (the book's chart plots closing prices) and the current close must exceed the highest or fall below the lowest of the previous 20 or 10 closes; (2) long only; (3) one position, no stop; (4) the Norgate continuous British Pound, no costs or roll adjustment beyond the back-adjustment. Printed dates against ours on the Norgate series: entry on 15 September 2003 (ours the same), exit \"5th November\" (ours 6 November), re-entry \"19th November\" (ours the same), exit \"27th February\" (ours 3 March 2004), next 20-day high \"1 April 2004\" (ours the same); the exits differ by a few days, so no match is claimed.";
const NOTE_DMAC: &str = "[Printed system with a dated example; unverified] DMAC: the short-period moving average of the close crossing the long-period one gives a signal \"to enter the market in the direction of the crossover ... the system is in the market all the time - reversing the direction of the trade every time a crossover takes place\" (pp.90-91), 30 and 60 day averages (p.17); the trade follows at the next day's open (p.91). 3 unstated choices (R4 #339), each a labelled reading: (1) simple moving averages of the close; (2) the first position is taken at the first crossover (no initial state), no stop, no costs; (3) the Norgate continuous British Pound. Printed dates: \"in the market on 1st October 2003 and out on 2nd April 2004\": ours crosses up at the 1 October 2003 close (entry at the 2 October open) and reverses at the 2 April 2004 open, so the printed dates agree to the signal day; the trade list beyond that is not printed, so no match is claimed.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id, name, dir, rules: &'static [&'static str], notes| StrategyDef { id, name, group: "Bromley Ten Golden Rules · British Pound", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        mk(BRK, "James: buy on a 20 day high, sell on a 10 day low (British Pound)", "Long", &[
            "E|\"enter the market on a 20 day high\" (p.9): \"The first 20 day high occurs on 12th September, so you enter the market on the opening of the following market day\" (p.11)",
            "X|\"exit on a 10 day low\" (p.9): \"On the 4th November, there was a 10 day low, so ... he would have left the market on the opening of 5th November\" (p.13)"], NOTE_BRK),
        mk(DMAC, "DMAC 30/60: stop and reverse at each crossover of the 30 and 60 day averages (British Pound)", "Long/Short", &[
            "E|\"When the short period moving average crosses over the long one, a signal is generated to enter the market in the direction of the crossover\" (p.90), 30 and 60 day averages (p.17)",
            "X|\"the system is in the market all the time - reversing the direction of the trade every time a crossover takes place\" (p.91)"], NOTE_DMAC),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("bmtgr", "Bromley Ten Golden Rules · British Pound", if id == BRK { "breakout" } else { "moving average crossover" })) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == BRK { Some(vec![
        ParamDef { key: "nin", label: "Entry: new high of the last N closes (printed 20)", def: 20., min: 5., max: 100., step: 1. },
        ParamDef { key: "nout", label: "Exit: new low of the last N closes (printed 10)", def: 10., min: 3., max: 50., step: 1. }]) }
    else if id == DMAC { Some(vec![
        ParamDef { key: "short", label: "Short moving average, days (printed 30)", def: 30., min: 2., max: 100., step: 1. },
        ParamDef { key: "long", label: "Long moving average, days (printed 60)", def: 60., min: 5., max: 250., step: 1. }]) }
    else { None }
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()]; let mut s = 0.;
    for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (o, c) = (&x.o, &x.c);
    let mut out = vec![];
    if id == BRK {
        let (ni, no) = (g("nin", 20.).round().max(2.) as usize, g("nout", 10.).round().max(2.) as usize);
        let mut pos: Option<(usize, f64)> = None;
        for i in ni.max(no)..to {
            match pos {
                None => { if c[i] > c[i - ni..i].iter().cloned().fold(f64::MIN, f64::max) { pos = Some((i + 1, o[i + 1])); } }
                Some((e, ep)) => {
                    if c[i] < c[i - no..i].iter().cloned().fold(f64::MAX, f64::min) {
                        if e >= from { out.push(mk(1., e, ep, "open", i + 1, o[i + 1], "10 day low", false, i)); }
                        pos = None;
                    }
                }
            }
        }
        if let Some((e, ep)) = pos { if e >= from && e <= to { out.push(mk(1., e, ep, "open", to, c[to], "open", true, e)); } }
    } else {
        let (ns, nl) = (g("short", 30.).round().max(1.) as usize, g("long", 60.).round().max(2.) as usize);
        let (ms, ml) = (sma(c, ns), sma(c, nl));
        let (mut prev, mut pos) = (0i8, None::<(f64, usize, f64)>);
        for i in 0..to {
            if !(ms[i].is_finite() && ml[i].is_finite()) { continue; }
            let st = if ms[i] > ml[i] { 1i8 } else if ms[i] < ml[i] { -1 } else { 0 };
            if st == 0 { continue; }
            if prev != 0 && st != prev {
                if let Some((d, e, ep)) = pos { if e >= from { out.push(mk(d, e, ep, "open", i + 1, o[i + 1], "crossover", false, i)); } }
                pos = Some((st as f64, i + 1, o[i + 1]));
            }
            prev = st;
        }
        if let Some((d, e, ep)) = pos { if e >= from && e <= to { out.push(mk(d, e, ep, "open", to, c[to], "open", true, e)); } }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows() -> Vec<Row> {
        let c: Vec<f64> = (0..900).map(|i| 100. + 20. * (i as f64 / 45.).sin() + 3. * (i as f64 / 3.3).cos()).collect();
        c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v + 0.1, high: v + 1., low: v - 1., close: v, volume: None }).collect()
    }
    #[test]
    fn breakout_and_dmac_trade() {
        let r = rows(); let x = Ctx::new(&r, &r, &[]);
        let a = run(BRK, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(a.len() > 5 && a.iter().all(|z| z.dir == 1. && (z.open || z.exit_i > z.legs[0].i)));
        let b = run(DMAC, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(b.len() > 5 && b.iter().any(|z| z.dir == 1.) && b.iter().any(|z| z.dir == -1.));
        assert!(run("bmtgr_x", &x, 0, 5, &Params::new()).is_none());
    }
}
