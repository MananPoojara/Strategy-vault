//! Mark McRae, "Sure Fire Trading Plans" (surefiretradingplans.com, 2006, 138 pp. PDF). Book id `msftp`. Source:
//! research drive "USB HDD 2/tRADING KNO-2/Mark McRae - Surefire Trading Plans (surefiretradingplans.com)/", copied to
//! Books/Mark McRae/. Refs are the printed page numbers. All three trading plans are discretionary by the book's own
//! words (stops at "the nearest support", exits "depending on market conditions", "I just eyeball"), so every entry is
//! NotTestable, except Plan #2 (lane K5, 16 Dec 2026, audit D038518): its IDRB setup and Bollinger entry/exit are objective and it is a live card
//! (weekly IDRB, daily bands; ADMISSION below). `run` returns None for the other two.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "msftp";

pub const PLAN2: &str = "msftp_plan2_idrb_bollinger";
const P1: &str = "discretionary: the setup is \"a bullish or bearish candlestick pattern at or near a Pivot Level\" (no list or tolerance), the stop goes \"at the nearest resistance or support area of the candlestick formation\" and the trend is read from monthly/weekly/daily pivots without a rule (p.92); stochastic/RSI divergence is judged by eye (p.95-99); shown on short-period FX charts";
const NOTE_P2: &str = "[Printed trading plan; unverified] Plan #2 (pp.100-116): an inside day reversal bar (IDRB) on a higher time frame sets the direction, the entry is \"the first close above the upper Bollinger band\" (bullish) or \"below the lower Bollinger band\" (bearish) on the lower time frame (Bollinger 20, 2), \"Place your stop loss below the nearest support level after entry ... The middle band can be used for the initial stop loss if it makes more sense\" and \"If the move is thrusting and you are already in profit close the positions on the first close inside the Bollinger bands\" (p.108). 4 unstated choices (R4 #339), each a labelled reading: (1) time frames weekly for the IDRB and daily for the entry (the book allows monthly/weekly, weekly/daily and daily/intraday pairs); (2) the stop is the daily middle band (20-day average of the close) as a moving line, on each day its value of the previous close, hit intrabar from the day after entry, a worse open filling at the open; (3) the exit is the first daily close back inside the band while the close is above the entry (below it for shorts), the middle-band stop otherwise; (4) a setup is valid for one week, the week after the IDRB week (the book gives no longer window; param weeks widens it) or until the entry or the next IDRB; the entry is the first close outside the band after a close inside it, at that close. Bands use the population standard deviation. The higher time frame bands used \"just to give me some kind of direction\" (p.105) are not a stated condition and are not coded. The book prints no results (examples are forex charts, run here as a declared application on indices, ETFs and stocks).";
const P2: &str = "discretionary exits and stops: \"Place your stop loss below the nearest support level ... The middle band can be used for the initial stop loss if it makes more sense\"; \"If the move is thrusting ... close the positions on the first close inside the Bollinger bands. If the market is drifting then the middle band can be used\" (p.108); \"having to use your discretion about how to exit\" (p.110). Entries are on a lower (e.g. 1-hour) time frame as well";
const P3: &str = "discretionary by the book: \"This particular strategy is a lot more discretionary\" (p.117); the squeeze is \"when the 8 EMA comes very close to the 13 EMA\" - \"How close they should be I have never measured. I just eyeball\" (p.124); entry on \"the first solid bar\"; the trailing stop \"can be any one of the averages depending on market conditions\" (p.123)";

