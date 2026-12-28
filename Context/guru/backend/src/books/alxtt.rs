//! Colin Alexander, "Timing Techniques for Commodity Futures Markets" (McGraw-Hill 2008; catalogue row D039297, audit report authors/audit-reads/reports/D039297.md), ch.16 Stock Indexes,
//! Table 16-1 "The Presidential Cycle: When to Buy and Sell" (printed pp.167-169, pdf pp.188-190): "Buy the Dow Jones Industrial Average in the last week of October, two years before the next
//! Presidential election. Sell in the first week of January after the Presidential election." Book id `alxtt`. Lane K6 (19 Dec 2026). Independent check authors/conv-1214/K6/alxtt_ref.py.
//! Price-rule cards (R4 #1049, K4, 28 Dec 2026): NOT COMPILED, no independent reference yet.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "alxtt";
const ID: &str = "alxtt_presidential";
const PR: [(&str, &str, &[&str]); 5] = [
    ("alxtt_wm_close", "Alexander W/M on the closing line: buy the close above point 3 of a W (short: M)", &["E|\"A close above the close at 3 confirms the W\" after a low at 4 no lower than 2; sell the mirrored M (pp.32-33). X|stop just beyond the turn used to enter (p.35); out on a new close beyond the previous zigzag turn"]),
    ("alxtt_price_rules", "Alexander price rules 1-4: three-bar close, reversal, gap and island", &["E|three closes in the upper half, the last in the top 25% (two with a reversal bar or a gap, one with an island); sell mirrored (pp.51-53). X|stop just beyond the price rule (pp.213, 258); opposite signal (p.258)"]),
    ("alxtt_lindahl", "Alexander price rule 5: Lindahl buy and sell", &["E|within 9 bars of the low bar: take out its high, then a prior bar's low, then a prior bar's high closing above the prior close and the open; sell mirrored within 8 (pp.53-55). X|stop beyond the formation; opposite signal"]),
    ("alxtt_double_reversal", "Alexander price rule 6: double reversal", &["E|second reversal bar in the same direction within six bars, both closing in the top (bottom) 25% (p.55). X|stop beyond the pattern; opposite signal"]),
    ("alxtt_three_bars_open", "Alexander three-bars-open: enter with a gap still unfilled on the third day", &["E|\"enter a new trade on a strong close of the third day in the direction of the gapping\" (p.110). X|close beyond the close of the gap (pp.112, 258); opposite signal"]),
];
macro_rules! pr_note { ($r:literal) => { concat!("Entry at the next open after the signal close. Stop one tick beyond the turn or pattern used to enter, intraday (pp.35, 213, 258); the opposite signal closes and reverses (p.258 item 4). [Declared] The book acts only when other indicators confirm; no confirming filter is coded.", $r) } }
const PR_NOTES: [&str; 5] = [
    pr_note!(" [Declared readings] A turn on the line chart is a close lower (higher) than the 2 closes on each side; the zigzag exit is taken on that day's close."),
    pr_note!(" [Declared readings] Three bars including the one that closes in the top 25% (p.52 can also be read as three plus one; p.bars=4 is that reading); reversal = closing-price or high/low reversal (a key reversal is one of these); an island is at most 20 bars."),
    pr_note!(" [Declared readings] The formation low (high) is the lowest (highest) of the last 9 bars when it prints."),
    pr_note!(""),
    pr_note!(" [Declared readings] Full gap (low above the prior high); strong close = top 25% of the range; a later strong close still counts up to 10 days while the gap is unfilled."),
];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Alexander presidential cycle: buy the Dow in the last week of October of the midterm year, sell in the first week of January after the election", group: "Timing Techniques for Commodity Futures Markets \u{b7} Chapter 16", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Buy the Dow Jones Industrial Average in the last week of October, two years before the next Presidential election.\" (Table 16-1 parameter 1, p.168)",
            "X|\"Sell in the first week of January after the Presidential election.\" (Table 16-1 parameter 2)",
        ] }].into_iter().chain(PR.iter().enumerate().map(|(k, &(id, name, rules))| StrategyDef {
        id, name, group: "Timing Techniques for Commodity Futures Markets \u{b7} Price rules", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        notes: PR_NOTES[k], claim: None, rules })).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == ID { return Some((BOOK, "Alexander presidential cycle", "buy last October, sell first January")); }
    PR.iter().find(|q| q.0 == id).map(|q| (BOOK, "Alexander price rules", q.1))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if PR.iter().any(|q| q.0 == id) {
        let mut v = vec![p("tick", "Stop offset (0 = one tick of the traded instrument)", 0., 0., 5., 0.01)];
        match id {
            "alxtt_wm_close" => v.push(p("k", "Closes on each side that make a turn", 2., 1., 10., 1.)),
            "alxtt_price_rules" => { v.push(p("bars", "Bars in the close rule, the top-25% bar included", 3., 3., 4., 1.)); v.push(p("island", "Longest island in bars", 20., 1., 60., 1.)); }
            "alxtt_lindahl" => { v.push(p("buy_bars", "Buy formation within n bars", 9., 3., 20., 1.)); v.push(p("sell_bars", "Sell formation within n bars", 8., 3., 20., 1.)); }
            "alxtt_double_reversal" => v.push(p("within", "Both reversal bars within n bars", 6., 2., 20., 1.)),
            _ => v.push(p("wait", "Last day after the gap on which a strong close counts (gap day = 1)", 10., 3., 30., 1.)),
        }
        return Some(v);
    }
    if id != ID { return None; }
    Some(vec![p("buy_back", "Buy on the n-th last trading day of October of the midterm year (1 = last day; the window is the last week)", 1., 1., 6., 1.), p("sell_day", "Sell on the n-th trading day of January after the election (1 = first day; the window is the first week)", 1., 1., 6., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if PR.iter().any(|q| q.0 == id) { return Some(simulate(x, from, to, &signals(id, x, p), id == "alxtt_wm_close")); }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d).round().max(1.) as usize;
    let (back, sd) = (g("buy_back", 1.), g("sell_day", 1.));
    let ym = |i: usize| -> (i64, u32) { (x.r[i].date[0..4].parse().unwrap_or(0), x.r[i].date[5..7].parse().unwrap_or(0)) };
    let n = x.r.len();
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<usize> = None;
    for i in from..=to {
        let (y, m) = ym(i);
        match cur {
            None if y % 4 == 2 && m == 10 => {
                let later = (i + 1..n).take_while(|&k| ym(k) == (y, 10)).count(); // trading days still to come in October
                if later + 1 == back { cur = Some(i); }
            }
            Some(e) if y % 4 == 1 && m == 1 => {
                let before = (0..i).rev().take_while(|&k| ym(k) == (y, 1)).count();
                if before + 1 == sd {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: i, exit_px: x.c[i], reason: "first week of January after the election".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
                    cur = None;
                }
            }
            _ => {}
        }
    }
    if let Some(e) = cur { if e < to { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); } }
    Some(out)
}

