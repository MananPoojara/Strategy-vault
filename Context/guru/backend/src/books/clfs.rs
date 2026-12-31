//! John F. Clayburg, "Four Steps to Trading Success" (Wiley, 2001). Book id `clfs`. Day-trading methods on 1-2 minute bars.
//! p.79: the methods are "supplied as a group of tools", not a system, so every card states which parts are printed and which
//! are the vault's. Coded by lane K4 (R4 #1235 (2)); pages are those of the scanned PDF.
use super::jbcdt::{run_plans, Plan, NONE};
use super::n1intra::{series, Bn};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "clfs";
pub const IDS: &[&str] = &["clfs_follow", "clfs_pctr_extreme", "clfs_dual_osc", "clfs_window_pivot", "clfs_ddf", "clfs_sideways", "clfs_four_step", "clfs_counter"];

const DATA: &str = "A|Session-aligned bars built from the vault's 1-minute files (SPY; NIFTY 50 / NIFTYBANK futures). Signals on a bar's close, market orders at the next bar's open, stops and limits at their level; all positions end with the day";

const DDF: &str = "discretionary and intraday: the day's trend is judged by eye from the 'amount of trading activity' above or below the first-5-minute midpoint one hour into the session and whether the 60-minute bar closes 'significantly' above or below it; the book calls it 'more of a chart reading tool than an indicator' and gives no numeric threshold";
const FOUR: &str = "discretionary and intraday: entries combine the Directional Day Filter (judgement) with dual-setting stochastic / RSI / Percent R signals on 1-2 minute charts and 'Category 1-3' support and resistance points chosen by the trader; exits are trailing stops at market-defined support/resistance. No complete numeric rule set is given";
const DDFBO: &str = "incomplete rules, and intraday: the breakout time, profit target and stop are left to the trader ('these system parameters are presented here as examples only. These issues have not been tested'), the stop is a trailing stop 'governed by the appearance of market-generated support and resistance', and no end-of-day exit is stated; it also needs 5-minute stock bars";

