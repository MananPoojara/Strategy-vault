//! Warren Brussee, Getting Started in Investment Analysis (catalogue D012390): the S&P 500 price/dividend formula
//! (PDF pp.138-139, R4 #624 group S 1). Book id `brus`. Lane K1. Reference: authors/conv-1123/brussee/ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "brus";
pub const ID: &str = "brussee_price_dividend";

const NOTE: &str = "UNVERIFIED: the book reports 1911-2003 comparisons of yearly investing over 5, 10 and 20 year windows (1.9, 0.9 and 0.6 percent a year more than holding the S&P 500), which one position on one account cannot reproduce. Ours: S&P 500 index 1928-2020, price only, four holdings (1930-35, 1937-46, 1949-55, 1982-86), cash since 1986. Choose S&P 500 Index (Norgate $SPX), which ends 4 September 2020: the SPX series (from 1983) shows no trades. Not modelled: the yearly new money, and TIPS (the book assumes 1.5 or 3 percent plus inflation while out; our cash earns nothing). Unstated choices: (1) the dividend is the last published trailing 12-month S&P dividend (Robert Shiller's series, a quarter's figure used from three months after its end) and the price is that day's close; (2) the ratio is checked at every daily close. Between 17.2 and 28 a holding already bought is kept, as printed; a run that starts in that range waits in cash.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "S&P 500 price/dividend: buy at 17.2 or below, sell all above 28", group: "Brussee · Price/dividend formula", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &["SHIL_DIV4Q"], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Buy stocks whenever the S&P 500 price/dividend ratio is at or below 17.2.\" (PDF p.138): long at that close",
            "X|\"When the price/dividend ratio goes above 17.2, stop buying stocks and start buying TIPS. If the price/dividend ratio goes above 28, sell all stocks that have been accumulated\" (PDF p.139): to cash at that close",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Brussee price/dividend formula", "valuation level")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

fn targets(c: &[f64], div: &[f64]) -> Vec<i8> {
    let mut state = 0i8;
    c.iter().zip(div).map(|(c, d)| {
        let r = c / d;
        if r <= 17.2 { state = 1 } else if r > 28.0 { state = 0 }
        state
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let Some(div) = x.series("SHIL_DIV4Q") else { return Some(vec![]) };
    let tgt = targets(&x.c, div);
    Some(crate::books::rbtie::target_trades(x, &tgt, from, to, false, "price/dividend above 28"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn buys_at_17_2_holds_between_and_sells_above_28() {
        let t = super::targets(&[20.0, 17.2, 27.0, 28.0, 29.0, 20.0, f64::NAN], &[1.0; 7]);
        assert_eq!(t, vec![0, 1, 1, 1, 0, 0, 0]);
    }
}
