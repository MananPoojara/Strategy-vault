//! Victor Niederhoffer and Laurel Kenner, "Practical Speculation" (Wiley, 2003). Book id `pspec`. Lane K1 (catalogue-1214, D050929).
//! Ch.15 (p.296-297): buy IBM at the close of a day it falls 3 (or 5) percent, hold two days. Lane K2 (R4 #614): Ch.14 (p.318) buy the lower open after a 2 percent fall.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "pspec";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id != YEAR,
    label: "Ch.15 tests IBM only; Ch.14 (p.287) names only 'the stock market'. Each card runs on one instrument at a time from the vault data (US and India; the 2 percent card also on S&P 500 futures), a declared application of the same rule.",
    basis: "Niederhoffer and Kenner, Practical Speculation (2003), Ch.15 p.296-297, Table 15.1, and Ch.14 p.287 (pdf 318); independent checks authors/catalog-1214/k1/pspec_ref.py and K2w/d050929_ref.py.",
};

/// R4 #746.1: Table 9.3 "Buy Stocks Second Year after a Fall" (printed pp.210-212). Lane K1. Reference: authors/conv-1123/pspy/ref.py.
pub const YEAR: &str = "pspec_second_year";
pub const ADMISSION_YEAR: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == YEAR,
    label: "Table 9.3 is a test on long stock-market history; the same price rule on other indices, broad US index ETFs and India's NIFTY indices is a declared application.",
    basis: "Niederhoffer and Kenner, Practical Speculation (2003), printed pp.210-212, Table 9.3; independent check authors/conv-1123/pspy/ref.py.",
};
const YEAR_NOTE: &str = "UNVERIFIED: the book's table lists total returns (dividends included) of the years bought, 1905-2001 (25 observations, average 16%, 92% up); ours is a price index without dividends. On Dow Jones Industrial Average (Norgate $DJI 1896-2020) the years bought up to 2001 average 14% and 77% are up; 24 of the 25 years in the table are also bought by ours (not 1996), and ours buys 9 more. Declared application: the book tests the US stock market as a whole; SPX, DJI, NDX, the broad US index ETFs (SPY, QQQ, DIA, IWM, MDY) and India's NIFTY indices run the same price rule, on short histories with few holdings. Unstated choices: (1) a down year is judged on the price index, not the total return; (2) bought at the last close of the year before the holding year and sold at its last close, consecutive years stay invested; (3) long only, cash earns nothing otherwise. A chosen start date inside an invested year waits for the next switch.";

/// invested in calendar year y when year y-2 closed below year y-3
fn year_targets(dates: &[&str], c: &[f64]) -> Vec<i8> {
    let n = c.len();
    let yr = |i: usize| dates[i][..4].parse::<i32>().unwrap_or(0);
    let last: std::collections::BTreeMap<i32, f64> = (0..n).map(|i| (yr(i), c[i])).collect();
    (0..n).map(|i| { let y = yr((i + 1).min(n - 1)); i8::from(matches!((last.get(&(y - 2)), last.get(&(y - 3))), (Some(a), Some(b)) if a < b)) }).collect()
}

pub const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] (1) A 'drop' is a close at least the stated percent below the previous close (the book gives no definition); (2) 'hold two days' = sold at the close two trading days after the entry close. The sample ('over the past decade', undated) and costs are not stated; no costs here. Printed (p.296-297, Table 15.1, Niederhoffer Investments): IBM after a 3 percent drop +0.6 percent in two days (about once a month), after a 5 percent drop +1.6 percent (about once a quarter), losing about a third of the time. (3) One position at a time: a drop while a trade is open is skipped, and a new trade can start only on a bar after the previous exit bar (the engine does not allow overlapping or same-bar re-entry trades).";

