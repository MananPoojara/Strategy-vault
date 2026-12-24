//! Dick Stoken, "The Great Cycle" (revised edition; book id `stoken`, catalogue row D015913), Chapter 13 "When to Buy and Sell" (pdf p.176-185, Table 13-1 pdf p.177): a long-only Dow
//! Jones Industrial Average timing rule by Kondratieff phase. Lane K6; R4 #748.2: compared with Table 13-1 on Norgate $DJI 1896-2020.
//! Reference authors/conv-1123/K6/stoken/ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "stoken";
const ID: &str = "stoken_dow_cycle";

const NOTE: &str = "[Stated rule, audit read D015913 with 8 labelled readings (R4 #400, #474); R4 #748.2] Printed: a bear trend (p.176) is a fall of 16.5 percent or more from the trend high to the lowest close in a year. Buy, up wave: the close that breaks the low of the last bear trend that ended before the latest all-time high. Buy, down wave (p.179): a bear trend, a rally to the highest close in a year, then a close below that earlier bear-trend low; at the beginning of the down wave the broken low must itself be a five-year low. 'If the prior low that is broken is a five-year low ... investors could wait about three months before buying' (pdf p.181): on by default because the two Table 13-1 trades marked 'following take out of a 5-year low' (1932 and 1974) are only reproduced with it; wait = 0 buys the break itself. Sell, up wave (p.182-183): stage 1 until a new all-time high, stage 2 with a 16.5 percent break, a new all-time high begins stage 3; sell once in stage 3 and 49 months have passed since stage 2 began. Sell, down wave (p.183): 49 months after the absolute low, if the Dow is at a five-year high. 49 months are calendar months (p.183). Readings: (1) waves from the book's own dating (p.62 table: up 1897-1929, down 1929-1949, up 1949-1990), taken as whole years, up to 1929, down 1930-1949, up 1950-1989, down from 1990, a hindsight dating; (2) the trend high is the highest close since the last bear trend ended; (3) a bear trend ends at the highest close in a year (printed for the down-wave rally, read for the up wave too); (4) the absolute low is the lowest close since the buy; (5) a five-year low or high is over the last 1,260 sessions (fewer at the start of the loaded data); (6) 'about three months' is three calendar months; (7) 'at the beginning of the down wave' means until the first buy of that wave: from 1990 no break has qualified, so there has been no buy since; (8) the low to be broken at that point is the latest bear-trend low that is itself a five-year low, newer lows that are not are skipped. Compared on the Dow 1896-2020 (close only): six of the eight printed trades (bought 1921, 1932, 1942, 1949, 1962, 1974) have the printed buy day and price; the 1896 and 1907 trades are not reproduced (the book says they are read on the railroad stocks, and there is no history before 1896), and the run has one trade of its own, 1903-1916, in their place. On the Dow from 1970 the rule gives only one trade (1974-1989): one trade is no evidence that it works. No costs, no dividends.";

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
        p("wait", "Months waited after the break of a five-year low before buying (book: about 3; 0 = buy the break)", 3., 0., 6., 1.),
    ])
}

/// k calendar months after "yyyy-mm-dd", day kept (only compared with later dates, so an impossible day is harmless)
fn months_later(d: &str, k: i64) -> String {
    let m = d[5..7].parse::<i64>().unwrap_or(1) - 1 + k;
    format!("{:04}-{:02}-{}", d[..4].parse::<i64>().unwrap_or(0) + m.div_euclid(12), m.rem_euclid(12) + 1, &d[8..10])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (fall, months, wave_end) = (g("fall", 16.5) / 100., g("months", 49.), g("wave_end", 1989.));
    let wait = g("wait", 3.).round().max(0.) as i64;
    let n = to + 1; let c = &x.c[..n];
    let yr: Vec<f64> = (0..n).map(|i| x.r[i].date[..4].parse::<f64>().unwrap_or(0.)).collect();
    let k = months.round() as i64; // calendar months (pdf 183: "49 months")
    let five = |i: usize| c[i] <= c[i.saturating_sub(1260)..=i].iter().cloned().fold(f64::MAX, f64::min);
    let mut due: Option<String> = None; // buy date after a broken five-year low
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
        // printed p.62: US up waves 1897-1929 and 1949-1990, down wave 1929-1949
        let up_wave = yr[i] <= 1929. || (yr[i] >= 1950. && yr[i] <= wave_end);
        if up_wave { first_down_buy = true; }
        if pos.is_none() {
            if i >= from {
                // the broken low: up wave, the last completed bear-trend low before the latest all-time high; down wave, after a rally, the previous
                // bear-trend bottom (for the first buy of the wave, the last one that was itself a five-year low)
                let broken = if up_wave { lows.iter().rev().find(|(bi, _)| *bi < ath_i).copied() }
                    else if was_rally { lows.iter().rev().find(|(bi, _)| !first_down_buy || five(*bi)).copied() } else { None };
                let mut buy = due.as_ref().map_or(false, |d| x.r[i].date >= *d);
                if let (None, Some((bi, l))) = (&due, broken) {
                    if c[i] < l && c[i - 1] >= l {
                        if wait > 0 && five(bi) { due = Some(months_later(&x.r[i].date, wait)); was_rally = false; } else { buy = true; }
                    }
                }
                if buy {
                    pos = Some(i); stage = 1; st2_start = i; st2_peak = 0.; abs_low = c[i]; abs_low_i = i;
                    if !up_wave { first_down_buy = false; }
                    was_rally = false; due = None;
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
            if stage == 3 && x.r[i].date >= months_later(&x.r[st2_start].date, k) { sell = true; }
        } else {
            let hi5 = c[i.saturating_sub(1260)..i].iter().cloned().fold(f64::MIN, f64::max);
            if x.r[i].date >= months_later(&x.r[abs_low_i].date, k) && c[i] >= hi5 { sell = true; }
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
    label: "Stoken's Dow timing rule (The Great Cycle, Ch.13) is stated for the Dow Jones Industrial Average; it runs on the held DJIA from 1970 and on Norgate $DJI 1896-2020, with the book's own Kondratieff dating as a fixed phase switch",
    basis: "Stoken, The Great Cycle, Ch.13 pdf p.176-185; Table 13-1 partly reproduced on the long Dow; UNVERIFIED",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_year_low_break_waits_three_months() {
        let mut r = super::super::sctraub::tests::bars(600);
        for (i, b) in r.iter_mut().enumerate() {
            let c = match i { 0 => 100., 1..=299 => 80., 300 => 90., 301 => 110., 302..=309 => 105., _ => 70. };
            (b.open, b.high, b.low, b.close) = (c, c, c, c);
        }
        let x = Ctx::new(&r, &r, &[]);
        let entry = |wait: f64| { let mut p = Params::new(); p.insert("wait".into(), wait); p.insert("wave_end".into(), 2100.); run(ID, &x, 0, r.len() - 1, &p).unwrap()[0].legs[0].i };
        assert_eq!(entry(0.), 310);
        let due = months_later(&r[310].date, 3);
        assert_eq!(entry(3.), (0..r.len()).find(|&i| r[i].date >= due).unwrap());
        assert_eq!(months_later("1974-11-13", 3), "1975-02-13");
        assert_eq!(months_later("1942-04-28", 49), "1946-05-28");
    }
}
