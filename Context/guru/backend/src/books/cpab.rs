//! Thomas Bulkowski, "Chart Patterns: After the Buy" (Wiley 2016; catalogue row D010800; book id `cpab`), ch.1 Big M (PDF pp.20-24, 26, 30, 40): audit report
//! audit-reads/reports/D010800.md. Daily bars of US stocks. Lane K5 (19 Dec 2026, TA category). WITHHELD: six counted readings (R4 #484), no figures published.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cpab";
const ID: &str = "cpab_big_m";

const NOTE: &str = "[Declared adaptation (R4 #340/#364); WITHHELD, six counted readings > 4 (R4 #484), no figures] Printed (PDF pp.20-24, 30, 40): a big M has a steep rise from the launch price to a first peak, two peaks that top out near the same price (the average difference is about 1%), and a valley between them; the move from the launch price to the valley should be at least as big as the move from the valley to the first peak (Table 1.1, Figure 1.6). \"The stock must confirm the big M by closing below the price of the valley\"; if price first closes above the taller peak it is not a big M. Sell setup: short at the open the day after the breakout (or a sell order a penny below the valley), stop a penny above the top of the big M, cover above the launch price (the measure rule). Counted readings: (1) a peak is a high that is the highest of 5 bars each side, the valley is the lowest low between the peaks; (2) twin peaks within 5% of each other (the book gives about 1% on average and allows variation); (3) the launch price is the lowest low in the 60 bars before the first peak; (4) the printed height test (launch to valley at least as big as valley to first peak) is coded, the 'steep straight-line rise' and 'M shape' are not objective and are not coded; (5) entry is the next open after the confirming close, not the sell order a penny below the valley; (6) the cover is exactly the launch price (the book covers 'above' it). The book's 60% launch-price and 17% drop figures are its own sample of 1,323 big Ms and are not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bulkowski big M: short after the close below the valley, stop a penny above the pattern, cover at the launch price", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Short", status: Status::NotTestable("withheld: six counted readings (R4 #484), no figures"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Both peaks should top out near the same price\" (about 1% apart on average); the rise from the launch price to the valley is at least as big as the drop from the first peak to the valley (Table 1.1, Figure 1.6; PDF pp.22-24)",
            "E|\"The stock must confirm the big M by closing below the price of the valley between the two peaks\"; \"Short at the open ... the day after a breakout\" (PDF pp.20, 30)",
            "X|\"Place a stop-loss order a penny above the top of the big M\"; the measure rule uses \"the launch price as a target\" and the cover order sits above it (PDF pp.30, 40)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("cpab_big_m", "Bulkowski big M short", "peaks within 5 percent, launch price 60 bars back, cover at the launch price")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (w, back, tol, penny) = (5usize, 60usize, 0.05, 0.01);
    let mut peaks: Vec<usize> = Vec::new();
    let mut order: Option<(usize, f64, f64)> = None; // confirming bar, stop price, launch price
    let mut pos: Option<(usize, f64, f64, f64, usize)> = None; // entry bar, fill, stop, target, signal bar
    let mut out: Vec<Trade> = Vec::new();
    let mk = |e: usize, epx: f64, a: usize, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: -1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "open", signal_i: a, open, exits: vec![] };
    for t in from..=to {
        if let Some((e, fill, stop, tgt, a)) = pos {
            let hit = if x.o[t] >= stop { Some((x.o[t], "stop")) } else if x.h[t] >= stop { Some((stop, "stop")) }
                else if x.o[t] <= tgt { Some((x.o[t], "target")) } else if x.l[t] <= tgt { Some((tgt, "target")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(e, fill, a, t, px, why, false)); pos = None; }
        } else if let Some((a, stop, launch)) = order {
            order = None;
            let fill = x.o[t];
            if fill > launch && fill < stop { pos = Some((t, fill, stop, launch, a)); }
        }
        // a peak w bars back becomes known now
        if t >= from + 2 * w && t >= w {
            let m = t - w;
            if m >= w && (m - w..m).all(|k| x.h[k] < x.h[m]) && (m + 1..=t).all(|k| x.h[k] <= x.h[m]) {
                peaks.push(m);
            }
        }
        // the confirming close is looked for on every bar after the second peak is known (a close below the valley inside the five confirming bars skips the pattern: no look-ahead)
        if pos.is_none() && order.is_none() && t > from && peaks.len() >= 2 {
            let (a, m) = (peaks[peaks.len() - 2], peaks[peaks.len() - 1]);
            if t > m + w && a > back {
                let (ha, hb) = (x.h[a], x.h[m]);
                let valley = (a + 1..m).map(|k| x.l[k]).fold(f64::MAX, f64::min);
                let top = ha.max(hb);
                let launch = (a - back..a).map(|k| x.l[k]).fold(f64::MAX, f64::min);
                let fresh = (m + 1..t).all(|k| x.c[k] >= valley && x.c[k] <= top);
                if m - a >= 2 && (ha - hb).abs() / ha.min(hb) <= tol && valley - launch >= ha.min(hb) - valley && fresh && x.c[t] < valley {
                    order = Some((t, top + penny, launch));
                }
            }
        }
    }
    if let Some((e, fill, _, _, a)) = pos { out.push(mk(e, fill, a, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_big_m_confirms_on_the_close_below_the_valley_and_covers_at_the_launch_price() {
        // launch 10 (bar 0..60 flat), rise to 30 (peak, bar 70), valley 24, second peak 30.2, then a close below 24 and a fall through 10
        let mut c: Vec<f64> = vec![10.; 61];
        for i in 1..=10 { c.push(10. + 2. * i as f64); }                         // bars 61..70 up to 30
        for i in 1..=8 { c.push(30. - 0.75 * i as f64); }                         // bars 71..78 down to 24
        for i in 1..=8 { c.push(24. + 0.775 * i as f64); }                        // bars 79..86 back to 30.2
        for _ in 1..=6 { c.push(30.); }                                          // bars 87..92 hold under the second peak
        for i in 1..=10 { c.push(30. - 2.5 * i as f64); }                         // bars 93..102 down through 24 and below 10
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
        assert!(t[0].dir < 0. && t[0].reason == "target" && t[0].legs[0].px < 24.0);
    }
}
