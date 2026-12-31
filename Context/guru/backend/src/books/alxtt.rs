//! Colin Alexander, "Timing Techniques for Commodity Futures Markets" (McGraw-Hill 2008; catalogue row D039297, audit report authors/audit-reads/reports/D039297.md), ch.16 Stock Indexes,
//! Table 16-1 "The Presidential Cycle: When to Buy and Sell" (printed pp.167-169, pdf pp.188-190): "Buy the Dow Jones Industrial Average in the last week of October, two years before the next
//! Presidential election. Sell in the first week of January after the Presidential election." Book id `alxtt`. Lane K6 (19 Dec 2026). Independent check authors/conv-1214/K6/alxtt_ref.py.
//! Price-rule cards (R4 #1049, K4, 28 Dec 2026): compared with independent references (K4, 29 Dec).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "alxtt";
const ID: &str = "alxtt_presidential";
const PR: [(&str, &str, &[&str]); 5] = [
    ("alxtt_wm_close", "Alexander W/M on the closing line: buy the close above point 3 of a W (short: M)", &["E|\"A close above the close at 3 confirms the W\" after a low at 4 no lower than 2; sell the mirrored M (pp.32-33).", "X|stop just beyond the turn used to enter (p.35); out on a new close beyond the previous zigzag turn"]),
    ("alxtt_price_rules", "Alexander price rules 1-4: three-bar close, reversal, gap and island", &["E|three closes in the upper half, the last in the top 25% (two with a reversal bar or a gap, one with an island); sell mirrored (pp.51-53).", "X|stop just beyond the price rule (pp.213, 258); opposite signal (p.258)"]),
    ("alxtt_lindahl", "Alexander price rule 5: Lindahl buy and sell", &["E|within 9 bars of the low bar: take out its high, then a prior bar's low, then a prior bar's high closing above the prior close and the open; sell mirrored within 8 (pp.53-55).", "X|stop beyond the formation; opposite signal"]),
    ("alxtt_double_reversal", "Alexander price rule 6: double reversal", &["E|second reversal bar in the same direction within six bars, both closing in the top (bottom) 25% (p.55).", "X|stop beyond the pattern; opposite signal"]),
    ("alxtt_three_bars_open", "Alexander three-bars-open: enter with a gap still unfilled on the third day", &["E|\"enter a new trade on a strong close of the third day in the direction of the gapping\" (p.110).", "X|close beyond the close of the gap (pp.112, 258); opposite signal"]),
];
/// R4 #1049 day-trade and band cards (rows 733, 736-739): (id, name, rules, note).
const TA: [(&str, &str, &[&str], &str); 5] = [
    ("alxtt_bollinger", "Alexander Bollinger setup, daily", &["E|in the major trend: a second hold at the outer band (20, 2) after a first one, then a turn, with MACD and stochastics turning (pp.140-144).", "X|opposite band; stop beyond the hold (p.213)."],
     "Unstated, chosen here: trend = 25-bar average above the 40-bar and price above the 40 (p.57; weekly and monthly not checked); 'sideways' = the two touches within 20 bars; turn = close above the prior close; MACD(12,26) line rising and %K above %D (stochastics 9, 3, 3, p.93). Entry at the next open."),
    ("alxtt_bollinger_15m", "Alexander Bollinger setup, 15-minute", &["E|the same setup on 15-minute bars (pp.256-260).", "X|opposite band; stop beyond the hold; Friday close."],
     "The daily card's readings on 15-minute bars (tick bars are not held). Positions carry overnight, out on Friday's last bar (p.258 item 6). Entry and exit order inside a day comes from the minute bars, not from the daily bar."),
    ("alxtt_pivot_fade", "Alexander forecast high / low fade", &["E|x = (2C+H+L)/4; buy at the predicted low 2x-H, sell at the predicted high 2x-L (pp.254-255).", "X|the other predicted level, else the day's close."],
     "Day trade on 1-minute bars. The first level reached is faded; target the other level, else out at the close. No stop is printed for the fade (param stop_frac, 0 = none). Weekly trend filter off by default. The breakout of these levels is the live card stad9_redrover. A day whose first minute at a level reaches both levels has no trade. Entry and exit order inside a day comes from the minute bars, not from the daily bar."),
    ("alxtt_day_gap", "Alexander day-trader gap", &["E|stochastics at 20/80 recently; the open gaps in the direction of the weekly trend (p.255).", "X|a close back beyond the gap's close (p.258); else the day's close."],
     "Entry at the open. Unstated: 'recently' = the last 5 days; weekly trend = 25-week average above the 40-week (p.57); stochastics 9, 3, 3 are printed (p.93). Not modelled: the support / resistance condition (read by eye), so more days qualify than the author would take. Entry and exit order inside a day comes from the minute bars, not from the daily bar."),
    ("alxtt_ma_60", "Alexander 60-minute 25/40 average entry", &["E|25- and 40-bar averages inclined, price returns to them and turns with a strong bar (pp.264-269).", "X|stop beyond the turn; opposite signal; Friday close."],
     "Simple averages (type unstated), inclined = above the previous bar; touch = a low at or under the 25-bar average in the last 3 bars; strong bar = close in the top 25% and above the prior close (p.265 item 5). Sells mirrored."),
];

