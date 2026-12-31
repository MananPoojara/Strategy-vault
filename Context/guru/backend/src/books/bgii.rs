//! Benjamin Graham, The Intelligent Investor, revised edition (catalogue D001508): the 50-50 formula for the
//! defensive investor (printed pp.90-91 = PDF pp.105-106, R4 #887). Lane K6.
//! A rotation account (books/rotation.rs, SPY calendar): SPY and IEF. Reference authors/conv-1123/K6/half/ref.py.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Ctx, Trade};

pub const BOOK: &str = "bgii";

const NOTE: &str = "[Declared adaptation; unverified] The book prints no test of this plan. Unstated choices: (1) stocks = SPY (the book says common stocks); (2) bonds = IEF, the 7-10 year Treasury fund (the book leaves taxable or tax-free and short or long to the investor); (3) the split is checked at every day's close; (4) the page prints no fill, so the halves are restored at the next open (option fill = 1: at the deciding close, not tradable). The book gives 55 per cent (and 45) as its example of when to restore the halves; we use those figures. Option calendar = 1 (off by default; p.120 reports Zweig's plan, \"every six months, no more and no less\"): halves are restored on the first trading day on or after 1 January and 4 July, whatever the drift, at that day's open (the date is known in advance); the page gives no split, so this card's 50/50 is used. The funds are held at their prices only: dividends and bond interest are not counted, so the result understates the plan, and the drift to 55% or 45% is measured on prices too. No costs, no taxes; the record starts when both funds exist (2002).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "bgii_5050", name: "Graham 50-50: half stocks, half bonds, restored to halves when stocks reach 55% or 45%",
        group: "Graham · 50-50 formula", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"the guiding rule is to maintain as nearly as practicable an equal division between bond and stock holdings\" (PDF p.105)",
            "E|\"When changes in the market level have raised the common-stock component to, say, 55%, the balance would be restored by a sale of one-eleventh of the stock portfolio and the transfer of the proceeds to bonds\" (PDF p.105)",
            "E|\"Conversely, a fall in the common-stock proportion to 45% would call for the use of one-eleventh of the bond fund to buy additional equities\" (PDF p.105)",
            "X|none printed: the two holdings are kept for good"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "bgii_5050").then_some(("bgii_5050", "Graham 50-50 formula", "halves restored at 55% / 45%"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == "bgii_5050").then(|| vec![crate::connors::fill_param(),
        ParamDef { key: "calendar", label: "Restore halves every six months (1) instead of at 55% / 45% (p.120, Zweig's plan: New Year's and 4 July)", def: 0., min: 0., max: 1., step: 1. }]) }

/// Which half-year a date belongs to: it starts on 1 January or on 4 July.
pub fn half_year(date: &str) -> (&str, bool) { (&date[..4], &date[5..10] >= "07-04") }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn half_years_start_on_new_year_and_4_july() {
        let h = super::half_year;
        assert_eq!(h("2001-01-02"), h("2001-07-03"));
        assert_ne!(h("2001-07-03"), h("2001-07-05"));
        assert_ne!(h("2001-12-31"), h("2002-01-02"));
    }
}
