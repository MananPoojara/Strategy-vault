//! John Magee (new edition by W.H.C. Bassetti), "The Introduction to the Magee System of Technical Analysis" (St. Lucie Press 2001; catalogue row D055460; the same rule, Ch.36 Fig.227 pdf p.557 of Edwards, Magee and Bassetti, is in D012578 and D042147 and is linked here, not recoded). Book id `mgsys`. Ch.8 moving averages (pdf pp.123, 125): "The simplest way is to buy the issue when the price crosses above the moving average and to sell the issue
//! when the price falls below it"; "Using a 150-day moving average on the Dow-Jones Industrials from 1897 to 1986 resulted in a 7% annual advantage over a buy-and-hold strategy ... In 1986, this strategy stopped working." Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "mgsys";
const ID: &str = "mgsys_ma150";

const NOTE: &str = "[3 counted unstated choices (#339/#400)] Printed (Ch.8, pdf pp.123, 125): buy when the price crosses above its 150-day moving average and sell when it falls below it; the book reports a 7 percent annual advantage over buy-and-hold on the Dow Jones Industrials from 1897 to 1986 and that the strategy stopped working in 1986. Chosen: (1) the average is the simple average of closes (the book's basic average, p.121) and the price is the close; (2) the signal is the close crossing the average and the fill is the next open (the book does not say); (3) 'sell' means flat, not short (the book speaks of selling the issue). Run on the held index and ETF daily bars, which start long after 1897, so the book's 1897-1986 result cannot be reproduced and is not compared (declared data-range difference, R4 #340/#368). No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Magee 150-day moving average: long when the close crosses above its 150-day SMA, flat when it falls below", group: "Moving average rules", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The simplest way is to buy the issue when the price crosses above the moving average\" (pdf p.123)",
            "X|\"... and to sell the issue when the price falls below it\" (pdf p.123)",
            "F|\"Using a 150-day moving average on the Dow-Jones Industrials from 1897 to 1986 resulted in a 7% annual advantage over a buy-and-hold strategy\" (pdf p.125)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mgsys", "Magee moving-average rule", "price crossing its 150-day average, long or flat")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "n", label: "Moving average length, days (book 150)", def: 150., min: 20., max: 300., step: 10. },
        ParamDef { key: "short", label: "1 = the short side only: short below the average, cover on the close above it (Kelly, Trade Your Way to Wealth: 50 weeks = 250 days)", def: 0., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let nn = p.get("n").copied().unwrap_or(150.).round() as usize;
    let n = to + 1;
    let short = p.get("short").copied().unwrap_or(0.) >= 0.5;
    let side = if short { -1. } else { 1. };
    let mut ma = vec![f64::NAN; n]; let mut s = 0.;
    for i in 0..n { s += x.c[i]; if i >= nn { s -= x.c[i - nn]; } if i + 1 >= nn { ma[i] = s / nn as f64; } }
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    for t in from.max(nn + 1)..to {
        let up = x.c[t] > ma[t] && x.c[t - 1] <= ma[t - 1];
        let dn = x.c[t] < ma[t] && x.c[t - 1] >= ma[t - 1];
        let e = t + 1;
        if pos.is_none() && (if short { dn } else { up }) { pos = Some((e, x.o[e])); }
        else if if short { up } else { dn } { if let Some((ei, ep)) = pos.take() { out.push(day_trade(side, ei, ep, e, x.o[e], if short { "close above the average" } else { "close below the average" }, "open", false)); } }
    }
    if let Some((ei, ep)) = pos { out.push(day_trade(side, ei, ep, to, x.c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mgsys_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1.));
        let s = run(ID, &x, 0, rows.len() - 1, &Params::from([("short".into(), 1.0)])).unwrap();
        assert!(!s.is_empty() && s.iter().all(|t| t.dir == -1.));
    }
}