fn d(id: &'static str, name: &'static str, group: &'static str, why: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef {
        id, name, group, session: 0, dir: "Long/Short", status: Status::NotTestable(why),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules,
        notes: "Examples are 15-minute / 1-hour forex charts; the book gives no back-test results. Money management (2% risk), the 'Free Trade' scale-out (Bill Poulos, p.72-74, partial exits at an unstated 'modest' target) and the Fibonacci 'Taking Profits' essay (Neal Hughes, p.75-78) are guest commentary without a complete rule.",
        claim: None,
    }
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        d("msftp_plan1_pivot_candles", "Trading Plan #1: Pivot points with candlesticks", "p.79-99 · Trading Plan #1", P1, &[
            "F|\"Be aware of where the trend is as determined by the monthly, weekly and daily Pivot Points.\" (p.92)",
            "E|\"Look for a bullish or bearish candlestick pattern at or near a Pivot Level.\"; \"Enter on the first close above or below the candlestick formation.\" (p.92)",
            "X|\"Place your stop loss at the nearest resistance or support area of the candlestick formation.\"; \"Target the nearest Pivot Level.\" (p.92)",
            "F|Indicators for divergence: stochastic %K 15, 3, %D 3; RSI 14 (p.95-96)",
        ]),
        StrategyDef { id: "msftp_plan2_idrb_bollinger", name: "Trading Plan #2: Inside Day Reversal Bar on weekly bars, Bollinger Band entry on daily bars", group: "p.100-116 · Trading Plan #2", session: 0, dir: "Long/Short", status: Status::Live,
            needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|IDRB on the higher time frame (weekly bars here): an inside day (a lower high and a higher low than the bar before), then a bar with \"a lower high and a lower low than the ID bar for a bullish setup\" / \"a higher low and a higher high than the ID bar for a bearish setup\" (p.101); \"identify the IDRB on the weekly charts and trade the daily charts\"",
            "E|\"On the shorter time frame enter long on the first close above the upper Bollinger band and for short trades enter on the first close below the lower Bollinger band.\" Bollinger 20, 2 (p.104, 108); the bullish setup takes the long, the bearish setup the short",
            "X|\"If the move is thrusting and you are already in profit close the positions on the first close inside the Bollinger bands. If the market is drifting then the middle band can be used as the stop level.\" (p.108); the stop is the middle band"],
            notes: NOTE_P2, claim: None },
        d("msftp_plan3_rainbow_squeeze", "Trading Plan #3: Rainbow EMAs squeeze trade (and double squeeze)", "p.117-129 · Trading Plan #3", P3, &[
            "F|\"For short trades the 89 EMA should be below the 144 EMA\"; \"For long trades the 89 EMA should be above the 144 EMA\"; RSI(21) above 50 for longs / below 50 for shorts at entry and during the trade (p.123)",
            "E|\"A setup is identified when the 8 EMA comes very close to the 13 EMA forming a squeezing action.\"; \"The entry bar is the first solid bar in the direction of the trade\" (p.123)",
            "X|\"The stop loss is set initially above the nearest resistance ... Any one of the EMAs can also be used\"; \"Exit when your trailing stop loss is hit. Your trailing stop can be any one of the averages depending on market conditions. Generally the 55 EMA is a dependable trailing stop loss.\" (p.123)",
            "F|Double squeeze: a squeeze \"that has also just pierced the lower or upper Bollinger band but the whole setup remains above/below the 55 EMA, 89 EMA and the 144\" (p.127)",
        ]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let v = match id {
        "msftp_plan1_pivot_candles" => "Plan #1 pivots + candlesticks",
        "msftp_plan2_idrb_bollinger" => "Plan #2 IDRB + Bollinger",
        "msftp_plan3_rainbow_squeeze" => "Plan #3 rainbow squeeze",
        _ => return None,
    };
    Some(("msftp_plans", "McRae Sure Fire Trading Plans", v))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == PLAN2).then(|| vec![ParamDef { key: "weeks", label: "Setup validity after the IDRB week, weeks (unstated; 1 read)", def: 1., min: 1., max: 26., step: 1. }])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != PLAN2 || from >= to || to >= x.r.len() { return None; }
    let weeks = p.get("weeks").copied().filter(|v| v.is_finite() && *v >= 1.).unwrap_or(1.).round() as i64;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let (mut mid, mut up, mut lo) = (vec![f64::NAN; n], vec![f64::NAN; n], vec![f64::NAN; n]);
    for i in 19..n {
        let w = &c[i - 19..=i]; let m = w.iter().sum::<f64>() / 20.; let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.).sqrt();
        mid[i] = m; up[i] = m + 2. * sd; lo[i] = m - 2. * sd;
    }
    let mon = crate::day_number("2000-01-03");
    let wk = |i: usize| (crate::day_number(&x.r[i].date) - mon).div_euclid(7);
    let mut done: Vec<(f64, f64)> = vec![]; // completed weekly bars (high, low)
    let (mut cur_h, mut cur_l) = (h[0], l[0]);
    let mut setup: Option<(f64, i64)> = None; // direction, week index of the first week the setup can trade
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry px
    let mut out = vec![];
    for i in 1..=to {
        if wk(i) != wk(i - 1) {
            done.push((cur_h, cur_l)); cur_h = h[i]; cur_l = l[i];
            let m = done.len();
            if m >= 3 {
                let (a, b, d) = (done[m - 3], done[m - 2], done[m - 1]);
                if b.0 < a.0 && b.1 > a.1 {
                    if d.0 < b.0 && d.1 < b.1 { setup = Some((1., wk(i))); }
                    else if d.1 > b.1 && d.0 > b.0 { setup = Some((-1., wk(i))); }
                }
            }
        } else { cur_h = cur_h.max(h[i]); cur_l = cur_l.min(l[i]); }
        if let Some((d, e, ep)) = pos {
            if i > e {
                let st = mid[i - 1]; // R4 #978: the middle band line, as known before the open
                let (gap, hit) = if d > 0. { (o[i] <= st, l[i] <= st) } else { (o[i] >= st, h[i] >= st) };
                if gap || hit {
                    if e >= from { out.push(mk(d, e, ep, "close", i, if gap { o[i] } else { st }, "middle band stop", false, e)); }
                    pos = None;
                } else if (d > 0. && c[i] > ep && c[i] <= up[i]) || (d < 0. && c[i] < ep && c[i] >= lo[i]) {
                    if e >= from { out.push(mk(d, e, ep, "close", i, c[i], "close inside the bands", false, e)); }
                    pos = None;
                }
            }
        } else if let Some((d, w0)) = setup {
            if wk(i) - w0 >= weeks { setup = None; }
            else if up[i - 1].is_finite() {
                let fire = if d > 0. { c[i] > up[i] && c[i - 1] <= up[i - 1] } else { c[i] < lo[i] && c[i - 1] >= lo[i - 1] };
                if fire { pos = Some((d, i, c[i])); setup = None; }
            }
        }
    }
    if let Some((d, e, ep)) = pos { if e >= from { out.push(mk(d, e, ep, "close", to, c[to], "open", true, e)); } }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "msftp" && def.id == crate::books::msftp::PLAN2,
    label: "Mark McRae's Plan #2 is shown on forex charts and the vault holds no spot forex, so daily US and India indices, ETFs and stocks (weekly IDRB, daily bands) are a declared application.",
    basis: "Mark McRae, Sure Fire Trading Plans (2006), Trading Plan #2 pp.100-116",
};