const NOTE: &str = "[Stated rule with a printed table + 3 card-specific unstated choices (R4 #339); UNVERIFIED] Printed (Table 16-1, 1898-2007): buy the Dow Jones Industrial Average in the last week of October two years before the next presidential election (the midterm year, a year that leaves 2 after division by 4), sell in the first week of January after the election; the table lists a buy and a sell price per cycle (1970 buy 754, sell 1973 1,031; 1974 633 to 977 ...). The printed prices are closes of different days inside the two windows (24 to 31 October, 2 to 8 January), so the book fixes no single day. Choices: (1) buy at the close of the last trading day of October (parameter: the n-th last trading day), (2) sell at the close of the first trading day of January of the year after the election (parameter: the n-th trading day), (3) flat between the cycles and a position still open at the end of the data is marked at the last close. No costs. Option hold34 (R4 #1055, Davis, The Dick Davis Dividend, p.158): hold years 3 and 4 of the term, last close of the midterm year to last close of the election year. The book states that in real use it waits for technical signals inside the window; that confirmation is not coded. Run on the Dow Jones Industrial Average (and its ETF DIA).";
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
        notes: PR_NOTES[k], claim: None, rules })).chain(TA.iter().map(|&(id, name, rules, notes)| StrategyDef {
        id, name, group: "Timing Techniques for Commodity Futures Markets \u{b7} Short-term", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        notes, claim: None, rules })).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == ID { return Some((BOOK, "Alexander presidential cycle", "buy last October, sell first January")); }
    if let Some(q) = TA.iter().find(|q| q.0 == id) { return Some((BOOK, "Alexander short-term", q.1)); }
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
    if TA.iter().any(|q| q.0 == id) {
        let mut v = vec![p("tick", "Stop offset (0 = one tick of the traded instrument)", 0., 0., 5., 0.01)];
        match id {
            "alxtt_bollinger" | "alxtt_bollinger_15m" => { v.push(p("window", "Both band touches within n bars", 20., 5., 60., 5.)); v.push(p("osc", "Require MACD and stochastics turning (1 = yes)", 1., 0., 1., 1.)); }
            "alxtt_pivot_fade" => { v.push(p("stop_frac", "Stop beyond the level, as a fraction of the forecast range (0 = none)", 0., 0., 2., 0.25)); v.push(p("trend", "1 = only with the weekly trend", 0., 0., 1., 1.)); }
            "alxtt_day_gap" => { v.push(p("recent", "Stochastics at 20/80 within n days", 5., 1., 20., 1.)); v.push(p("level", "Oversold level (overbought = 100 - this)", 20., 5., 40., 5.)); }
            _ => v.push(p("touch", "Touch of the 25-bar average within n bars", 3., 1., 10., 1.)),
        }
        return Some(v);
    }
    if id != ID { return None; }
    Some(vec![p("hold34", "0 = the book's October-to-January window; 1 = hold years 3 and 4 of the term (last close of the midterm year to last close of the election year, p.158)", 0., 0., 1., 1.), p("buy_back", "Buy on the n-th last trading day of October of the midterm year (1 = last day; the window is the last week)", 1., 1., 6., 1.), p("sell_day", "Sell on the n-th trading day of January after the election (1 = first day; the window is the first week)", 1., 1., 6., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if PR.iter().any(|q| q.0 == id) { return Some(simulate(x, from, to, &signals(id, x, p), id == "alxtt_wm_close")); }
    if TA.iter().any(|q| q.0 == id) {
        let v = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
        let tick = if v("tick", 0.) > 0.0 { v("tick", 0.) } else { x.market_tick() };
        return Some(match id {
            "alxtt_pivot_fade" => pivot_fade(x, from, to, v("stop_frac", 0.), v("trend", 0.) >= 0.5),
            "alxtt_day_gap" => day_gap(x, from, to, v("recent", 5.).max(1.) as usize, v("level", 20.)),
            "alxtt_ma_60" => band_cards(x, from, to, 60, Band::Ma { touch: v("touch", 3.).max(1.) as usize }, tick),
            _ => band_cards(x, from, to, if id == "alxtt_bollinger_15m" { 15 } else { 0 }, Band::Boll { window: v("window", 20.).max(2.) as usize, osc: v("osc", 1.) >= 0.5 }, tick),
        });
    }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d).round().max(1.) as usize;
    let (back, sd) = (g("buy_back", 1.), g("sell_day", 1.));
    let hold34 = p.get("hold34").copied().unwrap_or(0.) >= 0.5;
    let ym = |i: usize| -> (i64, u32) { (x.r[i].date[0..4].parse().unwrap_or(0), x.r[i].date[5..7].parse().unwrap_or(0)) };
    let n = x.r.len();
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<usize> = None;
    for i in from..=to {
        let (y, m) = ym(i);
        if hold34 {
            // R4 #1055: the year's last bar is known only once the next year's bar exists
            if i + 1 < n && ym(i + 1).0 != y {
                if cur.is_none() && y % 4 == 2 { cur = Some(i); }
                else if let Some(e) = cur.filter(|_| y % 4 == 0) {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: i, exit_px: x.c[i], reason: "last close of the election year".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
                    cur = None;
                }
            }
            continue;
        }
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
                        if done != three && c[four] >= c[two] && c[i] > c[three] && c[i - 1] <= c[three] { done = three; found[i] = Some((l[four] - x.dollars(four, tick), None)); }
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
                    if let Some(f) = first { found[i] = Some((low(f, i) - x.dollars(i, tick), None)); run = 0; }
                }
            }
            "alxtt_lindahl" => {
                let w = if dir > 0.0 { g("buy_bars", 9.) } else { g("sell_bars", 8.) }.round().max(3.) as usize;
                for e in 2..n {
                    if !(h[e] > h[e - 1] && c[e] > c[e - 1] && c[e] > o[e]) { continue; }
                    for a in (e.saturating_sub(w - 1)..e - 1).rev() {
                        if low(a.saturating_sub(w - 1), a) < l[a] || low(a, e) < l[a] { continue; }
                        let Some(b) = (a + 1..e).find(|&b| h[b] > h[a]) else { continue };
                        if (b.max(a + 1)..e).any(|d| l[d] < l[d - 1]) { found[e] = Some((l[a] - x.dollars(a, tick), None)); break; }
                    }
                }
            }
            "alxtt_double_reversal" => {
                let w = g("within", 6.).round().max(2.) as usize;
                for i in 1..n {
                    if !(rev(i) && pos(i) >= 0.75) { continue; }
                    if let Some(f) = (i.saturating_sub(w - 1).max(1)..i).find(|&f| rev(f) && pos(f) >= 0.75) { found[i] = Some((low(f - 1, i) - x.dollars(i, tick), None)); }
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
    #[test]
    fn hold34_holds_from_the_midterm_year_end_to_the_election_year_end() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::from([("hold34".to_string(), 1.)])).unwrap();
        let y = |i: usize| x.r[i].date[0..4].parse::<i64>().unwrap() % 4;
        assert!(t.iter().any(|q| !q.open));
        for q in t.iter().filter(|q| !q.open) {
            assert_eq!((y(q.legs[0].i), y(q.exit_i)), (2, 0));
            assert!(y(q.legs[0].i + 1) == 3 && y(q.exit_i + 1) == 1);
        }
    }
}

