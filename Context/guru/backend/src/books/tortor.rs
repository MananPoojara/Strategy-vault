//! Lane K4 (catalogue 1214, D043473; lead ruling 16 Dec 2026): Richard Tortoriello, "Quantitative Strategies for Achieving Alpha" (McGraw-Hill 2009),
//! Chapter 9 'Price Momentum': the 52-Week Price Range (pp.290-292) and Seven-Month Relative Strength (pp.277-281) building blocks, top quintile, 12-month
//! holding period (p.33). Book id `tortor`. Runs on the EP5 basket ranking account (books::rotation, tortor_* are in BASKET_IDS), US only (#239).
//! The fundamental building blocks (Ch.3-8, 10), the RSI blocks and the multi-factor screens need Compustat / I/B/E/S data and are not coded.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const NOTE: &str = concat!("Tortoriello, Quantitative Strategies for Achieving Alpha (2009), ch.9. EP5 basket ranking account (decisions #20, #295 (3)): at each year's last close (the book forms its CAGR portfolios annually in December, p.38) rank the basket and buy the top 20 percent (p.34), equal weight, sold at the next year-end close (12-month holding period, p.33). 52-week price range: (current price - 52-week low) / (52-week high - 52-week low) (p.290). Seven-month relative strength: the 7-month rate of change, close / close seven months ago (p.277 footnote). ",
    "Unstated details (R4 #339, 4): (1) the 52-week high and low are taken from the last 252 daily closes, the current close included (not daily highs and lows); (2) the formation day is the last trading day of the year and the buy and the sale are filled at that day's close, no delay, no costs; (3) the top quintile is floor(0.2 x ranked stocks), at least one, a stock is ranked only with a price on all 252 days (and on the month-end close seven month-ends back for the 7-month rule), ties by ticker; (4) price return only, split-adjusted vault files (the book adds dividends). ",
    "Labelled universe change (R4 #340): the book's Backtest Universe is about 2,200 US stocks priced above $2 with market cap above one fiftieth of the average S&P 500 cap, point in time (Compustat); we hold no market caps, so the card ranks every stock in the vault that was ever in the S&P 500 (membership dates unknown: survivorship differs from the book), price only. The printed results (top quintile of the 52-week range +4.3% a year above the universe on average, 75% of 1-year periods, Sharpe 0.69; 7-month RS +3.3%, 60%; backtest 1991-2006) are for another universe and span: unverified. Design difference (REV-1217b): the book runs each test quarterly with overlapping 12-month holds (72 to 80 portfolios per test, p.38) and prints those averages, while this card forms one portfolio a year, in December; the printed figures are therefore not this card's figure even on the same universe. India withheld (#239 (2)).");

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules| StrategyDef { id, name, group: "Ch.9 · Price Momentum", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "tortor", rules, notes: NOTE, claim: None };
    vec![
        d("tortor_52wk_range", "52-week price range: top quintile bought each December, held 12 months, equal weight", &[
            "E|\"We calculate 52-week price range as (current price - 52-week low)/(52-week high - 52-week low).\" \"Stocks near their 52-week highs are purchased, while stocks nearer their 52-week lows are sold.\" (p.290)",
            "E|\"the top 20% of companies ... are put in the top quintile\" (p.34), equal weighted, portfolios formed annually in December (p.38)",
            "X|\"All portfolio holding periods throughout this book are 12-month holding periods.\" (p.33)"]),
        d("tortor_rs7", "Seven-month relative strength: top quintile bought each December, held 12 months, equal weight", &[
            "E|rank on the 7-month rate of change (close / close seven months ago) and buy the top 20% (pp.277-281, 34)",
            "X|12-month holding period, then re-form (p.33)"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    catalogue().into_iter().find(|d| d.id == id).map(|d| (d.id, d.name, "Tortoriello, price momentum quintiles"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    matches!(id, "tortor_52wk_range" | "tortor_rs7").then(|| vec![
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The basket account runs both cards (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