pub const GAP_NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) 'The stock market' is not named: the card runs on the chosen index, ETF or stock, and S&P 500 futures are our choice; (2) 'dropped 2 percent or more in a day' = close to close (on futures the point change over the previous unadjusted close); (3) 'opened lower' = open strictly below the previous close; (4) a new 2 percent fall on a day in a trade starts the next trade at the open where the last one ends. The book states the rest: from that open to the next open. Printed (p.287, pdf 318), a test of December 2001: the last 30 such days, open to next open +0.5 percent on average, 'average variability of 0.25 percent' (not reproduced: we get a standard deviation of 1.97, standard error 0.36). The last 30 are a favourable part. Offline rebuild on the Norgate S&P 500 futures, using the held open, which after July 1995 is not the pit open: last 30 to December 2001 +0.60; all 69 to December 2001 +0.17; all 160 to September 2020 +0.09; the 35 to July 1995 -0.15. The futures card runs only April 1982 to July 1995 (from August 1995 the held open is not the 9:30 open), so the book's 30 trades fall outside it and it is no check of the printed +0.5. In the book's period with real opens, use SPY (from 1993): last 30 to December 2001 +0.78, all 138 +0.66. The book says to test the patterns before acting on them. The cash index open is stale before 2014 (SPX).";

const IDS: [&str; 4] = ["pspec_drop3", "pspec_drop5", "pspec_gap_buy", YEAR];

