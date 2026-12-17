//! Jake Bernstein, "Cycles of Profit" (HarperBusiness 1991), chapter 11 "Stochastics and the Dual Exponential Moving Average",
//! sections Calculations and Using the Dual Exponential Moving Average (printed pp.150-151; research share USB HDD 2/tRADING KNO-2/
//! Jack Bernstein - Cycles of Profit; catalogue book D056405). Book id `jbcop`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/jbcop_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["jbcop_dema"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] Two exponential averages of the close with the printed coefficients .213 and .108 (the weight of the new close; each seeded with the first close), the oscillator OSC = EMA(.213) - EMA(.108) (the order of the chart legend 'EXP(CLOSE) .213, .108'), and AUG = a .199 exponential average of OSC (seeded with the first OSC). Signals are closing crossovers: a buy when AUG rises above OSC (AUG - OSC turns from at most 0 to above 0), a sell when AUG falls below OSC, exactly as the text states; the sign convention of 'subtract the smaller from the larger' is not printed, so the option flip = 1 reverses the two signals. Always in the market after the first cross (stop and reverse); fills at the close of the crossover bar. The book's cycle, stochastic and trend-line filters and money management are not rules and are not applied. Bernstein quotes futures, stocks and spreads; indices, ETFs, futures and stocks are a declared application.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "jbcop_dema", name: "Bernstein Dual Exponential Moving Average (.213, .108, .199): buy when the average rises above the oscillator, sell when it falls below", group: "Cycles of Profit (ch.11 DEMA)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "jbcop", rules: &[
            "F|\"I use the following values ... .213 exponential MA, .108 exponential MA, and a .199 exponential MA of the difference of the first two MAs. The result is a two-line indicator that generates buy and sell signals on closing crossovers.\" (p.151)",
            "E|\"When the average value falls below the oscillator value a sell signal occurs. A buy signal occurs when the average value rises above the oscillator value.\" (p.150)",
            "X|the opposite crossover is the exit: a sell signal closes the long and a buy signal closes the short, the system always in (a stop-and-reverse on the closing crossovers, pp.150-151)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "jbcop_dema").then_some(("jbcop_dema", "Bernstein DEMA", ".213 / .108 / .199"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("a1", "First exponential average coefficient (.213)", 0.213, 0.01, 0.9, 0.001), p("a2", "Second exponential average coefficient (.108)", 0.108, 0.01, 0.9, 0.001),
        p("a3", "Coefficient of the average of the oscillator (.199)", 0.199, 0.01, 0.9, 0.001), p("flip", "1 = reverse the two signals", 0., 0., 1., 1.)])
}

fn ema(v: &[f64], a: f64) -> Vec<f64> {
    let mut o = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { o[i - 1] + a * (x - o[i - 1]) }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (a1, a2, a3, flip) = (g("a1"), g("a2"), g("a3"), g("flip") >= 0.5);
    let (f, s) = (ema(&x.c, a1), ema(&x.c, a2));
    let osc: Vec<f64> = f.iter().zip(&s).map(|(a, b)| a - b).collect();
    let avg = ema(&osc, a3);
    let mut tgt = vec![0i8; x.c.len()];
    for i in 1..x.c.len() {
        tgt[i] = tgt[i - 1];
        let (d0, d1) = (avg[i - 1] - osc[i - 1], avg[i] - osc[i]);
        let (up, dn) = (d0 <= 0. && d1 > 0., d0 >= 0. && d1 < 0.);
        if up { tgt[i] = if flip { -1 } else { 1 }; } else if dn { tgt[i] = if flip { 1 } else { -1 }; }
    }
    Some(target_trades(x, &tgt, from, to, false, "opposite crossover"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_on_each_crossover_of_the_two_lines() {
        let r: Vec<Row> = (0..600).map(|i| { let f = i as f64; let c = 100. + 6. * (f / 9.).sin() + 2. * (f / 2.3).cos();
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1., low: c - 1., close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jbcop_dema", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for w in t.windows(2) { assert!(w[0].dir != w[1].dir && w[0].exit_i == w[1].legs[0].i); }
        assert!(run("jbcop_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "jbcop" && reviewed(def.id),
    label: "Bernstein's dual exponential moving average is for futures, stocks and spreads; it runs on futures, stocks, indices and ETFs as a declared application.",
    basis: "Jake Bernstein, Cycles of Profit (HarperBusiness 1991), ch.11 printed pp.150-151; independent check authors/catalog-1214/K2w/jbcop_ref.py",
};
