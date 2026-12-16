//! Laurent Bernut, "Algorithmic Short Selling with Python" (Packt, 2021). Book id `bsspy`. Source: research share
//! (text via booktext.py; chapter 5 "Regime Definition" book p.62-70, code listings regime_breakout, turtle_trader, regime_sma, regime_ema).
//! The regime is the position: +1 long, -1 short (breakout, SMA, EMA) or 0 flat (turtle: both the slow and fast breakout regimes agree).
//! regime_breakout: hl = 1 where High == rolling max(High, window), -1 where Low == rolling min(Low, window) (high first), forward-filled.
//! turtle_trader(slow 50, fast 20): 1 if slow == 1 and fast == 1, -1 if slow == -1 and fast == -1, else 0 ("entered on 50-day highs and closed on 20-day lows").
//! regime_sma/regime_ema(st 50, lt 200): sign(fast MA - slow MA); EMA is pandas ewm(span, min_periods = span) with its default adjust = True.
//! Not coded here: the floor/ceiling regime (p.75-114, swing detection with retest and distance tests) and the higher-high/higher-low method.
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::books::lg3k::tr;

pub const BOOK: &str = "bsspy";
const BO: &str = "bsspy_breakout";
const TURTLE: &str = "bsspy_turtle";
const SMA: &str = "bsspy_sma";
const EMA: &str = "bsspy_ema";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules: &'static [&'static str]| StrategyDef { id, name, group: "Ch.5 regime definition", session: 0, dir: "Both", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, claim: None,
        notes: "The book defines the regime in code and uses it as the long/short position; it prints no results for these cards (charts of Softbank only). Declared readings: the position is taken at the close of the bar on which the regime changes (the high or low that sets it is part of that bar), reversals close and reopen at that close, the first bar of the run opens the regime already in force at its close, and the turtle card is flat when the slow and fast regimes disagree." };
    vec![
        d(BO, "Range breakout regime: long on a new 252-day high, short on a new 252-day low", &[
            "F|\"If the price makes a new high over x number of periods, the regime is bullish. If the price makes a fresh low over x number of periods, the regime is bearish\" (p.62); popular durations 252, 100, 50 (p.63)",
            "E|regime_breakout: hl = 1 where High equals the rolling maximum of High over the window, -1 where Low equals the rolling minimum of Low, otherwise carried forward (p.63)",
            "X|the position follows the regime: a new low in a long regime reverses it to short, and the reverse (p.63)"]),
        d(TURTLE, "Turtle for dummies: long when the 50-day and 20-day breakout regimes are both bullish, short when both bearish, else flat", &[
            "F|\"the legendary Chicago Turtle Traders entered on 50-day highs and closed on 20-day lows\" (p.64); slow = 50 gives the direction, fast = 20 the trailing stop (p.66)",
            "E|turtle_trader: 1 if the slow regime == 1 and the fast regime == 1, -1 if both == -1, else 0 (p.65)",
            "X|flat when the fast regime disagrees with the slow one (p.65)"]),
        d(SMA, "SMA regime: long when the 50-day SMA is above the 200-day SMA, short when below", &[
            "F|\"When the faster moving average is above the slower one, the regime is bullish. When it is below the slower one, the regime is bearish\" (p.66)",
            "E|regime_sma: np.sign(sma_st - sma_lt), st = 50, lt = 200 (p.66)",
            "X|the position follows the sign; flat when the two averages are equal (p.66)"]),
        d(EMA, "EMA regime: long when the 50-day EMA is above the 200-day EMA, short when below", &[
            "F|\"There may be further refinements as to the type of moving averages from simple to exponential\" (p.66)",
            "E|regime_ema: np.sign(ema_st - ema_lt), pandas ewm(span, min_periods = span), st = 50, lt = 200 (p.66)",
            "X|the position follows the sign; flat when the two averages are equal (p.66)"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    matches!(id, BO | TURTLE | SMA | EMA).then_some(("bsspy_regime", "Regime as position (Bernut)", "Breakout, turtle and moving-average regimes"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        BO => Some(vec![p("window", "Breakout window", 252., 20., 300., 1.)]),
        TURTLE => Some(vec![p("slow", "Slow window", 50., 20., 300., 1.), p("fast", "Fast window", 20., 5., 100., 1.)]),
        SMA | EMA => Some(vec![p("st", "Short MA", 50., 5., 100., 1.), p("lt", "Long MA", 200., 20., 300., 1.)]),
        _ => None,
    }
}

fn roll_max(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().cloned().fold(f64::NEG_INFINITY, f64::max) }).collect() }
fn roll_min(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().cloned().fold(f64::INFINITY, f64::min) }).collect() }
/// regime_breakout: 1 / -1 / NaN (before the first signal), forward-filled.
fn regime_breakout(h: &[f64], l: &[f64], w: usize) -> Vec<f64> {
    let (mx, mn) = (roll_max(h, w), roll_min(l, w));
    let mut out = vec![f64::NAN; h.len()];
    let mut last = f64::NAN;
    for i in 0..h.len() { if h[i] == mx[i] { last = 1.; } else if l[i] == mn[i] { last = -1.; } out[i] = last; }
    out
}
/// pandas ewm(span, min_periods = span, adjust = True).mean()
fn ewm(c: &[f64], span: usize) -> Vec<f64> {
    let a = 2. / (span as f64 + 1.);
    let (mut num, mut den) = (0., 0.);
    c.iter().enumerate().map(|(i, &v)| { num = v + (1. - a) * num; den = 1. + (1. - a) * den; if i + 1 < span { f64::NAN } else { num / den } }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.c.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def).round().max(2.) as usize;
    let n = x.c.len();
    let pos: Vec<f64> = match id {
        BO => regime_breakout(&x.h, &x.l, g("window")).iter().map(|v| if v.is_nan() { 0. } else { *v }).collect(),
        TURTLE => {
            let (s, f) = (regime_breakout(&x.h, &x.l, g("slow")), regime_breakout(&x.h, &x.l, g("fast")));
            (0..n).map(|i| if s[i] == 1. && f[i] == 1. { 1. } else if s[i] == -1. && f[i] == -1. { -1. } else { 0. }).collect()
        }
        SMA => { let (a, b) = (sma(&x.c, g("st")), sma(&x.c, g("lt"))); (0..n).map(|i| if a[i].is_nan() || b[i].is_nan() { 0. } else if a[i] > b[i] { 1. } else if a[i] < b[i] { -1. } else { 0. }).collect() }
        _ => { let (a, b) = (ewm(&x.c, g("st")), ewm(&x.c, g("lt"))); (0..n).map(|i| if a[i].is_nan() || b[i].is_nan() { 0. } else if a[i] > b[i] { 1. } else if a[i] < b[i] { -1. } else { 0. }).collect() }
    };
    let mut out = vec![];
    let (mut cur, mut ei, mut epx) = (0., 0usize, 0.);
    for i in from..=to {
        if pos[i] != cur {
            if cur != 0. { out.push(tr(cur, ei, epx, i, x.c[i], "Regime change", "close", false)); }
            cur = pos[i]; ei = i; epx = x.c[i];
        }
    }
    if cur != 0. { out.push(tr(cur, ei, epx, to, x.c[to], "open", "close", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn breakout_regime_flips_on_new_extremes_and_carries_forward() {
        let h = [1., 2., 3., 2.5, 2.4, 2.3];
        let l = [0.5, 1., 2., 1.5, 1.6, 0.2];
        let r = regime_breakout(&h, &l, 3);
        assert!(r[0].is_nan() && r[1].is_nan());
        assert_eq!((r[2], r[3], r[4], r[5]), (1., 1., 1., -1.));
    }
    #[test]
    fn ewm_adjust_true_matches_pandas() {
        let e = ewm(&[1., 2., 3.], 2);   // alpha = 2/3: (3 + 1/3*(2 + 1/3*1)) / (1 + 1/3 + 1/9)
        assert!((e[2] - (3. + 2. / 3. + 1. / 9.) / (1. + 1. / 3. + 1. / 9.)).abs() < 1e-12);
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "Bernut shows these regime definitions on one stock chart (Softbank, 9984.T) and applies them to any market; runs on indices, ETFs and stocks, US and India, are a declared application with the book's windows (252; 50/20; 50/200); UNVERIFIED",
    basis: "Laurent Bernut, Algorithmic Short Selling with Python (2021), ch.5 Regime Definition (p.62-70).",
};
