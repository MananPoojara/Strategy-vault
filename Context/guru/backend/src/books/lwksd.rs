//! Linda Wainman, "Keep It Simple Day Trading System: System One" (57 pp.; pdf pp.34-37, 39-40, 50-51) (catalogue row D055131). Book id `lwksd`.
//! LIVE (R4 #487b, K3 17 Dec 2026): the S&P e-mini variant only (the simplest rule, pp.34-37), on the 1-minute bars of SPY, which the book itself shows (p.39-40, ES 1 minute). The Russell 2000 variant (150-tick trend, higher-low swing, 5/20 cross) is not coded.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

pub const BOOK: &str = "lwksd";
const ID: &str = "lwksd_system_one";
/// Coded minute rule (admitted through intraday_ep::US: SPY and SPX).
pub const INTRA: &[&str] = &[ID];
const WHY: &str = "withheld (R4 #491, #339): the rule needs five unstated readings, over the limit of four: (1) what a sharp slope of the 20-bar average is, (2) what a test of the average is, (3) the scaling of the e-mini ticks to the price, (4) where the session starts (the averages begin at the open) and (5) where it ends (a position still open is closed at the last minute). The card is coded and checked against an independent reference, but no result is published.";
const NOTE: &str = "[Declared adaptation (R4 #340/#380), 5 counted readings (#339, REV-1217f R4 #491: the session start and the session close are two readings); WITHHELD, not testable; the S&P e-mini variant only] Printed (pp.34-37, 39-40, 50-51): trade the 70-tick chart (the book also shows the same rule on ES 1-minute bars, p.39-40) with the 5 and 20 bar simple averages; a green candle closes above the 20-average, a red one below; with the 20-average sloping sharply in the direction wanted and a test of it, enter at the close of the candle (a limit order at that close; the printed short: red candle closed below the average at 1414.50, sell at 1414.50, stop 1415.50, first target 1413.50, second 1412.50); S&P e-mini money management: 4 tick stop, first target 4 ticks with the stop held at entry, second target 8 ticks; with 1 contract a 4 tick stop, an 8 tick target and the stop moved to entry after 4 ticks (p.51); to avoid overtrading (p.50, the author's suggestions, coded as printed): stop for the day after a first winner, after a winner following a loser, or after two losers in a row. Not coded: the crossover version, the Russell 2000 variant, the caution about support and resistance or a strong move (p.37), the two-contract split. A 1-minute SPY run uses the 1 contract rule. Counted readings: (1) sloping = the 20-bar average above (below) its value one bar earlier (the book gives no threshold for sharply; every comparison with the average has a tolerance of one billionth of a dollar); (2) a test of the average = the candle's low (high) reaches the average while it closes beyond it; (3) the e-mini ticks to SPY: 1 tick = 0.25 point, so 4 ticks = 1 point and 8 ticks = 2 points, taken at the printed index level 1414.50 and scaled by the entry price (a quoted point is 1 / 1414.5 of the price); (4) the system runs one session at a time: the averages start at the open (the first signal is on the 21st minute bar); (5) a position open at the last minute is closed at its close. Conventions: the order at the candle's close is filled at that close (fill on touch, #404); one position at a time; a stop or target fills at its level or at the minute's open when the minute opens through it; when both are inside one minute the stop is first and the trade is flagged as an ambiguous minute; the stop is moved to entry from the minute after the one that reached +4 ticks; a trade that ends at its entry price counts as neither a winner nor a loser for the overtrading rule. The book prints example trades and no trade list; nothing is compared. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Keep It Simple System One (S&P e-mini variant): enter at the close of a candle that tests the sloping 20-bar average, 4 tick stop, 8 tick target", group: "Day trading systems", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|The 20-bar simple average slopes in the trade direction and the candle tests it (pp.34-35)",
            "E|Enter at the close of the green (long) or red (short) candle that closes beyond the 20-bar average (pp.35-36)",
            "X|4 tick stop, 8 tick target, stop to entry after 4 ticks; stop trading for the day after a first winner, winner after a loser, or two losers in a row (pp.37, 50-51)",
        ],
        notes: NOTE, claim: claim("example trades only", "n/a", "no trade list", "intraday", "S&P e-mini, 70-tick and 1-minute bars") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("lwksd", "Wainman System One", "20-average test, 4 tick stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "n", label: "Average length (20)", def: 20., min: 5., max: 60., step: 1. },
        ParamDef { key: "ref_level", label: "Index level the e-mini points are quoted at (1414.5, p.36) [labelled]", def: 1414.5, min: 500., max: 5000., step: 50. },
    ])
}

