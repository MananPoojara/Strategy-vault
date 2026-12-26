//! Lane K1 (17 Dec 2026, D053835): Sean T. McDonald, "The Market BIOS Manual", ch.3 the Inside Inverse and its trading procedures, pdf pp.37-38, 47-50.
//! Book id `mbios`. Day 2 is inside Day 1 and has the inverse order of its high and low, Day 1 ends on a Minor point; from Day 3 a buy stop one increment above the Day 1 high and a sell stop one increment below the
//! Day 1 low, the first filled wins; the stop is one increment beyond the Day 2 close and doubles as the reversal; a valid Day 3 (close beyond the Day 1 minor point, same sequence as Day 1)
//! moves the stop to one increment beyond the Day 2 extreme on Day 4, otherwise the position goes at the Day 4 open. Live on the four minute tickers (four counted readings).
//! Independent reference: authors/titles-1030/K1w/k1_mb_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "mbios";
pub const INTRA: &[&str] = &["mbios_inside_inverse"];

const NOTE: &str = "[Declared readings] When Day 2's range is less than 1/2 of Day 1's, no order is placed at the end opposite the Day 1 minor point (Elongated Straight-Away, \"DO NOT place an order at the opposite end\", PDF pp.47, 50); the option \"Opposite-end order also when Day 2 is under half\" is the earlier behaviour [labelled]. Not coded: the book also wants the two ranges \"very similar\" for a valid Straight-Away (PDF pp.41, 50) and gives no number. The book shows chart examples (S&P cash, T-Bonds, copper 1992) and no performance table; nothing is shown as reported performance. Four counted unstated readings (R4 #404, #776): (1) the vertical increment is 0.05 on SPY, price-scaled from the S&P's 0.25 (p.13); (2) Day 2's range under 1/2 of Day 1's is the only size limit applied, read as a ratio of the two ranges; (3) the exit stop of a position is never adjusted after Day 4 (the book adjusts it at an Intermediate point, which needs the Time Labeling Tool); (4) a position is closed at the close of the 3rd session after its entry (the book holds until a pattern develops). Coded as printed: the Day 1 minor point is the second sequence point of Day 1 (the low when Day 1 is high-first, else the high, p.37); a fill at the minor-point end is the regular case (stop one increment beyond the Day 2 close, doubled to reverse, the stop moved to one increment beyond the Day 2 extreme on Day 4 when Day 3 closes beyond the minor point with Day 1's sequence, else out at the next open, p.48); a fill at the opposite end is the Straight-Away (stop one increment beyond the minor point, no reversal, valid when Day 3 closes beyond Day 2's second sequence point, else out at the next open, pp.49-50). The pattern needs Day 1's Minor point at its second sequence point: its high above or equal to the day before's when Day 1 is low-first, its low at or below it when high-first (pp.16, 37). A Day 1 without it is the \"Abnormal\" Inside Inverse of p.53, which has its own procedure and is not traded by this card. Exact prices count as inside (pp.37, 41). The two orders stay working until the Day 1 range is violated, also past Day 3 (p.51); a newer pattern inside the range takes over (if it ends without a fill, the older unbroken one works again). Orders end when either end of Day 1 is broken, also the end that has no order. The order of a day's high and low is measured from the minute bars (the book has none); a day with both in the same minute gives no pattern. SPY minutes replace the E-mini / cash index (labelled adaptation, R4 #476, not counted). Conventions (#404), not counted: the first stop order to trade fills (a minute opening through one fills at its open); the day it fills is the Day 3 of the validity test; the position is never reversed twice.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mbios_inside_inverse", name: "Market BIOS Inside Inverse: stop orders beyond Day 1, stop-and-reverse at the Day 2 close, valid-pattern test at the Day 3 close", group: "Market BIOS Manual · inside inverse",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Day 2 is inside Day 1, its high-low sequence is the inverse of Day 1's, and Day 1 has a Minor top or bottom at its second sequence point (pp.16, 37-38)",
            "E|\"Place a buy stop one vertical increment above the Day 1 high. Also, place a sell stop one vertical increment below the Day 1 low. Now, wait to see which order, if any, is filled first\" (p.48); no order at the end opposite the Day 1 minor point when Day 2's range is less than 1/2 of Day 1's (PDF p.50)",
            "X|\"move your stop loss order one vertical increment below the Day 2 close\" and reverse by doubling the sell stop; if Day 3 closes beyond the Day 1 minor point with the Day 1 sequence, the stop goes to one increment below the Day 2 low on Day 4, else \"exit on the opening the next day\" (p.48)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "mbios_inside_inverse").then_some(("mbios_inside_inverse", "Market BIOS inside inverse", "The Market BIOS Manual"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "mbios_inside_inverse").then(|| vec![pd("inc", "Vertical increment, dollars (0.05) [labelled]", 0.05, 0.01, 0.5, 0.01),
        pd("hold", "Sessions held after the entry day (3) [labelled]", 3., 1., 10., 1.),
        pd("opp", "Opposite-end order also when Day 2 is under half of Day 1 (1) or not (0, printed) [labelled]", 0., 0., 1., 1.)])
}

