//! Lane K1 (17 Dec 2026, D042550): "DayTrade To Win" (DayTradeToWin.com), the odd-point price-level fade on the E-mini S&P, ch.4.4 / 5.1-5.4, pdf pp.26-31, 40-41, 47, 51-52.
//! Book id `dttw`. Levels at every odd whole ES point (2 points apart); after price has penetrated a level by a tick, fade the next level with a limit 0.25 beyond it
//! ("I will sell this market at 1487.25"), 2 tick (0.50) target, automatic 3-point stop, 9:40 to 12:00 ET, at most 4 trades a day. The book's ES points are scaled to SPY by
//! price (points x open / 1487, the ES level of its worked example). Independent reference: authors/titles-1030/K1w/k1_dttw_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "dttw";
pub const INTRA: &[&str] = &["dttw_level_fade"];

const NOTE: &str = "[Declared readings] The book prints annotated chart examples and no results table; nothing is shown as reported performance. Four counted choices: (1) the book's ES points (level grid 2 apart on the odd points, the 0.25 beyond the level, target 0.50, stop 3) are scaled to SPY by price, points x (the day's open / 1487), 1487 being the ES level of its worked example (R4 #380 / #457); (2) \"penetrated\" is a trade one tick (0.25 scaled) beyond the level; (3) the news blackout is not applied (no release calendar is held); (4) the plain 3-point stop, not the averaging-in variant (pp.44-45). Plus engine conventions (#404), not counted: a limit fills on touch at its price (a minute that opens beyond it fills at its open); the fade after penetrating a level is the limit 0.25 beyond the next level in the direction of travel, which is also the point where that next level is penetrated; new entries 9:40-12:00 ET, at most 4 trades a day, one position at a time; after a trade at a level that level is not traded again until another level has been penetrated (p.40); the 250-tick pause filter is by eye and omitted; a trade open at the last bar is closed there; SPY minutes replace the E-mini (labelled adaptation, R4 #472/#476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "dttw_level_fade", name: "DayTrade To Win odd-point level fade: sell (buy) 0.25 beyond the next level after penetrating the last, 2-tick target, 3-point stop", group: "DayTrade To Win · odd-point levels",
        session: 0, dir: "Both", status: Status::NotTestable("withheld (R4 #175, #487a): more than 5% of the trades turn on a minute that reaches both the target and the stop (a 0.50-point target on a one-minute path), so no result is published; the card keeps the rule and the reference check"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|horizontal lines at every odd whole ES point, 2 points apart (p.26); trade from 9:40 to about 12:00 ET (pp.51-52)",
            "E|\"I will sell this market at 1487.25. Not 1487, but 1487.25\" after price penetrated 1485 and goes to 1487 (pp.29-31); buy 1486.75 coming down from 1489",
            "X|\"Take your 2 ticks, which equates to .50\" (p.41); \"I place an automatic 3-point stop at every Trade\" (p.47)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "dttw_level_fade").then_some(("dttw_level_fade", "DayTrade To Win level fade", "DayTrade To Win"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "dttw_level_fade").then(|| vec![pd("target", "Target, ES points (0.5)", 0.5, 0.25, 3., 0.25),
        pd("stop", "Stop, ES points (3)", 3., 1., 8., 0.5),
        pd("pen", "Penetration and offset beyond the level, ES points (0.25)", 0.25, 0.25, 1., 0.25),
        pd("max_trades", "Trades a day (4)", 4., 1., 8., 1.),
        pd("ref", "ES level the points refer to (1487) [labelled]", 1487., 500., 2500., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, tgt: f64, amb: bool }
#[derive(Clone)]
struct W { k: f64, pen: f64, tg: f64, sp: f64, dir: i8, n: i64, blocked: Option<i64>, armed: bool, ntr: u8, max_tr: u8, pos: Option<Pos>, out: Vec<(Pos, f64, &'static str, bool)> }

fn up_next(cur: f64, k: f64, pen: f64) -> i64 { (((cur - pen) / k - 1.0) / 2.0).floor() as i64 + 1 }
fn dn_next(cur: f64, k: f64, pen: f64) -> i64 { (((cur + pen) / k - 1.0) / 2.0).ceil() as i64 - 1 }

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        if g.b == g.a { continue; }
        let up = g.b > g.a;
        let mut cur = g.a;
        let mut lm: Option<i64> = None; // a threshold once handled is not met again within the segment (float guard)
        loop {
            // the nearest level ahead of `cur` inside the segment: (price, kind 0 stop / 1 target / 2 threshold, threshold index)
            let mut best: Option<(f64, u8, i64)> = None;
            let mut cand = |p: f64, kd: u8, m: i64| { if (if up { p <= g.b } else { p >= g.b }) && best.map_or(true, |b| if up { p < b.0 } else { p > b.0 }) { best = Some((p, kd, m)); } };
            if let Some(q) = s.pos {
                if (if up { q.stop >= cur } else { q.stop <= cur }) { cand(q.stop, 0, 0); }
                if (if up { q.tgt >= cur } else { q.tgt <= cur }) { cand(q.tgt, 1, 0); }
            }
            if up { let m = up_next(cur, s.k, s.pen).max(lm.map_or(i64::MIN, |l| l + 1)); cand((2 * m + 1) as f64 * s.k + s.pen, 2, m); } else { let m = dn_next(cur, s.k, s.pen).min(lm.map_or(i64::MAX, |l| l - 1)); cand((2 * m + 1) as f64 * s.k - s.pen, 2, m); }
            let Some((lp, kd, m)) = best else { break };
            let px = if g.gap { g.b } else { lp };
            cur = px;
            match kd {
                0 | 1 => {
                    let q = s.pos.take().unwrap();
                    s.out.push((q, px, if kd == 0 { "stop" } else { "target" }, false));
                    ev.push(Ev { k: 1 + kd, px: lp, up: q.d < 0.0 });
                }
                _ => {
                    lm = Some(m);
                    let want: i8 = if up { 1 } else { -1 };
                    let armed_here = s.dir == want && s.n == if up { m - 1 } else { m + 1 };
                    if s.pos.is_none() && s.armed && armed_here && s.ntr < s.max_tr && s.blocked != Some(m) {
                        let d = if up { -1.0 } else { 1.0 };
                        s.pos = Some(Pos { d, ep: px, stop: px - d * s.sp * s.k, tgt: px + d * s.tg * s.k, amb: false });
                        s.ntr += 1;
                        s.blocked = Some(m);
                        ev.push(Ev { k: 0, px: lp, up });
                    } else if s.blocked != Some(m) { s.blocked = None; }
                    s.dir = want; s.n = m;
                    ev.push(Ev { k: 4, px: lp, up });
                }
            }
        }
    }
    ev
}

fn trade(q: Pos, i: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(q.d, i, q.ep, i, px, why, "limit", false);
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "dttw_level_fade" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (tg, sp, pen, mt, rf) = (g("target"), g("stop"), g("pen"), g("max_trades").round() as u8, g("ref"));
    let mut out = vec![];
    for i in from..=to {
        let Some((open, _close, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        let k = m[0].o / rf;
        let mut s = W { k, pen: pen * k, tg, sp, dir: 0, n: 0, blocked: None, armed: false, ntr: 0, max_tr: mt, pos: None, out: vec![] };
        let mut prev = m[0].o;
        for (j, b) in v.iter().enumerate() {
            s.armed = b.s >= open + 10 && b.s < open + 150;
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } for o in s.out[n0..].iter_mut() { o.3 = true; } }
            prev = b.c;
            if j + 1 == v.len() { if let Some(q) = s.pos.take() { s.out.push((q, b.c, "close", amb)); } }
        }
        for (q, px, why, a) in s.out { out.push(trade(q, i, px, why, a || q.amb)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w() -> W { W { k: 1.0, pen: 0.25, tg: 0.5, sp: 3.0, dir: 0, n: 0, blocked: None, armed: true, ntr: 0, max_tr: 4, pos: None, out: vec![] } }
    #[test]
    fn book_example_sells_at_level_plus_a_quarter() {
        // ES odd levels: 1485 and 1487 (k = 1): after trading 1485.25 the sell limit is 1487.25
        let mut s = w();
        walk(&mut s, &[Seg { a: 1484.0, b: 1487.6, gap: false }]);
        let q = s.pos.unwrap();
        assert!(q.d < 0.0 && (q.ep - 1487.25).abs() < 1e-9 && (q.tgt - 1486.75).abs() < 1e-9 && (q.stop - 1490.25).abs() < 1e-9, "{q:?}");
    }
    #[test]
    fn coming_down_buys_a_quarter_under_the_level() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 1490.0, b: 1485.0, gap: false }]);
        let q = s.pos.unwrap();
        assert!(q.d > 0.0 && (q.ep - 1486.75).abs() < 1e-9, "{q:?}");
    }
    #[test]
    fn target_two_ticks_then_the_level_is_blocked() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 1484.0, b: 1487.6, gap: false }, Seg { a: 1487.6, b: 1486.0, gap: false }]);
        assert!(s.pos.is_none() && s.out.len() == 1 && s.out[0].2 == "target" && (s.out[0].1 - 1486.75).abs() < 1e-9);
        assert_eq!(s.blocked, Some(743));
    }
    /// K1_DT_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_dttw_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_dttw_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_dttw_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_DT_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("dttw_level_fade", ""), ("dttw_level_fade", "target=1"), ("dttw_level_fade", "stop=2")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
