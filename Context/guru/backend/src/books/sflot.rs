//! Secrets of Floor Traders (1998 edition; research share ... Secrets of Floor Traders (1998 Edition)/Secrets of Floor Traders.pdf, scan, catalogue row D055213). Book id `sflot`.
//! One-Time Framing Down (printed p.95): bar 1 makes a high and a low; bar 2 makes a new low by more than 40 points and no new high; bar 3 does not make a new high by more than 50 points;
//! the three bars may be any consecutive ones (PDF p.82, R4 #776); from a later bar short when price is within 70 points of the previous bar's high, buy stop 60 points above that high. The mirror (One-Time Framing Up) is the same rule inverted.
//! Lane K3 (14 Dec 2026), R4 #466 (no printed exit in a day trade = exit at the session close). Independent reference authors/conv-1123/K2/q776/sflot_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "sflot";
const ID: &str = "sflot_otf";
const JUMP: &str = "sflot_jump";
const JUMP_NOTE: &str = "[Declared adaptation (R4 #340/#380/#466) + 4 counted unstated choices (#339/#400), R4 #1019] Levin's chapter, 10-minute candles (PDF pp.43, 49-72). Printed: enter by stop order one tick (10 points) past the previous candle's body when it has the opposite colour; if the 10-minute candle closes without the engulfment, get out at once; protective stop one tick past the previous candle's wick; move the stop to break-even after about 100 points; a previous body of at least one tick. Choices: (1) an open position is closed at the session close; (2) points of 1997 S&P quotes (96500 = 965.00) carried as price-relative amounts; (3) 'works best at the top or bottom of the range' is not a filter; (4) one position at a time. The p.67 long example puts the buy stop just above the previous red candle's CLOSE, which is no engulfment under pp.43/63 and does not mirror p.65: coded from the printed rule (above the open). Entry and exit order inside a day comes from the minute bars, not from the daily bar.";
const REF_PX: f64 = 965.;

const NOTE: &str = "[Declared adaptation (R4 #340/#380/#466) + 4 counted unstated choices] The book quotes S&P futures points in 1997 quotes (96500 = 965.00): 40/50/70/60 'points' are 0.40/0.50/0.70/0.60 index points at about 965, carried as price-relative amounts, scaled = points x previous close / 965 (the currn/trmz convention), index minutes only. \
As printed: any three consecutive 30-minute bars of the session can start the framing (PDF p.82), bar 3 is compared with the previous bar (pp.74-75), and no entry is taken once a bar has gone more than 5 ticks against the previous bar (\"Stop One Time Framing\"); Up is the exact mirror. Entries are taken on a later bar (sell limit at the previous bar's high - 70 points, filled at the level or the open when gapped through), with the buy stop (short) / sell stop (long) 60 points beyond that bar, working from the next minute (from the fill minute itself when the entry filled at that minute's open, a gap). No fixed profit target is printed. Four counted unstated choices: (1) no entry from a bar starting 12:00 or later; (2) one trade a day; (3) the trailing stop (PDF pp.74-75, printed as 5-8 ticks beyond the previous bar) is set 60 points beyond each completed bar, only in the trade's favour (PDF p.91 prints 60 for the first stop only); (4) a position still open is closed at the session's last close (R4 #466). Bar clock from the session open. PDF p.91's advice to protect a gain over 200 points is not applied (no amount is printed). Index series only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Floor traders One-Time Framing: three confirming 30-minute bars, enter 70 points from the previous bar's extreme, 60-point stop trailed bar by bar, out at the close", group: "Secrets of Floor Traders · One-time framing (p.89-102)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"A. The first 30 minute bar makes a high and a low. B. The second 30 minute bar makes a new low by more than 40 points and doesn't make a new high. C. The third 30 minute bar does not make a new high by more than 50 points\" (p.95)",
            "F|\"It can start at any bar\" (PDF p.82): any three consecutive 30-minute bars, bar 3 against the previous bar, until a bar goes more than 5 ticks against the previous one (PDF pp.74-75)",
            "E|\"Now in the fourth 30 minute bar I get short the market when it gets within 70 points of the previous (30 minute) bars high ... if the previous high was 96500 I want to get short at 96430\" (p.95)",
            "X|\"I put my buy stop 60 points above the previous 30 minute bars high ... (With this technique I almost always risk about 130 points)\" (p.95); the stop is then trailed 60 points beyond the last completed 30-minute bar (PDF pp.74-75, 91); otherwise out at the session close"],
        notes: NOTE, claim: None },
    StrategyDef { id: JUMP, name: "Jumping the engulfments: 10-minute stop entry as price passes the previous candle's body, out if the candle closes without the engulfment", group: "Secrets of Floor Traders · Engulfments (10-minute)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"I then can put a sell stop at 91490\" one tick under the price of 91500 that makes a down engulfment (PDF p.63); buy stops mirrored above (PDF p.43: only the bodies must be engulfed)",
            "X|\"if ... you do not get an engulfment at the end of the 10 minute period ... you should cover the position immediately\" (PDF p.63)",
            "X|\"The technically correct place for the buy stop ... is 1 tick or 10 points) above the previous bar's high\" (PDF p.65; sell stop under the low, p.67); to break-even after about 100 points (PDF p.71); otherwise the session close",
        ],
        notes: JUMP_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("sflot", "Secrets of Floor Traders", "one-time framing")), JUMP => Some(("sflot", "Secrets of Floor Traders", "jumping the engulfments")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == JUMP { return Some(vec![ParamDef { key: "be", label: "Move the stop to break-even after this many points (printed about 100; 0 = never)", def: 100., min: 0., max: 500., step: 10. }]); }
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("lim", "Entry distance from the previous bar's extreme, points (printed 70)", 70., 20., 150., 10.), p("stop", "Stop beyond the previous bar's extreme, points (printed 60)", 60., 20., 150., 10.), p("fix", "Stop stays where first set (1) instead of trailing (0, printed) [labelled]", 0., 0., 1., 1.)])
}

