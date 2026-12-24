//! Nick Radge, "Unholy Grails: A New Road to Wealth" (Reef Capital / Radge, 2012). Book id `ugr`. Lane K4 (catalogue-1214, D013528).
//! Section 2, the eight momentum strategies tested on the ASX (1997-2011): New Yearly Highs, 100-Day High, TrendPilot, Golden Cross, Moving Average Channel,
//! TechTrader, 20% Flipper, Bollinger Band Breakout. All eight are coded as one-instrument rules; the book's extras (the All Ordinaries index filter, the fixed
//! percentage exits and the immediate-exit variants of the moving-average systems) are options the book tests on top and are not coded.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ugr";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book tests every stock in the All Ordinaries and its delisted names on the ASX (1997-2011). Each card runs on one stock or index at a time from the vault data (US and India); the universe and the dollar thresholds of TechTrader (a price under $10 and 21-day turnover over $500,000, in Australian dollars) are the book's and are settable.",
    basis: "Radge, Unholy Grails (2012), Section 2 strategy outlines; independent check authors/catalog-1214/k4/ugr_ref.py. The summary tables are charts in the book and are not reproduced.",
};

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) Execution: a signal is read on a bar's close and the order fills at the next bar's open, the convention the New Yearly Highs and Index Filter text states ('buy on the next days open', 'exit on the next open'), applied to every card; an exit is read from the close of the entry bar onward; one position at a time. (2) A 'new N-day high' is a close above the highest high of the previous N bars (not including today); the exit is a close below the lowest low of the previous N bars. (3) The 20% Flipper: the low is the lowest low since the last exit (or the start) and the buy signal is a close above 1.2 x that low; the exit signal is a close at or below 0.8 x the highest high since the signal day (the signal day's high included). (4) TechTrader: 'highest value over the last 70 trading days' is the close at or above the highest close of the last 70 bars including today; 'crosses the highest high of the last 10 days' is a close above the highest high of the previous 10 bars; the stop is the higher of the initial 10 percent stop and the 180-day exponential average of the lows (seeded at the first low, read at the previous bar), and it is read on the close like every other card here (a close at or under the stop exits at the next open, the book's own convention for the New Yearly Highs text), not as an intraday stop order. Bollinger bands use the population standard deviation of closes.";

const IDS: [&str; 8] = ["ugr_nyh", "ugr_hi100", "ugr_trendpilot", "ugr_golden", "ugr_mac", "ugr_techtrader", "ugr_flipper", "ugr_bbo"];

