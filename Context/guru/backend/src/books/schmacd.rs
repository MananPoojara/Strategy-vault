//! Sammy Chua, "Sammy Chua's Day Trade Your Way to Financial Freedom" (Wiley 2005), chapter 9 "Spotting Trends", MACD crossover
//! (printed pp.158-159, PDF pp.167-168; backtest of the same rule Fig. 6.1, p.63); research share Trading Knowledge; catalogue book
//! D041863, audit report authors/catalog-1214/audit-reads/reports/D041863.md. Book id `schmacd`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/schmacd_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["schmacd_x"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Exponential averages use a = 2/(n+1) and are seeded with the first close (EMA 12 and 26) and the first MACD value (EMA 9 of the MACD line); the book gives no seed. (2) The book enters 'only when it closes above the line', so the signal is the bar's close; by default the order is filled at the next open (R4 #838). The option fill = 1 fills at the signal close, not tradable. The stored meaning of fill changed on 25 Dec 2026: before, 0 was the signal close and 1 the next open, so an old saved fill = 0 now gives the next open. (3) A cross = the MACD line is above the signal line now and was at or below it on the previous bar (a sell the mirror); signals are not taken until slow + signal bars (35) have passed, and the position is always in, long or short, reversing on the opposite cross; the very first position is taken at the first cross. (4) Daily bars (the KLAC example). Related cards: jsgsta_macd (Schwager, simple 9-day signal line) and lkqts_macd (MACD 12/26/9 crossover, another book). The book's other MACD signals (histogram slope, divergence, over-bought and over-sold) are separate rules and are not coded. No stop is printed for this rule.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "schmacd_x", name: "Chua MACD (12, 26, 9) crossover, stop and reverse: buy when MACD closes above its signal line, sell and sell short when it closes below", group: "Day Trade Your Way to Financial Freedom (MACD crossover)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "F|\"Calculate a 12-period EMA of the closing prices. Calculate a 26-period EMA ... Subtract ... MACD line. Calculate a 9-period EMA of the MACD line ... signal line.\" (p.158)",
            "E|\"A buy signal is generated when the MACD line crosses over the signal line from below to close above the signal line ... Only when it closes above the line will the entry be triggered.\" (p.159)",
            "X|\"A sell order is triggered only when the MACD line crosses the signal line and closes below it. This indicates a sell-to-close or sell-short-to-open position.\" (p.159); while the MACD line stays on one side, do not enter or exit"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "schmacd_x").then_some(("schmacd_x", "Chua MACD crossover", "MACD 12/26/9, stop and reverse"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("fast", "Fast EMA days (12)", 12., 2., 50., 1.), p("slow", "Slow EMA days (26)", 26., 5., 100., 1.), p("sig", "Signal EMA days (9)", 9., 2., 50., 1.),
        crate::connors::fill_param()])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for i in 0..v.len() { o.push(if i == 0 { v[0] } else { o[i - 1] + a * (v[i] - o[i - 1]) }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (f, s, sg) = (g("fast").round().max(2.) as usize, g("slow").round().max(3.) as usize, g("sig").round().max(2.) as usize);
    let (ef, es) = (ema(&x.c, f), ema(&x.c, s));
    let macd: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sl = ema(&macd, sg);
    let warm = s + sg;
    let mut tgt = vec![0i8; x.c.len()];
    for t in 1..x.c.len() {
        tgt[t] = tgt[t - 1];
        if t < warm { continue; }
        let (d, d0) = (macd[t] - sl[t], macd[t - 1] - sl[t - 1]);
        if d > 0. && d0 <= 0. { tgt[t] = 1; } else if d < 0. && d0 >= 0. { tgt[t] = -1; }
    }
    Some(target_trades(x, &tgt, from, to, false, "opposite crossover"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_on_each_crossover() {
        let r: Vec<Row> = (0..800).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 7.).sin() + 4. * (f / 2.1).cos() + 0.02 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schmacd_x", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir); }
        assert!(run("schmacd_y", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "schmacd" && reviewed(def.id),
    label: "Chua's MACD crossover is shown on a daily US stock (KLAC); it runs on stocks, indices and ETFs, US and India.",
    basis: "Sammy Chua, Day Trade Your Way to Financial Freedom, ch.9 pp.158-159 and Fig. 6.1; independent check authors/catalog-1214/K2w/schmacd_ref.py",
};