// ---- R4 #1049 rows 733, 736-739
fn avg(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }).collect() }

/// p.93: %K over 9 bars smoothed 3, %D a further 3.
fn stoch(h: &[f64], l: &[f64], c: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let raw: Vec<f64> = (0..c.len()).map(|i| {
        if i < 8 { return f64::NAN; }
        let hi = h[i - 8..=i].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let lo = l[i - 8..=i].iter().copied().fold(f64::INFINITY, f64::min);
        if hi > lo { (c[i] - lo) / (hi - lo) * 100.0 } else { 50.0 }
    }).collect();
    let k = avg(&raw, 3);
    let d = avg(&k, 3);
    (k, d)
}

/// p.57: weekly trend at each day from completed weeks only: +1 when the 25-week average is above the 40-week, -1 below, 0 unknown.
fn weekly_trend(x: &Ctx) -> Vec<f64> {
    let week = |i: usize| (crate::books::cbpst::day_number(&x.r[i].date) + 3).div_euclid(7); // weeks start on Monday
    let mut closes: Vec<f64> = Vec::new();
    let mut out = vec![0.0; x.r.len()];
    let mut now = 0.0;
    for i in 0..x.r.len() {
        if i > 0 && week(i) != week(i - 1) {
            closes.push(x.c[i - 1]);
            let n = closes.len();
            if n >= 40 {
                let m = |k: usize| closes[n - k..].iter().sum::<f64>() / k as f64;
                now = if m(25) > m(40) { 1.0 } else if m(25) < m(40) { -1.0 } else { 0.0 };
            }
        }
        out[i] = now;
    }
    out
}

