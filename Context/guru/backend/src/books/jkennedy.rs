//! Jeffrey Kennedy (Elliott Wave International): The Best of Trader's Classroom (`jfkbotc`), Trader's Classroom Collection Vol.1-4
//! (`jfktcc`) and Trading the Line (`jfkttl`). Reading: claude-continuation-20261020/authors/kennedy/agents/. Live: the trendline gap (lane K4, R4 #1235).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

const TL: &str = "jfkttl_trendline";

pub fn catalogue() -> Vec<StrategyDef> {
    let nt = |id, name, group, book, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::NotTestable(why),
        needs_volume: false, needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-24 reading (authors/kennedy/agents).", claim: None };
    vec![
        nt("jfkbotc_wave", "Elliott wave trade set-ups", "The Best of Trader's Classroom", "jfkbotc",
           "every set-up rests on a hand-made Elliott wave count (entries beyond the wave B extreme, stops where the count fails, Fibonacci targets)",
           &[]),
        nt("jfktcc_wave", "Elliott wave patterns and wave-based trades", "Trader's Classroom Collection Vol.1-4", "jfktcc",
           "hand-made wave counts",
           &[]),
        nt("jfktcc_10dayrev", "10-Day Reversal", "Trader's Classroom Collection Vol.3 p.19-20", "jfktcc",
           "the author offers it 'as an alert to a potential trade set-up' (about 60% reliable), not as a trade; no entry order, stop or exit",
           &["F|\"it occurs when prices make a new 10-day price extreme but close in the opposite direction of the 10-day trend\" (Vol.3 p.19)"]),
        nt("jfktcc_macdhook", "MACD Hook, Slingshot and Zero-Line Reversal", "Trader's Classroom Collection Vol.2 Ch.10", "jfktcc",
           "'attempts to penetrate', 'near zero' and swing points are judged; the author: 'It's not a trading system that I blindly follow'; no exit",
           &[]),
        nt("jfktcc_3in1", "Three-in-One bar pattern", "Trader's Classroom Collection Vol.4 p.30-31", "jfktcc",
           "the text says the setup bar engulfs the last three bars but the example has the next three bars inside it; the trade goes with the 'larger trend' judged by the trader; no stop or exit",
           &["E|\"insist on a close above the high or low of the setup bar by the trigger bar before attempting a trade\" (Vol.4 p.31)"]),
        StrategyDef { id: TL, name: "Gap through a trendline", group: "Trading the Line", session: 0, dir: "Long/Short", status: Status::Live,
            needs_volume: false, needs_vix: false, needs_series: &[], book: "jfkttl", claim: None,
            rules: &["F|\"Simply connect two extremes, either two extreme lows or two extreme highs\" (pdf p.23)",
                "E|\"Whenever I see a price gap below a trendline, I place a sell order one tick below the low of that bar. My stop is the high of the bar prior to the price gap.\" (pdf p.21)",
                "E|\"On the bar where the gap is up, I place an order one tick above the high of that bar, while the low of the preceding bar is my initial protective stop.\" (pdf p.22)",
                "X|Only the protective stop is printed. Vault exit: the stop, or the opposite set-up's fill."],
            notes: "4 unstated details, vault readings: (1) an extreme = a bar whose low (high) is below (above) the 5 bars on each side; (2) the line joins the two most recent confirmed extremes (lows for the sell set-up, highs for the buy set-up); (3) the order stays until filled or until price reaches its stop level; (4) the exit after the stop = the opposite set-up. A gap through the line = a day whose whole range is past the line and past the previous day's range, after a close on the other side. 'One tick' = price trades beyond the bar. The book shows charts only; runs on indices, ETFs and stocks are a declared application." },
    ]
}