#[derive(Clone, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, rev: bool, ei: usize, st: bool }
#[derive(Clone)]
struct W { bl: f64, sl: f64, sr: [f64; 2], sa: [f64; 2], minor_long: bool, inc: f64, hi: f64, lo: f64, rev_ok: bool, pos: Option<Pos>, out: Vec<(Pos, f64, &'static str, bool)>, day: usize }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        for _ in 0..4 {
            if let Some(q) = s.pos.clone() {
                if let Some(px) = reach(&g, q.stop, q.d < 0.0) {
                    s.out.push((q.clone(), px, if q.rev { "reversal stop" } else { "stop" }, false));
                    s.pos = None;
                    ev.push(Ev { k: 1, px, up: q.d < 0.0 });
                    if !q.rev && !q.st && s.rev_ok {
                        let d = -q.d;
                        let stop = if d < 0.0 { s.hi + s.inc } else { s.lo - s.inc };
                        s.pos = Some(Pos { d, ep: px, stop, rev: true, ei: s.day, st: false });
                        ev.push(Ev { k: 2, px, up: d > 0.0 });
                        g = Seg { a: px, b: g.b, gap: false };
                        continue;
                    }
                }
                break;
            }
            if s.bl.is_nan() && s.sl.is_nan() { break; }
            let (u, d) = (reach(&g, s.bl, true), reach(&g, s.sl, false));
            let (dir, px) = match (u, d) { (Some(p), _) => (1.0, p), (None, Some(p)) => (-1.0, p), _ => break };
            let st = (dir > 0.0) != s.minor_long && s.rev_ok; // a fill at the end opposite the Day 1 minor point is the Straight-Away (p.49)
            s.pos = Some(Pos { d: dir, ep: px, stop: if st { if dir > 0.0 { s.sa[0] } else { s.sa[1] } } else if dir > 0.0 { s.sr[0] } else { s.sr[1] }, rev: false, ei: s.day, st });
            s.bl = f64::NAN;
            s.sl = f64::NAN;
            ev.push(Ev { k: 0, px, up: dir > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
        if g.b > g.a { s.hi = s.hi.max(g.b); } else if g.b < g.a { s.lo = s.lo.min(g.b); }
    }
    ev
}

// Some(true) = the high printed first; None = both extremes in the same minute, the order is unknown
fn high_first(m: &[crate::intraday::Bar1]) -> Option<bool> {
    let (mut ih, mut il, mut hh, mut ll) = (0usize, 0usize, f64::MIN, f64::MAX);
    for (k, b) in m.iter().enumerate() { if b.h > hh { hh = b.h; ih = k; } if b.l < ll { ll = b.l; il = k; } }
    (ih != il).then_some(ih < il)
}

// (high, low, close, high first) of a session
type Day = (f64, f64, f64, Option<bool>);

// the day stayed less than one increment beyond both ends of Day 1
fn unbroken(d1: Day, hi: f64, lo: f64, inc: f64) -> bool { hi < d1.0 + inc && lo > d1.1 - inc }

// Day 2 inside Day 1 (exact prices allowed, pp.37, 41) with the inverse order, and a Minor point at Day 1's second sequence point (pp.16, 37)
fn inside_inverse(d0: Day, d1: Day, d2: Day) -> bool {
    let (Some(f1), Some(f2)) = (d1.3, d2.3) else { return false };
    d2.0 <= d1.0 && d2.1 >= d1.1 && f1 != f2 && if f1 { d1.1 <= d0.1 } else { d1.0 >= d0.0 }
}

fn trade(q: &Pos, xi: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(q.d, q.ei, q.ep, xi, px, why, "stop", false);
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "mbios_inside_inverse" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (inc, hold) = (g("inc"), g("hold").round() as usize);
    let hl = |j: usize| crate::intraday_w2b::day(x, j).filter(|m| !m.is_empty()).map(|m| (m.iter().map(|b| b.h).fold(f64::MIN, f64::max), m.iter().map(|b| b.l).fold(f64::MAX, f64::min), m.last().unwrap().c, high_first(&m)));
    let mut out = vec![];
    // a carried position: (position, session of entry, exit at the next open when not valid)
    let mut carry: Option<(Pos, bool, f64)> = None;
    // the patterns whose orders are working (Day 1, Day 2), newest last and in force: kept until the Day 1 range is violated (p.51)
    let mut pend: Vec<(Day, Day)> = Vec::new();
    for i in from.max(3)..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        let mut s = W { bl: f64::NAN, sl: f64::NAN, sr: [f64::NAN; 2], sa: [f64::NAN; 2], minor_long: true, inc, hi: m[0].o, lo: m[0].o, rev_ok: false, pos: None, out: vec![], day: i };
        let mut setup: Option<(Day, Day)> = None; // (Day 1, Day 2) of the orders working today
        if let Some((q, bad, _)) = carry.take() {
            if bad { out.push(trade(&q, i, m[0].o, "invalid day 3", false)); continue; }
            s.pos = Some(q.clone());
            let _ = &q;
        } else {
            if let (Some(d2), Some(d1), Some(d0)) = (hl(i - 1), hl(i - 2), hl(i - 3)) { if inside_inverse(d0, d1, d2) { pend.push((d1, d2)); } }
            let Some(&(d1, d2)) = pend.last() else { continue };
            let high1 = d1.3 == Some(true);
            s.bl = d1.0 + inc; s.sl = d1.1 - inc; s.sr = [d2.2 - inc, d2.2 + inc]; s.rev_ok = true;
            s.minor_long = !high1; // Day 1 low-first: the minor top is the high; high-first: the minor bottom is the low
            s.sa = [d1.1 - inc, d1.0 + inc]; // Straight-Away stop one increment beyond the Day 1 minor point
            if g("opp") < 0.5 && d2.0 - d2.1 < 0.5 * (d1.0 - d1.1) { if s.minor_long { s.sl = f64::NAN } else { s.bl = f64::NAN } } // Elongated: no opposite-end order (p.50)
            setup = Some((d1, d2));
        }
        let carried = s.pos.is_some();
        if carried { if let Some(q) = s.pos.as_mut() { let _ = q; } }
        let mut prev = m[0].o;
        for (j, b) in v.iter().enumerate() {
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            for o in s.out[n0..].iter_mut() { o.3 = amb; }
            prev = b.c;
            let _ = j;
        }
        if setup.is_some() && (s.pos.is_some() || !s.out.is_empty()) { pend.clear(); }
        // p.51: a day one increment beyond either end of Day 1 ends that pattern's orders, filled or not (also the end without an order, p.50)
        let (hi, lo) = m.iter().fold((f64::MIN, f64::MAX), |(h, l), b| (h.max(b.h), l.min(b.l)));
        pend.retain(|&(d1, _)| unbroken(d1, hi, lo, inc));
        for (q, px, why, a) in std::mem::take(&mut s.out) { out.push(trade(&q, i, px, why, a)); }
        if let Some(q) = s.pos.take() {
            let last = m.last().unwrap().c;
            let (c3, hf3) = (last, high_first(&m));
            if let Some((d1, d2)) = setup {
                // Day 3 (the day the range breaks) close: a plain (not reversed) position is valid when the close is beyond the minor point with Day 1's sequence
                let d2sp = if d2.3 == Some(true) { d2.1 } else { d2.0 };
                let valid = if q.st { if q.d > 0.0 { c3 > d2sp } else { c3 < d2sp } } else { !q.rev && hf3 == d1.3 && if q.d > 0.0 { c3 > d1.0 } else { c3 < d1.1 } };
                let (d2h, d2l) = (d2.0, d2.1);
                let mut q2 = q.clone();
                if q.rev { carry = Some((q2, false, 0.0)); }
                else if valid && q.st { q2.rev = true; carry = Some((q2, false, 0.0)); }
                else if valid { q2.stop = if q.d > 0.0 { d2l - inc } else { d2h + inc }; q2.rev = true; carry = Some((q2, false, 0.0)); }
                else { carry = Some((q2, true, 0.0)); }
            } else if i >= q.ei + hold { out.push(trade(&q, i, last, "time", false)); }
            else { carry = Some((q, false, 0.0)); }
        }
    }
    if let Some((q, _, _)) = carry { let mut t = trade(&q, to, x.c[to], "open", false); t.open = true; out.push(t); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w() -> W { W { bl: 101.0, sl: 99.0, sr: [100.4, 100.6], sa: [98.95, 101.05], minor_long: true, inc: 0.05, hi: 100.0, lo: 100.0, rev_ok: true, pos: None, out: vec![], day: 5 } }
    #[test]
    fn pattern_needs_the_minor_point_at_day_1s_second_sequence_point() {
        let d = |h: f64, l: f64, f: bool| (h, l, 0., Some(f));
        let d2 = d(104., 96., true);
        assert!(inside_inverse(d(103., 90., true), d(105., 95., false), d2));
        assert!(!inside_inverse(d(106., 90., true), d(105., 95., false), d2), "no Minor Top: the day before is higher");
        assert!(inside_inverse(d(105., 90., true), d(105., 95., false), d(105., 96., true)), "exact prices");
        assert!(!inside_inverse(d(103., 90., true), d(105., 95., false), (104., 96., 0., None)), "order unknown");
    }
    #[test]
    fn either_end_of_day_1_broken_ends_the_orders() {
        let d1 = (105., 95., 0., Some(false));
        assert!(unbroken(d1, 105., 95., 0.25));
        assert!(!unbroken(d1, 105.25, 96., 0.25));
        assert!(!unbroken(d1, 104., 94.75, 0.25));
    }
    #[test]
    fn buy_stop_fills_and_the_day_2_close_stop_reverses() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 100.5, b: 101.8, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d > 0.0 && (q.ep - 101.0).abs() < 1e-9 && (q.stop - 100.4).abs() < 1e-9, "{q:?}");
        walk(&mut s, &[Seg { a: 101.8, b: 100.0, gap: false }]);
        assert_eq!(s.out.len(), 1);
        let r = s.pos.clone().unwrap();
        assert!(r.d < 0.0 && r.rev && (r.ep - 100.4).abs() < 1e-9 && (r.stop - 101.85).abs() < 1e-9, "{r:?}");
    }
    #[test]
    fn sell_stop_first_when_price_falls() {
        // minor point at the high (Day 1 low-first): the sell fill is the opposite end, the Straight-Away: its stop is the Day 1 high plus an increment
        let mut s = w();
        walk(&mut s, &[Seg { a: 100.5, b: 98.0, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d < 0.0 && q.st && (q.ep - 99.0).abs() < 1e-9 && (q.stop - 101.05).abs() < 1e-9, "{q:?}");
        // minor point at the low (Day 1 high-first): the sell fill is the regular case, stop at the Day 2 close plus an increment, reversible
        let mut s = w();
        s.minor_long = false;
        walk(&mut s, &[Seg { a: 100.5, b: 98.0, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d < 0.0 && !q.st && (q.stop - 100.6).abs() < 1e-9, "{q:?}");
    }
    #[test]
    fn elongated_day_2_has_no_opposite_end_order() {
        let mut s = w();
        s.sl = f64::NAN; // minor point at the high: the sell stop is the opposite end
        walk(&mut s, &[Seg { a: 100.5, b: 98.0, gap: false }]);
        assert!(s.pos.is_none());
        walk(&mut s, &[Seg { a: 98.0, b: 101.5, gap: false }]);
        assert!(s.pos.as_ref().unwrap().d > 0.0);
    }
    /// K1_MB_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_mb_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_mb_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_mb_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_MB_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap().with_daily(&rows))));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("mbios_inside_inverse", ""), ("mbios_inside_inverse", "inc=0.15"), ("mbios_inside_inverse", "hold=2"), ("mbios_inside_inverse", "opp=1")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