#[derive(Clone, Copy)]
enum Band { Boll { window: usize, osc: bool }, Ma { touch: usize } }

/// Bollinger and 25/40-average entries on daily bars (tf = 0) or on tf-minute bars: signal at a bar's close, entry at the next
/// bar's open, stop filled intrabar (gap: at the open), target (Bollinger) the opposite band of the previous bar, stop first.
fn band_cards(x: &Ctx, from: usize, to: usize, tf: u16, kind: Band, tick: f64) -> Vec<Trade> {
    let (mut o, mut h, mut l, mut c, mut day) = (vec![], vec![], vec![], vec![], vec![]);
    if tf == 0 {
        for i in 0..=to { o.push(x.o[i]); h.push(x.h[i]); l.push(x.l[i]); c.push(x.c[i]); day.push(i); }
    } else {
        if x.minutes.is_none() { return vec![]; }
        for i in from.saturating_sub(60)..=to {
            let Some((_, _, _, b)) = crate::intraday_ep::day_bars(x, i, tf) else { continue };
            for z in b { o.push(z.o); h.push(z.h); l.push(z.l); c.push(z.c); day.push(i); }
        }
    }
    let n = c.len();
    let ema = |k: usize| { let a = 2.0 / (k as f64 + 1.0); let mut e = c.first().copied().unwrap_or(0.0); c.iter().map(|&v| { e += a * (v - e); e }).collect::<Vec<f64>>() };
    let (m20, m25, m40) = (avg(&c, 20), avg(&c, 25), avg(&c, 40));
    let dev: Vec<f64> = (0..n).map(|i| if i < 19 { f64::NAN } else { (c[i - 19..=i].iter().map(|v| (v - m20[i]).powi(2)).sum::<f64>() / 20.0).sqrt() }).collect();
    let band = |i: usize, d: f64| m20[i] - d * 2.0 * dev[i]; // the band on the entry side; band(i, -d) is the opposite one
    let (k, d9) = stoch(&h, &l, &c);
    let (fast, slow) = (ema(12), ema(26));
    let week = |i: usize| (crate::books::cbpst::day_number(&x.r[day[i]].date) + 3).div_euclid(7);
    let friday = |i: usize| crate::books::cbpst::weekday(&x.r[day[i]].date) == 5;
    // signal at the close of bar i: (dir, stop)
    let signal = |i: usize| -> Option<(f64, f64)> {
        if i < 41 { return None; }
        let mut found = None;
        for dir in [1.0f64, -1.0] {
            let adverse = |j: usize| if dir > 0.0 { l[j] } else { h[j] };
            let worst = |a: usize| (a..=i).map(adverse).fold(f64::NAN, |w: f64, v| if w.is_nan() || dir * (v - w) < 0.0 { v } else { w });
            match kind {
                Band::Boll { window, osc } => {
                    let trend = dir * (m25[i] - m40[i]) > 0.0 && dir * (c[i] - m40[i]) > 0.0;
                    let touched = |j: usize| dir * (adverse(j) - band(j, dir)) <= 0.0;
                    let turn = |j: usize| dir * (c[j] - c[j - 1]) > 0.0;
                    // this bar turns, the second hold is the last few bars, and a separate first hold lies earlier in the window
                    if !(trend && turn(i) && !turn(i - 1) && (i - 2..=i).any(touched)) { continue; }
                    let start = i.saturating_sub(window).max(20);
                    let mut a = i - 2;
                    while a > start && touched(a) { a -= 1; }
                    if !(start..a).any(|j| touched(j)) { continue; }
                    if osc && !(dir * ((fast[i] - slow[i]) - (fast[i - 1] - slow[i - 1])) > 0.0 && dir * (k[i] - d9[i]) > 0.0) { continue; }
                    found = Some((dir, worst(i - 2) - dir * tick));
                }
                Band::Ma { touch } => {
                    let inclined = dir * (m25[i] - m25[i - 1]) > 0.0 && dir * (m40[i] - m40[i - 1]) > 0.0 && dir * (m25[i] - m40[i]) > 0.0;
                    let back = (i + 1 - touch..=i).any(|j| dir * (adverse(j) - m25[j]) <= 0.0);
                    let strong = h[i] > l[i] && (if dir > 0.0 { c[i] - l[i] } else { h[i] - c[i] }) / (h[i] - l[i]) >= 0.75 && dir * (c[i] - c[i - 1]) > 0.0;
                    if inclined && back && strong && dir * (c[i] - m40[i]) > 0.0 { found = Some((dir, worst(i + 1 - touch) - dir * tick)); }
                }
            }
        }
        found
    };
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64, f64)> = None; // dir, entry bar, entry price, stop
    let trade = |p: (f64, usize, f64, f64), i: usize, px: f64, why: &str, open: bool| Trade { dir: p.0, legs: vec![Leg { i: day[p.1], px: p.2, w: 1. }], exit_i: day[i], exit_px: px, reason: why.into(), entry_kind: "open", signal_i: day[p.1.saturating_sub(1)], open, exits: vec![] };
    for i in 1..n {
        if day[i] < from { continue; }
        let sig = signal(i - 1);
        if let (Some(p), Some((d, _))) = (cur, sig) {
            if p.0 != d { out.push(trade(p, i, o[i], "opposite signal", false)); cur = None; }
        }
        if cur.is_none() {
            if let Some((d, stop)) = sig { if d * (o[i] - stop) > 0.0 { cur = Some((d, i, o[i], stop)); } }
        }
        let Some(p) = cur else { continue };
        let (d, stop) = (p.0, p.3);
        let (adverse, good) = if d > 0.0 { (l[i], h[i]) } else { (h[i], l[i]) };
        let target = match kind { Band::Boll { .. } => band(i - 1, -d), _ => f64::NAN };
        if d * (adverse - stop) <= 0.0 {
            out.push(trade(p, i, if d * (o[i] - stop) < 0.0 { o[i] } else { stop }, "protective stop", false)); cur = None;
        } else if i != p.1 && !target.is_nan() && d * (good - target) >= 0.0 {
            out.push(trade(p, i, if d * (o[i] - target) > 0.0 { o[i] } else { target }, "the opposite band", false)); cur = None;
        } else if tf > 0 && friday(i) && (i + 1 == n || week(i + 1) != week(i)) {
            out.push(trade(p, i, c[i], "Friday close", false)); cur = None;
        }
    }
    if let Some(p) = cur { out.push(trade(p, n - 1, c[n - 1], "open", true)); }
    out
}

