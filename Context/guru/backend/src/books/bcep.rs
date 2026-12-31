//! Thomas Bulkowski, "Encyclopedia of Chart Patterns" (Wiley 1st ed. 2000 = catalogue row D012490; 2nd ed. 2005 = D010777; book id `bcep`), ch.30 Island Reversals
//! (2nd ed. PDF pp.487-502, glossary pp.1005-1014): audit reports audit-reads/reports/D010777.md and D012490.md. Daily bars of US stocks. Lane K5 (19 Dec 2026, TA category).
//! Four counted choices (R4 #1152): unverified. Both editions print the same rule (#375: one card, two source books).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bcep";
const ID: &str = "bcep_island";

const NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (2nd ed. pp.487-490, 499-500; glossary pp.1010, 1014): a gap and later an opposite gap at the same price level leave an island; prices lead up to the left gap of a top and down to the left gap of a bottom; the gaps lie within 0.13 of one another and are at least 0.25; one-day islands are left out; there is no limit on the length; the breakout is the day of the second gap; the target is one formation height beyond the island. Island tops are sold short, bottoms bought. Choices: (1) the dollar amounts 0.25 and 0.13 are scaled to 0.5 and 0.26 percent of price; (2) the trend into the left gap is judged by the close before the gap against the close 20 bars earlier; (3) the book gives no exit if the target is missed, so a stop sits at the far end of the island; (4) the fill is the close of the second-gap day, the first moment the gap is known. No bar of the island may trade back across the left gap. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bulkowski island reversal: trade the day of the second gap, measure-rule target, stop at the island end", group: "Bulkowski · Encyclopedia of Chart Patterns", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"All islands have price gaps within 0.13 of one another and are at least 0.25 or larger\"; one-day reversals are not counted (2nd ed. p.490)",
            "E|\"The breakout occurs the day price makes a second gap\": sell short an island top, buy an island bottom (pp.489-490, 499)",
            "X|measure rule: highest high (island bottom) plus, or lowest low (island top) minus, the formation height from the highest high to the lowest low (Table 30.8, glossary pp.1010, 1014)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bcep_island", "Bulkowski island reversal", "gaps 0.5 percent, within 0.26 percent, trend into the left gap over 20 bars")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "target", label: "0 = island height (book bcep), 1 = back to the start of the move into the island (Dow Theory & charting course p.273; move = the 20 bars before the island, our choice)", def: 0., min: 0., max: 1., step: 1. }, ParamDef { key: "vol", label: "1 = the second gap needs more volume than the day before (Wirrick, High Octane Trading p.254-255)", def: 0., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (size, near) = (0.005, 0.0026);
    let retrace = p.get("target").is_some_and(|v| *v >= 0.5);
    let vol = p.get("vol").is_some_and(|v| *v >= 0.5);
    let mut pos: Option<(f64, usize, f64, f64, f64, usize)> = None; // dir, entry bar, fill, stop, target, signal bar
    let mut out: Vec<Trade> = Vec::new();
    let mk = |d: f64, e: usize, epx: f64, a: usize, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "close", signal_i: a, open, exits: vec![] };
    for t in from.max(3)..=to {
        if pos.is_none() && (!vol || matches!((x.r[t].volume, x.r[t - 1].volume), (Some(a), Some(b)) if a > b)) {
            // second gap on bar t: down after a gap up (top) or up after a gap down (bottom); the left gap on bar a, island = bars a..t-1 (at least two)
            for d in [-1.0f64, 1.0] {
                let right = if d < 0. { x.l[t - 1] - x.h[t] } else { x.l[t] - x.h[t - 1] }; // gap size
                let (rlo, rhi) = if d < 0. { (x.h[t], x.l[t - 1]) } else { (x.h[t - 1], x.l[t]) };
                if right < size * x.c[t - 1] { continue; }
                let mut edge = if d < 0. { f64::MAX } else { f64::MIN }; // the island bar nearest the outside
                let mut scanned = t;
                for a in (from.max(21)..=t - 2).rev() {
                    while scanned > a { scanned -= 1; edge = if d < 0. { edge.min(x.l[scanned]) } else { edge.max(x.h[scanned]) }; }
                    let (llo, lhi) = if d < 0. { (x.h[a - 1], x.l[a]) } else { (x.h[a], x.l[a - 1]) }; // top: left gap up; bottom: left gap down
                    let left = lhi - llo;
                    if left < size * llo || (if d < 0. { edge <= llo } else { edge >= lhi }) { continue; }
                    if (x.c[a - 1] - x.c[a - 21]) * d >= 0. { continue; } // top: rising into the left gap; bottom: falling
                    let gap = (llo.max(rlo) - lhi.min(rhi)).max(0.);
                    if gap > near * llo { continue; }
                    let (hh, ll) = ((a..t).map(|k| x.h[k]).fold(f64::MIN, f64::max), (a..t).map(|k| x.l[k]).fold(f64::MAX, f64::min));
                    let height = hh - ll;
                    let (fill, stop, tgt) = if d < 0. { (x.c[t], hh, ll - height) } else { (x.c[t], ll, hh + height) };
                    // retrace: the extreme of the 20 bars before the left gap; no trade when the close is already past it
                    let tgt = if !retrace { tgt } else if d < 0. { x.l[a.saturating_sub(20)..a].iter().copied().fold(f64::MAX, f64::min) } else { x.h[a.saturating_sub(20)..a].iter().copied().fold(f64::MIN, f64::max) };
                    if retrace && (tgt - fill) * d <= 0. { break; } // the island is the default's; no room = no trade
                    pos = Some((d, t, fill, stop, tgt, a));
                    break;
                }
                if pos.is_some() { break; }
            }
        }
        if let Some((d, e, fill, stop, tgt, a)) = pos.filter(|p| p.1 < t) {
            let hit = if d < 0. {
                if x.o[t] >= stop { Some((x.o[t], "stop")) } else if x.o[t] <= tgt { Some((x.o[t], "target")) } else if x.h[t] >= stop { Some((stop, "stop")) }
                else if x.l[t] <= tgt { Some((tgt, "target")) } else { None }
            } else {
                if x.o[t] <= stop { Some((x.o[t], "stop")) } else if x.o[t] >= tgt { Some((x.o[t], "target")) } else if x.l[t] <= stop { Some((stop, "stop")) }
                else if x.h[t] >= tgt { Some((tgt, "target")) } else { None }
            };
            if let Some((px, why)) = hit { out.push(mk(d, e, fill, a, t, px, why, false)); pos = None; }
        }
    }
    if let Some((d, e, fill, _, _, a)) = pos { out.push(mk(d, e, fill, a, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn an_island_top_is_sold_on_the_second_gap_and_the_measure_target_covers() {
        // rise to 20, gap up to 22 (bar 30), island at 22..23, gap down below 20.5 (bar 34 high 20.3), then a fall past 20 - 3.5
        let mut b: Vec<(f64, f64, f64, f64)> = (0..30).map(|i| { let v = 17. + 0.1 * i as f64; (v, v + 0.2, v - 0.2, v) }).collect();
        for _ in 0..4 { b.push((22.5, 23., 22., 22.5)); }
        b.push((20.2, 20.3, 19.6, 20.0));                                     // bar 34: high below the 22 low of the island = gap down
        for i in 1..=8 { let v = 20. - 1.0 * i as f64; b.push((v + 0.5, v + 0.6, v - 0.6, v)); }
        let r: Vec<Row> = b.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v.0, high: v.1, low: v.2, close: v.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.dir, t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
        assert!(t[0].dir < 0. && t[0].legs[0].i == 34 && t[0].reason == "target");
        // retracement target = the 17.8 low of the rise into the island (height target here is 21, already passed at entry)
        let near = run(ID, &x, 0, r.len() - 1, &Params::from([("target".to_string(), 1.)])).unwrap();
        assert!(near[0].reason == "target" && (near[0].exit_px - 17.8).abs() < 1e-9, "{} {}", near[0].exit_px, near[0].reason);
        // a second matching left gap further back must not be tried when the nearer island has no room
        let mut two: Vec<(f64, f64, f64, f64)> = (0..26).map(|i| { let v = 7.5 + 0.1 * i as f64; (v, v + 0.2, v - 0.2, v) }).collect();
        two.extend((0..4).map(|i| { let v = 22.3 + 0.1 * i as f64; (v, v + 0.2, v - 0.2, v) })); // bar 26: a far left gap with room below
        // overlapping steps down (no gap), then 20 flat bars so the far gap's own 20 bars stay out of the nearer one's
        two.extend([(22., 22.6, 21.2, 21.4), (21.4, 21.6, 20.2, 20.4), (20.4, 20.6, 19.2, 19.4)]);
        two.extend((0..20).map(|i| { let v = 19. + 0.03 * i as f64; (v, v + 0.5, v - 0.2, v) }));
        for _ in 0..3 { two.push((22.5, 23., 22., 22.5)); }                   // the nearer left gap
        two.push((17., 17.5, 16.5, 17.));                                     // second gap, close under the 18.8 low
        let r: Vec<Row> = two.iter().enumerate().map(|(i, v)| Row { ticker: r[0].ticker.clone(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v.0, high: v.1, low: v.2, close: v.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::from([("target".to_string(), 1.)])).unwrap();
        assert!(t.is_empty(), "{:?}", t.iter().map(|t| (t.signal_i, t.legs[0].i, t.exit_px)).collect::<Vec<_>>());
    }
}
