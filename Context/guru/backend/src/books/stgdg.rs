//! SwingTraderGuide.com (Kevin Brown), "The Definitive Guide to Swing Trading Stocks" Rev 4.0 (2003-2007).
//! stgdg_checklist is catalogue only; stgdg_swing (K3, 14 Dec 2026, row D037955) codes the printed 10/20 trend + ROC(2) pullback + 3 % stop + Swing Trade Level target (p.29-49). Reference authors/conv-1123/K3/stgdg_ref.py. Source copy: Books/SwingTraderGuide/Definitive_Guide_to_Swing_Trading_Stocks.pdf.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "stgdg";
const ID: &str = "stgdg_swing";

const NOTE: &str = "10 in 100 of this card's trades depend on the order of prices inside one day, which daily bars do not show (all 505 S&P 500 stocks; 16 in 100 on the 53 NIFTY 50 stocks, measured 26 Dec 2026, R4 #967). [Counted unstated choices, 4 (R4 #339/#400)] (1) The target is the one Swing Trade Level (mid-point of the 50-day range, bars e-49..e at the entry bar's close, +/- 5/10/15/20 %) that lies 2-5 % beyond the fill (p.41 'usually between 2% and 5%'); it is fixed at entry, and when no level is that close the trade has the stop only. \
(2) The 3 % stop is set at each close and only ever moves in the trade's favour (p.49 'always lock in profits by moving my initial stop-loss'); the first stop is 3 % from the entry bar's close. (3) Stop and target act from the bar after the entry bar; when both lie inside one bar the stop is taken (conservative). \
(4) The entry order lives one day and fills at the stop level, or at the open when the day gaps through it; the book's stop-limit order (p.16) is not modelled. The aggressive trend form (10/20-day averages only) is the printed default; the 50-day confirmation, trend-line and Magic Days filters (p.30, p.36-38) are optional in the book and not used. \
Risk sizing (2 % of equity per position, p.47) and portfolio balance (p.44) are not part of a single-stock run. Stock-only: the book trades stocks; no fixed dollar amount is read.";