#[derive(Clone, Copy)]
struct Sig { dir: f64, stop: f64, level: Option<f64> } // level: a close beyond it ends the trade (close-only stop)
struct Bars { s: Vec<Option<Sig>>, turn_low: Vec<f64>, turn_high: Vec<f64> }

/// Signal known at the close of each bar. Buy rules are written once and mirrored for sells by negating prices.
fn signals(id: &str, x: &Ctx, p: &Params) -> Bars {
    let n = x.r.len();
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let tick = if g("tick", 0.) > 0.0 { g("tick", 0.) } else { x.market_tick() };
    let mut out = Bars { s: vec![None; n], turn_low: vec![f64::NAN; n], turn_high: vec![f64::NAN; n] };
    let mut both = vec![false; n];
    for dir in [1.0f64, -1.0] {
        let neg = |v: &[f64]| -> Vec<f64> { v.iter().map(|q| -q).collect() };
        let (o, h, l, c) = if dir > 0.0 { (x.o.clone(), x.h.clone(), x.l.clone(), x.c.clone()) } else { (neg(&x.o), neg(&x.l), neg(&x.h), neg(&x.c)) };
        let pos = |i: usize| if h[i] > l[i] { (c[i] - l[i]) / (h[i] - l[i]) } else { 0.5 };
        let gap = |i: usize| i > 0 && l[i] > h[i - 1];
        let gap_dn = |i: usize| i > 0 && h[i] < l[i - 1];
        let rev = |i: usize| i > 0 && ((l[i] < l[i - 1] && c[i] > c[i - 1]) || (pos(i - 1) <= 0.25 && pos(i) >= 0.75));
        let low = |a: usize, b: usize| l[a..=b].iter().copied().fold(f64::INFINITY, f64::min);
        let mut found: Vec<Option<(f64, Option<f64>)>> = vec![None; n]; // (stop, close level) in mirrored prices
        match id {
            "alxtt_wm_close" => {
                let k = g("k", 2.).round().max(1.) as usize;
                let mut turns: Vec<(usize, bool)> = Vec::new(); // (bar, is low), alternating
                let (mut done, mut last_low) = (usize::MAX, f64::NAN);
                for i in 0..n {
                    if i >= 2 * k {
                        let j = i - k;
                        let is_low = (j - k..=i).all(|q| q == j || c[q] > c[j]);
                        let is_high = (j - k..=i).all(|q| q == j || c[q] < c[j]);
                        if is_low || is_high {
                            match turns.last() {
                                Some(&(q, kind)) if kind == is_low => { if (is_low && c[j] < c[q]) || (is_high && c[j] > c[q]) { *turns.last_mut().unwrap() = (j, is_low); } }
                                _ => turns.push((j, is_low)),
                            }
                            if let Some(&(q, true)) = turns.last() { last_low = c[q]; }
                        }
                    }
                    if dir > 0.0 { out.turn_low[i] = last_low; } else { out.turn_high[i] = -last_low; }
                    let m = turns.len();
                    if i > 0 && m >= 3 && turns[m - 1].1 {
                        let (two, three, four) = (turns[m - 3].0, turns[m - 2].0, turns[m - 1].0);
                        if done != three && c[four] >= c[two] && c[i] > c[three] && c[i - 1] <= c[three] { done = three; found[i] = Some((l[four] - tick, None)); }
                    }
                }
            }
            "alxtt_price_rules" => {
                let (bars, isl) = (g("bars", 3.).round().max(3.) as usize, g("island", 20.).round().max(1.) as usize);
                let mut run = 0usize; // closes in the upper half in a row; a close exactly at the middle keeps the previous side
                let mut up = false;
                let mut start = 0usize;
                for i in 0..n {
                    let q = pos(i);
                    if q > 0.5 { up = true; } else if q < 0.5 { up = false; }
                    if up { if run == 0 { start = i; } run += 1; } else { run = 0; }
                    if q < 0.75 { continue; }
                    let mut first = None;
                    if run >= bars { first = Some(start); }
                    if i > 0 && run >= 2 && (rev(i) || rev(i - 1) || gap(i) || gap(i - 1)) { first = Some(first.map_or(i - 1, |f: usize| f.max(i - 1))); }
                    if gap(i) { // island: gapped down into it, gapped up out of it
                        if let Some(s) = (i.saturating_sub(isl)..i).rev().find(|&s| gap_dn(s) && h[s..i].iter().all(|&v| v < l[s - 1].min(l[i]))) { first = Some(s); }
                    }
                    if let Some(f) = first { found[i] = Some((low(f, i) - tick, None)); run = 0; }
                }
            }
            "alxtt_lindahl" => {
                let w = if dir > 0.0 { g("buy_bars", 9.) } else { g("sell_bars", 8.) }.round().max(3.) as usize;
                for e in 2..n {
                    if !(h[e] > h[e - 1] && c[e] > c[e - 1] && c[e] > o[e]) { continue; }
                    for a in (e.saturating_sub(w - 1)..e - 1).rev() {
                        if low(a.saturating_sub(w - 1), a) < l[a] || low(a, e) < l[a] { continue; }
                        let Some(b) = (a + 1..e).find(|&b| h[b] > h[a]) else { continue };
                        if (b.max(a + 1)..e).any(|d| l[d] < l[d - 1]) { found[e] = Some((l[a] - tick, None)); break; }
                    }
                }
            }
            "alxtt_double_reversal" => {
                let w = g("within", 6.).round().max(2.) as usize;
                for i in 1..n {
                    if !(rev(i) && pos(i) >= 0.75) { continue; }
                    if let Some(f) = (i.saturating_sub(w - 1).max(1)..i).find(|&f| rev(f) && pos(f) >= 0.75) { found[i] = Some((low(f - 1, i) - tick, None)); }
                }
            }
            _ => {
                let wait = g("wait", 10.).round().max(3.) as usize;
                for gd in 1..n {
                    if !gap(gd) { continue; }
                    let edge = h[gd - 1];
                    for i in gd..n.min(gd + wait) {
                        if l[i] <= edge { break; }
                        if i >= gd + 2 && pos(i) >= 0.75 { found[i] = Some((f64::NEG_INFINITY, Some(edge))); break; }
                    }
                }
            }
        }
        for i in 0..n {
            if let Some((stop, level)) = found[i] {
                if out.s[i].is_some() { both[i] = true; }
                out.s[i] = Some(Sig { dir, stop: dir * stop, level: level.map(|v| dir * v) });
            }
        }
    }
    for i in 0..n { if both[i] { out.s[i] = None; } } // buy and sell on one bar: no signal
    out
}

