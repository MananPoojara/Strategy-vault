//! Thomas Bulkowski, "Encyclopedia of Chart Patterns" (Wiley 1st ed. 2000 = catalogue row D012490; 2nd ed. 2005 = D010777; book id `bcep`), ch.30 Island Reversals
//! (2nd ed. PDF pp.487-502, glossary pp.1005-1014): audit reports audit-reads/reports/D010777.md and D012490.md. Daily bars of US stocks. Lane K5 (19 Dec 2026, TA category).
//! WITHHELD: six counted readings (R4 #484), no figures published. Both editions print the same rule (#375: one card, two source books).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bcep";
const ID: &str = "bcep_island";

const NOTE: &str = "[Declared adaptation (R4 #340/#364); WITHHELD, six counted readings > 4 (R4 #484), no figures] Printed (2nd ed. pp.487-490, 499-500; glossary pp.1010, 1014): an island reversal is a gap, then later an opposite gap at the same price level, leaving an island; \"all islands have price gaps within 0.13 of one another and are at least 0.25 or larger\"; one-day reversals are not counted; the breakout is the day price makes the second gap; the measure rule: \"Compute the formation height by subtracting the lowest low from the highest high in the formation. Add the difference to the highest high for island bottoms, and subtract the difference from the lowest low for island tops.\" Tops are sold short, bottoms bought. Counted readings: (1) the dollar amounts 0.25 and 0.13 are scaled to 0.5% and 0.26% of the left-gap price (one scaling, the book's stocks averaged about $50); (2) the island may span at most 60 bars (the book sets no limit and advises about three months); (3) the second gap is known only when the second-gap day closes (its high must stay below the previous low), so the fill is that day's close and the stop and target are first checked the next day; (4) the book prints no stop or time exit, so the exit is the measure-rule target or a stop at the far end of the island (highest high for a top, lowest low for a bottom); (5) the prior trend into the left gap is not coded (not objective); (6) the formation height is taken from the left-gap bar to the bar before the second-gap day, and \"within 0.13\" is the distance between the two gap zones (overlap counts as zero). The book's own 62% / 69% price-target rates are for its 1991-1996 sample and are not reproduced. The held universe is the current S&P 500 (survivorship, #239).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bulkowski island reversal: trade the day of the second gap, measure-rule target, stop at the island end", group: "Bulkowski · Encyclopedia of Chart Patterns", session: 0,
        dir: "Long/Short", status: Status::NotTestable("withheld: six counted readings (R4 #484), no figures"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"All islands have price gaps within 0.13 of one another and are at least 0.25 or larger\"; one-day reversals are not counted (2nd ed. p.490)",
            "E|\"The breakout occurs the day price makes a second gap\": sell short an island top, buy an island bottom (pp.489-490, 499)",
            "X|measure rule: highest high (island bottom) plus, or lowest low (island top) minus, the formation height from the highest high to the lowest low (Table 30.8, glossary pp.1010, 1014)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bcep_island", "Bulkowski island reversal", "gaps 0.5 percent, within 0.26 percent, at most 60 bars")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "target", label: "0 = island height (book bcep), 1 = back to the start of the move into the island (Dow Theory & charting course p.273; move = the 20 bars before the island, our choice)", def: 0., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (size, near, maxlen) = (0.005, 0.0026, 60usize);
    let retrace = p.get("target").is_some_and(|v| *v >= 0.5);
    let mut pos: Option<(f64, usize, f64, f64, f64, usize)> = None; // dir, entry bar, fill, stop, target, signal bar
    let mut out: Vec<Trade> = Vec::new();
    let mk = |d: f64, e: usize, epx: f64, a: usize, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "close", signal_i: a, open, exits: vec![] };
    for t in from.max(3)..=to {
        if pos.is_none() {
            // second gap on bar t: down after a gap up (top) or up after a gap down (bottom); the left gap on bar a, island = bars a..t-1 (at least two)
            for d in [-1.0f64, 1.0] {
                let right = if d < 0. { x.l[t - 1] - x.h[t] } else { x.l[t] - x.h[t - 1] }; // gap size
                let (rlo, rhi) = if d < 0. { (x.h[t], x.l[t - 1]) } else { (x.h[t - 1], x.l[t]) };
                if right < size * x.c[t - 1] { continue; }
                for a in (t.saturating_sub(maxlen).max(from.max(1))..=t - 2).rev() {
                    let (llo, lhi) = if d < 0. { (x.h[a - 1], x.l[a]) } else { (x.h[a], x.l[a - 1]) }; // top: left gap up; bottom: left gap down
                    let left = lhi - llo;
                    if left < size * llo { continue; }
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
        // rise to 20, gap up to 22 (bar 10), island of 3 bars at 22..23, gap down below 20.5 (bar 14 high 20.3), then a fall past 20 - 3.5
        let mut b: Vec<(f64, f64, f64, f64)> = (0..10).map(|i| { let v = 19. + 0.1 * i as f64; (v, v + 0.2, v - 0.2, v) }).collect();
        for _ in 0..4 { b.push((22.5, 23., 22., 22.5)); }
        b.push((20.2, 20.3, 19.6, 20.0));                                     // bar 14: high below the 22 low of the island = gap down
        for i in 1..=8 { let v = 20. - 1.0 * i as f64; b.push((v + 0.5, v + 0.6, v - 0.6, v)); }
        let r: Vec<Row> = b.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v.0, high: v.1, low: v.2, close: v.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.dir, t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
        assert!(t[0].dir < 0. && t[0].legs[0].i == 14 && t[0].reason == "target");
        // retracement target = the 18.8 low of the rise into the island (height target here is 21, already passed at entry)
        let near = run(ID, &x, 0, r.len() - 1, &Params::from([("target".to_string(), 1.)])).unwrap();
        assert!(near[0].reason == "target" && (near[0].exit_px - 18.8).abs() < 1e-9, "{} {}", near[0].exit_px, near[0].reason);
        // a second matching left gap further back must not be tried when the nearer island has no room
        let mut two: Vec<(f64, f64, f64, f64)> = (0..6).map(|_| (10., 10.2, 9.8, 10.)).collect();
        two.extend((0..4).map(|i| { let v = 22.3 + 0.1 * i as f64; (v, v + 0.2, v - 0.2, v) })); // bar 6: a far left gap with room below
        // overlapping steps down (no gap), then 20 flat bars so the far gap's own 20 bars stay out of the nearer one's
        two.extend([(22., 22.6, 21.2, 21.4), (21.4, 21.6, 20.2, 20.4), (20.4, 20.6, 19.2, 19.4)]);
        two.extend((0..20).map(|_| (19., 19.5, 18.8, 19.)));
        for _ in 0..3 { two.push((22.5, 23., 22., 22.5)); }                   // bar 33: the nearer left gap
        two.push((17., 17.5, 16.5, 17.));                                     // bar 36: second gap, close under the 18.8 low
        let r: Vec<Row> = two.iter().enumerate().map(|(i, v)| Row { ticker: r[0].ticker.clone(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v.0, high: v.1, low: v.2, close: v.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::from([("target".to_string(), 1.)])).unwrap();
        assert!(t.is_empty(), "{:?}", t.iter().map(|t| (t.signal_i, t.legs[0].i, t.exit_px)).collect::<Vec<_>>());
    }
}
