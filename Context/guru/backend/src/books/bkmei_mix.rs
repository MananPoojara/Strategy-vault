//! Lane K5 (R4 #1037 row 453 and R4 #1055 rows 837/838, 28 Dec 2026): Bodie, Kane & Marcus, Essentials of Investments, 5th ed. (2003; catalogue D053741),
//! the Vanguard life-cycle box on PDF p.610. Book id `bkmei` (the confidence-index card of the same book is in bkmei.rs). Options add the age tables Dick Davis prints (D057475 pp.343, 392-393). Runs on the rotation account.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bkmei";
pub const ID: &str = "bkmei_age_mix";

/// The order is the `mix` parameter.
const TABLES: &[&[(&str, f64)]] = &[
    &[("SPY", 70.), ("AGG", 15.), ("BIL", 15.)],                 // Vanguard, 20s-40s
    &[("SPY", 50.), ("AGG", 25.), ("BIL", 25.)],                 // Vanguard, 50s
    &[("SPY", 40.), ("AGG", 30.), ("BIL", 30.)],                 // Vanguard, retired
    &[("VTI", 65.), ("VNQ", 10.), ("AGG", 20.), ("BIL", 5.)],    // Malkiel table 7.17, mid-twenties
    &[("VTI", 55.), ("VNQ", 10.), ("AGG", 30.), ("BIL", 5.)],    // late thirties to early forties
    &[("VTI", 45.), ("VNQ", 12.5), ("AGG", 37.5), ("BIL", 5.)],  // mid-fifties
    &[("VTI", 25.), ("VNQ", 15.), ("AGG", 50.), ("BIL", 10.)],   // late sixties and beyond
    &[("SPY", 100.)],                                            // XTF target date, young
    &[("SPY", 50.), ("AGG", 50.)],                               // XTF, at 65
    &[("SPY", 20.), ("AGG", 80.)],                               // XTF, 20 years after retirement
];
const SERIES: &[&str] = &["ETF_VTI.Open", "ETF_VTI.Close", "ETF_BIL.Open", "ETF_BIL.Close"];

fn table(p: &Params) -> &'static [(&'static str, f64)] { TABLES[(p.get("mix").copied().unwrap_or(0.).max(0.) as usize).min(TABLES.len() - 1)] }
pub fn funds(p: &Params) -> Vec<&'static str> { table(p).iter().map(|f| f.0).collect() }
pub fn weights(p: &Params) -> Vec<f64> { table(p).iter().map(|f| f.1 / 100.).collect() }

const NOTE: &str = "[Unverified] Bodie, Kane and Marcus print a Vanguard box (\"In the Vanguard\", summer 1993; PDF p.610): in your 20s, 30s and 40s 65-75 % stocks and 25-35 % bonds and money market, in your 50s perhaps 50 % stocks, once retired about 60 % bonds and money market and 40 % stocks; rebalance by moving money from the funds that did well to those that lag. Labelled choices: (1) 70 % inside the 65-75 % range, (2) bonds and money market split half and half (AGG and BIL), (3) rebalance at each calendar year's last close, (4) SPY, AGG, BIL as the instruments. Each option holds one age's mix for the whole test: the account does not grow older. Options from The Dick Davis Dividend: Malkiel's age table 7.17 (p.343; its stocks, partly small and foreign, are all taken as VTI, real estate VNQ, bonds AGG, cash BIL) and XTF's target-date path (pp.392-393: 100 % stocks young, half at 65, 20 % twenty years later, the rest bonds; real estate not split out). The band option trades back only when a fund is more than 5 points off target (Davis p.295). ETFs from the vault (BIL and VTI to 4 September 2020), price only, so dividends and interest are missing and BIL earns about nothing. No result is compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Age-based mix: stocks, bonds and money market by age, restored yearly (Vanguard box)",
        group: "Essentials of Investments \u{b7} Chapter 17", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "E|\"A portfolio mix of 65-75% stocks and 25-35% bonds and money market investments would seem reasonable\" in your 20s, 30s and 40s; in your 50s \"trimming stocks (perhaps to 50%)\"; retired, \"some 60%\" in bonds and money market funds and 40 % stocks (PDF p.610)",
            "X|\"Moving assets from high-performing funds to those that may be lagging\": brought back to the weights at each calendar year's last close"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Age-based asset mix", "fixed weights by age, yearly restore")) }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "mix", label: "Age: 0 = Vanguard 20s-40s, 1 = 50s, 2 = retired; Malkiel 3 = mid-20s, 4 = about 40, 5 = mid-50s, 6 = late 60s+; XTF 7 = young, 8 = 65, 9 = 85", def: 0., min: 0., max: (TABLES.len() - 1) as f64, step: 1. },
        ParamDef { key: "band", label: "Restore: 0 = every year end, 1 = only when a fund is more than 5 points off target (a fifth of a target of 10 % or less)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "fill", label: "Fill: 0 = the year's last close, 1 = the next session's open", def: 0., min: 0., max: 1., step: 1. }])
}

/// The rotation account runs this card; there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn every_age_mix_adds_to_100() {
        for t in super::TABLES { assert!((t.iter().map(|f| f.1).sum::<f64>() - 100.).abs() < 1e-9); }
    }
}
