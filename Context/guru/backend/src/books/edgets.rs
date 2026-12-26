//! "The Edge Trading System" (rightangletrading.com ebook, research share copy D051225, EdgeSystem.pdf), the Edge divergence trade, pdf pp.10, 13, 19-23, 27, and its long-horizon long / flat version on daily ETF charts, pp.60-61.
//! "SHORT: 1. First price must make a double top or a higher high. 2. Second, we look for the MACD to make a lower high. 3. Third, we need the stochastic to make a lower high. 4. Now we need the candlestick to be red. Once we have all of those signals in the order above then and only then can we enter a sell order" (p.19), the long the mirror (p.21); Slow Stochastic length 6, slow K 5, slow D 2, %D only (p.10); MACD 4, 13, signal length 3, MACDAvg only (p.13); double tops and bottoms within 2-3% on daily charts (p.27); the daily or weekly ETF version goes long on a buy signal and to money market on the sell signal (pp.60-61).
//! Book id `edgets`. Lane K5 (17 Dec 2026). Daily bars. Independent reference authors/conv-1214/k5/edgets/edgets_ref.py (K7w harness).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "edgets";
pub const ID: &str = "edgets_divergence";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed rule, long / flat daily version; unverified] Indicators as printed: Slow Stochastic (length 6, slow K 5, slow D 2, %D only) and MACD (4, 13, signal 3, MACDAvg only). Buy signal: the price makes a lower low or a double bottom (the second low no more than 3% above the first), the MACDAvg makes a higher low, the stochastic %D makes a higher low (each read at the two price lows), and the candle is green (close above open); entered at the next open, long only. Sell signal: the mirror with highs (a higher high or a double top within 3%, a lower MACDAvg high, a lower %D high, a red candle), exiting the long at the next open; no short side (the book's long-horizon ETF version goes to money market, pp.60-61). 4 unstated choices (R4 #339), each a labelled reading: (1) a pivot is a low (high) below (above) the 3 bars on each side, so it is known 3 bars later, and the trigger is the first green (red) candle after the second pivot is confirmed (the book's 'first green candle after the peak', p.39; no maximum age, the pivot pair stays live until a newer pivot is confirmed); (2) the two pivots are at most 60 bars apart, the last two confirmed pivots; (3) the printed double top / bottom tolerance of 2-3% on daily charts is 3% (param tol); (4) fills at the next day's open. The Stochastic is the simple average of the raw %K over 5 bars and %D the 2-bar average of that; MACD uses exponential averages seeded with the first close and the MACDAvg its 3-bar exponential average. The intraday point stops and targets of the 1- and 3-minute index-future versions (p.59), the RSI power play and the triple divergence are not coded. For daily or weekly charts the book advises a stop: \"If you are trading daily or weekly charts I still advise using stop losses. Put it far enough away that you won't get stopped out of a good trade in a jerky market\" (p.59), and for the retirement funds \"Do remember to use a stop loss that you are comfortable with.\" (p.61). No distance is given, so no stop is coded: a long is closed only by the sell signal. The missing stop size is a fifth unstated detail beside the four labelled choices below. The book prints worked examples (SPY 4.5% and 14% in 13 days, DIA 8% and 32%) and no trade list, so no result is reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Edge divergence, long / flat: price lower low (double bottom) with a higher MACDAvg low and a higher stochastic %D low and a green candle buys, the mirror sells", group: "The Edge Trading System · divergence", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"First price must make a double top or a higher high. Second, we look for the MACD to make a lower high. Third, we need the stochastic to make a lower high\" (p.19), the long the mirror (p.21); double tops and bottoms within 2-3% on daily charts (p.27)",
            "E|\"Now we need the candlestick to be red. Once we have all of those signals in the order above then and only then can we enter\" (p.19); long: a green candle (p.21)",
            "X|the opposite signal (p.23); \"go long the ETF on a buy signal, sell to money market on the sell signal\" (pp.60-61)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Edge divergence", "Stochastic + MACD divergence")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "tol", label: "Double top / bottom tolerance, % (printed 2-3 on daily charts)", def: 3., min: 0., max: 10., step: 0.5 }])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> { let a = 2. / (n as f64 + 1.); let mut o = vec![0.; v.len()]; for i in 0..v.len() { o[i] = if i == 0 { v[0] } else { o[i - 1] + a * (v[i] - o[i - 1]) }; } o }
