//! Mark B. Fisher, "The Logical Trader: Applying a Method to the Madness" (2002; research share
//! /mnt/office-share/_Doubt/ALL OTHER STAFFs FOLDER/Aashaka Shah/Mark Fisher - The Logical Trader. Applying a Method to the Madness/).
//! Book id `logtr`. Lane K6 (catalogue 15 Dec 2026, D012955, second read that reopened the book). The ACD method (Ch.1 pp.13-21):
//! an opening range, an A point a fixed number of points beyond it that must be held for half the opening-range time, the B stop
//! at the other end of the range, a C point (the reversal) beyond the opposite end, and a D stop 1 tick beyond the range.
//! Run on the real SPX 1-minute bars (SPX only, S&P points; Table A.5 p.222: S&P opening range 15 minutes, A value 2, C value 1.5).
//! Independent reference authors/catalog-1214/K6/acd_ref.py.
use crate::books::n1intra::{minute, Ord};
use crate::intraday::Bar1;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "logtr";
const A: &str = "logtr_acd_a";
const C: &str = "logtr_acd_c";
const R: &str = "logtr_acd_reversal";
const N: &str = "logtr_acd_number_line";
pub const SPX: &[&str] = &[A, C, R, N];

const NOTE: &str = "The book prints (pp.14-21, Table A.5 p.222): the opening range is the first N minutes (S&P futures: 15), an A up is the range high plus the A value and an A down the range low minus it, valid only if 'trading is sustained at these levels for a period of time equivalent to half the duration of the opening range'; only one A a day; once an A is made 'your stop for getting out of an unprofitable trade is B', the other end of the opening range; once an A has been made the next entry is the C point, on the opposite side ('Point C is always in the opposite direction of Point A'), calculated like A from the end of the opening range (the worked S&P example, p.32: opening range 1346.00-1351.50, A value 2.00 gives A up 1353.50, C value 1.50 gives C down 1344.50), with its stop D 1 tick beyond the other end of the range. The book leaves the exit of a winning trade to the trader ('exited the trade profitably', p.14), so the card holds to the end of the day. Not applied: p.19 also says 'As a maximum, if the market has not acted the way you expected within a time frame equivalent to the opening range, then get out' (no page read says how large the expected move is). Declared choices (4): (1) instrument: the S&P futures day session is run on SPX cash minutes (09:30-15:59), S&P points, SPX only; the A value 2.00, C value 1.50 and the 15-minute opening range are Table A.5's for 12/12/01, the tick is 0.10; (2) 'sustained for half the opening-range time' (7.5 minutes) is read as 8 consecutive 1-minute closes at or beyond the level (the count restarts after a close back inside); (3) a trade is entered at the close of the minute that completes the sustained period, the B or D stop fills at its level (at the open when a minute opens through it) and an open trade exits at the last minute's close; (4) the first level to be sustained is the day's only A, and the C card trades the reversal after that A whether or not the A trade was stopped, from the minute after the A is made.";

const REV_NOTE: &str = "The book prints (pp.76-78, the reversal trade): 'you must have two consecutive A signals that are in the same direction', neutral days between them allowed ('one or two neutral days') but no other ACD signal ('no Point A, B, C, or D'), then an A in the opposite direction above the higher of two A down values or below the lower of two A up values ('an A up that is above the higher of the two A down values'); three A signals in the same direction reset the count, and a C on a signal day voids it. 'Since you entered on an A signal, you use straight ACD to manage the trade': stay in until an opposite signal, 'a C down that day or on the next A down'. Figures 6.2-6.5 are the yes/no tests. A values and opening range as on the A card (Table A.5: S&P 15 minutes, A 2, C 1.5; a C is sustained half the range time, as an A). Declared choices (3): (1) the largest gap between two signals of the pattern is 2 neutral days ('too many days between signals then the setup becomes invalid'), also before the opposite A; (2) the position is held overnight until the opposite signal, with no B stop; (3) the S&P future is run on SPX cash minutes. A day without a full opening range in the data resets the count. No printed result.";

