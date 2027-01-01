//! Fontanills & Gentile, The Stock Market Course, pdf p.185-186 (row 2738, R4 #1192): money flows to the currency whose
//! interest rate rises against the others. Run on the five Norgate currency futures against the dollar, on 3-month rates.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const ID: &str = "fgsmc_rate_fx";
const FX: [(&str, &str); 5] = [("&6J", "FX3M_JPY_release"), ("&6B", "FX3M_GBP_release"), ("&6S", "FX3M_CHF_release"), ("&6C", "FX3M_CAD_release"), ("&6E", "FX3M_EUR_release")];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Rates and currencies: long the currency whose rate rises against the dollar's", group: "The flow of capital (pdf p.185-186)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false,
        needs_series: &["FX3M_USD_release", "FX3M_JPY_release", "FX3M_GBP_release", "FX3M_CHF_release", "FX3M_CAD_release", "FX3M_EUR_release"], book: "fgsmc",
        rules: &[
            "F|\"a rise in interest rates can lead to an increase in the value of the dollar\" (pdf p.185)",
            "E|\"if interest rates in one country are higher than other countries, capital will then flow into the country with the higher rates\"; lower rates make its exchange rate fall (pdf p.186)",
            "X|Reverse when the change turns the other way",
        ],
        notes: "[3 unstated choices, UNVERIFIED: no result printed] (1) 3-month interbank rates, each currency against the dollar. (2) Rising = the rate gap is wider than three month ends earlier; narrower = short. (3) Read and filled at the month-end close. Currency futures only; history starts February 1994, where the euro rate starts, for all five. No costs.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("fgsmc_rate_fx", "Fontanills rates and currencies", "Monthly"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from > to || to >= x.c.len() { return Some(vec![]); }
    let own = x.r.first().and_then(|r| FX.iter().find(|c| r.ticker.ends_with(&format!("(Norgate {})", c.0))));
    let (Some((_, own)), Some(usd)) = (own, x.series("FX3M_USD_release")) else { return Some(vec![]) };
    let Some(mine) = x.series(own) else { return Some(vec![]) };
    let ym = |i: usize| &x.r[i].date[..7];
    // the last loaded bar is a month end only when the next bar is in another month
    let ends: Vec<usize> = (0..=to).filter(|&i| x.r.get(i + 1).is_some_and(|n| n.date[..7] != *ym(i))).collect();
    let mut out = vec![];
    let mut cur: Option<(f64, usize)> = None;
    for w in 3..ends.len() {
        let (m, then) = (ends[w], ends[w - 3]);
        if m < from || m >= to { continue; }
        let change = (mine[m] - usd[m]) - (mine[then] - usd[then]);
        // the tolerance keeps float noise from reading an unchanged gap as a turn
        let d = if change > 1e-9 { 1. } else if change < -1e-9 { -1. } else { continue };
        if cur.is_some_and(|c| c.0 == d) { continue; }
        if let Some((old, e)) = cur.replace((d, m)) { out.push(crate::books::lg3k::tr(old, e, x.c[e], m, x.c[m], "rate gap turned", "close", false)); }
    }
    if let Some((d, e)) = cur { out.push(crate::books::lg3k::tr(d, e, x.c[e], to, x.c[to], "open", "close", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn follows_the_change_of_the_rate_gap_not_its_level() {
        let r: Vec<Row> = (1..=8).map(|m| Row { ticker: "Euro (Norgate &6E)".into(), date: format!("2000-{m:02}-28"), open: 1., high: 1., low: 1., close: m as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("FX3M_USD_release".into(), vec![5.; 8]);
        x.extra.insert("FX3M_EUR_release".into(), vec![1., 1., 1., 2., 2., 2., 1., 1.]);
        let t = run(ID, &x, 0, 7, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>(), vec![(1., 3, 6, false), (-1., 6, 7, true)]);
    }
}
