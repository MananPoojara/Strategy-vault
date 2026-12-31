//! Jacob Bernstein, "Cyclic Analysis in Futures Trading" (Wiley 1988; scan, 299 pdf pages; printed page =
//! pdf page - 6 in the body). Book id `jbcaf`. Source and checks: library/jbcaf/.
//! Most of the book is cycle analysis (time windows, cycle lengths), which is judgement. Two timing tools
//! are stated as stand-alone mechanical rules: the stochastic 25/75 guidelines (Ch.7, p.182-183, formula
//! Fig 7.1 p.177) and the 10-high / 8-low moving-average channel (Ch.9, p.211-214, Fig 9.8).
//! Fills at the signal bar's close (the book is silent on the order; a signal exists once the bar is complete).
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbcaf";

/// Rules admitted after the 2026-10-22 full reading (authors/bernstein/g1-admission/SOURCE-CONTRACT.md) and an
/// independent chronological Python ledger check. Futures chart examples: actual stocks, indices and ETFs are a
/// declared application. Close-only rules. Held: the cycle-window methods (judgement).
pub const REVIEWED: &[&str] = &["jbcaf_stoch_2575", "jbcaf_mac_10h8l"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, dir, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    vec![
        d("jbcaf_stoch_2575", "Slow stochastic 25/75 re-cross (14 bars, 1/3 smoothing)", "Ch.7 · The Stochastic Approach to Cycle Timing", "Long/Short", Live,
          &["F|\"%K raw = ((Close - Low n) / (High n - Low n)) x 100\"; \"%K = ((%K n-1 x 2) + %K raw) / 3\"; \"%D = ((%D n-1 x 2) + %K) / 3\" (Fig 7.1, p.177); \"1) Use the slow version of stochastics\"; \"2) A 14 period stochastic is best\" (p.186)",
            "F|\"Here are some of my guidelines for the use of stochastics as a timing tool (i.e. not necessarily in conjunction with cycles or seasonals)\" (p.182)",
            "E|\"(4) When stochastic has dropped to under 25% and when both indicators have turned back up over 25%, longs can be established.\" (p.183); \"(3) When %K & %D become oversold falling to 25% or lower ... no buying should yet be done\" (p.183)",
            "E|\"(5) When both stochastic indicators have exceeded or touched 75% thereafter falling under 75%, selling can begin, either of long positions or to establish short positions.\" (p.183)",
            "X|The opposite signal closes the position and reverses it (rule 5: 'either of long positions or to establish short positions')",
            "F|[Read, B] Set-up = %K and %D both <= 25 (>= 75) on one bar; trigger = the first later close with both > 25 (< 75). %K and %D start from the first raw value (seed not given)."],
          "Guidelines (1)-(2) (%K vs %D trend; buying 'on breaks to support', selling 'on rallies to resistance') need support/resistance judgement and are not coded; p.kd_exit=1 (not the default) also closes a long when %K < %D and a short when %K > %D (rule 1/2 reading). Differs from lkcpt_stoch2575 (TradeStation SlowK, %K only, 3-bar SMA smoothing) and jb624_pop (buys above 75). No results printed (Figs 7.6-7.12 are chart examples). Book markets: futures (T-bonds, S&P, soybean meal, cattle, ...); vault = index swap. Fill at the close of the bar that completes the signal (book silent on the order). Long/short stop-and-reverse; p.long_only=1 keeps only the longs. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the set-up is both %K and %D at or below 25 on one bar and the trigger the first later close with both above 25 [Read, B]; (2) %K and %D seed from the first raw value; (3) an opposite signal reverses the position; (4) the fill is at the close of the signal bar; (5) guidelines (1)-(2) are not coded (kd_exit off)."),
        d("jbcaf_mac_10h8l", "10-high / 8-low MA channel, two closes outside", "Ch.9 · Moving-Average Channel and Cycle Timing", "Long/Short", Live,
          &["F|\"10 period M.A. of highs\" and \"8 period M.A. of lows\" (Fig 9.6, p.211); \"The 10/8 channel technique\" (p.217); simple moving average (Fig 9.1, p.207)",
            "E|\"Buy signals are given when two successive closing prices are above the top of the channel; sell signals occur when two successive closings fall under the bottom of the channel.\" (Fig 9.8 caption, p.213)",
            "F|\"the system will so indicate by showing two successive price closings outside the channel (i.e., not touching either extreme of the channel, and not within the channel at all)\" (p.212)",
            "X|[Read, B] Sell signal = close the long and go short, buy signal = cover and go long (the charts show alternating B / S signals; book silent on reversing)"],
          "Differs from jb624_mac2_sar (6-2-4 MAC: whole bars outside the channel, 10-high/8-low); here two CLOSES outside. p.whole=1 is Bernstein, How to Trade the New Single Stock Futures p.164-165: two whole price bars above / below the channel, stop and reverse. Further bars outside in the same direction are not new signals. No results printed. Book markets: futures (T-bonds, S&P, soybean meal, cattle, ...); vault = index swap. Fill at the close of the bar that completes the signal (book silent on the order). Long/short stop-and-reverse; p.long_only=1 keeps only the longs. [Unstated choices, honest count 3 (R4 #400/#408)] (1) a sell signal closes the long and reverses short [Read, B]; (2) the fill is at the close of the bar completing the signal; (3) further bars outside in the same direction are not new signals."),
        d("jbcaf_cycles", "Cycle lengths, time windows, cycle tops and bottoms", "Ch.1-5, 13-15", "Long/Short",
          NotTestable("cycle lows/highs and their time windows are identified by eye ('the cycle method is still somewhat subject to interpretation', p.261); cycle data are futures (needs futures contracts)"),
          &["E|Enter at the time window of an expected cycle low / high with a timing signal (Ch.6-12)"], "Listed so the pipeline knows these pages were read."),
        d("jbcaf_basic_indicators", "Reversal signals R+/R-, KR+/KR-, 3H+/3L-, HLC/LHC, COH/COL", "Ch.6 · The Basic Indicators and Their Use", "Long/Short",
          NotTestable("defined exactly (p.172-175) but 'used only in the time frame of expected cycle turns' and 'must be used with stop losses or other risk limiting methods' with no size or exit (p.175)"),
          &["E|Upside reversal: L2 < L1 and C2 > C1 (p.174)", "E|3H+: current close higher than the highest of the last three closes, in a cycle low time window (p.175)"], "Listed so the pipeline knows these pages were read."),
        d("jbcaf_mao", "Moving average oscillators (MAO) and oscillator / MA crossovers", "Ch.10 · Moving Average Oscillators and Cycles", "Long/Short",
          NotTestable("no fixed lengths (5/21, 3/11, 13/21, 3/7, exponential versions shown, p.226-229); crossovers 'should ideally be employed during the time window top or bottom for given cycle' and entries at 'resistance and support levels' (p.231)"),
          &["E|\"Buy and sell signals of the oscillator/moving average combination are generated on crossovers\" (p.231)"], "Listed so the pipeline knows these pages were read."),
        d("jbcaf_mah_mal", "MAH / MAL cycle-top and cycle-low timing, support/resistance", "Ch.8-9 · Support, Resistance, Price Projections; MAH and MAL", "Long/Short",
          NotTestable("the MAH / MAL signal is the rule of the live card jbcaf_mac_10h8l (10-day high / 8-day low averages, two closes outside; only the chart timeframe differs, weekly Fig 9.9 and monthly Fig 9.8); the cycle expectations, support/resistance and price projections around it are judgement (p.217-223, Ch.8)"),
          &["E|\"Cycle lows are usually established as prices begin to make consecutive closes above the MAH value\" (p.220)"], "Listed so the pipeline knows these pages were read."),
        d("jbcaf_open_close5", "5-period open / 5-period close moving averages", "Ch.12 · Openings and Closings", "Long/Short",
          NotTestable("rule 4: 'most effective in conjunction with cycles, within the anticipated time frame of a cycle top or bottom'; rule 5: 'If a cycle is due to top or bottom but if no 5 open/5 close signal appears within the time window, no action is taken, and vice versa' (p.259) - the trade needs the cycle window (judgement)"),
          &["E|\"When the closing MA plot is greater than the opening MA plot, the trend has probably turned higher and the cycle has bottomed\" (p.259)"], "Listed so the pipeline knows these pages were read."),
        d("jbcaf_trendlines", "Cycles, trendlines and timing", "Ch.11", "Long/Short",
          NotTestable("trendlines drawn by eye"), &["E|Trendline breaks within cycle windows (Ch.11)"], "Listed so the pipeline knows these pages were read."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jbcaf_stoch_2575" => ("jbcaf_timing", "Bernstein cyclic timing tools", "Stochastic 25/75"),
        "jbcaf_mac_10h8l" => ("jbcaf_timing", "Bernstein cyclic timing tools", "10H/8L channel, 2 closes"),
        "jbcaf_cycles" | "jbcaf_basic_indicators" | "jbcaf_mao" | "jbcaf_mah_mal" | "jbcaf_open_close5" | "jbcaf_trendlines" =>
            ("jbcaf_nt", "Bernstein cyclic analysis (not testable)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jbcaf_stoch_2575" => vec![p("n", "Stochastic period", 14., 5., 40., 1.), p("lo", "Oversold level", 25., 5., 45., 5.), p("hi", "Overbought level", 75., 55., 95., 5.),
                                   p("long_only", "Long only (1) / long-short (0)", 0., 0., 1., 1.), p("kd_exit", "Also exit on %K/%D cross (rule 1-2 reading)", 0., 0., 1., 1.),
                                   p("lines", "Lines that must cross back: 2 = both, 1 = either one (glossary reading)", 2., 1., 2., 1.)],
        "jbcaf_mac_10h8l" => vec![p("h", "MA of highs", 10., 3., 30., 1.), p("l", "MA of lows", 8., 3., 30., 1.), p("k", "Successive closes outside", 2., 1., 5., 1.),
                                  p("long_only", "Long only (1) / long-short (0)", 0., 0., 1., 1.),
                                  p("whole", "Whole bars outside, not closes (0/1; Bernstein 2002 p.165)", 0., 0., 1., 1.)],
        _ => return None,
    })
}

/// Bernstein's slow stochastic (Fig 7.1): raw %K over n bars, %K and %D smoothed (2*prev + new)/3.
pub fn stoch_bern(x: &Ctx, n: usize) -> (Vec<f64>, Vec<f64>) {
    let len = x.c.len();
    let (mut k, mut d) = (vec![f64::NAN; len], vec![f64::NAN; len]);
    let (mut pk, mut pd) = (f64::NAN, f64::NAN);
    for i in 0..len {
        if i + 1 < n { continue; }
        let (mut hh, mut ll) = (f64::MIN, f64::MAX);
        for j in i + 1 - n..=i { hh = hh.max(x.h[j]); ll = ll.min(x.l[j]); }
        let raw = if hh > ll { (x.c[i] - ll) / (hh - ll) * 100. } else { 50. };
        pk = if pk.is_finite() { (pk * 2. + raw) / 3. } else { raw };
        pd = if pd.is_finite() { (pd * 2. + pk) / 3. } else { pk };
        k[i] = pk; d[i] = pd;
    }
    (k, d)
}

fn trade(dir: f64, i: usize, px: f64) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}

