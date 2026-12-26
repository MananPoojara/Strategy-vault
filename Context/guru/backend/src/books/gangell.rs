//! George Angell: "Sniper Trading Workbook" (Wiley 2002; book id `gasnw`), "Small Stocks for Big Profits" (Wiley 2008; `gassp`), "Sure-Thing
//! Options Trading" (`gasto`) and the Complete Day-Trading Course (`gacdt`). Reading: claude-continuation-20261020/authors/angell/agents/.
//! Catalogue only: Taylor-book buy/sell envelopes and range projections are support and resistance estimates for S&P/bond futures day
//! trades; when to act at them, gap fades and day-of-week buys are judgement. The LSS 3-day article is the existing module rhlss.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == "gacdt_obos",
    label: "Angell shows the overbought/oversold day trade on S&P 500 futures and says it 'can be used in virtually any good day trading market' (Complete Day-Trading Course, Session 1, ch.2). It runs on actual US and Indian indices and ETFs, open to close, as a declared application: no futures leverage, contract size or roll.",
    basis: "George Angell, Complete Day-Trading Course (.doc, Session 1 ch.2 'An Overbought/Oversold Indicator for Trendless Markets'); independent check authors/catalog-1214/k4/gacdt_ref.py.",
};

pub fn catalogue() -> Vec<StrategyDef> {
    let nt = |id, name, group, book, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::NotTestable(why),
        needs_volume: false, needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-24 reading (authors/angell/agents).", claim: None };
    vec![
        StrategyDef { id: "gacdt_obos", name: "One-day overbought/oversold: buy the next open at 30% or less, sell at 70% or more, out at the close", group: "Session 1 · ch.2", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "gacdt",
            rules: &[
                "E|\"(High - Open) + (Close - Low) = Overbought/Oversold, divided by 2 x (High - Low) ... expressed as a percentage ... If the percentage is 30% or less, you BUY on the following day; if the percentage is 70% or greater, you SELL on the following day. And if the percentage falls between 30% and 70%, you stand aside\" (Session 1 ch.2)",
                "X|worked example (S&P 500, 9 Jan 1990): 86% -> sold the next day's open 357.80 and bought back at the close 352.20 (Session 1 ch.2); read as a day trade: out at the close ([Not from the book] the text states the day-trade exit only through this example and 'you will begin each day flat')",
            ],
            notes: "Angell, Complete Day-Trading Course (.doc copy on the share; Session 1 ch.2 'An Overbought/Oversold Indicator for Trendless Markets'). The percentage of day t is read after its close and applies to day t+1: entry at that day's open, exit at its close. Thresholds 30 / 70 as printed (params lo, hi). The book says the rule works best in trendless markets and that every order needs a stop, but gives neither a trend test nor a stop size in the text held (Session 2 ch.3 is missing from this copy): neither is applied. No look-ahead: day t's full range is known at its close.",
            claim: None },
        nt("gasnw_envelopes", "Taylor numbers: buy/sell envelopes and anticipated range", "Sniper Trading Workbook · Ch.1-5", "gasnw",
           "rules not fully defined: the rally, sell-off, buying-high and buying-under averages give target levels, but which numbers to use, how many days to average and whether to act at a level are not specified (left to the trader) (Sniper Trading Workbook Ch.1-5, p.3); S&P and bond futures day trades",
           &["F|\"The buying high number measures how far above the prior day's high the market traded today\" (p.3)"]),
        nt("gasnw_patterns", "Day-of-week, gap and 3-day patterns", "Sniper Trading Workbook · Ch.11, 13, 17, 26, 28", "gasnw",
           "rules not fully defined: the conditions are judgement ('it helps if you are already in a bull market', 'sharply higher open', 'extreme gaps ... should not be faded') and no exit is given (Sniper Trading Workbook Ch.11, 13, 17, 26, 28; p.42)",
           &["E|\"Opening gaps to the upside should be sold; opening gaps to the downside should be bought\" (Ch.17)"]),
        nt("gassp_strategies", "Small-cap stock selection, support, rebound and filters", "Small Stocks for Big Profits · Ch.3-7", "gassp",
           "stock selection by story, insider buying and chart support; 'rule of three' and rebound timing are chart reading without exits",
           &["F|\"On the third attempt, the support or resistance ought to be broken\" (p.42)"]),
        nt("gasto_options", "Option strategies", "Sure-Thing Options Trading", "gasto",
           "rules not fully defined: call and put structures priced from quotes and chosen to a market view; entry and exit rules are not specified (George Angell's Sure-Thing course; scanned copy read by its contents)",
           &[]),
        nt("gacdt_course", "Envelopes, gap rules, intraday .618 entry", "Complete Day-Trading Course", "gacdt",
           "S&P futures intraday rules: the gap rules (Session 2 ch.1) give entries but no exit, the .618 intra-day entry (Session 1 ch.2) needs a stop and exit not given in this copy, the envelope inputs are judgement, and the copy held has no body for the one- and four-day percent method (Session 2 ch.3: its decision table is only in the contents)",
           &[]),
    ]
}

