//! Jea Yu, "Trading Full Circle" (book id `tfcyu`, catalogue row D000732), Appendix A "Harmonic Patterns" by Suri Duddella (pdf pp.239, 245-247): the daily Bullish / Bearish Gartley.
//! Swing points are 1-bar pivots (p.239); X-A-B-C-D with B at 0.382-0.618 of XA, C at 0.618 of AB, D at 0.618-0.786 of XA or 1.27-1.62 of BC (p.245-246); entry one tick beyond the confirmation
//! bar; stop a few ticks beyond X; first target the level A (p.247). R4 #1260 (29 Dec 2026): SPY and indexes with the market tick; AB=CD, ABC and Butterfly added. Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/gartley_ref.py. Replaces no existing card (smcv1_patterns is catalogue-only).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tfcyu";
const ID: &str = "tfcyu_gartley";
const GAP: &str = "tfcyu_gap_overnight";
const GAP_NOTE: &str = "[3 counted unstated choices (R4 #1260); UNVERIFIED, no printed trade list or statistic] Printed (Yu, D001140 pdf p.61-62, 96-97): when a stock closes at or just short of its intraday high on volume, hold it overnight for the gap and sell the next morning. The day is a gain day (the page sizes the risk as a 50 percent retracement of the day's gain; that is a loss to bear, not a stop, so no stop is added). Choices: (1) just short = the close within 10 percent of the day's range from the high; (2) on volume = above the average of the 20 days before; (3) next morning = the next open. jenkbr_close_high is another rule (it needs a 20-day breakout on a double range, no volume). One stock at a time, daily bars, no costs. Run on a single stock, not as a scan.";

const COMMON: &str = "Appendix A (Duddella, pdf p.239-252). Printed: swing points are 1-bar pivots (a swing high has a lower high before and after, a swing low a higher low; the printed words 'lower-low' for the low swing are read as a misprint). Consecutive pivots of one side keep the more extreme. Bearish = the mirror image. Run on SPY and indexes with the tick of the market (0.01, NSE 0.05); US stocks are refused because the tick offsets are fixed amounts and our stock closes are split-adjusted (R4 #166, #488a, #1260). A stop or target fills at the open when the market opens beyond it; the stop is taken first when one bar reaches both. No performance table is printed. UNVERIFIED.";

