//! Zerodha Varsity, "Module 10: Trading Systems" (146 pp.; the pair trading chapters) (catalogue row D000735). Book id `zvts`.
//! Held: the pair rule needs NSE stocks (withheld, R4 #480) and a two-leg spread runner, and the choices (regression window, pair universe, which stock is X, fill) are unstated so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "zvts";
const WHY: &str = "held: the pair rule is defined on NSE stocks (the India stock universe is withheld, R4 #480) and needs a two-leg spread runner with a residual and ADF filter; 4 details are unstated (R4 #339, listed in the note)";
const NOTE: &str = "[Held, 4 counted unstated choices (#339), card not runnable] Printed (pair trading chapters): regress Y on X over a trailing window of about 200 trading days (log or closing prices, the dependent leg chosen by the lower intercept to error ratio); keep the pair only if the ADF test of the residual gives a p-value of 0.05 or lower; each day the trigger is the residual divided by its standard error: go long the pair (buy Y, sell X) at -2.5 and short at +2.5 (\"2 SD, I generally prefer 2.5 SD or thereabouts\"), stop at -3 or +3, target at -1 or +1. The module also sketches a delta-hedged volatility trade, calendar spreads and a ranked momentum portfolio of 10 stocks, each explicitly not the only way, and is not coded. Published: a data sheet of intercept, beta, ADF, standard error and sigma per pair, no trade list. Unstated: (1) the regression window and how often it is recomputed; (2) the candidate pair universe; (3) which stock is X; (4) the fill at the daily close. Held because the vault does not hold the NSE stock universe for this lane (R4 #480). K1 recorded this as rules_not_coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "zvts_pairs_zscore", name: "Varsity pair trading: regress two stocks, trade the residual z-score at plus or minus 2.5, stop at 3, target at 1", group: "Pair trading", session: 0,
        dir: "Long/Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Regress Y on X over about 200 days; keep the pair if the residual ADF p-value is 0.05 or lower",
            "E|Daily residual over its standard error: long the pair at -2.5, short at +2.5",
            "X|Stop at -3 or +3, target at -1 or +1",
        ],
        notes: NOTE, claim: claim("data sheet only", "n/a", "no trade list", "days", "NSE stocks") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "zvts_pairs_zscore").then_some(("zvts", "Varsity pair trading", "residual z-score 2.5")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("zvts_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