fn card2(id: &'static str, name: &'static str, group: &'static str, needs_series: &'static [&'static str], rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series, book: BOOK, rules, notes, claim: None }
}
fn card(id: &'static str, name: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Ch 15 · The Fine Art of Bargaining for an Edge", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
}
pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        card("pspec_drop3", "Buy the close after a 3 percent drop, hold two days", &["E|\"What happens when you buy at the close of a day in which IBM declines 3 percent and hold two days?\" (p.296)", "X|Sold at the close two trading days later (\"percent change after 2 days\", Table 15.1, p.297)"]),
        card("pspec_drop5", "Buy the close after a 5 percent drop, hold two days", &["E|\"The results show that you make 0.6 percent after a 3 percent drop, and 1.6 percent after a 5 percent drop.\" (p.296): the same trade with a 5 percent filter", "X|Sold at the close two trading days later (Table 15.1, p.297)"]),
        card2("pspec_gap_buy", "Buy the lower open after a 2 percent fall, sell the next open", "Ch 14 · Practical market lessons from the tennis court", &[], &["E|\"After a big down day, come right in the next day to pick up a line of stocks.\" (p.287, pdf 318): the test is days the market \"dropped 2 percent or more in a day and then opened lower\"", "X|Sold at the next open (\"the average change from that open to the next open\", p.287, pdf 318)"], GAP_NOTE),
        card2(YEAR, "Buy stocks the second year after a down year", "Ch 9 · The second year after a fall", &[], &["E|\"You buy after a down year, sell after a gain. Just make sure you skip a year\" (printed p.211): after a down year t, hold the whole of year t+2", "X|Sold at the last close of year t+2 (Table 9.3, \"Buy Stocks Second Year after a Fall\"), unless the next year is also bought"], YEAR_NOTE),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { Some(match id {
    "pspec_drop3" | "pspec_drop5" => ("pspec_drop", "Niederhoffer: buy after a big daily drop", "Practical Speculation"),
    "pspec_gap_buy" => ("pspec_gap", "Niederhoffer: buy the lower open after a 2% fall", "Practical Speculation"),
    YEAR => ("pspec_year", "Niederhoffer: buy the second year after a down year", "Practical Speculation"),
    _ => return None,
}) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "pspec_drop3" | "pspec_drop5" => Some(vec![p("drop_pct", "One-day close-to-close fall of at least (%)", if id == "pspec_drop5" { 5. } else { 3. }, 1., 10., 0.5), p("hold", "Trading days held", 2., 1., 10., 1.)]),
        YEAR => Some(vec![]),
        "pspec_gap_buy" => Some(vec![p("drop_pct", "Previous day's close-to-close fall of at least (%)", 2., 1., 10., 0.5)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
    if id == YEAR {
        let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
        return Some(crate::books::rbtie::target_trades(x, &year_targets(&dates, &x.c), from, to, false, "end of the year held"));
    }
    if id == "pspec_gap_buy" { return Some(gap_buy(x, from, to, g("drop_pct") / 100.)); }
    let (d, n) = (g("drop_pct") / 100., g("hold").round().max(1.) as usize);
    let c = &x.c;
    let mut out = Vec::new();
    let mut free = 0usize; // first bar a new entry may use
    for t in from.max(1)..=to {
        if t + n > to { break; }
        if t >= free && c[t] / c[t - 1] - 1. <= -d {
            free = t + n + 1;
            out.push(Trade { dir: 1., legs: vec![Leg { i: t, px: c[t], w: 1. }], exit_i: t + n, exit_px: c[t + n], reason: "close two days later".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
        }
    }
    Some(out)
}

fn trade(i: usize, px: f64, exit_i: usize, exit_px: f64, reason: &str, kind: &'static str, sig: usize, open: bool) -> Trade {
    Trade { dir: 1., legs: vec![Leg { i, px, w: 1. }], exit_i, exit_px, reason: reason.into(), entry_kind: kind, signal_i: sig, open, exits: vec![] }
}
fn gap_buy(x: &Ctx, from: usize, to: usize, d: f64) -> Vec<Trade> {
    let base = crate::futures::raw_close(x).unwrap_or(&x.c); // R4 #421: percent of the contract's own price
    (from.max(1)..to).filter(|&t| (x.c[t] - x.c[t - 1]) / base[t - 1] <= -d && x.o[t + 1] < x.c[t]).map(|t| {
        let (i, open) = (t + 1, t + 2 > to);
        let (xi, xp) = if open { (to, x.c[to]) } else { (i + 1, x.o[i + 1]) };
        trade(i, x.o[i], xi, xp, if open { "open" } else { "next open" }, "open", if open { to } else { i }, open) // #561: an exit at an open carries the bar before it
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cards_and_params() {
        assert_eq!(catalogue().len(), 4);
        for c in catalogue() { assert!(params(c.id).is_some(), "{}", c.id); assert!(family_of(c.id).is_some()); }
        assert_eq!(params("pspec_drop5").unwrap()[0].def, 5.);
    }
    #[test]
    fn second_year_after_a_fall() {
        let d = ["2000-12-29", "2001-12-31", "2002-12-31", "2003-06-30", "2003-12-31", "2004-12-31"];
        // 2001 fell, so 2003 is held: in from the last close of 2002 to the last close of 2003
        assert_eq!(year_targets(&d, &[10., 9., 11., 12., 13., 14.]), [0, 0, 1, 1, 0, 0]);
    }
    #[test]
    fn gap_buy_rule() {
        let bar = |k: usize, o: f64, c: f64| crate::Row { ticker: "SPY".into(), date: format!("2000-01-{:02}", k + 1), open: o, high: o.max(c), low: o.min(c), close: c, volume: None };
        // bar 1 falls 3%, bar 2 opens lower and falls 3% again, bar 3 opens lower (chained); bar 6 falls, bar 7 opens equal (no trade); bar 8 falls, bar 9 opens lower (open at the end)
        let oc = [(100., 100.), (100., 97.), (96., 94.), (93., 93.), (95., 95.), (95., 95.), (95., 92.), (92., 92.), (92., 89.), (88., 90.)];
        let rows: Vec<_> = oc.iter().enumerate().map(|(k, &(o, c))| bar(k, o, c)).collect();
        let x = Ctx::new(&rows, &[], &[]);
        let t = gap_buy(&x, 0, oc.len() - 1, 0.02);
        let got: Vec<_> = t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.signal_i, t.open)).collect();
        assert_eq!(got, vec![(2, 96., 3, 93., 2, false), (3, 93., 4, 95., 3, false), (9, 88., 9, 90., 9, true)]);
    }
}
