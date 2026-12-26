//! W. R. Booker II, "5-13-62" (forex ebook, 18 pages; research share copy D016274), pp.8, 10-14, 17.
//! "When the 5 crosses below the 13, and both of them cross below the 62, it's possibly a good sell signal. Inversely ... when the 5 crosses above the 13, and both cross above the 62, it's a buy signal."; "1. Set a stop-loss at 20 pips beyond the 62 EMA. 2. Trail the trade by 20 pips (using a trailing stop loss), or: 3. Set a profit target at a recent high or low"; "Chart the 5, the 13, and the 62 period Exponential Moving Averages" on the "15 minute or the 30 minute" chart; "never, ever, ever, enter a trade past 14:00 GMT on a Friday" (p.10).
//! Book ids `bk51362_m15` and `bk51362_m30`. Lane K5 (19 Dec 2026), lead assignment R4 #501. NIFTY 50 / NIFTYBANK futures minutes and SPY minutes as 15- and 30-minute bars (a labelled adaptation of a spot forex rule). Independent reference authors/conv-1214/k5/bk51362/bk51362_ref.py.
use super::k4x::fut_bars;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bk51362";
pub const M15: &str = "bk51362_m15";
pub const M30: &str = "bk51362_m30";
pub fn mine(id: &str) -> bool { id == M15 || id == M30 }

const NOTE: &str = "[Declared adaptation, R4 #340 / #380 / #501 (a spot forex rule run on the NIFTY 50 and NIFTYBANK futures 1-minute series, unadjusted FUT1 across contract rolls, and on SPY minutes, as 15- or 30-minute bars); unverified] EMAs of the close with periods 5, 13 and 62, one continuous series seeded with the first close, no signal in the first 186 bars. Long when the 5 crosses above the 13 on a closed bar while the 13 is above the 62 (short mirrored), taken at the next bar's open; one position at a time. Initial stop param pips (0.16) percent of the signal close beyond the 62 EMA of the signal bar; a trailing stop param pips percent of the signal close behind the highest high (lowest low) of the bars before the one being tested, never loosened; no profit target. A gap through a stop fills at the open. 4 unstated choices (R4 #339): (1) 'both cross above the 62' = the 13 (and with it the 5) is above the 62 on the cross bar, not a coincident cross; (2) 20 pips = 0.16 percent of the price, one rule for every market (20 pips on EUR/USD at about 1.25, R4 #380); (3) the trail (not the alternative 'profit target at a recent high or low', which is a judgement) is the exit; (4) the initial stop is fixed at entry: the signal bar's 62 EMA minus (plus) the 20 pips, it does not follow the 62 EMA afterwards. Printed no-entry rule, mapped by the clock (an adaptation, not a choice): no entry on a Friday at or after 14:00 GMT; on the NIFTY session (ends 10:00 GMT) it never binds; on SPY it blocks the whole Friday session in US winter time (14:00 GMT = 09:00 ET) and entries from 10:00 ET on in US summer time (EDT). Positions are held across sessions, as the author trades 24 hours.";

