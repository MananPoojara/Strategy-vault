//! Lane K1 (17 Dec 2026, D057480): Derrik Hobbs, "Fibonacci for the Active Trader", ch.6 the Triple Crown, pdf pp.79-88.
//! Book id `hobtc`. Daily bars. A swing high C (a lower high on each side), the nearest swing low B below it and the next lower swing low A; the zone is valid when the .786 retracement of B:C lies
//! between the .618 and .5 retracements of A:C. After price touches the zone, buy above the previous bar's high with the stop just below the zone; half and half; after the 1.272 extension of C:D
//! is touched, the first half trails the previous bar's low (not below the entry) and the second half the latest swing low. Shorts are the mirror. Live (four counted readings).
//! Independent reference: authors/titles-1030/K1w/k1_tc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hobtc";

const NOTE: &str = "[Declared readings] The book demonstrates the rule on four dated real trades (BBH 60-minute, OIHD daily, ES 5-minute, QQQ daily); none is shown here as a result of this card. Four counted unstated readings (R4 #404, REV-1217f): (1) the stop is one tick below (above) the zone (the book says \"just below\"); (2) the optional tolerance, a percent of price (default none), that widens both the .786-inside-the-band test and the zone touch (the book accepts \"within pennies\", p.83); (3) a zone is cancelled when a bar trades through the stop level or, before the touch, beyond the swing high C; (4) the swing-low trail of the last half is the latest confirmed three-bar swing low, raised only, taken exactly. The book prints the rule as timeframe-free, so it is run on daily bars (a routing choice, not a reading); on a daily bar the stop is taken before any later event of the same bar (a convention). Conventions (#404), not counted: C is confirmed by the bar after it; B is the nearest earlier swing low below C's low and A the nearest earlier swing low below B; the zone is touched when a low reaches the .5 retracement; the buy stop is the previous bar's high plus a tick, filled at the open when the bar opens beyond it; D is the lowest low from C to the entry bar; the extension level is D + 1.272 (C - D); after it is touched the first half's stop is the higher of the previous bar's low and the entry, the second half's the entry; the first half's stop is raised to the previous bar's low at the close of each bar that makes a higher high; stops are stop orders (a gap fills at the open); an open trade is marked at the last close. Unverified against the book: only the QQQ daily short (entry just below 45.19, stop 47.86) is in the vault's data, and this reading does not reproduce it (the book's A is the 22 May 2001 high of 51.95; the nearest earlier swing high above B is 50.02 on 25 May, which gives a different zone, and the tolerance option does not close the gap).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "hobbs_triple_crown", name: "Hobbs Triple Crown: buy above the previous high after a pullback into the Fibonacci zone, half off at the 1.272 extension trail, last half on swing lows", group: "Hobbs Fibonacci for the Active Trader · Triple Crown",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|a swing high C and the two previous swing lows B (nearest) and A (lower); the .786 retracement of B:C must fall between the .50 and .618 retracements of A:C (p.80)",
            "E|\\\"I look to buy above the previous bar's high\\\" once price touches the zone; the initial stop is just below the zone (p.80)",
            "X|after the 1.272 extension of C:D is touched, half the position's stop is the higher of the previous bar's low and the entry, the other half's the entry; the first half trails the previous bar's low, the last half the swing lows (pp.80-88)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "hobbs_triple_crown").then_some(("hobbs_triple_crown", "Hobbs Triple Crown", "Fibonacci for the Active Trader"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "hobbs_triple_crown").then(|| vec![pd("tol", "Zone tolerance, percent of price (0) [labelled]", 0., 0., 2., 0.05),
        pd("off", "Stop offset beyond the zone, ticks (1) [labelled]", 1., 0., 20., 1.)])
}

struct T { ei: usize, ep: f64, ex: Vec<(usize, f64, f64)>, open: bool }

fn swing_hi(h: &[f64], k: usize) -> bool { k >= 1 && k + 1 < h.len() && h[k] > h[k - 1] && h[k] > h[k + 1] }
fn swing_lo(l: &[f64], k: usize) -> bool { k >= 1 && k + 1 < l.len() && l[k] < l[k - 1] && l[k] < l[k + 1] }

