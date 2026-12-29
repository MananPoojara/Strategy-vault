//! Thomas Bulkowski, "Visual Guide to Chart Patterns" (Bloomberg 2012; catalogue row D010799; book id `vgcp`), ch.12 Double Bottoms (PDF pp.131-134), ch.18 basic buy setup (pp.205, 208, 215-217): audit report
//! audit-reads/reports/D010799.md. Daily bars of US stocks. Lane K5 (19 Dec 2026, TA category). One counted choice (R4 #1152): unverified.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vgcp";
const ID: &str = "vgcp_double_bottom";

const NOTE: &str = "[1 counted unstated choice (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.29-31, 131-134, 205, 208, 215-217): a downward short-term price trend (up to three months), two minor lows (no lower low about five days either side) within about 5 percent of each other, a buy stop a penny above the highest peak between them, void if price closes below the lower bottom first, a stop a penny below the lower bottom and a 10 percent profit target, not trailed. The distance between the valleys is not a rule, so none is applied. Choice: (1) the downward trend is a first valley closing below the close 20 bars earlier. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bulkowski double bottom: buy stop a penny above the pattern top, stop a penny below its bottom, 10% target", group: "Bulkowski · Visual Guide to Chart Patterns", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Look for two valleys that bottom near the same price. Near means within about 5 percent.\" Short-term trend down; minor low = valley separated by about five days from a lower low (PDF pp.30-31, 131)",
            "E|\"Place a buy stop a penny above the top trendline\" / \"the basic double bottom setup uses a buy stop a penny above the top of the chart pattern\"; \"Price must close above the highest peak between the two bottoms\" (PDF pp.133, 205, 208)",
            "X|\"Once into the trade, place a stop a penny below the bottom of the chart pattern\"; \"I used a 10 percent profit target to exit ... I did not trail the stop higher\" (PDF pp.205, 215)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("vgcp_double_bottom", "Bulkowski double bottom buy stop", "valleys within 5 percent, 10 percent target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "target", label: "Profit target, percent (printed 10)", def: 10., min: 5., max: 20., step: 5. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let target = p.get("target").copied().unwrap_or(10.) / 100.;
    let (w, tr, penny) = (5usize, 20usize, 0.01);
    let mut valleys: Vec<usize> = Vec::new();
    let mut order: Option<(usize, f64, f64)> = None; // armed bar, buy stop price, bottom
    let mut pos: Option<(usize, f64, f64, f64, usize)> = None; // entry bar, fill, stop, target, armed bar
    let mut out: Vec<Trade> = Vec::new();
    let mk = |e: usize, epx: f64, a: usize, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "stop", signal_i: a, open, exits: vec![] };
    for t in from..=to {
        // exits and fills on bar t from what stood at the close of t-1
        if let Some((e, fill, stop, tgt, a)) = pos {
            let hit = if x.o[t] <= stop { Some((x.o[t], "stop")) } else if x.o[t] >= tgt { Some((x.o[t], "target")) } else if x.l[t] <= stop { Some((stop, "stop")) }
                else if x.h[t] >= tgt { Some((tgt, "target")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(e, fill, a, t, px, why, false)); pos = None; }
        } else if let Some((a, bs, bottom)) = order {
            if x.h[t] >= bs {
                let fill = x.o[t].max(bs); let (stop, tgt) = (bottom - penny, fill * (1. + target));
                order = None;
                if x.l[t] <= stop { out.push(mk(t, fill, a, t, stop, "stop", false)); }
                else if x.h[t] >= tgt { out.push(mk(t, fill, a, t, tgt, "target", false)); }
                else { pos = Some((t, fill, stop, tgt, a)); }
            } else if x.c[t] < bottom { order = None; }
        }
        // a valley five bars back becomes known now
        if t >= from + 2 * w && t >= w {
            let m = t - w;
            if m >= w && (m - w..m).all(|k| x.l[k] > x.l[m]) && (m + 1..=t).all(|k| x.l[k] >= x.l[m]) {
                if let Some(&a) = valleys.last() {
                    let (la, lb) = (x.l[a], x.l[m]);
                    if a >= tr && x.c[a] < x.c[a - tr] && (la - lb).abs() / la.min(lb) <= 0.05 {
                        let peak = (a + 1..m).map(|k| x.h[k]).fold(f64::MIN, f64::max);
                        let bottom = la.min(lb);
                        let broke = (a + 1..=t).any(|k| x.h[k] >= peak + penny) || (a + 1..=t).any(|k| x.c[k] < bottom);
                        if !broke && pos.is_none() { order = Some((t, peak + penny, bottom)); }
                    }
                }
                valleys.push(m);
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
    fn a_double_bottom_fills_the_buy_stop_and_the_target_sells() {
        // fall from 30 to a first valley at 20 (bar 20), rise to 24, second valley 20.4 (bar 40), then break out through 24.01 and rally past +10%
        let mut c: Vec<f64> = (0..21).map(|i| 30. - 0.5 * i as f64).collect();
        for i in 1..=10 { c.push(20. + 0.4 * i as f64); }                       // bars 21..30 up to 24
        for i in 1..=10 { c.push(24. - 0.36 * i as f64); }                      // bars 31..40 down to 20.4
        for i in 1..=8 { c.push(20.4 + 0.5 * i as f64); }                       // bars 41..48 up to 24.4
        for i in 1..=8 { c.push(24.4 + 0.8 * i as f64); }                       // bars 49..56 on to 30.8
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
        assert!(t[0].reason == "target" && t[0].legs[0].px > 24.0 && (t[0].exit_px / t[0].legs[0].px - 1.1).abs() < 1e-9);
    }
}
