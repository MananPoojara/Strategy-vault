//! Bouchentouf and others, *High-Powered Investing All-in-One For Dummies* (book id `hpifd`, catalogue row D058237; text layer). Lane K4, R4 #1021 (28 Dec 2026).
//! PDF pp.751-753 pivot-point zone, PDF pp.691-692 spike day. Daily bars.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hpifd";
const PIVOT: &str = "hpifd_pivot_zone";
const SPIKE: &str = "hpifd_spike_day";

const PIVOT_NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400), R4 #1021] Printed (pdf pp.751-753): pivot = average of high, low, close of the pivot bar; R1 = 2 x pivot - low; S1 = 2 x pivot - high; second zone = pivot -/+ first zone; 'anticipating a bounce, you can also place a buy order at the second support level with an accompanying sell order at either of the two resistance levels'. Choices: (1) pivot bar = a new highest high of 20 sessions (the chart example calculates it 'on the day of the highest high in the series'; levels count from the next day); (2) sell at R1, not R2; (3) stop: a close under S2 (the text reads such a break as the end of the range); (4) levels stand until the next new 20-day high or a close under S2; a position keeps the sell and stop levels in force when it was bought. Long only. On the entry day the R1 order is not used (the order of prices inside the day is unknown).";
const SPIKE_NOTE: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (#339/#400), R4 #1021] Printed (pdf pp.691-692): 'A conservative trading tactic is to order your broker to sell the security if the price falls below the low of the spike day over the next two or three days.' Choices: (1) spike = a day whose high-low range is over 2 x the average range of the 20 days before it; (2) three days; (3) the sale is taken as a short (the book gives no exit): covered on a buy stop at the spike day's high. One position; a newer spike replaces the armed one. The cover stop is not looked at on the entry day; on that day the high reaches it on 1 of 106 entries (SPX), 5 of 100 (NDX), 1 of 97 (DJI), 1 of 66 (NIFTY 50), 1 of 49 (NIFTYBANK).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "High-Powered Investing All-in-One For Dummies", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(PIVOT, "Pivot zone bounce: buy at the second support, sell at the first resistance", "Long", &[
            "F|\"multiply the pivot point value by two and, from that number, subtract the low of the pivot day\" (first resistance; support likewise with the high); pivot = average of high, low and close (pdf p.751)",
            "E|\"you can also place a buy order at the second support level\" (pdf p.753)",
            "X|\"with an accompanying sell order at either of the two resistance levels\" (pdf p.753): here the first; or out at a close under the second support",
        ], PIVOT_NOTE),
        d(SPIKE, "Spike day: sell short below the spike day's low within three days", "Short", &[
            "E|\"sell the security if the price falls below the low of the spike day over the next two or three days\" (pdf p.692)",
            "X|Not printed: cover on a buy stop at the spike day's high",
        ], SPIKE_NOTE),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { PIVOT => Some(("hpifd", "High-Powered Investing For Dummies", "Pivot zone")), SPIKE => Some(("hpifd", "High-Powered Investing For Dummies", "Spike day")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        PIVOT => Some(vec![p("len", "Pivot bar: new highest high of this many sessions", 20., 5., 100., 1.), p("r2", "Target: 0 = first resistance, 1 = second", 0., 0., 1., 1.)]),
        SPIKE => Some(vec![p("mult", "Spike: range over this multiple of the 20-day average range", 2., 1.2, 5., 0.1), p("days", "Days the sell level stays (book: two or three)", 3., 1., 5., 1.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return Some(vec![]); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let mk = |d: f64, e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "limit", signal_i: t, open, exits: vec![] };
    let mut out = Vec::new();
    if id == PIVOT {
        let (len, r2) = (g("len").round().max(2.) as usize, g("r2").round() > 0.5);
        let mut lv: Option<(f64, f64)> = None; // (buy level S2, sell level)
        let mut pos: Option<(usize, f64, f64, f64)> = None; // entry bar, price, S2, target
        for t in from..=to {
            let mut traded = false;
            if let Some((e, epx, s2, tgt)) = pos {
                if x.h[t] >= tgt { out.push(mk(1., e, epx, t, x.o[t].max(tgt), "resistance", false)); pos = None; traded = true; }
                else if x.c[t] < s2 { out.push(mk(1., e, epx, t, x.c[t], "close under the second support", false)); pos = None; lv = None; traded = true; }
            }
            if let (false, None, Some((s2, tgt))) = (traded, pos, lv) {
                if x.l[t] <= s2 {
                    let px = x.o[t].min(s2);
                    if x.c[t] < s2 { out.push(mk(1., t, px, t, x.c[t], "close under the second support", false)); lv = None; }
                    else { pos = Some((t, px, s2, tgt)); }
                }
            }
            // a new highest high sets the levels for the following days
            if t + 1 >= len && (t + 1 - len..t).all(|k| x.h[k] < x.h[t]) {
                let piv = (x.h[t] + x.l[t] + x.c[t]) / 3.;
                let (r1, range) = (2. * piv - x.l[t], x.h[t] - x.l[t]);
                lv = (piv - range > 0.).then(|| (piv - range, if r2 { piv + range } else { r1 }));
            }
        }
        if let Some((e, epx, ..)) = pos { if to > e { out.push(mk(1., e, epx, to, x.c[to], "open", true)); } }
    } else {
        let (mult, days) = (g("mult"), g("days").round().max(1.) as usize);
        let mut armed: Option<(usize, f64, f64)> = None; // spike bar, low, high
        let mut pos: Option<(usize, f64, f64)> = None; // entry bar, price, cover level
        for t in from..=to {
            let mut traded = false;
            if let Some((e, epx, hi)) = pos {
                if x.h[t] >= hi { out.push(mk(-1., e, epx, t, x.o[t].max(hi), "spike day high", false)); pos = None; traded = true; }
            }
            if let (false, None, Some((s, lo, hi))) = (traded, pos, armed) {
                if t > s && t <= s + days && x.l[t] < lo { pos = Some((t, x.o[t].min(lo), hi)); armed = None; }
            }
            if t >= 20 && x.h[t] - x.l[t] > mult * (t - 20..t).map(|k| x.h[k] - x.l[k]).sum::<f64>() / 20. { armed = Some((t, x.l[t], x.h[t])); }
        }
        if let Some((e, epx, _)) = pos { if to > e { out.push(mk(-1., e, epx, to, x.c[to], "open", true)); } }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("d{i:03}"), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn pivot_zone_buys_s2_and_sells_r1() {
        // len 2: bar 1 is a new high (110/100/105): pivot 105, R1 110, S2 95
        let r = rows(&[(100., 101., 99., 100.), (100., 110., 100., 105.), (100., 101., 94., 98.), (99., 111., 98., 108.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(PIVOT, &x, 0, 3, &[("len".to_string(), 2.)].into_iter().collect()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (2, 95., 3, 110.));
    }
    #[test]
    fn spike_day_low_break_is_sold_short_and_covered_at_the_high() {
        let mut v = vec![(100., 101., 99., 100.); 20];
        v.extend([(100., 105., 95., 100.), (100., 101., 94., 96.), (96., 106., 95., 104.)]);
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(SPIKE, &x, 0, 22, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 21, 95., 22, 105.));
    }
}