fn card(id: &'static str, name: &'static str, vol: bool, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Section 2 · The eight momentum strategies", session: 0, dir: "Long", status: Status::Live, needs_volume: vol, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
}
pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        card("ugr_nyh", "New Yearly Highs: buy a close above the 250-day high, exit on a close below the 250-day low, next open", false,
            &["E|\"When price closes at a new 250-day high we buy on the next days open.\" (New Yearly Highs, Outline)", "X|\"We exit the position on the next open after the stock closes below its 250 day low.\""]),
        card("ugr_hi100", "100-Day High: the New Yearly Highs rule with 100 days", false,
            &["E|\"The strategy awaits a close above the highest high point of those 100 days then enters the next day on the open.\"", "X|\"count back 100 trading days and select the lowest low of those 100 days. A close below that low point will signal an exit for the following days open.\""]),
        card("ugr_trendpilot", "TrendPilot: buy after five closes above the 200-day average, exit after five closes below", false,
            &["E|\"the strategy will enter a new position when the close of the index is above the 200-day simple moving average for five consecutive days.\"", "X|\"An exit occurs in the opposite situation, when the index closes below the 200-day simple moving average for five consecutive days.\""]),
        card("ugr_golden", "Golden Cross: buy when the 50-day average crosses above the 200-day, exit on the Death Cross", false,
            &["E|\"a buy signal occurs when a 50-day moving average crosses up and through a 200-day moving average.\"", "X|\"This 50-day average cross down and below the 200-day average is our exit signal and colourfully known as a Death Cross.\""]),
        card("ugr_mac", "Moving Average Channel: five bars above the 10-day high average / 8-day low average channel, exit after five bars below", false,
            &["E|\"A very strong rally develops once there have been five or more successive price bars completely above the top of the MAC\" (10-day average of the highs; bottom: 8-day average of the lows)", "X|\"A large decline develops when there have been five of more successive bars below the bottom of the MAC\" (the exit)"]),
        card("ugr_techtrader", "TechTrader: the eight objective rules (above the 40-day average, under $10, up close, turnover, 70-day high, 10-day breakout, 10% stop, 180-day EMA of lows)", true,
            &["E|\"1. The stock should be trading above its 40-day simple moving average. 2. It should be trading below $10.00 3. The closing price on the trigger day should be greater than the opening price. 4. The 21-day average turnover should be greater than $500,000. 5. The trigger day must be the highest value over the last 70 trading days. 6. The trigger day must also cross the highest high value for the last 10 trading days.\"", "X|\"7. The initial protective stop should be placed 10% below the entry price. 8. The trailing stop is a 180-day exponential moving average of the lows.\""]),
        card("ugr_flipper", "20% Flipper: buy a close 20% above the low, exit on a close 20% below the high", false,
            &["E|\"A 20% rise from any low is a buy.\" (a close above the trigger level, the next days open)", "X|\"A 20% fall from any high is an exit.\" (the stop is 20% below the highest point)"]),
        card("ugr_bbo", "Bollinger Band Breakout: 100-day average, buy a close above the +3 SD band, exit on a close below the -1 SD band", false,
            &["E|\"the upper entry band will be set at 3-standard deviations, yet the lower band will be set at 1-standard deviation. The 20-day moving average period will be set to 100 days\" (entry when price closes above the upper band)", "X|\"exit positions when price closes below the lower band.\""]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { IDS.contains(&id).then_some(("ugr_radge", "Radge: Unholy Grails momentum strategies", "Unholy Grails")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "ugr_nyh" => vec![p("n", "High and low window in days (book 250)", 250., 20., 300., 10.)],
        "ugr_hi100" => vec![p("n", "High and low window in days (book 100)", 100., 20., 300., 10.)],
        "ugr_trendpilot" => vec![p("ma", "Moving average (book 200)", 200., 20., 300., 10.), p("days", "Consecutive closes (book 5)", 5., 1., 10., 1.)],
        "ugr_golden" => vec![p("fast", "Fast average (book 50)", 50., 10., 100., 5.), p("slow", "Slow average (book 200)", 200., 50., 300., 10.)],
        "ugr_mac" => vec![p("hi_n", "Average of the highs (book 10)", 10., 3., 30., 1.), p("lo_n", "Average of the lows (book 8)", 8., 3., 30., 1.), p("bars", "Successive bars outside the channel (book 5)", 5., 2., 10., 1.)],
        "ugr_techtrader" => vec![p("ma", "Moving average (book 40)", 40., 10., 100., 5.), p("max_price", "Price below (book $10)", 10., 1., 200., 1.), p("turnover", "21-day average turnover above (book 500,000)", 500000., 0., 5000000., 100000.),
            p("high_n", "Highest close of the last N days (book 70)", 70., 10., 200., 5.), p("break_n", "Highest high of the previous N days (book 10)", 10., 3., 50., 1.), p("stop_pct", "Initial stop % below entry (book 10)", 10., 2., 30., 1.), p("ema_n", "Trailing stop: EMA of the lows (book 180)", 180., 20., 300., 10.)],
        "ugr_flipper" => vec![p("pct", "Rise from the low and fall from the high % (book 20)", 20., 5., 50., 1.)],
        "ugr_bbo" => vec![p("n", "Average period (book 100)", 100., 10., 200., 5.), p("up_sd", "Upper band, standard deviations (book 3)", 3., 1., 4., 0.5), p("lo_sd", "Lower band, standard deviations (book 1)", 1., 0.5, 3., 0.5)],
        _ => return None,
    })
}

