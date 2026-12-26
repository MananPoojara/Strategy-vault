//! DayTradeToWin.com, "At The Open Trade" (2007; research share Jitin/#Manan/Book Record/unzipped/Research/Atlas Line DTW for Ninja daytradetowin.com.rar/.../At_The_Open.pdf,
//! 45 pages, text layer, catalogue row D073069). Book id `dtwao`. Range = high and low of the first three 10-minute bars of the day (p.18-21); setup = a later 10-minute bar closes above
//! the range high (buy) or below the range low (sell) (p.21-22); trigger = price retraces to that range level, a limit order at the level (p.31-32); no setup or trigger by noon = finished
//! (p.40); 6-point stop (p.41), 2-point profit target (p.42). Lane K3 (14 Dec 2026). Independent reference authors/conv-1123/K3/dtwao_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "dtwao";
const ID: &str = "dtwao_open_retrace";
const REF_PX: f64 = 1350.;

const NOTE: &str = "[Declared adaptation (R4 #340/#380) + 4 counted unstated choices] The book trades the E-mini S&P in points (its examples are about 1,350 in 2008); the 6-point stop and 2-point target are carried as price-relative rules, scaled = points x previous close / 1,350 (#380), on index minutes only (#364). \
(1) The printed window is 9:20-9:50 ET (p.13-14), the first three 10-minute bars around the US open; the NSE run uses the first three 10-minute bars after the 09:15 open, because the index minute series has no pre-open bar to start at 09:20 (the 5-minute variant on p.40 is not used). (2) The first setup of the day fixes the direction (later opposite closes are ignored); the trigger is a limit order at the range level that fills in any later minute (at the open when it opens through the level), until noon; setups and fills after 12:00 are not taken (p.40). \
(3) One trade a day: the 'take the next trade after a stop' advice (p.41) and the split 2/4-point exit (p.42) are not coded; the target is the 2-point variant. (4) After the fill the target and stop work from the next minute (from the fill minute itself when the entry filled at that minute's open, a gap); both inside one minute = the stop; a trade that has neither is closed at the day's last minute close (R4 #466: the book prints no day-end exit for a trade that reaches neither stop nor target, and this is a day-trade method). No parabolic-stop variant. Index series only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "At The Open: first-30-minute range, 10-minute close outside it, limit entry on the retrace to the range level, 6-point stop, 2-point target", group: "DayTradeToWin · At the open trade", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"the highest high and lowest low of these 3, 10min bars ... The setup comes when the range of the highest high and lowest low is penetrated and the 10min bar closes above or below that range\" (p.18-22)",
            "E|\"If we have a long setup, price penetrates the highest high, stays there and closes above it, we will go long at the highest high range which was just penetrated ... Price needs to retrace to that level\"; short mirrored at the lowest low (p.31-35)",
            "X|\"The stops need to be at least 5 to 6 points. I use 6 point stops\" (p.41); \"Enter a 2 Point profit target once you're in a trade\" (p.42); \"If the trade does not trigger or a setup does not occur by 12:00 PM NOON ... we are finished for the day\" (p.40)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dtwao", "At The Open Trade", "first-range retrace, 6 point stop, 2 point target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("stop", "Stop in points at 1,350 (printed 6)", 6., 3., 12., 1.), p("target", "Target in points at 1,350 (printed 2)", 2., 1., 6., 0.5)])
}

/// Exit of a filled trade over the following minutes: (price, reason).
fn exit_of(mins: &[Bar1], dir: f64, st: f64, tg: f64) -> Option<(f64, &'static str)> {
    for b in mins {
        // R4 #934: a target the open has passed fills at the open, before the stop
        if dir * (b.o - tg) >= 0. { return Some((b.o, "target")); }
        let (hs, ht) = if dir > 0. { (b.l <= st, b.h >= tg) } else { (b.h >= st, b.l <= tg) };
        if hs { return Some((if dir > 0. { b.o.min(st) } else { b.o.max(st) }, "stop")); }
        if ht { return Some((tg, "target")); }
    }
    None
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (sp, tp) = (g("stop", 6.), g("target", 2.));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let mins: Vec<Bar1> = min.into_iter().filter(|b| b.m >= open).collect();
        if mins.is_empty() { continue; }
        let k = x.c[i - 1] / REF_PX;
        let (stop, tgt) = (sp * k, tp * k);
        // 10-minute bars: (first minute index, last minute index)
        let mut bars: Vec<(usize, usize)> = Vec::new();
        let mut slot = u16::MAX;
        for (j, b) in mins.iter().enumerate() {
            let s = (b.m - open) / 10;
            if s != slot { slot = s; bars.push((j, j)); } else { bars.last_mut().unwrap().1 = j; }
        }
        if bars.len() < 4 { continue; }
        let hi = bars[..3].iter().flat_map(|&(a, z)| mins[a..=z].iter()).map(|b| b.h).fold(f64::MIN, f64::max);
        let lo = bars[..3].iter().flat_map(|&(a, z)| mins[a..=z].iter()).map(|b| b.l).fold(f64::MAX, f64::min);
        let noon = 12 * 60;
        // setup
        let mut dir = 0.;
        let mut after = 0usize; // first minute index that can fill
        for &(a, z) in &bars[3..] {
            if mins[a].m >= noon { break; }
            let cl = mins[z].c;
            if cl > hi { dir = 1.; after = z + 1; break; }
            if cl < lo { dir = -1.; after = z + 1; break; }
        }
        if dir == 0. { continue; }
        let level = if dir > 0. { hi } else { lo };
        let Some(f) = (after..mins.len()).find(|&j| mins[j].m < noon && if dir > 0. { mins[j].l <= level } else { mins[j].h >= level }) else { continue };
        let ep = if dir > 0. { mins[f].o.min(level) } else { mins[f].o.max(level) };
        let (st, tg) = (ep - dir * stop, ep + dir * tgt);
        // R4 #914: a fill at the minute's open (a gap) puts the whole minute after the entry
        let done = exit_of(&mins[f + usize::from(ep != mins[f].o)..], dir, st, tg);
        let (xp, why, open_) = match done { Some((px, w)) => (px, w, false), None => (mins[mins.len() - 1].c, "day end", false) };
        out.push(day_trade(dir, i, ep, i, xp, why, "limit", open_));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_target_passed_at_the_open_of_a_minute_fills_before_the_stop() {
        let b = |o, h, l| Bar1 { m: 600, o, h, l, c: o };
        assert_eq!(exit_of(&[b(103., 103., 90.)], 1., 95., 102.), Some((103., "target")));
        assert_eq!(exit_of(&[b(97., 110., 97.)], -1., 105., 98.), Some((97., "target")));
        assert_eq!(exit_of(&[b(100., 103., 90.)], 1., 95., 102.), Some((95., "stop")));
    }
    #[test]
    fn dtwao_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
