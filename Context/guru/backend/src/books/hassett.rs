//! Kevin Hassett, Bubbleology (catalogue D055268): the yearly P/E against its average so far (PDF p.135,
//! R4 #622 / #624 group S 5). Lane K1. Reference: authors/conv-1123/hassett/ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hasb";
pub const ID: &str = "hassett_pe_average";

const NOTE: &str = "UNVERIFIED: the book prints no table, only that buying and holding beat this rule \"by about a factor of about ten\" between 1950 and 2000; ours, price only, has buy and hold 9.6 times ahead of the rule (78.6 times the money against 8.2); it has no dividends, and cash earns nothing while out, where the book holds bonds. Choose S&P 500 Index (Norgate $SPX), which ends 4 September 2020: the long average the rule needs starts in 1928 there; the SPX series (from 1983) cannot give it, so the card does not run on it. Unstated choices: (1) the P/E is the price over the S&P 500's last 12 months of earnings (Robert Shiller's series), not a 10-year average; (2) a quarter's earnings are used from three months after its end; (3) the long-run average is the mean of the year-end P/E values from 1928 (the book's history reaches further back) to that year, never later ones (a mean over every trading day changes 3 of the 5 holdings); (4) out of stocks we hold cash, not bonds. The book prints the yearly check; the first decision is at the end of 1949.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Yearly P/E switch: hold the S&P 500 when its P/E is below the average so far", group: "Hassett · P/E against its history", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &["SHIL_EPS4Q"], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"purchase stocks if the P/E is below the long-run average\" (PDF p.135), checked once a year against the average up to then: long at the year's last close",
            "X|\"but to purchase bonds if the P/E is above the long-run average\" (PDF p.135): out at the year's last close (we hold cash)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Hassett P/E average", "valuation level")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

/// Position after each bar. `year_end` is the calendar year on a year's last bar, else 0.
fn targets(pe: &[f64], year_end: &[u16]) -> Vec<i8> {
    let (mut sum, mut n, mut state) = (0.0, 0.0, 0i8);
    pe.iter().zip(year_end).map(|(&p, &y)| {
        if y > 0 && p.is_finite() {
            sum += p;
            n += 1.0;
            if y >= 1949 { state = i8::from(p < sum / n); }
        }
        state
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let Some(eps) = x.series("SHIL_EPS4Q") else { return Some(vec![]) };
    // Without a price history from before 1950 there is no "average so far" to compare with.
    if x.r[0].date.as_str() >= "1949" { return Some(vec![]) }
    let pe: Vec<f64> = x.c.iter().zip(eps).map(|(c, e)| c / e).collect();
    let year_end: Vec<u16> = (0..x.r.len()).map(|i| {
        let y = &x.r[i].date[..4];
        if x.r.get(i + 1).is_some_and(|n| &n.date[..4] != y) { y.parse().unwrap_or(0) } else { 0 }
    }).collect();
    let tgt = targets(&pe, &year_end);
    Some(crate::books::rbtie::target_trades(x, &tgt, from, to, false, "P/E above its average so far"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn switches_at_year_ends_from_1949_against_the_average_so_far() {
        let pe = [10.0, 20.0, 12.0, 99.0, 30.0, 5.0];
        let y = [1947, 1948, 1949, 0, 1950, 1951];
        assert_eq!(super::targets(&pe, &y), vec![0, 0, 1, 1, 0, 1]);
    }
}