#[cfg(test)]
mod plan2_tests {
    use super::*;
    use crate::Row;
    fn rows(n: usize) -> Vec<Row> {
        let (mut y, mut m, mut d, mut wd) = (2000i32, 1u32, 3u32, 0usize); // 2000-01-03 is a Monday
        let dim = |y: i32, m: u32| match m { 2 => if y % 4 == 0 { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 };
        let mut v = Vec::new();
        for i in 0..n {
            let q = 100. + 14. * ((i as f64) / 9.).sin() + 5. * ((i as f64) / 2.7).cos();
            let r = 1.0 + 3.0 * (((i / 5) as f64) / 1.7).sin().abs();
            v.push(Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: q, high: q + r, low: q - r, close: q, volume: None });
            let step = if wd == 4 { 3 } else { 1 }; wd = (wd + 1) % 5;
            for _ in 0..step { d += 1; if d > dim(y, m) { d = 1; m += 1; if m > 12 { m = 1; y += 1; } } }
        }
        v
    }
    #[test]
    fn plan2_runs_and_the_other_plans_do_not() {
        let r = rows(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(PLAN2, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in &t { assert!(z.dir == 1. || z.dir == -1.); assert!(z.exit_i >= z.legs[0].i); }
        assert!(t.iter().any(|z| z.reason == "middle band stop") || t.iter().any(|z| z.reason == "close inside the bands"));
        assert!(run("msftp_plan1_pivot_candles", &x, 0, 5, &Params::new()).is_none());
        // R4 #978: the stop is the middle band of the previous close, or the open beyond it
        // a random walk (the smooth series above never reaches its middle band after an entry)
        let mut r = rows(4000);
        let (mut seed, mut q) = (7u64, 100.0f64);
        for w in r.iter_mut() {
            let mut next = || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); (seed >> 40) as f64 / 16777216. };
            let o = q * (1. + 0.02 * (next() - 0.5));
            q = o * (1. + 0.04 * (next() - 0.5));
            (w.open, w.close, w.high, w.low) = (o, q, o.max(q) * (1. + 0.01 * next()), o.min(q) * (1. - 0.01 * next()));
        }
        let x = Ctx::new(&r, &r, &[]);
        let mut stops = 0;
        for z in run(PLAN2, &x, 0, r.len() - 1, &Params::from([("weeks".to_string(), 8.)])).unwrap().iter().filter(|z| z.reason == "middle band stop") {
            let k = z.exit_i;
            let m = x.c[k - 20..k].iter().sum::<f64>() / 20.;
            assert!((z.exit_px - m).abs() < 1e-9 || z.exit_px == x.o[k], "{k} {} {m}", z.exit_px);
            stops += 1;
        }
        assert!(stops > 0);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_owned_and_only_plan2_is_live() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("msftp_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NotTestable(_)) || s.id == super::PLAN2);
            assert!(super::family_of(s.id).is_some());
        }
        assert!(super::catalogue().iter().any(|s| s.id == super::PLAN2 && matches!(s.status, crate::connors::Status::Live)));
    }
}
