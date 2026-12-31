//! Lane R2C (13 Nov 2026; authors/titles-1030/R2C.tsv; R4 #297 "up to two unstated details"; reader row authors/b1/BOOKS-GAP.tsv):
//! James Dicks, "Forex Trading Secrets: Trading Strategies for the Forex Market" (McGraw-Hill, 2009; research share 'Trading
//! Knowledge I/James Dicks - Forex Trading Secrets. Trading Strategies for the Forex Market/...pdf'; printed pages cited).
//! Book id `jdfts`. Coded: ch.15 'Basic Moving-Average Crosses' (EMA 5/13, p.263) as a daily declared application (R4 #67, #114).
//! Held (judgement): the 50 EMA + RSI + MACD 'all elements in alignment' entry (p.262-263, early signals read by eye), the gap
//! fade (waits for 'a consolidation pattern or a clear reversal signal', p.264), the daily high-low basket ('The entry will be
//! mostly discretionary', p.266). R4 #305 (1): the same calculation as the live wwwts_ema5_13, so the card is marked
//! "Duplicate of wwwts_ema5_13" (NotTestable, no ADMISSION) and counted once; run() is kept for the record and its test.
//! Lane K1 (31 Dec 2026, R4 #1274; READ2 rows 5792, 5796, 5801) added three daily cards: the 50 EMA cross with MACD (pp.262-263;
//! RSI is an early alert, not a condition), the Bollinger double bottom / top (pp.164-165) and the double-high lower close /
//! double-low higher close (p.150-151). Their signal_i is the bar on which the exit fired.
//! Independent reference: authors/titles-1030/R2Cw/r2c_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::atm03::{stdev, stop_dn, stop_up};
use super::msws::ema;
use super::tselhs::Book;

