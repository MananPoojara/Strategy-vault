//! Barberis and Thaler, "A Survey of Behavioral Finance" (Handbook of the Economics of Finance 1B, ch.18; catalogue row D044735), pdf p.510-511. Book id `brbthl`.
//! The De Bondt-Thaler long-term reversal as the survey states it: 3-year ranking, 3-year hold (dbthl is Damodaran's 1-year / 60-month version). Runs on the basket account (books::rotation). Lane K2.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "brbthl";
const NOTE: &str = "[4 counted unstated choices (#339, #517)] Printed (Barberis and Thaler, A Survey of Behavioral Finance, pdf p.510, quoting De Bondt and Thaler 1985): \"Every three years from 1926 to 1982, De Bondt and Thaler (1985) rank all stocks traded on the NYSE by their prior three year cumulative return and form two portfolios: a winner portfolio of the 35 stocks with the best prior record and a loser portfolio of the 35 worst performers. They then measure the average return of these two portfolios over the three years subsequent to their formation.\" The loser portfolio beats the winner portfolio by almost 8 percent a year (p.511). Counted readings: (1) the formation month is December (that a portfolio is formed every three years, counted from 1926, is the book's; the month is not printed); (2) equal weight; (3) bought once and held, sold at the close of the 36th month-end (the printed three years read as 36 month-ends); (4) only the 35 losers are bought: the winner portfolio is the comparison, not a short side. Declared adaptation (#340): every stock ever in the S&P 500 with prices in the vault in place of the NYSE 1926-1982. Membership dates are unknown, so stocks are ranked also before they joined the index, and only some former members have price files: past losers that later recovered are over-represented. A stock whose price file ends early is sold at its last real close and its cash waits for the next formation (10 of the 35 bought in 1998; 3 to 14 in the other portfolios). Formations on the default run: December 1998, 2001, 2004, 2007, 2010, 2013, 2016 and 2019 (ranking needs 36 months of history, prices start 1993), so the result rests on 8 portfolios, 280 trades. Convention, not counted: ranking and buy on the same December close. Price only, no dividends, no costs. The printed 8 percent a year is a winner-loser difference and is not compared with this long-only account.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "brbthl_losers35", name: "De Bondt-Thaler losers: the 35 worst three-year stocks held three years", group: "Ch 18 · Long-term reversals", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"rank all stocks traded on the NYSE by their prior three year cumulative return\" (p.510): 36-month price change",
            "E|Every three years buy the 35 worst performers (p.510)",
            "X|\"over the three years subsequent to their formation\" (p.510): sell after 36 months",
        ],
        notes: NOTE, claim: claim("one portfolio every three years", "n/a", "losers beat winners by almost 8 percent a year", "36 months", "NYSE 1926-1982 (quoted p.510-511)") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "brbthl_losers35").then_some(("brbthl_reversal", "De Bondt-Thaler long-term reversal", "35 stocks, 36-month loss, 36-month hold")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "brbthl_losers35").then(|| vec![
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}
/// The basket account runs brbthl_losers35 (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_live_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("brbthl_") && s.book == super::BOOK && super::family_of(s.id).is_some());
        }
    }
}
