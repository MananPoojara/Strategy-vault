//! Steve Wirrick, "High Octane Trading" (2003; D053456; book key `swhot`). R4 #1261, lane K4 (31 Dec 2026).
//! Daily bars. Shared readings (declared): the 40-day average exit needs a second close beyond it (p.313-316 "one day rule") and is
//! armed only after a close on the trade's side; the 10 % stock stop is on a closing basis (p.319-320).
use crate::books::bwntd::confirm;
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "swhot";
pub const REVIEWED: &[&str] = &["swhot_pcr", "swhot_pullback", "swhot_ma_cross", "swhot_retest", "swhot_high52", "swhot_box", "swhot_tail",
    "swhot_breakaway", "swhot_exhaust", "swhot_double", "swhot_triangle"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const EXIT: &str = "X|\"if the stock closes below the 40- or 50-day moving average\" it is a sell alert, then the \"one day rule\" (p.313-316); \"don't risk more than 10% before stopping yourself out\" \"on a closing basis\" (p.319-320). [Declared] the second close in a row beyond the average exits at that close, only after a close on the trade's side; one position at a time";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, vol, series: &'static [&'static str], rules: &'static [&'static str], notes| StrategyDef { id, name, group: "High Octane Trading",
        session: 0, dir, status: Status::Live, needs_volume: vol, needs_vix: false, needs_series: series, book: BOOK, rules, notes, claim: None };
    vec![
        d("swhot_pcr", "Equity put/call ratio: 0.65 or more bullish, 0.35 or less bearish", "Long", false, &["CBOE_EQ_PCR"],
          &["E|\"consistent daily readings above 0.65\" are bullish (p.177-178)",
            "X|\"consistent readings of 0.35 or lower\" are bearish (p.177-178): the long is closed (option: and a short opened)"],
          "[Declared] 'Consistent' = 3 days in a row; orders at the next open; bearish means cash (short is an option). Data 2003 to October 2019."),
        d("swhot_pullback", "Pull-back to the 18-day average in a trend, previous high taken out", "Long/Short", false, &[],
          &["E|18-day average above the 40-day, both rising, price above the 40-day; price pulls back and \"has bounced higher and taken out at least the previous day's high\" (p.205-210, 339); mirror short", EXIT],
          "[Declared] Touch = the day's low at or under the 18-day average (40 is an option); the order stays until the trend condition breaks."),
        d("swhot_ma_cross", "18-day average crosses the 40-day average", "Long/Short", false, &[],
          &["E|The 18-day average crossing the 40-day is a change of trend (p.213); 10/20 is an option", EXIT],
          "[Declared] Next open after the cross; reversal-only exit is an option."),
        d("swhot_retest", "Breakout, pull-back on light volume, back up on rising volume", "Long", true, &[],
          &["E|Break above resistance on heavier volume than the day before, pull back to it on falling volume, then close over the previous day's high on rising volume (p.215-216, 339)", EXIT],
          "[Declared] Resistance = highest high of the previous 20 days; dropped on a close under the 40-day average."),
        d("swhot_high52", "New 52-week high, out under the 40-day average", "Long", true, &[],
          &["E|Buy a new 52-week high in a stock trading at least 100,000 shares a day (p.218-219, 222-223)", EXIT],
          "[Declared] Bought at the next open; 100,000 shares = that day's volume (split-adjusted history). 60-day high is an option."),
        d("swhot_box", "Rectangle breakout with the trend on rising volume", "Long/Short", true, &[],
          &["E|Rectangle in the direction of the trend before it, broken on rising volume (p.236-245)",
            "X|target = height of the box added to the broken line (p.244)",
            "X|\"stop right above/below the new support/resistance level\": out when price does not hold the broken line (p.246)"],
          "[Declared] Two swing highs and two swing lows within 3 %; trend = close at the first point against 50 days earlier. Entry on the pull-back is an option (its stop is a close back inside)."),
        d("swhot_tail", "Tail on heavy volume after a decline", "Long/Short", true, &[],
          &["E|After a decline a long bar on heavy volume that closes near its top; mirror after a rise (p.247-249)",
            "X|no follow-through \"within a day or two\" (p.249-250)", EXIT],
          "[4 declared choices] Decline = close below 10 days earlier; long = over twice the 20-day average range; near the top = upper quarter; follow-through = a higher high within 2 days. Heavy volume = more than the day before (p.215)."),
        d("swhot_breakaway", "Breakaway gap out of a trading area on heavy volume", "Long/Short", true, &[],
          &["E|Gap out of a trading area on heavy volume (p.250-252)",
            "X|no new high (low) within a few days (p.250)", EXIT],
          "[Declared] Area = previous 20 days; 'a few days' = 3; heavy volume = more than the day before; next open."),
        d("swhot_exhaust", "Exhaustion gap that fills: trade the reversal", "Long/Short", false, &[],
          &["E|A gap with the trend that makes no new high (low) and is filled: trade the reversal (p.253)",
            "X|stop beyond the gap's extreme", EXIT],
          "[Declared] Trend = close 20 days apart; 3 days for the fill; next open after the fill."),
        d("swhot_double", "Double top or bottom with volume", "Long/Short", true, &[],
          &["E|Second top on lighter volume, short when price breaks the low between the tops; second bottom on lighter volume, buy the break of the high between them on rising volume (p.257-260)",
            "X|early entry: \"stop right above resistance\" (p.258, option)", EXIT],
          "[Declared] Swings = 2-bar fractals, tops within 3 %; lighter = volume of the second swing day below the first; entry at the breaking close."),
        d("swhot_triangle", "Triangle breakout with the trend on heavy volume", "Long/Short", true, &[],
          &["E|Ascending, descending or symmetrical triangle in the direction of the trend, broken on heavy volume, not in the last third (p.261-268)",
            "X|target = height of the base added to the breakout (p.265)", EXIT],
          "[Declared] Last two swing highs and lows; flat = within 3 %; trend = close at the first point against 50 days earlier; heavy = more than the day before."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    reviewed(id).then_some(match id {
        "swhot_pcr" => ("swhot_pcr", "Wirrick put/call", "0.65 / 0.35, 3 days"),
        "swhot_pullback" | "swhot_ma_cross" | "swhot_high52" => ("swhot_trend", "Wirrick trend rules", "18 / 40-day"),
        "swhot_tail" | "swhot_breakaway" | "swhot_exhaust" => ("swhot_bar", "Wirrick bars and gaps", "daily"),
        _ => ("swhot_pattern", "Wirrick chart patterns", "daily"),
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !reviewed(id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let exit = || p("exit_ma", "Exit average (days; book: 40 or 50)", 40., 10., 100., 1.);
    let stop = || p("stop", "Stop on a closing basis, % (0 = none)", 10., 0., 50., 1.);
    let mut v = match id {
        "swhot_pcr" => return Some(vec![p("days", "Days in a row for 'consistent'", 3., 1., 10., 1.), p("side", "0 = bearish means cash, 1 = also short", 0., 0., 1., 1.)]),
        "swhot_pullback" => vec![p("touch", "Average touched (18 or 40)", 18., 18., 40., 22.)],
        "swhot_ma_cross" => vec![p("fast", "Fast average (18; book also 10)", 18., 5., 30., 1.), p("slow", "Slow average (40; book also 20)", 40., 15., 100., 1.),
            p("reversal", "1 = leave only on the opposite cross", 0., 0., 1., 1.)],
        "swhot_high52" => vec![p("days", "High of the last N days (252 = 52 weeks; 60 option)", 252., 20., 252., 1.)],
        "swhot_box" => vec![p("entry", "0 = at the breakout close, 1 = on the pull-back to the line", 0., 0., 1., 1.)],
        "swhot_double" => vec![p("early", "1 = enter at the second top/bottom, stop beyond it", 0., 0., 1., 1.)],
        _ => vec![],
    };
    if id != "swhot_box" { v.push(exit()); }
    v.push(stop());
    Some(v)
}

/// An entry on one bar. `open`: filled at that bar's open, so its own range can hit the stop.
#[derive(Clone, Copy)]
struct En { dir: f64, px: f64, kind: &'static str, stop: f64, target: f64, follow: Option<(f64, usize)>, close_stop: f64 }
fn en(dir: f64, px: f64, kind: &'static str) -> En { En { dir, px, kind, stop: f64::NAN, target: f64::NAN, follow: None, close_stop: f64::NAN } }

struct Rules { ma: usize, pct: f64, reverse: bool, short: bool }

fn simulate(x: &Ctx, from: usize, to: usize, e: &[Option<En>], r: &Rules) -> Vec<Trade> {
    let m = if r.ma > 0 { sma(&x.c, r.ma) } else { vec![f64::NAN; x.c.len()] };
    let mut out = vec![];
    // open trade, its entry, exit average armed, follow-through still owed
    let mut cur: Option<(Trade, En, bool, bool)> = None;
    for i in from..=to {
        let mut flipped = false;
        if let (true, Some((t, ..)), Some(n)) = (r.reverse, cur.as_ref(), e[i]) {
            if n.dir != t.dir {
                let mut t = cur.take().unwrap().0;
                t.exit_i = i; t.exit_px = x.o[i]; t.signal_i = i - 1; t.reason = "opposite signal".into(); out.push(t);
                flipped = true;
            }
        }
        let mut entered = false;
        if cur.is_none() {
            if let Some(n) = e[i].filter(|n| n.dir > 0. || r.short) {
                let d = n.dir;
                // no trade when the fill is already beyond the stop or the target
                if !(d * (n.px - n.stop) <= 0. && n.kind == "open") && !(d * (n.target - n.px) <= 0.) {
                    let t = Trade { dir: d, legs: vec![Leg { i, px: n.px, w: 1. }], exit_i: i, exit_px: n.px, reason: String::new(), entry_kind: n.kind, signal_i: i, open: false, exits: vec![] };
                    cur = Some((t, n, false, n.follow.is_some()));
                    entered = true;
                }
            }
        }
        if flipped && cur.is_none() { continue; }
        let Some((mut t, n, mut armed, mut owed)) = cur.take() else { continue };
        let d = t.dir;
        let intraday = !entered || n.kind == "open";
        let mut hit: Option<(f64, &str)> = None;
        if intraday {
            let (worst, best) = if d > 0. { (x.l[i], x.h[i]) } else { (x.h[i], x.l[i]) };
            if d * (x.o[i] - n.stop) <= 0. { hit = Some((x.o[i], "stop")); }
            else if d * (x.o[i] - n.target) >= 0. && !entered { hit = Some((x.o[i], "target")); }
            else if d * (worst - n.stop) <= 0. { hit = Some((n.stop, "stop")); } // both in one bar: the stop counts
            else if d * (best - n.target) >= 0. { hit = Some((n.target, "target")); }
        }
        // checks made at the close; a trade entered at this close starts the next day
        if hit.is_none() && !(entered && n.kind == "close") {
            let c = x.c[i];
            let px = t.legs[0].px;
            if owed && n.follow.is_some_and(|(lv, _)| d * (if d > 0. { x.h[i] } else { x.l[i] } - lv) > 0.) { owed = false; }
            if d * (c - n.close_stop) < 0. { hit = Some((c, "close back inside the broken line")); }
            else if r.pct > 0. && d * (c - px * (1. - d * r.pct / 100.)) < 0. { hit = Some((c, "closing stop")); }
            else if owed && n.follow.is_some_and(|(_, last)| i >= last) { hit = Some((c, "no follow-through")); }
            else if armed && i > t.legs[0].i && d * (x.c[i - 1] - m[i - 1]) < 0. && d * (c - m[i]) < 0. { hit = Some((c, "second close beyond the average")); }
        }
        if d * (x.c[i] - m[i]) > 0. { armed = true; }
        match hit {
            Some((px, why)) => { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = why.into(); out.push(t); }
            None => cur = Some((t, n, armed, owed)),
        }
    }
    if let Some((mut t, ..)) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

/// Volume 0 is a missing figure in old histories, never a base to be heavier than.
fn heavier(x: &Ctx, i: usize) -> bool { i > 0 && matches!((x.r[i].volume, x.r[i - 1].volume), (Some(a), Some(b)) if a > b && b > 0.) }
fn top(v: &[f64], a: usize, b: usize) -> f64 { v[a..b].iter().copied().fold(f64::MIN, f64::max) }
fn bottom(v: &[f64], a: usize, b: usize) -> f64 { v[a..b].iter().copied().fold(f64::MAX, f64::min) }
/// Sign of close[b] - close[a] (0 when equal or not available).
fn trend(c: &[f64], b: usize, back: usize) -> f64 { if b < back || c[b] == c[b - back] { 0. } else if c[b] > c[b - back] { 1. } else { -1. } }

type P = (usize, f64, bool); // swing bar, price, is a high
/// Alternating swing list as known after each bar: (bar that changed it, list).
fn swings(x: &Ctx, from: usize, to: usize) -> Vec<Vec<P>> {
    let mut at: Vec<Vec<P>> = vec![vec![]; to + 1];
    for m in from..=to {
        for (v, up) in [(&x.h, true), (&x.l, false)] {
            if let Some(k) = confirm(&v[..=to], m, up) { at[k].push((m, v[m], up)); }
        }
    }
    at
}
fn push(p: &mut Vec<P>, s: P) -> bool {
    match p.last() {
        Some(&(_, v, up)) if up == s.2 => { if (up && s.1 <= v) || (!up && s.1 >= v) { return false; } *p.last_mut().unwrap() = s; }
        _ => p.push(s),
    }
    true
}
const TOL: f64 = 0.03;
fn flat(a: f64, b: f64) -> bool { (a - b).abs() <= TOL * a }

fn patterns(id: &str, x: &Ctx, from: usize, to: usize, entry: bool, early: bool, e: &mut [Option<En>]) {
    let at = swings(x, from, to);
    let mut p: Vec<P> = vec![];
    // waiting line: dir, first bar, level there, slope, height, last bar allowed, far side (cancels)
    let mut line: Option<(f64, usize, f64, f64, f64, usize, f64)> = None;
    let mut pull: Option<(f64, f64, f64)> = None; // box pull-back: dir, level, target
    let vol = |i: usize| x.r[i].volume.map_or(f64::NAN, |v| v as f64);
    for i in from..=to {
        if let Some((d, lv, tgt)) = pull {
            let (worst, best) = if d > 0. { (x.l[i], x.h[i]) } else { (x.h[i], x.l[i]) };
            if d * (worst - lv) <= 0. {
                let px = if d * (x.o[i] - lv) <= 0. { x.o[i] } else { lv };
                e[i] = Some(En { target: tgt, close_stop: lv, ..en(d, px, "limit") });
                pull = None;
            } else if d * (best - tgt) >= 0. { pull = None; }
        }
        if let Some((d, f, at_f, slope, height, last, far)) = line {
            let lv = at_f + slope * (i - f) as f64;
            if i > last || d * (x.c[i] - far) < 0. { line = None; }
            else if d * (x.c[i] - lv) > 0. {
                line = None;
                let need = id != "swhot_double" || d > 0.;
                if !need || heavier(x, i) {
                    let n = en(d, x.c[i], "close");
                    match id {
                        "swhot_box" if entry => pull = Some((d, lv, lv + d * height)),
                        "swhot_box" => e[i] = Some(En { stop: lv, target: lv + d * height, ..n }),
                        "swhot_triangle" => e[i] = Some(En { target: lv + d * height, ..n }),
                        _ => e[i] = Some(n),
                    }
                }
            }
        }
        for &s in &at[i] {
            if !push(&mut p, s) { continue; }
            line = None;
            let k = p.len();
            if id == "swhot_double" {
                if k < 3 { continue; }
                let (a, mid, b) = (p[k - 3], p[k - 2], p[k - 1]);
                if !flat(a.1, b.1) || !(vol(b.0) < vol(a.0)) { continue; }
                let d = if a.2 { -1. } else { 1. };
                let beyond = if a.2 { a.1.max(b.1) } else { a.1.min(b.1) };
                if early { e[i] = Some(En { stop: beyond, ..en(d, x.c[i], "close") }); }
                else { line = Some((d, a.0, mid.1, 0., 0., usize::MAX, beyond)); }
                continue;
            }
            if k < 4 { continue; }
            let q = &p[k - 4..];
            let (hi, lo) = if q[0].2 { ((q[0], q[2]), (q[1], q[3])) } else { ((q[1], q[3]), (q[0], q[2])) };
            let f = q[0].0;
            let t = trend(&x.c, f, 50);
            if t == 0. { continue; }
            if id == "swhot_box" {
                if !flat(hi.0 .1, hi.1 .1) || !flat(lo.0 .1, lo.1 .1) { continue; }
                let (up, dn) = (hi.0 .1.max(hi.1 .1), lo.0 .1.min(lo.1 .1));
                if up <= dn { continue; }
                let (brk, other) = if t > 0. { (up, dn) } else { (dn, up) };
                line = Some((t, f, brk, 0., up - dn, usize::MAX, other));
            } else {
                let (fh, fl) = (flat(hi.0 .1, hi.1 .1), flat(lo.0 .1, lo.1 .1));
                let (rise, fall) = (lo.1 .1 > lo.0 .1, hi.1 .1 < hi.0 .1);
                let d = if fh && !fl && rise { 1. } else if fl && !fh && fall { -1. } else if !fh && !fl && rise && fall { t } else { continue };
                if d != t { continue; }
                // each side as (level at f, slope); a flat side is level
                let side = |s: (P, P), level: bool, high: bool| if level { (if high { s.0 .1.max(s.1 .1) } else { s.0 .1.min(s.1 .1) }, 0.) } else {
                    let m = (s.1 .1 - s.0 .1) / (s.1 .0 - s.0 .0) as f64;
                    (s.0 .1 - m * (s.0 .0 - f) as f64, m)
                };
                let (u, l) = (side(hi, fh, true), side(lo, fl, false));
                let (height, closing) = (u.0 - l.0, l.1 - u.1);
                if height <= 0. || closing <= 0. { continue; }
                let last = f + (height / closing * 2. / 3.) as usize; // apex = height / closing bars after f
                let brk = if d > 0. { u } else { l };
                let far = if d > 0. { lo.1 .1 } else { hi.1 .1 }; // a close beyond the latest opposite swing drops the triangle
                line = Some((d, f, brk.0, brk.1, height, last, far));
            }
        }
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let n = |k: &str| g(k).round().max(1.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut e: Vec<Option<En>> = vec![None; to + 1];
    let mut r = Rules { ma: if schema.iter().any(|d| d.key == "exit_ma") { n("exit_ma") } else { 0 }, pct: g("stop"), reverse: false, short: true };
    // a signal on the close of bar s is filled at the next open
    let next = |e: &mut Vec<Option<En>>, s: usize, d: f64, stop: f64, follow: Option<(f64, usize)>| {
        if s + 1 <= to { e[s + 1] = Some(En { stop, follow, ..en(d, o[s + 1], "open") }); }
    };
    match id {
        "swhot_pcr" => {
            let Some(v) = x.series("CBOE_EQ_PCR") else { return Some(vec![]) };
            let (days, mut up, mut dn) = (n("days"), 0, 0);
            r.reverse = true; r.short = g("side") >= 0.5; r.pct = 0.;
            for s in from..=to {
                up = if v[s] > 0.65 { up + 1 } else { 0 };
                dn = if v[s] <= 0.35 { dn + 1 } else { 0 };
                if up >= days { next(&mut e, s, 1., f64::NAN, None); }
                if dn >= days { next(&mut e, s, -1., f64::NAN, None); }
            }
        }
        "swhot_high52" => {
            let w = n("days");
            for s in from.max(w - 1)..=to {
                if h[s] > top(h, s + 1 - w, s) && x.r[s].volume.is_some_and(|v| v as f64 >= 100_000.) { next(&mut e, s, 1., f64::NAN, None); }
            }
        }
        "swhot_ma_cross" => {
            let (f, s_) = (sma(c, n("fast")), sma(c, n("slow")));
            if g("reversal") >= 0.5 { r.reverse = true; r.ma = 0; }
            for s in from.max(1)..=to {
                for d in [1., -1.] {
                    if d * (f[s] - s_[s]) > 0. && d * (f[s - 1] - s_[s - 1]) <= 0. { next(&mut e, s, d, f64::NAN, None); }
                }
            }
        }
        "swhot_pullback" => {
            let (a, b) = (sma(c, 18), sma(c, 40));
            let touch = if g("touch") >= 29. { &b } else { &a };
            let mut armed = [false; 2];
            for i in from.max(1)..=to {
                for (k, d) in [1.0f64, -1.0].into_iter().enumerate() {
                    if armed[k] {
                        let lv = if d > 0. { h[i - 1] } else { l[i - 1] };
                        if d * (if d > 0. { h[i] } else { l[i] } - lv) > 0. {
                            let px = if d * (o[i] - lv) > 0. { o[i] } else { lv };
                            e[i] = Some(en(d, px, "stop"));
                            armed[k] = false;
                        }
                    }
                    let holds = d * (a[i] - b[i]) > 0. && d * (a[i] - a[i - 1]) > 0. && d * (b[i] - b[i - 1]) > 0. && d * (c[i] - b[i]) > 0.;
                    if !holds { armed[k] = false; }
                    else if d * (if d > 0. { l[i] } else { h[i] } - touch[i]) <= 0. { armed[k] = true; }
                }
            }
        }
        "swhot_retest" => {
            let m = sma(c, 40);
            let (mut level, mut pulled) = (f64::NAN, false);
            for i in from.max(20)..=to {
                if pulled && c[i] > h[i - 1] && heavier(x, i) { e[i] = Some(en(1., c[i], "close")); level = f64::NAN; pulled = false; continue; }
                if c[i] < m[i] { level = f64::NAN; pulled = false; }
                if level.is_nan() {
                    let res = top(h, i - 20, i);
                    if c[i] > res && heavier(x, i) && !(c[i] < m[i]) { level = res; }
                } else if l[i] <= level && matches!((x.r[i].volume, x.r[i - 1].volume), (Some(a), Some(b)) if a > 0. && a < b) { pulled = true; }
            }
        }
        "swhot_tail" => {
            for s in from.max(20)..=to {
                let range = h[s] - l[s];
                let avg = (s - 20..s).map(|k| h[k] - l[k]).sum::<f64>() / 20.;
                if !(range > 2. * avg) || !heavier(x, s) { continue; }
                for d in [1., -1.] {
                    let near = if d > 0. { c[s] - l[s] } else { h[s] - c[s] };
                    if trend(c, s - 1, 10) == -d && near >= 0.75 * range { next(&mut e, s, d, f64::NAN, Some((if d > 0. { h[s] } else { l[s] }, s + 2))); }
                }
            }
        }
        "swhot_breakaway" => {
            for s in from.max(20)..=to {
                if !heavier(x, s) { continue; }
                if l[s] > top(h, s - 20, s) { next(&mut e, s, 1., f64::NAN, Some((h[s], s + 3))); }
                if h[s] < bottom(l, s - 20, s) { next(&mut e, s, -1., f64::NAN, Some((l[s], s + 3))); }
            }
        }
        "swhot_exhaust" => {
            for s in from.max(21)..=to {
                for d in [1.0f64, -1.0] {
                    let gap = if d > 0. { l[s] > h[s - 1] } else { h[s] < l[s - 1] };
                    if !gap || trend(c, s - 1, 20) != d { continue; }
                    for j in s + 1..=(s + 3).min(to) {
                        if (d > 0. && h[j] > h[s]) || (d < 0. && l[j] < l[s]) { break; }
                        if (d > 0. && l[j] <= h[s - 1]) || (d < 0. && h[j] >= l[s - 1]) { next(&mut e, j, -d, if d > 0. { h[s] } else { l[s] }, None); break; }
                    }
                }
            }
        }
        _ => patterns(id, x, from, to, g("entry") >= 0.5, g("early") >= 0.5, &mut e),
    }
    Some(simulate(x, from, to, &e, &r))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "swhot" && crate::books::swhot::reviewed(def.id),
    label: "Steve Wirrick shows these rules on US stocks; index and ETF runs, US and India, are a declared application, not the author's test. Cash-index shorts are hypothetical exposure.",
    basis: "Steve Wirrick, High Octane Trading (2003), p.177-178, 205-223, 236-268, 313-320, 339; R4 #1261; independent Python reference (authors/k4-build/ref-stack); no costs.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(v: &[(f64, f64, f64, f64, u64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c, vol))| Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: Some(vol as _) }).collect()
    }
    #[test]
    fn breakaway_without_follow_through_leaves_at_the_third_close_and_dates_it() {
        let mut v = vec![(10., 10.5, 9.5, 10., 100); 20];
        v.push((12., 13., 11.5, 12.5, 200)); // gap above the 20-day area on heavier volume
        v.extend([(12.6, 12.9, 12.0, 12.4, 100); 4]);
        let r = rows(&v);
        let t = run("swhot_breakaway", &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].signal_i), (1., 21, 12.6, 23, 23));
    }
}
