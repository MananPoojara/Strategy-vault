//! Frank J. Fabozzi, Sergio M. Focardi & Petter N. Kolm, "Quantitative Equity Investing: Techniques and Strategies" (Wiley 2010; catalogue row D001246). Book id `fqmom`.
//! The momentum factor long-short sort (pdf 507 factor definition, pdf 291-292 sort procedure, pdf 309-312 Exhibits 7.5-7.6 results). The rule ranks a whole stock universe each month and holds a dollar-neutral
//! quintile long-short portfolio, so it needs the multi-stock basket ranking of books::rotation (where cjlmom_r6 and qmgv_fip_mom already run); that configuration is not built yet, so nothing is Live here and `run` returns None. Lane K3 (16 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fqmom";
const XS: &str = "not yet built: the ranking runs in books::rotation on the vault stock baskets (as cjlmom_r6 and qmgv_fip_mom, current and former S&P 500 members on the SPY calendar), and this 11-month-skipping-one quintile sort needs a new configuration there with its own independent reference; the Russell 1000 membership is not held, so a basket run is a declared adaptation with survivorship labelled";
const NOTE: &str = "[3 counted unstated choices (#339), card not runnable] Printed: Momentum = total return of the last 11 months excluding the most recent month (pdf 507), Russell 1000 stocks, Dec 1989 to Dec 2008, monthly, values winsorized at 2.5 and 97.5 percent (does not change ranks); sort the assets, group them into N portfolios (usually 5 or 10), equal-weight each portfolio, the factor-mimicking portfolio is long high-factor and short low-factor stocks in equal dollar amounts (pdf 291-292); the worked sorts use quintiles, long q1 short q5 (pdf 294-297). Published (Exhibit 7.5 Panel A, pdf 309-310): Momentum long-short mean 0.90 percent a month, standard deviation 7.13, t-stat 1.90, max 25.43, min -42.71, 61 percent positive months; cumulative returns in Exhibit 7.6 (pdf 311-312). Unstated, chosen if it is ever run: (1) quintiles; (2) the window is t-12 to t-2 returns (11 months ending one month before the formation date); (3) rebalance on the month-end close and hold one month. Held on a basket engine; not tested.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "fqmom_ls_quintile", name: "Momentum factor long-short quintile sort (11-month return skipping the latest month)", group: "Ch 7 · Factor-mimicking portfolios", session: 0,
        dir: "Long/Short", status: Status::NeedsData(XS), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Momentum = Total return of last 11 months excluding the most returns from the most recent month.\" (pdf 507)",
            "E|Sort the stocks by the factor each month, group into N portfolios (usually 5 or 10) and equal-weight each; go long the high-factor and short the low-factor group in equal dollar amounts (pdf 291-292, 294-297)",
            "X|Re-rank and rebalance monthly (pdf 504); published long-short mean 0.90 percent a month, t-stat 1.90 (Exhibit 7.5, pdf 309-310)",
        ],
        notes: NOTE, claim: claim("monthly Russell 1000 sorts 12/1989-12/2008", "n/a", "0.90 percent a month, t 1.90", "1 month", "12/1989-12/2008, Russell 1000") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "fqmom_ls_quintile").then_some(("fqmom_momentum", "Momentum factor long-short sort", "quintiles, 11-1 months")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("fqmom_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
