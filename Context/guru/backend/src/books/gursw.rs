//! Michael Gur, "The Symmetry Wave Trading Method" (Windsor Books 1993), chapter 3 rules and the trading-rules page of the corn example (pdf pp.22-30 and the trade tables): only retracement waves of at least one ATR(10) count; the entry price is 90 percent of the
//! previous reciprocal Symmetry Wave; stop 1 / 2 / 2 ATR and profit target 1.5 / 2 / 4 ATR for the first / second / third parameter set; the stop is not moved to neutral. Catalogue book D012696, text D012696.txt. Book id `gursw`. Lane K2 (catalogue 1214, 17 Dec 2026).
//! HELD (lead 23:55): the method needs more than four readings. Independent check authors/catalog-1214/K2w/gursw_ref.py. Daily bars of the Norgate corn continuous contract (&ZC), futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::wsfc::sma;

pub const BOOK: &str = "gursw";
pub const ID: &str = "gursw_atr_retrace";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[HELD: more than four unstated readings (R4 #339), each coded and listed; declared adaptation R4 #340, #471: the book's corn example on the Norgate corn continuous contract] The book groups retracement waves of similar size into numbered hierarchies by eye and relabels them as the market unfolds (hindsight), so no complete wave builder is printed; the numeric trading rules are: only retracements of at least one ATR (ATR of the most recent 10 days) count; entry price = 90 percent of the previous reciprocal Symmetry Wave; stops 1.0 / 2.0 / 2.0 ATR and profit targets 1.5 / 2.0 / 4.0 ATR for the three parameter sets; stops are not moved to neutral; two contracts for corn. Readings coded: (1) a wave is a zigzag swing on daily highs and lows confirmed when price reverses by at least ATR(10) (simple mean of the true range) from the running extreme; (2) the trend is up when the last two swing lows and the last two swing highs are both rising (down when both falling), the book's three-part trend rule (closing beyond the previous big retracement) not being coded; (3) the previous reciprocal Symmetry Wave is the previous retracement wave (the last completed counter-trend swing of at least one ATR), whose size R sets a limit order at the running trend extreme minus (plus) 0.9 R, re-set each bar from the bars before it; (4) the order is filled at the limit or at the open when it opens through, lives until the retracement swing it started is confirmed over or the trend breaks, and is cancelled when the running extreme moves; (5) the ATR for the stop and target is taken at the entry order's bar, the exit tests start the bar after the fill, stop before target, gap at the open; (6) the parameter set is a choice (1 default) and the two-contract size is not modelled. Labelled engine conventions, not counted: one position, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gur Symmetry Wave: buy (sell) at 90 percent of the previous retracement wave, ATR stop and target (HELD)", group: "Gur · The Symmetry Wave Trading Method",
        session: 0, dir: "Long/Short", status: Status::NotTestable("HELD (lead 23:55): coded with six labelled readings, more than the four R4 #339 allows (the wave hierarchy is grouped by eye and relabelled in hindsight, the trend test, the reciprocal wave, the order life, the ATR for stop and target, the parameter set); not counted and no result published; see the note and authors/catalog-1214/K2w/gursw_ref.py"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"Only the retracements that are at least one ATR and greater will be used. Retracements that are smaller than one ATR are ignored.\" \"To calculate the ATR the most recent 10 days are used.\"",
            "E|\"Entry price is 90% of the previous reciprocal Symmetry Wave.\"",
            "X|\"Protective stops and profit targets will be as indicated\" (1.0 / 2.0 / 2.0 ATR stops, 1.5 / 2.0 / 4.0 ATR targets); \"Protective stops will not be moved to neutral\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("gursw", "Gur Symmetry Wave", "90 percent of the previous retracement")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "set", label: "Parameter set 1 / 2 / 3 (stop 1 / 2 / 2 ATR, target 1.5 / 2 / 4 ATR)", def: 1., min: 1., max: 3., step: 1. }, ParamDef { key: "frac", label: "Entry at this share of the previous retracement (0.9)", def: 0.9, min: 0.3, max: 1.5, step: 0.05 }, ParamDef { key: "atr", label: "ATR days (10)", def: 10., min: 3., max: 30., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (set, frac, na) = (g("set").round() as usize, g("frac"), g("atr").round() as usize);
    let (sk, tk) = match set { 1 => (1.0, 1.5), 2 => (2.0, 2.0), _ => (2.0, 4.0) };
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let tr: Vec<f64> = (0..n).map(|i| if i == 0 { h[0] - l[0] } else { (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs()) }).collect();
    let atr = sma(&tr, na);
    // zigzag: pivots (bar, price, is_high); running extreme (bar, price) of the leg in progress; dir = +1 leg up in progress, -1 leg down
    let mut piv: Vec<(usize, f64, bool)> = vec![];
    let (mut dir, mut ext_i, mut ext) = (0i8, from, 0f64);
    let (mut lo_i, mut lo, mut hi_i, mut hi) = (from, l[from], from, h[from]);
    struct Pos { d: f64, e: usize, ep: f64, stop: f64, tgt: f64, sig: usize }
    let mut pos: Option<Pos> = None;
    let mut out = vec![];
    for j in from..=to {
        // exits (from the bar after the fill)
        if let Some(q) = pos.as_ref() {
            if j > q.e {
                let hs = (q.d > 0. && l[j] <= q.stop) || (q.d < 0. && h[j] >= q.stop);
                    let hs = hs && !(q.d * (o[j] - q.tgt) >= 0.); // R4 #910
                let ht = (q.d > 0. && h[j] >= q.tgt) || (q.d < 0. && l[j] <= q.tgt);
                if hs { let gap = (q.d > 0. && o[j] <= q.stop) || (q.d < 0. && o[j] >= q.stop); out.push(mk(q.d, q.e, q.ep, "open", j, if gap { o[j] } else { q.stop }, "stop", false, q.sig)); pos = None; }
                else if ht { let gap = (q.d > 0. && o[j] >= q.tgt) || (q.d < 0. && o[j] <= q.tgt); out.push(mk(q.d, q.e, q.ep, "open", j, if gap { o[j] } else { q.tgt }, "target", false, q.sig)); pos = None; }
            }
        }
        // entry order from the state known at the close of bar j-1
        if pos.is_none() && j > from && piv.len() >= 4 && atr[j - 1].is_finite() {
            let m = piv.len();
            let (a, b, cc, dd) = (piv[m - 4], piv[m - 3], piv[m - 2], piv[m - 1]);
            // last two highs and lows
            let (hs, ls): (Vec<f64>, Vec<f64>) = (piv.iter().rev().filter(|q| q.2).take(2).map(|q| q.1).collect(), piv.iter().rev().filter(|q| !q.2).take(2).map(|q| q.1).collect());
            let _ = (a, b);
            let up = hs.len() == 2 && ls.len() == 2 && hs[0] > hs[1] && ls[0] > ls[1];
            let dn = hs.len() == 2 && ls.len() == 2 && hs[0] < hs[1] && ls[0] < ls[1];
            let r = (cc.1 - dd.1).abs();
            // the previous retracement wave is the last completed counter-trend leg (pivot cc -> dd) when the leg in progress runs with the trend
            if up && dd.2 == false && dir > 0 && r > 0. {
                let level = hi - frac * r;
                if l[j] <= level && hi_i < j && j > hi_i { let ep = o[j].min(level); let a_ = atr[j - 1]; pos = Some(Pos { d: 1., e: j, ep, stop: ep - sk * a_, tgt: ep + tk * a_, sig: j - 1 }); }
            } else if dn && dd.2 && dir < 0 && r > 0. {
                let level = lo + frac * r;
                if h[j] >= level && lo_i < j && j > lo_i { let ep = o[j].max(level); let a_ = atr[j - 1]; pos = Some(Pos { d: -1., e: j, ep, stop: ep + sk * a_, tgt: ep - tk * a_, sig: j - 1 }); }
            }
        }
        // zigzag update with bar j
        if !atr[j].is_finite() { if h[j] > hi { hi = h[j]; hi_i = j; } if l[j] < lo { lo = l[j]; lo_i = j; } continue; }
        let th = atr[j];
        if dir == 0 {
            if h[j] > hi { hi = h[j]; hi_i = j; }
            if l[j] < lo { lo = l[j]; lo_i = j; }
            if h[j] - lo >= th && lo_i < j { piv.push((lo_i, lo, false)); dir = 1; ext_i = j; ext = h[j]; hi = h[j]; hi_i = j; }
            else if hi - l[j] >= th && hi_i < j { piv.push((hi_i, hi, true)); dir = -1; ext_i = j; ext = l[j]; lo = l[j]; lo_i = j; }
        } else if dir > 0 {
            if h[j] > hi { hi = h[j]; hi_i = j; ext = hi; ext_i = hi_i; }
            if hi - l[j] >= th && hi_i < j { piv.push((hi_i, hi, true)); dir = -1; lo = l[j]; lo_i = j; }
        } else {
            if l[j] < lo { lo = l[j]; lo_i = j; ext = lo; ext_i = lo_i; }
            if h[j] - lo >= th && lo_i < j { piv.push((lo_i, lo, false)); dir = 1; hi = h[j]; hi_i = j; }
        }
        let _ = (ext, ext_i);
    }
    if let Some(q) = pos { out.push(mk(q.d, q.e, q.ep, "open", to, c[to], "open", true, q.sig)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("gursw_x", &x, 0, 30, &Params::new()).is_none());
    }
}
