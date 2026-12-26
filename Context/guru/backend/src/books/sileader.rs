//! Giorgos Siligardos, "Leader Of The MACD" (Stocks & Commodities V26:7, July 2008), as the stop-and-reverse system the Traders' Tips of the issue print (NeoTicker 'Leader Cross MACD',
//! pp.72-85; research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V26/C07/TIPS pdf). Book id `sileader`.
//! Leader = (EMA(C,12) + EMA(C - EMA(C,12), 12)) - (EMA(C,26) + EMA(C - EMA(C,26), 26)); long when the Leader crosses above the MACD line (EMA12 - EMA26), short when it crosses below.
//! Lane K1 (3 Dec 2026, Q554 tier A, row A4669). Independent reference authors/conv-1123/K1/q554/sileader_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sileader";
const ID: &str = "sileader_cross";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The Traders' Tips page (V26:7) prints the MACD Leader function (TradingSolutions / Trade Navigator): Leader = (EMA(C, 12) + EMA(C - EMA(C, 12), 12)) - (EMA(C, 26) + EMA(C - EMA(C, 26), 26)), and the NeoTicker system 'Leader Cross MACD': Long Entry = the Leader crosses above qc_MACD(data1, 12, 26, 'No', 9), Short Entry = it crosses below; no exit is printed, so the system always reverses. Siligardos' article (V26:7) defines the crossing as the Leader against the MACD line and prints no short side, exit, order bar or trade result. Choices: (1) the MACD side of the cross is the MACD line EMA(C, 12) - EMA(C, 26) (the plot of the qc_MACD call is not named; the signal line with period 9 is the alternative p.sig = 1); (2) EMAs are seeded with the first close (alpha = 2 / (n + 1)) and no signal is taken before bar 60; (3) the order is on the close of the cross bar and a cross reverses the position on that close. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets). The trading rule here is the code of the vendor's Traders' Tips, not the author's advice, and the author warns against reading the crossing as a price signal (R4 #983).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Siligardos Leader of the MACD: stop and reverse when the Leader crosses the MACD line", group: "Siligardos · Leader of the MACD", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Leader = (EMA(Data, 12) + EMA(Data - EMA(Data, 12), 12)) - (EMA(Data, 26) + EMA(Data - EMA(Data, 26), 26))",
            "E|\"Long Entry: xabove(tasc_leader(data1, 12, 26), qc_MACD(data1, 12, 26, No, 9)); Short Entry: xbelow(...)\" (NeoTicker, Leader Cross MACD)",
            "X|No separate exit: the opposite cross reverses the position"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("sileader_cross", "Siligardos Leader of the MACD", "leader cross MACD")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast EMA length (printed 12)", 12., 5., 30., 1.), p("slow", "Slow EMA length (printed 26)", 26., 10., 60., 1.), p("sig", "Compare the Leader with the MACD line (0) or with the 9-period signal line (1)", 0., 0., 1., 1.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> { let a = 2.0 / (n as f64 + 1.0); let mut o = vec![0.0; v.len()]; for i in 0..v.len() { o[i] = if i == 0 { v[0] } else { o[i - 1] + a * (v[i] - o[i - 1]) }; } o }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nf, ns, sig) = (g("fast", 12.).round() as usize, g("slow", 26.).round() as usize, g("sig", 0.) >= 0.5);
    let c = &x.c;
    let (ef, es) = (ema(c, nf), ema(c, ns));
    let df: Vec<f64> = (0..c.len()).map(|i| c[i] - ef[i]).collect();
    let ds: Vec<f64> = (0..c.len()).map(|i| c[i] - es[i]).collect();
    let (xf, xs) = (ema(&df, nf), ema(&ds, ns));
    let leader: Vec<f64> = (0..c.len()).map(|i| (ef[i] + xf[i]) - (es[i] + xs[i])).collect();
    let macd: Vec<f64> = (0..c.len()).map(|i| ef[i] - es[i]).collect();
    let line = if sig { ema(&macd, 9) } else { macd };
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for t in from.max(60)..=to {
        let up = leader[t] > line[t] && leader[t - 1] <= line[t - 1];
        let dn = leader[t] < line[t] && leader[t - 1] >= line[t - 1];
        let d = if up { 1.0 } else if dn { -1.0 } else { continue };
        if let Some((cd, e)) = cur { if cd == d { continue; } out.push(Trade { dir: cd, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: "Reversal".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((d, t));
    }
    if let Some((d, e)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sileader_alternates() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
