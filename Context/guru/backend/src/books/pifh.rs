//! Lane K1 (17 Dec 2026, D044492): John Piper, "The Fortune Strategy" (4th ed. 2006), chapter 20, the First Hour Breakout, S&P version, pdf pp.139-143.
//! Book id `pifh`. Range = the first 45 minutes; buy a break of the range high + X, sell a break of the range low - X; initial stop at the middle of the range but at
//! least 2.5 points from entry; with 6 points of profit the stop goes to 50% of that profit; a stop-out before 13:00 reverses at the stop with a 2-point stop; out at the close.
//! The book's S&P points (X 0.30, 2.5, 6, 2) are scaled to SPY by price: points x (open / 1286), 1286 being the S&P level of the worked example (20 Jan 2006, pdf 143).
//! Independent reference: authors/titles-1030/K1w/k1_pifh_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "pifh";
pub const INTRA: &[&str] = &["pifh_first_hour"];

const NOTE: &str = "[Declared readings] The book prints the S&P parameters (pdf 143) and a ten-day trade table (20-31 Jan 2006), and FTSE test tables for 1999 with the entry distance hidden; none is reproduced as performance here. Four counted choices: (1) the book's S&P points (X 0.30, minimum stop 2.5, trail trigger 6, reversal stop 2) are scaled to SPY by price, points x (the day's open / 1286), 1286 being the S&P level of the worked example (R4 #380 / #457); (2) new entries are taken until 12:00 (the FTSE test used noon; the S&P text names no last entry time); (3) the 50% stop is set once, to half the 6 scaled points, when that profit is reached (the text does not say whether it ratchets); (4) the reversal is taken only after the initial (losing) stop, before 13:00, at the stop price with the 2-point stop, once, and is held to the close with no trail. Plus engine conventions (#404), not counted: the range is the first 45 minutes of the session (09:30-10:15); both levels are live after the range and the first to trade fills (a minute opening through a level fills at its open); the exit at the day's close is the book's test definition (pdf 140); SPY minutes replace the e-mini future (labelled adaptation, R4 #476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "pifh_first_hour", name: "Piper First Hour Breakout: 45-minute range, X beyond it, midpoint stop, 50% profit stop at +6, reverse before 13:00", group: "Piper The Fortune Strategy · first hour breakout",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|initial range 45 minutes from the 9:30 open; X = 0.30 (pdf 143)",
            "E|\"we would sell on a downside breakout (i.e. when the market hits [range low] - X) and buy an upside breakout ([range high] + X)\" (pdf 139-140)",
            "X|\"Initial stop - 50% of range - minimum 2.5 points from entry; Stop to 50% of profit when 6 points up; Reverse if before 1:00 pm - 2 points stop\"; exit at the close of the day (pdf 140, 143)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "pifh_first_hour").then_some(("pifh_first_hour", "Piper first hour breakout", "The Fortune Strategy"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "pifh_first_hour").then(|| vec![pd("range_min", "Initial range, minutes (45)", 45., 15., 90., 5.),
        pd("x", "X beyond the range, S&P points (0.30)", 0.30, 0.1, 2., 0.05),
        pd("min_stop", "Minimum stop, S&P points (2.5)", 2.5, 1., 6., 0.5),
        pd("trail_at", "Profit that moves the stop to 50%, S&P points (6)", 6., 2., 15., 1.),
        pd("rev_stop", "Reversal stop, S&P points (2)", 2., 1., 6., 0.5),
        pd("last_entry", "Last entry, minutes after the open (150 = 12:00) [labelled]", 150., 60., 300., 15.),
        pd("ref", "S&P level the points refer to (1286) [labelled]", 1286., 500., 2000., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, trail_px: f64, trailed: bool, rev: bool, amb: bool }