/// One session's trades on the minute bars: (dir, entry minute index, entry px, exit minute index, exit px, why, ambiguous).
pub fn session(bars: &[&Bar1], n: usize, ref_level: f64) -> Vec<(f64, usize, f64, usize, f64, &'static str, bool)> {
    let len = bars.len();
    let mut out = vec![];
    let sma = |k: usize| bars[k + 1 - n..=k].iter().map(|z| z.c).sum::<f64>() / n as f64;
    let (mut wins, mut losses_row, mut had_loss) = (0usize, 0usize, false);
    let mut k = n; // first signal at index n: the average and the previous average exist
    while k + 1 < len {
        let (a, a0) = (sma(k), sma(k - 1));
        let z = bars[k];
        let d = if a > a0 + 1e-9 && z.l <= a + 1e-9 && z.c > a + 1e-9 { 1.0 } else if a < a0 - 1e-9 && z.h >= a - 1e-9 && z.c < a - 1e-9 { -1.0 } else { k += 1; continue };
        let (ep, u) = (z.c, z.c / ref_level);
        let (mut stop, tgt) = (ep - d * u, ep + d * 2.0 * u);
        let be = ep + d * u;
        let mut arm = false;
        let mut res: Option<(usize, f64, &'static str, bool)> = None;
        for j in k + 1..len {
            let y = bars[j];
            let (os, ot) = if d > 0. { (y.o <= stop, y.o >= tgt) } else { (y.o >= stop, y.o <= tgt) };
            let (hs, ht) = if d > 0. { (y.l <= stop, y.h >= tgt) } else { (y.h >= stop, y.l <= tgt) };
            if os { res = Some((j, y.o, if stop == ep { "stop at entry" } else { "stop" }, false)); break; }
            if ot { res = Some((j, y.o, "target", false)); break; }
            if hs { res = Some((j, stop, if stop == ep { "stop at entry" } else { "stop" }, ht)); break; }
            if ht { res = Some((j, tgt, "target", false)); break; }
            if arm { stop = ep; }
            if (d > 0. && y.h >= be) || (d < 0. && y.l <= be) { arm = true; }
            if arm { stop = ep; }
        }
        let (xj, xp, why, amb) = res.unwrap_or((len - 1, bars[len - 1].c, "square-off", false));
        out.push((d, k, ep, xj, xp, why, amb));
        let pnl = d * (xp - ep);
        if pnl > 1e-12 { wins += 1; losses_row = 0; } else if pnl < -1e-12 { losses_row += 1; } // a trade at its entry counts for neither
        let first = out.len() == 1;
        if pnl > 1e-12 && (first || had_loss) { break; }
        if pnl < -1e-12 { had_loss = true; }
        if losses_row >= 2 { break; }
        let _ = wins;
        k = xj + 1;
    }
    out
}

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None } // withheld, see WHY
#[allow(dead_code)]
fn run_coded(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, rl) = (g("n").round().max(2.) as usize, g("ref_level"));
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let bars: Vec<&Bar1> = m.iter().filter(|z| z.m >= open).collect();
        if bars.len() <= n + 1 { continue; }
        for (d, _, ep, _, xp, why, amb) in session(&bars, n, rl) {
            let mut z = day_trade(d, i, ep, i, xp, why, "close", false);
            if amb { z.reason.push_str(super::as51ts::AMB); }
            out.push(z);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(m: u16, o: f64, h: f64, l: f64, c: f64) -> Bar1 { Bar1 { m, o, h, l, c } }
    #[test]
    fn long_target_then_the_day_stops() {
        // 20 flat-ish bars at 100 then a dip-and-close above the rising average at minute 21, then a run to the target
        let mut v: Vec<Bar1> = (0..20).map(|i| b(570 + i, 100.0, 100.05, 99.95, 100.0 - 0.01 * (20 - i) as f64)).collect();
        v.push(b(590, 99.8, 100.2, 99.7, 100.1)); // low below the average, closes above it, average rising
        v.push(b(591, 100.1, 100.4, 100.1, 100.35)); // unit = 100.1 / 1414.5 = 0.0708: target at 100.1 + 0.1415 = 100.2415
        let refs: Vec<&Bar1> = v.iter().collect();
        let r = session(&refs, 20, 1414.5);
        assert_eq!(r.len(), 1);
        assert!(r[0].0 > 0. && (r[0].2 - 100.1).abs() < 1e-9 && r[0].5 == "target" && !r[0].6, "{r:?}");
    }
    #[test]
    fn catalogue_is_withheld_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("lwksd_") && s.book == super::BOOK && matches!(s.status, crate::connors::Status::NotTestable(_)));
            assert!(super::family_of(s.id).is_some() && super::params(s.id).is_some());
        }
    }
}