/// Compensated (Neumaier) sum, so that averages of prices that are exactly equal in decimal stay equal.
fn nsum(w: &[f64]) -> f64 {
    let (mut s, mut comp) = (0.0f64, 0.0f64);
    for &x in w { let t = s + x; comp += if s.abs() >= x.abs() { (s - t) + x } else { (x - t) + s }; s = t; }
    s + comp
}
fn sma(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i + 1 >= n { nsum(&v[i + 1 - n..=i]) / n as f64 } else { f64::NAN }).collect()
}
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let k = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { o[i - 1] + k * (x - o[i - 1]) }); }
    o
}
fn mk(i: usize, px: f64) -> Trade { Trade { dir: 1., legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "open", signal_i: i, open: false, exits: vec![] } }
fn fin(mut t: Trade, i: usize, px: f64, why: &str) -> Trade { t.exit_i = i; t.exit_px = px; t.reason = why.into(); t.signal_i = i; t }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).map_or(1., |d| d.def));
    let u = |k: &str| g(k).round().max(1.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let len = c.len();
    let start = from.max(260);
    let mut out: Vec<Trade> = Vec::new();
    if id == "ugr_techtrader" {
        return Some(techtrader(x, start, to, &g, &u));
    }
    // signal pair on the close of bar t: (entry, exit); executed at the next open
    let (n, k) = (u("n"), u("days"));
    let mc = u("ma");
    let sm = if id == "ugr_trendpilot" { sma(c, mc) } else { vec![] };
    let (sf, ss) = if id == "ugr_golden" { (sma(c, u("fast")), sma(c, u("slow"))) } else { (vec![], vec![]) };
    let (top, bot) = if id == "ugr_mac" { (sma(h, u("hi_n")), sma(l, u("lo_n"))) } else { (vec![], vec![]) };
    let (bm, bsd) = if id == "ugr_bbo" {
        let m = sma(c, n);
        let sd: Vec<f64> = (0..len).map(|i| if i + 1 >= n { (c[i + 1 - n..=i].iter().map(|v| (v - m[i]).powi(2)).sum::<f64>() / n as f64).sqrt() } else { f64::NAN }).collect();
        (m, sd)
    } else { (vec![], vec![]) };
    let (pct, bars) = (g("pct") / 100., u("bars"));
    let mut cur: Option<Trade> = None;
    let mut low_ref = f64::INFINITY;
    let mut high_ref = 0.;
    let nrun = |v: &dyn Fn(usize) -> bool, t: usize, m: usize| t + 1 >= m && (t + 1 - m..=t).all(|j| v(j));
    for t in start..to {
        let (en, ex) = match id {
            "ugr_nyh" | "ugr_hi100" => {
                let hh = h[t - n..t].iter().cloned().fold(f64::MIN, f64::max);
                let ll = l[t - n..t].iter().cloned().fold(f64::MAX, f64::min);
                (c[t] > hh, c[t] < ll)
            }
            "ugr_trendpilot" => (nrun(&|j| c[j] > sm[j], t, k), nrun(&|j| c[j] < sm[j], t, k)),
            "ugr_golden" => (sf[t] > ss[t] && sf[t - 1] <= ss[t - 1], sf[t] < ss[t] && sf[t - 1] >= ss[t - 1]),
            "ugr_mac" => (nrun(&|j| l[j] > top[j], t, bars), nrun(&|j| h[j] < bot[j], t, bars)),
            "ugr_flipper" => {
                if cur.is_none() { low_ref = low_ref.min(l[t]); }
                else { high_ref = f64::max(high_ref, h[t]); }
                (cur.is_none() && c[t] > low_ref * (1. + pct), cur.is_some() && c[t] <= high_ref * (1. - pct))
            }
            _ => (c[t] > bm[t] + g("up_sd") * bsd[t], c[t] < bm[t] - g("lo_sd") * bsd[t]),
        };
        if cur.is_none() {
            if en {
                if id == "ugr_flipper" { high_ref = h[t]; }
                cur = Some(mk(t + 1, o[t + 1]));
            }
        } else if ex {
            let tr = cur.take().unwrap();
            out.push(fin(tr, t + 1, o[t + 1], "exit signal, next open"));
            if id == "ugr_flipper" { low_ref = f64::INFINITY; }
        }
    }
    if let Some(mut tr) = cur.take() { tr.exit_i = to; tr.exit_px = c[to]; tr.reason = "open".into(); tr.signal_i = to; tr.open = true; out.push(tr); }
    Some(out)
}

fn techtrader(x: &Ctx, start: usize, to: usize, g: &dyn Fn(&str) -> f64, u: &dyn Fn(&str) -> usize) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let sm = sma(c, u("ma"));
    let el = ema(l, u("ema_n"));
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let turn: Vec<f64> = (0..c.len()).map(|i| crate::baskets::stored_price(&x.r[i], c[i] * vol[i])).collect();
    let tv = sma(&turn, 21);
    let (hn, bn, stop_f) = (u("high_n"), u("break_n"), g("stop_pct") / 100.);
    let mut out = Vec::new();
    let mut t = start;
    while t < to {
        let ok = c[t] > sm[t] && crate::baskets::stored_price(&x.r[t], c[t]) < g("max_price") && c[t] > o[t] && tv[t] > g("turnover")
            && c[t] >= c[t + 1 - hn..=t].iter().cloned().fold(f64::MIN, f64::max)
            && c[t] > h[t - bn..t].iter().cloned().fold(f64::MIN, f64::max);
        if !ok { t += 1; continue; }
        let i = t + 1;
        let ent = o[i];
        let init = ent * (1. - stop_f);
        let mut tr = mk(i, ent);
        let mut j = i;
        let mut done = false;
        while j < to {
            let stop = init.max(el[j - 1]);
            if c[j] <= stop { out.push(fin(tr.clone(), j + 1, o[j + 1], if stop > init { "close at or under the 180-day EMA of the lows, next open" } else { "close at or under the initial stop, next open" })); done = true; break; }
            j += 1;
        }
        if !done { tr.exit_i = to; tr.exit_px = c[to]; tr.reason = "open".into(); tr.signal_i = to; tr.open = true; out.push(tr); break; }
        t = (j + 1).max(t + 1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eight_cards_and_params() {
        assert_eq!(catalogue().len(), 8);
        for c in catalogue() { assert!(params(c.id).is_some(), "{}", c.id); assert!(family_of(c.id).is_some()); }
        assert_eq!(params("ugr_hi100").unwrap()[0].def, 100.);
        assert_eq!(params("ugr_nyh").unwrap()[0].def, 250.);
    }
    #[test]
    fn ema_and_sma_basics() {
        assert!((sma(&[1., 2., 3., 4.], 2)[3] - 3.5).abs() < 1e-12);
        let e = ema(&[10., 12., 14.], 3);
        assert!((e[2] - 12.5).abs() < 1e-12);
    }
}
