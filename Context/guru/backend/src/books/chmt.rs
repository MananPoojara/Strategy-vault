//! Ernest P. Chan, "Machine Trading: Deploying Computer Algorithms to Conquer the Markets" (Wiley 2017), the regression-tree rule for SPY, pdf p.107 (printed p.91):
//! buy at the close when the 2-day return is below 1.53 percent and the 1-day return is below -1.39 percent, short when the 2-day return is at or above 1.53 percent,
//! each held one day; catalogue book D060366, audit report authors/catalog-1214/audit-reads/reports/D060366.md. Book id `chmt`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/chmt_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["chmt_tree"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Returns are simple close-to-close returns (the 1-day return = close / previous close - 1, the 2-day return = close / close two days back - 1), the book's net-return convention. (2) The price series is the held split-adjusted daily close of SPY, or of any index or ETF it is run on (the book does not say whether dividends are in the returns). (3) Filled at the signal day's own close ('buy SPY at the close'), the exit at the next close. (4) The thresholds are the book's rounded paraphrase, 1.53 and -1.39 percent; the tree prints 0.015314 and -0.0139236. Commission and slippage are the engine's cost model, none applied (R4 #479, labelled, not counted). The book's rule (p.107): a buy at the close when the 2-day return is below 1.53 percent and the 1-day return is below -1.39 percent; a short at the close when the 2-day return is at or above 1.53 percent; each held to the next day's close; the rules are re-read every day, so a repeat signal is another one-day hold. The book's results are a CAGR of 28.8 percent with a Sharpe ratio of 1.5 on the training set (22 Dec 2004 - 15 Sep 2009) and a CAGR of 3.9 percent with a Sharpe ratio of 0.5 on the test set (16 Sep 2009 - 2 Jun 2014); the gate row sets our SPY figures beside them (R4 #368, #370).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "chmt_tree", name: "Chan regression-tree rule on SPY: buy when the 2-day return is under 1.53% and the 1-day return under -1.39%, short when the 2-day return is 1.53% or more, hold one day", group: "Machine Trading (regression tree, p.107)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "chmt", rules: &[
            "F|Predictors are the previous returns with lookbacks of 1, 2, 5 and 20 days; \"the sequence is x2 < 0.015314, x1 < -0.00244162, x1 < -0.0139236, which we can paraphrase as ret2 < 1.53% and ret1 < -1.39%\" (p.107)",
            "E|\"This can be used as a ready-made trading rule for buying SPY\"; the single inequality \"ret2 >= 1.53%\" \"can be used as a trading rule for shorting SPY\" (p.107)",
            "X|\"If we buy SPY at the close and hold it one day according to the long rule, and short SPY and hold it one day according to the short rule, we obtain a CAGR of 28.8 percent with a Sharpe ratio of 1.5 on the training set, and a CAGR of 3.9 percent with a Sharpe ratio of 0.5 on the test set.\" (p.107)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "chmt_tree").then_some(("chmt_tree", "Chan SPY regression-tree rule", "2-day and 1-day return thresholds"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("ret2", "2-day return threshold (0.0153)", 0.0153, 0.002, 0.05, 0.0005), p("ret1", "Buy only if the 1-day return is under (-0.0139)", -0.0139, -0.05, -0.002, 0.0005)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (t2, t1) = (g("ret2"), g("ret1"));
    let c = &x.c;
    let mut out = vec![];
    for t in from.max(2)..to {
        let (r1, r2) = (c[t] / c[t - 1] - 1., c[t] / c[t - 2] - 1.);
        let d = if r2 < t2 && r1 < t1 { 1. } else if r2 >= t2 { -1. } else { continue };
        out.push(mk(d, t, c[t], "close", t + 1, c[t + 1], "one-day hold", false, t));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_the_dip_shorts_the_two_day_rally_and_holds_one_day() {
        let mut st = 99u64; let mut c = 100.;
        let r: Vec<Row> = (0..1500).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64; c *= 1. + (u - 0.5) * 0.06;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c, high: c * 1.01, low: c * 0.99, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("chmt_tree", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { let i = z.legs[0].i; assert_eq!(z.exit_i, i + 1); let r2 = x.c[i] / x.c[i - 2] - 1.; assert!(if z.dir > 0. { r2 < 0.0153 && x.c[i] / x.c[i - 1] - 1. < -0.0139 } else { r2 >= 0.0153 }); }
        assert!(run("chmt_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "chmt" && reviewed(def.id),
    label: "Chan trains the rule on SPY; it runs on the index and ETF daily series, US and India (a declared application of an S&P 500 ETF rule to other indices).",
    basis: "Ernest P. Chan, Machine Trading, p.107 (printed p.91); independent check authors/catalog-1214/K2w/chmt_ref.py",
};