fn sma(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| if i + 1 >= n && v[i + 1 - n..=i].iter().all(|x| x.is_finite()) { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } else { f64::NAN }).collect() }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    if !p.iter().all(|(k, v)| schema.iter().any(|d| d.key == k && v.is_finite() && *v >= d.min && *v <= d.max)) { return None; }
    let tol = p.get("tol").copied().unwrap_or(3.) / 100.;
    const N: usize = 3; const W: usize = 60;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let fk: Vec<f64> = (0..n).map(|i| if i >= 5 { let (hh, ll) = (h[i - 5..=i].iter().cloned().fold(f64::MIN, f64::max), l[i - 5..=i].iter().cloned().fold(f64::MAX, f64::min)); if hh > ll { 100. * (c[i] - ll) / (hh - ll) } else { f64::NAN } } else { f64::NAN }).collect();
    let d = sma(&sma(&fk, 5), 2);
    let (e4, e13) = (ema(c, 4), ema(c, 13));
    let macd: Vec<f64> = (0..n).map(|i| e4[i] - e13[i]).collect();
    let mavg = ema(&macd, 3);
    let (mut lows, mut highs): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
    let (mut used_b, mut used_s) = (0usize, 0usize);
    let mut out = vec![];
    let mut pos: Option<Trade> = None;
    for i in 0..to {
        // pivots confirmed by the close of bar i (pivot at i - N)
        if i >= 2 * N {
            let q = i - N;
            if (q - N..q).chain(q + 1..=q + N).all(|k| l[q] < l[k]) { lows.push(q); }
            if (q - N..q).chain(q + 1..=q + N).all(|k| h[q] > h[k]) { highs.push(q); }
        }
        if i < from { continue; }
        let mut buy = false; let mut sell = false;
        if lows.len() >= 2 && i > *lows.last().unwrap() + N {
            let (p1, p2) = (lows[lows.len() - 2], lows[lows.len() - 1]);
            if p2 != used_b && p2 - p1 <= W && c[i] > o[i] && l[p2] <= l[p1] * (1. + tol) && mavg[p2] > mavg[p1] && d[p2] > d[p1] && d[p1].is_finite() { buy = true; }
        }
        if highs.len() >= 2 && i > *highs.last().unwrap() + N {
            let (p1, p2) = (highs[highs.len() - 2], highs[highs.len() - 1]);
            if p2 != used_s && p2 - p1 <= W && c[i] < o[i] && h[p2] >= h[p1] * (1. - tol) && mavg[p2] < mavg[p1] && d[p2] < d[p1] && d[p1].is_finite() { sell = true; }
        }
        if buy { used_b = *lows.last().unwrap(); }
        if sell { used_s = *highs.last().unwrap(); }
        if let Some(t) = pos.as_mut() { if sell { t.exit_i = i + 1; t.exit_px = o[i + 1]; t.signal_i = i; t.reason = "sell signal".into(); out.push(pos.take().unwrap()); } }
        else if buy { pos = Some(Trade { dir: 1., legs: vec![Leg { i: i + 1, px: o[i + 1], w: 1. }], exit_i: i + 1, exit_px: o[i + 1], reason: String::new(), entry_kind: "open", signal_i: i, open: false, exits: vec![] }); }
    }
    if let Some(mut t) = pos { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "edgets" && crate::books::edgets::reviewed(def.id),
    label: "The Edge Trading System states the divergence rule on index futures minute charts and a long / flat version on daily ETF charts (SPY, QQQ, MDY, DIA, IWM, XLE); this is the daily long / flat version, run on other indices, ETFs and stocks, US and India, as a declared application.",
    basis: "The Edge Trading System (rightangletrading.com), pp.10, 13, 19-23, 27 and 60-61: Slow Stochastic (6, 5, 2) and MACD (4, 13, 3) divergence against a lower low or double bottom (a higher high or double top) with a green (red) candle, long on a buy signal and flat on the sell signal.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn params_and_runs() {
        let c: Vec<f64> = (0..1500).map(|i| 100. + 12. * (i as f64 / 23.).sin() + 5. * (i as f64 / 7.1).cos() + 0.01 * i as f64).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v - 0.3 * ((i % 3) as f64 - 1.), high: v + 1.5, low: v - 1.5, close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|z| z.dir == 1. && z.legs[0].i <= z.exit_i));
        assert!(run("edgets_x", &x, 0, 5, &Params::new()).is_none());
        assert_eq!(params(ID).unwrap()[0].def, 3.);
    }
}
