//! Rick Bensignor (ed.), "New Thinking in Technical Analysis: Trading Models from the Masters" (Bloomberg Press 2000; book id `ntta`; catalogue row D043517; text layer read),
//! Chapter 1 "Swing Trading and Underlying Principles of Technical Analysis" (printed p.23-24, PDF p.53-54): the retracement model "The twenty-period exponential moving average
//! is greater than the forty-period moving average (trend filter). A five-period RSI pulls back below 40 (initial retracement). Buy above the highest high of the previous two bars
//! (trigger). Place a stop below the lowest low of the previous two days. Manage the trade by monitoring the price action as it approaches the most recent swing high"; Figure 1.12
//! shows "four buy setups and two sell setups". The author says it is "not intended to be a mechanical system by any means"; the declared readings below make it one.
//! Lane K6 (15 Dec 2026). Reference authors/conv-1214/K6/ntta_ref.py.
use crate::connors::{rsi, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ntta";
const ID: &str = "ntta_retrace";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book calls the model an example that is 'not intended to be a mechanical system' and prints no result, so nothing is compared (R4 #368); it is run on index series at one fixed unit. Printed: EMA(20) above the 40-period average, RSI(5) below 40, buy above the highest high of the previous two bars, stop below the lowest low of the previous two days. (1) Indicator conventions: the 40-period average is a simple average of closes, the EMA is seeded with the first close of the series (alpha 2/21), RSI is Wilder's. (2) The signal is read on a bar's close; the buy stop is good for the next bar only and fills at the trigger or at the open when the bar opens above it; the stop is the lowest low of the two bars before the entry bar, exits at that price (at the open on a gap below) and wins when the same bar also reaches the target. (3) 'Manage the trade as it approaches the most recent swing high' is read as a limit exit at the highest high of the 20 bars up to the signal bar (a setup whose target is not above the trigger is skipped). (4) The sell side, which Figure 1.12 shows, is the mirror: EMA(20) below the 40-period average, RSI(5) above 60, sell below the lowest low of the previous two bars, stop above their highest high, target the lowest low of the 20 bars. One position at a time; a position at the last bar is marked at that close; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bensignor retracement model: EMA20 > MA40, RSI(5) < 40, buy above the 2-bar high, stop under the 2-bar low", group: "New Thinking in Technical Analysis · Swing trading", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "F|\"The twenty-period exponential moving average is greater than the forty-period moving average. This will be the trend filter.\" (p.23)",
        "E|\"A five-period Relative Strength Index (RSI) pulls back below 40\"; \"Buy above the highest high of the previous two bars. This is the 'trigger'\" (p.23)",
        "X|\"Place a stop below the lowest low of the previous two days\"; manage the trade as it approaches the most recent swing high (p.23)",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ntta", "Retracement model", "Trend filter, RSI pullback, two-bar trigger")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("rsi_level", "RSI(5) pullback level (40; sells mirror at 100 - level)", 40., 20., 50., 1.), p("target_bars", "Swing-high look-back bars (20)", 20., 5., 60., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (lvl, tb) = (g("rsi_level", 40.), g("target_bars", 20.).max(2.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let ma40 = sma(c, 40);
    let mut ema = Vec::with_capacity(c.len());
    for (i, &v) in c.iter().enumerate() { ema.push(if i == 0 { v } else { v * (2. / 21.) + ema[i - 1] * (1. - 2. / 21.) }); }
    let r5 = rsi(c, 5);
    let mut out: Vec<Trade> = Vec::new();
    // open position: (entry bar, direction, entry price, stop, target)
    let mut pos: Option<(usize, f64, f64, f64, f64)> = None;
    let push = |out: &mut Vec<Trade>, q: (usize, f64, f64, f64, f64), t: usize, px: f64, why: &str, open: bool| out.push(Trade { dir: q.1, legs: vec![Leg { i: q.0, px: q.2, w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: q.0.saturating_sub(1), open, exits: vec![] });
    for t in from.max(41).max(tb + 2)..=to {
        if let Some(q) = pos {
            let (d, stop, tgt) = (q.1, q.3, q.4);
            let stopped = if d > 0. { l[t] <= stop } else { h[t] >= stop };
            let hit = if d > 0. { h[t] >= tgt } else { l[t] <= tgt };
            if stopped { let px = if d > 0. { o[t].min(stop) } else { o[t].max(stop) }; push(&mut out, q, t, px, "stop", false); pos = None; }
            else if hit { let px = if d > 0. { o[t].max(tgt) } else { o[t].min(tgt) }; push(&mut out, q, t, px, "target (swing high)", false); pos = None; }
            continue;
        }
        {
            let s = t - 1;
            let (hh2, ll2) = (h[s].max(h[s - 1]), l[s].min(l[s - 1]));
            let (hh, ll) = (h[s + 1 - tb..=s].iter().cloned().fold(f64::MIN, f64::max), l[s + 1 - tb..=s].iter().cloned().fold(f64::MAX, f64::min));
            if ema[s] > ma40[s] && r5[s] < lvl && hh > hh2 && h[t] >= hh2 && o[t].max(hh2) < hh {
                let e = o[t].max(hh2);
                let q = (t, 1., e, ll2, hh);
                if l[t] <= ll2 { push(&mut out, q, t, ll2.min(o[t]), "stop", false); } else if h[t] >= hh { push(&mut out, q, t, hh.max(o[t]), "target (swing high)", false); } else { pos = Some(q); }
            } else if ema[s] < ma40[s] && r5[s] > 100. - lvl && ll < ll2 && l[t] <= ll2 && o[t].min(ll2) > ll {
                let e = o[t].min(ll2);
                let q = (t, -1., e, hh2, ll);
                if h[t] >= hh2 { push(&mut out, q, t, hh2.max(o[t]), "stop", false); } else if l[t] <= ll { push(&mut out, q, t, ll.min(o[t]), "target (swing high)", false); } else { pos = Some(q); }
            }
        }
    }
    if let Some(q) = pos { push(&mut out, q, to, c[to], "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ntta_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
