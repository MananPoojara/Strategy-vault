//! Jerry Stewart, "The Laws of Charts and Men" (registered section 24, The_Laws_of_Charts_and_Men.pdf, 49 pp). Book id `jslcm`.
//! Source: sibling file of the free 158-page edition on the Book Record share (catalogue row D044780); pages 3-17 of that file ("The 3 bar chart pattern that signals price reversal", "Trading rules (reversal moves)", "Order entry after pivot is formed").
//! Reference: authors/conv-1123/K2/jslcm_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jslcm";
const ID: &str = "jslcm_pivot";

const NOTE: &str = "[Counted unstated choices, 7 (R4 #339/#373/#400; an honest count, the earlier 4 packed several readings)] (1) 'Test' = price touches the range of a bar (p.12); the standing limit entry and the take-profit sit on the NEAR edge of the tested range (long: the pivot bar's high, short: the swing-top bar's low; the take-profit of one side is the entry of the other), filled at the open when it gaps through. (2) 'Most recent top / bottom' is the measuring bar of the last opposite pivot (the book's own swing, pivot (1)); a pivot is the 3-bar form: the measuring bar is the lowest low (highest high) of the three bars and the pivot bar closes above its high (below its low). (3) The stop is the far edge of the measuring bar (long: its low) or, for the opposite order, the far edge of the tested swing bar, as a stop order filled at the open when it gaps through; a stop and a target in the same bar count as the stop. (4) The printed 5-bar order window and 3-bar hold (p.6) count bars without inside days, the hold from the entry bar and exits at that close; (5) if both limits are touched on the same bar neither fills; (6) a new pivot replaces the pending orders; (7) a new opposite pivot closes an open trade at the next open (p.8, p.16).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "3-bar pivot reversal: limit entry on the test of the pivot, stop beyond the measuring bar, target the prior swing", group: "Stewart · Laws of Charts and Men", session: 0,
        dir: "Long/Short", status: Status::NotTestable("held by R4 #175: on the Nifty 50 and Bank Nifty daily series the entry bar reaches the stop in more than 5% of trades (limit 5%), so the order of the limit fill, the stop and the target inside a daily bar decides those trades and daily bars cannot settle it"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Once the up swing pivot has been established (the close of the pivot bar is higher than the high of the measuring bar) you have what is called a TRADE SETUP.\" (p.12); \"BUY (LONG) ON TEST OF PIVOT (2) ... SELL (SHORT) ON TEST OF PIVOT (1) ... ONE CANCELS OTHER\" (p.16)",
            "X|\"Stop-loss is beyond the extreme range of the pivot bar you are trading off of.\" (p.6); \"EXIT (STOP LOSS) ON PRINT BELOW MEASURING BAR (B)\" (p.16); \"target ... the most recent top / most recent higher bottom\" (p.8)",
            "X|\"After a pivot has formed, price will reach a with-trend target within 5 trading days. After a pivot is tested ... within 3 trading days (inside days don't count)\" (p.6); \"If a pivot reversal occurs before your target is reached ... exit the trade immediately\" (p.8)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("jslcm", "Stewart 3-bar pivot reversal", "pivot test limit entry, measuring-bar stop, swing target"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "win", label: "Order window after the pivot (bars, printed 5)", def: 5., min: 1., max: 20., step: 1. },
        ParamDef { key: "hold", label: "Maximum hold after the test (bars, printed 3)", def: 3., min: 1., max: 20., step: 1. },
    ])
}