/// Entry at the next open; intraday stop (a gap through it fills at the open); close-only level and W/M zigzag exit at the close; opposite signal reverses at the next open.
fn simulate(x: &Ctx, from: usize, to: usize, b: &Bars, zigzag: bool) -> Vec<Trade> {
    let trade = |dir: f64, e: usize, xi: usize, px: f64, reason: &str, si: usize, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1. }], exit_i: xi, exit_px: px, reason: reason.into(), entry_kind: "open", signal_i: si, open, exits: vec![] };
    let mut out = Vec::new();
    let mut cur: Option<(Sig, usize)> = None;
    for i in from..=to {
        if let Some((s, e)) = cur {
            let d = s.dir;
            let adverse = if d > 0.0 { x.l[i] } else { x.h[i] };
            if s.stop.is_finite() && d * (adverse - s.stop) <= 0.0 {
                let px = if d * (x.o[i] - s.stop) < 0.0 { x.o[i] } else { s.stop };
                out.push(trade(d, e, i, px, "stop beyond the entry pattern", i, false)); cur = None;
            } else {
                let turn = if d > 0.0 { b.turn_low[i] } else { b.turn_high[i] };
                if s.level.is_some_and(|v| d * (x.c[i] - v) <= 0.0) { out.push(trade(d, e, i, x.c[i], "close fills the gap", i, false)); cur = None; }
                else if zigzag && d * (x.c[i] - turn) < 0.0 { out.push(trade(d, e, i, x.c[i], "close beyond the previous zigzag turn", i, false)); cur = None; }
            }
        }
        if i == to { break; }
        let Some(s) = b.s[i] else { continue };
        if let Some((q, e)) = cur {
            if q.dir == s.dir { continue; }
            out.push(trade(q.dir, e, i + 1, x.o[i + 1], "opposite signal", i, false)); cur = None;
        }
        if !s.stop.is_finite() || s.dir * (x.o[i + 1] - s.stop) > 0.0 { cur = Some((s, i + 1)); }
    }
    if let Some((s, e)) = cur { out.push(trade(s.dir, e, to, x.c[to], "open", to, true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn price_rule_trades_enter_next_open_with_the_stop_on_the_far_side() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for (id, _, _) in PR {
            let b = signals(id, &x, &Params::new());
            for q in run(id, &x, 0, r.len() - 1, &Params::new()).unwrap() {
                let e = q.legs[0].i;
                assert!(e >= 1 && q.exit_i >= e && b.s[e - 1].is_some_and(|s| s.dir == q.dir && (!s.stop.is_finite() || q.dir * (q.legs[0].px - s.stop) > 0.0)), "{id} entry {e}");
                // no look-ahead: the signal is the same when the series stops at the signal bar
                if e % 37 == 0 { let cut = Ctx::new(&r[..e], &r[..e], &[]); assert!(signals(id, &cut, &Params::new()).s[e - 1].is_some_and(|s| s.dir == q.dir), "{id} {e}"); }
            }
        }
    }

    #[test]
    fn buys_in_october_of_midterm_years_and_sells_in_january_after_the_election() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let closed = t.iter().filter(|q| !q.open).count();
        let want = (0..r.len()).filter(|&i| r[i].date[0..4].parse::<i64>().unwrap() % 4 == 2 && &r[i].date[5..7] == "10" && (i + 1 == r.len() || &r[i + 1].date[5..7] != "10")
            && (i..r.len()).any(|k| r[k].date[0..4].parse::<i64>().unwrap() == r[i].date[0..4].parse::<i64>().unwrap() + 3 && &r[k].date[5..7] == "01")).count();
        assert!(want >= 2 && closed == want, "closed cycles {closed} vs {want}");
        for q in t.iter().filter(|q| !q.open) {
            let (e, xi) = (q.legs[0].i, q.exit_i);
            assert_eq!((x.r[e].date[0..4].parse::<i64>().unwrap() % 4, &x.r[e].date[5..7]), (2, "10"));
            assert_eq!((x.r[xi].date[0..4].parse::<i64>().unwrap() % 4, &x.r[xi].date[5..7]), (1, "01"));
        }
    }
}
