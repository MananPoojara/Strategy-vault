//! Jea Yu, "Trading Full Circle" (book id `tfcyu`, catalogue row D000732), Appendix A "Harmonic Patterns" by Suri Duddella (pdf pp.239, 245-247): the daily Bullish / Bearish Gartley.
//! Swing points are 1-bar pivots (p.239); X-A-B-C-D with B at 0.382-0.618 of XA, C at 0.618 of AB, D at 0.618-0.786 of XA or 1.27-1.62 of BC (p.245-246); entry one tick beyond the confirmation
//! bar; stop a few ticks beyond X; first target the level A (p.247). Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/gartley_ref.py. Replaces no existing card (smcv1_patterns is catalogue-only).
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tfcyu";
const ID: &str = "tfcyu_gartley";

const NOTE: &str = "[HELD FOR DATA (REV-1217i, R4 #488a, decision #166): the fixed one-cent tick and three-tick stop need unadjusted US closes; ours are split-adjusted; the card is coded with its reference and is not published until unadjusted closes exist] [Stated rule, audit row D000732 (rules_found, lead 05:56 order, R4 #474); 4 counted unstated choices (R4 #339/#400)] Printed (App. A, pdf p.239, 245-247): swing points are 1-bar pivots (a swing high has a lower high before and after; the printed 'lower-low' for the low swing is a misprint for higher-low); bullish X is the lowest point, A the higher swing high, B a retracement of 0.382-0.618 of XA, C a swing high at 0.618 of AB, D in the potential reversal zone of 0.618-0.786 of XA or 1.27-1.62 of BC; 'Enter a long trade one tick above the high of the confirmation bar (higher-high bar or wide range bar)'; the pattern fails if price closes below X, 'place your trade a few ticks below the low of the X'; 'the first set of targets are the price levels of C and A'; the bearish pattern is the mirror image. Counted readings: (1) the ratio tolerances: the printed bands are used as stated, with C accepted at 0.568-0.668 of AB (0.618 plus or minus 0.05, the book gives no tolerance); (2) the confirmation bar is the first bar within three bars of D that makes a higher high than the bar before without breaking D's low ('wide range bar' is undefined and not used), the buy stop sits one tick (0.01) above its high and works for the next three bars; (3) the stop is three ticks (0.03) below X (above X for shorts) ('a few ticks'); (4) one exit at the level A (the book's first target; the second target 1.27-1.62 of AD is not modelled), stop first when one bar reaches both. Consecutive same-side swing points keep the more extreme; a stop or target fills at the open when the market opens beyond it. The first target 'C' is not used because it can lie below the entry. The Butterfly variant (pp.249-250) is not coded. The author prints one worked example (GE daily, Sep-Nov 2006: long 35.35, stop 34.30, targets 36.48 and 37.50) and no performance table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gartley pattern (daily): enter beyond the confirmation bar after the D point, stop beyond X, exit at A", group: "Yu · Trading Full Circle (App. A)", session: 0, dir: "Long/Short", status: Status::NeedsData("Unadjusted US stock closes (R4 #488a, decision #166): the one-tick entry offset and the 'few ticks' stop are fixed price amounts set for actual US prices; our US closes are split-adjusted"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "F|1-bar swing pivots; bullish X-A-B-C-D: B 0.382-0.618 of XA, C 0.618 of AB, D 0.618-0.786 of XA or 1.27-1.62 of BC (App. A p.245-246); the bearish pattern is the mirror image.",
            "E|\"Enter a long trade one tick above the high of the confirmation bar (higher-high bar or wide range bar)\"; short one tick below the low of the confirmation bar (p.247).",
            "X|\"Place your trade a few ticks below the low of the X\"; the first target is the level A (p.247).",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("tfcyu", "Harmonic patterns", "daily Gartley")) }

pub fn params(_id: &str) -> Option<Vec<crate::connors::ParamDef>> { None }

struct Setup { side: i8, x: f64, d: usize, dp: f64, a: f64 }
struct Pend { side: i8, lvl: f64, k: usize, stop: f64, tgt: f64, x: f64 }

