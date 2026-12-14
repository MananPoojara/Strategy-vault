//! Yves Hilpisch, 'Python for Finance: Mastering Data-Driven Finance' (O'Reilly, 2nd ed. 2018; research share Jitin Own Folder/Reference/Documents/Programming/Python for Finance),
//! Chapter 15 'Trading Strategies', 'Simple Moving Averages' and 'Vectorized Backtesting' (printed pp.485-488): SMA(42) against SMA(252) of the daily close, long when the
//! shorter average is above the longer one and short otherwise, shown on Apple stock (AAPL.O, 2010-12-31 to 2018-06-29). Book id `hpfin`.
//! Lane K4 (catalogue 14 Dec 2026, D000739). Independent reference authors/catalog-1214/k4/hpfin_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hpfin";
const ID: &str = "hpfin_sma_42_252";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] The book prints (Chapter 15, printed pp.485-487): SMA1 = 42 and SMA2 = 252 daily closes; 'Go long (= +1) when the shorter SMA is above the longer SMA. Go short (= -1) when the shorter SMA is below the longer SMA' (code: np.where(data['SMA1'] > data['SMA2'], 1, -1)); the position set from today's data 'just before the close' earns tomorrow's return; Apple stock AAPL.O, 2010-12-31 to 2018-06-29, buy-and-hold 4.017148 times and the strategy 5.811299 times (log returns summed, exponentiated). The book's grid search over SMA1 20-60 and SMA2 180-250 ('OUT' ranking) is a curve fit and is not used; its regression, SVM and neural-network strategies are not rules and are not coded. Choices: (1) the order is filled at the close of the bar on which the position changes (the book's position earns the next day's return, so the entry price is that close); (2) simple averages of the daily close taken over the whole series, the first position on the bar with 252 closes (the book drops the earlier rows); (3) a tie of the two averages is short, as in the printed np.where. The book prints no trade list, only the two end multiples for AAPL.O on Refinitiv data. Ours on the US S&P 500 AAPL basket series from 2010-12-31 to 2018-06-29 compounds to 5.8113 against the printed 5.811299 (buy-and-hold 4.0171 against 4.017148). Instrument: the printed instrument is a stock; other actual stocks are an application, not tested by the book.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "SMA(42) / SMA(252) crossover, long and short, always in the market", group: "Hilpisch · Python for Finance", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|SMA1 = 42 and SMA2 = 252 of the daily close (Chapter 15, 'SMA1 = 42, SMA2 = 252', p.486)",
            "E|\"Go long (= +1) when the shorter SMA is above the longer SMA. Go short (= -1) when the shorter SMA is below the longer SMA.\" (p.486)",
            "X|The position reverses whenever the sign of SMA1 - SMA2 changes; the position set from today's data earns tomorrow's return (p.488, note 5)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hpfin_sma", "SMA 42/252 crossover", "moving average crossover")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("sma1", "Shorter average, days (printed 42)", 42., 2., 200., 1.), p("sma2", "Longer average, days (printed 252)", 252., 3., 400., 1.)])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    let mut s = 0.;
    for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (a, b) = (g("sma1", 42.).round().max(1.) as usize, g("sma2", 252.).round().max(2.) as usize);
    if a >= b { return Some(Vec::new()); }
    let c = &x.c;
    let (s1, s2) = (sma(c, a), sma(c, b));
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    for t in from.max(b - 1)..=to {
        let dir = if s1[t] > s2[t] { 1. } else { -1. };
        match cur {
            Some((d, _, _)) if d == dir => {}
            Some((d, e, ep)) => {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "SMA cross".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                cur = Some((dir, t, c[t]));
            }
            None => cur = Some((dir, t, c[t])),
        }
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sma_of_a_ramp() { let v: Vec<f64> = (1..=6).map(|i| i as f64).collect(); let s = sma(&v, 3); assert!(s[1].is_nan() && (s[2] - 2.).abs() < 1e-12 && (s[5] - 5.).abs() < 1e-12); }
    #[test]
    fn hpfin_alternates_and_chains() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