const NOTES: [(&str, &str); 4] = [
    (ID, "Gartley: B 0.382-0.618 of XA, C at 0.618 of AB, D 0.618-0.786 of XA or 1.27-1.62 of BC (p.245-246); entry one tick beyond the confirmation bar, stop a few ticks beyond X, first target A (p.247). Counted choices: (1) C accepted at 0.568-0.668 of AB; (2) the confirmation bar is the first bar within three bars of D making a higher high without breaking D, its order works three bars; (3) 'a few ticks' = three; (4) one exit, at A (the second target is not modelled). Option d=1: D at the 0.786-0.886 of XA that p.246 calls usual."),
    ("tfcyu_butterfly", "Butterfly (p.249-252, Figure A.10): B 0.786-0.886 of XA, BC 0.382-0.886 of AB, D beyond X at 1.27 of XA, CD at least AB and at least 1.618 of BC; entry one tick beyond the confirmation bar, stop below the lowest point of the pattern, target 100 percent of AD (the level A). Counted choices: (1) D accepted from 1.27 to 1.618 of XA from A (the page's second reversal zone); (2) confirmation bar as on the Gartley card; (3) stop three ticks beyond D; (4) one target, A."),
    ("tfcyu_abc", "ABC (p.244-245): after point C (BC 0.382-0.886 of AB, Figure A.4) price above the two-bar high = long, stop below C, targets 0.62 and 1.0 of AB from C. Counted choices: (1) the retracement range is the one of Figure A.4; (2) the order works for three bars or until a newer ABC forms, one tick above the highest high of the two bars before; (3) stop three ticks beyond C; (4) one target, 0.62 of AB; option tgt=1: the 1.0 AB target."),
    ("tfcyu_abcd", "AB=CD (p.242-243, Figure A.4): BC 0.382-0.886 of AB, BD 1.232-2.618 of BC, CD equal to AB, trade entered at D against the last leg. Entry rule printed, exit not printed for this pattern. Counted choices: (1) CD equal to AB within 0.95-1.05; (2) entry at the close of the bar that confirms the D pivot; (3) stop three ticks beyond D (the chapter puts every stop beyond the pattern); (4) target the level C (the chapter's first target for its patterns)."),
];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules| {
        let notes: &'static str = Box::leak(format!("{} {COMMON}", NOTES.iter().find(|n| n.0 == id).unwrap().1).into_boxed_str());
        StrategyDef { id, name, group: "Yu · Trading Full Circle (App. A)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes, claim: None, rules }
    };
    vec![
        d(ID, "Gartley pattern (daily): enter beyond the confirmation bar after the D point, stop beyond X, exit at A", &[
            "F|1-bar swing pivots; bullish X-A-B-C-D: B 0.382-0.618 of XA, C 0.618 of AB, D 0.618-0.786 of XA or 1.27-1.62 of BC (App. A p.245-246); the bearish pattern is the mirror image.",
            "E|\"Enter a long trade one tick above the high of the confirmation bar (higher-high bar or wide range bar)\"; short one tick below the low of the confirmation bar (p.247).",
            "X|\"Place your trade a few ticks below the low of the X\"; the first target is the level A (p.247).",
        ]),
        d("tfcyu_butterfly", "Butterfly pattern (daily): D beyond X, enter beyond the confirmation bar, exit at A", &[
            "F|B 0.786-0.886 of XA, BC 0.382-0.886 of AB, XD 1.27 XA, CD at least AB and at least 1.618 of BC (p.249-250).",
            "E|\"Enter a long trade one tick above the high of the confirmation bar (higher-high bar or wide range bar)\" (p.250).",
            "X|\"place a stop a few ticks below the lowest of the pattern\"; \"Targets are set at 100% of AD and 162% of XA from D levels\" (p.250).",
        ]),
        d("tfcyu_abc", "ABC pattern (daily): after C, enter beyond the two-bar high, stop below C, target 0.62 of AB", &[
            "F|A, B, C pivots; BC 0.382 to 0.886 of AB (Figure A.4, p.243).",
            "E|\"After the completion of the C pivot ... price traded above a two-bar high to signal a reversal\" (p.245).",
            "X|\"A stop was placed at $46.5. The first target is placed at 0.62 AB level ($53), and second target was placed at $58\" (p.245).",
        ]),
        d("tfcyu_abcd", "AB=CD pattern (daily): enter at D against the last leg", &[
            "F|AC 0.382 to 0.886 AB, BD 1.232 to 2.618 BC, CD = AB (Figure A.4, p.243).",
            "E|\"The trades are entered after the completion of the D level in the countertrend direction of the last leg of the pattern\" (p.243).",
            "X|No exit is printed for this pattern: stop beyond D and target C are labelled readings.",
        ]),
        StrategyDef { id: GAP, name: "Gap play: buy a close at the day's high on volume, sell the next open", group: "Yu · Trading Full Circle (gap plays)", session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, notes: GAP_NOTE, claim: None, rules: &[
            "E|\"When a stock closes at or just short of its intraday high on volume, then we consider it a potential gap play\" (D001140 pdf p.61): buy at that close.",
            "X|Sell the next morning, at the next open (p.61-62).",
        ] },
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == GAP { return Some((GAP, "Gap play", "daily overnight")); } NOTES.iter().find(|n| n.0 == id).map(|n| match n.0 { "tfcyu_butterfly" => (n.0, "Butterfly pattern", "daily"), "tfcyu_abc" => (n.0, "ABC pattern", "daily"), "tfcyu_abcd" => (n.0, "AB=CD pattern", "daily"), _ => ("tfcyu", "Harmonic patterns", "daily Gartley") }) }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        GAP => Some(vec![ParamDef { key: "near", label: "Close within this share of the day's range from the high", def: 0.1, min: 0., max: 0.3, step: 0.01 }, ParamDef { key: "vol", label: "Volume above this multiple of the 20-day average", def: 1., min: 0., max: 5., step: 0.25 }]),
        ID => Some(vec![ParamDef { key: "d", label: "1 = D at 0.786-0.886 of XA (p.246 'usually')", def: 0., min: 0., max: 1., step: 1. }]),
        "tfcyu_abc" => Some(vec![ParamDef { key: "tgt", label: "1 = target 1.0 of AB instead of 0.62 (p.245)", def: 0., min: 0., max: 1., step: 1. }]),
        _ => None,
    }
}

