//! David M. Williams, "MQL for Traders: Learn to Build a MetaTrader Expert Advisor in One Day" (iexpertadvisor.com; book id `mqlis`, catalogue row D044845), "The Complete iStarter Expert
//! Advisor Code" (printed p.87-90): the one worked system, printed in full with defaults. Long: Ask above the 12-period EMA of the close and RSI(12) above 40, only when the last trade was a
//! sell or none; close the long when RSI(12) falls below 40. Short: Bid below the lowest low of the last 18 bars, only after a buy or none; close the short when Bid exceeds the highest of the
//! last 18 bars. Stop loss 50 points, take profit 50 points, one trade at a time. Lane K6 (17 Dec 2026). Reference authors/conv-1214/K6/mqlis_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mqlis";
const ID: &str = "mqlis_istarter";

const NOTE: &str = "[Printed executable code with defaults, a teaching template (the author builds it to show iMA, iRSI and iLowest and names no market or time frame; no result is printed, so there is no book number to compare, R4 #368); lead 01:13 order: a complete rule is coded; 4 counted unstated choices (R4 #339/#400)] Printed: buy when Ask is above the 12-period EMA of the close and RSI(12) is above 40 and the last trade was a sell (or there was none); sell when Bid is below the lowest low of the last 18 bars and the last trade was a buy (or none); close a buy when RSI(12) is below 40; close a sell when Bid is above the highest of the last 18 bars; stop loss 50 points and take profit 50 points; one trade at a time; the trailing stop and trading-hours options are off by default. Counted: (1) the chart: daily bars of an index, ETF or stock, the instrument being unnamed; (2) 50 points = 0.5 percent of the entry price (the book's 50 points are five pips on a currency pair near 1.10, about 0.45 percent) for both stop and target; (3) the tick tests are evaluated on closed bars and filled at the next open, the stop and target intrabar at their level (the open on a gap), the stop first when one bar touches both; (4) the printed code takes the highest-index bar's Low[] for the highest high, a slip, read as the High, and the 18 bars are the 18 completed bars before the signal bar (the code's shift 0 would include the current bar, which can never be broken). Labelled, not counted: EMA seeded with the first close, RSI Wilder-smoothed with a simple-average seed; the alternation rule uses the last closed trade of the card, whichever way it exited; one unit, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "iStarter Expert Advisor: long above the 12 EMA with RSI(12) above 40, short on an 18-bar low break, 50/50 point stop and target", group: "Williams · MQL for Traders", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|fnOpenBuyLogic: `if( (Ask > dMovingAvg) && (dRelativeStrength > 40.0) ) { if( (iLastTradeType == OP_SELL) || (iLastTradeType == -1) ) iTradeSignal = iOpenBuySignal; }` with iMA(12, MODE_EMA, PRICE_CLOSE) and iRSI(12); fnOpenSellLogic: `if( Bid < dLowestValue )` over iLowest(MODE_LOW, 18), only after a buy or none (printed p.89).",
            "F|RSI period: 12 in the complete listing (p.89, as run); the walkthrough prose says 14.",
            "X|fnCloseBuyLogic: RSI(12) < 40; fnCloseSellLogic: Bid above the highest of the last 18 bars; iStopLoss = 50 and iTakeProfit = 50 points (printed p.86-89).",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mqlis", "MQL for Traders iStarter", "EMA/RSI long, 18-bar low short")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("sl", "Stop loss, percent of the entry price (printed 50 points, read as 0.5)", 0.5, 0.1, 3., 0.1),
        p("tp", "Take profit, percent of the entry price (printed 50 points, read as 0.5)", 0.5, 0.1, 3., 0.1),
        p("ema", "EMA period (printed 12)", 12., 3., 60., 1.),
        p("rsi", "RSI period (printed 12)", 12., 3., 30., 1.),
        p("look", "Breakout look-back in bars (printed 18)", 18., 5., 60., 1.),
    ])
}

