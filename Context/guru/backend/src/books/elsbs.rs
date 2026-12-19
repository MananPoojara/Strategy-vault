//! Alexander Elder, "Step by Step Trading" (StockCharts member guide, 2015; research share copy D080852), the Kerry Lovvorn end-of-day system, printed p.60 (pdf p.60).
//! "Let's buy when price has traded below its 8-bar EMA of the lows for more than two bars and then closes above that line. Let's sell when prices close below the 8-bar EMA of the lows, indicating the uptrend is in danger." "This is a very simple setup with only two rules."
//! Book id `elsbs`. Lane K5 (19 Dec 2026), lead assignment D080852. Daily bars, long only. Independent reference authors/conv-1214/k5/elsbs/elsbs_ref.py.
use super::rbtie::target_trades;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "elsbs";
pub const ID: &str = "elsbs_lovvorn";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed rule; unverified] EMA of the lows with period param n (8), seeded with the first low. Buy when the close is back above the EMA after at least param bars (3: 'more than two bars') consecutive closes below it; sell when a close falls below it; long only, one position. 4 unstated choices (R4 #339): (1) 'has traded below ... for more than two bars' = at least 3 bars in a row whose close is below the EMA of the lows, the buy on the first close above it; (2) both signals are read at a close and filled at the next bar's open (the book calls it an end-of-day system, R4 #373); (3) the first low seeds the EMA and no signal is read before bar 30; (4) the book marks signals on charts of stocks it does not name, so the card runs on every daily instrument, a declared application. The book prints no result for this rule; the Pullback system of the same chapter (weekly and daily Impulse, value zone, Force Index, ATR stop, channel target) has more than four unstated choices and is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Elder / Lovvorn: buy the close back above the 8-bar EMA of the lows after more than two bars below it, sell on a close below it", group: "Step by Step Trading · Lovvorn system", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"Let's buy when price has traded below its 8-bar EMA of the lows for more than two bars\" (p.60); the EMA is set as \"8,low\" on the chart (p.59)",
            "E|\"... and then closes above that line\" (p.60)",
            "X|\"Let's sell when prices close below the 8-bar EMA of the lows, indicating the uptrend is in danger\" (p.60)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Lovvorn 8-bar EMA of lows", "EMA 8 of the lows")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("n", "EMA period of the lows (printed 8)", 8., 2., 50., 1.), p("bars", "Consecutive closes below the EMA before the buy ('more than two' = 3)", 3., 1., 10., 1.)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite() && *v >= 1.).unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let (n, need) = (g("n"), g("bars") as usize);
    let (l, c) = (&x.l, &x.c);
    let a = 2. / (n + 1.);
    let mut e = vec![0.; l.len()];
    for i in 0..l.len() { e[i] = if i == 0 { l[0] } else { a * l[i] + (1. - a) * e[i - 1] }; }
    let mut tgt = vec![0i8; l.len()];
    let (mut run_below, mut long) = (0usize, false);
    for i in 0..l.len() {
        let below = c[i] < e[i];
        if i >= 30 {
            if long { if below { long = false; } }
            else if c[i] > e[i] && run_below >= need { long = true; }
        }
        run_below = if below { run_below + 1 } else { 0 };
        tgt[i] = if long { 1 } else { 0 };
    }
    Some(target_trades(x, &tgt, from, to, true, "close below the EMA of the lows"))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "elsbs" && reviewed(def.id),
    label: "Step by Step Trading prints the Lovvorn system as an end-of-day stock rule (signals marked on a daily chart, p.59-60); it is run here on other indices, ETFs and stocks, US and India, as a declared application, long only.",
    basis: "Alexander Elder, Step by Step Trading (StockCharts, 2015), p.59-60: buy when price has traded below its 8-bar EMA of the lows for more than two bars and then closes above that line; sell when prices close below it.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_the_recovery_after_three_closes_below() {
        let c: Vec<f64> = (0..600).map(|i| 100. + 10. * (i as f64 / 13.).sin() + 0.02 * i as f64).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v, high: v + 1., low: v - 1., close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().all(|z| z.dir == 1.));
        assert!(run("elsbs_x", &x, 0, 5, &Params::new()).is_none());
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![8., 3.]);
    }
}
