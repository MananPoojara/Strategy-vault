//! Thomas L. Busby, "The Markets Never Sleep" (Wiley 2007), chapter 7 'Short-term strategies around the world' (printed pp.114-118, pdf pp.134-138; stop rule pdf p.152): the first 30-minute bar of the New York session is the reference bar; a break above it buys, below it sells;
//! buy at the top of the bar rounded up to the next nickel plus a penny, sell at the bottom rounded down to the nickel less a penny (GOOG: low 406.72, entry 406.69); target = the bar's low plus the average true range (long) or the bar's high minus the ATR (short); scale out in thirds
//! (about .25 to .30 and .50 a share on a stock of about $87, rest at the target). Catalogue book D012485, text D012485.txt; book id `bbmns` (busby.ts). Lane K2 (catalogue 1214, 17 Dec 2026).
//! SPY 1-minute bars only (R4 #476). Independent check authors/catalog-1214/K2w/mnsl_cmp.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{fill_px, session_open, Level};

pub const BOOK: &str = "bbmns";
pub const ID: &str = "mnsl_open30";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[Declared adaptation (R4 #340, #476): the book trades single stocks chosen by ATR, beta and volume (Stock Box software) at the 8:30-9:00 Central bar; run on the 1-minute bars of SPY, reference bar 9:30-9:59 New York] Book rule (ch.7 pp.114-118, stop p.152): the first 30-minute bar is the reference bar; a break above it buys at the top rounded up to the next nickel plus a penny, a break below sells at the bottom rounded down to the nickel less a penny (GOOG example 406.72 to 406.69); the profit target is the bar's low plus the ATR (long) or the bar's high minus the ATR (short); trade in thirds, exit one third at .25 to .30 a share, one at .50 and the last third at the target. Five counted unstated choices (R4 #339, #491): (1) the ATR is the simple mean of the true range of the 14 days before the day (the book gives no length); (2) the initial stop is the opposite side of the reference bar (the book gives none for the intraday trade; it uses the bar's high/low as the stop for gold, p.150); (3) an open trade is closed at the last minute's close of the day (no time exit printed); (4) at most one trade a day, the first break (the book states no limit); (5) the share amounts .25 and .50 a share on a stock of $87.5 are carried as the same share of the entry price (0.2857 percent and 0.5714 percent). Labelled conventions, not counted: one trade a day (the first break), a minute that touches both entry levels is no signal, exit tests start the minute after the fill, within a minute the stop is taken before a target. The book's short-side level for Best Buy (44.50 to 44.44, a nickel and a penny below) differs from its Google level (a penny below the nickel); the card uses the Google one on both sides. Printed examples (PCU, BBY, GOOG on July 2006) are single stocks and cannot be reproduced on SPY.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Busby first-30-minute bar break: buy above (sell below) the opening bar, ATR target, scale out in thirds", group: "Busby · The Markets Never Sleep",
        session: 0, dir: "Long/Short", status: Status::NotTestable("coded on the 1-minute bars of SPY (R4 #476) and checked against an independent reference (0 mismatches over 6,415 trades), but five unstated choices are counted (ATR length, initial stop, close at the last minute, one trade a day, the .25 and .50 a share carried as shares of the price), over the four allowed by decision 487 (d), so the card is held (R4 #491)"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"That opening 30-minute price bar (formed between 8:30 and 9:00 AM Central Time) becomes my reference bar\"",
            "E|\"I always round up to the next nickel and add a penny to obtain my purchase price\"; short: \"I take the low of the bar, bump down a nickel, and move down one additional penny\"",
            "X|\"I take the low of $86.35 and add $4.08 (the ATR)\" (target), short: the high less the ATR; \"When I make .25 or .30 per share, I exit at least a third of my positions. Then when I have made .50 or so, I exit another third. Then I hold the remaining third to reach my final profit target\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("bbmns", "Busby first 30-minute bar", "reference-bar break with ATR target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "atr", label: "ATR days (14)", def: 14., min: 3., max: 30., step: 1. }, ParamDef { key: "s1", label: "First third out at this share of the entry price (0.25 / 87.5)", def: 0.25 / 87.5, min: 0.0005, max: 0.02, step: 0.0005 }, ParamDef { key: "s2", label: "Second third out at this share of the entry price (0.50 / 87.5)", def: 0.5 / 87.5, min: 0.0005, max: 0.03, step: 0.0005 }])
}