const LINE_NOTE: &str = "The book prints (pp.95-107): each day gets one value from its A and C signals and its close against the opening range (Figures 4.1-4.26), the 30-trading-day sum is the number line, and when it 'goes from a base of 0 to reach +/-9 on two consecutive trading days' (p.97) a longer-term position is established on the close of the second day; it is held 'until the cumulative, 30-trading-day number line crosses below 0 for two consecutive days' (p.106; shorts mirrored). The book gives no general value table, so the values here are read from the 26 figures: A only, +/-2 if the close is beyond the range on the A side, else 0; A then C, +/-4 (C side) if the close is beyond the range on the C side, 0 if it closes inside or price trades back past the other end of the range (Figures 4.13, 4.14); A held and C failed (level touched, not sustained), +/-2 beyond the range and +/-3 inside it (4.15, 4.16, taken as printed); a failed A followed by the opposite A, +/-3 beyond and +/-1 inside (4.17-4.20); only a failed A, +/-1 against the failed side unless the close is beyond the range on that side (4.21, 4.22); everything else 0. 'From a base of 0' is read literally: after a signal the line must come back to 0 or cross it before the next one in that direction, and the run starts that way too. Declared choices (4): (1) day types no figure shows score 0; (2) 'sustained' A and C as on the A card (8 consecutive 1-minute closes), 'attempted' = the level was touched; (3) the book's discretionary exits (no move within two or three sessions, a sharp fall of the line) are not applied; (4) the S&P future is run on SPX cash minutes with A 2 and C 1.5. Days without a full opening range in the data are left out of the 30. The book's coffee example (Table 4.1) is not reproduced. No printed result for this market.";

