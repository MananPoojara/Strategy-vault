//! Trend Following Manifesto, 'Alternative Entries' (trendfollowing.com / Trading University, 2004-06), pp.5-18 and the worked-example pages 22-51:
//! four trend-following entries with the lengths the guide prints for its examples (Valero, Ford, soybeans, crude, currency crosses): a 75-day Bollinger
//! band (+/-2 standard deviations) closed outside, a 75-day single moving average, the 50/75-day moving-average crossover and the 75-day highest high
//! with the 25-day low exit. Book id `tfmae`. Lane K2 (catalogue 15 Dec 2026, D072659). Reference authors/catalog-1214/K2/tfmae_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tfmae";
const IDS: [&str; 4] = ["tfmae_bb75", "tfmae_sma75", "tfmae_cross50_75", "tfmae_hh75_ll25"];

const NOTE_BB: &str = "[2 card-specific unstated choices (R4 #339)] (1) The guide offers 'a simple break' or 'a close' for every entry and says 'Stick to one approach' (p.16); it calls the close 'a higher degree of confidence', so this card enters and exits on the daily close, at that close (the guide gives no fill price). (2) The standard deviation of the Bollinger band is the population one (the guide only says 'standard deviation'). Not applied: the 2-ATR initial stop and pyramiding of the course manual (not part of this guide: p.4 and p.21 say the entries here exit 'after the stop was moved to breakeven'), so the exits shown are the guide's final exits.";
const NOTE_SMA: &str = "[1 card-specific unstated choice (R4 #339)] (1) The guide offers 'a simple break' or 'a close' for every entry and says 'Stick to one approach' (p.16); it calls the close 'a higher degree of confidence', so this card enters and exits on the daily close, at that close (the guide gives no fill price). Not applied: the 2-ATR initial stop and pyramiding of the course manual (not part of this guide: p.4 and p.21 say the entries here exit 'after the stop was moved to breakeven'), so the exits shown are the guide's final exits.";
const NOTE_CROSS: &str = "[1 card-specific unstated choice (R4 #339)] (1) The guide offers 'a simple break' or 'a close' for every entry and says 'Stick to one approach' (p.16); it calls the close 'a higher degree of confidence', so this card enters and exits on the daily close, at that close (the guide gives no fill price). Not applied: the 2-ATR initial stop and pyramiding of the course manual (not part of this guide: p.4 and p.21 say the entries here exit 'after the stop was moved to breakeven'), so the exits shown are the guide's final exits.";
const NOTE_HH: &str = "[2 card-specific unstated choices (R4 #339)] (1) The guide offers 'a simple break' or 'a close' for every entry and says 'Stick to one approach' (p.16); it calls the close 'a higher degree of confidence', so this card enters and exits on the daily close, at that close (the guide gives no fill price). (2) 'Highest high of the last x' is taken over the x bars before the signal bar, so today's own bar is not in the band. Not applied: the 2-ATR initial stop and pyramiding of the course manual (not part of this guide: p.4 and p.21 say the entries here exit 'after the stop was moved to breakeven'), so the exits shown are the guide's final exits.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, notes: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Trend Following Manifesto · Alternative Entries", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(IDS[0], "Bollinger band entry (75 days, +/-2 SD), exit at the midpoint", NOTE_BB, &[
            "E|\"If the market closes above the upper Bollinger Band then you enter a long position. If the market closes below the lower Bollinger Band then you enter a short position.\" (p.18); examples 'Bollinger Band - 75 day in length with a +2 upper standard deviation and a -2 standard deviation' (p.22)",
            "X|\"Typically traders use a move back to the Midpoint as an exit.\" (p.18)"]),
        d(IDS[1], "Single 75-day moving average entry and exit", NOTE_SMA, &[
            "E|\"Waiting until you have a close above the moving average offers another level of confidence\"; a close below it for shorts (pp.9-10); 'Single Moving Average Crossover - 75 days in length' (p.22)",
            "X|\"As Soybeans closed above the simple moving average ... you entered the market ... When the market broke below the average you exited the trade.\" (p.16)"]),
        d(IDS[2], "50-day / 75-day moving average crossover", NOTE_CROSS, &[
            "E|\"As the intermediate average crosses above the long term average you will enter the market\"; short when it crosses below (pp.11-12, p.17); 'Moving Average Crossover - 50 days for the fast moving average and 75 days for the slow moving average' (p.22)",
            "X|the counter crossover: \"you can switch to a counter crossover (the short term average crossing below the long term average)\" (p.21)"]),
        d(IDS[3], "75-day highest high entry, 25-day low exit", NOTE_HH, &[
            "E|\"As a market breaks the highest high of the last x timeframe then you enter the market\", the close above it being the more confident filter; shorts on the lowest low (pp.13-14); '75 day highest highs' (p.22)",
            "X|\"The first blue dot signals an entry into the market ... a 25 day low, the red dot, signaled a trade exit.\" (p.15)"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { "tfmae_bb75" => Some(("tfmae_bb", "Bollinger band entry", "band breakout")), "tfmae_sma75" => Some(("tfmae_sma", "Single moving average", "moving average")),
        "tfmae_cross50_75" => Some(("tfmae_cross", "Moving average crossover", "moving average crossover")), "tfmae_hh75_ll25" => Some(("tfmae_hh", "Highest high / lowest low", "channel breakout")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "tfmae_bb75" => Some(vec![p("len", "Band length (printed 75)", 75., 20., 200., 5.), p("sd", "Standard deviations (printed 2)", 2., 1., 4., 0.5)]),
        "tfmae_sma75" => Some(vec![p("len", "Moving average length (printed 75)", 75., 20., 200., 5.)]),
        "tfmae_cross50_75" => Some(vec![p("fast", "Fast average (printed 50)", 50., 10., 150., 5.), p("slow", "Slow average (printed 75)", 75., 20., 250., 5.)]),
        "tfmae_hh75_ll25" => Some(vec![p("entry", "Breakout length (printed 75)", 75., 20., 200., 5.), p("exit", "Exit length (printed 25)", 25., 5., 100., 5.)]),
        _ => None }
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    for i in n.saturating_sub(1)..v.len() { if i + 1 >= n { o[i] = v[i + 1 - n..=i].iter().sum::<f64>() / n as f64; } }
    o
}
fn sdev(v: &[f64], n: usize) -> Vec<f64> {
    let m = sma(v, n);
    let mut o = vec![f64::NAN; v.len()];
    for i in 0..v.len() { if m[i].is_finite() { o[i] = (v[i + 1 - n..=i].iter().map(|x| (x - m[i]).powi(2)).sum::<f64>() / n as f64).sqrt(); } }
    o
}
/// Highest of `v[t-n..t]` (the n bars before t).
fn hi_before(v: &[f64], t: usize, n: usize) -> f64 { v[t - n..t].iter().cloned().fold(f64::MIN, f64::max) }
fn lo_before(v: &[f64], t: usize, n: usize) -> f64 { v[t - n..t].iter().cloned().fold(f64::MAX, f64::min) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let c = &x.c;
    // per-card: warm-up, (enter dir at t or 0), (exit at t for the held dir), reversal on an opposite entry
    let (warm, lens): (usize, (usize, usize)) = match id {
        "tfmae_bb75" => ((g("len", 75.).round() as usize).saturating_sub(1), (g("len", 75.).round() as usize, 0)),
        "tfmae_sma75" => (g("len", 75.).round() as usize, (g("len", 75.).round() as usize, 0)),
        "tfmae_cross50_75" => (g("slow", 75.).round() as usize, (g("fast", 50.).round() as usize, g("slow", 75.).round() as usize)),
        _ => (g("entry", 75.).round().max(g("exit", 25.).round()) as usize, (g("entry", 75.).round() as usize, g("exit", 25.).round() as usize)),
    };
    let warm = warm.max(2);
    let (m1, m2, sd) = match id {
        "tfmae_bb75" => (sma(c, lens.0), Vec::new(), sdev(c, lens.0)),
        "tfmae_sma75" => (sma(c, lens.0), Vec::new(), Vec::new()),
        "tfmae_cross50_75" => (sma(c, lens.0), sma(c, lens.1), Vec::new()),
        _ => (Vec::new(), Vec::new(), Vec::new()),
    };
    let k = g("sd", 2.);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    let close = |cur: &mut Option<(f64, usize, f64)>, out: &mut Vec<Trade>, t: usize, why: &str| {
        if let Some((d, e, ep)) = cur.take() { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: e, open: false, exits: vec![] }); }
    };
    for t in from.max(warm)..=to {
        // exit rule for the held side, then entry (a reversal enters on the same bar)
        let (exit_now, enter): (bool, f64) = match id {
            "tfmae_bb75" => {
                let (up, dn, mid) = (m1[t] + k * sd[t], m1[t] - k * sd[t], m1[t]);
                let ex = match cur { Some((d, _, _)) if d > 0. => c[t] < mid, Some((d, _, _)) if d < 0. => c[t] > mid, _ => false };
                (ex, if c[t] > up { 1. } else if c[t] < dn { -1. } else { 0. })
            }
            "tfmae_sma75" => {
                let ex = match cur { Some((d, _, _)) if d > 0. => c[t] < m1[t], Some((d, _, _)) if d < 0. => c[t] > m1[t], _ => false };
                (ex, if c[t] > m1[t] { 1. } else if c[t] < m1[t] { -1. } else { 0. })
            }
            "tfmae_cross50_75" => {
                let (a, b) = (m1[t] - m2[t], m1[t - 1] - m2[t - 1]);
                let dir = if a > 0. && b <= 0. { 1. } else if a < 0. && b >= 0. { -1. } else { 0. };
                (cur.map_or(false, |(d, _, _)| dir == -d), dir)
            }
            _ => {
                let (ne, nx) = lens;
                let ex = match cur { Some((d, _, _)) if d > 0. => c[t] < lo_before(&x.l, t, nx), Some((d, _, _)) if d < 0. => c[t] > hi_before(&x.h, t, nx), _ => false };
                (ex, if c[t] > hi_before(&x.h, t, ne) { 1. } else if c[t] < lo_before(&x.l, t, ne) { -1. } else { 0. })
            }
        };
        if exit_now { close(&mut cur, &mut out, t, "exit rule"); }
        if cur.is_none() && enter != 0. { cur = Some((enter, t, c[t])); }
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "tfmae",
    label: "The guide shows these entries on US stocks (Valero, Ford), futures (soybeans, crude oil) and currency crosses; runs on actual indices, ETFs and stocks, US and India, are a declared application, not the author's test.",
    basis: "Trend Following Manifesto, Alternative Entries (trendfollowing.com / Trading University), pp.5-21: 75-day Bollinger band +/-2 SD with midpoint exit (p.18, p.22), single 75-day average (pp.9-10, p.16), 50/75 crossover (pp.11-12, p.17, p.21), 75-day highest high with 25-day low exit (pp.13-15).",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_cards_trade_and_alternate() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        for id in IDS { let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap(); assert!(!t.is_empty(), "{id}"); for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i, "{id}"); } }
    }
}