/// One standing pair of limit orders set at the close of the pivot bar.
struct Setup { dir: f64, p: usize, m: usize, a: usize, left: usize }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).max(1.) as usize;
    let (win, hold) = (g("win", 5.), g("hold", 3.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let inside = |k: usize| k > 0 && h[k] <= h[k - 1] && l[k] >= l[k - 1];
    let mut out: Vec<Trade> = Vec::new();
    let (mut last_top, mut last_bot): (Option<usize>, Option<usize>) = (None, None); // measuring bars of the last down / up pivot
    let mut setup: Option<Setup> = None;
    // open trade: dir, entry bar, entry px, stop, target, counted bars left
    let mut pos: Option<(f64, usize, f64, f64, f64, usize)> = None;
    let mut exit_next = false;
    let push = |out: &mut Vec<Trade>, d: f64, e: usize, px: f64, t: usize, f: f64, why: &str, sig: usize, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: f, reason: why.into(), entry_kind: "limit", signal_i: sig, open, exits: vec![] });
    for t in 2..=to {
        // the open: a pivot printed at the last close closes the trade
        if exit_next { if let Some((d, e, px, ..)) = pos.take() { push(&mut out, d, e, px, t, o[t], "opposite pivot", t - 1, false); } exit_next = false; }
        // the day: manage the open trade, then the standing orders
        if let Some((d, e, px, s, tg, left)) = pos {
            let stopped = if d > 0. { l[t] <= s } else { h[t] >= s } && !(d * (o[t] - tg) >= 0.); // R4 #910
            let hit = if d > 0. { h[t] >= tg } else { l[t] <= tg };
            let gap_s = if d > 0. { o[t] <= s } else { o[t] >= s };
            if t > e && stopped { push(&mut out, d, e, px, t, if gap_s { o[t] } else { s }, "stop beyond the measuring bar", t, false); pos = None; }
            else if t > e && hit { let gap_t = if d > 0. { o[t] >= tg } else { o[t] <= tg }; push(&mut out, d, e, px, t, if gap_t { o[t] } else { tg }, "prior swing target", t, false); pos = None; }
            else if t > e && !inside(t) && left <= 1 { push(&mut out, d, e, px, t, c[t], "time limit", t, false); pos = None; }
            else if t > e && !inside(t) { pos = Some((d, e, px, s, tg, left - 1)); }
        } else if let Some(sp) = &mut setup {
            if t > sp.p {
                // orders: (long limit, short limit) levels
                let (lim_l, lim_s, st_l, st_s, tg_l, tg_s);
                if sp.dir > 0. { // up pivot: M = swing low, A = swing top
                    lim_l = h[sp.p]; st_l = l[sp.m]; tg_l = l[sp.a];
                    lim_s = l[sp.a]; st_s = h[sp.a]; tg_s = h[sp.p];
                } else { // down pivot: M = swing high, A = swing bottom
                    lim_s = l[sp.p]; st_s = h[sp.m]; tg_s = h[sp.a];
                    lim_l = h[sp.a]; st_l = l[sp.a]; tg_l = l[sp.p];
                }
                let (touch_l, touch_s) = (l[t] <= lim_l, h[t] >= lim_s); // a test: price touches the level inside the bar
                let ok_l = tg_l > lim_l && st_l < lim_l;
                let ok_s = tg_s < lim_s && st_s > lim_s;
                {
                    let (fl, fs) = (touch_l && ok_l, touch_s && ok_s);
                    if fl != fs {
                        let (d, lim, s, tg) = if fl { (1., lim_l, st_l, tg_l) } else { (-1., lim_s, st_s, tg_s) };
                        let px = if d > 0. { o[t].min(lim) } else { o[t].max(lim) };
                        let (stopped, hit) = if d > 0. { (l[t] <= s, h[t] >= tg) } else { (h[t] >= s, l[t] <= tg) };
                        if t >= from {
                            if stopped { push(&mut out, d, t, px, t, s, "stop beyond the measuring bar", t, false); }
                            else if hit { push(&mut out, d, t, px, t, tg, "prior swing target", t, false); }
                            else { pos = Some((d, t, px, s, tg, hold)); }
                        }
                        setup = None;
                    }
                }
            }
        }
        if let Some(sp) = &mut setup { if t > sp.p && !inside(t) { sp.left = sp.left.saturating_sub(1); if sp.left == 0 { setup = None; } } }
        // the close: is a pivot printed?
        let (m, pv) = (t - 1, t);
        if l[m] <= l[m - 1] && l[m] <= l[pv] && c[pv] > h[m] { // up pivot
            if let Some(a) = last_top {
                if pos.map_or(false, |q| q.0 < 0.) { exit_next = true; }
                if pos.is_none() || exit_next { setup = Some(Setup { dir: 1., p: pv, m, a, left: win }); }
            }
            last_bot = Some(m);
        } else if h[m] >= h[m - 1] && h[m] >= h[pv] && c[pv] < l[m] { // down pivot
            if let Some(a) = last_bot {
                if pos.map_or(false, |q| q.0 > 0.) { exit_next = true; }
                if pos.is_none() || exit_next { setup = Some(Setup { dir: -1., p: pv, m, a, left: win }); }
            }
            last_top = Some(m);
        }
    }
    if let Some((d, e, px, ..)) = pos { push(&mut out, d, e, px, to, c[to], "open", e, true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1e6) }).collect()
    }
    #[test]
    fn jslcm_long_on_test_of_pivot_to_prior_swing() {
        // bar 1 is the swing top (A), bar 4 the swing low (M), bar 5 the up pivot (close 10.5 above M's high 9); bar 6 tests the pivot bar (low 10.5 <= 11), bar 7 reaches A's low 13
        let r = rows(&[(10., 11., 10., 10.5), (14., 15., 13., 14.5), (11., 12., 9., 10.), (9., 10., 8., 8.5), (8.5, 9., 7., 8.), (8.5, 11., 8., 10.5), (10.8, 12., 10.5, 11.5), (12., 13.5, 11.5, 13.2)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1., 6, 10.8, 7, 13.));
        assert_eq!(t[0].reason, "prior swing target");
    }
}
