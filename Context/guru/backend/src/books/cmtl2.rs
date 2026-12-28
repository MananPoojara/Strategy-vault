//! The Market Technicians Association, 'CMT Level II: Theory and Analysis' (2016), Ch.10 'Trading Systems', p.333 (PDF p.333): Woodshedder's long-term indicator, the 'ROC method'.
//! Buy when the 5-day ROC is below the 252-day ROC for two consecutive days; exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days.
//! Book id `cmtl2`. Lane K1 (catalogue-1214, D041908). Independent reference authors/conv-1123/K1/cat1214/cmtl2_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cmtl2";
const ID: &str = "cmtl2_roc_woodshedder";

const NOTE: &str = "[3 card-specific unstated choices] The text prints (p.333): 'Another classic method for trading the major index is Woodshedder's long-term indicator. The rules are: Buy when the 5-day ROC (rate-of-change) is below the 252-day ROC for two consecutive days. Exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days. When there is no position, the system earns one-half of the cash 3-month T-bill rate.' Figure 10.4 compares it with the Golden Cross on SPY from 15 April 1994 to September 2011 (no costs) and the text prints an annualized volatility of 14.1% (Golden Cross 10.5%); no trade list or return figure is printed in the text. Unstated: (1) ROC is the ratio close / close n days ago - 1 (the ordering of the two ROCs is the same for the percent form); (2) the second consecutive day is read on its close and the trade fills at that close; (3) the interest on the cash while out (one-half of the T-bill rate) is not applied, trade returns are price returns. Long only, as printed. Run on US index / ETF closes as printed (SPY, SPX); NSE indices are a declared adaptation (R4 #340).";