#[derive(Clone)]
struct W { hi: f64, lo: f64, k: f64, x: f64, mn: f64, tr: f64, rs: f64, armed: bool, rev_ok: bool, done: bool, pos: Option<Pos>, out: Vec<(Pos, f64, &'static str, bool)> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(mut q) = s.pos {
                if let Some(px) = reach(&g, q.stop, q.d < 0.0) {
                    let loser = !q.trailed && (px - q.ep) * q.d < 0.0;
                    s.out.push((q, px, if q.trailed { "trail" } else { "stop" }, false));
                    s.pos = None;
                    ev.push(Ev { k: 1, px, up: q.d < 0.0 });
                    if !q.rev && loser && s.rev_ok {
                        let d = -q.d;
                        s.pos = Some(Pos { d, ep: px, stop: px - d * s.rs * s.k, trail_px: f64::NAN, trailed: true, rev: true, amb: false });
                        ev.push(Ev { k: 3, px, up: d < 0.0 });
                        g = Seg { a: px, b: g.b, gap: false };
                        continue;
                    }
                    s.done = true;
                    break;
                }
                if !q.trailed && !q.rev {
                    if let Some(px) = reach(&g, q.trail_px, q.d > 0.0) {
                        q.trailed = true; q.stop = q.ep + q.d * 0.5 * s.tr * s.k;
                        s.pos = Some(q);
                        ev.push(Ev { k: 2, px, up: q.d > 0.0 });
                        g = Seg { a: px, b: g.b, gap: false };
                        continue;
                    }
                }
                break;
            }
            if s.done || !s.armed { break; }
            let (up, dn) = (reach(&g, s.hi + s.x * s.k, true), reach(&g, s.lo - s.x * s.k, false));
            let (d, px) = match (up, dn) { (Some(p), _) => (1.0, p), (None, Some(p)) => (-1.0, p), _ => break };
            let mid = (s.hi + s.lo) / 2.0;
            let stop = if d > 0.0 { mid.min(px - s.mn * s.k) } else { mid.max(px + s.mn * s.k) };
            s.pos = Some(Pos { d, ep: px, stop, trail_px: px + d * s.tr * s.k, trailed: false, rev: false, amb: false });
            ev.push(Ev { k: 0, px, up: d < 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

fn trade(q: Pos, i: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(q.d, i, q.ep, i, px, why, if q.rev { "reverse" } else { "stop" }, false);
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "pifh_first_hour" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (rm, xx, mn, tr, rs, le, rf) = (g("range_min").round() as u16, g("x"), g("min_stop"), g("trail_at"), g("rev_stop"), g("last_entry").round() as u16, g("ref"));
    let mut out = vec![];
    for i in from..=to {
        let Some((open, _close, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        let rb: Vec<&crate::intraday_ep::BarN> = v.iter().filter(|b| b.s < open + rm).collect();
        if rb.is_empty() || rb.len() == v.len() { continue; }
        let (hi, lo) = (rb.iter().map(|b| b.h).fold(f64::MIN, f64::max), rb.iter().map(|b| b.l).fold(f64::MAX, f64::min));
        let mut s = W { hi, lo, k: m[0].o / rf, x: xx, mn, tr, rs, armed: false, rev_ok: false, done: false, pos: None, out: vec![] };
        let mut prev = rb.last().unwrap().c;
        let first = rb.len();
        for (k, b) in v.iter().enumerate().skip(first) {
            s.armed = b.s < open + le && s.pos.is_none();
            s.rev_ok = b.s < open + 210;
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } for o in s.out[n0..].iter_mut() { o.3 = true; } }
            prev = b.c;
            if k + 1 == v.len() { if let Some(q) = s.pos.take() { s.out.push((q, b.c, "close", amb)); } }
        }
        for (q, px, why, a) in s.out { out.push(trade(q, i, px, why, a || q.amb)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_breakout_stops_and_reverses() {
        // range 100..101 (mid 100.5); k = 1 (ref 100): X 0.3 -> buy 101.3, min stop 2.5 -> stop min(100.5, 98.8) = 98.8
        let mut s = W { hi: 101.0, lo: 100.0, k: 1.0, x: 0.3, mn: 2.5, tr: 6.0, rs: 2.0, armed: true, rev_ok: true, done: false, pos: None, out: vec![] };
        let e = walk(&mut s, &[Seg { a: 101.0, b: 102.0, gap: false }]);
        assert_eq!(e.len(), 1);
        let q = s.pos.unwrap();
        assert!((q.ep - 101.3).abs() < 1e-9 && (q.stop - 98.8).abs() < 1e-9 && (q.trail_px - 107.3).abs() < 1e-9, "{q:?}");
        // fall to the stop: stopped (loser) and reversed short at 98.8, stop 100.8
        walk(&mut s, &[Seg { a: 102.0, b: 98.0, gap: false }]);
        assert_eq!(s.out.len(), 1);
        let r = s.pos.unwrap();
        assert!(r.d < 0.0 && r.rev && (r.ep - 98.8).abs() < 1e-9 && (r.stop - 100.8).abs() < 1e-9, "{r:?}");
    }
    #[test]
    fn six_points_moves_the_stop_to_half_the_profit() {
        let mut s = W { hi: 101.0, lo: 100.0, k: 1.0, x: 0.3, mn: 2.5, tr: 6.0, rs: 2.0, armed: true, rev_ok: true, done: false, pos: None, out: vec![] };
        walk(&mut s, &[Seg { a: 101.0, b: 110.0, gap: false }]);
        let q = s.pos.unwrap();
        assert!(q.trailed && (q.stop - 104.3).abs() < 1e-9, "{q:?}");
        walk(&mut s, &[Seg { a: 110.0, b: 100.0, gap: false }]);
        assert!(s.pos.is_none() && s.out.len() == 1 && s.out[0].2 == "trail" && s.done);
    }
    /// K1_PI_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_pifh_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_pifh_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_pifh_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_PI_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("pifh_first_hour", ""), ("pifh_first_hour", "range_min=30"), ("pifh_first_hour", "x=0.5")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
