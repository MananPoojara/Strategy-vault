//! Cornelius Luca, "Technical Analysis Applications in the Global Currency Markets" (2nd ed., Prentice Hall / Wiley), Chapter 7 Moving Averages, printed p.228 (pdf p.258): the envelope model
//! ("Upper band = MA x 1.02, Lower band = MA x .98; a selling signal occurs when the upper band is penetrated, a buying signal when the lower band is penetrated ... I suggest using 5 days")
//! and the high-low band ("two moving averages of similar duration based on the high and low prices ... A close above the upper band suggests a buying signal, and the lower band acts as your stop out
//! level. Conversely, a close below the lower band gives a selling signal, and the upper band should be used to stop yourself out"). Catalogue row D057696, audit report authors/audit-reads/reports/D057696.md.
//! Book id `lcgcm`. Lane K6 (19 Dec 2026). Independent check authors/conv-1214/K6/lcgcm_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lcgcm";
const ENV: &str = "lcgcm_envelope";
const HLB: &str = "lcgcm_hlband";

const NOTE_ENV: &str = "[Stated rule, no printed result + 3 card-specific unstated choices (R4 #339); UNVERIFIED] Printed (p.228): bands at the moving average x 1.02 and x 0.98, a selling signal when the upper band is penetrated and a buying signal when the lower band is penetrated, 5 days suggested for the average, a very short-term counter-trend signal. Choices: (1) penetrated = the close is strictly beyond the band; (2) the average includes the signal bar's close; (3) the book gives no exit, so the position is held until the opposite band is penetrated (stop and reverse; flat before the first signal). Filled at the signal bar's close (engine default, not counted, R4 #404). On the Norgate futures the 2 percent is taken on the raw (unadjusted) price level of the contract held, the average on the back-adjusted bars (R4 #423). Declared adaptation (R4 #340, #471): run on the Norgate daily currency futures (the book's market is spot currencies), back-adjusted bars, no costs. The book prints no results.";
const NOTE_HLB: &str = "[Stated rule, no printed result + 4 card-specific unstated choices (R4 #339); UNVERIFIED] Printed (p.228): two moving averages of the high and of the low of similar duration; a close above the upper band is a buying signal and the lower band is the stop-out level, a close below the lower band is a selling signal and the upper band the stop-out level. Choices: (1) the period is not stated: 20 days, the 20-day average the Donchian method of the same chapter uses; (2) the averages of the highs and of the lows include the signal bar; (3) a close is above or below a band only when strictly beyond it (a tie gives no signal); (4) the stop-out level crossed by a close is the opposite signal, so the card is always in after the first signal and stays in between the bands. Filled at the signal bar's close (engine default, not counted, R4 #404). Declared adaptation (R4 #340, #471): run on the Norgate daily currency futures, back-adjusted bars, no costs. The book prints no results.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id, name, notes, rules| StrategyDef { id, name, group: "Technical Analysis Applications in the Global Currency Markets \u{b7} Chapter 7", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes, claim: None, rules };
    vec![
        mk(ENV, "Luca envelope model: sell when the close penetrates the 5-day average + 2%, buy below it - 2%", NOTE_ENV, &[
            "E|\"Upper band = MA x 1.02, Lower band = MA x .98. A selling signal occurs when the upper band is penetrated. A buying signal occurs when the lower band is penetrated.\" (p.228)",
            "X|the book gives no exit: the opposite band penetrated closes and reverses; \"I suggest using 5 days - a business week - for your moving average\""]),
        mk(HLB, "Luca high-low band: close above the average of the highs buys, close below the average of the lows sells", NOTE_HLB, &[
            "E|\"A close above the upper band suggests a buying signal, and the lower band acts as your stop out level. Conversely, a close below the lower band gives a selling signal, and the upper band should be used to stop yourself out.\" (p.228)",
            "X|the band crossed on the other side stops the position and gives the opposite signal; the two averages are of the highs and of the lows"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ENV => Some((BOOK, "Luca envelope and high-low band", "Envelope, 5-day average +-2%")), HLB => Some((BOOK, "Luca envelope and high-low band", "High-low band, 20 days")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        ENV => Some(vec![p("n", "Moving average days (suggested: 5)", 5., 2., 100., 1.), p("pct", "Band width in percent (printed 2)", 2., 0.1, 20., 0.1)]),
        HLB => Some(vec![p("n", "Days of the two averages (not stated; default 20)", 20., 2., 100., 1.), p("shift", "Days the averages are moved forward (1 = Krausz HiLo activator with n = 3)", 0., 0., 5., 1.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ENV && id != HLB) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let n = g("n").round().max(2.) as usize;
    let pct = if id == ENV { g("pct") / 100. } else { 0. };
    let (h, l, c) = (&x.h, &x.l, &x.c);
    // R4 #1236 row 5075, default off: close against the averages of `shift` days before
    let sh = if id == HLB { g("shift").round().max(0.) as usize } else { 0 };
    let avg = |v: &[f64], i: usize| v[i + 1 - n..=i].iter().sum::<f64>() / n as f64;
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    let close = |out: &mut Vec<Trade>, d: f64, e: usize, i: usize, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i: i, exit_px: c[i], reason: if open { "open".into() } else { "reversed".into() }, entry_kind: "close", signal_i: i, open, exits: vec![] });
    for i in from.max(n - 1 + sh)..=to {
        let want = if id == ENV { let ma = avg(c, i); let w = pct * (ma - crate::fut1::offset(i)); // R4 #423: 2 percent of the raw price level of the contract held (offset 0 off Norgate)
            if c[i] > ma + w + 1e-12 { -1. } else if c[i] < ma - w - 1e-12 { 1. } else { 0. } }
            else if c[i] > avg(h, i - sh) + 1e-12 { 1. } else if c[i] < avg(l, i - sh) - 1e-12 { -1. } else { 0. };
        if want != 0. && cur.map_or(true, |t| t.0 != want) {
            if let Some((d, e)) = cur { close(&mut out, d, e, i, false); }
            cur = Some((want, i));
        }
    }
    if let Some((d, e)) = cur { if e < to { close(&mut out, d, e, to, true); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn envelope_and_band_signals_reverse() {
        let r = super::super::sctraub::tests::bars(800);
        let x = Ctx::new(&r, &r, &[]);
        for id in [ENV, HLB] {
            let mut pr = Params::new();
            if id == ENV { pr.insert("pct".into(), 0.5); }
            let t = run(id, &x, 0, r.len() - 1, &pr).unwrap();
            assert!(t.len() > 3, "{id}");
            for w in t.windows(2) { assert_eq!(w[0].exit_i, w[1].legs[0].i); assert_eq!(w[0].dir, -w[1].dir); }
        }
    }
}