pub const REVIEWED: &[&str] = &["jdfts_ema5_13", "jdfts_ema50_macd", "jdfts_bb_double", "jdfts_dbhlc"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const DUP: &str = "Duplicate of wwwts_ema5_13 (R4 #305 (1)): James Dicks' EMA 5/13 cross (p.263) is the same calculation as the live card wwwts_ema5_13 (EMA 5 crossing EMA 13, long or short at the next open, reversing on the opposite cross); counted once, not run as a separate strategy";
const NOTE: &str = "Duplicate of wwwts_ema5_13 (R4 #305 (1)); not run twice. Readings kept for the record: [Adapted: 2 unstated details, R4 #297; unverified] EMA = exponential average of closes (alpha 2/(n+1), started at the first close of the data). A cross up = EMA 5 above EMA 13 at this close and at or below it at the previous close (cross down mirrored); the trade is opened at the next bar's open, as printed. Unstated in the book: (1) the bar size - the book uses it 'for scalping in smaller time frames, such as 1 or 5 minutes'; vault reading: daily bars of indices, ETFs and stocks, US and India, as a declared application of a forex rule (R4 #67, #114). (2) the exit - the book gives only the two entries ('I open a long position ... I open a short position at the open of the next candle') and says the trade 'has to be tightly monitored'; vault reading: each opposite cross closes the trade and opens the other side at the same next open (always in after the first cross). The same EMA 5/13 calculation is on the WWW Trading System card (wwwts_ema5_13, which also exits on an equal close); this card is James Dicks's own printed rule. No performance figures are printed.";

pub fn catalogue() -> Vec<StrategyDef> {
    let card = |id, name, group, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "jdfts", rules, notes, claim: None };
    vec![card("jdfts_ema50_macd", "Dicks: close crosses the 50 EMA with MACD and signal on the same side of zero", "Basic Oscillator-Based Strategy (pp.262-263)",
        &["E|\"The price crosses down through the 50 EMA, and both the MACD and the signal MACD have crossed the zero line. I enter a short position on the next candle following the one that has closed below the 50 EMA.\" (p.263)",
          "X|No exit is printed; vault reading: the opposite signal reverses",
          "F|\"This strategy is quite simple and can be used in any time frame.\" (p.263) MACD 12, 26, 9 (p.262); RSI 14 gives an early alert only"],
        "Forex book: runs on indices, ETFs and stocks, US and India, are a declared application, on daily bars. Unstated (counted 3): (1) no exit is printed: the opposite signal closes and reverses at the next open; (2) the page shows the short side only: the long side is mirrored (close crosses above the 50 EMA, MACD and signal above zero); (3) 'both have crossed the zero line' is read as both beyond zero on the bar whose close crosses the average, not crossing zero on that bar. No signal is taken in the first 50 bars (average warm-up). No performance figures are printed."),
      card("jdfts_bb_double", "Dicks: Bollinger double bottom or top, confirmed at the middle band", "Bollinger Bands (pp.164-165)",
        &["E|\"When prices penetrate below the lower band and remain there, resting above the band, this is a signal for a long position, which will be confirmed when the price rises above the middle band.\" (the short side mirrored)",
          "X|No stop or exit is printed; vault reading: stop at the first low or high, exit after a close beyond the opposite band",
          "F|\"the second low or the second high has to remain above the bands\"; Bollinger 20 periods, 2 standard deviations"],
        "Forex book: runs on indices, ETFs and stocks, US and India, are a declared application, on daily bars. Long (short mirrored): a low under the lower band starts the setup and the lowest such low is the first low; the second low is a later one-bar pivot low above the lower band and above the first low; the first close above the 20-day average after it buys at the next open. A new penetration of the band starts again; a low under the first low cancels. Unstated (counted 4): (1) what makes the second low (one-bar pivot); (2) it is above the first low; (3) the stop, at the first low; (4) the exit, at the next open after a close above the upper band. No time limit; signals while in a position are ignored. No performance figures are printed."),
      card("jdfts_dbhlc", "Dicks: double-high lower close and double-low higher close", "Price-action patterns (p.151)",
        &["E|\"A double-high lower close (DBHLC) shows two sequential bars with the same high, the second bar closes lower than the first bar's low, and the direction is down, or bearish. Inversely, a bullish double-low higher close (DBLHC) will show two sequential bars with the same low, the close of the second bar is higher than the close of the first bar, and the direction is up.\"",
          "X|No stop or exit is printed; vault reading: stop beyond the two bars, held until the opposite pattern",
          "F|The two patterns are coded as printed; the bullish one is not the mirror of the bearish one"],
        "Forex book: runs on indices, ETFs and stocks, US and India, are a declared application, on daily bars. Unstated (counted 4): (1) 'the same' high or low: within 0.1 % of the first (0 = exactly equal); (2) entry at the next open; (3) the stop, at the higher of the two highs (short) or the lower of the two lows (long); no trade if the open is already beyond it; (4) the exit, at the next open after the opposite pattern. No performance figures are printed."),
      StrategyDef { id: "jdfts_ema5_13", name: "Dicks: EMA 5 crosses EMA 13, long or short at the next open, reversing on the opposite cross", group: "Basic Moving-Average Crosses (ch.15, p.263)",
        session: 0, dir: "Long/Short", status: Status::NotTestable(DUP), needs_volume: false, needs_vix: false, needs_series: &[], book: "jdfts",
        rules: &["E|\"I just plot a 5-period and a 13-period EMA on a chart and wait for a cross of both to happen. When the 5 EMA crosses upward above the 13 EMA, I open a long position at the open of the next candle; when the 5 EMA crosses downward below the 13 EMA, I open a short position at the open of the next candle.\" (p.263)",
            "X|No exit is printed: \"This is a very short-term strategy that has to be tightly monitored because changes on those small time frames occur very fast.\" (p.263); vault reading: the opposite cross reverses",
            "F|\"The 5/13 EMA cross is a very simple strategy that can be used for scalping in smaller time frames, such as 1 or 5 minutes.\" (p.263)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "jdfts_ema5_13" => Some(("jdfts_ema5_13", "Dicks EMA 5/13 cross", "Duplicate of wwwts_ema5_13")),
        "jdfts_ema50_macd" => Some(("jdfts_ema50_macd", "Dicks 50 EMA with MACD", "50 EMA cross with MACD beyond zero")),
        "jdfts_bb_double" => Some(("jdfts_bb_double", "Dicks Bollinger double bottom/top", "Bollinger double bottom or top")),
        "jdfts_dbhlc" => Some(("jdfts_dbhlc", "Dicks double high/low close", "Double-high lower close and double-low higher close")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| match id {
        "jdfts_ema5_13" => vec![p("fast", "Fast EMA, bars (book 5)", 5., 1., 50., 1.), p("slow", "Slow EMA, bars (book 13)", 13., 2., 100., 1.)],
        "jdfts_ema50_macd" => vec![p("len", "Price EMA, bars (book 50)", 50., 5., 200., 1.)],
        "jdfts_bb_double" => vec![p("len", "Band length, bars (book 20)", 20., 5., 100., 1.), p("sd", "Standard deviations (book 2)", 2., 0.5, 4., 0.1)],
        _ => vec![p("tol", "'Same' high or low, % (0 = exact)", 0.1, 0., 1., 0.05)],
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    match id {
        "jdfts_ema50_macd" => return Some(ema50_macd(x, from, to, p.get("len").copied().unwrap_or(50.).round().max(1.) as usize)),
        "jdfts_bb_double" => return Some(bb_double(x, from, to, p.get("len").copied().unwrap_or(20.).round().max(2.) as usize, p.get("sd").copied().unwrap_or(2.))),
        "jdfts_dbhlc" => return Some(dbhlc(x, from, to, p.get("tol").copied().unwrap_or(0.1) / 100.)),
        _ => {}
    }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let (f, s) = (ema(&x.c, g("fast", 5.)), ema(&x.c, g("slow", 13.)));
    let mut pos = Book::new();
    let mut next = 0.;
    for t in from..=to {
        if next != 0. { pos.enter(next, t, x.o[t], "open"); next = 0.; }
        if t == 0 || t == to { continue; }
        if f[t] > s[t] && f[t - 1] <= s[t - 1] { next = 1.; } else if f[t] < s[t] && f[t - 1] >= s[t - 1] { next = -1.; }
    }
    Some(pos.done(to, x.c[to]))
}

/// Close one trade: signal_i is the bar on which the exit fired.
fn shut(out: &mut Vec<Trade>, (d, ei, ep, _): (f64, usize, f64, f64), i: usize, sig: usize, px: f64, why: &str) {
    out.push(Trade { dir: d, legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: sig, open: why == "open", exits: vec![] });
}

/// Open position: (direction, entry bar, entry price, stop or NaN).
type Cur = Option<(f64, usize, f64, f64)>;

fn ema50_macd(x: &Ctx, from: usize, to: usize, len: usize) -> Vec<Trade> {
    let e = ema(&x.c, len);
    let macd: Vec<f64> = ema(&x.c, 12).iter().zip(ema(&x.c, 26)).map(|(a, b)| a - b).collect();
    let sig = ema(&macd, 9);
    let (mut out, mut cur, mut next): (Vec<Trade>, Cur, f64) = (vec![], None, 0.);
    for t in from..=to {
        if next != 0. && cur.map_or(true, |c| c.0 != next) {
            if let Some(c) = cur.take() { shut(&mut out, c, t, t - 1, x.o[t], "reversed"); }
            cur = Some((next, t, x.o[t], f64::NAN));
        }
        next = 0.;
        if t < len || t == to { continue; }
        if x.c[t] < e[t] && x.c[t - 1] >= e[t - 1] && macd[t] < 0. && sig[t] < 0. { next = -1.; }
        else if x.c[t] > e[t] && x.c[t - 1] <= e[t - 1] && macd[t] > 0. && sig[t] > 0. { next = 1.; }
    }
    if let Some(c) = cur { shut(&mut out, c, to, to, x.c[to], "open"); }
    out
}

fn bb_double(x: &Ctx, from: usize, to: usize, len: usize, k: f64) -> Vec<Trade> {
    let (m, sd) = (crate::connors::sma(&x.c, len), stdev(&x.c, len));
    // Per side s (+1 long, -1 short): price seen from that side, so "low" is the extreme against the trade.
    let low = |s: f64, i: usize| if s > 0. { x.l[i] } else { -x.h[i] };
    let band = |s: f64, i: usize| s * m[i] - k * sd[i];
    let (mut out, mut cur): (Vec<Trade>, Cur) = (vec![], None);
    // (first low, last penetration bar, second low seen)
    let mut set: [Option<(f64, usize, bool)>; 2] = [None, None];
    let (mut enter, mut leave): (Option<(f64, f64)>, bool) = (None, false);
    for t in from..=to {
        if leave { if let Some(c) = cur.take() { shut(&mut out, c, t, t - 1, x.o[t], "band"); } leave = false; }
        if let Some((d, stop)) = enter.take() {
            if d * (x.o[t] - stop) > 0. { cur = Some((d, t, x.o[t], stop)); }
        }
        if let Some(c) = cur {
            let hit = if c.0 > 0. { stop_dn(x, t, c.3) } else { stop_up(x, t, c.3) };
            if let Some(px) = hit { shut(&mut out, c, t, t, px, "stop"); cur = None; }
        }
        for (n, s) in [1f64, -1.].into_iter().enumerate() {
            if t == 0 || m[t].is_nan() { continue; }
            if low(s, t) < band(s, t) {
                set[n] = Some(match set[n] { Some((f, p, _)) if p == t - 1 => (f.min(low(s, t)), t, false), _ => (low(s, t), t, false) });
                continue;
            }
            let Some((first, pen, mut second)) = set[n] else { continue };
            if low(s, t) < first { set[n] = None; continue; }
            if t >= pen + 2 && t >= 2 && low(s, t - 1) < low(s, t - 2) && low(s, t - 1) <= low(s, t) && low(s, t - 1) > band(s, t - 1) && low(s, t - 1) > first { second = true; }
            set[n] = Some((first, pen, second));
            if second && s * (x.c[t] - m[t]) > 0. {
                set[n] = None;
                if cur.is_none() && t < to { enter = Some((s, s * first)); }
            }
        }
        if let Some(c) = cur { if t < to && c.0 * (x.c[t] - m[t]) > k * sd[t] { leave = true; } }
    }
    if let Some(c) = cur { shut(&mut out, c, to, to, x.c[to], "open"); }
    out
}

fn dbhlc(x: &Ctx, from: usize, to: usize, tol: f64) -> Vec<Trade> {
    let same = |a: f64, b: f64| (a - b).abs() <= tol * a.abs() + 1e-9;
    let (mut out, mut cur, mut next): (Vec<Trade>, Cur, Option<(f64, f64)>) = (vec![], None, None);
    for t in from..=to {
        if let Some((d, stop)) = next.take() {
            if cur.map_or(true, |c| c.0 != d) {
                if let Some(c) = cur.take() { shut(&mut out, c, t, t - 1, x.o[t], "reversed"); }
                if d * (x.o[t] - stop) > 0. { cur = Some((d, t, x.o[t], stop)); }
            }
        }
        if let Some(c) = cur {
            let hit = if c.0 > 0. { stop_dn(x, t, c.3) } else { stop_up(x, t, c.3) };
            if let Some(px) = hit { shut(&mut out, c, t, t, px, "stop"); cur = None; }
        }
        if t == 0 || t == to { continue; }
        if same(x.h[t - 1], x.h[t]) && x.c[t] < x.l[t - 1] { next = Some((-1., x.h[t].max(x.h[t - 1]))); }
        else if same(x.l[t - 1], x.l[t]) && x.c[t] > x.c[t - 1] { next = Some((1., x.l[t].min(x.l[t - 1]))); }
    }
    if let Some(c) = cur { shut(&mut out, c, to, to, x.c[to], "open"); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dicks_reverses_at_the_open_after_each_cross() {
        let r = super::super::sctraub::tests::bars(2500);
        let x = Ctx::new(&r, &r, &[]);
        let (f, s) = (ema(&x.c, 5), ema(&x.c, 13));
        let t = run("jdfts_ema5_13", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { let i = z.legs[0].i; assert_eq!(z.legs[0].px, x.o[i]); assert!(z.dir * (f[i - 1] - s[i - 1]) > 0. && z.dir * (f[i - 2] - s[i - 2]) <= 0.); }
        for w in t.windows(2) { assert_eq!(w[1].legs[0].i, w[0].exit_i); assert_eq!(w[1].dir, -w[0].dir); }
    }
    #[test]
    fn new_cards_trade_both_sides_and_date_the_exit_signal() {
        // noisy walk (LCG): the smooth sine bars give too few double bottoms
        let (mut z, mut c) = (7u64, 100f64);
        let r: Vec<crate::Row> = (0..6000).map(|i| {
            let mut u = || { z = z.wrapping_mul(6364136223846793005).wrapping_add(1); (z >> 40) as f64 / (1u64 << 24) as f64 };
            let o = c; c = (c * (1. + 0.04 * (u() - 0.5) - 0.0005 * (c - 100.) / 100.)).max(1.);
            let (h, l) = ((o.max(c) * (1. + 0.01 * u())).round(), (o.min(c) * (1. - 0.01 * u())).round());
            crate::Row { ticker: "T".into(), date: format!("{i:05}"), open: o as _, high: h.max(o).max(c) as _, low: l.min(o).min(c) as _, close: c as _, volume: None }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        for id in &REVIEWED[1..] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.), "{id} {}", t.len());
            for z in &t { let want = match z.reason.as_str() { "reversed" | "band" => z.exit_i - 1, _ => z.exit_i }; assert_eq!(z.signal_i, want, "{id}"); }
        }
    }
}
/// The three daily cards. No admission for jdfts_ema5_13: duplicate of wwwts_ema5_13 (R4 #305 (1)).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "jdfts" && def.id != "jdfts_ema5_13" && reviewed(def.id),
    label: "James Dicks, Forex Trading Secrets: forex rules with no printed test. Daily runs on indices, ETFs and stocks, US and India, are a declared application.",
    basis: "James Dicks, Forex Trading Secrets (McGraw-Hill 2009) pp.150-151, 164-165, 262-263; independent check authors/conv-1123/codesjdfts/ref.py",
};