pub fn catalogue() -> Vec<StrategyDef> {
    const RULES: &[&str] = &["F|\"when the 5 crosses above the 13, and both cross above the 62, it's a buy signal\" (p.8); \"Chart the 5, the 13, and the 62 period Exponential Moving Averages\", \"I recommend starting with the 15 minute or the 30 minute\" (p.10); never enter \"past 14:00 GMT on a Friday\" (p.10)",
        "E|\"You should be prepared to buy anytime the 5 crosses above the 13\" and to sell when it crosses below (p.11); the 13 crossing the 62 is the strong case (p.13)",
        "X|\"Set a stop-loss at 20 pips beyond the 62 EMA. Trail the trade by 20 pips (using a trailing stop loss), or: Set a profit target at a recent high or low\" (p.14); \"Let the system exit the trade for you, based on your stops and limits\" (p.17)"];
    let mk = |id: &'static str, name: &'static str| StrategyDef { id, name, group: "5-13-62 · EMA cross", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: RULES, notes: NOTE, claim: None };
    vec![mk(M15, "Booker 5-13-62: EMA 5 crosses EMA 13 with both beyond EMA 62, stop 20 pips beyond the 62, 20 pip trail (15-minute bars, NIFTY futures and SPY)"),
         mk(M30, "Booker 5-13-62: EMA 5 crosses EMA 13 with both beyond EMA 62, stop 20 pips beyond the 62, 20 pip trail (30-minute bars, NIFTY futures and SPY)")]
}
fn tf_of(id: &str) -> u16 { if id == M15 { 15 } else { 30 } }
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { mine(id).then_some((if id == M15 { M15 } else { M30 }, "Booker 5-13-62", "EMA 5 / 13 / 62")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    mine(id).then(|| vec![ParamDef { key: "pips", label: "20 pips as a percent of the price (R4 #380)", def: 0.16, min: 0.02, max: 1.0, step: 0.02 }])
}
/// Weekday of an ISO date, 0 = Monday.
fn dow(d: &str) -> Option<i64> {
    let (y, m, dd): (i64, i64, i64) = (d.get(0..4)?.parse().ok()?, d.get(5..7)?.parse().ok()?, d.get(8..10)?.parse().ok()?);
    let (y2, m2) = if m < 3 { (y - 1, m + 12) } else { (y, m) };
    let k = (dd + (13 * (m2 + 1)) / 5 + y2 + y2 / 4 - y2 / 100 + y2 / 400) % 7; // 0 = Saturday
    Some((k + 5) % 7)
}
/// US daylight time (EDT) in force on an ISO date: second Sunday of March to first Sunday of November (from 2007), first Sunday of April to last Sunday of October (before).
fn us_dst(d: &str) -> bool {
    let (y, m, dd): (i64, i64, i64) = match (d.get(0..4).and_then(|v| v.parse().ok()), d.get(5..7).and_then(|v| v.parse().ok()), d.get(8..10).and_then(|v| v.parse().ok())) { (Some(a), Some(b), Some(c)) => (a, b, c), _ => return false };
    let dow_of = |mm: i64, day: i64| dow(&format!("{y:04}-{mm:02}-{day:02}")).unwrap_or(0);
    let nth_sunday = |mm: i64, nth: i64| { let first = 1 + (6 - dow_of(mm, 1) + 7) % 7; first + 7 * (nth - 1) };
    let last_sunday = |mm: i64| { let last = if mm == 10 { 31 } else { 30 }; last - (dow_of(mm, last) + 1) % 7 };
    let (start, end) = if y >= 2007 { ((3, nth_sunday(3, 2)), (11, nth_sunday(11, 1))) } else { ((4, nth_sunday(4, 1)), (10, last_sunday(10))) };
    (m, dd) >= start && (m, dd) < end
}
/// The printed rule "never enter past 14:00 GMT on a Friday" on SPY: 14:00 GMT is 10:00 ET in summer time, 09:00 ET in winter time (the whole session is later).
fn friday_blocked(date: &str, entry_min_et: u16) -> bool { dow(date) == Some(4) && (!us_dst(date) || entry_min_et >= 600) }
fn ema(c: &[f64], n: f64) -> Vec<f64> { let a = 2. / (n + 1.); let mut o = Vec::with_capacity(c.len()); for (i, &v) in c.iter().enumerate() { o.push(if i == 0 { v } else { a * v + (1. - a) * o[i - 1] }); } o }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !mine(id) || to >= x.c.len() || from > to { return None; }
    let pct = p.get("pips").copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(0.16) / 100.;
    let Some(fb) = fut_bars(x, from, to, tf_of(id)) else { return Some(vec![]) };
    let n = fb.c.len();
    if n < 190 { return Some(vec![]); }
    let spy = x.r.first().is_some_and(|r| r.ticker == "SPY");
    let (e5, e13, e62) = (ema(&fb.c, 5.), ema(&fb.c, 13.), ema(&fb.c, 62.));
    let mut out = vec![];
    let mut i = 186;
    while i + 1 < n {
        let up = e5[i - 1] <= e13[i - 1] && e5[i] > e13[i] && e13[i] > e62[i];
        let dn = e5[i - 1] >= e13[i - 1] && e5[i] < e13[i] && e13[i] < e62[i];
        let d = if up { 1.0 } else if dn { -1.0 } else { i += 1; continue };
        let j = i + 1;
        if spy && friday_blocked(&fb.date[j], fb.stamp[j].saturating_sub(tf_of(id))) { i += 1; continue; }
        let amt = fb.c[i] * pct;
        let init = e62[i] - d * amt;
        let fill = fb.o[j];
        let (mut xi, mut xp, mut open) = (n - 1, fb.c[n - 1], true);
        let mut best = fb.o[j];
        for k in j..n {
            let stop = if d > 0.0 { init.max(best - amt) } else { init.min(best + amt) };
            let hit = if d > 0.0 { fb.l[k] <= stop } else { fb.h[k] >= stop };
            if hit { xi = k; xp = if d > 0.0 { fb.o[k].min(stop) } else { fb.o[k].max(stop) }; open = false; break; }
            best = if d > 0.0 { best.max(fb.h[k]) } else { best.min(fb.l[k]) };
        }
        out.push(fb.emit(crate::intraday::day_trade(d, fb.day[j], fill, fb.day[xi], xp, if open { "open" } else { "stop" }, "open", open), j, false, xi, open));
        // flat at the close of bar xi, so its signal can order the next bar (R4 #943 (3))
        i = xi;
        if open { break; }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weekday_and_params() {
        assert_eq!(dow("2026-12-18"), Some(4)); // a Friday
        assert_eq!(dow("2026-12-21"), Some(0));
        assert_eq!(params(M15).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![0.16]);
        assert!(params("x").is_none());
        // Friday filter on SPY: winter time blocks the whole session, summer time from 10:00 ET (14:00 GMT)
        assert!(friday_blocked("2026-12-18", 570) && friday_blocked("2026-12-18", 780));
        assert!(!friday_blocked("2026-07-17", 570) && !friday_blocked("2026-07-17", 585) && friday_blocked("2026-07-17", 600) && friday_blocked("2026-07-17", 900));
        assert!(!friday_blocked("2026-07-16", 900)); // a Thursday
        assert!(us_dst("2026-03-09") && !us_dst("2026-03-06") && us_dst("2026-10-30") && !us_dst("2026-11-02") && us_dst("2005-04-04") && !us_dst("2005-03-28"));
        let e = ema(&[1., 2., 3.], 5.);
        assert!((e[1] - (2. / 6. * 2. + 4. / 6. * 1.)).abs() < 1e-12);
    }
}
