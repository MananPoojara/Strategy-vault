//! Zihao Zhang and Stefan Zohren, "Deep Learning in Quantitative Trading" (Cambridge Elements, 2025; book id `dlqt`; catalogue row D060593; text layer), Chapter 5
//! (printed p.81-82, equations 72-74): the moving-average crossover divergence benchmark Y_t(S,L) = MACD(t,S,L) = EWMA(t,S) - EWMA(t,L), EWMA(t,S) = alpha p_t + (1 - alpha) EWMA(t-1,S),
//! alpha = 2/(S+1); "we can further improve the signal by combining multiple MACD signals" so that the position follows the sum over k = 1..3 of Y_t(S_k, L_k) with S_k in {8, 16, 32} and L_k in {24, 48, 96} days;
//! long if the signal is positive, short if negative (the trend-following benchmarks). The 12-month time-series momentum rule (eq. 71) is the live card aqrtf_tsmom_12m's calculation and the deep momentum networks are trained models: not coded here.
//! Lane K3 (15 Dec 2026). Reference authors/conv-1123/K3/dlqt_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dlqt";
const ID: &str = "dlqt_macd3";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated choices (#339/#400)] The book scales positions to a volatility target across futures (eq. 71) and prints the MACD benchmark's results for its own futures portfolio (Chapter 5 tables, not comparable here, R4 #368); here one index is traded at a fixed unit, sign of the summed MACD signals only. (1) Equation 74 prints only \"for example, Sk in {8,16,32} and Lk in {24,48,96} days\" as two sets and says a final position \"could be decided according to\" the sum: the card pairs the k-th short with the k-th long ((8,24), (16,48), (32,96)) and uses those example values as defaults (options s1..l3). (2) The sign rule is the one printed for the SMA signal of equation 72 (\"we long if Yt > 0 and short if Yt < 0\") and the p.81 sentence \"we use Yt to indicate trading directions in a more general case\", carried over to the summed MACD signal. (3) The signal uses the close of the day and the position is taken or reversed at that close; a zero signal keeps the position; the three MACDs are summed in price units (eq. 74 prints no normalisation). (4) Computation conventions: the EWMAs are recursive over the full series seeded with the first close (alpha = 2/(S+1)), the first position is taken on the first run day the signal is non-zero and a position at the last bar is marked at that close; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Zhang/Zohren MACD benchmark: sign of the summed MACD(8,24)+MACD(16,48)+MACD(32,96)", group: "Zhang & Zohren · Deep Learning in Quantitative Trading", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "F|\"Yt(S,L) = MACD(t,S,L) = EWMA(t,S) - EWMA(t,L)\", alpha = 2/(S+1) (eq. 73); \"Sk in {8,16,32} and Lk in {24,48,96} days\" summed over k = 1..3 (eq. 74)",
        "E|Long when the summed MACD signal is positive, short when it is negative (\"we long if Yt > 0 and short if Yt < 0\", the trend-following benchmarks, p.81-82)",
        "X|Reverse at the close on which the sign of the summed signal changes",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dlqt", "EMA trading model", "Price versus EMA, always in")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("s1", "Short span 1", 8., 2., 50., 1.), p("l1", "Long span 1", 24., 3., 150., 1.), p("s2", "Short span 2", 16., 2., 50., 1.), p("l2", "Long span 2", 48., 3., 150., 1.), p("s3", "Short span 3", 32., 2., 100., 1.), p("l3", "Long span 3", 96., 3., 300., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let c = &x.c;
    let ema = |n: f64| { let a = 2. / (n + 1.); let mut v: Vec<f64> = Vec::with_capacity(c.len()); for (i, &px) in c.iter().enumerate() { v.push(if i == 0 { px } else { a * px + (1. - a) * v[i - 1] }); } v };
    let pairs = [(g("s1", 8.), g("l1", 24.)), (g("s2", 16.), g("l2", 48.)), (g("s3", 32.), g("l3", 96.))];
    let mut sig = vec![0.0f64; c.len()];
    for (sp, lp) in pairs { let (es, el) = (ema(sp), ema(lp)); for i in 0..c.len() { sig[i] += es[i] - el[i]; } }
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    let close_out = |out: &mut Vec<Trade>, e: usize, d: f64, t: usize, why: &str, open: bool| out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] });
    for t in from..=to {
        let want = if sig[t] > 0. { 1. } else if sig[t] < 0. { -1. } else { pos.map_or(0., |q| q.1) };
        match pos {
            Some((e, d)) if d != want => { close_out(&mut out, e, d, t, "summed MACD changed sign", false); pos = Some((t, want)); }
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
    fn dlqt_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
