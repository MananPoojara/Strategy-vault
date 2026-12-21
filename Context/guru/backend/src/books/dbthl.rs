//! Aswath Damodaran, "Investment Fables" (Prentice Hall 2004; catalogue row D058027), ch.8 "The Worst Is Behind You! The Contrarian Story", book p.194-195 (pdf 200-201). Book id `dbthl`.
//! The DeBondt-Thaler loser portfolio the chapter quotes (DeBondt and Thaler, J. Finance 1985): the 35 stocks that fell most over the prior year, bought at each year end and followed for the next
//! sixty months. Runs on the EP5 basket ranking account (books::rotation, dbthl_losers35 is in BASKET_IDS; Mom.annual), US only (R4 #239, #480). Independent reference: authors/conv-1214/K5/dbthl_ref.py. Lane K5.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dbthl";
const NOTE: &str = "[4 counted unstated choices (#339, #517)] Printed (book p.194-195): \"a winner portfolio of 35 stocks, which had gone up the most over the prior year, and a loser portfolio of 35 stocks, which had gone down the most over the prior year, at the end of each year from 1933 to 1978. The returns were estimated for the sixty months following the creation of the portfolios\"; the loser portfolio earned about 30 percent over the market and about 40 percent over the winner portfolio over five years (Figure 8.6, risk-adjusted cumulative abnormal return; the study's universe is NYSE stocks, not given in the book). Declared readings, counted singly: (1) universe = every stock ever in the S&P 500 with prices in the vault (the NYSE universe 1933-1978 is not held; membership dates unknown, a stock is ranked whenever it has prices); (2) equal weight (the book gives no weighting); (3) five overlapping annual cohorts, each one fifth of the account; (4) exit at the close of the 60th month-end after formation (the book says sixty months, not the exit price). Convention, not counted: ranking and buy on the same December close (basket convention, as jtwl, cjlmom, gh52w). Not a choice: the book's winner portfolio and the market benchmark are comparisons, not trades, so only the 35 losers are bought; no short side. Unlike the book's abnormal return the account shows the raw price return of the 35 losers, so the 30 percent figure is not compared. Measured full-history run time (debug build, SPY calendar 1993-2020): 14 s with the basket load, 6 s on a later context (members=1). Price only, no costs. The book itself warns the excess return is overstated by low-priced stocks and transaction costs (p.196).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "dbthl_losers35", name: "DeBondt-Thaler losers: the 35 worst prior-year stocks held 60 months", group: "Ch 8 · The contrarian story", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"a loser portfolio of 35 stocks, which had gone down the most over the prior year, at the end of each year\" (p.194): ranking variable = the stock's price change over the calendar year",
            "E|At each year end buy the 35 worst-performing stocks of the universe (book p.194-195)",
            "X|\"The returns were estimated for the sixty months following the creation of the portfolios\" (p.195): hold each annual portfolio 60 months; \"held for five years\" (p.195)",
        ],
        notes: NOTE, claim: claim("annual portfolios of 35 losers", "n/a", "about 30 percent over the market after five years (risk-adjusted)", "60 months", "1933-1978, NYSE (DeBondt-Thaler, quoted p.194-195)") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "dbthl_losers35").then_some(("dbthl_contrarian", "DeBondt-Thaler loser portfolio", "35 stocks, 12-month loss, 60-month hold")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "dbthl_losers35").then(|| vec![
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}
/// The basket account runs dbthl_losers35 (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_live_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("dbthl_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::Live));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
