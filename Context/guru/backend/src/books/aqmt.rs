//! Christian Dunis, Jason Laws and Patrick Naïm (eds), "Applied Quantitative Methods for Trading and Investment" (Wiley 2003; book id `aqmt`; catalogue row D057754;
//! OCR text read), chapter 6 section 6.4.6 (printed p.203-204): EMA_x(r, t_n) = mu EMA_x(r, t_n-1) + (1 - mu) x_n, mu = r/(r+1), initialised with the first
//! element EMA_x(r, t_1) = x_1 (eq. 6.10-6.12); trading rule "If x(t_n) > EMA_x(r, t_n) go long (or stay long); If x(t_n) < EMA_x(r, t_n) go short (or stay short)",
//! the EMA "50 days or mu = 0.96". The book tests USD-DEM and four other spot exchange rates (Table 6.4); the volatility-filter variant needs Markov-switching estimates and is not coded.
//! Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/aqmt_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "aqmt";
const ID: &str = "aqmt_ema50";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated choices (#339/#400)] The book trades spot exchange rates (USD-DEM and four others, 0.00025 DEM per trade) and prints Table 6.4 results on that data, which the vault does not hold, so no printed figure is compared (R4 #368); here a price index is traded at a fixed unit. The EMA is the printed recursion with mu = 0.96 (the book's '50 days or mu = 0.96', option mu) initialised with the first close of the series (eq. 6.12). (1) The signal uses the close of the day and the position is taken or reversed at that close. (2) A close equal to the EMA keeps the position. (3) The first position is taken on the first run day the close is not equal to the EMA and a position at the last bar is marked at that close; no costs. The volatility-filter variant is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Dunis/Laws/Naim: long above the EMA (mu 0.96), short below, always in", group: "Applied Quantitative Methods for Trading and Investment", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"If x(tn) > EMAx(r, tn) go long (or stay long)\"; \"If x(tn) < EMAx(r, tn) go short (or stay short)\" (section 6.4.6.3)",
        "F|EMA recursion EMAx(r, tn) = mu EMAx(r, tn-1) + (1 - mu) xn, mu = r/(r+1), initialised with x1; \"50 days or mu = 0.96\"",
        "X|Reverse at the close on which the price crosses the EMA (always in the market)",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("aqmt", "EMA trading model", "Price versus EMA, always in")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("mu", "EMA decay mu (0.96, the book's 50 days)", 0.96, 0.5, 0.995, 0.005)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let mu = p.get("mu").copied().unwrap_or(0.96).clamp(0.0, 0.999);
    let c = &x.c;
    let mut ema: Vec<f64> = Vec::with_capacity(c.len());
    for (i, &v) in c.iter().enumerate() { ema.push(if i == 0 { v } else { mu * ema[i - 1] + (1. - mu) * v }); }
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    let close_out = |out: &mut Vec<Trade>, e: usize, d: f64, t: usize, why: &str, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] });
    for t in from..=to {
        let want = if c[t] > ema[t] { 1. } else if c[t] < ema[t] { -1. } else { pos.map_or(0., |q| q.1) };
        match pos {
            Some((e, d)) if d != want => { close_out(&mut out, e, d, t, "price crossed the EMA", false); pos = Some((t, want)); }
            None if want != 0. => pos = Some((t, want)),
            _ => {}
        }
    }
    if let Some((e, d)) = pos { close_out(&mut out, e, d, to, "open", true); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aqmt_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