// R4 #1049 (lane K4): the two breadth rules of the same book. Exit and count choices are labelled in the notes.
const FOSBACK: &str = "cmtl2_fosback_logic";
const ELDER: &str = "cmtl2_elder_weekly_nhnl";
const FOSBACK_SERIES: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS", "NYSE_ADVANCES", "NYSE_DECLINES"];
const ELDER_SERIES: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS", "NASDAQ_NEW_HIGHS", "NASDAQ_NEW_LOWS"];
const FOSBACK_NOTE: &str = "[3 card-specific unstated choices] Fosback's high-low logic index (pp.551-552): the smaller of new 52-week highs and lows over the issues traded, 10-week exponential average; low = in gear (bullish), high = divergent (bearish); the levels 2.5 and 4.05 are read from Fig. 14.6. NYSE counts only (the figure adds NASDAQ and AMEX, whose issue counts are not held). Unstated: (1) the weekly value is the mean of the week's daily ratios; (2) issues traded = advances + declines (unchanged not held); (3) long on a cross below 2.5, out on a cross above 4.05. Daily new-high counts run lower than weekly ones, so the printed levels are an adaptation.";
const ELDER_NOTE: &str = "[2 card-specific unstated choices] Elder's weekly new highs - new lows (pp.975-976): a 5-day running total of new 52-week highs minus lows; buy when it falls below -4000 and rallies back above. NYSE + NASDAQ counts (AMEX not held), so -4000 is reached a little less often than in the book. No exit is printed for the signal. Unstated: (1) out when the total falls back below -4000 (failed spike); (2) out when it falls back below zero after being above it (p.973: below the centerline favours the short side).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Woodshedder long-term indicator (CMT Level II): long while the 5-day ROC sits below the 252-day ROC", group: "CMT · Level II Trading Systems", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Buy when the 5-day ROC (rate-of-change) is below the 252-day ROC for two consecutive days.\" (p.333)",
            "X|\"Exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days.\""],
        notes: NOTE, claim: None },
    StrategyDef { id: FOSBACK, name: "Fosback high-low logic index (CMT Level II)", group: "CMT · Level II Trading Systems", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: FOSBACK_SERIES, book: BOOK,
        rules: &["E|the 10-week average of min(new highs, new lows) / issues falls below 2.5% (pp.551-552). X|rises above 4.05%."],
        notes: FOSBACK_NOTE, claim: None },
    StrategyDef { id: ELDER, name: "Elder weekly new highs - new lows spike (CMT Level II)", group: "CMT · Level II Trading Systems", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: ELDER_SERIES, book: BOOK,
        rules: &["E|\"When it drops below minus 4,000 and then rallies above that level, it delivers major buy signals.\" (p.975)"],
        notes: ELDER_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ID => Some(("cmtl2_roc_woodshedder", "Woodshedder ROC method", "short ROC against long ROC")), FOSBACK => Some(("cmtl2_breadth", "CMT breadth", "high-low logic index")), ELDER => Some(("cmtl2_breadth", "CMT breadth", "weekly new highs - new lows")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == FOSBACK { return Some(vec![p("weeks", "Exponential average, weeks (printed 10)", 10., 2., 30., 1.), p("lo", "Buy below (%)", 2.5, 0.5, 5., 0.05), p("hi", "Sell above (%)", 4.05, 2., 10., 0.05)]); }
    if id == ELDER { return Some(vec![p("days", "Running total, days (printed 5)", 5., 2., 20., 1.), p("level", "Spike level below zero (printed 4000)", 4000., 500., 8000., 100.)]); }
    if id != ID { return None; }
    Some(vec![p("fast", "Short ROC days (printed 5)", 5., 2., 30., 1.), p("slow", "Long ROC days (printed 252)", 252., 60., 400., 1.), p("days", "Consecutive days (printed 2)", 2., 1., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id == FOSBACK || id == ELDER { return Some(breadth(id, x, from, to, p)); }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.0) as usize;
    let (nf, ns, k) = (g("fast", 5.), g("slow", 252.), g("days", 2.));
    let c = &x.c;
    let roc = |t: usize, n: usize| c[t] / c[t - n] - 1.0;
    let (mut below, mut above) = (0usize, 0usize);
    let mut out = Vec::new();
    let mut cur: Option<usize> = None;
    for t in ns.max(nf)..=to {
        let (a, b) = (roc(t, nf), roc(t, ns));
        below = if a < b { below + 1 } else { 0 };
        above = if a > b { above + 1 } else { 0 };
        if t < from { continue; }
        match cur {
            None if below >= k => cur = Some(t),
            Some(e) if above >= k => {
                out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: format!("{nf}-day ROC above the {ns}-day ROC for {k} days"), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
                cur = None;
            }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

/// Long / cash at the close; the state runs over the series' own history, a position standing before `from` is not entered.
fn breadth(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let names = if id == FOSBACK { FOSBACK_SERIES } else { ELDER_SERIES };
    let Some((past, y)) = super::history(x, names) else { return vec![] };
    let dates = super::history_dates(x, names[0]);
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let week = |j: usize| (crate::day_number(&dates[j]) + 3).div_euclid(7);
    let n = past + to + 1;
    // Some(true) = buy signal on this close, Some(false) = sell signal
    let mut signal: Vec<Option<bool>> = vec![None; n];
    if id == FOSBACK {
        let (weeks, lo, hi) = (g("weeks", 10.).max(1.0), g("lo", 2.5), g("hi", 4.05));
        let a = 2.0 / (weeks + 1.0);
        let (mut sum, mut days, mut ema, mut seen) = (0.0, 0usize, f64::NAN, 0usize);
        for j in 0..n {
            let (h, l, issues) = (y[0][j], y[1][j], y[2][j] + y[3][j]);
            if h.is_finite() && l.is_finite() && issues > 0.0 { sum += 100.0 * h.min(l) / issues; days += 1; }
            // the week ends on a Friday, or (holiday week) on the last row before the next week
            let last = crate::books::cbpst::weekday(&dates[j]) == 5 || (j + 1 < dates.len() && week(j + 1) != week(j));
            if !last || days == 0 { continue; }
            let v = sum / days as f64;
            (sum, days, seen) = (0.0, 0, seen + 1);
            let prev = ema;
            ema = if prev.is_nan() { v } else { prev + a * (v - prev) };
            if seen > weeks as usize { if ema < lo && prev >= lo { signal[j] = Some(true); } else if ema > hi && prev <= hi { signal[j] = Some(false); } }
        }
    } else {
        let (len, level) = (g("days", 5.).max(1.0) as usize, -g("level", 4000.).abs());
        let mut last: Vec<f64> = Vec::new();
        let mut prev = f64::NAN;
        for j in 0..n {
            let v = y[0][j] - y[1][j] + y[2][j] - y[3][j];
            if !v.is_finite() { continue; }
            last.push(v);
            if last.len() < len { continue; }
            let s: f64 = last[last.len() - len..].iter().sum();
            if prev < level && s >= level { signal[j] = Some(true); }
            else if (prev >= level && s < level) || (prev >= 0.0 && s < 0.0) { signal[j] = Some(false); }
            prev = s;
        }
    }
    let mut out = Vec::new();
    let mut cur: Option<usize> = None;
    let trade = |e: usize, t: usize, why: &str, open: bool| Trade { dir: 1.0, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    for t in from..=to {
        match (cur, signal[past + t]) {
            (None, Some(true)) => cur = Some(t),
            (Some(e), Some(false)) => { out.push(trade(e, t, "sell signal", false)); cur = None; }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(trade(e, to, "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cmtl2_is_long_only_and_alternates() {
        let r = super::super::sctraub::tests::bars(700);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|q| q.dir > 0.0));
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
    }
}