fn bands(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let (xx, a, b, c, d) = (p[0].2, p[1].2, p[2].2, p[3].2, p[4].2);
    let s = side as f64;
    let (xa, ab, bc) = (s * (a - xx), s * (a - b), s * (c - b));
    if xa <= 0. || ab <= 0. || bc <= 0. { return false; }
    let (br, cr) = (ab / xa, bc / ab);
    if !(0.382..=0.618).contains(&br) || !(0.568..=0.668).contains(&cr) { return false; }
    if !(s * (c - a) < 0. && s * (d - xx) > 0. && s * (b - xx) > 0.) { return false; }
    let dret = s * (a - d) / xa; let ext = s * (c - d) / bc;
    (0.618..=0.786).contains(&dret) || (1.27..=1.62).contains(&ext)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    const TICK: f64 = 0.01;
    let n = to + 1; let (o, h, l) = (&x.o[..n], &x.h[..n], &x.l[..n]);
    let mut piv: Vec<(bool, usize, f64)> = Vec::new(); // (is_high, bar, price), alternating
    let (mut setup, mut pend): (Option<Setup>, Option<Pend>) = (None, None);
    let mut pos = 0i8; let mut ent = (0usize, 0.0f64); let (mut stop, mut tgt) = (0.0f64, 0.0f64);
    let mut out: Vec<Trade> = Vec::new();
    let mk = |d: i8, e: (usize, f64), i: usize, px: f64, why: &str, open: bool| Trade { dir: d as f64, legs: vec![Leg { i: e.0, px: e.1, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: i, open, exits: vec![] };
    for i in 1..n {
        if pos != 0 && i > ent.0 {
            if pos > 0 {
                if l[i] <= stop && !(o[i] >= tgt) { out.push(mk(1, ent, i, o[i].min(stop), "stop beyond X", false)); pos = 0; }
                else if h[i] >= tgt { out.push(mk(1, ent, i, o[i].max(tgt), "target A", false)); pos = 0; }
            } else if h[i] >= stop && !(o[i] <= tgt) { out.push(mk(-1, ent, i, o[i].max(stop), "stop beyond X", false)); pos = 0; }
            else if l[i] <= tgt { out.push(mk(-1, ent, i, o[i].min(tgt), "target A", false)); pos = 0; }
        }
        if let Some(q) = &pend {
            let dead = if q.side > 0 { l[i] <= q.x } else { h[i] >= q.x };
            if dead || i > q.k + 3 { pend = None; }
            else {
                let fill = if q.side > 0 { h[i] >= q.lvl } else { l[i] <= q.lvl };
                if fill && pos == 0 && i > from {
                    let px = if q.side > 0 { o[i].max(q.lvl) } else { o[i].min(q.lvl) };
                    pos = q.side; ent = (i, px); stop = q.stop; tgt = q.tgt; pend = None;
                    if (pos > 0 && l[i] <= stop) || (pos < 0 && h[i] >= stop) { out.push(mk(pos, ent, i, stop, "stop beyond X", false)); pos = 0; }
                } else if fill { pend = None; }
            }
        }
        // pivot at bar i-1, confirmed by bar i
        let j = i - 1; let mut newpiv = false;
        if j >= 1 {
            let sh = h[j] > h[j - 1] && h[j] > h[i]; let sl = l[j] < l[j - 1] && l[j] < l[i];
            if sh != sl {
                let (is_h, price) = if sh { (true, h[j]) } else { (false, l[j]) };
                match piv.last_mut() {
                    Some(last) if last.0 == is_h => { if (is_h && price > last.2) || (!is_h && price < last.2) { *last = (is_h, j, price); newpiv = true; } }
                    _ => { piv.push((is_h, j, price)); newpiv = true; }
                }
            }
        }
        if newpiv && piv.len() >= 5 {
            let w = &piv[piv.len() - 5..];
            let side: i8 = if !w[4].0 { 1 } else { -1 };
            let kinds_ok = w.iter().enumerate().all(|(k, q)| q.0 == if side > 0 { k % 2 == 1 } else { k % 2 == 0 });
            if kinds_ok && bands(side, w) { setup = Some(Setup { side, x: w[0].2, d: w[4].1, dp: w[4].2, a: w[1].2 }); }
        }
        if let Some(s) = &setup {
            if i > s.d + 3 || (s.side > 0 && l[i] < s.x) || (s.side < 0 && h[i] > s.x) { setup = None; }
            else {
                let ok = if s.side > 0 { h[i] > h[i - 1] && l[i] >= s.dp } else { l[i] < l[i - 1] && h[i] <= s.dp };
                if ok && i > s.d {
                    let lvl = if s.side > 0 { h[i] + TICK } else { l[i] - TICK };
                    if (s.side > 0 && lvl < s.a) || (s.side < 0 && lvl > s.a) {
                        pend = Some(Pend { side: s.side, lvl, k: i, stop: if s.side > 0 { s.x - 3. * TICK } else { s.x + 3. * TICK }, tgt: s.a, x: s.x });
                    }
                    setup = None;
                }
            }
        }
    }
    if pos != 0 { out.push(mk(pos, ent, to, x.c[to], "open", true)); }
    Some(out)
}
