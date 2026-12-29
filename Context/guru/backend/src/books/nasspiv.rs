//! Lane K1 (16 Dec 2026, D057539): Nassar, "Ordinary People, Extraordinary Profits" (Wiley 2006), ch.8 traditional pivot analysis, PDF pp.217-220, 225, 227.
//! Book id `nasspiv`. One rule, a day trade on the vault's 1-minute files: enter on a cross of the prior session's pivot P=(H+L+C)/3,
//! stop just beyond P, first target R1 / S1, stop to breakeven after a small favourable move, out at the session's last minute close.
//! Independent reference: authors/titles-1030/K1w/k1_nasspiv_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "nasspiv";
/// Coded minute rules (admitted through intraday_ep::K1_RUD).
pub const INTRA: &[&str] = &["nasspiv_pivot"];

const NOTE: &str = "[Declared readings] The book (Nassar, ch.8, PDF pp.217-220, 225, 227) gives no performance figures for the pivot trade. Four counted choices: (1) the stop offset: entry and stop sit one tick beyond P (\"just beneath\" is not quantified); (2) the trigger: a trade through that level once price has traded back to P from the other side that day (a cross, not a gap start); (3) the handling at R1/S1: the stop moves one tick inside that level and the rest rides to the close (the book's first option; r1_exit=1 exits at R1 instead, the half-off option is not coded); (4) re-entries and breakeven: one trade a day (max_trades raises it), and \"2 to 3 points\" in favour moves the stop to the entry price, read as 0.2% of the entry (2.5 ES points on about 1,220). Plus engine conventions (#404), not counted: the pivot comes from the prior session's regular-hours minutes (the book also uses the E-mini overnight high and low, which the vault does not hold; R4 #476 adaptation to SPY / NIFTY FUT1 minutes), and R1 = 2P - L and S1 = 2P - H are rounded to the market tick as the book rounds to the quarter point.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "nasspiv_pivot", name: "Nassar daily pivot cross: enter on a cross of P, stop beyond P, target R1/S1, breakeven after 0.2%, out at the close", group: "Nassar Ordinary People, Extraordinary Profits · pivot trade",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"Pivot point (P) = (H + L + C)/3\", R1 and S1 from the prior session's high, low and close (PDF pp.217-219)",
            "E|\"a bullish position if the pivot point is taken out from below ... a bearish position if the pivot point is penetrated from above\" (p.218): buy one tick above P after price traded at or below P, sell one tick below P after it traded at or above P",
            "X|\"The natural place to set the stop would be just beneath the daily pivot\"; first target R1 (S1 short), stop moved to just beneath R1 once it is taken out; \"2 to 3 points in favorable movement ... a trailing stop near breakeven\" (pp.219, 225, 227); out by the session's close"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "nasspiv_pivot").then_some(("nasspiv_pivot", "Nassar daily pivot cross", "Ordinary People, Extraordinary Profits"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "nasspiv_pivot").then(|| vec![pd("off_ticks", "Entry / stop offset from the pivot, ticks (1) [labelled]", 1., 1., 20., 1.),
        pd("be_pct", "Favourable move that moves the stop to the entry, % of entry (0.2: 2.5 ES points) [labelled]", 0.2, 0.05, 2., 0.05),
        pd("r1_exit", "0 = stop to just inside R1 and ride; 1 = exit at R1/S1; 2 = half out at R1/S1, the rest as 0 [labelled option]", 0., 0., 2., 1.),
        pd("max_trades", "Trades per session (1) [labelled]", 1., 1., 5., 1.),
        pd("frame", "Pivot from the prior 0 = session, 1 = week, 2 = month (p.226-227), traded the same way [labelled option]", 0., 0., 2., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, be_done: bool, r1_done: bool, amb: bool, half: Option<f64> }
#[derive(Clone)]
struct W { p: f64, off: f64, tgt: [f64; 2], be: f64, r1_exit: u8, max: u32, n: u32, lg: bool, sh: bool, pos: Option<Pos>, done: Vec<(Pos, f64, &'static str)> }

/// A level reached on segment g moving `up` (already beyond at the start counts): fill at the level, or at the end of a gap.
fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg], i: usize) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(mut q) = s.pos {
                let d = q.d;
                if let Some(px) = reach(&g, q.stop, d < 0.0) {
                    s.done.push((q, px, "stop"));
                    s.pos = None;
                    ev.push(Ev { k: 1, px, up: d < 0.0 });
                    g = Seg { a: px, b: g.b, gap: false };
                    continue;
                }
                let mut c: Vec<(f64, bool)> = vec![];
                if !q.be_done { c.push((q.ep * (1.0 + d * s.be / 100.0), true)); }
                if !q.r1_done { c.push((s.tgt[if d > 0.0 { 0 } else { 1 }], false)); }
                c.sort_by(|x, y| (x.0 - g.a).abs().total_cmp(&(y.0 - g.a).abs()));
                let Some((lv, is_be, px)) = c.iter().find_map(|&(lv, be)| reach(&g, lv, d > 0.0).map(|px| (lv, be, px))) else { break };
                if is_be {
                    q.be_done = true;
                    q.stop = if d > 0.0 { q.stop.max(q.ep) } else { q.stop.min(q.ep) };
                    ev.push(Ev { k: 2, px: lv, up: d > 0.0 });
                    s.pos = Some(q);
                } else {
                    q.r1_done = true;
                    ev.push(Ev { k: 3, px: lv, up: d > 0.0 });
                    if s.r1_exit == 1 { s.done.push((q, px, "target")); s.pos = None; }
                    else {
                        if s.r1_exit == 2 { q.half = Some(px); }
                        q.stop = if d > 0.0 { q.stop.max(lv - s.off) } else { q.stop.min(lv + s.off) };
                        s.pos = Some(q);
                    }
                }
                g = Seg { a: px, b: g.b, gap: false };
                continue;
            }
            if s.n >= s.max { break; }
            if g.a <= s.p { s.lg = true; }
            if g.a >= s.p { s.sh = true; }
            let lv = [if s.lg { s.p + s.off } else { f64::NAN }, if s.sh { s.p - s.off } else { f64::NAN }];
            let Some((k, px)) = (0..2).find_map(|k| reach(&g, lv[k], k == 0).map(|px| (k, px))) else { break };
            let d = if k == 0 { 1.0 } else { -1.0 };
            s.pos = Some(Pos { d, ei: i, ep: px, stop: if k == 0 { s.p - s.off } else { s.p + s.off }, be_done: false, r1_done: false, amb: false, half: None });
            s.n += 1;
            if k == 0 { s.lg = false; } else { s.sh = false; }
            ev.push(Ev { k: 0, px, up: d > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

fn round_to(v: f64, t: f64) -> f64 { (v / t + 0.5).floor() * t }

/// High, low, close of the session (frame 0), week (1) or month (2) before row i, from the minute files; None if a day is missing.
fn prior(x: &Ctx, i: usize, frame: u8) -> Option<(f64, f64, f64)> {
    let key = |j: usize| match frame { 0 => j as i64, 1 => super::atm00::week_of(&x.r[j].date), _ => x.r[j].date[..7].replace('-', "").parse().unwrap_or(0) };
    let last = (0..i).rev().find(|&j| key(j) != key(i))?;
    let (mut h, mut l, mut c) = (f64::MIN, f64::MAX, f64::NAN);
    for j in (0..=last).rev().take_while(|&j| key(j) == key(last)) {
        let pm = crate::intraday_w2b::day(x, j)?;
        if pm.is_empty() { return None; }
        for z in pm.iter() { (h, l) = (h.max(z.h), l.min(z.l)); }
        if j == last { c = pm[pm.len() - 1].c; }
    }
    Some((h, l, c))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "nasspiv_pivot" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (off_ticks, be, r1_exit, max) = (g("off_ticks").round().max(1.), g("be_pct"), g("r1_exit").round() as u8, g("max_trades").round().max(1.) as u32);
    let tick = x.market_tick();
    let frame = g("frame").round() as u8;
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let Some((h, l, c)) = prior(x, i, frame) else { continue };
        if m.is_empty() { continue; }
        let pv = (h + l + c) / 3.0;
        let s = W { p: round_to(pv, tick), off: off_ticks * tick, tgt: [round_to(2.0 * pv - l, tick), round_to(2.0 * pv - h, tick)], be, r1_exit, max, n: 0, lg: false, sh: false, pos: None, done: vec![] };
        let ms: Vec<Bar1> = m.iter().copied().collect();
        let (amb, mut s) = ep6::walk_minutes(&ms, ms[0].o, s, &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
        let note = |z: &mut Trade, amb: bool| if amb { z.reason.push_str(super::as51ts::AMB); };
        let last = s.pos.map(|q| (q, ms[ms.len() - 1].c, "square-off"));
        for (q, px, why) in std::mem::take(&mut s.done).into_iter().chain(last) {
            let mut z = day_trade(q.d, q.ei, q.ep, i, px, why, "stop", false);
            if let Some(h) = q.half { (z.exit_px, z.exits) = ((h + px) / 2., vec![(i, h, 0.5), (i, px, 0.5)]); }
            note(&mut z, amb || q.amb);
            out.push(z);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    type B = (f64, f64, f64, f64);

    /// Two SPY days: 2020-01-07 (the pivot day) and 2020-01-08, minutes one per minute from 09:30.
    fn ctx(prev: &[B], day: &[B]) -> (Ctx<'static>, &'static [Row]) { ctx_on(["2020-01-07", "2020-01-08"], prev, day) }
    fn ctx_on(dates: [&str; 2], prev: &[B], day: &[B]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str| Row { ticker: "SPY".into(), date: d.into(), open: 100.0, high: 101.0, low: 99.0, close: 100.0, volume: None };
        let rows: &'static [Row] = Box::leak(vec![mk(dates[0]), mk(dates[1])].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("nasspiv{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let (mut body, mut idx) = (String::from(head), String::from("Date,offset,bytes\n"));
        for (d, bars) in [(dates[0], prev), (dates[1], day)] {
            let a = body.len();
            for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{d},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
            idx.push_str(&format!("{d},{a},{}\n", body.len() - a));
        }
        std::fs::write(dir.join("T.m1idx.csv"), idx).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    /// Prior session H 102, L 98, C 101: P = 100.33, R1 = 102.67, S1 = 98.67.
    const PREV: [B; 1] = [(100.0, 102.0, 98.0, 101.0)];
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }
    fn one(day: &[B], kv: &[(&str, f64)]) -> Vec<Trade> {
        let (x, _r) = ctx(&PREV, day);
        let p: Params = kv.iter().map(|&(k, v)| (k.to_string(), v)).collect();
        run("nasspiv_pivot", &x, 0, 1, &p).unwrap()
    }

    /// Opens under P, crosses it up: long one tick above P (100.34); no stop or target reached: out at the last close.
    #[test]
    fn long_cross_then_square_off() {
        let t = one(&[(99.9, 100.0, 99.8, 99.9), (99.9, 100.5, 99.9, 100.4)], &[]);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 100.34, 100.4, "square-off");
    }
    /// Friday 2020-01-03 is the prior week of Tuesday 01-07: the same pivot and trade with frame 1; same month, so none with frame 2.
    #[test]
    fn weekly_pivot_comes_from_the_prior_week() {
        let (x, _r) = ctx_on(["2020-01-03", "2020-01-07"], &PREV, &[(99.9, 100.0, 99.8, 99.9), (99.9, 100.5, 99.9, 100.4)]);
        let t = run("nasspiv_pivot", &x, 0, 1, &Params::from([("frame".to_string(), 1.)])).unwrap();
        is(&t[0], 1.0, 100.34, 100.4, "square-off");
        assert!(run("nasspiv_pivot", &x, 0, 1, &Params::from([("frame".to_string(), 2.)])).unwrap().is_empty());
    }
    /// After the entry the price falls back through P minus a tick: stopped at 100.32.
    #[test]
    fn stopped_just_under_the_pivot() {
        let t = one(&[(99.9, 100.0, 99.8, 99.9), (99.9, 100.5, 99.9, 100.4), (100.4, 100.4, 100.0, 100.1)], &[]);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 100.34, 100.32, "stop");
    }
    /// A run to R1 (102.67): r1_exit=1 takes the target; the default moves the stop under R1 and the close ends it.
    #[test]
    fn target_at_r1_or_stop_under_r1() {
        let day = [(99.9, 100.0, 99.8, 99.9), (99.9, 103.0, 99.9, 102.9), (102.9, 102.9, 102.0, 102.1)];
        is(&one(&day, &[("r1_exit", 1.0)])[0], 1.0, 100.34, 102.67, "target");
        is(&one(&day, &[])[0], 1.0, 100.34, 102.66, "stop");
        let t = one(&day, &[("r1_exit", 2.0)]);
        is(&t[0], 1.0, 100.34, (102.67 + 102.66) / 2.0, "stop");
        assert_eq!(t[0].exits.len(), 2);
        // 2020-01-07 and 01-08 share a week and a month: no earlier one, so no weekly or monthly pivot
        assert!(one(&day, &[("frame", 1.0)]).is_empty() && one(&day, &[("frame", 2.0)]).is_empty());
    }
    /// Breakeven: +0.2% moves the stop to the entry, so a fall back to it exits at the entry price.
    #[test]
    fn breakeven_after_the_favourable_move() {
        let t = one(&[(99.9, 100.0, 99.8, 99.9), (99.9, 100.6, 99.9, 100.6), (100.6, 100.6, 100.0, 100.1)], &[]);
        is(&t[0], 1.0, 100.34, 100.34, "stop");
    }
    /// Opens above P, gaps down through the short trigger: short at the minute's open (100.2), out at the close.
    #[test]
    fn short_gap_fills_at_the_open() {
        let t = one(&[(101.0, 101.2, 100.9, 101.1), (100.2, 100.2, 100.0, 100.1)], &[]);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], -1.0, 100.2, 100.1, "square-off");
    }

    /// K1_NP_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_nasspiv_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_nasspiv_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_nasspiv_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_NP_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("nasspiv_pivot", ""), ("nasspiv_pivot", "r1_exit=1"), ("nasspiv_pivot", "max_trades=3")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