const WHY: &str = "Not testable as a system. The author's checklist (p.52) requires conditions the book states but leaves not quantified: \"Trend line not violated?\" (trend lines drawn by hand on closes, p.28), \"Linear regression channel slope\" (p.30), a profit objective at one of the Swing Trade Levels \"usually between 2% and 5%\" (which level is the trader's pick, p.41), and an initial stop at a \"fixed value\" with no size given (p.48). The entry indicators are offered as alternatives (\"MACD turns up two days in a row and/or initially crosses the zero line\", ROC(2) <= 0, magic-day confirmation, p.33-38) and the author says he acts on signals \"in a subjective manner\" (p.16). Stock universe: 5-25 dollar stocks in the top 50% of 90-day volume, beta filter (p.21-24). The 10/20 (50) SMA trend filter alone repeats vault MA filters.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "stgdg_checklist", name: "Trading campaign checklist (trend + ROC/MACD + buy stop above prior high)", group: "Swing trading checklist",
        session: 0, dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|\"I use a 10 day and 20 day simple moving average to measure trend direction ... For more conservative trades, I add the 50 day moving average\" p.29-30",
            "E|\"I place a Buy order above the HIGH of the previous day to go LONG in an uptrend when the indicator [Close - Close of 2 days ago] is equal to or less than zero.\" p.33",
            "X|\"I place profit objective exit orders at Swing Trade Levels for all positions. I ensure these are usually between 2% and 5%.\" p.41; \"I always lock in profits by moving my initial stop-loss to 3% of the previous day's closing price\" p.49"],
        notes: WHY, claim: None },
    StrategyDef { id: ID, name: "Swing trading stocks: 10/20-day trend, buy above prior high after 2-day ROC <= 0, 3 % trailing stop, Swing Trade Level target", group: "Brown · Definitive guide to swing trading stocks (SwingTraderGuide)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"I use a 10 day and 20 day simple moving average to measure trend direction. For aggressive trading, I look to go Long only when the shorter moving average is above the longer moving average. I trade short only when the reverse occurs\" (p.29-30)",
            "E|\"I place a Buy order above the HIGH of the previous day to go LONG in an uptrend when the indicator is equal to or less than zero\"; indicator = \"Close - Close of 2 days Ago\"; \"a Sell order below the LOW of the previous day to go SHORT in a downtrend when the indicator is equal to or more than zero\" (p.33)",
            "X|\"I always lock in profits by moving my initial stop-loss to 3% of the previous day's closing price (below for long trades and above for short trades)\" (p.49)",
            "X|\"I place profit objective exit orders at Swing Trade Levels for all positions. I ensure these are usually between 2% and 5%\"; Swing Trade Levels = mid-point of the 50-day range (highest high + lowest low) / 2, +/- 5, 10, 15, 20 % (p.39-41)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "stgdg_checklist").then_some(("stgdg", "SwingTraderGuide checklist", "not testable")).or_else(|| (id == ID).then_some(("stgdg", "Definitive Guide to Swing Trading Stocks", "10/20 trend, ROC pullback, 3 % stop, level target")))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "fast", label: "Short average (days, printed 10)", def: 10., min: 3., max: 30., step: 1. },
        ParamDef { key: "slow", label: "Long average (days, printed 20)", def: 20., min: 5., max: 60., step: 1. },
        ParamDef { key: "stop", label: "Stop distance from the previous close in percent (printed 3)", def: 3., min: 1., max: 10., step: 0.5 },
        ParamDef { key: "lo", label: "Target at least this far from the entry, percent (printed 2)", def: 2., min: 1., max: 5., step: 0.5 },
        ParamDef { key: "hi", label: "Target at most this far from the entry, percent (printed 5)", def: 5., min: 2., max: 15., step: 0.5 },
    ])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    for i in n.saturating_sub(1)..v.len() { out[i] = v[i + 1 - n..=i].iter().sum::<f64>() / n as f64; }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nf, ns) = (g("fast", 10.).max(1.) as usize, g("slow", 20.).max(2.) as usize);
    let (sp, lo, hi) = (g("stop", 3.) / 100., g("lo", 2.) / 100., g("hi", 5.) / 100.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (af, asl) = (sma(c, nf), sma(c, ns));
    let mut out: Vec<Trade> = Vec::new();
    // open position: dir, entry bar, entry price, stop, target (NaN = none)
    let mut pos: Option<(f64, usize, f64, f64, f64)> = None;
    // pending entry order for the bar after the signal: dir, level
    let mut pend: Option<(f64, f64)> = None;
    for t in 1..=to {
        if let Some((d, e, px, stop, tg)) = pos {
            if t > e {
                let (hit, fill, why) = if d > 0. {
                    if o[t] <= stop { (true, o[t], "3 % stop") } else if tg.is_finite() && o[t] >= tg { (true, o[t], "Swing Trade Level") }
                    else if l[t] <= stop { (true, stop, "3 % stop") } else if tg.is_finite() && h[t] >= tg { (true, tg, "Swing Trade Level") } else { (false, 0., "") }
                } else {
                    if o[t] >= stop { (true, o[t], "3 % stop") } else if tg.is_finite() && o[t] <= tg { (true, o[t], "Swing Trade Level") }
                    else if h[t] >= stop { (true, stop, "3 % stop") } else if tg.is_finite() && l[t] <= tg { (true, tg, "Swing Trade Level") } else { (false, 0., "") }
                };
                if hit {
                    out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: why.into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
                    pos = None;
                }
            }
        }
        // entry order placed at the previous close fills today (only when flat at that close)
        if pos.is_none() && t > from {
            if let Some((d, lv)) = pend {
                let fill = if d > 0. { if o[t] >= lv { Some(o[t]) } else if h[t] >= lv { Some(lv) } else { None } } else if o[t] <= lv { Some(o[t]) } else if l[t] <= lv { Some(lv) } else { None };
                if let Some(px) = fill { pos = Some((d, t, px, f64::NAN, f64::NAN)); }
            }
        }
        pend = None;
        // close of bar t: manage the position (stop from the close; target fixed on the entry bar), or place tomorrow's entry
        if let Some((d, e, px, stop, tg)) = pos {
            let ns_ = if d > 0. { c[t] * (1. - sp) } else { c[t] * (1. + sp) };
            let mut stop2 = if stop.is_nan() { ns_ } else if d > 0. { stop.max(ns_) } else { stop.min(ns_) };
            let mut tg2 = tg;
            if t == e {
                stop2 = ns_;
                if t + 1 >= 50 {
                    let (mut hh, mut ll) = (f64::MIN, f64::MAX);
                    for k in t + 1 - 50..=t { hh = hh.max(h[k]); ll = ll.min(l[k]); }
                    let mid = (hh + ll) / 2.;
                    tg2 = f64::NAN;
                    for k in -4i32..=4 {
                        let lev = mid * (1. + 0.05 * k as f64);
                        let ok = if d > 0. { lev >= px * (1. + lo) && lev <= px * (1. + hi) } else { lev <= px * (1. - lo) && lev >= px * (1. - hi) };
                        if ok { if tg2.is_nan() || (lev - px).abs() < (tg2 - px).abs() { tg2 = lev; } }
                    }
                }
            }
            pos = Some((d, e, px, stop2, tg2));
        } else if t >= from && t >= 2 && af[t].is_finite() && asl[t].is_finite() {
            let roc = c[t] - c[t - 2];
            if af[t] > asl[t] && roc <= 0. { pend = Some((1., h[t])); }
            else if af[t] < asl[t] && roc >= 0. { pend = Some((-1., l[t])); }
        }
    }
    if let Some((d, e, px, _, _)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stgdg_swing_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