fn nick_up(x: f64) -> f64 { ((x * 100.).round() / 5.).ceil() * 0.05 }
fn nick_dn(x: f64) -> f64 { ((x * 100.).round() / 5.).floor() * 0.05 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return None; }
    let mm = x.minutes?;
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (na, s1, s2) = (g("atr").round() as usize, g("s1"), g("s2"));
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let n = c.len();
    let tr = |d: usize| if d == 0 { h[0] - l[0] } else { (h[d] - l[d]).max((h[d] - c[d - 1]).abs()).max((l[d] - c[d - 1]).abs()) };
    let mut out = vec![];
    for i in from.max(na + 1)..=to.min(n - 1) {
        let atr = (i - na..i).map(tr).sum::<f64>() / na as f64;
        let date = &x.r[i].date;
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(&x.r[i].ticker, date);
        let bars: Vec<_> = min.into_iter().filter(|m| m.m >= open && m.m < 16 * 60).collect();
        let (refb, rest): (Vec<_>, Vec<_>) = bars.into_iter().partition(|m| m.m < open + 30);
        if refb.is_empty() || rest.is_empty() || atr <= 0. { continue; }
        let hi = refb.iter().map(|m| m.h).fold(f64::MIN, f64::max);
        let lo = refb.iter().map(|m| m.l).fold(f64::MAX, f64::min);
        let (up, dn) = (nick_up(hi) + 0.01, nick_dn(lo) - 0.01);
        // entry: the first minute that reaches a level (both in one minute: no signal today)
        let Some(k0) = rest.iter().position(|b| b.h >= up || b.l <= dn) else { continue };
        let b0 = &rest[k0];
        if b0.h >= up && b0.l <= dn { continue; }
        let d = if b0.h >= up { 1. } else { -1. };
        let ep = fill_px(b0, Level { up: d > 0., px: if d > 0. { up } else { dn } });
        let (stop, tgt) = if d > 0. { (lo, lo + atr) } else { (hi, hi - atr) };
        let (l1, l2) = (ep * (1. + d * s1), ep * (1. + d * s2));
        let (l1, l2) = if d > 0. { (l1.min(tgt), l2.min(tgt)) } else { (l1.max(tgt), l2.max(tgt)) };
        let mut got: Vec<(f64, &str)> = vec![]; // exit prices of the thirds, in order
        let lv = [l1, l2, tgt];
        let mut next = 0usize;
        let mut why = "end of day";
        for b in &rest[k0 + 1..] {
            let hs = (d > 0. && b.l <= stop) || (d < 0. && b.h >= stop);
            if hs { let px = fill_px(b, Level { up: d < 0., px: stop }); while got.len() < 3 { got.push((px, "stop")); } why = "stop"; break; }
            while next < 3 && ((d > 0. && b.h >= lv[next]) || (d < 0. && b.l <= lv[next])) { let px = fill_px(b, Level { up: d > 0., px: lv[next] }); got.push((px, if next == 2 { "target" } else { "scale-out" })); next += 1; }
            if got.len() == 3 { why = "target"; break; }
        }
        let last = rest[rest.len() - 1].c;
        while got.len() < 3 { got.push((last, "end of day")); }
        let ex: Vec<(usize, f64, f64)> = got.iter().map(|&(px, _)| (i, px, 1. / 3.)).collect();
        let xp = got.iter().map(|q| q.0).sum::<f64>() / 3.;
        out.push(Trade { dir: d, legs: vec![Leg { i, px: ep, w: 1. }], exit_i: i, exit_px: xp, reason: format!("{} of the first-30-minute bar, exits {}", if d > 0. { "break above the high" } else { "break below the low" }, why), entry_kind: "open", signal_i: i, open: false, exits: ex });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nickel_rounding_follows_the_printed_examples() {
        assert!((nick_up(87.50) + 0.01 - 87.51).abs() < 1e-9);
        assert!((nick_dn(406.72) - 0.01 - 406.69).abs() < 1e-9);
        assert!((nick_up(45.17) - 45.20).abs() < 1e-9);
    }
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("mnsl_x", &x, 0, 30, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "The book trades single stocks at the open (Southern Copper, Best Buy, Google); run on the 1-minute bars of SPY, reference bar 9:30-9:59 New York (R4 #340, #476)",
    basis: "Busby, The Markets Never Sleep, chapter 7 (pp.114-118); independent check authors/catalog-1214/K2w/mnsl_cmp.py",
};
