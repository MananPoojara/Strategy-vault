//! Jack Schannep, *Dow Theory for the 21st Century* (Wiley 2008). Source + audit: library/jsdow/.
//! The Dow Theory rules need confirmation between averages (no engine path) and the timing indicator is undisclosed;
//! Live: the capitulation buy (with our own exit) and the Ch.11 yield-curve exit (R4 #1200 (5)).
use crate::books::apta::run_long;
use crate::books::atm03::{done, ema, finish, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jsdow";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir: "Long", status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    vec![
        d("jsdow_dow_classic", "Traditional Dow Theory buy/sell signals (B-1..B-4, S-1..)", "Part I · Ch 2 Signals described",
          NeedsData("the Dow Jones Transportation Average ($DJT) IS held (Norgate, daily); the data is not the block. Held on the rule: no engine path confirms one market with a second average yet, and the 'market lows'/'tops' that start each pattern are also judged, not defined"), &[
            "F|\"After a pullback, there is a bounce that must exceed 3 percent on either one of the averages to be meaningful\"; \"That is really the only hard-and-fast number in the Dow Theory\" (p.17)",
            "E|Classic buy (B-1): \"1. Market lows. 2. Bounce. 3. Pullback (hold above the lows). 4. Break up (above the bounce high)\" by both Industrials and Transports (p.18-19); variations B-2..B-4 (p.19-21); sells are the inverse (p.21-)",
        ], "Appendix A lists the signals since 1897. Patterns need a second average; with the DJIA alone the rule is a different rule."),
        d("jsdow_dt21", "Dow Theory for the 21st Century (two of DJIA, Transports, S&P 500)", "Part III · Ch 9 The heart of the theory",
          NeedsData("$DJT, $DJI and $SPX are all held (Norgate); the data is not the block, the two-of-three confirmation across averages has no engine path yet; a DJIA+S&P-only version would drop signals the book takes"), &[
            "E|\"Using the Dow Jones Industrials, Transports, and the S&P 500 Index with any two of the three indices confirming one another\"; \"Whenever either the Industrials or Transports confirm the S&P 500, then a signal is given ... the first to give a signal is the winner!\" (p.99)",
            "A|Scale-in: 25% at capitulation, 25% at a second capitulation, 25% on the 3% pullback, 25% at the bull-market definition, complete 100% on the buy signal (p.100-101)",
        ], "44 signals since 1957, 'average improvement 2.2 percent' per signal (p.101)."),
        StrategyDef { needs_series: &["DJ_INDUSTRIAL", "NYSE_COMP"], ..d("jsdow_capitulation", "Capitulation Indicator · DJIA, NYSE Composite and S&P all 10% under their 10-week average", "Part III · Ch 8 Capitulation", Live, &[
            "E|\"Market bottoms are identified when the divergence between the three major stock market indices is 10% below their respective ten-week, exponentially time-weighted moving averages ... The date used is the first day the level was attained\" (p.90)",
            "X|Our exit, not the book's: sell at the close 252 trading days after the buy (p.hold); the book sells on its Dow Theory and undisclosed timing signals",
        ], "Run it on SPY or the S&P 500: the run market's close is the S&P leg. Buy at the next open after the first day all three closes are at least 10% under their average. The average is the printed 10-week exponential average of weekly closes, with the running week at the day's close (p.avg 0 = the 50-day exponential average the page names as similar). One choice: the exit is OURS, after 252 days (p.hold): the book sells on its Dow Theory and undisclosed timing signals, and Table 8.3 gives 3, 6, 9 and 12-month results (p.93: +11.0%, +18.5%, +24.7%, +25.4%, S&P 500, 11 buys 1962-2002). A new buy needs the condition to have cleared first. Options (p.trigger, default 0 = the rule above; the same 252-day exit): the other capitulation readings of pp.103-105. 1 = the Dow and the S&P 500 both 20% or more below their own 200-day average (simple average, our choice). 2 = VIX close 42 or higher, first day of an episode. 3 = daily TRIN close 3.0 or higher, first day of an episode (held to February 2020). 4 = NYSE new 52-week lows above 15% of issues traded (advances + declines + unchanged, our denominator), on the second day, not within 21 trading days (our reading of a month) of the previous signal (held to February 2020).") },
        d("jsdow_sti", "Schannep Timing Indicator", "Part IV · Ch 10",
          NotTestable("construction not disclosed ('My CPA is privy to my indicator's very specific construction', p.125); uses Fed Funds and free-reserve data"), &[
            "F|\"When the positive or negative momentum trend reaches a 1 percent threshold of change\" plus a favorable/neutral/unfavorable monetary atmosphere (p.124)"], "Signal dates in tables 10.1-10.2 and Appendix D."),
        d("jsdow_composite", "All-Inclusive Composite Indicator", "Part V · Ch 13",
          NotTestable("combines the undisclosed Schannep Timing Indicator with Dow Theory (Transports) and capitulation (NYSE Composite)"), &[
            "E|\"When any one of the four possible buy or one of the three possible sell indicators occurs, you should follow it by committing one-half of your intended investment position\" (p.171)"], ""),
        d("jsdow_bull_bear_defs", "Bull (+19%) / bear (-16%) market definitions", "Ch 1, 5-8",
          NotTestable("definitions used inside the Composite, not a stand-alone trading rule (no instruction to trade on them alone)"), &[
            "F|\"My definition of a bear market is a drop of 16% on both the Dow Jones Industrial Average and the Standard & Poor's 500 Index ... a 19% rise in both ... my definition of a bull market\" (p.86-87)"], "Coded as the stand-alone buy and sell rule schdt_official (books/schdt.rs, D001169, the same Schannep book; the audit found the 19% / 16% rule used as buy and sell signals on pp.188, 197): count the book once."),
        d("jsdow_three_tops", "Three Tops and a Tumble (volume peak, inverted yield curve, consumer confidence)", "Part IV · Ch 11",
          NotTestable("warning conditions with no entry/exit rule; NYSE monthly volume and the Conference Board index are not held. The yield-curve part, which prints a trigger, is coded as jsdow_yield_exit"), &[
            "F|\"as the ratio ... reaches or exceeds 0.95 percent, the economy drops into an official recession\" (p.133); peaks separated by at least 32.5 points of consumer confidence (p.136)"], ""),
        StrategyDef { needs_series: &["DGS10", "DTB3"], ..d("jsdow_yield_exit", "Out of the market while the yield curve is flat or inverted (3-month over 10-year monthly ratio 0.95 or more)", "Part IV · Ch 11", Live, &[
            "E|Our choice (the book states a warning, not an order): be in the market, and buy back at the close of the first bar after a month whose ratio is below 0.95",
            "X|Sell at the close of the first bar after a month whose ratio is 0.95 or more: \"the monthly average 3 - month Treasury bill rate divided by the 10 - year Treasury bond yield ... as the ratio ... reaches or exceeds 0.95 percent, the economy drops into an official recession or at least a serious slowdown approximately a year later\" (p.132-133)",
            "F|\"A flattening or inverted yield curve points to a bear market and a coming recession. It usually leads by some six months on average\" (p.133)",
        ], "The book calls it a warning, not an order. Two choices are ours: (1) the warning is acted on by selling; (2) the market is bought back when a month's ratio is below 0.95 again. The ratio of a finished month is acted on at the close of the first bar of the next month (the month is not known earlier). Monthly averages are of FRED DTB3 and DGS10 daily prints.") },
        d("jsdow_bonus", "Bonus indicators (first trading day, Jan/Feb barometer, typical year, presidential cycle)", "Part IV · Ch 12",
          NotTestable("statistics, no exit: e.g. 'make your annual investment contribution on the first trading day of January' (p.148)"), &[
            "F|\"when both [January and February] close up in the same year ... the S&P 500 has closed the year higher than February month-end 22 of the 23 times\" (p.153)"], ""),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "jsdow_dow_classic" | "jsdow_dt21" => Some(("jsdow_dow", "Dow Theory", if id == "jsdow_dt21" { "21st century" } else { "Traditional" })),
        "jsdow_capitulation" | "jsdow_sti" | "jsdow_composite" | "jsdow_bull_bear_defs" => Some(("jsdow_composite", "Schannep composite components", "")),
        "jsdow_three_tops" | "jsdow_yield_exit" | "jsdow_bonus" => Some(("jsdow_other", "Schannep other indicators", "")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == "jsdow_yield_exit" { return Some(vec![p("ratio", "Out when the month's 3-month / 10-year ratio is at least this (0.95)", 0.95, 0.8, 1.2, 0.01)]); }
    (id == "jsdow_capitulation").then(|| vec![p("pct", "Each index this far below its average, % (10)", 10., 3., 20., 0.5), p("avg", "0 = 50-day exponential average, 1 = 10-week (weekly closes)", 1., 0., 1., 1.),
        p("hold", "Sell after trading days (our exit)", 252., 20., 756., 1.),
        p("trigger", "0 = three indices 10% under (p.90), 1 = Dow and S&P 20% under the 200-day, 2 = VIX 42, 3 = TRIN 3.0, 4 = NYSE new lows 15%", 0., 0., 4., 1.)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() || !p.keys().all(|k| schema.iter().any(|d| d.key == k)) { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    if id == "jsdow_yield_exit" { return yield_exit(x, from, to, g("ratio")); }
    let (cut, weekly, hold) = (1. - g("pct") / 100., g("avg") >= 0.5, g("hold").max(1.) as usize);
    let under = |v: &[f64]| -> Vec<bool> {
        let at: Vec<usize> = (0..v.len()).filter(|&i| v[i].is_finite()).collect();
        let own: Vec<f64> = at.iter().map(|&i| v[i]).collect();
        let avg = if weekly { weekly_ema10(&at.iter().map(|&i| x.r[i].date.as_str()).collect::<Vec<_>>(), &own) } else { ema(&own, 50) };
        let mut out = vec![false; v.len()];
        for (k, &i) in at.iter().enumerate() { out[i] = own[k] <= cut * avg[k]; }
        out
    };
    let hit = match g("trigger").round() as u8 {
        0 => {
            let (a, b, c) = (under(&x.c), under(x.series("DJ_INDUSTRIAL")?), under(x.series("NYSE_COMP")?));
            onsets((0..x.c.len()).map(|i| a[i] && b[i] && c[i]))
        }
        1 => {
            let (a, b) = (under200(&x.c), under200(x.series("DJ_INDUSTRIAL")?));
            onsets((0..x.c.len()).map(|i| a[i] && b[i]))
        }
        2 => onsets(x.series("VIX.Close")?.iter().map(|&v| v >= 42.)),
        3 => onsets(x.series("TRIN")?.iter().map(|&v| v >= 3.)),
        _ => {
            let s = |k: &str| x.series(k);
            let (low, up, dn, un) = (s("NYSE_NEW_LOWS")?, s("NYSE_ADV_DEC.Advances")?, s("NYSE_ADV_DEC.Declines")?, s("NYSE_ADV_DEC.Unchanged")?);
            second_day(&(0..x.c.len()).map(|i| low[i] / (up[i] + dn[i] + un[i]) > 0.15).collect::<Vec<_>>())
        }
    };
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for j in from.max(1)..=to {
        let i = j - 1;
        if let Some(t) = cur.take() {
            if j - t.legs[0].i >= hold { out.push(done(t, j, x.o[j], i, "holding period over")); } else { cur = Some(t); continue; }
        }
        if hit[i] { cur = Some(new_trade(1., j, x.o[j], "open")); }
    }
    finish(&mut out, cur, x, to);
    Some(out)
}
/// First bar of each run of true.
fn onsets(v: impl Iterator<Item = bool>) -> Vec<bool> {
    let mut was = false;
    v.map(|now| { let hit = now && !was; was = now; hit }).collect()
}
/// p.105: 20% or more below the 200-day simple average of the market's own closes.
fn under200(v: &[f64]) -> Vec<bool> {
    let at: Vec<usize> = (0..v.len()).filter(|&i| v[i].is_finite()).collect();
    let mut out = vec![false; v.len()];
    for k in 199..at.len() { out[at[k]] = v[at[k]] <= 0.8 * at[k - 199..=k].iter().map(|&i| v[i]).sum::<f64>() / 200.; }
    out
}
/// p.103-104: the second day of a run, unless the last signal was 21 bars ago or less.
fn second_day(v: &[bool]) -> Vec<bool> {
    let (mut out, mut last) = (vec![false; v.len()], None::<usize>);
    for i in 1..v.len() {
        if v[i] && v[i - 1] && !(i > 1 && v[i - 2]) && last.map_or(true, |l| i - l > 21) { out[i] = true; last = Some(i); }
    }
    out
}
/// p.132-133: a finished month's average bill / average 10-year yield, acted on at the next month's first close.
fn yield_exit(x: &Ctx, from: usize, to: usize, limit: f64) -> Option<Vec<Trade>> {
    let (past, y) = crate::books::history(x, &["DGS10", "DTB3"])?; // R4 #933
    let old = crate::books::full_series("DGS10").into_iter().flat_map(|m| m.keys()).take(past).map(String::as_str);
    let dates: Vec<&str> = old.chain(x.r.iter().map(|r| r.date.as_str())).collect();
    let (mut at, mut ratio, mut bill, mut bond) = (vec![], vec![], 0., 0.);
    for i in 0..dates.len() {
        if i > 0 && dates[i][..7] != dates[i - 1][..7] {
            if i >= past && bond > 0. { at.push(i - past); ratio.push(bill / bond); } // both sums are over the same days
            (bill, bond) = (0., 0.);
        }
        if y[0][i].is_finite() && y[1][i].is_finite() { bond += y[0][i]; bill += y[1][i]; }
    }
    Some(run_long(x, &at, from, to, |k, _, held| {
        if held && ratio[k] >= limit - 1e-9 { Some(format!("3-month / 10-year ratio {:.2}: out", ratio[k])) }
        else if !held && ratio[k] < limit - 1e-9 { Some(format!("3-month / 10-year ratio {:.2}: in", ratio[k])) }
        else { None }
    }))
}
/// 10-week exponential average read on each day: the finished weeks' average stepped with that day's close.
fn weekly_ema10(dates: &[&str], v: &[f64]) -> Vec<f64> {
    let week = |d: &str| (crate::books::cbpst::day_number(d) + 3).div_euclid(7);
    let (k, mut seed, mut prev) = (2. / 11., Vec::new(), f64::NAN);
    (0..v.len()).map(|i| {
        let now = if prev.is_nan() { f64::NAN } else { prev + k * (v[i] - prev) };
        if i + 1 == v.len() || week(dates[i + 1]) != week(dates[i]) {
            if prev.is_nan() { seed.push(v[i]); if seed.len() == 10 { prev = seed.iter().sum::<f64>() / 10.; } } else { prev = now; }
        }
        now
    }).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn capitulation_option_triggers() {
        let v = [false, true, true, true, false, true, true];
        assert_eq!(super::onsets(v.into_iter()), [false, true, false, false, false, true, false]);
        assert_eq!(super::second_day(&v), [false, false, true, false, false, false, false]); // the second run is inside the month
        let mut c = vec![100.; 201];
        c[200] = 79.;
        assert!(super::under200(&c)[200] && !super::under200(&c)[199]);
    }
    #[test]
    fn only_the_reviewed_two_are_live() { assert!(super::catalogue().iter().all(|d| (d.status == crate::connors::Status::Live) == matches!(d.id, "jsdow_capitulation" | "jsdow_yield_exit"))); }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "jsdow" && matches!(def.id, "jsdow_capitulation" | "jsdow_yield_exit"),
    label: "Schannep reads the Dow, the NYSE Composite and the S&P 500 together; the rules run on SPY only (the S&P leg), with the Dow and NYSE Composite series or the two Treasury yields as inputs.",
    basis: "Jack Schannep, Dow Theory for the 21st Century (2008) Ch 8 p.90-93 and Ch 11 p.132-133; R4 #1075, #1200 (5)",
};
