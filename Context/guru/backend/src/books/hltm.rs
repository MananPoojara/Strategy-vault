//! Gilbert Haller, "The Haller Theory of Stock Market Trends" (1965; catalogue row D056840), Part II "The Strongest Stock Concept", Ch.1 and Ch.2 "The Ultimate Weapon" (pdf 78-88). Book id `hltm`.
//! Runs on the EP5 basket ranking account (books::rotation, hltm_ultimate_weapon is in BASKET_IDS), US only (dollar floor, R4 #239, #480). Independent reference: authors/conv-1123/K3/hltm_ref.py. Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hltm";
const ID: &str = "hltm_ultimate_weapon";

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] Printed (pdf 79, 86-87): the strongest stocks are the largest percentage price increases over a comparison period, 'my preference is for a minimum comparison period of six months'; make the list about once a month (or every two or three months), 'do not include stocks selling under $10 per share'; buy the one stock at the very top of the list; when a new stock reaches the top, sell out and switch into it; sell out if the trend of the stock turns down before a switch is called for, 'a daily closing price which is 25% below the highest price recorded by that stock'. The book's 1963 example (Soo Line then Syntex, $1,000 growing to $9,380 by 22 January 1964, Syntex sold at the opening the next morning) is a hindsight example on the whole NYSE and AMEX list, not a trade list we can reproduce, so nothing is compared. Choices: (1) a six-month comparison period (month-end close over the close six month-ends before), ranked monthly; (2) the universe is every stock ever in the S&P 500 with prices (the NYSE/AMEX list is not held; membership dates unknown; the 10 dollar floor is read on the vault close of the ranking day, price units not independently certified); (3) the highest price recorded is the highest daily close since entry (the entry bar's close included), and a close at 25 percent or more below it sells at the next open; (4) fills at the next open after the ranking close or the stop close, a stopped-out stock is replaced at the next ranking date (also when that is the same close). The stop-order-ban exclusion of the book is not coded. One stock at a time, long only, cash earns nothing, no costs. NSE stays withheld (US dollar rule). The 10 dollar floor reads the vault close, which is split-adjusted, so on old dates it is stricter than the book (a stock that traded above 10 dollars then but whose adjusted close is below 10 is not eligible).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ultimate Weapon: hold the single strongest stock (six-month gain, 10 dollars or more), switch at each new top, sell on a close 25 percent below its high", group: "Part II · The Strongest Stock Concept",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Strongest stocks = largest percentage price increase over a comparison period, minimum six months; list made about monthly; no stocks under $10 (pdf 79, 86)",
            "E|Buy the one stock at the very top of the list; when a new stock reaches the top, sell out and switch into it (pdf 87)",
            "X|Sell out if the stock has a daily closing price 25% below the highest price recorded by that stock (pdf 87)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hltm_strongest", "Haller strongest stock", "top stock, 25 percent trailing close stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "j", label: "Comparison period in months (6)", def: 6., min: 1., max: 12., step: 1. },
        ParamDef { key: "stop", label: "Sell when a close is this percent below the highest close since entry (25)", def: 25., min: 5., max: 50., step: 1. },
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}
/// The basket account runs hltm_ultimate_weapon (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_live_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("hltm_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::Live));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