pub fn catalogue() -> Vec<StrategyDef> {
    let rules_a: &'static [&'static str] = &[
        "F|Opening range = the first 15 minutes (S&P futures, Table A.5 p.222); A up = range high + 2.00, A down = range low - 2.00 (A value 2, p.222 and the example p.32)",
        "E|A valid only if \"trading is sustained at these levels for a period of time equivalent to half the duration of the opening range\" (p.14); one A a day: \"once an A up is established, there can be no A down\"",
        "X|Stop B: \"Once you have established an A—up or down—your stop ... is B\", the other end of the opening range (p.15); the book leaves the profit exit to the trader, so the card holds to the end of the day. Not applied: p.19 also says \"As a maximum, if the market has not acted the way you expected within a time frame equivalent to the opening range, then get out\" (no page read says how large the expected move is)."];
    let rules_c: &'static [&'static str] = &[
        "F|C is on the opposite side of A: \"Point C is always in the opposite direction of Point A\" (p.21); C down = range low - 1.50 after an A up, C up = range high + 1.50 after an A down (C value 1.50, p.222 and the example p.32)",
        "E|C valid only if sustained for half the opening-range time (p.21); entered at the close of the minute that completes it",
        "X|Stop D: 1 tick above the top of the opening range for a C down, 1 tick below the bottom for a C up (p.19); the book leaves the profit exit to the trader, so the card holds to the end of the day. Not applied: p.19 also says \"As a maximum, if the market has not acted the way you expected within a time frame equivalent to the opening range, then get out\" (no page read says how large the expected move is)."];
    let rules_r: &'static [&'static str] = &[
        "F|Two consecutive A signals in the same direction (\"you must have two consecutive A signals that are in the same direction\", p.76), at most 2 days without any signal between; a third in the same direction, or a C, voids the count (p.77)",
        "E|The next signal is an opposite A above the higher of two A downs, or below the lower of two A ups (\"an A up that is above the higher of the two A down values\", p.76); entered at the close of the minute that completes it",
        "X|\"stay in the trade until an opposite signal is generated\": long until \"a C down that day or on the next A down\" (p.77), short the mirror"];
    let rules_n: &'static [&'static str] = &[
        "F|Each day scores -4 to +4 from its A and C signals and its close against the opening range (Figures 4.1-4.26); the number line is the sum of the last 30 trading days (p.97)",
        "E|The line goes from a base of 0 to +9 or more and is still there the next day: long at that second close; -9 or less: short (p.97, p.101)",
        "X|Long until the line is below 0 on two consecutive days (p.106), short until it is above 0 on two"];
    vec![
        StrategyDef { id: N, name: "ACD: macro number line, 30-day sum from 0 to 9 (S&P)", group: "The Logical Trader", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: rules_n, notes: LINE_NOTE, claim: None },
        StrategyDef { id: R, name: "ACD: reversal trade, two A signals then an opposite A (S&P)", group: "The Logical Trader", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: rules_r, notes: REV_NOTE, claim: None },
        StrategyDef { id: A, name: "ACD: trade the A point out of the opening range (S&P)", group: "The Logical Trader", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: rules_a, notes: NOTE, claim: None },
        StrategyDef { id: C, name: "ACD: trade the C point (the reversal after an A) (S&P)", group: "The Logical Trader", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: rules_c, notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    SPX.contains(&id).then_some(("logtr_acd", "ACD opening-range A and C points", "opening range, A, B, C, D"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !SPX.contains(&id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let mut v = vec![p("a", "A value in S&P points (printed 2)", 2., 0.5, 10., 0.5), p("c", "C value in S&P points (printed 1.5)", 1.5, 0.5, 10., 0.5),
        p("orm", "Opening range in minutes (printed 15 for the S&P)", 15., 5., 60., 5.), p("tick", "Tick for the D stop in points (0.10)", 0.1, 0.05, 1., 0.05)];
    if id == N { v.pop(); }
    if id == R { v.pop(); v.push(p("gap", "Most days without a signal between two signals of the pattern", 2., 0., 10., 1.)); }
    Some(v)
}

/// The day's A (direction, minute index, level) and the minute index of the C that follows it, if any.
fn signals(m: &[Bar1], orm: u16, av: f64, cv: f64) -> Option<(Option<(f64, usize, f64)>, Option<usize>)> {
    let or: Vec<_> = m.iter().filter(|q| q.m >= 570 && q.m < 570 + orm).collect();
    if or.len() != orm as usize { return None; }
    let (oh, ol) = (or.iter().map(|q| q.h).fold(f64::MIN, f64::max), or.iter().map(|q| q.l).fold(f64::MAX, f64::min));
    let sus = (orm as f64 / 2.0).ceil() as usize;
    let (mut ru, mut rd, mut a) = (0usize, 0usize, None);
    for (k, q) in m.iter().enumerate().filter(|(_, q)| q.m >= 570 + orm) {
        ru = if q.c >= oh + av { ru + 1 } else { 0 };
        rd = if q.c <= ol - av { rd + 1 } else { 0 };
        if ru >= sus { a = Some((1.0, k, oh + av)); break; }
        if rd >= sus { a = Some((-1.0, k, ol - av)); break; }
    }
    let Some((da, ka, _)) = a else { return Some((None, None)) };
    let lvl = if da > 0.0 { ol - cv } else { oh + cv };
    let mut r = 0usize;
    for (k, q) in m.iter().enumerate().skip(ka + 1) {
        r = if (da > 0.0 && q.c <= lvl) || (da < 0.0 && q.c >= lvl) { r + 1 } else { 0 };
        if r >= sus { return Some((a, Some(k))); }
    }
    Some((a, None))
}

/// Count of consecutive same-direction A signals: (direction, count, most extreme level, days without a signal since).
fn reversal(bars: &dyn Fn(usize) -> Option<Vec<Bar1>>, last: f64, from: usize, to: usize, orm: u16, av: f64, cv: f64, gap: usize) -> Vec<Trade> {
    let mut out: Vec<Trade> = vec![];
    let (mut run, mut n, mut ext, mut idle) = (0.0f64, 0usize, 0.0f64, 0usize);
    let mut pos: Option<(f64, usize, f64)> = None; // direction, entry day, entry price
    let trade = |d: f64, i: usize, px: f64, e: usize, xp: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i, px, w: 1.0 }], exit_i: e, exit_px: xp,
        reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
    for i in from..=to {
        let m = bars(i).unwrap_or_default();
        let Some((a, kc)) = signals(&m, orm, av, cv) else { n = 0; continue };
        let Some((d, ka, lvl)) = a else { idle += 1; if idle > gap { n = 0; } continue };
        if let Some((pd, pi, px)) = pos { if d != pd { out.push(trade(pd, pi, px, i, m[ka].c, "opposite A", false)); pos = None; } }
        if pos.is_none() && n == 2 && d != run && d * (lvl - ext) > 0.0 { pos = Some((d, i, m[ka].c)); }
        // p.76: above the higher A down, below the lower A up
        if n > 0 && d == run { n += 1; ext = if d > 0.0 { ext.min(lvl) } else { ext.max(lvl) }; } else { (run, n, ext) = (d, 1, lvl); }
        idle = 0;
        if let Some(k) = kc {
            n = 0;
            if let Some((pd, pi, px)) = pos { if d == pd { out.push(trade(pd, pi, px, i, m[k].c, "opposite C", false)); pos = None; } }
        }
    }
    if let Some((pd, pi, px)) = pos { out.push(trade(pd, pi, px, to, last, "open", true)); }
    out
}

/// The day's number-line value, read from Figures 4.1-4.26; day types no figure shows are 0.
fn value(m: &[Bar1], orm: u16, av: f64, cv: f64) -> Option<i32> {
    let (a, kc) = signals(m, orm, av, cv)?;
    let or = || m.iter().filter(|q| q.m >= 570 && q.m < 570 + orm);
    let (oh, ol) = (or().map(|q| q.h).fold(f64::MIN, f64::max), or().map(|q| q.l).fold(f64::MAX, f64::min));
    let close = m[m.len() - 1].c;
    let beyond = |d: f64| if d > 0.0 { close > oh } else { close < ol };
    let inside = close >= ol && close <= oh;
    let touched = |d: f64, v: f64, q: &Bar1| if d > 0.0 { q.h >= oh + v } else { q.l <= ol - v };
    let after = &m[m.iter().position(|q| q.m >= 570 + orm).unwrap_or(m.len())..];
    let Some((d, ka, _)) = a else {
        let (up, dn) = (after.iter().any(|q| touched(1.0, av, q)), after.iter().any(|q| touched(-1.0, av, q)));
        return Some(match (up, dn) { (true, false) if !beyond(1.0) => -1, (false, true) if !beyond(-1.0) => 1, _ => 0 });
    };
    let failed_a = m[..ka].iter().filter(|q| q.m >= 570 + orm).any(|q| touched(-d, av, q));
    let du = d as i32;
    if let Some(kc) = kc {
        let back = m[kc + 1..].iter().any(|q| if d > 0.0 { q.h > oh } else { q.l < ol });
        return Some(if failed_a || back || !beyond(-d) { 0 } else { -4 * du });
    }
    let failed_c = m[ka + 1..].iter().any(|q| touched(-d, cv, q));
    Some(du * match (failed_a, failed_c) {
        (false, _) if beyond(d) => 2,
        (false, true) if inside => 3,
        (true, false) if beyond(d) => 3,
        (true, false) if inside => 1,
        _ => 0,
    })
}

/// Number line over days (value, close); None = no data that day.
fn line(day: &dyn Fn(usize) -> Option<(i32, f64)>, last: f64, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut w: std::collections::VecDeque<i32> = Default::default();
    let (mut armed_l, mut armed_s) = (false, false);
    let (mut up, mut dn, mut neg, mut posv) = (0, 0, 0, 0);
    let mut pos: Option<(f64, usize, f64)> = None;
    let trade = |d: f64, i: usize, px: f64, e: usize, xp: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i, px, w: 1.0 }], exit_i: e, exit_px: xp,
        reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
    for i in 0..=to {
        let Some((v, c)) = day(i) else { continue };
        w.push_back(v);
        if w.len() > 30 { w.pop_front(); }
        if w.len() < 30 { continue; }
        let s: i32 = w.iter().sum();
        up = if s >= 9 { up + 1 } else { 0 };
        dn = if s <= -9 { dn + 1 } else { 0 };
        neg = if s < 0 { neg + 1 } else { 0 };
        posv = if s > 0 { posv + 1 } else { 0 };
        if let Some((d, ei, px)) = pos { if (d > 0.0 && neg >= 2) || (d < 0.0 && posv >= 2) { out.push(trade(d, ei, px, i, c, "line crossed 0", false)); pos = None; } }
        if s <= 0 { armed_l = true; }
        if s >= 0 { armed_s = true; }
        let go = if armed_l && up >= 2 { armed_l = false; 1.0 } else if armed_s && dn >= 2 { armed_s = false; -1.0 } else { 0.0 };
        if go != 0.0 && pos.is_none() && i >= from { pos = Some((go, i, c)); }
    }
    if let Some((d, ei, px)) = pos { out.push(trade(d, ei, px, to, last, "open", true)); }
    out
}

