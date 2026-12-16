//! David L. Brown and Kassandra Bentley, "All About Stock Market Strategies: The Easy Way to Get Started" (McGraw-Hill 2002),
//! chapter 6 Strategies for Momentum Investing, "Entry strategies" (printed pp.119-121, Figure 6-10; research share
//! USB HDD 2/tRADING KNO-2/David L.Brown - All About Stock Market Strategies; catalogue book D057556). Book id `absms`.
//! Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/absms_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;
use super::msws::rsi;

pub const REVIEWED: &[&str] = &["absms_rsi9_50"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] A 9-bar Wilder RSI on daily closes (the shared engine RSI: averages seeded with the mean of the first 9 changes). Buy at the close of the bar on which the RSI crosses above the 50 line (the previous close at or below 50, this close above); sell at the close of the bar on which it crosses below (previous at or above 50, this below). The book says the reverse of the entry signal is the exit and that a quick loss on a failed trade should be taken, not a stop. Long only (the book's investor buys stocks); one position; the first trade starts at the first cross inside the window. The 14/5 Stochastics version of the same 50 percent rule (Alvim) has no printed smoothing and is not coded. The book shows AmeriCredit (ACF) as its example and prints no statistics.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "absms_rsi9_50", name: "Brown/Bentley momentum: buy when the 9-bar Wilder RSI crosses above 50, sell when it crosses below", group: "All About Stock Market Strategies (ch.6 momentum investing)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "absms", rules: &[
            "E|\"A 9-bar Wilder RSI gives similar signals to the Stochastics index, with a buy signal when the RSI crosses above the 50 percent line and a sell signal when it crosses below that line.\" (Figure 6-10, p.121)",
            "X|\"Most momentum investors use the reverse of their entry signal or a breakdown of the upward trendline ... Our advice is to take the quick loss ... So listen to your exit signals.\" (p.121)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "absms_rsi9_50").then_some(("absms_rsi9_50", "Brown/Bentley RSI(9) 50 line", "9-bar, 50"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("n", "Wilder RSI length (9 bars)", 9., 2., 40., 1.), p("line", "Signal line (50 percent)", 50., 30., 70., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (n, line) = (g("n").round().max(2.) as usize, g("line"));
    let r = rsi(&x.c, n);
    let mut tgt = vec![0i8; x.c.len()];
    for i in 1..x.c.len() {
        tgt[i] = tgt[i - 1];
        if r[i].is_nan() || r[i - 1].is_nan() { continue; }
        if r[i - 1] <= line && r[i] > line { tgt[i] = 1; }
        else if r[i - 1] >= line && r[i] < line { tgt[i] = 0; }
    }
    Some(target_trades(x, &tgt, from, to, false, "RSI crossed below the line"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_on_the_cross_above_and_sells_on_the_cross_below() {
        let r: Vec<Row> = (0..600).map(|i| { let f = i as f64; let c = 100. + 6. * (f / 9.).sin() + 2. * (f / 2.3).cos();
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1., low: c - 1., close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("absms_rsi9_50", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let q = rsi(&x.c, 9);
        assert!(t.len() > 10 && t.iter().all(|z| z.dir > 0.));
        for z in &t { let e = z.legs[0].i; assert!(q[e - 1] <= 50. && q[e] > 50.); if !z.open { assert!(q[z.exit_i - 1] >= 50. && q[z.exit_i] < 50.); } }
        assert!(run("absms_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "absms" && reviewed(def.id),
    label: "Brown and Bentley's momentum investing rules are for stocks; they run on stocks, indices and ETFs, US and India.",
    basis: "David L. Brown and Kassandra Bentley, All About Stock Market Strategies (McGraw-Hill 2002), ch.6 printed pp.119-121 (Figure 6-10); independent check authors/catalog-1214/K2w/absms_ref.py",
};
