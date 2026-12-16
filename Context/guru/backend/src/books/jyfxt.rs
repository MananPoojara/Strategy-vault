//! Jimmy Young, 'FXTE Trade Tactics Coaching Course Manual' (research share Trading Courses,Seminars,Videos/Jimmy Young - FXTE Trade Tactics Coaching Course Manual (fxte.com), Workbook pp.39-42):
//! 'EURUSD long-term trading system No. 1': 60-period daily simple moving average with a 100-point penetration filter, stop and reverse.
//! Book id `jyfxt`. Lane K1 (Q565 sample, row 253). Independent reference authors/conv-1123/K1/q565/jyfxt_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jyfxt";
const ID: &str = "jyfxt_sma60";

const NOTE: &str = "[Declared adaptation (R4 #340) + 2 card-specific unstated choices] The manual prints: 'Begin with a daily EURUSD chart ... Add a 60-period simple moving average. Use a 100-point penetration filter. Buy when price reaches 100 points above the moving average. Sell out and go short when price reaches 100 points below the moving average (SAR - stop and reverse).' Adaptation: spot EUR/USD is not held, so it runs on the Norgate Euro FX futures continuous contract (&6E, back-adjusted); 100 points = 0.0100. Choices: (1) the level for a day is the average of the 60 completed days before it plus or minus 0.0100, worked as a stop through the day (fill at the level, or the open if it gapped past); (2) the first side is the first level reached (a first day that reaches both is skipped), and at most one order a day. The second long-term system (Fibonacci retracements with 3-bar reversals) needs judgement and is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Young 60-day average with a 100-point penetration filter on the euro: stop and reverse", group: "Young · FXTE Trade Tactics Coaching", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Begin with a daily EURUSD chart. Add a 60-period simple moving average. Use a 100-point penetration filter.\" (Workbook p.40)",
            "E|\"Buy when price reaches 100 points above the moving average.\"",
            "X|\"Sell out and go short when price reaches 100 points below the moving average (SAR - stop and reverse).\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jyfxt_sma60", "Young 60-day average penetration", "moving average with a point filter")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("len", "Days in the moving average (printed 60)", 60., 10., 200., 5.), p("filter", "Penetration filter, points of 0.0001 (printed 100)", 100., 0., 400., 10.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, band) = (g("len", 60.).round().max(1.0) as usize, g("filter", 100.) * 0.0001);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    for t in from.max(n)..=to {
        let avg = c[t - n..t].iter().sum::<f64>() / n as f64;
        let (up, dn) = (avg + band, avg - band);
        let side = cur.map_or(0.0, |q| q.0);
        let long = side <= 0.0 && h[t] >= up - 1e-9;
        let short = side >= 0.0 && l[t] <= dn + 1e-9;
        if long == short { continue; } // neither, or (flat only) both on the first day
        let (d, px) = if long { (1.0, o[t].max(up)) } else { (-1.0, o[t].min(dn)) };
        if let Some((q, e, ep)) = cur { out.push(Trade { dir: q, legs: vec![Leg { i: e, px: ep, w: 1.0 }], exit_i: t, exit_px: px, reason: "Reversal".into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((d, t, px));
    }
    if let Some((q, e, ep)) = cur { out.push(Trade { dir: q, legs: vec![Leg { i: e, px: ep, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jyfxt_alternates() {
        let r = super::super::sctraub::tests::bars(600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
