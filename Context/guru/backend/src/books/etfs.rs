//! Louizos Alexander Louizos, "Easy Trade Forex System" (easytradeforex.com), pdf pp.12-41, D055086: the 1-2-3-4 pattern. Points 1 and 2 run with the trend, point 3 retraces 38 / 50 / 62 percent of 1-2, point 4 lies as far from 3 as 2 from 1 (1-2 = 3-4); the trade is a counter-trend limit order at point 4
//! (sell in an uptrend, buy in a downtrend), stop 10 percent of the 1-2 distance beyond 4, moved to point 4 once the trade is 20-30 pips in favour, target at point 2. Book id `etfs`. Lane K2 (catalogue 1214, 17 Dec 2026). Three counted unstated readings, listed in NOTE.
//! Independent check authors/catalog-1214/K2w/etfs_ref.py. Daily bars of Norgate currency futures (futures.rs).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "etfs";
pub const ID: &str = "etfs_1234";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[Three counted unstated readings (R4 #339); declared adaptation R4 #340, #471: daily bars of currency futures instead of the author's 4-hour spot charts] The book picks points 1, 2 and 3 by eye (with a Fibonacci calculator): \"point 1 and 2 should point to the direction of the trend, prices should reverse at 2, point 3 a retracement of 38% or 50% or 62% of the distance from 1 to 2\", \"a retracement level is valid if prices fail to meet this level by 10 percent of the movement\", \"valid as long as the candlestick body is outside this fib level and only its shadow overshoots\", point 4 \"at the same distance as 1 to 2 from 3\", stop \"10% in pips of the distance between 3 to 4\", \"when the market moves in favor 20-30 pips move your stop loss to cost\" (point 4), \"take profit orders at the level of 2 points\". Three counted unstated readings: (1) the swing points are a zigzag of 2 percent on daily highs and lows, confirmed by the reversal; (2) the order set after the bar that confirms point 3 lives until the next swing is confirmed; (3) the 20-30 pips are read as one quarter of the 1-2 distance, then the stop moves to point 4. The retracement test is coded as printed: a level is valid when point 3 stops short of it by at most 10 percent of the 1-2 move, or passes it with the candle body (daily open and close) of point 3's bar still outside the level. The 0.10 tolerance and the 1-2 trend direction are the book's words. The two-lot variant and the time symmetry are declared omissions (not coded, uncounted). Labelled engine conventions, not counted: one position, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Easy Trade Forex System: counter-trend limit order at point 4 of the 1-2-3-4 pattern", group: "Louizos · Easy Trade Forex System",
        session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"Point 3 should be a retracement of 1 to 2 points ... the retracement of 3 should be in 38% or 50% or 62% of the distance in pips from 1 to 2.\"",
            "E|\"The concept is to sell at 4 point in an uptrend and buy at 4 point in a downtrend ... The distance in pips from 3 to 4 is the same as the distance in pips from 1 to 2.\"",
            "X|\"You stop loss should be 10% in pips of the distance between 3 to 4\" \"Your take profit orders should be placed at the level of 2 points.\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("etfs", "Easy Trade Forex 1-2-3-4", "limit order at point 4")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "swing", label: "Swing reversal (0.02 of price)", def: 0.02, min: 0.005, max: 0.1, step: 0.005 }, ParamDef { key: "pct_unadj", label: "Futures swing percentage: 0 of the back-adjusted price, 1 of the unadjusted price", def: 0., min: 0., max: 1., step: 1. }, ParamDef { key: "tol", label: "Retracement tolerance (0.10 of the 1-2 move)", def: 0.10, min: 0.0, max: 0.2, step: 0.01 }, ParamDef { key: "be", label: "Stop to point 4 after this share of the 1-2 distance (0.25)", def: 0.25, min: 0.1, max: 1.0, step: 0.05 }])
}

struct Ord { d: f64, p4: f64, p2: f64, dist: f64, sig: usize }
struct Pos { d: f64, e: usize, ep: f64, stop: f64, tgt: f64, trig: f64, sig: usize }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (rev, tol, be) = (g("swing"), g("tol"), g("be"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut piv: Vec<(usize, f64, bool)> = vec![];
    let (mut dir, mut hi, mut hi_i, mut lo, mut lo_i) = (0i8, h[from], from, l[from], from);
    let mut ord: Option<Ord> = None;
    let mut pos: Option<Pos> = None;
    let mut out = vec![];
    for j in from..=to {
        // exits from the bar after the fill
        if let Some(q) = pos.as_mut() {
            if j > q.e {
                let hs = (q.d > 0. && l[j] <= q.stop) || (q.d < 0. && h[j] >= q.stop);
                    let hs = hs && !(q.d * (o[j] - q.tgt) >= 0.); // R4 #910
                let ht = (q.d > 0. && h[j] >= q.tgt) || (q.d < 0. && l[j] <= q.tgt);
                if hs { let gap = (q.d > 0. && o[j] <= q.stop) || (q.d < 0. && o[j] >= q.stop); let (e, ep, d, s, px) = (q.e, q.ep, q.d, q.sig, if gap { o[j] } else { q.stop }); out.push(mk(d, e, ep, "limit", j, px, "stop", false, s)); pos = None; }
                else if ht { let gap = (q.d > 0. && o[j] >= q.tgt) || (q.d < 0. && o[j] <= q.tgt); let (e, ep, d, s, px) = (q.e, q.ep, q.d, q.sig, if gap { o[j] } else { q.tgt }); out.push(mk(d, e, ep, "limit", j, px, "target", false, s)); pos = None; }
                else if (q.d > 0. && h[j] >= q.trig) || (q.d < 0. && l[j] <= q.trig) { q.stop = q.ep; }
            }
        }
        // limit order at point 4
        if pos.is_none() {
            if let Some(r) = ord.as_ref() {
                let hit = (r.d < 0. && h[j] >= r.p4) || (r.d > 0. && l[j] <= r.p4);
                if hit {
                    let ep = if r.d < 0. { o[j].max(r.p4) } else { o[j].min(r.p4) };
                    pos = Some(Pos { d: r.d, e: j, ep, stop: r.p4 - r.d * 0.1 * r.dist, tgt: r.p2, trig: r.p4 - r.d * be * r.dist, sig: r.sig });
                    ord = None;
                }
            }
        }
        // zigzag with bar j; R4 #862: pct_unadj = 1 takes the percent of the raw price of the bar that set the extreme (offset 0 off futures)
        let off = |i: usize| if g("pct_unadj") >= 0.5 { crate::fut1::offset(i) } else { 0. };
        let mut newp = false;
        if dir == 0 {
            if h[j] > hi { hi = h[j]; hi_i = j; } if l[j] < lo { lo = l[j]; lo_i = j; }
            if h[j] - lo >= rev * (lo - off(lo_i)) && lo_i < j { piv.push((lo_i, lo, false)); dir = 1; hi = h[j]; hi_i = j; newp = true; }
            else if hi - l[j] >= rev * (hi - off(hi_i)) && hi_i < j { piv.push((hi_i, hi, true)); dir = -1; lo = l[j]; lo_i = j; newp = true; }
        } else if dir > 0 {
            if h[j] > hi { hi = h[j]; hi_i = j; }
            if hi - l[j] >= rev * (hi - off(hi_i)) && hi_i < j { piv.push((hi_i, hi, true)); dir = -1; lo = l[j]; lo_i = j; newp = true; }
        } else {
            if l[j] < lo { lo = l[j]; lo_i = j; }
            if h[j] - lo >= rev * (lo - off(lo_i)) && lo_i < j { piv.push((lo_i, lo, false)); dir = 1; hi = h[j]; hi_i = j; newp = true; }
        }
        if newp {
            ord = None;
            let m = piv.len();
            if m >= 3 {
                let (p1, p2, p3) = (piv[m - 3], piv[m - 2], piv[m - 1]);
                let dist = (p2.1 - p1.1).abs();
                let r = (p2.1 - p3.1).abs() / dist;
                let up = !p1.2 && p2.2 && !p3.2 && p3.1 > p1.1;
                let dn = p1.2 && !p2.2 && p3.2 && p3.1 < p1.1;
                // retracement valid: short of the level by at most `tol` of the 1-2 move, or past it with the candle body (open, close) of point 3's bar still outside the level and only the shadow beyond it (p.37)
                let (bo, bc) = (o[p3.0], c[p3.0]);
                let valid = [0.38, 0.5, 0.62].iter().any(|t| {
                    let level = if up { p2.1 - t * dist } else { p2.1 + t * dist };
                    if r <= *t { t - r <= tol } else if up { bo.min(bc) >= level } else { bo.max(bc) <= level }
                });
                if dist > 0. && valid {
                    // up-trend 1 low, 2 high, 3 higher low: sell at 4 = 3 + dist; down-trend: buy at 4 = 3 - dist
                    if up { ord = Some(Ord { d: -1., p4: p3.1 + dist, p2: p2.1, dist, sig: j }); }
                    else if dn { ord = Some(Ord { d: 1., p4: p3.1 - dist, p2: p2.1, dist, sig: j }); }
                }
            }
        }
    }
    if let Some(q) = pos { out.push(mk(q.d, q.e, q.ep, "limit", to, c[to], "open", true, q.sig)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("etfs_x", &x, 0, 30, &Params::new()).is_none());
    }
}