/// Event machine: `sig[i]` = Some(+1/-1) wanted side (a signal); optional `fl`/`fs` = close a long / short.
/// History before `from` is simulated; only trades entered inside the window are reported.
pub fn machine(x: &Ctx, from: usize, to: usize, sig: &[Option<i8>], flat: Option<(&[bool], &[bool])>, long_only: bool, why: [&str; 3]) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: i8 = 0;
    let mut cur: Option<Trade> = None;
    let close = |mut t: Trade, i: usize, w: &str| { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = w.into(); t };
    for i in 0..=to {
        if let Some(s) = sig[i] {
            if s != pos {
                if let Some(t) = cur.take() { out.push(close(t, i, if s > 0 { why[0] } else { why[1] })); }
                pos = if s < 0 && long_only { 0 } else { s };
                if pos != 0 && i >= from && i < to { cur = Some(trade(pos as f64, i, x.c[i])); }
            }
            continue;
        }
        if let Some((fl, fs)) = flat {
            if (pos > 0 && fl[i]) || (pos < 0 && fs[i]) {
                if let Some(t) = cur.take() { out.push(close(t, i, why[2])); }
                pos = 0;
            }
        }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("10-bar MA of highs", "{h}-bar MA of highs"), ("8-bar MA of lows", "{l}-bar MA of lows")]);
    if let Some(k) = p.get("k").filter(|&&v| id == "jbcaf_mac_10h8l" && v != 2.0) { for t in &mut out { t.reason = t.reason.replace("two closes", &format!("{k} closes")); } }
    crate::books::relabel::apply(&mut out, p, params(id), &[("back above 25 (after both <= 25)", "back above {lo} (after both <= {lo})"), ("back below 75 (after both >= 75)", "back below {hi} (after both >= {hi})"), ("one line back above 25", "one line back above {lo}"), ("one line back below 75", "one line back below {hi}")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    let n = x.c.len();
    if n == 0 || from > to || to >= n { return Some(vec![]); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(1.) as usize;
    let long_only = g("long_only") >= 0.5;
    Some(match id {
        "jbcaf_stoch_2575" => {
            let (k, d) = stoch_bern(x, u("n"));
            let (lo, hi) = (g("lo"), g("hi"));
            let (mut arm_b, mut arm_s) = (false, false);
            let mut sig = vec![None; n];
            // a reading within float noise of a level counts as at the level
            let gt = |a: f64, b: f64| a - b > 1e-9 * b.abs();
            for i in 0..n {
                if !(k[i].is_finite() && d[i].is_finite()) { continue; }
                if arm_b && gt(k[i], lo) && gt(d[i], lo) { sig[i] = Some(1); arm_b = false; }
                else if arm_s && gt(hi, k[i]) && gt(hi, d[i]) { sig[i] = Some(-1); arm_s = false; }
                if !gt(k[i], lo) && !gt(d[i], lo) { arm_b = true; }
                if !gt(hi, k[i]) && !gt(hi, d[i]) { arm_s = true; }
            }
            if g("lines") < 1.5 {
                // glossary: "one or both crosses" is enough, so the cross itself shows the line was beyond the level
                for i in 1..n {
                    let up = |v: &[f64]| v[i - 1].is_finite() && !gt(v[i - 1], lo) && gt(v[i], lo);
                    let dn = |v: &[f64]| v[i - 1].is_finite() && !gt(hi, v[i - 1]) && gt(hi, v[i]);
                    sig[i] = if up(&k) || up(&d) { Some(1) } else if dn(&k) || dn(&d) { Some(-1) } else { None };
                }
            }
            let kd = g("kd_exit") >= 0.5;
            // rule 1/2 option: flat when %K is on the wrong side of %D for the open position
            let flat_l: Vec<bool> = (0..n).map(|i| k[i] < d[i]).collect();
            let flat_s: Vec<bool> = (0..n).map(|i| k[i] > d[i]).collect();
            machine(x, from, to, &sig, kd.then_some((&flat_l[..], &flat_s[..])), long_only,
                    [if g("lines") < 1.5 { "one line back above 25" } else { "both lines back above 25 (after both <= 25)" },
                     if g("lines") < 1.5 { "one line back below 75" } else { "both lines back below 75 (after both >= 75)" }, "%K crossed %D against the position"])
        }
        "jbcaf_mac_10h8l" => {
            let (mh, ml) = (sma(&x.h, u("h")), sma(&x.l, u("l")));
            let kk = u("k");
            let mut sig = vec![None; n];
            let mut last: i8 = 0;
            for i in 0..n {
                if i + 1 < kk { continue; }
                // a close within float noise of the average touches it (not outside)
                let (lo, hi) = if g("whole") >= 0.5 { (&x.l, &x.h) } else { (&x.c, &x.c) }; // R4 #1266 row 5582
                let above = (i + 1 - kk..=i).all(|j| mh[j].is_finite() && lo[j] - mh[j] > 1e-9 * mh[j].abs());
                let below = (i + 1 - kk..=i).all(|j| ml[j].is_finite() && ml[j] - hi[j] > 1e-9 * ml[j].abs());
                let s = if above { 1 } else if below { -1 } else { 0 };
                if s != 0 && s != last { sig[i] = Some(s); last = s; }
            }
            machine(x, from, to, &sig, None, long_only, if g("whole") >= 0.5 { ["two whole bars above the 10-bar MA of highs", "two whole bars below the 8-bar MA of lows", ""] } else { ["two closes above the 10-bar MA of highs", "two closes below the 8-bar MA of lows", ""] })
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn smoothing_by_hand() {
        // (2*prev + new)/3 with prev 30, raw 60 -> 40 ; %D (2*20 + 40)/3 = 26.67
        let (pk, pd, raw) = (30.0f64, 20.0f64, 60.0f64);
        let k = (pk * 2. + raw) / 3.;
        let d = (pd * 2. + k) / 3.;
        assert!((k - 40.).abs() < 1e-12 && (d - 80. / 3.).abs() < 1e-12);
    }
    #[test]
    fn one_line_fires_no_later_than_both() {
        // a fall that pins both lines under 25, then a rise: the faster %K crosses back first
        let r: Vec<crate::Row> = (0..60).map(|i| {
            let c = if i < 40 { 100. - i as f64 } else { 61. + 3. * (i - 39) as f64 };
            crate::Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c + 1., low: c - 1., close: c, volume: None }
        }).collect();
        let x = crate::connors::Ctx::new(&r, &r, &[]);
        let first = |lines: f64| {
            let p: crate::connors::Params = [("lines".to_string(), lines)].into_iter().collect();
            super::run("jbcaf_stoch_2575", &x, 0, 59, &p).unwrap().iter().find(|t| t.dir > 0.).unwrap().legs[0].i
        };
        assert!(first(1.) < first(2.));
    }
}