fn gap_overnight(x: &Ctx, from: usize, to: usize, near: f64, vol: f64) -> Vec<Trade> {
    let mut out = Vec::new();
    for i in from.max(20)..=to {
        let (h, l, c) = (x.h[i], x.l[i], x.c[i]);
        if !(h > l && h - c <= near * (h - l) + 1e-9 && c > x.c[i - 1]) { continue; }
        let Some(v) = x.r[i].volume else { continue };
        let Some(sum) = (i - 20..i).map(|k| x.r[k].volume).sum::<Option<f64>>() else { continue };
        if !(v > vol * sum / 20.) { continue; }
        let open = i == to;
        let (exit_i, exit_px) = if open { (to, x.c[to]) } else { (i + 1, x.o[i + 1]) };
        out.push(Trade { dir: 1., legs: vec![Leg { i, px: c, w: 1. }], exit_i, exit_px, reason: if open { "open" } else { "next open" }.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
    }
    out
}

struct Setup { side: i8, x: f64, d: usize, dp: f64, a: f64 }
// x = level beyond which the waiting order is void
struct Pend { side: i8, lvl: f64, k: usize, stop: f64, tgt: f64, x: f64 }

fn bands(side: i8, p: &[(bool, usize, f64)], usual_d: bool) -> bool {
    let (xx, a, b, c, d) = (p[0].2, p[1].2, p[2].2, p[3].2, p[4].2);
    let s = side as f64;
    let (xa, ab, bc) = (s * (a - xx), s * (a - b), s * (c - b));
    if xa <= 0. || ab <= 0. || bc <= 0. { return false; }
    let (br, cr) = (ab / xa, bc / ab);
    if !(0.382..=0.618).contains(&br) || !(0.568..=0.668).contains(&cr) { return false; }
    if !(s * (c - a) < 0. && s * (d - xx) > 0. && s * (b - xx) > 0.) { return false; }
    let dret = s * (a - d) / xa; let ext = s * (c - d) / bc;
    if usual_d { return (0.786..=0.886).contains(&dret); }
    (0.618..=0.786).contains(&dret) || (1.27..=1.62).contains(&ext)
}

fn butterfly(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let (xx, a, b, c, d) = (p[0].2, p[1].2, p[2].2, p[3].2, p[4].2);
    let s = side as f64;
    let (xa, ab, bc, cd) = (s * (a - xx), s * (a - b), s * (c - b), s * (c - d));
    if xa <= 0. || ab <= 0. || bc <= 0. || cd <= 0. { return false; }
    (0.786..=0.886).contains(&(ab / xa)) && (0.382..=0.886).contains(&(bc / ab)) && (1.27..=1.618).contains(&(s * (a - d) / xa)) && cd >= ab && cd / bc >= 1.618
}

/// A, B, C for the long side: A low, B high, C a higher low (mirror for short).
fn abc(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let s = side as f64;
    let (ab, bc) = (s * (p[1].2 - p[0].2), s * (p[1].2 - p[2].2));
    ab > 0. && (0.382..=0.886).contains(&(bc / ab))
}

/// A, B, C, D for the long side: A high, B low, C a lower high, D below B.
fn abcd(side: i8, p: &[(bool, usize, f64)]) -> bool {
    let s = side as f64;
    let (ab, bc, cd) = (s * (p[0].2 - p[1].2), s * (p[2].2 - p[1].2), s * (p[2].2 - p[3].2));
    ab > 0. && bc > 0. && cd > 0. && (0.382..=0.886).contains(&(bc / ab)) && (1.232..=2.618).contains(&(cd / bc)) && (0.95..=1.05).contains(&(cd / ab))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id == GAP { return Some(gap_overnight(x, from, to, p.get("near").copied().unwrap_or(0.1), p.get("vol").copied().unwrap_or(1.))); }
    if !NOTES.iter().any(|n| n.0 == id) { return None; }
    let tick: f64 = if x.r[0].ticker.starts_with("NIFTY") { 0.05 } else { 0.01 };
    let flag = |k: &str| p.get(k).copied().unwrap_or(0.) >= 0.5;
    let (usual_d, far) = (flag("d"), flag("tgt"));
    let (bfly, is_abc, is_abcd) = (id == "tfcyu_butterfly", id == "tfcyu_abc", id == "tfcyu_abcd");
    let points = if is_abc { 3 } else if is_abcd { 4 } else { 5 };
    let mut arm: Option<(i8, f64, f64, usize)> = None; // ABC: side, C, target, C's confirming bar
    let why_stop = if is_abc { "stop beyond C" } else if is_abcd || bfly { "stop beyond D" } else { "stop beyond X" };
    let why_tgt = if is_abc { "target (AB projection)" } else if is_abcd { "target C" } else { "target A" };
    let n = to + 1; let (o, h, l) = (&x.o[..n], &x.h[..n], &x.l[..n]);
    let mut piv: Vec<(bool, usize, f64)> = Vec::new(); // (is_high, bar, price), alternating
    let (mut setup, mut pend): (Option<Setup>, Option<Pend>) = (None, None);
    let mut pos = 0i8; let mut ent = (0usize, 0.0f64); let (mut stop, mut tgt) = (0.0f64, 0.0f64);
    let mut out: Vec<Trade> = Vec::new();
    let kind: &str = if is_abcd { "close" } else { "stop" };
    let mk = |d: i8, e: (usize, f64), i: usize, px: f64, why: &str, open: bool| Trade { dir: d as f64, legs: vec![Leg { i: e.0, px: e.1, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: kind, signal_i: i, open, exits: vec![] };
    for i in 1..n {
        if pos != 0 && i > ent.0 {
            if pos > 0 {
                if l[i] <= stop && !(o[i] >= tgt) { out.push(mk(1, ent, i, o[i].min(stop), why_stop, false)); pos = 0; }
                else if h[i] >= tgt { out.push(mk(1, ent, i, o[i].max(tgt), why_tgt, false)); pos = 0; }
            } else if h[i] >= stop && !(o[i] <= tgt) { out.push(mk(-1, ent, i, o[i].max(stop), why_stop, false)); pos = 0; }
            else if l[i] <= tgt { out.push(mk(-1, ent, i, o[i].min(tgt), why_tgt, false)); pos = 0; }
        }
        if let Some((side, c, tgt_lvl, k)) = arm {
            // ABC: the level is the two-bar high (low) before this bar
            let dead = i > k + 3 || (side > 0 && l[i - 1] < c) || (side < 0 && h[i - 1] > c);
            if dead { arm = None; pend = None; }
            else if i > k {
                let lvl = if side > 0 { h[i - 1].max(h[i - 2]) + tick } else { l[i - 1].min(l[i - 2]) - tick };
                pend = ((side as f64) * (tgt_lvl - lvl) > 0.).then(|| Pend { side, lvl, k, stop: c - side as f64 * 3. * tick, tgt: tgt_lvl, x: c });
                // the same bar breaking C voids an unfilled order only after the fill test below
            }
        }
        if let Some(q) = &pend {
            let fill = if q.side > 0 { h[i] >= q.lvl } else { l[i] <= q.lvl };
            // a bar that reaches the entry and also breaks the level fills (stop checked below); only an open beyond it cancels first
            let dead = if q.side > 0 { l[i] <= q.x && (!fill || o[i] <= q.x) } else { h[i] >= q.x && (!fill || o[i] >= q.x) };
            if dead || i > q.k + 3 { pend = None; }
            else {
                if fill && pos == 0 && i > from {
                    arm = None;
                    let px = if q.side > 0 { o[i].max(q.lvl) } else { o[i].min(q.lvl) };
                    pos = q.side; ent = (i, px); stop = q.stop; tgt = q.tgt; pend = None;
                    if (pos > 0 && l[i] <= stop) || (pos < 0 && h[i] >= stop) { out.push(mk(pos, ent, i, stop, why_stop, false)); pos = 0; }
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
        if newpiv && piv.len() >= points {
            // pivots alternate, so the last one gives the side: a low (D, or C of ABC) is the long side
            let w = &piv[piv.len() - points..];
            let side: i8 = if !w[points - 1].0 { 1 } else { -1 };
            if is_abc {
                if abc(side, w) { let tgt_lvl = w[2].2 + side as f64 * if far { 1.0 } else { 0.618 } * (w[1].2 - w[0].2).abs(); arm = Some((side, w[2].2, tgt_lvl, i)); pend = None; }
            } else if is_abcd {
                if abcd(side, w) && pos == 0 && i > from && (side as f64) * (w[2].2 - x.c[i]) > 0. && (side as f64) * (x.c[i] - w[3].2) > 0. {
                    pos = side; ent = (i, x.c[i]); stop = w[3].2 - side as f64 * 3. * tick; tgt = w[2].2;
                }
            } else if if bfly { butterfly(side, w) } else { bands(side, w, usual_d) } {
                setup = Some(Setup { side, x: if bfly { w[4].2 } else { w[0].2 }, d: w[4].1, dp: w[4].2, a: w[1].2 });
            }
        }
        if let Some(s) = &setup {
            if i > s.d + 3 || (s.side > 0 && l[i] < s.x) || (s.side < 0 && h[i] > s.x) { setup = None; }
            else {
                let ok = if s.side > 0 { h[i] > h[i - 1] && l[i] >= s.dp } else { l[i] < l[i - 1] && h[i] <= s.dp };
                if ok && i > s.d {
                    let lvl = if s.side > 0 { h[i] + tick } else { l[i] - tick };
                    if (s.side > 0 && lvl < s.a) || (s.side < 0 && lvl > s.a) {
                        pend = Some(Pend { side: s.side, lvl, k: i, stop: if s.side > 0 { s.x - 3. * tick } else { s.x + 3. * tick }, tgt: s.a, x: s.x });
                    }
                    setup = None;
                }
            }
        }
    }
    if pos != 0 { out.push(mk(pos, ent, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gap_overnight_buys_a_high_close_on_volume_and_sells_the_next_open() {
        let bar = |k: usize, o: f64, h: f64, l: f64, c: f64, v: f64| crate::Row { ticker: "AAA".into(), date: format!("2020-01-{:02}", k + 1), open: o, high: h, low: l, close: c, volume: Some(v) };
        let mut r: Vec<crate::Row> = (0..20).map(|k| bar(k, 10., 10.5, 9.5, 10., 100.)).collect();
        r.push(bar(20, 10., 11., 10., 10.9, 101.)); // 10 percent short of the high, volume above 100
        r.push(bar(21, 11.2, 12., 11., 11.99, 100.)); // volume not above the average: no entry
        r.push(bar(22, 12., 13., 12., 12.8, 500.)); // 20 percent short: no entry
        let t = gap_overnight(&Ctx::new(&r, &r, &[]), 0, 22, 0.1, 1.);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].open), (20, 10.9, 21, 11.2, false));
    }
}
