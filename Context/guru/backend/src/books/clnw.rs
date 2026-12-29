//! Andreas F. Clenow, "Following the Trend: Diversified Managed Futures Trading" (Wiley 2013; book id `clnw`; catalogue row D000957; research share copy, text layer). Chapter 4 "Trend following
//! strategies" (printed p.53-55): the moving average crossover (10/100 days, always long or short, trades the day after a signal) and the breakout (buy the 50-day high close, short the 50-day
//! low close, long exit at the 25-day low close, short exit at the 25-day high close, trades the day after a signal). Position sizing, the ATR stop and the portfolio are not coded.
//! Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/clnw_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "clnw";
const MA: &str = "clnw_ma_cross";
const BO: &str = "clnw_breakout";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book runs these two systems on about 60 futures markets with ATR-based position sizing and a portfolio (Chapters 3-6); here one instrument is traded at one fixed unit on the daily index close (SPX, NIFTY 50, NIFTYBANK price indices), so the printed equity statistics are not reproduced (R4 #368) and the sizing, the optional 3-ATR trailing stop of the later section and the diversification are not coded. (1) Moving averages are simple averages of the daily close (10 and 100 days, 'fairly arbitrary values', p.53); a tie keeps the position. (2) 'Always trades the day after a signal' is read as a fill at the next day's open ('buy on Wednesday morning'), no slippage or commission. (3) 'Higher or equal to the highest close in the past 50 days' is read as a close at or above the highest close of the previous 50 days (the 25-day exit likewise at or below the lowest close of the previous 25 days); on a day that signals both a long exit and a short entry both happen at the next open. (4) For the moving-average cross the first position is taken at the first run bar from the standing relation of the averages (fast above slow long, below short), for the breakout when the first signal appears on or after the run start; a position held at the last bar is marked at that close.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id: &'static str, name: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Clenow · Following the Trend", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, rules, notes: NOTE, claim: None };
    vec![
        mk(MA, "Clenow moving average crossover: always long or short on the 10/100-day average cross", &[
            "E|\"If the faster-moving average is above the slower-moving average that means that the trend of the instrument is up ... let's use the fairly arbitrary values 10 for the fast-moving average and 100 for the slow\" (p.53)",
            "X|\"it will always be in the market ... As soon as we get a stop from the long strategy, we immediately open a short position and vice versa\"; \"always trades the day after a signal\" (p.54)",
        ]),
        mk(BO, "Clenow breakout: enter on the 50-day high or low close, exit on the 25-day low or high close", &[
            "E|\"if today's close is higher or equal to the highest close in the past 50 days, we buy tomorrow; if the close is below or equal to the lowest close for the past 50 days, we sell open tomorrow and go short\" (p.54)",
            "X|\"a long trade is sold when the close reaches the lowest point in 25 days and a short trade is covered when the price makes a 25-day high ... trades are always taken one day after the signal\" (p.54)",
        ]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { MA => Some(("clnw", "Clenow moving average crossover", "10/100-day average cross, always in")), BO => Some(("clnw", "Clenow breakout", "50-day entry, 25-day exit")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        MA => Some(vec![p("fast", "Fast average days (printed 10)", 10., 2., 100., 1.), p("slow", "Slow average days (printed 100)", 100., 10., 300., 5.), p("ma", "0 = simple averages; 1 = exponential (with fast 3, slow 10: the average cross of the MetaStock formula pack p.227-229)", 0., 0., 1., 1.)]),
        BO => Some(vec![p("entry", "Entry channel days (printed 50)", 50., 10., 200., 5.), p("exit", "Exit channel days (printed 25)", 25., 5., 100., 5.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != MA && id != BO) || from + 1 >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (o, c) = (&x.o, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    let fin = |out: &mut Vec<Trade>, e: usize, d: f64, xi: usize, xp: f64, why: &str, open: bool, sig: usize| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: o[e], w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: sig, open, exits: vec![] });
    let (a, b) = if id == MA { (g("fast", 10.).max(2.) as usize, g("slow", 100.).max(3.) as usize) } else { (g("entry", 50.).max(2.) as usize, g("exit", 25.).max(2.) as usize) };
    let first = if id == MA { b - 1 } else { a.max(b) };
    let exp = (id == MA && g("ma", 0.) >= 0.5).then(|| (super::msws::ema(c, a), super::msws::ema(c, b)));
    for t in from.max(first)..to {
        let (long_sig, short_sig, flat_long, flat_short);
        if id == MA {
            let (f, s) = match &exp {
                Some((f, s)) => (f[t], s[t]),
                None => (c[t + 1 - a..=t].iter().sum::<f64>() / a as f64, c[t + 1 - b..=t].iter().sum::<f64>() / b as f64),
            };
            long_sig = f > s; short_sig = f < s; flat_long = false; flat_short = false;
        } else {
            let hi = |n: usize| c[t - n..t].iter().cloned().fold(f64::MIN, f64::max);
            let lo = |n: usize| c[t - n..t].iter().cloned().fold(f64::MAX, f64::min);
            long_sig = c[t] >= hi(a); short_sig = c[t] <= lo(a); flat_long = c[t] <= lo(b); flat_short = c[t] >= hi(b);
        }
        if let Some((e, d)) = pos {
            let leave = if id == MA { (d > 0. && short_sig) || (d < 0. && long_sig) } else { (d > 0. && flat_long) || (d < 0. && flat_short) };
            if leave { fin(&mut out, e, d, t + 1, o[t + 1], "exit signal, next open", false, t); pos = None; }
        }
        if pos.is_none() {
            if long_sig { pos = Some((t + 1, 1.)); } else if short_sig { pos = Some((t + 1, -1.)); }
        }
    }
    if let Some((e, d)) = pos { if e <= to { fin(&mut out, e, d, to, c[to], "open", true, e - 1); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clnw_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for (id, ma) in [(MA, 0.), (MA, 1.), (BO, 0.)] {
            let t = run(id, &x, 0, r.len() - 1, &Params::from([("ma".to_string(), ma)])).unwrap();
            assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
        }
    }
}
