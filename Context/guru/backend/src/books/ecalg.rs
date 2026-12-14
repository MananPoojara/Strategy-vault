//! Ernest P. Chan, "Algorithmic Trading: Winning Strategies and Their Rationale" (Wiley, 2013). Book id `ecalg`.
//! Source (read-only copy): _Doubt/ALL OTHER STAFFs FOLDER/RAM YADAV/Readings/Algorithmic Trading - Trading Software ( PDFDrive ).pdf (catalogue row D012928, text layer).
//! Chapter 7 "Opening Gap Strategy" with Example 7.1 (printed MATLAB, p.156-157): buy when the open is above the previous high by entryZscore x the 90-day standard deviation of close-to-close returns,
//! sell short when it is below the previous low by the same amount, exit at the close (K3, 14 Dec 2026). The other examples need pairs, futures contracts, tick data or a stock cross-section (Chapters 2-6) and are not coded.
//! Reference authors/conv-1123/K3/ecalg_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ecalg";
const ID: &str = "ecalg_opgap";

const NOTE: &str = "[Counted unstated choices, 4 (R4 #339/#400)] (1) Standard deviation: the printed smartMovingStd(returns, 90) is read as the sample standard deviation (n-1) of the 90 daily close-to-close returns (close / previous close - 1) ending the day before the signal day (backshift(1,...)), so today's close is never used. \
(2) The printed code's return line positions*(op-cl)/op would lose money on the printed long rule; the text says buy when the instrument gaps up and the equity curve rises, so the trade is read as long open-to-close for longs and short open-to-close for shorts (gain = direction x (close - open)). \
(3) Entry at the open of the signal day (the signal compares today's open with yesterday's range, known at the open), exit at the same day's close, one trade per day at most; a day needs 91 prior closes. \
(4) The book's market is the Dow Jones STOXX 50 future (the text says the same rule works on some currencies, with 5:00 a.m. / 5:00 p.m. ET as open/close); runs here are on NSE indices (daily open and close), a declared adaptation; no costs, no stops. Index shorts are hypothetical exposure.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Opening gap momentum: open beyond the previous high/low by 0.1 x 90-day return deviation, out at the close", group: "Chan · Algorithmic Trading (2013)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"longs=op > backshift(1, hi).*(1+entryZscore*stdretC2C90d); shorts=op < backshift(1, lo).*(1-entryZscore*stdretC2C90d);\" with entryZscore=0.1 and stdretC2C90d = backshift(1, smartMovingStd(calculateReturns(cl, 1), 90)) (Example 7.1, p.156-157)",
            "X|The position is held from the open to the close of the same day (Example 7.1 return = positions x (op - cl)/op; text: \"buying when the instrument gaps up, and shorting when it gaps down\", p.156)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("ecalg", "Chan opening gap strategy", "open vs previous high/low, 0.1 x 90-day deviation"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "z", label: "Entry z-score (printed 0.1)", def: 0.1, min: 0., max: 2., step: 0.05 },
        ParamDef { key: "n", label: "Deviation window (days, printed 90)", def: 90., min: 10., max: 250., step: 5. },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (z, n) = (g("z", 0.1), g("n", 90.).max(5.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    for t in from.max(n + 1)..=to {
        // sample standard deviation of the n daily returns ending at t-1
        let rets: Vec<f64> = (t - n..t).map(|k| c[k] / c[k - 1] - 1.).collect();
        let m = rets.iter().sum::<f64>() / n as f64;
        let sd = (rets.iter().map(|r| (r - m) * (r - m)).sum::<f64>() / (n as f64 - 1.)).sqrt();
        if !sd.is_finite() || !o[t].is_finite() { continue; }
        let d = if o[t] > h[t - 1] * (1. + z * sd) { 1. } else if o[t] < l[t - 1] * (1. - z * sd) { -1. } else { continue };
        out.push(Trade { dir: d, legs: vec![Leg { i: t, px: o[t], w: 1.0 }], exit_i: t, exit_px: c[t], reason: "close".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ecalg_opgap_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
    }
}
