//! Ajan K K, "Beginner's Guide To AmiBroker AFL Programming", section 9.4 "A Back testing example" (pdf p.160-169). Book id `ajafl`. Source: research share
//! copy (text via booktext.py, D000528). The worked back test: buy when the MACD line crosses above its signal line while ADX is above 30 (default
//! MACD(12,26,9) and ADX(14)), sell at the close of the day the signal line crosses back above the MACD line; buy at the next open, sell at the signal
//! close; maximum loss stop 6%, profit target 10%, 12-bar stop, Nifty 50 shares 1 Jan 2015 - 31 Dec 2018, 4 positions of 25% each.
use crate::books::lg3k::tr;
use crate::connors::{dmi, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ajafl";
pub const ID: &str = "ajafl_macd_adx";
pub const BB: &str = "ajafl_bb_reentry";
pub const TP: &str = "ajafl_tp_cross";
const EX_NOTE: &str = "Book: a printed programming exercise; no market, test period or result is given, so nothing is compared (unverified). The market is our pick: the NIFTY 50 shares of the book's back test in section 9.4; index and ETF runs are a labelled adaptation.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "AFL back test example: MACD crosses its signal line while ADX is above 30, 6% stop, 10% target, 12-bar exit", group: "Section 9.4 · A back testing example", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: None,
        rules: &[
            "E|\"a good buy will be when the Macd line crosses the Signal line and at the same time the Adx is above 30\": Buy = Cross( MACD( ), SIGNAL( ) ) AND ADX( ) > 30; buy price Open, buy delay 1 (pdf p.160-163)",
            "X|\"The long position thus acquired will be closed when the Signal line crosses the Macd line\": Sell = Cross( SIGNAL( ), MACD( ) ); sell price Close, sell delay 0 (pdf p.160-164)",
            "X|\"Set the Maximum loss stop at 6%. Set the Profit target at 10%. Disable the trailing stop. Set the N-bar stop at 12 bars\" (pdf p.164)"],
        notes: "Book: a software tutorial's worked back test on the Nifty 50 shares, 01/01/2015-12/31/2018, four positions at 25% each, results shown only as an image (Fig. 9.6), so nothing is compared. Defaults are the printed settings (MACD 12,26,9 and ADX 14 'with its default values'). Declared choices (4): (1) the page prints ApplyStop with three arguments, so how a stop is checked is not stated; AmiBroker's manual lists 0 = checked and sold on the close, 1 = checked on high/low and sold at the stop price, 2 = checked on high/low and sold the next day, and states no default. The card uses 0, because the page's own settings sell on the same day's close at the close price (option exit_at_stop = 1 sells at the level, at the open on a gap; a bar reaching both counts as the loss stop). Both are tested on the bars after the entry bar; (2) the 12-bar stop closes the position at the close of the 12th bar after the entry bar; (3) the EMAs behind MACD start at the first close; (4) ADX is Wilder's 14-day ADX as the engine computes it. One position per stock follows from the printed ExRem; the four-position, 25% portfolio is not modelled (stated, not a pick)." },
        exercise(BB, "AFL exercise 9.1: close back above the lower Bollinger band, or a close 2% above the upper band", "Exercise 9.1 · Bollinger re-entry or breakout",
            &["E|Printed code: Buy = (Ref(Close,-1) < Ref(bottomBand,-1) AND Close > bottomBand) OR Close > 1.02*topBand, bands BBandBot/BBandTop(Close, 20, 2) (pdf p.170)",
              "X|\"Sell rules are exact reverse of the Buy rules\": Sell = (Ref(Close,-1) > Ref(topBand,-1) AND Close < topBand) OR Close < 0.98*bottomBand (pdf p.171)"],
            "3 declared choices: (1) buy at the next open, as in the book's back test; (2) sell at the sell signal's close, printed in the same back test as SellPrice = Close (not tradable exactly); (3) long only, one position. A position bought at the open can be sold at the same day's close (514 of 5,865 closed trades). The band's standard deviation divides by 20 (population), the platform default. The book's words say the current HIGH exceeds 2% above the top band, its printed code tests the CLOSE: the code is followed."),
        exercise(TP, "AFL revision exercise 11: 10-day EMA of the typical price crosses its own 3-day EMA", "Chapter 10 · Typical price cross-over",
            &["E|\"Initiate a buy signal when the 10 day exponential moving average line of the Typical Price crosses its own 3 period exponential moving average line\": Buy = Cross(EMA(Avg,10), EMA(EMA(Avg,10),3)) (pdf p.178-179)",
              "X|\"A sell signal is generated when the 3 period smoothed line crosses the 10 period moving average line\": Sell = Cross(emaSmoothed, emaLine) (pdf p.178-179)"],
            "3 declared choices: (1) buy at the next open, as in the book's back test; (2) sell at the sell signal's close, printed in the same back test as SellPrice = Close (not tradable exactly); (3) long only, one position. A position bought at the open can be sold at the same day's close (1,588 of 14,348 closed trades). EMAs have the AmiBroker built-in start, per a user comment on its function page: a simple average of the first values, so no cross comes before the 13th bar.")]
}
fn exercise(id: &'static str, name: &'static str, group: &'static str, rules: &'static [&'static str], choices: &'static str) -> StrategyDef {
    let notes: &'static str = Box::leak(format!("{EX_NOTE} {choices}").into_boxed_str());
    StrategyDef { id, name, group, session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: None, rules, notes }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some(("ajafl_macd_adx", "AFL back test example (Ajan K K)", "MACD cross with an ADX filter and percentage stops")),
        BB => Some(("ajafl_bb_reentry", "AFL Bollinger exercise (Ajan K K)", "Bollinger band re-entry or 2% breakout")),
        TP => Some(("ajafl_tp_cross", "AFL typical price cross-over (Ajan K K)", "EMA of the typical price against its own EMA")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        ID => Some(vec![p("adx", "ADX above", 30., 20., 40., 5.), p("stop", "Maximum loss stop, %", 6., 3., 10., 1.), p("target", "Profit target, %", 10., 5., 20., 5.), p("bars", "N-bar stop, bars", 12., 6., 24., 6.), p("exit_at_stop", "Stop and target: 0 = checked on the close, sold at the close; 1 = checked on high/low, sold at the level (at the open if it gaps through)", 0., 0., 1., 1.)]),
        BB | TP => Some(vec![]),
        _ => None,
    }
}

/// Buy / Sell arrays of the two printed exercise programs.
fn signals(id: &str, x: &Ctx) -> (Vec<bool>, Vec<bool>) {
    let c = &x.c;
    let n = c.len();
    let (mut buy, mut sell) = (vec![false; n], vec![false; n]);
    if id == BB {
        let band = |i: usize| {
            let w = &c[i - 19..=i];
            let m = w.iter().sum::<f64>() / 20.;
            let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt();
            (m - 2. * sd, m + 2. * sd)
        };
        // bar 19 has the first full band: the breakout clauses need only it, the re-entry clauses the one before too
        for i in 19..n {
            let (lo, up) = band(i);
            let prev = (i > 19).then(|| band(i - 1));
            buy[i] = prev.is_some_and(|(plo, _)| c[i - 1] < plo && c[i] > lo) || c[i] > 1.02 * up;
            sell[i] = prev.is_some_and(|(_, pup)| c[i - 1] > pup && c[i] < up) || c[i] < 0.98 * lo;
        }
    } else {
        let tp: Vec<f64> = (0..n).map(|i| (x.h[i] + x.l[i] + c[i]) / 3.).collect();
        // AmiBroker's built-in EMA start (per a user comment on its function page): a simple average of the first N values
        let a = ema_sma_start(&tp, 10, 0);
        let b = ema_sma_start(&a, 3, 9);
        for i in 12..n {
            buy[i] = a[i] > b[i] && a[i - 1] <= b[i - 1];
            sell[i] = b[i] > a[i] && b[i - 1] <= a[i - 1];
        }
    }
    (buy, sell)
}

fn run_exercise(id: &str, x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (buy, sell) = signals(id, x);
    let mut out = vec![];
    let mut pos: Option<(usize, f64)> = None;
    for i in from..=to {
        if let Some((ei, e)) = pos {
            if sell[i] { out.push(tr(1., ei, e, i, x.c[i], "Sell signal", "open", false)); pos = None; }
        } else if i < to && buy[i] {
            pos = Some((i + 1, x.o[i + 1]));
        }
    }
    if let Some((ei, e)) = pos { out.push(tr(1., ei, e, to, x.c[to], "open", "open", true)); }
    out
}

/// EMA of c[first..] that starts at bar first + n - 1 from the simple average of its first n values (NaN before).
fn ema_sma_start(c: &[f64], n: usize, first: usize) -> Vec<f64> {
    let (a, start) = (2. / (n as f64 + 1.), first + n - 1);
    let mut out = vec![f64::NAN; c.len()];
    if c.len() <= start { return out; }
    out[start] = c[first..=start].iter().sum::<f64>() / n as f64;
    for i in start + 1..c.len() { out[i] = a * c[i] + (1. - a) * out[i - 1]; }
    out
}

fn ema(c: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut out = vec![f64::NAN; c.len()];
    if c.is_empty() { return out; }
    out[0] = c[0];
    for i in 1..c.len() { out[i] = a * c[i] + (1. - a) * out[i - 1]; }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from > to || to >= x.c.len() { return None; }
    if id == BB || id == TP { return Some(run_exercise(id, x, from, to)); }
    if id != ID { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (adx_min, stop, target, nb) = (g("adx"), g("stop") / 100., g("target") / 100., g("bars").round() as usize);
    let c = &x.c;
    let (e12, e26) = (ema(c, 12), ema(c, 26));
    let macd: Vec<f64> = (0..c.len()).map(|i| e12[i] - e26[i]).collect();
    let sig = ema(&macd, 9);
    let adx = dmi(x.r, 14).1;
    let at_level = g("exit_at_stop") >= 0.5;
    let up = |i: usize| i >= 1 && macd[i] > sig[i] && macd[i - 1] <= sig[i - 1];
    let down = |i: usize| i >= 1 && sig[i] > macd[i] && sig[i - 1] <= macd[i - 1];
    let mut out = vec![];
    let mut pos: Option<(usize, f64)> = None;
    for i in from.max(1)..=to {
        if let Some((ei, e)) = pos {
            let (sl, tg) = (e * (1. - stop), e * (1. + target));
            let (low, high) = if at_level { (x.l[i], x.h[i]) } else { (c[i], c[i]) };
            let ex: Option<(f64, &str)> = if i > ei && low <= sl { Some((if at_level { x.o[i].min(sl) } else { c[i] }, "Maximum loss stop")) }
                else if i > ei && high >= tg { Some((if at_level { x.o[i].max(tg) } else { c[i] }, "Profit target")) }
                else if i >= ei + nb { Some((c[i], "N-bar stop")) }
                else if down(i) { Some((c[i], "Signal line crosses the MACD line")) } else { None };
            if let Some((px, why)) = ex { out.push(tr(1., ei, e, i, px, why, "open", false)); pos = None; }
            continue;
        }
        if i < to && up(i) && adx[i].is_finite() && adx[i] > adx_min { pos = Some((i + 1, x.o[i + 1])); }
    }
    if let Some((ei, e)) = pos { out.push(tr(1., ei, e, to, c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_sell_cross_is_the_first_day_the_signal_line_is_above() {
        let c: Vec<f64> = (0..120).map(|i| 100. + 10. * (i as f64 / 9.).sin()).collect();
        let r = rows(&c);
        let p = Params::from([("adx".to_string(), -1.), ("stop".to_string(), 1000.), ("target".to_string(), 1000.), ("bars".to_string(), 1000.)]);
        let t = run(ID, &Ctx::new(&r, &r, &[]), 0, 119, &p).unwrap();
        let m: Vec<f64> = ema(&c, 12).iter().zip(ema(&c, 26)).map(|(a, b)| a - b).collect();
        let s = ema(&m, 9);
        let closed: Vec<_> = t.iter().filter(|t| !t.open).collect();
        assert!(!closed.is_empty());
        for t in closed { assert_eq!(Some(t.exit_i), (t.legs[0].i..120).find(|&i| s[i] > m[i])); }
    }
    #[test]
    fn a_stop_is_checked_on_the_close_unless_exit_at_stop() {
        let c: Vec<f64> = (0..120).map(|i| 100. + 10. * (i as f64 / 9.).sin()).collect();
        let mut r = rows(&c);
        let p = |m: f64| Params::from([("adx".to_string(), -1.), ("target".to_string(), 1000.), ("bars".to_string(), 1000.), ("exit_at_stop".to_string(), m)]);
        let first = run(ID, &Ctx::new(&r, &r, &[]), 0, 119, &p(0.)).unwrap().remove(0);
        let (day, e) = (first.legs[0].i + 1, c[first.legs[0].i]);
        r[day].low = e * 0.9; // the low breaks the 6% stop, the close does not
        let t = |m: f64| run(ID, &Ctx::new(&r, &r, &[]), 0, 119, &p(m)).unwrap().remove(0);
        assert!(t(0.).exit_i > day);
        assert_eq!((t(1.).exit_i, t(1.).exit_px), (day, e * (1. - 0.06)));
    }
    #[test]
    fn defaults_are_the_printed_settings() {
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![30., 6., 10., 12., 0.]);
    }
    fn rows(close: &[f64]) -> Vec<crate::Row> {
        close.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: c, high: c, low: c, close: c, volume: Some(1.) }).collect()
    }
    fn arrays(id: &str, close: &[f64]) -> (Vec<usize>, Vec<usize>) {
        let r = rows(close);
        let (b, s) = signals(id, &Ctx::new(&r, &r, &[]));
        let at = |v: Vec<bool>| (0..v.len()).filter(|&i| v[i]).collect();
        (at(b), at(s))
    }
    #[test]
    fn re_entry_clause_and_its_sell_mirror() {
        let mut c = vec![100.; 20];
        c.extend([98., 99.9]); // below the lower band, then back above it
        assert_eq!(arrays(BB, &c).0, [21]);
        let mut c = vec![100.; 20];
        c.extend([101.5, 100.1]); // above the upper band (under 2%), then back inside
        assert_eq!(arrays(BB, &c).1, [21]);
    }
    #[test]
    fn breakout_counts_from_the_first_full_band_and_the_cross_never_from_the_seed() {
        let mut c = vec![100.; 19];
        c.push(110.);
        assert_eq!(arrays(BB, &c).0, [19]);
        let mut c = vec![100.; 20];
        c.extend([105., 95., 95.]);
        assert_eq!(arrays(TP, &c), (vec![20], vec![21]));
        let rising: Vec<f64> = (0..30).map(|i| 100. + i as f64).collect();
        assert_eq!(arrays(TP, &rising), (vec![], vec![]));
    }
    #[test]
    fn a_close_two_percent_over_the_top_band_buys_at_the_next_open() {
        let close = |i: usize| if i < 25 { 100. } else { 110. };
        let r: Vec<crate::Row> = (0..28).map(|i| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: close(i), high: close(i), low: close(i), close: close(i), volume: Some(1.) }).collect();
        let t = run(BB, &Ctx::new(&r, &r, &[]), 0, 27, &Params::default()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i), (1, 26));
    }
}