/// The long rule on bars (o, h, l, c); shorts call it on the negated mirror.
fn long(o: &[f64], h: &[f64], l: &[f64], c: &[f64], tick: &dyn Fn(usize) -> f64, tol: f64, off: f64, to: usize) -> Vec<T> {
    let mut out = vec![];
    let mut t = 2usize;
    while t <= to {
        // a swing high at t-1 confirmed by bar t
        let k = t - 1;
        if !swing_hi(h, k) || t - 1 < 1 { t += 1; continue; }
        let cp = h[k];
        let b = (1..k).rev().find(|&j| swing_lo(l, j) && l[j] < l[k]);
        let a = b.and_then(|b| (1..b).rev().find(|&j| swing_lo(l, j) && l[j] < l[b]));
        let (Some(b), Some(a)) = (b, a) else { t += 1; continue };
        let (r50, r618, r786) = (cp - 0.5 * (cp - l[a]), cp - 0.618 * (cp - l[a]), cp - 0.786 * (cp - l[b]));
        let tl = tol / 100.0 * cp;
        if !(r786 >= r618 - tl && r786 <= r50 + tl) { t += 1; continue; }
        let zhi = r50.max(r786);
        let zlo = r618.min(r786);
        let stoplvl = zlo - off * tick(t);
        // armed from the close of bar t
        let mut touched = l[t] <= zhi + tl;
        if l[t] < stoplvl { t += 1; continue; }
        let mut u = t + 1;
        let mut entered: Option<(usize, f64)> = None;
        while u <= to {
            if touched {
                let trig = h[u - 1] + tick(u - 1);
                if h[u] >= trig { let ep = o[u].max(trig); if ep > stoplvl { entered = Some((u, ep)); } break; }
            }
            if l[u] < stoplvl || (!touched && h[u] > cp) { break; }
            if l[u] <= zhi + tl { touched = true; }
            u += 1;
        }
        let Some((ei, ep)) = entered else { t = (u.min(to + 1)).max(t + 1); continue };
        // manage
        let d = l[k + 1..=ei].iter().cloned().fold(f64::MAX, f64::min);
        let ext = d + 1.272 * (cp - d);
        let (mut sa, mut sb) = (stoplvl, stoplvl);
        let (mut oa, mut ob) = (true, true);
        let mut ex: Vec<(usize, f64, f64)> = vec![];
        let mut extd = false;
        let mut last;
        // entry bar: the stop first (adverse order)
        let mut v = ei;
        loop {
            if v > ei || l[v] <= sa {
                for (open, s, w) in [(&mut oa, sa, 0.5), (&mut ob, sb, 0.5)] {
                    if *open {
                        if v > ei && o[v] <= s { ex.push((v, o[v], w)); *open = false; }
                        else if l[v] <= s { ex.push((v, s, w)); *open = false; }
                    }
                }
            }
            last = v;
            if !oa && !ob { break; }
            if v >= to { break; }
            if v > ei && !extd && h[v] >= ext { extd = true; sa = sa.max(l[v - 1]).max(ep); sb = sb.max(ep); }
            if extd {
                if h[v] > h[v - 1] { sa = sa.max(l[v - 1]); }
                if v >= 2 && swing_lo(l, v - 1) { sb = sb.max(l[v - 1]); }
            }
            v += 1;
        }
        let open = oa || ob;
        if open { let rest = 0.5 * (oa as u8 as f64 + ob as u8 as f64); ex.push((last, c[last], rest)); }
        out.push(T { ei, ep, ex, open });
        t = last + 1;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "hobbs_triple_crown" || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (tol, off) = (g("tol"), g("off"));
    let tick = x.market_tick();
    let mut res: Vec<Trade> = vec![];
    for dir in [1.0, -1.0] {
        let n = x.c.len();
        let (o, h, l, c): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = if dir > 0.0 { (x.o.clone(), x.h.clone(), x.l.clone(), x.c.clone()) }
            else { (x.o.iter().map(|v| -v).collect(), x.l.iter().map(|v| -v).collect(), x.h.iter().map(|v| -v).collect(), x.c.iter().map(|v| -v).collect()) };
        let _ = n;
        for z in long(&o, &h, &l, &c, &|i| x.dollars(i, tick), tol, off, to) {
            if z.ei < from { continue; }
            let s = dir;
            let ex: Vec<(usize, f64, f64)> = z.ex.iter().map(|e| (e.0, s * e.1, e.2)).collect();
            let wsum: f64 = ex.iter().map(|e| e.2).sum();
            let px = ex.iter().map(|e| e.1 * e.2).sum::<f64>() / wsum;
            let xi = ex.last().unwrap().0;
            let why = if z.open { "open" } else { "stop" };
            res.push(Trade { dir, legs: vec![Leg { i: z.ei, px: s * z.ep, w: 1.0 }], exit_i: xi, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: xi, open: z.open, exits: if ex.len() > 1 { ex } else { vec![] } });
        }
    }
    res.sort_by_key(|z| (z.legs[0].i, z.dir as i64));
    Some(res)
}

#[cfg(test)]
mod tests {
    use super::*;
    // A: 100, up to 110 (B high), down to 104 (B), up to 120 (C), pullback into the zone.
    fn bars() -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
        // index: 0 1 2 3 4 5 6 7 8 9 10 11
        let h = vec![101.0, 100.5, 103.0, 110.0, 108.0, 112.0, 120.0, 117.0, 113.0, 114.5, 118.0, 125.0];
        let l = vec![100.0, 99.0, 101.0, 107.0, 104.0, 108.0, 116.0, 111.0, 108.5, 111.5, 113.0, 117.0];
        let o = vec![100.5, 100.0, 102.0, 108.0, 107.0, 110.0, 117.0, 116.0, 112.0, 112.0, 114.0, 118.0];
        let c = vec![100.5, 100.0, 102.5, 108.0, 105.0, 111.5, 119.0, 112.0, 111.0, 114.0, 117.5, 124.0];
        (o, h, l, c)
    }
    #[test]
    fn zone_touch_then_buy_above_the_previous_high_and_half_exits() {
        let (o, h, l, c) = bars();
        // swing lows 1 (99), 4 (104); swing high 6 (120). A=99, B=104, C=120: .5=109.5, .618=107.4..., .786 of B:C = 120-.786*16=107.42
        let z = long(&o, &h, &l, &c, &|_| 0.01, 0.0, 1.0, 11);
        assert_eq!(z.len(), 1, "{}", z.len());
        let t = &z[0];
        assert_eq!(t.ei, 9);
        assert!((t.ep - 113.01).abs() < 1e-9, "{}", t.ep);
        assert!(t.ex.iter().map(|e| e.2).sum::<f64>() > 0.99);
    }
    /// K1_TC_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_tc_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_tc_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_tc_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_TC_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "QQQ")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let x = Ctx::new(&rows, &rows, &[]);
            let from = 0;
            for (id, kv) in [("hobbs_triple_crown", ""), ("hobbs_triple_crown", "tol=0.2"), ("hobbs_triple_crown", "off=3")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