#[derive(Clone)]
struct S { x: Option<(f64, &'static str)> }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !SPX.contains(&id) || to >= x.c.len() || from > to { return None; }
    let c_card = id == C;
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (av, cv, orm) = (g("a"), g("c"), g("orm") as u16);
    if id == N { return Some(line(&|i| { let m = crate::intraday_w2b::day(x, i)?; Some((value(&m, orm, av, cv)?, m[m.len() - 1].c)) }, x.c[to], from, to)); }
    if id == R { return Some(reversal(&|i| crate::intraday_w2b::day(x, i), x.c[to], from, to, orm, av, cv, g("gap") as usize)); }
    let tick = g("tick");
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let Some((Some((da, ka, _)), kc)) = signals(&m, orm, av, cv) else { continue };
        let (oh, ol) = { let or = || m.iter().filter(|q| q.m >= 570 && q.m < 570 + orm); (or().map(|q| q.h).fold(f64::MIN, f64::max), or().map(|q| q.l).fold(f64::MAX, f64::min)) };
        let (d, k, stop) = if !c_card { (da, ka, if da > 0.0 { ol } else { oh }) } else {
            let Some(kc) = kc else { continue };
            (-da, kc, if da > 0.0 { oh + tick } else { ol - tick })
        };
        let entry = m[k].c;
        let orders = |s: &S| -> Vec<Ord> { if s.x.is_some() { vec![] } else { vec![Ord { up: d < 0.0, lv: stop, tag: 1 }] } };
        let fill = |s: &mut S, _t: u8, px: f64| s.x = Some((px, if c_card { "stop D" } else { "stop B" }));
        let mut st = S { x: None };
        for q in m.iter().skip(k + 1) {
            minute(q, &mut st, &orders, &fill, d < 0.0);
            if st.x.is_some() { break; }
        }
        let (xp, why) = st.x.unwrap_or((m[m.len() - 1].c, "end of day"));
        out.push(Trade { dir: d, legs: vec![Leg { i, px: entry, w: 1.0 }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// One day: 15-minute opening range base..base+1, then 10 minutes at the A level (sig +1 up, -1 down, 0 none).
    fn day(base: f64, sig: i8) -> Vec<Bar1> {
        let b = |m, o: f64, h: f64, l: f64| Bar1 { m, o, h, l, c: o };
        let px = match sig { 1 => base + 3.0, -1 => base - 2.0, _ => base + 0.5 };
        (0..15).map(|k| b(570 + k, base + 0.5, base + 1.0, base)).chain((15..25).map(|k| b(570 + k, px, px, px))).collect()
    }
    fn run_days(d: &[(f64, i8)]) -> Vec<Trade> {
        reversal(&|i| Some(day(d[i].0, d[i].1)), 0.0, 0, d.len() - 1, 15, 2.0, 1.5, 2)
    }
    #[test]
    fn two_a_downs_then_a_higher_a_up_is_a_long_until_the_next_a_down() {
        let t = run_days(&[(100.0, -1), (101.0, -1), (101.0, 0), (101.0, 1), (101.0, -1)]);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1.0, 3, 104.0, 4, 99.0));
    }
    #[test]
    fn an_a_up_between_the_two_a_down_levels_is_no_reversal() {
        assert!(run_days(&[(100.0, -1), (101.0, -1), (95.5, 1)]).is_empty()); // A downs at 98 and 99, A up at 98.5
        assert!(run_days(&[(100.0, 1), (101.0, 1), (105.5, -1)]).is_empty()); // A ups at 103 and 104, A down at 103.5
        let long = run_days(&[(100.0, -1), (101.0, -1), (97.0, 1)]); // A up at 100, above 99
        assert_eq!((long.len(), long[0].dir, long[0].legs[0].px), (1, 1.0, 100.0));
        let short = run_days(&[(100.0, 1), (101.0, 1), (104.0, -1)]); // A down at 102, below 103
        assert_eq!((short.len(), short[0].dir, short[0].legs[0].px), (1, -1.0, 102.0));
    }
    #[test]
    fn day_values_of_figures_4_1_to_4_24() {
        let v = |d: &[Bar1]| value(d, 15, 2.0, 1.5).unwrap();
        assert_eq!((v(&day(100.0, 1)), v(&day(100.0, -1)), v(&day(100.0, 0))), (2, -2, 0));
        let with = |sig, extra: &[(f64, f64)]| {
            let mut d = day(100.0, sig);
            d.extend(extra.iter().enumerate().map(|(k, &(h, c))| Bar1 { m: 600 + k as u16, o: c, h: h.max(c), l: h.min(c), c }));
            d
        };
        assert_eq!(v(&with(1, &[(98.5, 100.5)])), 3); // Fig 4.15: C down touched, not held, close inside
        assert_eq!(v(&with(1, &[(98.0, 98.0); 8])), -4); // Fig 4.8
        assert_eq!(v(&with(0, &[(103.0, 100.5)])), -1); // Fig 4.21 side: failed A up only
    }
    #[test]
    fn line_from_0_to_9_two_days_is_long_until_two_days_below_0() {
        let vals: Vec<i32> = [vec![0; 30], vec![2; 6], vec![-2; 14]].concat();
        let t = line(&|i| Some((vals[i], i as f64)), 0.0, 0, vals.len() - 1);
        // sum reaches 10 on day 34, held on day 35; below 0 on days 43+ (first -2 is day 43)
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i), (2, 1.0, 35, 43));
        assert_eq!((t[1].dir, t[1].legs[0].i), (-1.0, 47)); // sum -10 on day 46, held on day 47
    }
    #[test]
    fn figures_6_3_and_6_4_are_not_reversals() {
        assert!(run_days(&[(79.0, 1), (80.0, 1), (81.0, 1), (82.0, -1)]).is_empty()); // three in a row
        assert!(run_days(&[(100.0, -1), (101.0, -1), (90.0, 1)]).is_empty()); // the A up is not above the higher A down
        assert!(run_days(&[(100.0, -1), (101.0, -1), (101.0, 0), (101.0, 0), (101.0, 0), (101.0, 1)]).is_empty()); // gap too long
    }
}
