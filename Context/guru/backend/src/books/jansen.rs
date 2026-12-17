//! Stefan Jansen, "Machine Learning for Algorithmic Trading" (2nd ed., Packt 2020; book id `jansen`, catalogue row D041747), Ch.4 "Financial Feature Engineering" and Ch.5 (pdf pp.139-141, 167-169): the
//! Zipline MeanReversion factor strategy. Runs on the EP5 basket ranking account (books::rotation, jansen_mr_weekly is in BASKET_IDS), US only (#239). Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/jansen_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const NOTE: &str = concat!("Jansen, Machine Learning for Algorithmic Trading (2020), Ch.4-5 pdf pp.139-141, 167-169; audit row D041747 (rules_found, lead 05:56 order, R4 #474). EP5 basket ranking account (decisions #20, #295 (3)). Printed (the book's Zipline code): the universe is the 1,000 US stocks with the highest 30-day average dollar volume; MeanReversion = (the latest 21-day return - the mean of the 21-day returns over the last 252 days) / their standard deviation; long the 25 lowest values (N_LONGS = 25), short the 25 highest (N_SHORTS = 25); order_target_percent +1/25 per long and -1/25 per short; at each rebalance any holding no longer on a list is divested; rebalance weekly at the market open (week_start, market_open); the book's run is 2015-2018. ",
    "Counted readings, one per unstated choice (R4 #339/#400, four): (1) the universe: the book's ~3,000-stock Quandl WIKI bundle is not held, so the card ranks every stock the vault holds that was ever in the S&P 500 (members' dates unknown, so a stock is ranked whenever it has prices; survivorship differs from the book; the 1,000 dollar-volume screen is kept and, with about 700 names, nearly always keeps everyone); (2) timing: the signal is formed from the previous week's last close and the orders fill at the next bar's open, the book's week-start market-open order, replaced a week later (a name that stays is sold and bought again at the same equal weight); the standard deviation is the sample one over the 252 values including the latest; (3) sizing: no leverage, equal money in each of the 50 legs (one fiftieth of the account each) instead of the book's +-1/25 of capital, which would be gross exposure 2.0; (4) costs: the vault's per-side cost setting (0 by default) in place of the book's per-share commission and volume-share slippage, and no borrow fee on the shorts. A stock without a bar at the fill is not bought. Prices are the vault's split-adjusted daily files, price only (no dividends)." );

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "jansen_mr_weekly", name: "MeanReversion factor: long the 25 lowest, short the 25 highest 21-day return z-scores, weekly", group: "Ch.4-5 · Mean reversion factor",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "jansen",
        rules: &[
            "F|\"Compute ratio of latest monthly return to 12m average, normalized by std dev of monthly returns\": (21-day return - mean of the last 252 21-day returns) / their std (p.140); screen = the 1,000 highest 30-day dollar volume.",
            "E|Long the 25 lowest (mean_reversion.bottom(N_LONGS)), short the 25 highest (.top(N_SHORTS)); order_target_percent +1/25 and -1/25; weekly at the market open (p.168-169).",
            "X|\"divest = positions - longs.union(shorts)\": at each weekly rebalance any holding no longer in the long or short list is sold (p.168-169)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "jansen_mr_weekly").then_some(("jansen_mr_weekly", "Jansen MeanReversion factor", "25 long / 25 short, weekly"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "jansen_mr_weekly").then(|| vec![
        ParamDef { key: "n", label: "Stocks on each side (the book: 25)", def: 25., min: 1., max: 200., step: 1. },
        ParamDef { key: "screen", label: "Dollar-volume screen (the book: the 1,000 highest 30-day averages)", def: 1000., min: 10., max: 5000., step: 10. },
        ParamDef { key: "long_only", label: "1 = long side only, no shorts (labelled option)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The basket account runs jansen_mr_weekly (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