fn mine(id: &str) -> bool { id.starts_with("gacdt_") || id.starts_with("gasnw_") || id.starts_with("gassp_") || id.starts_with("gasto_") }

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == "gacdt_obos" { Some(("gacdt_obos", "Angell one-day overbought/oversold", "Angell, Complete Day-Trading Course")) }
    else if mine(id) { Some(("gangell_nt", "Angell day trading (held)", "-")) } else { None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == "gacdt_obos" {
        return Some(vec![
            ParamDef { key: "lo", label: "Buy the next day when the percentage is at most (%)", def: 30., min: 10., max: 50., step: 5. },
            ParamDef { key: "hi", label: "Sell the next day when the percentage is at least (%)", def: 70., min: 50., max: 90., step: 5. },
        ]);
    }
    if mine(id) { Some(vec![]) } else { None }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "gacdt_obos" { return None; }
    let n = x.r.len();
    if n == 0 || from > to || to >= n { return Some(vec![]); }
    let (lo, hi) = (p.get("lo").copied().unwrap_or(30.) / 100., p.get("hi").copied().unwrap_or(70.) / 100.);
    let mut out = vec![];
    for t in from..to {
        let range = x.h[t] - x.l[t];
        if !(range > 0.) { continue; }
        let v = ((x.h[t] - x.o[t]) + (x.c[t] - x.l[t])) / (2. * range);
        let dir = if !crate::connors::dm_gt(v, lo, lo) { 1. } else if !crate::connors::dm_gt(hi, v, hi) { -1. } else { continue }; // R4 #924: equal counts
        let i = t + 1;
        out.push(Trade { dir, legs: vec![Leg { i, px: x.o[i], w: 1. }], exit_i: i, exit_px: x.c[i], reason: "close of the trading day".into(), entry_kind: "open",
            signal_i: i, open: false, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn r(d: usize, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: format!("2020-01-{:02}", d + 1), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn book_example_86_percent_sells_the_next_open_and_covers_at_the_close() {
        // Angell's own example: Mon 8 Jan 1990 O 354.10 H 358.40 L 353.60 C 357.55 -> 86% -> sell Tue's open 357.80, buy the close 352.20
        let v = vec![r(0, 354.10, 358.40, 353.60, 357.55), r(1, 357.80, 358.10, 351.90, 352.20), r(2, 352.0, 353.0, 351.0, 352.5)];
        let x = Ctx::new(&v, &v, &[]);
        let t = run("gacdt_obos", &x, 0, 2, &Params::new()).unwrap();
        // day 1: ((358.10-357.80)+(352.20-351.90)) / (2*6.2) = 4.8% <= 30%: buys day 2's open 352.0 and is out at 352.5
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 1, 357.80, 1, 352.20));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px, t[1].exit_i, t[1].exit_px), (1., 2, 352.0, 2, 352.5));
        // the last day gives a signal but no next day inside the window: no trade
        assert_eq!(run("gacdt_obos", &x, 0, 1, &Params::new()).unwrap().len(), 1);
    }
    #[test]
    fn exactly_70_percent_counts_as_70_or_more() {
        // ((101 - 100.01) + (100.41 - 100)) / 2 = 70 % exactly; binary floating point gives 69.999...
        let v = vec![r(0, 100.01, 101.0, 100.0, 100.41), r(1, 100.5, 101.0, 100.0, 100.2)];
        let t = run("gacdt_obos", &Ctx::new(&v, &v, &[]), 0, 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i), (1, -1., 1));
    }
}