fn mine(id: &str) -> bool { id.starts_with("jfkbotc_") || id.starts_with("jfktcc_") || id.starts_with("jfkttl_") }

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == TL { Some((TL, "Kennedy trendline gap", "daily")) } else if mine(id) { Some(("jkennedy_nt", "Kennedy Elliott wave set-ups (held)", "-")) } else { None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == TL { return Some(vec![ParamDef { key: "k", label: "Extreme = beyond the N bars on each side", def: 5., min: 2., max: 20., step: 1. }]); }
    if mine(id) { Some(vec![]) } else { None }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != TL || from > to || to >= x.r.len() { return None; }
    let k = p.get("k").copied().unwrap_or(5.).round().max(1.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = vec![];
    let mut cur: Option<(Trade, f64)> = None; // trade, stop
    let mut orders: [Option<(f64, f64, usize)>; 2] = [None, None]; // (level, stop, signal bar) for long, short
    let mut piv: [Vec<usize>; 2] = [vec![], vec![]]; // extreme highs (long set-up), extreme lows (short set-up)
    for i in 1..=to {
        // the open position's stop
        if let Some((mut t, s)) = cur.take() {
            let d = t.dir;
            if d * (if d > 0. { l[i] } else { h[i] } - s) <= 0. {
                t.exit_i = i; t.exit_px = if d * (o[i] - s) <= 0. { o[i] } else { s }; t.signal_i = i; t.reason = "protective stop".into(); out.push(t);
            } else { cur = Some((t, s)); }
        }
        // working orders
        for (side, d) in [(0usize, 1.0f64), (1, -1.)] {
            let Some((lv, s, sig)) = orders[side] else { continue };
            let hit = if d > 0. { h[i] > lv } else { l[i] < lv };
            if !hit { if if d > 0. { l[i] <= s } else { h[i] >= s } { orders[side] = None; } continue; }
            orders[side] = None;
            if i < from || cur.as_ref().is_some_and(|(t, _)| t.dir == d) { continue; }
            let px = if d > 0. { o[i].max(lv) } else { o[i].min(lv) };
            if let Some((mut t, _)) = cur.take() { t.exit_i = i; t.exit_px = px; t.signal_i = sig; t.reason = "opposite set-up".into(); out.push(t); }
            let mut t = Trade { dir: d, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "stop", signal_i: sig, open: false, exits: vec![] };
            // same day: the order of prices is unknown, so a range that reaches the stop counts as stopped
            if d * (if d > 0. { l[i] } else { h[i] } - s) <= 0. { t.exit_px = s; t.signal_i = i; t.reason = "protective stop".into(); out.push(t); } else { cur = Some((t, s)); }
        }
        // new set-ups at the close of bar i, from extremes confirmed by bar i-1
        if i > 2 * k {
            let m = i - 1 - k;
            if (1..=k).all(|j| h[m] > h[m - j] && h[m] > h[m + j]) { piv[0].push(m); }
            if (1..=k).all(|j| l[m] < l[m - j] && l[m] < l[m + j]) { piv[1].push(m); }
        }
        for (side, d) in [(0usize, 1.0f64), (1, -1.)] {
            let n = piv[side].len();
            if n < 2 { continue; }
            let (a, b) = (piv[side][n - 2], piv[side][n - 1]);
            let v = if d > 0. { h } else { l };
            let line = |j: usize| v[a] + (v[b] - v[a]) * (j - a) as f64 / (b - a) as f64;
            let gap = if d > 0. { l[i] > h[i - 1] && l[i] > line(i) && c[i - 1] <= line(i - 1) } else { h[i] < l[i - 1] && h[i] < line(i) && c[i - 1] >= line(i - 1) };
            if gap { orders[side] = Some(if d > 0. { (h[i], l[i - 1], i) } else { (l[i], h[i - 1], i) }); }
        }
    }
    if let Some((mut t, _)) = cur { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == TL,
    label: "Jeffrey Kennedy shows this trendline gap set-up on charts without a test; the extremes, the order's life and the exit are the vault's readings, and runs on indices, ETFs and stocks are a declared application.",
    basis: "Jeffrey Kennedy, Trading the Line (Elliott Wave International, 2009), Ch.3 pdf pp.21-23; R4 #1235",
};

#[cfg(test)]
#[test]
fn gap_up_through_a_falling_line_buys_above_the_gap_bar() {
    let mut b: Vec<(f64, f64)> = (0..40).map(|i| { let top = 100. - i as f64 * 0.2 + if i == 10 || i == 25 { 5. } else { 0. }; (top, top - 2.) }).collect();
    b.extend([(103., 99.), (104., 101.)]); // bar 40 gaps above the line, bar 41 trades above its high
    let r: Vec<crate::Row> = b.iter().enumerate().map(|(i, &(h, l))| crate::Row { ticker: "T".into(), date: format!("{:05}", i), open: l + 0.5, high: h, low: l, close: l + 1., volume: None }).collect();
    let x = Ctx::new(&r, &r, &[]);
    let t = run(TL, &x, 0, 41, &Params::new()).unwrap();
    assert_eq!(t.len(), 1, "{}", t.len());
    assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].signal_i), (1., 41, 103., 41));
}

