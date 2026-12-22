//! Lane K4 (catalogue 22 Dec 2026, D044842): David Kotok, Franco Sciarretta et al., "Invest in Europe Now!" (Wiley 2009), Chapter 6 (pdf pp.113-131 (printed pp.89-107); the relative-strength
//! strategy pdf p.123 (printed p.99), set-up pdf p.115 (printed p.91), Tables 6.3 and 6.5). Book id `kotok`. Runs on the EP5 basket ranking account (books::rotation, kotok_rs10 is in BASKET_IDS), US only (#239).
//! The fundamental single-factor and multifactor strategies of the chapter (P/E, P/CF, P/B, yield, ROE, EV ratios) need fundamentals we do not hold and are not cards.
//! Independent reference: authors/code-1123/k4kotok/kotok_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const NOTE: &str = concat!("Kotok et al., Invest in Europe Now! (2009), ch.6 pdf pp.115, 123 (printed pp.91, 99). EP5 basket ranking account (decisions #20, #295 (3)): on 31 December 1998 and every third year-end after it, rank the universe on this year-end price / last year-end price, buy the 10 highest in equal parts at that close and hold to the next three-yearly year-end close. ",
    "Unstated details, one choice each (R4 #339): (1) fills at the rebalance close, no delay, no costs; (2) a stock needs a close on both year-ends and at least 10 stocks must be ranked or that date is skipped, ties by ticker; (3) the book's last interval is one year only because its test ends in December 2008, here the last portfolio is held to the next three-yearly date or the end of the data; (4) the 1998 anchor is applied to the calendar (1998, 2001, 2004, ...) so a result does not depend on the window start. ",
    "Labelled universe change: the book ranks about 320 Dow Jones EURO STOXX stocks (FactSet, euro, Dec 1998 - Dec 2008); we hold no Eurozone stocks, so the card ranks every stock in the vault that was ever in the S&P 500 (members' dates unknown, survivorship differs), price only in USD. The book-reported 14.4 percent a year to December 2007 and 6.8 percent including 2008 (pdf p.123, printed p.99) are for another universe and are not reproduced: unverified. India withheld (#239 (2)).");

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: "kotok_rs10", name: "Relative strength: the 10 best one-year price performers, bought every third 31 December, equal weight", group: "Ch.6 · Relative strength",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "kotok",
            rules: &[
                "E|\"We sorted stocks on relative price strength, dividing this-year-end price by last-year-end price: the higher the figure, the greater the price appreciation in the past 12 months. Then we chose the 10 stocks with the highest relative strength and formed a portfolio, to be rebalanced every three years\" (pdf p.123, printed p.99)",
                "E|\"On December 31, 1998, we hypothetically invest 100,000 euro in the 10 stocks ... The basket runs until December 31, 2001 (that is, for three years). Then we rebalance\" (pdf p.115, printed p.91)",
                "X|held to the next three-yearly rebalance: out at that 31 December close"],
            notes: NOTE, claim: None },
        StrategyDef { id: "kotok_fundamental", name: "Single-factor and multifactor fundamental baskets (P/E, P/CF, P/B, yield, ROE, EV/Sales, EV/EBITDA)", group: "Ch.6 · Fundamental factors",
            session: 0, dir: "Long", status: Status::NeedsData("per-stock fundamentals and forecasts (earnings, cash flow, book value, dividends, ROE, enterprise value) for the universe: the vault holds prices only"),
            needs_volume: false, needs_vix: false, needs_series: &[], book: "kotok",
            rules: &["E|10-stock equal-weight baskets on the lowest P/E, P/CF, P/B, highest yield and ROE, lowest EV ratios, rebalanced every three years (pdf pp.115-122, printed pp.91-98)"],
            notes: "Kotok et al., ch.6 pdf pp.115-131 (printed pp.91-107). Not coded: needs FactSet fundamentals.", claim: None },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    Some((d.id, d.name, "Kotok et al., Invest in Europe Now!"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "kotok_rs10").then(|| vec![
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The basket account runs kotok_rs10 (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