fn day_trade(dir: f64, i: usize, px: f64, xp: f64, why: &str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] }
}

/// pp.254-255: fade the first forecast level reached; see the card note.
fn pivot_fade(x: &Ctx, from: usize, to: usize, stop_frac: f64, with_trend: bool) -> Vec<Trade> {
    use crate::intraday::{first_touch, Level, Touch};
    if x.minutes.is_none() { return vec![]; }
    let wt = weekly_trend(x);
    let mut out = vec![];
    for j in from.max(1)..=to {
        let d = j - 1;
        let pv = (2.0 * x.c[d] + x.h[d] + x.l[d]) / 4.0;
        let (ph, pl) = (2.0 * pv - x.l[d], 2.0 * pv - x.h[d]);
        if !(ph > pl) { continue; }
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        if first.o <= pl || first.o >= ph { continue; } // opened beyond a level: it is not reached from inside the range
        let Some((k, z)) = b.iter().enumerate().find(|(_, z)| z.l <= pl || z.h >= ph) else { continue };
        if z.l <= pl && z.h >= ph { continue; } // order unknown inside the minute: no trade that day
        let dir = if z.l <= pl { 1.0 } else { -1.0 };
        if with_trend && wt[j] != dir { continue; }
        let (px, other) = if dir > 0.0 { (pl, ph) } else { (ph, pl) };
        let target = Level { up: dir > 0.0, px: other };
        let stop = Level { up: dir < 0.0, px: px - dir * stop_frac * (ph - pl) };
        let levels: Vec<Level> = if stop_frac > 0.0 { vec![stop, target] } else { vec![target] };
        let adverse = if dir > 0.0 { b[k].l } else { b[k].h };
        out.push(if stop_frac > 0.0 && dir * (adverse - stop.px) <= 0.0 {
            day_trade(dir, j, px, stop.px, "stop (same minute as the fill)")
        } else {
            match first_touch(&b, k + 1, &levels) {
                Touch::Hit { px: xp, .. } => day_trade(dir, j, px, xp, if dir * (xp - px) > 0.0 { "the other forecast level" } else { "stop" }),
                Touch::Ambiguous { .. } => day_trade(dir, j, px, stop.px, "stop (same minute as the target)"),
                Touch::None => day_trade(dir, j, px, x.c[j], "out on the close"),
            }
        });
    }
    out
}

/// p.255 with the p.258 stop (a close back beyond the gap's close).
fn day_gap(x: &Ctx, from: usize, to: usize, recent: usize, level: f64) -> Vec<Trade> {
    if x.minutes.is_none() { return vec![]; }
    let (k, _) = stoch(&x.h, &x.l, &x.c);
    let wt = weekly_trend(x);
    let mut out = vec![];
    for j in from.max(recent)..=to {
        let dir = wt[j];
        if dir == 0.0 || !(dir * (x.o[j] - x.c[j - 1]) > 0.0) { continue; }
        if !(j - recent..j).any(|m| if dir > 0.0 { k[m] <= level } else { k[m] >= 100.0 - level }) { continue; }
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        let back = x.c[j - 1];
        out.push(match b.iter().find(|z| dir * (z.c - back) < 0.0) {
            Some(z) => day_trade(dir, j, first.o, z.c, "a close back beyond the gap's close"),
            None => day_trade(dir, j, first.o, x.c[j], "out on the close"),
        });
    }
    out
}
