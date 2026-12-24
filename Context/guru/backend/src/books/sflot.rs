//! Secrets of Floor Traders (1998 edition; research share ... Secrets of Floor Traders (1998 Edition)/Secrets of Floor Traders.pdf, scan, catalogue row D055213). Book id `sflot`.
//! One-Time Framing Down (printed p.95): bar 1 makes a high and a low; bar 2 makes a new low by more than 40 points and no new high; bar 3 does not make a new high by more than 50 points;
//! from the 4th 30-minute bar short when price is within 70 points of the previous bar's high, buy stop 60 points above that high. The mirror (One-Time Framing Up) is the same rule inverted.
//! Lane K3 (14 Dec 2026), R4 #466 (no printed exit in a day trade = exit at the session close). Independent reference authors/conv-1123/K3/sflot_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "sflot";
const ID: &str = "sflot_otf";
const REF_PX: f64 = 965.;

const NOTE: &str = "[Declared adaptation (R4 #340/#380/#466) + 4 counted unstated choices] The book quotes S&P futures points in 1997 quotes (96500 = 965.00): 40/50/70/60 'points' are 0.40/0.50/0.70/0.60 index points at about 965, carried as price-relative amounts, scaled = points x previous close / 965 (the currn/trmz convention), index minutes only. \
(1) 30-minute bars count from the session open; the three confirming bars are the first three; Up is the exact mirror. (2) Entries are taken from the 4th bar up to 12:00, one trade a day, the first bar whose range reaches the entry level (sell limit at previous-bar high - 70 points, filled at the level or the open when gapped through). (3) The buy stop (short) / sell stop (long) starts 60 points beyond the previous bar's high/low and works from the minute after the fill; it is then trailed to 60 points beyond the last completed 30-minute bar, moved only in the trade's favour, from the first minute of the next bar (\"always 5-8 ticks below the previous 30 minute bar's low\", PDF p.74, mirror p.75; the trailing stop for this setup, PDF p.91; 60 points is inside 5-8 ticks). The option \"Stop stays where first set\" is the earlier behaviour [labelled]. (4) No fixed profit target is printed: the position is closed at the session's last close (R4 #466). Not coded: \"If you get over 200 points in this trade, I highly suggest you lock in some profit\" (PDF p.91) names no level. Index series only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Floor traders One-Time Framing: three confirming 30-minute bars, enter 70 points from the previous bar's extreme, 60-point stop trailed bar by bar, out at the close", group: "Secrets of Floor Traders · One-time framing (p.89-102)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"A. The first 30 minute bar makes a high and a low. B. The second 30 minute bar makes a new low by more than 40 points and doesn't make a new high. C. The third 30 minute bar does not make a new high by more than 50 points\" (p.95)",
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
        let (h1, l1, h2, l2, h3, l3) = (bars[0].2, bars[0].3, bars[1].2, bars[1].3, bars[2].2, bars[2].3);
        let down = l2 < l1 - 0.40 * k && h2 <= h1 && h3 <= h1.max(h2) + 0.50 * k;
        let up = h2 > h1 + 0.40 * k && l2 >= l1 && l3 >= l1.min(l2) - 0.50 * k;
        let dir = if down { -1. } else if up { 1. } else { continue };
        let noon = 12 * 60;
        for b in 3..bars.len() {
            if mins[bars[b].0].m >= noon { break; }
            let prev = if dir < 0. { bars[b - 1].2 } else { bars[b - 1].3 };
            let level = if dir < 0. { prev - lim * k } else { prev + lim * k };
            let beyond = if dir < 0. { stp * k } else { -stp * k };
            let mut st = prev + beyond;
            let Some(f) = (bars[b].0..=bars[b].1).find(|&j| if dir < 0. { mins[j].h >= level } else { mins[j].l <= level }) else { continue };
            let ep = if dir < 0. { mins[f].o.max(level) } else { mins[f].o.min(level) };
            let mut done = None;
            let mut cur = b;
            for (j, m) in mins.iter().enumerate().skip(f + 1) {
                while j > bars[cur].1 {
                    if trail { st = if dir < 0. { st.min(bars[cur].2 + beyond) } else { st.max(bars[cur].3 + beyond) }; }
                    cur += 1;
                }
                if if dir < 0. { m.h >= st } else { m.l <= st } { done = Some(if dir < 0. { m.o.max(st) } else { m.o.min(st) }); break; }
            }
            let (xp, why) = match done { Some(px) => (px, "stop"), None => (mins[mins.len() - 1].c, "session close") };
            out.push(day_trade(dir, i, ep, i, xp, why, "limit", false));
            break;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sflot_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
