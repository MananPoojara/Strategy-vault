//! Gary Smith, "How I Trade for a Living" (Wiley 1999; research share Vikas/Study Material/g/Gary Smith - How I Trade for a Living; catalogue row D001230). Book id `gsfl`. Chapter 16 "A Dynamite S&P Day
//! Trade System", System #1, Monday/Tuesday Opening Range Breakout (printed p.210-211): trade only Mondays and Tuesdays; buy at the open plus 30% of the average true range of the past 10 trading days, sell
//! short at the open minus 60% of it; 300-point stop; exit on the close if not stopped; a reversal system (occasionally two trades a day); true range ignores Globex and uses the previous close
//! (p.211). Lane K3 (16 Dec 2026). Independent reference authors/conv-1123/K3/gsfl_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "gsfl";
const ID: &str = "gsfl_mtorb";
const REF_PX: f64 = 1300.;

const NOTE: &str = "[Declared adaptation (R4 #340/#364/#380) + 4 counted unstated choices (#339/#400)] The book trades the S&P 500 futures day session in 1996-1998 and prints the Futures Truth result of the system (264 trades, 43.2% winners, average trade $367 after $100 costs, 1996-1998); this card runs SPY (the tradable S&P 500 ETF) one-minute bars from 2000, as the labelled ETF application of the futures rule (R4 #340; a cash index cannot substitute for futures prices, so SPX is not offered); the printed 1996-1998 figures cannot be reproduced and are not compared. (1) The '300-point stop' is Futures Truth's S&P convention of hundredths of an index point (300 = 3.00 index points, $1,500 at $500 a point; consistent with the printed average win of $1,765), carried price-relative: stop = 3.00 x previous close / 1,300 (the 1998 S&P level; SPY is about a tenth of the index, so the ratio is kept). (2) 'Average true range of the past 10 trading days' = the simple mean of the ten daily true ranges before the day, each = max(high, previous close) - min(low, previous close) (the book's definition, p.211). (3) The reversal: each side can be entered once a day by its stop level (buy stop at open + 30% ATR, sell stop at open - 60% ATR); after a stop-out the opposite side can still be entered when its level is touched; a minute that touches both levels with no position = no trade. (4) Same-minute stop-and-reverse is not taken: after a stop-out inside a minute the opposite side is looked for from the NEXT minute (documented, conservative). Session open = the first one-minute bar's open; fills at the level or at the minute's open when it opened through; stop before level in one minute = the stop; the position is closed at the last minute's close. Mondays and Tuesdays only (calendar weekday of the date); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Monday/Tuesday opening range breakout: buy open + 30% ATR(10), sell short open - 60% ATR(10), fixed stop, out on the close", group: "S&P day trade systems", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"With this system you trade only on Mondays and Tuesdays\" (p.210)",
            "E|\"You go long (buy) at the opening price plus 30 percent of the average true range of the past 10 trading days in the S&P. You sell short at the opening price minus 60 percent of the average true range of the past 10 trading days\" (p.210-211)",
            "X|\"You use a 300-point stop and exit your position market on close if not stopped out. This isn't a retracement system, but it is a reversal system, where occasionally you might make two trades daily\"; true range = the higher of the previous close or today's high minus the lower of the previous close or today's low, ignoring Globex (p.211)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gsfl", "Smith S&P day trade system", "Monday/Tuesday opening range breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("up", "Long trigger, share of ATR(10) above the open (printed 0.30)", 0.30, 0.1, 1.0, 0.05), p("dn", "Short trigger, share of ATR(10) below the open (printed 0.60)", 0.60, 0.1, 1.0, 0.05),
              p("stop", "Stop in index points at 1,300 (printed 300 hundredths = 3.00)", 3., 1., 8., 0.5)])
}

/// day of week of a YYYY-MM-DD date, 0 = Monday
fn weekday(d: &str) -> Option<u32> {
    let y: i32 = d.get(0..4)?.parse().ok()?; let m: i32 = d.get(5..7)?.parse().ok()?; let dd: i32 = d.get(8..10)?.parse().ok()?;
    let (yy, mm) = if m < 3 { (y - 1, m + 12) } else { (y, m) };
    let k = yy % 100; let j = yy / 100;
    let h = (dd + (13 * (mm + 1)) / 5 + k + k / 4 + j / 4 + 5 * j) % 7; // 0 = Saturday
    Some(((h + 5) % 7) as u32)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (u, dn, sp) = (g("up", 0.30), g("dn", 0.60), g("stop", 3.));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from.max(11)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        if !matches!(weekday(date), Some(0) | Some(1)) { continue; }
        let Some(day) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let m: Vec<Bar1> = day.into_iter().filter(|b| b.m >= open).collect();
        if m.is_empty() { continue; }
        let atr = (i - 10..i).map(|t| x.h[t].max(x.c[t - 1]) - x.l[t].min(x.c[t - 1])).sum::<f64>() / 10.;
        let o = m[0].o;
        let (upl, dnl) = (o + u * atr, o - dn * atr);
        let stop_d = sp * x.c[i - 1] / REF_PX;
        let (mut long_done, mut short_done) = (false, false);
        let mut pos: Option<(f64, f64, f64)> = None; // (dir, entry, stop)
        let mut j = 0usize;
        while j < m.len() {
            let b = &m[j];
            if let Some((d, ep, st)) = pos {
                let hit = if d > 0. { b.l <= st } else { b.h >= st };
                if hit {
                    let xp = if d > 0. { b.o.min(st) } else { b.o.max(st) };
                    out.push(day_trade(d, i, ep, i, xp, "stop", "stop", false));
                    pos = None;
                }
                j += 1;
                continue;
            }
            let (bu, bd) = (!long_done && b.h >= upl, !short_done && b.l <= dnl);
            if bu && bd { break; }
            if bu { long_done = true; let ep = b.o.max(upl); pos = Some((1., ep, ep - stop_d)); }
            else if bd { short_done = true; let ep = b.o.min(dnl); pos = Some((-1., ep, ep + stop_d)); }
            // the entry minute: the stop is tested inside it as well
            if let Some((d, ep, st)) = pos {
                if (d > 0. && b.l <= st) || (d < 0. && b.h >= st) {
                    out.push(day_trade(d, i, ep, i, st, "stop", "stop", false));
                    pos = None;
                }
            }
            j += 1;
        }
        if let Some((d, ep, _)) = pos { out.push(day_trade(d, i, ep, i, m[m.len() - 1].c, "day end", "stop", false)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gsfl_weekday_and_empty() {
        assert_eq!(weekday("2026-12-14"), Some(0)); // a Monday
        assert_eq!(weekday("2026-12-16"), Some(2));
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
