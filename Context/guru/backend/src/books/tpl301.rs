//! Thompson (ed.), 'Trading Plans 301' (Trend Dynamics Letter, 1999; research share copy), 'Enhancing Risk/Reward Through Understanding Mean Reversion', the Three Higher / Lower
//! Closes system, pdf pp.104-105 (Table 10). Book id `tpl301`. Lane K4 (catalogue-1214, D050962; lead audit 16 Dec 2026 found the rule). The Crabel NR4 + ORB system is not coded
//! here (the ORB stretch as printed is unclear). The 7/65 SMA crossover with a $1,500 stop (pdf pp.89-90) is `tpl301_sf_7_65` (R4 #1018 item 6). Independent reference authors/catalog-1214/k4/tpl301_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tpl301";
const ID: &str = "tpl301_three_closes";
const SF: &str = "tpl301_sf_7_65";
const SF_NOTE: &str = "[4 unstated choices; unverified] pdf p.89: 7-day and 65-day simple averages with a $1500 stop, Swiss Franc, May 1989 to June 1995, 3 contracts, $86,801 (no costs stated). Choices: (1) a cross on a close is filled at the next open; (2) the stop is $1,500 per contract from the fill; (3) it is an intraday stop (a gap fills at the open); (4) after a stop, wait for the next cross. Python check on the Norgate back-adjusted &6S, same window, 3 contracts, 28 Dec 2026: $140,625 (29 trades), the same as the engine. The printed $86,801 is not reproduced.";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf p.105): 'three up days that close successively higher followed by a higher opening on the fourth day. A stop is placed at the 10-day average range away from the opening. One sells on the higher opening, then holds until stopped out or until the next day's open, whichever comes first. (Reverse these rules for a buy.)' Table 10 (p.104) lists 30 US futures markets June 1988 to January 1996: 5,269 trades (2,593 buys, 2,676 sells), $221,387 gross profit. Unstated: (1) 'higher opening' = the open above the previous close (lower for a buy); the three days each close above the close before; (2) the average range is the mean of high minus low over the 10 days before the fourth day, and the stop is touched when the fourth day's high reaches it (low for a buy), filled at the stop; (3) otherwise the position is closed at the next day's open; no costs. Adaptation: the Norgate back-adjusted continuous contracts stand for the book's contracts.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Three Higher / Lower Closes: fade the fourth day's open, 10-day average range stop, exit at the next open", group: "Trading Plans 301 · Mean reversion", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"three up days that close successively higher followed by a higher opening on the fourth day ... One sells on the higher opening\" (reverse for a buy) (pdf p.105)",
            "X|\"A stop is placed at the 10-day average range away from the opening ... then holds until stopped out or until the next day's open, whichever comes first\" (pdf p.105)"],
        notes: NOTE, claim: None },
    StrategyDef { id: SF, name: "Swiss Franc 7 / 65-day average crossover with a $1,500 stop", group: "Trading Plans 301 · Trend", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"a dual-moving average crossover system using 7-day and 65-day simple moving averages ... to trading 3 contracts in the Swiss Franc\" (pdf p.89): long when the 7-day average crosses above the 65-day, short when it crosses below",
            "X|\"with a $1500 stop\" (pdf p.89); otherwise the opposite cross reverses the trade"],
        notes: SF_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some(("tpl301_three_closes", "Three higher / lower closes", "mean reversion fade")),
    SF => Some(("tpl301_sf_7_65", "7 / 65-day crossover, $1,500 stop", "trend")),
    _ => None,
} }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == SF { return Some(vec![]); }
    if id != ID { return None; }
    Some(vec![ParamDef { key: "range_days", label: "Average range days (printed 10)", def: 10., min: 3., max: 30., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == SF { return (from < to && to < x.r.len()).then(|| sf(x, from, to)); }
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let n = p.get("range_days").copied().unwrap_or(10.).round().max(2.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    for t in from.max(n).max(3)..=to {
        if ![o[t], h[t], l[t], if t < to { o[t + 1] } else { c[t] }].iter().all(|v| v.is_finite()) { continue; }
        if !(1..=3).all(|k| c[t - k].is_finite() && c[t - k - 1].is_finite()) { continue; }
        let up = c[t - 3] > c[t - 4] && c[t - 2] > c[t - 3] && c[t - 1] > c[t - 2];
        let dn = c[t - 3] < c[t - 4] && c[t - 2] < c[t - 3] && c[t - 1] < c[t - 2];
        let dir = if up && o[t] > c[t - 1] { -1. } else if dn && o[t] < c[t - 1] { 1. } else { continue };
        let ar = (t - n..t).map(|j| h[j] - l[j]).sum::<f64>() / n as f64;
        let stop = o[t] - dir * ar;
        let hit = if dir < 0. { h[t] >= stop - 1e-9 } else { l[t] <= stop + 1e-9 }; // a touch to rounding is a touch
        let open = !hit && t == to; // the exit (next open) is after the window
        let (xi, xp, why) = if hit { (t, stop, "stop") } else if open { (t, c[t], "open") } else { (t + 1, o[t + 1], "next open") };
        out.push(Trade { dir, legs: vec![Leg { i: t, px: o[t], w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: t - 1, open, exits: vec![] });
    }
    Some(out)
}

/// Fixed US$ stop, so only on a futures context; elsewhere no trades.
fn sf(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (fast, slow) = (crate::connors::sma(&x.c, 7), crate::connors::sma(&x.c, 65));
    let mut pos = crate::books::tselhs::Book::new();
    let mut stop = f64::NAN;
    for t in from.max(2)..=to {
        let d = pos.side();
        if d != 0. && d * (x.o[t] - stop) <= 0. { pos.exit(t, x.o[t], "stop (gap)"); }
        let (a, b) = (fast[t - 1] - slow[t - 1], fast[t - 2] - slow[t - 2]);
        let s = if a > 0. && b <= 0. { 1. } else if a < 0. && b >= 0. { -1. } else { 0. };
        if s != 0. && s != pos.side() {
            if let Some(pts) = crate::futures::usd_points(x, t, 1500.) { pos.enter(s, t, x.o[t], "open"); stop = x.o[t] - s * pts; }
        }
        let d = pos.side();
        if d != 0. && if d > 0. { x.l[t] <= stop } else { x.h[t] >= stop } { pos.exit(t, stop, "stop"); }
    }
    pos.done(to, x.c[to])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn ctx_run(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn three_higher_closes_and_a_higher_open_sell_and_exit_at_the_next_open() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..12).map(|_| (100., 101., 99., 100.)).collect(); // average range 2
        v.push((100., 101.5, 99.5, 101.)); v.push((101., 102.5, 100.5, 102.)); v.push((102., 103.5, 101.5, 103.)); // 12,13,14 closes 101,102,103 above 100
        v.push((104., 104.5, 103., 103.5)); // 15: open 104 > 103: sell at 104, stop 106 not reached
        v.push((103., 104., 102., 103.)); // 16: exit at its open 103
        let t = ctx_run(&v);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 15, 104., 16, 103.));
    }
    #[test]
    fn the_stop_is_filled_when_the_high_reaches_it() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..12).map(|_| (100., 101., 99., 100.)).collect();
        v.push((100., 101.5, 99.5, 101.)); v.push((101., 102.5, 100.5, 102.)); v.push((102., 103.5, 101.5, 103.));
        v.push((104., 107., 103., 106.)); // stop 104 + 2.07 reached
        v.push((106., 107., 105., 106.));
        let t = ctx_run(&v);
        assert_eq!((t[0].exit_i, t[0].reason.as_str()), (15, "stop"));
    }
    /// Dumps the card's trades on a Norgate back-adjusted file (TPL301_DUMP=<out.tsv>, TPL301_DIR=<norgate dir>, TPL301_SYM=&CL) for authors/catalog-1214/k4/tpl301_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(dir), Ok(sym)) = (std::env::var("TPL301_DUMP"), std::env::var("TPL301_DIR"), std::env::var("TPL301_SYM")) else { return };
        let rows: Vec<(String, [f64; 4])> = std::fs::read_to_string(format!("{dir}/{sym}_CCB.csv")).unwrap().lines().skip(1).filter_map(|l| {
            let c: Vec<&str> = l.split(',').map(|s| s.trim_matches('"')).collect();
            Some((c[0].to_string(), [c[3].parse().ok()?, c[4].parse().ok()?, c[5].parse().ok()?, c[6].parse().ok()?]))
        }).collect();
        let r: Vec<crate::Row> = rows.iter().map(|(d, a)| crate::Row { ticker: "x".into(), date: d.clone(), open: a[0], high: a[1], low: a[2], close: a[3], volume: Some(0.) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\n", tr.dir, rows[tr.legs[0].i].0, rows[tr.exit_i].0, tr.reason, tr.legs[0].px, tr.exit_px); }
        std::fs::write(out, s).unwrap();
    }
}
