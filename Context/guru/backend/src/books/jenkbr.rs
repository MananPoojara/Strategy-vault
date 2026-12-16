//! Michael S. Jenkins, "Basic Day Trading Techniques" (StockCyclesForecast.com 2007; book id `jenkbr`, catalogue row D042496), printed p.10-12 and the worked trades p.58-59:
//! "the breaking of the low of the high bar is a sell, and the breaking above the high of the low bar is a buy signal"; "most trades ... should be held until some sign of a
//! reversal is given"; the stop "at a minimum, the second bar back" ("they can break one, but not two"). Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/jenkbr_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jenkbr";
const ID: &str = "jenkbr_reversal_bars";

const NOTE: &str = "[Stated rule with worked trades + 4 counted unstated choices (#339/#400)] Jenkins prints the reversal rule and a two-bars-back stop as a rule of thumb that 'only works about 70% of the time at best' (that is the author's own estimate, not a tested result) and shows chart examples (S&P and stocks, p.10-12 and p.58-59, Figure labels 'Exceed high of lowest low = Buy', 'Exceed low of highest high = Sell', 'Cover, 2nd back'); no trade list or statistic is printed, so nothing is compared. The book says the method works on all time frames; daily bars are used here (declared). Counted choices: (1) which bar is the 'high bar' or 'low bar': the highest-high (lowest-low) bar since the last entry or exit, the signal fires on a later bar; (2) fills: the break is a stop order filled at the level, or at the open when the bar opens beyond it, and a sell signal while long exits and reverses at the same price; (3) the stop is the low (high for shorts) of the bar two back, trailed each bar, a stop-out leaves the position flat and a fresh reference window starts that bar, so 'Buy again, High exceeded Low's High' needs a new low bar first (option stop 0 = no stop, signals only); (4) intrabar order on a daily bar: the entry bar is not tested against the stop, and when a bar reaches both the sell level and the stop the higher level is hit first (a flat bar that reaches both the buy and the sell level takes the level nearer the open). Run on index price series at one fixed unit, no costs. The overlap fade (p.25-27), square-root levels, angles and moon cycles are not coded. The reference window restarts at every entry and exit, so the rule flips every few days (about one trade per 2.7 days on NIFTY 50: 2,887 trades in 30 years); that is the literal reading, not a tuned one. It also runs on the US indices and ETFs (admission index and ETF).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Jenkins reversal bars: break the low of the highest-high bar to sell, break the high of the lowest-low bar to buy, stop two bars back", group: "Basic Day Trading Techniques · Reversals and stops", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Our reversals can now be summarized as 'the breaking of the low of the high bar' is a sell, and 'the breaking above the high of the low bar' is a buy signal.\" (p.10)",
            "X|\"most trades that last 4 hours to 4 days should be held until some sign of a reversal is given\" (p.10); the stop \"at a minimum, the second bar back\" - \"they can break one, but not two\" (p.11)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jenkbr", "Jenkins reversal bars", "Break the low of the high bar, stop two bars back")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("stop", "Stop at the extreme of the bar this many bars back (printed: the second bar back; 0 = no stop)", 2., 0., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let back = p.get("stop").copied().unwrap_or(2.).round().max(0.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // direction, entry bar, entry price
    let mut k = from; // last entry or exit bar: the reference windows start here
    let (mut hh, mut ll) = (from, from);
    let push = |out: &mut Vec<Trade>, d: f64, e: usize, ep: f64, i: usize, xp: f64, why: &str, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: "limit", signal_i: i, open, exits: vec![] });
    for i in from + 1..=to {
        let sell_lvl = if hh < i { Some(l[hh]) } else { None }; // break below the low of the highest-high bar
        let buy_lvl = if ll < i { Some(h[ll]) } else { None };   // break above the high of the lowest-low bar
        let stopl = |d: f64| -> Option<f64> { if back == 0 || i < back { None } else if d > 0. { Some(l[i - back]) } else { Some(h[i - back]) } };
        let mut event: Option<(f64, &str)> = None; // fill price for the first event of the bar, with its kind
        match pos {
            Some((d, _, _)) if d > 0. => {
                let sl = sell_lvl.filter(|v| l[i] <= *v); let st = stopl(d).filter(|v| l[i] <= *v);
                match (sl, st) { (Some(a), Some(b)) => event = Some((a.max(b).min(o[i]), if a >= b { "sell" } else { "stop" })), (Some(a), None) => event = Some((a.min(o[i]), "sell")), (None, Some(b)) => event = Some((b.min(o[i]), "stop")), _ => {} }
            }
            Some((_, _, _)) => {
                let bl = buy_lvl.filter(|v| h[i] >= *v); let st = stopl(-1.).filter(|v| h[i] >= *v);
                match (bl, st) { (Some(a), Some(b)) => event = Some((a.min(b).max(o[i]), if a <= b { "buy" } else { "stop" })), (Some(a), None) => event = Some((a.max(o[i]), "buy")), (None, Some(b)) => event = Some((b.max(o[i]), "stop")), _ => {} }
            }
            None => {
                let s = sell_lvl.filter(|v| l[i] <= *v); let b = buy_lvl.filter(|v| h[i] >= *v);
                match (s, b) {
                    (Some(a), Some(bb)) => event = if (o[i] - a).abs() <= (bb - o[i]).abs() { Some((a.min(o[i]), "sell")) } else { Some((bb.max(o[i]), "buy")) },
                    (Some(a), None) => event = Some((a.min(o[i]), "sell")),
                    (None, Some(bb)) => event = Some((bb.max(o[i]), "buy")),
                    _ => {}
                }
            }
        }
        if let Some((px, kind)) = event {
            if let Some((d, e, ep)) = pos.take() { push(&mut out, d, e, ep, i, px, if kind == "stop" { "stop two bars back" } else { "reversal signal" }, false); }
            if kind != "stop" { pos = Some((if kind == "buy" { 1. } else { -1. }, i, px)); }
            k = i; hh = i; ll = i; continue;
        }
        if h[i] > h[hh] { hh = i; }
        if l[i] < l[ll] { ll = i; }
        let _ = k;
    }
    if let Some((d, e, ep)) = pos { push(&mut out, d, e, ep, to, c[to], "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trades_chain_on_reversals_and_stops_stay_inside_the_bar() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for q in &t {
            let i = q.exit_i;
            if !q.open { assert!(q.exit_px >= x.l[i] - 1e-9 && q.exit_px <= x.h[i] + 1e-9); }
            assert!(q.legs[0].i < i || q.open);
        }
        // a reversal exit is the next trade's entry at the same price
        for w in t.windows(2) { if w[0].exit_i == w[1].legs[0].i { assert_eq!(w[0].exit_px, w[1].legs[0].px); assert_eq!(w[0].dir, -w[1].dir); } }
    }
}
