//! Moore, "Option Magic: Hitting a Ten-Bagger" (catalogue row D057350). Book id `omtb`. The Displaced Moving Average (DMA) method, conservative rules (printed p.33, text lines 1335-1346; chart walk-through points A to H, p.34): a 25-period
//! average displaced 5 bars (25X5) and a 3-period average displaced 3 bars (3X3); buy calls when price is at or has penetrated above the 25X5 and the 3X3 is above the 25X5, buy puts when price is at or below the 25X5 and the 3X3 is below it, penetration being the position of the CLOSE
//! relative to the DMA line; "with penetration of the 25X5 conservative traders should close out any calls from a previous purchase" (point B). Lane K3 (17 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "omtb";
const ID: &str = "omtb_dma_25x5";

const NOTE: &str = "[Declared adaptations (R4 #340) + 4 counted unstated choices (#339/#400)] Printed (p.33-34): two simple moving averages, 25 periods displaced 5 bars (25X5) and 3 periods displaced 3 bars (3X3), penetration judged on the closing price. Conservative: buy calls when the close is at or above the 25X5 and the 3X3 is above the 25X5; buy puts when the close is at or below the 25X5 and the 3X3 is below it; calls are closed on penetration of the 25X5 (point B) and the puts likewise. The introduction calls it a method that keeps the trader in all major trends. Published: chart walk-through of OEX Oct 19 to Nov 3 1995 (points A to H) with no trade list, nothing to compare. Declared adaptations: the book trades index option premiums on 60-minute OEX and S&P futures charts (135-minute for the bias); here the underlying index is traded long or short on DAILY bars, no options. Unstated: (1) a displaced average at bar i is the simple average of the closes ending at bar i minus the displacement (the line is drawn forward); (2) a long closes when the close falls below the 25X5 and a short when the close rises above it, a bar that then satisfies the opposite entry reverses at once; (3) the signal is read at the close and filled at the next open; (4) p.short = 0 trades the call side only. The aggressive method (3X3 far from the 25X5, pivots read by eye, Tick Index, Retest-Failures) is not coded. US indices and ETFs only. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Displaced moving average method 25X5 and 3X3 on DAILY bars (the book uses 60-minute charts): long above the 25X5 with the 3X3 above it, short below with the 3X3 below", group: "Moving-average systems", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|25-period simple average displaced 5 bars (25X5) and 3-period average displaced 3 bars (3X3); penetration is the close against the DMA line (p.33)",
            "E|Buy calls (long) when the close is at or above the 25X5 and the 3X3 is above the 25X5; buy puts (short) when the close is at or below the 25X5 and the 3X3 is below it (p.33)",
            "X|Conservative traders close calls on a close below the 25X5 (and puts on a close above it) (p.34 point B); p.short = 0 trades longs only",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("omtb_dma", "Moore displaced moving average method", "25X5 and 3X3")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("slow", "Slow average length (25)", 25., 5., 200., 1.), p("sdisp", "Slow displacement (5)", 5., 0., 50., 1.), p("fast", "Fast average length (3)", 3., 2., 50., 1.), p("fdisp", "Fast displacement (3)", 3., 0., 50., 1.), p("short", "1 = sell short on the put signal, 0 = long only", 1., 0., 1., 1.)])
}
fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    let mut s = 0.;
    for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } }
    o
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (ns, sd, nf, fd) = (g("slow", 25.).round() as usize, g("sdisp", 5.).round() as usize, g("fast", 3.).round() as usize, g("fdisp", 3.).round() as usize);
    let short = g("short", 1.) >= 0.5;
    let (s, f) = (sma(&x.c, ns), sma(&x.c, nf));
    let mut tgt = vec![0i8; to + 1];
    let mut cur = 0i8;
    for i in from..=to {
        if i >= sd && i >= fd {
            let (d25, d3, c) = (s[i - sd], f[i - fd], x.c[i]);
            if d25.is_finite() && d3.is_finite() {
                if cur == 1 && c < d25 { cur = 0; }
                if cur == -1 && c > d25 { cur = 0; }
                if cur == 0 {
                    if c >= d25 && d3 > d25 { cur = 1; } else if short && c <= d25 && d3 < d25 { cur = -1; }
                }
            }
        }
        tgt[i] = cur;
    }
    Some(super::rbtie::target_trades(x, &tgt, from, to, true, "25X5 / 3X3 displaced average signal"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn omtb_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
