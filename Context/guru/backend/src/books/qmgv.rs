//! Lane K2 (catalogue 15 Dec 2026, D012167): Wesley R. Gray and Jack R. Vogel, "Quantitative Momentum: A Practitioner's Guide to Building a
//! Momentum-Based Stock Selection System" (Wiley 2016), Chapter 8 'Quantitative Momentum Beats the Market' (book pp.120-122, Figure 8.1; FIP of
//! Da, Gurun and Warachka, ch.6 p.101). Book id `qmgv`. Runs on the EP5 basket ranking account (books::rotation, qmgv_fip_mom is in BASKET_IDS), US only (#239).
//! Independent reference: authors/catalog-1214/K2/qmgv_ref.py (selection written from the book on lane K56's account reference).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const NOTE: &str = concat!("Gray & Vogel, Quantitative Momentum (2016), ch.8 pp.120-122. EP5 basket ranking account (decisions #20, #295 (3)): at the last close of February, May, August and November (step 4) take the top 10 percent of the universe on generic momentum (step 2: the cumulative 12-month return ignoring the most recent month), rank those on FIP = sign(past return) x (share of the last 252 trading days with a negative return - share with a positive return), lower is better (step 3), keep the best half (the book's 100 -> 50 example), equal weight (step 5), held until the next rebalance three months later. ",
    "Unstated details, one choice each (R4 #339): (1) the 12-month return ignoring the most recent month is read as the close one month before the rebalance over the close twelve month-ends before it (the 2-12 convention of the book's MOM factor, 11 monthly returns); (2) the rebalance close is the entry and the exit close three month-ends later, no execution delay, no costs; (3) a stock is ranked only with a price on every one of the 252 days and on both momentum closes (no filling in), and the decile and the half are floor(0.1 x ranked stocks) and floor(decile / 2); (4) a flat day counts in neither share (the book's ABC example), ties by ticker. ",
    "Labelled universe change: step 1 of the book is all US stocks above the NYSE 40th percentile market cap (market cap not held, and the book is value-weight for its tables); the card ranks every stock in the vault that was ever in the S&P 500 (members' dates unknown, survivorship differs from the book), price only, no dividends. The printed 15.15 percent (50 stocks, quarterly, 1927-2014, ch.5 p.90) is for another universe and window: unverified. India withheld (#239 (2)).");

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "qmgv_fip_mom", name: "Quantitative Momentum: top-decile 12-2 momentum, smoothest half by FIP, rebalanced Feb/May/Aug/Nov", group: "Ch.8 · Quantitative Momentum",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "qmgv",
        rules: &[
            "E|\"In step 2, we calculate generic momentum scores ... and identify the top 10 percent ... For step 3, we calculate the FIP score for the 100 high-momentum names identified in step 2 and rank these 100 stocks on FIP, where lower is better. We identify the top half, or 50 high-momentum stocks with the smoothest momentum.\" (book p.122)",
            "E|\"FIP = sign(Past return) * [% negative - % positive]\" over the past 252 trading days; generic momentum = 12-month total return, skipping the first month (book pp.120-121)",
            "E|\"we determine the model portfolio and conduct our rebalance at the end of February, May, August, and November ... implement the roughly 50-stock portfolio strategy with an equal-weight construction\" (book p.122)",
            "X|held to the next rebalance three months later: out at that month-end close"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "qmgv_fip_mom").then_some(("qmgv_fip_mom", "Gray-Vogel quantitative momentum (FIP)", "top decile, best half by FIP"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "qmgv_fip_mom").then(|| vec![
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The basket account runs qmgv_fip_mom (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
