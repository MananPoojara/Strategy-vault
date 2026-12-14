//! Mark Whistler, 'Macro to Micro Volatility Trading' (Wiley, research share Jitin Own Folder/.../Understanding Financial Markets/Mark Whistler - Macro to Micro Volatility Trading.pdf),
//! Appendix A 'Commodity Channel Index and the Containment Zone' / 'Quad CCI Strategy' (pdf pp.90-92): four CCI periods (14, 50, 100, 200) with a 50-period 1.25 standard deviation band.
//! Book id `whqcci`. Lane K2 (catalogue 14 Dec 2026, D000715). Independent reference authors/catalog-1214/K2/whqcci_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "whqcci";
const ID: &str = "whqcci_quad";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf pp.90-92): the 'Quad CCI Strategy' stacks the 14, 50, 100 and 200-period CCI with a 50-period moving average and 1.25 standard deviation bands (the 'Containment Zone'); 'Traders seeking to take a position with the trend can attempt to purchase pullbacks on the mean if: 1. Longer-term CCI (at least the 200 and 100) are above zero... 2. The 50-period CCI is not below -100', timing the entry 'when the 14-period travels back up from underneath the -100 area', 'We simply place our stops on the opposite side of the mean', and 'Once we're above the standard deviation level, we can actually use the visual identification of the Containment Zone as our stop to ensure we exit the trade profitably'; the short is 'the opposite situation' (100-period CCI below zero, the 14-period crossing back from above +100). CCI is the printed (TP - SMA(TP)) / (0.015 x mean deviation) on the typical price (H+L+C)/3. Unstated: (1) the close of the trigger bar is the entry, and the trade is taken only while the close is on the long (short) side of the 50-period average so that the printed stop behind the mean exists; (2) the stop is the first close beyond the 50-period average (the mean); (3) the profit exit is the first close back inside the upper (lower) band after a close beyond it; (4) the short is the exact mirror, including the 200-period CCI below zero and the 50-period CCI not above +100. The book trades hourly charts of currencies and stocks; run on daily index bars as a declared adaptation. The book's 'reversal' use of the 21 and 100-period CCI ('well above the +100 level') gives no number and is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Quad CCI trend re-entry: 14-period CCI crosses back through -100 / +100 with the 100 and 200-period CCI on the trend side", group: "Whistler · Macro to Micro Volatility Trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|CCI(n) = (TP - SMA(TP,n)) / (0.015 x mean deviation), TP = (H+L+C)/3; periods 14, 50, 100, 200; band = 50-period average +/- 1.25 standard deviations (pdf p.90)",
            "E|Long: \"Longer-term CCI (at least the 200 and 100) are above zero... The 50-period CCI is not below -100\" and the 14-period CCI travels back up through -100; short: the mirror (pdf pp.91-92)",
            "X|Stop \"on the opposite side of the mean\" (first close beyond the 50-period average); once above the 1.25 standard deviation level, exit when price falls back into the Containment Zone (pdf p.92)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("whqcci_quad", "Quad CCI", "CCI trend re-entry")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Trigger CCI (printed 14)", 14., 5., 30., 1.), p("mid", "Middle CCI (printed 50)", 50., 20., 100., 1.), p("l1", "Long CCI (printed 100)", 100., 50., 150., 1.), p("l2", "Longest CCI (printed 200)", 200., 100., 300., 1.), p("sd", "Band width, standard deviations (printed 1.25)", 1.25, 0.5, 3., 0.25)])
}

/// CCI on the typical price; NaN until n bars exist.
pub fn cci(h: &[f64], l: &[f64], c: &[f64], n: usize) -> Vec<f64> {
    let tp: Vec<f64> = (0..c.len()).map(|i| (h[i] + l[i] + c[i]) / 3.0).collect();
    (0..c.len()).map(|i| {
        if i + 1 < n { return f64::NAN; }
        let w = &tp[i + 1 - n..=i];
        let m = w.iter().sum::<f64>() / n as f64;
        let md = w.iter().map(|v| (v - m).abs()).sum::<f64>() / n as f64;
        if md > 0.0 { (tp[i] - m) / (0.015 * md) } else { f64::NAN }
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nf, nm, n1, n2, sd) = (g("fast", 14.).round() as usize, g("mid", 50.).round() as usize, g("l1", 100.).round() as usize, g("l2", 200.).round() as usize, g("sd", 1.25));
    let (c, h, l) = (&x.c, &x.h, &x.l);
    let (cf, cm, c1, c2) = (cci(h, l, c, nf), cci(h, l, c, nm), cci(h, l, c, n1), cci(h, l, c, n2));
    let mean: Vec<f64> = (0..c.len()).map(|i| if i + 1 < nm { f64::NAN } else { c[i + 1 - nm..=i].iter().sum::<f64>() / nm as f64 }).collect();
    let band: Vec<f64> = (0..c.len()).map(|i| if i + 1 < nm { f64::NAN } else { let m = mean[i]; (c[i + 1 - nm..=i].iter().map(|v| (v - m) * (v - m)).sum::<f64>() / nm as f64).sqrt() * sd }).collect();
    let start = from.max(n1.max(n2).max(nm).max(nf) + 1);
    let mut out = Vec::new();
    // (dir, entry bar, entry px, armed)
    let mut cur: Option<(f64, usize, f64, bool)> = None;
    for t in start..=to {
        if let Some((d, e, ep, armed)) = cur {
            let stop = d * (c[t] - mean[t]) < 0.0;
            let beyond = d * (c[t] - mean[t]) > band[t];
            if stop || (armed && !beyond) {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: if stop { "close beyond the mean".into() } else { "back inside the Containment Zone".into() }, entry_kind: "close", signal_i: e, open: false, exits: vec![] });
                cur = None;
            } else if beyond { cur = Some((d, e, ep, true)); }
            continue;
        }
        let long = c2[t] > 0.0 && c1[t] > 0.0 && cm[t] >= -100.0 && cf[t - 1] < -100.0 && cf[t] >= -100.0 && c[t] > mean[t];
        let short = c2[t] < 0.0 && c1[t] < 0.0 && cm[t] <= 100.0 && cf[t - 1] > 100.0 && cf[t] <= 100.0 && c[t] < mean[t];
        if long { cur = Some((1., t, c[t], false)); } else if short { cur = Some((-1., t, c[t], false)); }
    }
    if let Some((d, e, ep, _)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cci_of_a_ramp_is_positive() {
        let v: Vec<f64> = (1..=30).map(|i| i as f64).collect();
        let k = cci(&v, &v, &v, 14);
        assert!(k[13].is_finite() && k[29] > 100.0);
    }
    #[test]
    fn whqcci_trades_are_ordered() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        for tr in &t { assert!(tr.exit_i >= tr.legs[0].i); }
    }
}