fn ema(c: &[f64], n: usize) -> Vec<f64> { let a = 2. / (n as f64 + 1.); let mut v = Vec::with_capacity(c.len()); for (i, &x) in c.iter().enumerate() { v.push(if i == 0 { x } else { a * x + (1. - a) * v[i - 1] }); } v }
fn rsi(c: &[f64], n: usize) -> Vec<f64> {
    let mut v = vec![f64::NAN; c.len()]; if c.len() <= n { return v; }
    let (mut ag, mut al) = (0.0, 0.0);
    for i in 1..=n { let d = c[i] - c[i - 1]; if d > 0. { ag += d } else { al -= d } }
    ag /= n as f64; al /= n as f64;
    v[n] = if al == 0. { 100. } else { 100. - 100. / (1. + ag / al) };
    for i in n + 1..c.len() { let d = c[i] - c[i - 1]; ag = (ag * (n as f64 - 1.) + d.max(0.)) / n as f64; al = (al * (n as f64 - 1.) + (-d).max(0.)) / n as f64; v[i] = if al == 0. { 100. } else { 100. - 100. / (1. + ag / al) }; }
    v
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (sl, tp, ne, nr, nl) = (g("sl", 0.5) / 100., g("tp", 0.5) / 100., g("ema", 12.).round() as usize, g("rsi", 12.).round() as usize, g("look", 18.).round() as usize);
    let n = to + 1; let (o, h, l, c) = (&x.o[..n], &x.h[..n], &x.l[..n], &x.c[..n]);
    let (em, rs) = (ema(c, ne), rsi(c, nr));
    let mut out = Vec::new(); let mut last = 0i32;
    let mut i = from.max(nl.max(nr) + 1);
    while i < to {
        let lo = l[i - nl..i].iter().cloned().fold(f64::MAX, f64::min); // the nl completed bars before bar i
        let d: i32 = if c[i] > em[i] && rs[i] > 40. && last <= 0 { 1 } else if c[i] < lo && last >= 0 { -1 } else { 0 };
        let _ = (lo, h);
        if d == 0 { i += 1; continue; }
        let j = i + 1; let e = o[j];
        let (sp, tpx) = if d > 0 { (e * (1. - sl), e * (1. + tp)) } else { (e * (1. + sl), e * (1. - tp)) };
        let mut exit: Option<(usize, f64, &str)> = None;
        for k in j..=to {
            // R4 #934: a target the open has passed fills at the open, before the stop
            if k > j && d as f64 * (o[k] - tpx) >= 0. { exit = Some((k, o[k], "target")); break; }
            let (sh, th) = if d > 0 { (l[k] <= sp, h[k] >= tpx) } else { (h[k] >= sp, l[k] <= tpx) };
            if sh { let gap = k > j && ((d > 0 && o[k] < sp) || (d < 0 && o[k] > sp)); exit = Some((k, if gap { o[k] } else { sp }, "stop")); break; }
            if th { exit = Some((k, tpx, "target")); break; }
            // signal exits at the close of bar k, filled at the next open
            if k < to {
                let sig = if d > 0 { rs[k] < 40. } else { c[k] > h[k - nl..k].iter().cloned().fold(f64::MIN, f64::max) };
                if sig { exit = Some((k + 1, o[k + 1], "signal")); break; }
            }
        }
        let (xi, xp, why, open) = match exit { Some((k, q, w)) => (k, q, w, false), None => (to, c[to], "open", true) };
        out.push(Trade { dir: d as f64, legs: vec![Leg { i: j, px: e, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: i, open, exits: vec![] });
        last = d; i = xi.max(i + 1);
    }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "Williams's iStarter Expert Advisor (MQL for Traders, printed code) names no market; it runs on daily index, ETF and stock bars as a declared application, the 50-point stop and target read as 0.5 percent",
    basis: "Williams, MQL for Traders, The Complete iStarter Expert Advisor Code printed p.87-90; a teaching template, UNVERIFIED (no results printed)",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_target_passed_at_the_open_fills_before_the_stop() {
        use crate::books::sdtcp::passed;
        let r = passed::rows(6000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        passed::check(&r, &t, |z| (z.legs[0].px * (1. + z.dir * 0.005), z.legs[0].px * (1. - z.dir * 0.005)));
    }
}
