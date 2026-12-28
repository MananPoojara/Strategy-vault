//! Lane K4 (catalogue 22 Dec 2026, D055431, lead audit): John Rothchild, "The Bear Book" (Wiley 1998), pdf pp.183-184, Exhibit 15: the O'Higgins "5 Stock" rule, buy the five
//! worst performers of the Dow Industrials over the year just ended, hold the next year. Book id `rothbb`. Runs on the EP5 basket ranking account (books::rotation,
//! rothbb_dow_losers5 is in BASKET_IDS) on the Dow basket, US only (#239). The book's other signals (Lynch bond-yield switch, Zweig three strikes, Dow yield 3.5 percent) have no exit or need fundamentals: not cards.
//! Independent reference: authors/code-1123/k4rothbb/rothbb_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const NOTE: &str = "Rothchild, The Bear Book (1998), pdf pp.183-184: 'the five worst performers among the thirty Dow Industrials in any given year ... the technique of investing in last year\'s losers' (the O'Higgins 5 Stock strategy of Exhibit 15). EP5 basket ranking account (decisions #20, #295 (3)): at each calendar year's last close rank the Dow stocks on this year-end close / last year-end close, buy the 5 lowest in equal parts at that close, hold to the next year-end close, then re-rank. Unstated details, one choice each (R4 #339): (1) return basis: the one-year price change from closes, no dividends; (2) fills at the year-end close, no delay; (3) equal weight, 1/5 of equity each; (4) no costs. Implementation guards, not rule details: a stock needs a close on both year-ends, at least 5 stocks must be ranked or the year is skipped, ties by ticker, the last portfolio is held to the end of the data. Labelled universe: the vault's Dow basket holds every stock that was ever in the Dow with undated membership (no point-in-time list exists, baskets.rs: current_plus_past_snapshot), so a stock can be ranked in a year it was not a Dow member (survivorship differs); members = 1 ranks today's 30 only. The book prints no full-period results for this rule; Exhibit 15 (p.184) lists 6 down years only and is not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: "rothbb_dow_losers5", name: "Dow 5 Stock: the 5 worst one-year price performers of the Dow, bought each year end, equal weight", group: "Ch.14 · Investing in last year's losers",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "rothbb",
            rules: &[
                "E|\"the five worst performers among the thirty Dow Industrials in any given year ... They make a habit of outperforming the other Dow stocks the year after they're put in the doghouse\" (pdf p.183)",
                "E|\"the technique of investing in last year's losers\": at each year end the 5 lowest one-year price changes of the Dow stocks, equal weight (pdf pp.183-184)",
                "X|held through the following year, out at that year-end close and re-ranked"],
            notes: NOTE, claim: None },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    Some((d.id, d.name, "Rothchild, The Bear Book"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "rothbb_dow_losers5").then(|| vec![
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the Dow (default, undated), 1 = today's 30 members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "count", label: "Stocks bought: 5 (the rule) or 10 (option, The Dick Davis Dividend p.185)", def: 5., min: 5., max: 10., step: 5. }])
}

/// The basket account runs rothbb_dow_losers5 (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
