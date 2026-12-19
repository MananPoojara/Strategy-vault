//! Tony Plummer, "Forecasting Financial Markets" (5th ed.; research share copy D012462), chapter 27 "The mechanics of success", pdf pp.411-413 and 419-420 (book pp.395-397): the hourly system.
//! "hourly bars; a 26-hour moving average of the hourly closing prices and the hourly equivalent of a 21-day moving average; MACD 13-hour and 34-hour with an 8-hour signal line. A position is opened when the MACD line breaks the signal line and one of the following supplementary signals occurs: ... the last price crosses the 26-hour moving average in the same direction as the momentum signal ... All (remaining) open positions should then be closed if either a pre-determined stop loss is triggered or if the MACD line breaks the signal line in the opposite direction to the trade." Reverse to the other side with the price against the 21-day average.
//! Book id `ptffm`. Lane K5 (19 Dec 2026), lead assignment D012462 (R4 #476, #381, #501). NIFTY 50 / NIFTYBANK futures minutes and SPY minutes as 60-minute bars. Independent reference authors/conv-1214/k5/ptffm/ptffm_ref.py.
use super::k4x::fut_bars;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ptffm";
pub const ID: &str = "ptffm_hourly_macd";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Declared adaptation, R4 #340 / #381 / #476 / #501 (a spot and futures system run on the NIFTY 50 and NIFTYBANK futures 1-minute series, unadjusted FUT1 across contract rolls, and on SPY 1-minute bars, as 60-minute bars from the session open); unverified] MACD line = EMA13 - EMA34 of the hourly close, signal = EMA8 of the MACD line, EMAs seeded with the first close, one continuous series across sessions. Entry: the MACD line crosses its signal line (long: up, short: down) and the close crosses the 26-bar simple average of the close in the same direction, the two events within param win (8) bars of each other with the MACD still on the right side of the signal, and the close on the right side of the 'hourly equivalent of the 21-day average' (21 x 7 = 147 bars); filled at the next bar's open. Exit: the MACD line crosses its signal line against the trade, filled at the next open, with a reversal at the same open when the opposite entry conditions are met. The pre-determined stop loss is not coded (no distance is printed, only a 10 percent capital limit). 4 unstated choices (R4 #339): (1) the MACD is built from exponential averages (the book prefers them, simple averages acceptable); (2) the two events (MACD cross, 26-hour average cross) may come in either order within 8 bars; (3) only the 26-hour average cross is used of the four supplementary signals (non-confirmation, pattern break-out and golden-ratio objective are judgements); (4) the 21-day average is 147 hourly bars and acts as a direction filter (close above it for longs, below for shorts), its slope not tested. Contract rolls: the NIFTY series is the unadjusted FUT1, so a position carried over a monthly roll books the roll gap, the gate row measures its effect. The book prints no result for the system.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Plummer hourly system: MACD(13, 34, 8) cross confirmed by the 26-hour average cross, filtered by the 21-day average, out on the opposite MACD cross (60-minute bars, NIFTY futures and SPY)", group: "Forecasting Financial Markets · Ch.27 hourly system", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|hourly bars; \"a 26-hour moving average of the hourly closing prices and the hourly equivalent of a 21-day moving average\"; MACD with 13-hour and 34-hour averages and an 8-hour signal line (p.395)",
            "E|\"A position is opened when the MACD line breaks the signal line and one of the following supplementary (or confirming) signals occurs ... the last price crosses the 26-hour moving average in the same direction as the momentum signal\" (p.396)",
            "X|\"All (remaining) open positions should then be closed if either a pre-determined stop loss is triggered or if the MACD line breaks the signal line in the opposite direction to the trade\" (p.397)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Plummer hourly MACD", "MACD 13 / 34 / 8 on 60-minute bars")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "win", label: "Bars within which the MACD cross and the 26-hour average cross must both occur", def: 8., min: 1., max: 20., step: 1. }])
}
fn ema(c: &[f64], n: f64) -> Vec<f64> { let a = 2. / (n + 1.); let mut o = Vec::with_capacity(c.len()); for (i, &v) in c.iter().enumerate() { o.push(if i == 0 { v } else { a * v + (1. - a) * o[i - 1] }); } o }
fn sma(c: &[f64], n: usize) -> Vec<f64> { let mut o = vec![f64::NAN; c.len()]; for i in n - 1..c.len() { o[i] = c[i + 1 - n..=i].iter().sum::<f64>() / n as f64; } o }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || to >= x.c.len() || from > to { return None; }
    let win = p.get("win").copied().filter(|v| v.is_finite() && *v >= 1.).unwrap_or(8.) as usize;
    let Some(fb) = fut_bars(x, from, to, 60) else { return Some(vec![]) };
    let n = fb.c.len();
    if n < 300 { return Some(vec![]); }
    let c = &fb.c;
    let (e13, e34) = (ema(c, 13.), ema(c, 34.));
    let macd: Vec<f64> = (0..n).map(|i| e13[i] - e34[i]).collect();
    let sig = ema(&macd, 8.);
    let (s26, s147) = (sma(c, 26), sma(c, 147));
    // last bar index of a cross up / down of the MACD over its signal, and of the close over the 26-bar average
    let (mut mu, mut md, mut pu, mut pd) = (usize::MAX, usize::MAX, usize::MAX, usize::MAX);
    let mut out: Vec<Trade> = vec![];
    let mut cur: Option<(f64, usize, f64)> = None;
    for i in 1..n - 1 {
        if macd[i - 1] <= sig[i - 1] && macd[i] > sig[i] { mu = i; }
        if macd[i - 1] >= sig[i - 1] && macd[i] < sig[i] { md = i; }
        if s26[i - 1].is_finite() && c[i - 1] <= s26[i - 1] && c[i] > s26[i] { pu = i; }
        if s26[i - 1].is_finite() && c[i - 1] >= s26[i - 1] && c[i] < s26[i] { pd = i; }
        if i < 150 { continue; }
        let near = |a: usize, b: usize| a != usize::MAX && b != usize::MAX && a.abs_diff(b) <= win;
        let long_in = macd[i] > sig[i] && near(mu, pu) && (mu == i || pu == i) && c[i] > s147[i];
        let short_in = macd[i] < sig[i] && near(md, pd) && (md == i || pd == i) && c[i] < s147[i];
        let exit_long = macd[i - 1] >= sig[i - 1] && macd[i] < sig[i];
        let exit_short = macd[i - 1] <= sig[i - 1] && macd[i] > sig[i];
        let j = i + 1;
        let fill = fb.o[j];
        match cur {
            Some((d, ei, ef)) if (d > 0. && exit_long) || (d < 0. && exit_short) => {
                out.push(crate::intraday::day_trade(d, fb.day[ei], ef, fb.day[j], fill, "opposite MACD cross", "open", false));
                cur = None;
                if d > 0. && short_in { cur = Some((-1., j, fill)); } else if d < 0. && long_in { cur = Some((1., j, fill)); }
            }
            None => { if long_in { cur = Some((1., j, fill)); } else if short_in { cur = Some((-1., j, fill)); } }
            _ => {}
        }
    }
    if let Some((d, ei, ef)) = cur { out.push(crate::intraday::day_trade(d, fb.day[ei], ef, fb.day[n - 1], c[n - 1], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![8.]);
        assert!(params("x").is_none());
        let e = ema(&[1., 2., 3.], 3.);
        assert!((e[1] - 1.5).abs() < 1e-12);
        let s = sma(&[1., 2., 3., 4.], 2);
        assert!(s[0].is_nan() && (s[3] - 3.5).abs() < 1e-12);
    }
}
