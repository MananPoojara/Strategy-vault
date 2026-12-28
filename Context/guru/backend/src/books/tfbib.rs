//! Andrew Abraham, "The Trend Following Bible" (Wiley 2013; catalogue row D012234). Book id `tfbib`. Ch.6 Trend Breakouts (pdf pp.138, 142-155): "Buy the 20-day high and sell the 10-day low" with "a 20-day high with a 10-day low as the breakout for a buy and vice versa for a sell"; "For a buy, I want the MACD to be above the zero
//! line and positively increasing"; "my initial hard stop is the 10-day low" and the ATR trailing stop (39 periods) takes over once the trade moves away from it. Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "tfbib";
const ID: &str = "tfbib_breakout";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] The book's price floor is printed but not applied: it would not short a stock below $20 or buy one under $10 at the price of that day, and the held US stock prices are split-adjusted, so the test cannot be made honestly. This is a stated deviation. Printed (Ch.6, pdf pp.138, 142-155): buy the 20-day high and sell the 10-day low (shorts mirror: sell the 20-day low, protect at the 10-day high); the MACD must be above zero and positively increasing for a buy (below zero and decreasing for a sell); the initial hard stop is the 10-day low, held 'in stone' until an ATR trailing stop (39 periods) is higher. Chosen: (1) the MACD is the standard 12/26 line (the book gives no parameters) and 'increasing' means above its value the bar before the signal; (2) fills: a buy stop at the highest high of the previous 20 days (the open when it gaps over), the hard stop at the lowest low of the previous 10 days as of the entry, the exit stop the larger of the hard stop and the rolling lowest low of the previous 10 days, taken at its level or the open when the bar gaps through it, and the entry bar's own low can stop the trade out; (3) the ATR trailing stop multiple is not printed anywhere, so the trail is off by default and the option `am` turns it on (a multiple of the 39-day Wilder ATR below the highest high since entry); (4) the book's market-ranking step (rate of change over 2, 5 and 7 weeks), its risk caps and the 1 percent position sizing are not applied: one market at a time, one position, full-size returns on the entry price (declared; the IBD50 stock list and the futures universe are not used, R4 #340). Long and short. No costs. Near-twins: atmcsa_bo20 (close-based currency breakout) and atm03 (Donchian cards) have no MACD zero-and-rising filter with the 10-day-low hard stop.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trend Breakout: 20-day high / 10-day low Donchian with a MACD above-zero-and-rising filter, 10-day-low hard stop", group: "Trend breakouts", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"For a buy, I want the MACD to be above the zero line and positively increasing. For a sell, I want the MACD to be below the zero line and negatively decreasing\" (pdf pp.145, 149)",
            "E|\"Buy the 20-day high and sell the 10-day low\" (pdf p.143); a 20-day low is the sell",
            "X|\"my initial hard stop is the 10-day low\"; an ATR trailing stop takes over once it is higher (pdf pp.152-155)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("tfbib", "Abraham Trend Breakout", "20-day breakout with MACD filter and 10-day stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("en", "Entry breakout length, days (book 20)", 20., 10., 60., 5.), p("ex", "Exit length, days (book 10)", 10., 5., 30., 5.), p("am", "ATR trailing multiple (not printed; 0 = off)", 0., 0., 6., 0.5)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> { let k = 2. / (n as f64 + 1.); let mut o = vec![f64::NAN; v.len()]; let mut e = v[0]; for i in 0..v.len() { e = if i == 0 { v[0] } else { e + k * (v[i] - e) }; o[i] = e; } o }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (en, ex, am) = (g("en", 20.).round() as usize, g("ex", 10.).round() as usize, g("am", 0.));
    let n = to + 1;
    let (e12, e26) = (ema(&x.c[..n], 12), ema(&x.c[..n], 26));
    let macd: Vec<f64> = (0..n).map(|i| e12[i] - e26[i]).collect();
    let mut atr = vec![f64::NAN; n]; // Wilder 39
    let tr = |i: usize| (x.h[i] - x.l[i]).max((x.h[i] - x.c[i - 1]).abs()).max((x.l[i] - x.c[i - 1]).abs());
    if n > 40 { atr[39] = (1..=39).map(tr).sum::<f64>() / 39.; for i in 40..n { atr[i] = (atr[i - 1] * 38. + tr(i)) / 39.; } }
    let hh = |i: usize, k: usize| x.h[i + 1 - k..=i].iter().cloned().fold(f64::MIN, f64::max);
    let ll = |i: usize, k: usize| x.l[i + 1 - k..=i].iter().cloned().fold(f64::MAX, f64::min);
    let mut out = Vec::new();
    let mut free = from;
    let start = from.max(en.max(ex) + 2).max(60);
    let mut t = start;
    while t <= to {
        if t < free { t += 1; continue; }
        // t = entry bar; the signal levels use the previous bars only
        let (hi, lo) = (hh(t - 1, en), ll(t - 1, en));
        let up = macd[t - 1] > 0. && macd[t - 1] > macd[t - 2];
        let dn = macd[t - 1] < 0. && macd[t - 1] < macd[t - 2];
        let side = if up && x.h[t] >= hi { 1. } else if dn && x.l[t] <= lo { -1. } else { t += 1; continue };
        let ep = if side > 0. { x.o[t].max(hi) } else { x.o[t].min(lo) };
        let hard = if side > 0. { ll(t - 1, ex) } else { hh(t - 1, ex) };
        let (mut ext, mut j) = (if side > 0. { x.h[t] } else { x.l[t] }, t);
        let mut done: Option<(usize, f64, &str)> = None;
        while j <= to {
            let roll = if side > 0. { ll(j - 1, ex) } else { hh(j - 1, ex) };
            let mut stop = if side > 0. { hard.max(roll) } else { hard.min(roll) };
            if am > 0. && atr[j - 1].is_finite() { let tr_ = if side > 0. { ext - am * atr[j - 1] } else { ext + am * atr[j - 1] }; stop = if side > 0. { stop.max(tr_) } else { stop.min(tr_) }; }
            let hit = if side > 0. { x.l[j] <= stop } else { x.h[j] >= stop };
            if hit { let px = if j == t { stop } else if side > 0. { x.o[j].min(stop) } else { x.o[j].max(stop) }; done = Some((j, px, "stop")); break; }
            if side > 0. { ext = ext.max(x.h[j]); } else { ext = ext.min(x.l[j]); }
            j += 1;
        }
        match done {
            Some((jj, px, w)) => { out.push(day_trade(side, t, ep, jj, px, w, "stop", false)); free = jj + 1; t = jj + 1; }
            None => { out.push(day_trade(side, t, ep, to, x.c[to], "open", "stop", true)); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tfbib_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
