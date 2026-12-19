//! Thomas Bulkowski, "Visual Guide to Chart Patterns" (Bloomberg 2012; catalogue row D010799; book id `vgcp`), ch.12 Double Bottoms (PDF pp.131-134), ch.18 basic buy setup (pp.205, 208, 215-217): audit report
//! audit-reads/reports/D010799.md. Daily bars of US stocks. Lane K5 (19 Dec 2026, TA category). Reference authors/conv-1214/K5/vgcp/vgcp_ref.py. WITHHELD: seven counted readings (R4 #484), no figures published.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vgcp";
const ID: &str = "vgcp_double_bottom";

const NOTE: &str = "[Declared adaptation (R4 #340/#364); WITHHELD, seven counted readings > 4 (R4 #484), no figures] Printed (PDF pp.131-134, 205, 208, 215-217): a double bottom has a downward short-term trend, two valleys (minor lows: a valley with no lower low about five days either side) that bottom within about 5 percent of each other, two to seven weeks apart for the best performance, and is confirmed when price closes above the highest peak between the valleys (it is void if price closes below the lower bottom first); the basic setup places a buy stop a penny above the top of the pattern and, once in, a stop a penny below the bottom of the pattern; the book's simulation (about a thousand stocks, July 1991 to July 2011, $10 commission a trade) exits on a 10 percent profit target or the stop, without trailing it. Unstated, labelled: (1) the prior downtrend is the close of the left valley bar below the close 20 bars earlier; (2) the valley is the bar whose low is below the five lows before it and not above the five lows after it, so it is known five bars later; (3) the buy stop is placed on the close of that fifth later bar, only if price has neither traded above the pattern top (plus a penny) nor closed below the lower bottom since the left valley, stays until it fills, or price closes below the lower bottom, or a newer double bottom replaces it; (4) the buy stop fills at the larger of the open and the top plus a penny, the target at the smaller of the open's gap or the 10 percent price, the stop at the open if it gaps below it, and when one bar reaches both the stop and the target the stop is taken (and on the entry bar the stop is tested first); (5) the valleys are two to seven weeks apart (10 to 35 bars) as the book says gives the best performance, not as a hard rule; (6) one unit, long only, no commission (the book's $10 a trade needs a position size it does not give), and a trade open at the end is marked at the last close; (7) universe: the held current S&P 500 stocks, US dollar prices (the penny is a US amount), survivorship (#239), with adjusted prices where the penny is approximate. Not coded: the other patterns of the chapter and the 5 percent fixed stop variant.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bulkowski double bottom: buy stop a penny above the pattern top, stop a penny below its bottom, 10% target", group: "Bulkowski · Visual Guide to Chart Patterns", session: 0,
        dir: "Long", status: Status::NotTestable("withheld: seven counted readings (R4 #484), no figures"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Look for two valleys that bottom near the same price. Near means within about 5 percent.\" Short-term trend down; valleys two to seven weeks apart; minor low = valley separated by about five days from a lower low (PDF pp.30-31, 131)",
            "E|\"Place a buy stop a penny above the top trendline\" / \"the basic double bottom setup uses a buy stop a penny above the top of the chart pattern\"; \"Price must close above the highest peak between the two bottoms\" (PDF pp.133, 205, 208)",
            "X|\"Once into the trade, place a stop a penny below the bottom of the chart pattern\"; \"I used a 10 percent profit target to exit ... I did not trail the stop higher\" (PDF pp.205, 215)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("vgcp_double_bottom", "Bulkowski double bottom buy stop", "valleys within 5 percent, 10 to 35 bars apart, 10 percent target")) }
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
            let hit = if x.o[t] <= stop { Some((x.o[t], "stop")) } else if x.l[t] <= stop { Some((stop, "stop")) }
                else if x.o[t] >= tgt { Some((x.o[t], "target")) } else if x.h[t] >= tgt { Some((tgt, "target")) } else { None };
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
                    let sep = m - a;
                    let (la, lb) = (x.l[a], x.l[m]);
                    if (10..=35).contains(&sep) && a >= tr && x.c[a] < x.c[a - tr] && (la - lb).abs() / la.min(lb) <= 0.05 {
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