// Framing direction once each (high, low) bar has closed: any three consecutive bars start it (PDF p.82), bar 3 against the previous bar (pp.74-75 rule 3),
// and it stops when a bar goes more than 5 ticks against the previous one ("Stop One Time Framing").
fn framing(b: &[(f64, f64)], k: f64) -> Vec<f64> {
    let mut on = 0.;
    (0..b.len()).map(|j| {
        if j > 0 && ((on > 0. && b[j].1 < b[j - 1].1 - 0.50 * k) || (on < 0. && b[j].0 > b[j - 1].0 + 0.50 * k)) { on = 0.; }
        if j >= 2 {
            let ((h1, l1), (h2, l2), (h3, l3)) = (b[j - 2], b[j - 1], b[j]);
            if l2 < l1 - 0.40 * k && h2 <= h1 && h3 <= h2 + 0.50 * k { on = -1.; } else if h2 > h1 + 0.40 * k && l2 >= l1 && l3 >= l2 - 0.50 * k { on = 1.; }
        }
        on
    }).collect()
}

/// One session of 10-minute candles from 1-minute bars: (entry minute index, direction, entry, exit, reason).
fn jumps(m: &[Bar1], open: u16, k: f64, be: f64) -> Vec<(f64, f64, f64, &'static str)> {
    let tick = 0.10 * k;
    let mut bars: Vec<(usize, usize, f64, f64, f64, f64)> = Vec::new(); // first, last, open, high, low, close
    let mut slot = u16::MAX;
    for (j, b) in m.iter().enumerate() {
        let s = (b.m - open) / 10;
        if s != slot { slot = s; bars.push((j, j, b.o, b.h, b.l, b.c)); } else { let t = bars.last_mut().unwrap(); t.1 = j; t.3 = t.3.max(b.h); t.4 = t.4.min(b.l); t.5 = b.c; }
    }
    let mut out = Vec::new();
    let mut free = 0; // first minute not inside a position
    for w in bars.windows(2) {
        let (prev, cur) = (w[0], w[1]);
        let body = prev.5 - prev.2;
        if body.abs() < tick * (1. - 1e-9) { continue; }
        let d: f64 = if body > 0. { -1. } else { 1. }; // short after a rising candle, long after a falling one
        let level = prev.2 + d * tick;
        let Some(f) = (cur.0.max(free)..=cur.1).find(|&j| if d > 0. { m[j].h >= level } else { m[j].l <= level }) else { continue };
        let ep = if d > 0. { m[f].o.max(level) } else { m[f].o.min(level) };
        let mut st = if d > 0. { prev.4 - tick } else { prev.3 + tick };
        let mut done: Option<(usize, f64, &'static str)> = None;
        for j in f + usize::from(ep != m[f].o)..m.len() {
            let b = &m[j];
            if if d > 0. { b.l <= st } else { b.h >= st } { done = Some((j, if d > 0. { b.o.min(st) } else { b.o.max(st) }, "stop")); break; }
            if j == cur.1 && d * (b.c - prev.2) <= 0. { done = Some((j, b.c, "candle closed without the engulfment")); break; }
            if be > 0. && d * (if d > 0. { b.h } else { b.l } - ep) >= be * k / 100. { st = if d > 0. { st.max(ep) } else { st.min(ep) }; }
        }
        let (xj, xp, why) = done.unwrap_or((m.len() - 1, m[m.len() - 1].c, "session close"));
        // a fill inside the candle's last minute skips the loop's close test, so it is made here
        let (xj, xp, why) = if f == cur.1 && ep != m[f].o && d * (m[f].c - prev.2) <= 0. { (f, m[f].c, "candle closed without the engulfment") } else { (xj, xp, why) };
        free = xj + 1;
        out.push((d, ep, xp, why));
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == JUMP {
        if from > to || to >= x.r.len() { return Some(vec![]); }
        let Some(mm) = x.minutes else { return Some(vec![]) };
        let be = p.get("be").copied().unwrap_or(100.);
        let mut out = Vec::new();
        for i in from.max(1)..=to {
            let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
            let Some(min) = mm.day(date) else { continue };
            let open = session_open(ticker, date);
            let mins: Vec<Bar1> = min.into_iter().filter(|b| b.m >= open).collect();
            if mins.is_empty() { continue; }
            for (d, ep, xp, why) in jumps(&mins, open, x.c[i - 1] / REF_PX, be) { out.push(day_trade(d, i, ep, i, xp, why, "limit", false)); }
        }
        return Some(out);
    }
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (lim, stp, trail) = (g("lim", 70.) / 100., g("stop", 60.) / 100., g("fix", 0.) < 0.5);
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let mins: Vec<Bar1> = min.into_iter().filter(|b| b.m >= open).collect();
        if mins.is_empty() { continue; }
        let k = x.c[i - 1] / REF_PX;
        let mut bars: Vec<(usize, usize, f64, f64)> = Vec::new(); // first, last, high, low
        let mut slot = u16::MAX;
        for (j, b) in mins.iter().enumerate() {
            let s = (b.m - open) / 30;
            if s != slot { slot = s; bars.push((j, j, b.h, b.l)); } else { let t = bars.last_mut().unwrap(); t.1 = j; t.2 = t.2.max(b.h); t.3 = t.3.min(b.l); }
        }
        if bars.len() < 5 { continue; }
        let state = framing(&bars.iter().map(|b| (b.2, b.3)).collect::<Vec<_>>(), k);
        let noon = 12 * 60;
        for b in 3..bars.len() {
            if mins[bars[b].0].m >= noon { break; }
            let dir: f64 = state[b - 1];
            if dir == 0. { continue; }
            let prev = if dir < 0. { bars[b - 1].2 } else { bars[b - 1].3 };
            let level = if dir < 0. { prev - lim * k } else { prev + lim * k };
            let beyond = if dir < 0. { stp * k } else { -stp * k };
            let mut st = prev + beyond;
            let Some(f) = (bars[b].0..=bars[b].1).find(|&j| if dir < 0. { mins[j].h >= level } else { mins[j].l <= level }) else { continue };
            let ep = if dir < 0. { mins[f].o.max(level) } else { mins[f].o.min(level) };
            let mut done = None;
            let mut cur = b;
            for (j, m) in mins.iter().enumerate().skip(f + usize::from(ep != mins[f].o)) { // R4 #914
                while j > bars[cur].1 {
                    if trail { st = if dir < 0. { st.min(bars[cur].2 + beyond) } else { st.max(bars[cur].3 + beyond) }; }
                    cur += 1;
                }
                if if dir < 0. { m.h >= st } else { m.l <= st } { done = Some(if dir < 0. { m.o.max(st) } else { m.o.min(st) }); break; }
            }
            let (xp, why) = match done { Some(px) => (px, "stop"), None => (mins[mins.len() - 1].c, "session close") };
            let t = day_trade(dir, i, ep, i, xp, why, "limit", false);
            crate::intraday::note_fill(ticker, &t, (mins[f].m, 0, false)); // R4 #1087: the order starts after the third bar
            out.push(t);
            break;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn framing_starts_anywhere_uses_the_previous_bar_and_stops() {
        // bar 3 low 997.8 is under bar 2's 999 by more than 5 ticks: no framing, although it is within 0.5 of bar 1's low
        assert_eq!(framing(&[(1000., 998.), (1001., 999.), (1001., 997.8)], 1.), [0., 0., 0.]);
        // starts at the second bar, then stops when a low breaks the previous low by more than 0.5
        assert_eq!(framing(&[(1000., 990.), (999., 991.), (1000., 992.), (1001., 991.8), (1001., 991.)], 1.), [0., 0., 0., 1., 0.]);
    }
    #[test]
    fn jump_enters_past_the_body_and_leaves_when_the_candle_closes_back() {
        let b = |m: u16, o: f64, h: f64, l: f64, c: f64| Bar1 { m, o, h, l, c };
        // green candle 964 to 965, then price dips to 963.5 (sell stop 963.9) and the candle closes back at 964.5
        let v = [b(570, 964., 965.2, 963.9, 965.), b(580, 965., 965.1, 963.5, 963.6), b(589, 963.6, 964.6, 963.6, 964.5)];
        assert_eq!(jumps(&v, 570, 1., 100.), [(-1., 963.9, 964.5, "candle closed without the engulfment")]);
    }
    #[test]
    fn sflot_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