pub fn catalogue() -> Vec<StrategyDef> {
    let nt = |id, name, group, status, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    let d = |id, name, group, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d("clfs_follow", "Follow-through day trade in the direction of the previous day", "Day-trading strategies (pdf p.9)",
            &["E|pdf p.9: enter in the direction of the previous day's trend early in the session", "X|Out at the close", DATA],
            "UNVERIFIED, no result printed. 3 unstated choices: previous trend = that day's close against its open; entry after the first 5 minutes; exit at the close."),
        d("clfs_pctr_extreme", "Percent R: first bar off the extreme", "Online indicators (pdf p.33-34)",
            &["E|pdf p.33-34: after Percent R reads 0, buy on the first bar above 0; after it reads 100, sell on the first bar below 100", "X|Stop and reverse, no stop", DATA],
            "UNVERIFIED, no result printed. 2 unstated choices: length 14 and 2-minute bars."),
        d("clfs_dual_osc", "Dual-setting oscillator: slow zone, fast turn", "Multiple indicator settings (pdf p.36-41, 81, 109-120)",
            &["F|pdf p.36-39: 45-bar Fast D below 30 (above 70) qualifies; 7-bar Fast D below 10 (above 90) turning on a close triggers",
              "F|pdf p.41, 109, 112: Percent R 75 (30/70) with Percent R 50 (12/88)", "F|pdf p.81, 119-120: RSI 14 (12) with RSI 5 (4), 30/70",
              "X|Stop and reverse on the opposite signal, no stop", "E|Buy when the slow oscillator is in its low zone and the fast one turns up from its extreme on a close; sell the mirror (pdf p.36-39)", DATA],
            "UNVERIFIED, no result printed. osc: 1 = stochastic, 2 = Percent R, 3 = RSI. 2 unstated choices: exit on the opposite signal or the close; 2-minute bars. Page 80 has the two Percent R lengths reversed in its prose; the caption and the chart settings decide."),
        d("clfs_window_pivot", "Dual-oscillator window with a pivot stop entry", "Support and resistance (pdf p.54-63)",
            &["E|pdf p.54-63: the dual oscillator opens a window; buy stop slightly above the latest Category 2 resistance (two lower highs on each side), sell stop below the latest support",
              "X|Stop at the latest opposite point, moved with each new one; no new entry in the last hour; out at the close", DATA],
            "UNVERIFIED, no result printed. 2 unstated choices: the window stays open until the opposite signal (p.61: no intervening signal); 'slightly above' = one tick."),
        d("clfs_ddf", "Directional Day Filter (pullback, breakout or oscillator entry)", "Ch.10 Directional Day Filter (pdf p.64-96, 122-130)",
            &["F|pdf p.64-78: the line = middle of the first five minutes' range; after 60 minutes the day is up if activity is mostly above the line, down if mostly below",
              "E|entry 1, pullback: on an up day buy at the line on pullbacks (down day sell), risk about 3 ticks",
              "E|entry 2, breakout (pdf p.75-77, 122-130): up day buy stop above the range so far, down day sell stop below it",
              "E|entry 3, oscillators (pdf p.78-94): dual signals only with the filter, Percent R plus one other (or all three), Category 3 pivot stop",
              "X|Out at the close (entry 3: trailing pivot stop)", DATA],
            "UNVERIFIED, no result printed. The book judges the direction by eye; vault test: at least 70% of the minute closes from minute 5 to minute 60 on one side and the 60-minute close on that side. 3 unstated choices per entry: direction test, stop size (3 ticks of the S&P future = 0.03 on SPY) or breakout time (60) or confirmation set, and the exit. Entries 1 and 3 count a fourth: after an exit the order is placed again, any number of times in the same day. SPY only."),
        d("clfs_sideways", "Sideways day: fade the extremes back to the filter line", "Ch.10 (pdf p.91-93)",
            &["E|pdf p.91-93: on a day with no direction take buy and sell oscillator signals", "X|Take profit at the filter line", DATA],
            "UNVERIFIED, no result printed. 3 unstated choices: sideways = the filter's test finds neither side at 60 minutes; no stop; dual Percent R."),
        d("clfs_four_step", "Four-step method", "Ch. Putting it all together (pdf p.94-107, 114-115)",
            &["E|pdf p.94-107: direction from the filter, a dual-oscillator window in that direction, buy stop slightly above the latest Category 2/3 resistance (moved down as lower ones form)",
              "X|Stop at the latest support, trailed to each new point; on sideways days both sides, stop and reverse; no new entry in the last hour; out at the close", DATA],
            "UNVERIFIED, no result printed. 4 unstated choices: dual Percent R; Category 3 (three bars each side); adding at further pivots is left out (one unit); sideways days are traded both ways."),
        d("clfs_counter", "Countertrend trade with a one-point target", "Countertrend trades (pdf p.110-113)",
            &["E|pdf p.110-113: against the direction of the day, dual-oscillator window and a stop entry just beyond a Category 3 point",
              "X|Profit exactly 1.00 S&P point beyond the fill, or out on time", DATA],
            "UNVERIFIED, no result printed. 3 unstated choices: dual Percent R; time exit 30 minutes (the example took 23); 1.00 S&P point = 0.10 on SPY (change of unit). No stop is printed. SPY only."),
        nt("clfs_directional_day_filter", "Directional Day Filter (trend of the day)", "Ch. 10 · Directional Day Filter", Status::NotTestable(DDF),
            &["F|After five minutes record the day's high and low; their average is the critical line for the rest of the session (pp. 139-; DDF manual).",
              "F|One hour into the session: if there is 'substantially greater activity' above the line than below, the trend of the day is up (take only buy signals); more activity below = down day; no observable difference = sideways day.",
              "F|Also note whether the close of the 60-minute bar is 'significantly' above or below the line; observation may be delayed up to 2.5 hours."],
            "A filter, not a trading system: it has no entry or exit of its own. Judgement words ('substantially', 'significantly', 'observation') have no numeric definition in the book. Intraday (needs the first 5 and 60 minutes of each session). The same method is coded with our stated choices in clfs_ddf (R4 #1235)."),
        nt("clfs_four_step_method", "Four-step day-trading method (dual oscillators + support/resistance)", "Ch. 5-9, 11-12 · Four steps", Status::NotTestable(FOUR),
            &["F|Step 1: define the major trend of the day with the Directional Day Filter.",
              "F|Step 2: define the minor trend within the major trend (dual-sensitivity oscillators, exhausted corrections).",
              "E|Step 3: enter on a dual stochastic / dual RSI / Percent R signal in the direction of the major trend when the trader's support or resistance point is broken.",
              "X|Step 4: exit at a trailing stop at market-generated support/resistance or on an opposite oscillator signal."],
            "All examples are 1-2 minute charts of Nasdaq stocks and S&P futures (2000). Support/resistance 'categories' and trend calls are made by the trader; not mechanical. The same method is coded with our stated choices in clfs_four_step (R4 #1235)."),
        nt("clfs_ddf_breakout", "Directional Day Filter breakout system", "Ch. 13-14 · DDF breakout", Status::NotTestable(DDFBO),
            &["E|Buy above / sell below the intraday range established a chosen number of minutes after the open (the book studies 15-300 minutes and favours 55-110 for QLGC, 65-95 for its 80-stock list) (pp. 235-251).",
              "X|Profit target and stop 'determined by such system testing' for each stock (e.g. PMCS: 75 minutes, $4.25 target, $3 stop — 'examples only'); ch. 13 uses a trailing stop at market-generated support and resistance (p. 245)."],
            "The book's tables are breakout-frequency statistics (share of days with a one-sided breakout), not trade results. Needs 5-minute stock bars and a complete exit rule. The same method is coded with our stated choices in clfs_ddf (entry = breakout) (R4 #1235)."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    const DDFF: &str = "Clayburg Directional Day Filter";
    match id {
        "clfs_directional_day_filter" => Some(("clfs_ddf", DDFF, "Trend-of-day filter · not testable")),
        "clfs_four_step_method" => Some(("clfs_ddf", DDFF, "Four-step method · not testable")),
        "clfs_ddf_breakout" => Some(("clfs_ddf", DDFF, "Early-range breakout · not testable")),
        "clfs_ddf" => Some(("clfs_ddf", DDFF, "Filter entries")),
        _ => catalogue().into_iter().find(|c| c.id == id).map(|c| (c.id, c.name, "intraday")),
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !IDS.contains(&id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let bar = p("bar", "Bar size, minutes", 2., 1., 5., 1.);
    let osc = p("osc", "Oscillator: 1 stochastic, 2 Percent R, 3 RSI", 2., 1., 3., 1.);
    let alt = p("rsi_alt", "RSI lengths: 0 = 14 / 5, 1 = 12 / 4", 0., 0., 1., 1.);
    let th = p("fast_th", "Fast threshold (0 = the book's: stochastic 10, Percent R 12, RSI 30)", 0., 0., 30., 1.);
    Some(match id {
        "clfs_follow" => vec![bar, p("delay", "Enter after this many minutes", 5., 2., 60., 1.)],
        "clfs_pctr_extreme" => vec![bar, p("len", "Percent R length", 14., 5., 75., 1.)],
        "clfs_dual_osc" => vec![bar, ParamDef { def: 1., ..osc }, alt, th],
        "clfs_window_pivot" => vec![bar, ParamDef { def: 1., ..osc }, p("n", "Pivot: bars on each side", 2., 1., 3., 1.), p("off", "Ticks beyond the point", 1., 0., 10., 1.), p("win", "Window length in bars (0 = until the opposite signal)", 0., 0., 100., 5.)],
        "clfs_ddf" => vec![bar, p("entry", "Entry: 1 pullback, 2 breakout, 3 oscillators", 1., 1., 3., 1.), p("share", "Direction test: share of minute closes on one side", 0.7, 0.55, 0.95, 0.05),
            p("stop", "Pullback risk in points (3 S&P ticks = 0.03 on SPY)", 0.03, 0.01, 1., 0.01), p("minutes", "Breakout: minutes after the open", 60., 60., 150., 5.), p("confirm", "Oscillators: 1 = Percent R plus one, 2 = all three", 1., 1., 2., 1.)],
        "clfs_sideways" => vec![bar, osc, p("share", "Direction test: share of minute closes on one side", 0.7, 0.55, 0.95, 0.05)],
        "clfs_four_step" => vec![bar, osc, p("n", "Pivot category (bars on each side)", 3., 2., 3., 1.), p("share", "Direction test: share of minute closes on one side", 0.7, 0.55, 0.95, 0.05), p("sideways", "Trade sideways days: 1 yes, 0 no", 1., 0., 1., 1.)],
        _ => vec![bar, osc, p("share", "Direction test: share of minute closes on one side", 0.7, 0.55, 0.95, 0.05), p("target", "Target in points (1.00 S&P = 0.10 on SPY)", 0.10, 0.05, 1., 0.05), p("hold", "Time exit, minutes", 30., 5., 120., 5.)],
    })
}

/// Raw %K on the bar series; Clayburg's Percent R has the same 0..100 scale (0 = at the low).
fn raw_k(b: &[Bn], n: usize) -> Vec<f64> {
    (0..b.len()).map(|k| if k + 1 < n { f64::NAN } else {
        let w = &b[k + 1 - n..=k];
        let hh = w.iter().map(|z| z.h).fold(f64::NEG_INFINITY, f64::max);
        let ll = w.iter().map(|z| z.l).fold(f64::INFINITY, f64::min);
        if hh > ll { 100.0 * (b[k].c - ll) / (hh - ll) } else { 50.0 }
    }).collect()
}
fn fast_d(b: &[Bn], n: usize) -> Vec<f64> {
    let k = raw_k(b, n);
    (0..k.len()).map(|i| if i < 2 { f64::NAN } else { (k[i] + k[i - 1] + k[i - 2]) / 3.0 }).collect()
}
fn rsi(b: &[Bn], n: usize) -> Vec<f64> {
    let mut r = crate::intraday_ep::Rsi::new(n);
    b.iter().map(|z| r.push(z.c).unwrap_or(f64::NAN)).collect()
}
/// +1 / -1 where the slow line is in its zone and the fast line turns back from beyond its threshold.
fn signals(b: &[Bn], osc: u8, alt: bool, th: f64) -> Vec<i8> {
    let (slow, fast, slo, flo) = match osc {
        1 => (fast_d(b, 45), fast_d(b, 7), 30.0, 10.0),
        3 => (rsi(b, if alt { 12 } else { 14 }), rsi(b, if alt { 4 } else { 5 }), 30.0, 30.0),
        _ => (raw_k(b, 75), raw_k(b, 50), 30.0, 12.0),
    };
    let flo = if th > 0.0 { th } else { flo };
    (0..b.len()).map(|k| {
        if k == 0 { return 0; }
        if slow[k] < slo && fast[k - 1] < flo && fast[k] > fast[k - 1] { 1 } else if slow[k] > 100.0 - slo && fast[k - 1] > 100.0 - flo && fast[k] < fast[k - 1] { -1 } else { 0 }
    }).collect()
}
/// Latest (resistance, support) of the day known at each bar's close; a point needs `n` lower highs (higher lows) on each side.
fn pivots(b: &[Bn], n: usize) -> Vec<(f64, f64)> {
    let (mut res, mut sup, mut start) = (f64::NAN, f64::NAN, 0);
    (0..b.len()).map(|k| {
        if b[k].first { res = f64::NAN; sup = f64::NAN; start = k; }
        if k >= start + 2 * n {
            let m = k - n;
            if (1..=n).all(|j| b[m].h > b[m - j].h && b[m].h > b[m + j].h) { res = b[m].h; }
            if (1..=n).all(|j| b[m].l < b[m - j].l && b[m].l < b[m + j].l) { sup = b[m].l; }
        }
        (res, sup)
    }).collect()
}
/// The Directional Day Filter at each bar's close: (line, direction); the direction is None until minute 60.
fn ddf(b: &[Bn], share: f64) -> Vec<(f64, Option<i8>)> {
    let (mut hi, mut lo, mut above, mut total, mut dir) = (f64::NEG_INFINITY, f64::INFINITY, 0usize, 0usize, None);
    b.iter().map(|z| {
        if z.first { hi = f64::NEG_INFINITY; lo = f64::INFINITY; above = 0; total = 0; dir = None; }
        for q in &z.m {
            if q.m < z.open + 5 { hi = hi.max(q.h); lo = lo.min(q.l); }
            else if dir.is_none() && q.m < z.open + 60 { total += 1; if q.c > (hi + lo) / 2.0 { above += 1; } }
        }
        let line = (hi + lo) / 2.0;
        if dir.is_none() && z.s >= z.open + 60 && total > 0 {
            let f = above as f64 / total as f64;
            dir = Some(if f >= share && z.c > line { 1 } else if f <= 1.0 - share && z.c < line { -1 } else { 0 });
        }
        (line, dir)
    }).collect()
}

/// Stop entry just beyond the latest point in direction `w`, protective stop beyond the opposite one.
fn pivot_entry(w: i8, c: f64, (res, sup): (f64, f64), off: f64) -> Option<(f64, f64, bool, f64)> {
    if w > 0 && res + off > c { Some((1.0, res + off, true, sup - off)) }
    else if w < 0 && sup - off < c { Some((-1.0, sup - off, false, res + off)) }
    else { None }
}
fn trail(d: f64, (res, sup): (f64, f64), off: f64) -> f64 { if d > 0.0 { sup - off } else if d < 0.0 { res + off } else { f64::NAN } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.c.len() { return Some(vec![]); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let tick = x.market_tick();
    let b = series(x, from, to, u("bar") as u16);
    let mkt = |d: f64| Plan { mkt: Some(d), ..NONE };
    let out = match id {
        "clfs_follow" => {
            let delay = g("delay") as u16;
            let (mut prev, mut day_open, mut done) = (0.0f64, f64::NAN, false);
            run_plans(x, &b, |k, _| {
                let z = &b[k];
                if z.first { day_open = z.o; done = false; }
                let mut pl = NONE;
                if !done && z.s >= z.open + delay { done = true; if prev != 0.0 { pl = mkt(prev); } }
                if z.last { prev = if z.c > day_open { 1.0 } else if z.c < day_open { -1.0 } else { 0.0 }; }
                pl
            })
        }
        "clfs_pctr_extreme" => {
            let r = raw_k(&b, u("len"));
            run_plans(x, &b, |k, _| {
                if b[k].first || k == 0 { return NONE; }
                if r[k - 1] <= 1e-9 && r[k] > 1e-9 { mkt(1.0) } else if r[k - 1] >= 100.0 - 1e-9 && r[k] < 100.0 - 1e-9 { mkt(-1.0) } else { NONE }
            })
        }
        "clfs_dual_osc" => {
            let s = signals(&b, u("osc") as u8, g("rsi_alt") > 0.5, g("fast_th"));
            run_plans(x, &b, |k, _| if s[k] != 0 { mkt(s[k] as f64) } else { NONE })
        }
        "clfs_window_pivot" => {
            let s = signals(&b, u("osc") as u8, false, 0.0);
            let pv = pivots(&b, u("n"));
            let (off, len) = (g("off") * tick, g("win").round() as usize);
            let (mut w, mut since) = (0i8, 0usize);
            run_plans(x, &b, |k, d| {
                let z = &b[k];
                if z.first { w = 0; }
                if s[k] != 0 { w = s[k]; since = k; }
                if len > 0 && k - since >= len { w = 0; }
                let mut pl = Plan { trail: trail(d, pv[k], off), ..NONE };
                if before_last_hour(z, &x.r[z.i]) && d != w as f64 { pl.ent[0] = pivot_entry(w, z.c, pv[k], off); }
                pl
            })
        }
        "clfs_four_step" => {
            let s = signals(&b, u("osc") as u8, false, 0.0);
            let (pv, f) = (pivots(&b, u("n")), ddf(&b, g("share")));
            let both = g("sideways") > 0.5;
            let mut w = 0i8;
            run_plans(x, &b, |k, d| {
                let z = &b[k];
                if z.first { w = 0; }
                if s[k] != 0 { w = s[k]; }
                let ok = match f[k].1 { Some(0) => both, Some(t) => t == w, None => false };
                let mut pl = Plan { trail: trail(d, pv[k], tick), ..NONE };
                if ok && before_last_hour(z, &x.r[z.i]) && d != w as f64 { pl.ent[0] = pivot_entry(w, z.c, pv[k], tick); }
                pl
            })
        }
        "clfs_counter" => {
            let s = signals(&b, u("osc") as u8, false, 0.0);
            let (pv, f) = (pivots(&b, 3), ddf(&b, g("share")));
            let (tgt, hold) = (g("target"), g("hold") as u16);
            let (mut w, mut held): (i8, Option<u16>) = (0, None);
            run_plans(x, &b, |k, d| {
                let z = &b[k];
                if z.first { w = 0; held = None; }
                if s[k] != 0 { w = s[k]; }
                let mut pl = Plan { tgt_off: tgt, ..NONE };
                if d == 0.0 {
                    held = None;
                    if f[k].1.is_some_and(|t| t != 0 && w == -t) { pl.ent[0] = pivot_entry(w, z.c, pv[k], tick).map(|e| (e.0, e.1, e.2, f64::NAN)); }
                } else {
                    let since = *held.get_or_insert(z.s);
                    if z.s >= since + hold { pl.mkt = Some(0.0); }
                }
                pl
            })
        }
        "clfs_sideways" => {
            let s = signals(&b, u("osc") as u8, false, 0.0);
            let f = ddf(&b, g("share"));
            run_plans(x, &b, |k, d| {
                let (line, dir) = f[k];
                if dir != Some(0) { return NONE; }
                let mut pl = NONE;
                if d != 0.0 { pl.tgt = line; }
                let w = s[k] as f64;
                if w != 0.0 && w != d && w * (line - b[k].c) > 0.0 { pl.mkt = Some(w); pl.tgt = line; }
                pl
            })
        }
        _ => {
            let entry = u("entry");
            let f = ddf(&b, g("share"));
            let (s1, s2, s3) = (signals(&b, 1, false, 0.0), signals(&b, 2, false, 0.0), signals(&b, 3, false, 0.0));
            let pv = pivots(&b, 3);
            let (stop, after, all) = (g("stop"), g("minutes") as u16, g("confirm") > 1.5);
            let (mut hi, mut lo, mut done, mut st, mut rs, mut w) = (f64::NEG_INFINITY, f64::INFINITY, false, 0i8, 0i8, 0i8);
            run_plans(x, &b, |k, d| {
                let z = &b[k];
                if z.first { hi = f64::NEG_INFINITY; lo = f64::INFINITY; done = false; st = 0; rs = 0; w = 0; }
                if z.s <= z.open + after { hi = hi.max(z.h); lo = lo.min(z.l); }
                if s1[k] != 0 { st = s1[k]; }
                if s3[k] != 0 { rs = s3[k]; }
                let (line, Some(t)) = f[k] else { return NONE };
                let mut pl = NONE;
                if t == 0 { return pl; }
                let td = t as f64;
                if d != 0.0 { done = true; }
                match entry {
                    1 => if d == 0.0 && td * (z.c - line) > 0.0 { pl.ent[0] = Some((td, line, t < 0, line - td * stop)); },
                    2 => if !done && z.s >= z.open + after {
                        let level = if t > 0 { hi + tick } else { lo - tick };
                        if td * (level - z.c) > 0.0 { pl.ent[0] = Some((td, level, t > 0, f64::NAN)); }
                    },
                    _ => {
                        if s2[k] == t && if all { st == t && rs == t } else { st == t || rs == t } { w = t; }
                        if s2[k] == -t { w = 0; }
                        pl.trail = trail(d, pv[k], tick);
                        if d == 0.0 { pl.ent[0] = pivot_entry(w, z.c, pv[k], tick); }
                    }
                }
                pl
            })
        }
    };
    Some(out)
}

/// A new order is still allowed: the bar ends an hour or more before the close (13:00 on NYSE half days).
fn before_last_hour(z: &Bn, day: &crate::Row) -> bool {
    let close = if !day.ticker.starts_with("NIFTY") && crate::nyse_early::early_close(&day.date) { 13 * 60 } else { z.close };
    z.s + 60 <= close
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bar(k: usize, h: f64, l: f64) -> Bn {
        Bn { i: 0, s: 572 + 2 * k as u16, o: l, h, l, c: h, m: vec![], first: k == 0, last: false, open: 570, close: 960 }
    }
    #[test]
    fn last_hour_of_a_half_day_is_before_13() {
        let day = |date: &str| crate::Row { ticker: "SPY".into(), date: date.into(), open: 1., high: 1., low: 1., close: 1., volume: None };
        let mut z = bar(0, 1., 1.);
        z.s = 722;
        assert!(before_last_hour(&z, &day("2001-07-02")) && !before_last_hour(&z, &day("2001-07-03")));
    }
    #[test]
    fn pivot_is_known_n_bars_after_its_bar() {
        let b: Vec<Bn> = [10., 11., 13., 12., 11.].iter().enumerate().map(|(k, &h)| bar(k, h, h - 1.)).collect();
        let p = pivots(&b, 2);
        assert!(p[3].0.is_nan() && p[4].0 == 13.);
        assert_eq!(pivot_entry(1, 11., (13., 9.), 0.01), Some((1.0, 13.01, true, 8.99)));
        assert_eq!(catalogue().len(), IDS.len() + 3);
        assert!(IDS.iter().all(|id| params(id).is_some()));
    }
}
