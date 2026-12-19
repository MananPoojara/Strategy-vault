//! Clive M. Corcoran, "Long/Short Market Dynamics: Trading Strategies for Today's Markets" (Wiley 2007; catalogue row D041856). Book id `corlsh`.
//! Ch.8 Correlation and Convergence, the GM/Ford pairs trade (printed pp.188-190, note 10 p.331): ratio = the weekly closing price of GM divided by that of Ford, with a 50-week simple moving average and Bollinger
//! bands at two 50-week standard deviations; "when the ratio falls below the -2 STD band ... the cheaper of the pair, GM, should be purchased as a long holding and the more expensive, Ford, should be taken as a short
//! position"; the exit is "the crossover point" of the ratio and its moving average, the mirror trade above +2 STD; equal dollar amounts ($100 000) in each leg. Lane K3 (16 Dec 2026).
//! Runs on the two-leg spread account (crate::spread), the stocks read from the vault's S&P 500 basket files through books::vanvliet::PAIRS.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::spread::{self, Leg};

pub const BOOK: &str = "corlsh";
pub const PAIR: &str = "corlsh_gmf_pair";
pub const HIK: &str = "corlsh_hikkake";
const A: &str = "GM";
const B: &str = "F";

const HNOTE: &str = "[Counted unstated choices, 4 (R4 #339/#373/#400)] Printed (Ch.5, pdf pp.130 and 134 (printed 121 and 125), Hikkake after Dan Chesler): an inside day is a bar with a higher low and a lower high than the bar before; if the next bar has a higher low and a higher high than the inside day, \"if price falls below the low on the inside day then one goes short with a stop above the high of the subsequent day\"; the example fills at the inside-day low and stops above the next bar's high. (1) The bullish mirror (a next bar with a lower low and lower high, buy above the inside-day high, stop below the next bar's low) is implied, not printed, and is run. (2) The entry is a standing stop order that stays until it fills, until the stop level is traded through first (setup failed) or until a newer setup replaces it; a gap through the level fills at the open. (3) No profit target or time exit is printed: the position is held until its stop or until the opposite setup fills, which reverses it at that fill. (4) If the entry bar also trades through the stop the trade is stopped in that bar.";
const NOTE: &str = "[4 counted unstated choices (#339/#400) + declared data adaptation (#340)] Printed: the ratio of the weekly closes GM / Ford, its 50-week simple moving average and bands at two 50-week standard deviations; enter long GM and short Ford when the ratio first falls below the lower band, the mirror (short GM, long Ford) above the upper band; exit when the ratio crosses back through its moving average; equal dollars in each leg ($100 000, p.189). Chosen: (1) a week is the last common trading day of each calendar week and every decision and fill is at that weekly close (the book's fills are weekly closes: GM $44.56 and Ford $14.61 on 19 April 2004); (2) the standard deviation is the population standard deviation of the last 50 weekly ratios (Bollinger's), the bands use the current week's ratio in the window; (3) among the book's exits the moving-average crossover is run (the printed alternative is the fixed 2.5 / 3.5 ratio levels, which are chart readings of a 2004-06 chart and not a rule for other years); (4) one position at a time, equal dollars at the entry close with no rebalancing, no costs. Declared adaptation: the vault holds Ford from 1956 but General Motors only as the post-bankruptcy company from 2010-11-18 (the 2004-06 company of the book's trade is not in the data), so the pair runs from 2010-11-18 on the SPY calendar with the stocks read from the S&P 500 basket files; the book's own 2004 trade cannot be reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    let hik = StrategyDef { id: HIK, name: "Hikkake: inside day then a higher-high higher-low bar, stop entry through the inside-day extreme, stop beyond the next bar", group: "Alignments and divergences", session: 0,
        dir: "Long/Short", status: Status::NotTestable("held by R4 #175: on actual stocks the entry bar reaches the stop beyond the bar after the inside day in more than 5% of trades (limit 5%), so the order of the stop entry and the stop inside the daily bar decides those trades and daily bars cannot settle it"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Current low > Previous low and Current high < Previous high\" is the inside day; the bearish version needs a further bar with a higher low and higher high than the inside day (Ch.5, Hikkake)",
            "E|\"if price falls below the low on the inside day then one goes short\"; the bullish mirror buys above the inside-day high (implied)",
            "X|\"with a stop above the high of the subsequent day to the inside day\"; no profit exit is printed (held to the stop or the opposite setup)",
        ],
        notes: HNOTE, claim: None };
    vec![hik, StrategyDef { id: PAIR, name: "GM/Ford weekly price ratio pairs trade: enter beyond +/-2 STD of the 50-week average, exit at the average", group: "Correlation and convergence", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Ratio = the weekly closing price of GM divided by that of Ford, with its 50-week simple moving average and Bollinger bands at plus and minus two 50-week standard deviations (p.189)",
            "E|\"when the ratio falls below the -2 STD band it suggests that the cheaper of the pair, in this case GM, should be purchased as a long holding and the more expensive of the pair, Ford, should be taken as a short position\"; the mirror: short GM and buy Ford above the +2 STD band (p.189-190)",
            "X|Exit \"at the crossover point of the moving averages\" (the ratio crossing its moving average); $100 000 committed to each leg (p.190, note 10 p.331)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == HIK { Some(("corlsh", "Corcoran Hikkake", "inside day, stop entry through its extreme")) } else { (id == PAIR).then_some(("corlsh", "Corcoran GM/Ford pairs", "ratio beyond 2 STD, exit at the average")) } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != PAIR { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Weeks of the moving average and the standard deviation (printed 50)", 50., 10., 100., 5.), p("k", "Band width in standard deviations (printed 2)", 2., 1., 3., 0.5)])
}
pub fn is_pair(id: &str) -> bool { id == PAIR }

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> {
    use crate::connors::{Leg as TLeg, Trade};
    if id != HIK || from >= to || to >= x.r.len() { return None; }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    // position: dir, entry bar, entry px, stop; pending: dir, entry level, stop level
    let mut pos: Option<(f64, usize, f64, f64)> = None;
    let mut pend: Option<(f64, f64, f64)> = None;
    let push = |out: &mut Vec<Trade>, d: f64, e: usize, px: f64, t: usize, f: f64, why: &str| out.push(Trade { dir: d, legs: vec![TLeg { i: e, px, w: 1.0 }], exit_i: t, exit_px: f, reason: why.into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
    for t in 2..=to {
        if let Some((d, e, px, s)) = pos {
            let hit = if d > 0. { l[t] <= s } else { h[t] >= s };
            if hit { let gap = if d > 0. { o[t] <= s } else { o[t] >= s }; push(&mut out, d, e, px, t, if gap { o[t] } else { s }, "stop beyond the bar after the inside day"); pos = None; }
        }
        if let Some((d, lvl, s)) = pend {
            let failed = if d > 0. { l[t] <= s && h[t] < lvl } else { h[t] >= s && l[t] > lvl };
            let gap_fail = if d > 0. { o[t] <= s } else { o[t] >= s };
            let trig = if d > 0. { h[t] >= lvl } else { l[t] <= lvl };
            if gap_fail || failed { pend = None; }
            else if trig {
                let px = if d > 0. { o[t].max(lvl) } else { o[t].min(lvl) };
                pend = None;
                if let Some((pd, e, ppx, _)) = pos { if pd != d { push(&mut out, pd, e, ppx, t, px, "opposite Hikkake"); pos = None; } }
                if pos.is_none() && t >= from {
                    let st = if d > 0. { l[t] <= s } else { h[t] >= s };
                    if st { push(&mut out, d, t, px, t, s, "stop beyond the bar after the inside day"); } else { pos = Some((d, t, px, s)); }
                }
            }
        }
        // the close: an inside day at t-1 followed by this bar
        if l[t - 1] > l[t - 2] && h[t - 1] < h[t - 2] {
            if l[t] > l[t - 1] && h[t] > h[t - 1] { pend = Some((-1., l[t - 1], h[t])); }
            else if l[t] < l[t - 1] && h[t] < h[t - 1] { pend = Some((1., h[t - 1], l[t])); }
        }
    }
    if let Some((d, e, px, _)) = pos { out.push(Trade { dir: d, legs: vec![TLeg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

/// Spread positions (None = not this rule; Err = not on this context or data missing).
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == PAIR).then(|| pair(x, from, to, p)) }

fn days(d: &str) -> Option<i64> {
    let y: i64 = d.get(0..4)?.parse().ok()?; let m: i64 = d.get(5..7)?.parse().ok()?; let dd: i64 = d.get(8..10)?.parse().ok()?;
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400); let yoe = yy - era * 400; let doy = (153 * mm + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the GM/Ford pairs trade holds two actual stocks and runs only on the SPY calendar (the index ETF is the calendar and the benchmark, the trades are GM and Ford)".into());
    }
    let miss = |s: &str| format!("needs_data: the {s} stock prices are not loaded in this engine (pair {A}/{B}); no price is filled in");
    let (pa, pb) = (x.series(&super::vanvliet::pair_key(A)).ok_or_else(|| miss(A))?, x.series(&super::vanvliet::pair_key(B)).ok_or_else(|| miss(B))?);
    let (n, kk) = (num(p, "n", 50.).round().max(2.) as usize, num(p, "k", 2.));
    let j = spread::joint(&[pa, pb, &x.c]);
    // weekly closes: the last common day of each Monday-based week
    let wk = |i: usize| (days(&x.r[i].date).unwrap_or(0) + 3).div_euclid(7);
    let mut wi: Vec<usize> = Vec::new(); // bar index of each week's last common day
    for (q, &i) in j.iter().enumerate() { if q + 1 == j.len() || wk(j[q + 1]) != wk(i) { wi.push(i); } }
    let ratio: Vec<f64> = wi.iter().map(|&i| pa[i] / pb[i]).collect();
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // (bar, dir, ratio at entry)
    let mk = |e: usize, xi: usize, dir: f64, why: String, open: bool| {
        let legs = [Leg { qty: 100. / pa[e], px: pa, base: pa, mult: 1. }, Leg { qty: -100. / pb[e], px: pb, base: pb, mult: 1. }];
        let side = if dir > 0. { format!("long {A} {:.2}, short {B} {:.2}", pa[e], pb[e]) } else { format!("short {A} {:.2}, long {B} {:.2}", pa[e], pb[e]) };
        let reason = format!("{side} at the {} weekly close; {why}", x.r[e].date);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive exposure on {}", x.r[e].date))
    };
    for w in n - 1..wi.len() {
        let i = wi[w];
        if i > to { break; }
        let win = &ratio[w + 1 - n..=w];
        let m = win.iter().sum::<f64>() / n as f64;
        let sd = (win.iter().map(|v| (v - m).powi(2)).sum::<f64>() / n as f64).sqrt();
        let r = ratio[w];
        if let Some((e, dir, r0)) = pos {
            if (dir > 0. && r >= m) || (dir < 0. && r <= m) {
                out.push(mk(e, i, dir, format!("closed at the {} weekly close, the ratio {r:.3} crossed its average {m:.3} (entry ratio {r0:.3})", x.r[i].date), false)?);
                pos = None;
            }
            continue;
        }
        if i < from { continue; }
        if r < m - kk * sd { pos = Some((i, 1., r)); } else if r > m + kk * sd { pos = Some((i, -1., r)); }
    }
    if let Some((e, dir, _)) = pos {
        let xi = wi[..wi.partition_point(|&i| i <= to)].last().copied().unwrap_or(e);
        out.push(mk(e, xi, dir, "still open at the last weekly close (marked at its close)".into(), true)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hikkake_short_fills_below_the_inside_day_low() {
        // bar 1 inside day (low 10 > 9, high 12 < 14); bar 2 higher low and higher high (the setup); bar 3 trades below the inside-day low 10 and fills there; bar 4 falls on
        let rows = |b: &[(f64, f64, f64, f64)]| -> Vec<crate::Row> { b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1e6) }).collect() };
        let r = rows(&[(11., 14., 9., 12.), (11., 12., 10., 11.), (11., 13., 10.5, 12.5), (11., 11.5, 9.5, 9.8), (9.8, 10., 9., 9.2)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(HIK, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].reason.as_str(), t[0].open), (-1., 3, 10., "open", true));
    }
    #[test]
    fn hikkake_long_mirror_fills_above_the_inside_day_high_and_stops() {
        let rows = |b: &[(f64, f64, f64, f64)]| -> Vec<crate::Row> { b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1e6) }).collect() };
        // bar 1 inside day (low 10 > 9, high 12 < 14); bar 2 lower low and lower high (9.5, 11.5): long above 12, stop below 9.5; bar 3 trades to 12.5 and fills at 12; bar 4 falls through 9.5 and is stopped there
        let r = rows(&[(11., 14., 9., 12.), (11., 12., 10., 11.), (10.5, 11.5, 9.5, 10.), (11.5, 12.5, 11., 12.2), (12., 12.1, 9., 9.2)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(HIK, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].open), (1., 3, 12., 4, 9.5, false));
        assert_eq!(t[0].entry_kind, "stop");
    }
    #[test]
    fn corlsh_weekdays_and_wrong_context() {
        assert_eq!(days("1970-01-05").map(|d| (d + 3).div_euclid(7)), days("1970-01-09").map(|d| (d + 3).div_euclid(7)));
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(pair(&x, 0, 299, &Params::new()).is_err());
    }
}
