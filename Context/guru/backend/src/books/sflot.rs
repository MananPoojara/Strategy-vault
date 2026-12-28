//! Secrets of Floor Traders (1998 edition; research share ... Secrets of Floor Traders (1998 Edition)/Secrets of Floor Traders.pdf, scan, catalogue row D055213). Book id `sflot`.
//! One-Time Framing Down (printed p.95): bar 1 makes a high and a low; bar 2 makes a new low by more than 40 points and no new high; bar 3 does not make a new high by more than 50 points;
//! the three bars may be any consecutive ones (PDF p.82, R4 #776); from a later bar short when price is within 70 points of the previous bar's high, buy stop 60 points above that high. The mirror (One-Time Framing Up) is the same rule inverted.
//! Lane K3 (14 Dec 2026), R4 #466 (no printed exit in a day trade = exit at the session close). Independent reference authors/conv-1123/K2/q776/sflot_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "sflot";
const ID: &str = "sflot_otf";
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
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("sflot", "Secrets of Floor Traders", "one-time framing")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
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

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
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
    fn sflot_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
