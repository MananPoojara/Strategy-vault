//! Lane K2 (catalogue 15 Dec 2026, D014866): Adam Zaremba and Jacob 'Koby' Shemer, "Januaries, Mays, and Lunar Cycles: Stock Selection
//! with Seasonal Anomalies" (Palgrave Macmillan 2018), Chapter 6 'Seasonality' (pdf pp.201-203; the strategy of Keloharju, Linnainmaa and
//! Nyberg 2016). Book id `zsjml`. Runs on the EP5 basket ranking account (books::rotation, zsjml_same_month is in BASKET_IDS), US only (#239).
//! Independent reference: authors/catalog-1214/K2/zsjml_ref.py (selection written from the book on lane K56's account reference).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const NOTE: &str = concat!("Zaremba & Shemer, Januaries, Mays, and Lunar Cycles (2018), pdf pp.201-203. EP5 basket ranking account (decisions #20, #295 (3)): at the last close of each month rank the basket's stocks on their average return in the calendar month that follows, over the previous 20 years (the mean of the 20 monthly returns of that calendar month, each from two month-end closes; a stock needs all 20); the top quintile (highest averages) is bought and the bottom quintile sold short, equal weight, entered at that close and closed at the next month's last close, where the next portfolio is formed (one portfolio a month). Option long_only = 1 trades the top quintile only. ",
    "Unstated details, one choice each (R4 #339): (1) the book says 'monthly ranked' but not when the position is opened and closed: the card enters at the previous month's last close and exits at the month's last close, so the return earned is that calendar month's (the return the ranking predicts); (2) a stock with fewer than 20 same-month returns is not ranked (no partial history); (3) a quintile is floor(0.2 x the ranked stocks); (4) ties are broken by ticker. ",
    "Labelled universe change: the book's sample is 24 international markets; the card ranks every stock in the vault that was ever in the S&P 500 (members' dates unknown, so a stock is ranked whenever it has prices: survivorship differs from the book), price only, no dividends. The book's tables (Table 6.1) are other markets and a different window: unverified. India withheld (#239 (2)).");

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "zsjml_same_month", name: "Same-calendar-month seasonality (20-year average, top quintile long / bottom quintile short)", group: "Ch.6 · Seasonality",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "zsjml",
        rules: &[
            "E|\"we monthly ranked all the stocks based on their average return in the same calendar month over the previous 20 years. For example, to calculate the strategy's return in February, we sorted the equities on the average February returns over the last 20 years. Next, we formed the usual quintile portfolios.\" (pdf p.202)",
            "E|\"For the long-short portfolio, we assumed a long position in the securities with the highest average return and the short position in equities of the lowest return.\" (pdf p.202; Table 6.1 note, p.203: top and bottom portfolios are quintiles, equal-weighted)",
            "X|the position is held for the calendar month whose same-month history ranked it (monthly observations, Table 6.1 note): out at that month's last close"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "zsjml_same_month").then_some(("zsjml_same_month", "Zaremba-Shemer same-calendar-month seasonality", "20 years, quintiles"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "zsjml_same_month").then(|| vec![
        ParamDef { key: "long_only", label: "1 = top quintile only, no short side (labelled option)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The basket account runs zsjml_same_month (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
