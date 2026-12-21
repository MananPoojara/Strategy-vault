//! Lane K4 (catalogue 22 Dec 2026, D001266): Eric Falkenstein, "Finding Alpha: The Search for Alpha When Risk and Return Break Down" (Wiley 2009), Chapter 13
//! 'Alpha-Seeking Applications', beta arbitrage (pdf pp.256-257, printed pp.245-246; Table 13.3, Figure 13.2). Book id `falkfa`. Runs on the EP5 basket ranking account
//! (books::rotation, falkfa_beta_arb is in BASKET_IDS), US only (#239). Trimmed Beta 1.0 (pdf p.258) and the minimum-variance portfolio (pdf pp.250-252) are not cards:
//! CRSP-length history and unstated estimator details. Independent reference: authors/code-1123/k4falk/falk_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const NOTE: &str = concat!("Falkenstein, Finding Alpha (2009), ch.13, pdf pp.256-257 (printed pp.245-246). EP5 basket ranking account (decisions #20, #295 (3)): every six months (the last close of June and of December) take the 100 lowest-beta and the 100 highest-beta stocks, beta = slope of the stock's daily return on the market's over the prior 252 trading days (the book: 'the prior year's daily returns'); size the legs so the position is long one unit at zero net beta, pl - ps = 1 and pl x bl = ps x bs (bl, bs = the beta of the long and the short leg), so ps = bl / (bs - bl), pl = bs / (bs - bl); hold to the next rebalance. ",
    "Unstated details, one choice each (R4 #339, four): (1) within each 100-stock leg stocks are equal weight and a leg's beta is the average of its stocks' betas; (2) the market for beta is SPY; (3) rebalances at the last close of June and December, with signal and fill at that same close (a declared reading of the book's 'using only data prior to date t, for implementation on date t': the rebalance-day close is in the beta window and is the fill); (4) no costs, no borrow fee, no interest on the short proceeds. ",
    "Implementation guards, not rule details: the book's 'prior year' is read as the last 252 trading days; a stock needs a close on all 253 days; a date with fewer than 200 ranked stocks, or without 0 < bl < bs, is skipped; ties by ticker. ",
    "Labelled adaptations: the account has no leverage and no margin model (each position uses its own cash), so the two legs are scaled to the whole equity keeping the hedge ratio: a long stock gets bs / (bs + bl) / 100 of equity and a short stock bl / (bs + bl) / 100 (the book holds the long unit as 'one dollar' with the short leg on top, p.246), so the card's return is per unit of equity, not per unit of long stock, and is not the book's series. The book screens US stocks above USD 1 billion market cap (market cap not held); the card ranks every stock in the vault that was ever in the S&P 500 (members' dates unknown, survivorship differs), price only. The book's April 1998 - December 2008 results (Table 13.3, Figure 13.2, printed p.246) are another universe, sizing and window: unverified. India withheld (#239 (2)).");

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "falkfa_beta_arb", name: "Beta arbitrage: long the 100 lowest-beta stocks, short the 100 highest-beta, zero net beta, rebalanced every six months", group: "Ch.13 · Beta arbitrage",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "falkfa",
        rules: &[
            "E|\"I implemented a similar strategy in the United States over the past 10 years, investing in low beta stocks, hedging with high beta stocks such that one is long one unit of stock at zero beta: pl - ps = 1 net long 1 unit; pl bl - ps bs = 0 zero beta\" (pdf p.256, printed p.245)",
            "E|\"The beta portfolios are constructed every six months, looking for the lowest and highest beta equities (100 stocks) in the United States that had over $1 billion market cap, where beta was estimated over the prior year's daily returns\" (pdf pp.256-257, printed pp.245-246)",
            "X|held to the next six-monthly reconstruction: both legs closed at that rebalance close"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "falkfa_beta_arb").then_some(("falkfa_beta_arb", "Falkenstein beta arbitrage", "long low-beta, short high-beta, zero net beta"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "falkfa_beta_arb").then(|| vec![
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The basket account runs falkfa_beta_arb (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
