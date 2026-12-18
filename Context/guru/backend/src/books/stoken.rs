//! Dick Stoken, "The Great Cycle" (revised edition; book id `stoken`, catalogue row D015913), Chapter 13 "When to Buy and Sell" (pdf p.176-185, Table 13-1 pdf p.177): a long-only Dow
//! Jones Industrial Average timing rule by Kondratieff phase. Lane K6 (17 Dec 2026), lead ruling R4 #483: run on the held DJIA history (from 2 Jan 1970, the book's 1896-1990 table is
//! NOT compared) as a labelled shorter period. Reference authors/conv-1214/K6/stoken_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "stoken";
const ID: &str = "stoken_dow_cycle";

const NOTE: &str = "[Stated rule, audit read D015913 rules_found with 4 labelled readings (R4 #474); run on the held DJIA from 2 January 1970 (R4 ruling #483), a shorter period than the book's 1896-1990 Table 13-1, whose eight buys and sells are NOT compared] Bear trend (p.176): a fall of 16.5 percent or more from the trend high to the lowest close in a year. Buy, up wave: the close that breaks the low of the last bear trend that ended before the latest all-time high. Buy, down wave (p.179): a bear trend, a rally to the highest close in a year, then a close below that earlier bear-trend low; the first buy of the down wave must also be a five-year low. Sell, up wave (p.182-183): stage 1 until a new all-time high, stage 2 with a 16.5 percent break, a new all-time high begins stage 3; sell once in stage 3 and 49 months have passed since stage 2 began. Sell, down wave (p.183): 49 months after the absolute low, when the close is at a five-year high. Counted readings (4): (1) Kondratieff phase = the book's own dating, up wave until the end of 1989 and down wave from 1 January 1990 (p.144, 148: 'from about 1990'); (2) the trend high for the 16.5 percent fall = the highest close since the previous bear trend ended, a bear trend ends at the highest close in a year; (3) the absolute low = the lowest close since the buy, 49 months counted as 49 x 30.4375 days from it; (4) the five-year low or high = the lowest or highest close of the last 1,260 sessions, and the book's 'about three months' wait before a five-year-low buy is not taken. Buys and sells are at the close of the signalling day (Table 13-1 dates the buy on the break); long only, one unit, no dividends or costs. The sell is the text's 'think of selling' taken as the exit, as Table 13-1 does.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Stoken Great Cycle Dow timing: buy the break of the prior bear-trend low, sell 49 months into stage 3 or at a five-year high after the low", group: "Stoken · The Great Cycle", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|\"Any time the Dow Jones Industrial Average falls 16 1/2 percent or more and reaches the lowest level in a year we can consider it a bear trend.\" Up wave: \"the low of the bear trend prior to the last bull market high is the important prior low because, when it is broken, it tells us that we are near the low of a major bear market\" (p.176); down wave: a bear trend, a rally to the highest price in a year, then a break below the bottom of the previous bear trend (p.179).",
            "X|\"Once we are into the third stage and 49 months have passed since the beginning of the second stage, investors should think of selling\" (p.182-183); down wave: \"wait about 49 months from the absolute low ... If the Dow has reached at least a five-year high by this time investors should think of selling\" (p.183).",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("stoken", "Stoken Great Cycle", "Dow timing by Kondratieff phase")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("fall", "Bear-trend fall in percent (printed 16.5)", 16.5, 10., 30., 0.5),
        p("months", "Months before the sell (printed 49)", 49., 24., 72., 1.),
        p("wave_end", "Last year of the Kondratieff up wave (the book's own dating, 1989)", 1989., 1970., 2000., 1.),
    ])
}

fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400); let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (fall, months, wave_end) = (g("fall", 16.5) / 100., g("months", 49.), g("wave_end", 1989.));
    let n = to + 1; let c = &x.c[..n];
    let dy: Vec<f64> = (0..n).map(|i| days(&x.r[i].date) as f64).collect();
    let yr: Vec<f64> = (0..n).map(|i| x.r[i].date[..4].parse::<f64>().unwrap_or(0.)).collect();
    let span = months * 30.4375;
    // bear-trend bookkeeping
    let mut trend_peak = c[0]; // highest close since the last bear trend ended
    let mut in_bear = false; let mut bear_low = f64::MAX; let mut bear_low_i = 0usize;
    let mut lows: Vec<(usize, f64)> = Vec::new(); // completed bear-trend lows (trough bar, level)
    let (mut ath, mut ath_i) = (c[0], 0usize);
    let mut was_rally = false; // down wave: a rally to the highest close in a year after the last bear trend
    let mut first_down_buy = true;
    // position
    let mut pos: Option<usize> = None;
    let (mut stage, mut st2_start, mut st2_peak) = (1u8, 0usize, 0.0f64);
    let (mut abs_low, mut abs_low_i) = (f64::MAX, 0usize);
    let mut out = Vec::new();
    for i in 1..n {
        let lo252 = c[i.saturating_sub(252)..=i].iter().cloned().fold(f64::MAX, f64::min);
        let hi252 = c[i.saturating_sub(252)..i].iter().cloned().fold(f64::MIN, f64::max);
        let new_ath = c[i] > ath;
        // trend bookkeeping
        if !in_bear {
            if c[i] > trend_peak { trend_peak = c[i]; }
            if c[i] <= trend_peak * (1. - fall) && c[i] <= lo252 { in_bear = true; bear_low = c[i]; bear_low_i = i; }
        } else {
            if c[i] < bear_low { bear_low = c[i]; bear_low_i = i; }
            if c[i] > hi252 && i > 252 { // the bear trend ends at the highest close in a year
                lows.push((bear_low_i, bear_low)); in_bear = false; trend_peak = c[i]; was_rally = true;
            }
        }
        if new_ath { ath = c[i]; ath_i = i; }
        let up_wave = yr[i] <= wave_end;
        if pos.is_none() {
            if i >= from {
                // important prior low: the last completed bear-trend low that came before the latest all-time high
                let prior = lows.iter().rev().find(|(bi, _)| *bi < ath_i).map(|&(_, l)| l);
                let buy = if up_wave { prior.map_or(false, |l| c[i] < l && c[i - 1] >= l) }
                    else { let prev = lows.last().map(|&(_, l)| l); was_rally && prev.map_or(false, |l| c[i] < l && c[i - 1] >= l) && (!first_down_buy || c[i] <= c[i.saturating_sub(1260)..=i].iter().cloned().fold(f64::MAX, f64::min)) };
                if buy {
                    pos = Some(i); stage = 1; st2_start = i; st2_peak = 0.; abs_low = c[i]; abs_low_i = i;
                    if !up_wave { first_down_buy = false; }
                    was_rally = false;
                }
            }
            continue;
        }
        // in a position: stage tracking and sells
        if c[i] < abs_low { abs_low = c[i]; abs_low_i = i; }
        let e = pos.unwrap();
        let mut sell = false;
        if up_wave {
            match stage {
                1 => if new_ath { stage = 2; st2_start = i; st2_peak = c[i]; },
                2 => { if c[i] > st2_peak { st2_peak = c[i]; } if c[i] <= st2_peak * (1. - fall) { stage = 25; } }
                25 => if new_ath { stage = 3; },
                _ => {}
            }
            if stage == 3 && dy[i] - dy[st2_start] >= span { sell = true; }
        } else {
            let hi5 = c[i.saturating_sub(1260)..i].iter().cloned().fold(f64::MIN, f64::max);
            if dy[i] - dy[abs_low_i] >= span && c[i] >= hi5 { sell = true; }
        }
        if sell {
            out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i: i, exit_px: c[i], reason: "49 months".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
            pos = None;
        }
    }
    if let Some(e) = pos { if e < to { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); } }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "Stoken's Dow timing rule (The Great Cycle, Ch.13) is stated for the Dow Jones Industrial Average; it runs on the held DJIA from 1970 (a shorter period than the book's 1896-1990 table), with the book's own Kondratieff dating as a fixed phase switch",
    basis: "Stoken, The Great Cycle, Ch.13 pdf p.176-185; the book's 1896-1990 Table 13-1 is not compared; UNVERIFIED",
};
