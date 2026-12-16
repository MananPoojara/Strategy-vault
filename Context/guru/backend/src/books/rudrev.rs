//! Lane K1 (17 Dec 2026, D058359): Rudd, "Stock Patterns for Day Trading II" (Traders Press 1998), "Wide Range Days / Reversal Setups" Vol II pdf pp.28-33 with the Vol I stop and wiggle (pdf pp.11-13, 35).
//! Book id `rudrev`. Three daily bars: bar 1 a wide-range day opening near its high and closing near its low; bar 2 (the reversal bar) that barely trades above bar 1's low and closes in the top 25%
//! of its range; day 3 opening within 1/8 below to 3/8 above the reversal bar's close: buy as it moves up, target the high of bar 1, 1/4-point stop, then a 5/8-point wiggle trail; the short is the
//! mirror image. HELD (more than four counted choices). Independent reference: authors/titles-1030/K1w/k1_rudrev_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "rudrev";
pub const INTRA: &[&str] = &["rudrev_day3"];

const NOTE: &str = "[Declared readings] The books print the set-up criteria, the entry band and the stop and wiggle, and worked 1997-98 NASDAQ examples, no results table; nothing is shown as reported performance. HELD (R4 #404; REV-1217e): five counted unstated choices, one over the limit of four (and the set-up occurs on only 1 SPY session once the one-point range is price-scaled, so there is nothing to publish): (1) the book's point amounts (1 point range, 1/8 and 3/8 entry band, 1/4 stop, 5/8 wiggle) are scaled to SPY by price, points x (the reversal bar's close / 40), 40 being a typical price of the stocks traded (R4 #380 / #457); (2) \"the open of that prior day at or very near the high\" is read as within 15% of its range (the book quantifies the matching close test as roughly 15%); (3) \"the reversal day's high must not extend very much above the prior day's low\" is read as at most 10% of bar 1's range; (4) \"if it begins to move up, immediately buy\" is a stop entry one tick (0.01) above the day's open; (5) the intraday index-trend confirmation is omitted (no objective definition). Plus: the wiggle trail starts when the open profit plus the 1/4-point stop equals the 5/8-point wiggle (a profit of 3/8, printed in Vol I p.13) and then follows the day's high by 5/8, never lower. Plus engine conventions (#404), not counted: bar 1, bar 2 and day 3 are the three consecutive sessions, each bar's open, high, low, close taken from the minutes; the entry is skipped when the fill would be beyond the 3/8 cap; a minute that opens through the entry fills at its open; the target is the high of bar 1 (the low for the short); a trade open at the last bar is closed there; SPY minutes replace the NASDAQ stock (labelled adaptation, R4 #472/#476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "rudrev_day3", name: "Rudd reversal bar: wide-range bar 1, reversal bar 2, buy day 3 within the entry band, target bar 1's high, 1/4 stop and 5/8 wiggle trail", group: "Rudd Stock Patterns for Day Trading · reversal setups",
        session: 0, dir: "Both", status: Status::NotTestable("held (R4 #404): five counted choices, over the limit of four (the point scaling, the bar 1 open tolerance, the bar 2 high tolerance, the entry trigger, no index-trend filter), and 1 SPY set-up in the whole history; no result is published; the card keeps the rule and the reference check"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|the day prior to the reversal bar has a range of 1+ points, opens at or near its high and closes within about 15% of its low; the reversal day's high does not extend much above that day's low and it closes in the top 25% of its range (Vol II pp.29-31)",
            "E|\"If the stock opens anywhere from 1/8 below the reversal bar's close up to 3/8 above the close ... if it begins to move up, immediately buy it\"; pass if it gets above 3/8 above the close first (p.33)",
            "X|\"The profit target is at or near the high of the day prior to the reversal bar\"; an initial stop of 1/4 point, then a stop 5/8 below the day's high once the wiggle is reached (Vol I pp.11-13)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "rudrev_day3").then_some(("rudrev_day3", "Rudd reversal bar day-3 entry", "Stock Patterns for Day Trading"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "rudrev_day3").then(|| vec![pd("tol1", "Bar 1 open/close tolerance, share of its range (0.15) [labelled]", 0.15, 0.05, 0.4, 0.05),
        pd("tol2", "Bar 2 high above bar 1 low, share of bar 1's range (0.10) [labelled]", 0.10, 0.0, 0.4, 0.05),
        pd("ref", "Stock price the points refer to (40) [labelled]", 40., 10., 100., 5.),
        pd("tick", "Tick, dollars (0.01)", 0.01, 0.01, 0.1, 0.01)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, tgt: f64, trail: bool, amb: bool }
