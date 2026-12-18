//! Guobuzaite & Teresiene, "Can Economic Factors Improve Momentum Trading Strategies? The Case of Managed Futures during the COVID-19 Pandemic", Economies 9 (2021) 86 (catalogue row D019003, printed pp.103-118, pdf pp.112-127: Eq.1-2 p.116, data and roll rule p.117, Table A1 contract list p.125). Book id `atsmom`.
//! Held: the adaptive time-series momentum rule is printed but its formula is garbled in the scan and conflates two numbers, it needs a 54-contract futures portfolio with daily mark-to-market rebalancing that the single-instrument engine does not run, and more than 4 details are unstated, so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "atsmom";
const WHY: &str = "held: an ENGINE GAP, not missing data (the vault holds most of the 54 Table A1 futures): the engine has no futures-basket account (a volatility-scaled portfolio of many futures rebalanced daily; the basket account in books::rotation trades stocks), and the formula leaves more than 4 details unstated (R4 #339, listed in the note)";
const NOTE: &str = "[Held, 6 counted unstated choices (#339), card not runnable] Printed (pp.116-117, Eq.1-2): adaptive time-series momentum: for each future, the signal is the sign of the past return averaged over the lookbacks 10 to 260 days (written as sgn of a sum of sgn(return over t days) divided by 251, 251 = the number of lookbacks), the position is the signal times 0.4 / (sqrt(261) x sigma) where sigma is the two-day lagged exponentially weighted volatility over a 60-day window with decay factor 0.4 (a decay that the text also calls the way to reach an ex ante volatility of 40 percent per security), the portfolio averages the L assets, marked to market daily, the next contract entered at the close on rolls, 2010-2020. Published: Sharpe and performance figures for the short (1-3 month) and long (9-12 month) factors, not per-trade. Unstated or conflicting: (1) whether the outer sign is applied (the average of signs or its sign); (2) whether every day from 10 to 260 is a lookback or a grid; (3) what the two-day lag applies to; (4) the EWMA decay (0.4 as a decay, which gives a window of a few days, or as a 40 percent target); (5) 251 versus 261 and daily versus annual scaling; (6) costs per contract are not given. The regime-timed version uses a fitted Markov regime-switching model with no thresholds and is not coded. The other seven papers in the issue are econometric studies with no trading rule.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "atsmom_managed_futures", name: "Adaptive time-series momentum on 54 futures (signs averaged over 10-260 day lookbacks, 40 percent volatility scaling)", group: "Futures portfolio momentum", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|54 futures contracts of Table A1 (p.125), daily data 2010-2020, the next contract entered at the close on rolls (pp.116-117)",
            "E|Per future: signal = sign of the past return averaged over lookbacks of 10 to 260 days; position = signal x 0.4 / (sqrt(261) x EWMA volatility over 60 days), equal average over the assets (Eq.1-2, p.116)",
            "X|No stops or targets; the position is re-marked to the signal every day",
        ],
        notes: NOTE, claim: claim("managed-futures factors, 2010-2020", "n/a", "see Table 3 of the paper", "daily", "54 futures, 2010-2020") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "atsmom_managed_futures").then_some(("atsmom", "Adaptive time-series momentum", "54 futures, volatility scaled")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("atsmom_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
