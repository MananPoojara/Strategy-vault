//! John J. Murphy, "The Visual Investor: How to Spot Market Trends", 2nd ed. (Wiley 2009; catalogue row D042150). Book id `jjmvi` (the held catalogue card jjmvi_signals is in books/murphy.rs). The 13/34 exponential moving average crossover on the S&P 500
//! (pdf pp.99, 106-107, 143, Figs 4.7 and 4.8): a buy when the 13 crosses above the 34, a sell when it crosses below ("on the short side or out of the market"); weekly buy spring 2003 held to the end of 2007 (p.106); the daily sell of Nov 2007 to Apr 2008 while "the S&P lost 10 percent" (p.107). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jjmvi";
const ID: &str = "jjmvi_ema1334";

const NOTE: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (#339/#400)] Printed (pdf pp.99, 106-107, 143): the 13-period EMA of closes crossing above the 34-period EMA is a buy, crossing below is a sell, on the S&P 500 (weekly chart Fig. 4.7, daily Fig. 4.8); the weekly buy of spring 2003 was held to the end of 2007; the daily sell of Nov 2007 to Apr 2008 'the S&P lost 10 percent'. These are two hindsight chart examples in a primer, not a trade list, so nothing is compared. Ours runs the daily series of indices and index ETFs. Choices: (1) a sell signal means flat ('on the short side or out of the market', p.143); p.short = 1 goes short; (2) EMAs are seeded with the first close (alpha 2 over n plus 1); equal averages keep the position; (3) the order is filled at the next open after the signal close. The monthly MACD (12, 26, 9) signals and the point and figure 2 percent box signals of the same chapters are not coded. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "13/34 EMA crossover: long while the 13-day EMA is above the 34-day EMA", group: "Moving-average crossover", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|13-period and 34-period exponential moving averages of the close (pdf pp.99, 106)",
            "E|A buy when the 13 EMA crosses above the 34 EMA (Figs 4.7, 4.8)",
            "X|A sell when it crosses below, \"on the short side or out of the market\" (pdf p.143); p.short = 1 goes short",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jjmvi_ema", "Murphy 13/34 EMA crossover", "13/34 EMA")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast EMA length (13)", 13., 2., 100., 1.), p("slow", "Slow EMA length (34)", 34., 3., 300., 1.), p("short", "1 = go short on a sell signal instead of flat", 0., 0., 1., 1.)])
}
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o: Vec<f64> = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1. - a) * o[i - 1] }); }
    o
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nf, ns) = (g("fast", 13.).round() as usize, g("slow", 34.).round() as usize);
    let neg: i8 = if g("short", 0.) >= 0.5 { -1 } else { 0 };
    let (f, s) = (ema(&x.c, nf), ema(&x.c, ns));
    let mut tgt = vec![0i8; to + 1];
    // R4 #930: the page says "crosses", so the first known state is not a signal; states are read from the first bar held
    let (mut above, mut crossed) = (None, false);
    for i in ns..=to {
        let now = if f[i] > s[i] { Some(true) } else if f[i] < s[i] { Some(false) } else { above };
        crossed |= above.is_some() && now != above;
        above = now;
        if crossed { tgt[i] = if above == Some(true) { 1 } else { neg }; }
    }
    Some(super::rbtie::target_trades(x, &tgt, from, to, true, "13/34 EMA crossover signal"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jjmvi_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
    #[test]
    fn jjmvi_first_known_state_is_not_a_cross() { // R4 #930: rising from the start, the 13 is above the 34 and never crosses
        let mut r = super::super::sctraub::tests::bars(200);
        for (i, b) in r.iter_mut().enumerate() { let c = 100. + i as f64; (b.open, b.high, b.low, b.close) = (c, c, c, c); }
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