#[derive(Clone)]
struct W { d: f64, lv: f64, cap: f64, tgt: f64, u: f64, hi: f64, used: bool, pos: Option<Pos>, out: Vec<(Pos, f64, &'static str, bool)> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        let fav = s.d > 0.0; // favourable direction is up for a long
        loop {
            if let Some(q) = s.pos {
                let up = g.b > g.a;
                if up == fav {
                    if let Some(px) = reach(&g, q.tgt, fav) { s.out.push((q, px, "target", false)); s.pos = None; ev.push(Ev { k: 2, px, up: fav }); break; }
                    // the day's best price moves the trail
                    let best = if fav { g.b.max(s.hi) } else { g.b.min(s.hi) };
                    s.hi = best;
                    let mut q2 = q;
                    if (best - q.ep) * s.d >= 0.375 * s.u { q2.trail = true; }
                    if q2.trail { let ns = best - s.d * 0.625 * s.u; if (ns - q2.stop) * s.d > 0.0 { q2.stop = ns; } }
                    s.pos = Some(q2);
                } else if let Some(px) = reach(&g, q.stop, !fav) { s.out.push((q, px, if q.trail { "trail" } else { "stop" }, false)); s.pos = None; ev.push(Ev { k: 1, px, up: !fav }); }
                break;
            }
            if g.b != g.a && (g.b > g.a) == fav { s.hi = if fav { g.b.max(s.hi) } else { g.b.min(s.hi) }; }
            if s.used { break; }
            let Some(px) = reach(&g, s.lv, fav) else { break };
            s.used = true;
            if (px - s.cap) * s.d > 0.0 { break; }
            s.pos = Some(Pos { d: s.d, ep: px, stop: px - s.d * 0.25 * s.u, tgt: s.tgt, trail: false, amb: false });
            ev.push(Ev { k: 0, px, up: fav });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

fn trade(q: Pos, i: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(q.d, i, q.ep, i, px, why, "stop", false);
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "rudrev_day3" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (t1, t2, rf, tick) = (g("tol1"), g("tol2"), g("ref"), g("tick"));
    let ohlc = |j: usize| crate::intraday_w2b::day(x, j).filter(|m| !m.is_empty()).map(|m| (m[0].o, m.iter().map(|b| b.h).fold(f64::MIN, f64::max), m.iter().map(|b| b.l).fold(f64::MAX, f64::min), m.last().unwrap().c));
    let mut out = vec![];
    for i in from.max(2)..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        let (Some(b2), Some(b1)) = (ohlc(i - 1), ohlc(i - 2)) else { continue };
        let u = b2.3 / rf;
        let (r1, r2) = (b1.1 - b1.2, b2.1 - b2.2);
        let o3 = m[0].o;
        // d = +1: bar 1 down day (opens near high, closes near low), reversal bar closes high -> buy; d = -1 the mirror
        let long = r1 >= u && b1.0 >= b1.1 - t1 * r1 && b1.3 <= b1.2 + t1 * r1 && b2.1 <= b1.2 + t2 * r1 && r2 > 0.0 && b2.3 >= b2.1 - 0.25 * r2 && b1.1 >= b2.3 + u && o3 >= b2.3 - u / 8.0 && o3 <= b2.3 + 3.0 * u / 8.0;
        let short = r1 >= u && b1.0 <= b1.2 + t1 * r1 && b1.3 >= b1.1 - t1 * r1 && b2.2 >= b1.1 - t2 * r1 && r2 > 0.0 && b2.3 <= b2.2 + 0.25 * r2 && b1.2 <= b2.3 - u && o3 <= b2.3 + u / 8.0 && o3 >= b2.3 - 3.0 * u / 8.0;
        let d = if long { 1.0 } else if short { -1.0 } else { continue };
        let mut s = W { d, lv: o3 + d * tick, cap: b2.3 + d * 3.0 * u / 8.0, tgt: if long { b1.1 } else { b1.2 }, u, hi: o3, used: false, pos: None, out: vec![] };
        let mut prev = o3;
        for (j, b) in v.iter().enumerate() {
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
    fn w(d: f64) -> W { W { d, lv: 100.01, cap: 100.0 + 0.375, tgt: 102.0, u: 1.0, hi: 100.0, used: false, pos: None, out: vec![] } }
    #[test]
    fn long_enters_one_tick_over_the_open_and_trails_five_eighths() {
        let mut s = w(1.0);
        walk(&mut s, &[Seg { a: 100.0, b: 100.6, gap: false }]);
        let q = s.pos.unwrap();
        assert!((q.ep - 100.01).abs() < 1e-9, "{q:?}");
        let q = s.pos.unwrap();
        assert!(q.trail && (q.stop - (100.6 - 0.625)).abs() < 1e-9, "{q:?}"); // profit .59 >= .375: trailing, stop 5/8 under the high
        walk(&mut s, &[Seg { a: 100.6, b: 99.0, gap: false }]);
        assert!(s.out[0].2 == "trail" && (s.out[0].1 - 99.975).abs() < 1e-9, "{:?}", s.out);
    }
    #[test]
    fn a_fill_beyond_the_cap_is_passed() {
        let mut s = w(1.0);
        walk(&mut s, &[Seg { a: 100.0, b: 100.9, gap: true }]);
        assert!(s.pos.is_none() && s.used);
    }
    /// K1_RR_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_rudrev_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_rudrev_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_rudrev_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_RR_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("rudrev_day3", ""), ("rudrev_day3", "tol1=0.25"), ("rudrev_day3", "tol2=0.2")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
