//! Lo & MacKinlay, A Non-Random Walk Down Wall Street (Princeton 2002 paperback; book id `lomk`, catalogue row D058196), Ch.5 eq. 5.3.1 (pdf p.136) and Table 5.3 (pdf p.147):
//! the weekly contrarian portfolio. Runs on the EP5 basket ranking account (books::rotation, in BASKET_IDS), US only. Lane K4 (24 Dec 2026, R4 #656.1), reference authors/code-1123/k4lomk/ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const ID: &str = "lomk_contrarian_weekly";
const NOTE: &str = concat!("[Unverified] Lo and MacKinlay, A Non-Random Walk Down Wall Street, ch.5. Printed: each week, stock i gets the weight -(1/N) x (its return last week - the equal-weighted market return last week) (eq. 5.3.1, pdf p.136): losers are bought, winners sold short, weights sum to zero, held one week. The book reports $1.69 a week on $152 long and $152 short (1.1% of the long side a week) for 551 NYSE/AMEX stocks, July 1962 - December 1987 (Table 5.3 pdf p.147, text p.149). That result is before costs and is not reproduced here: other stocks, other years. ",
    "The week runs from Wednesday's close to the next Wednesday's close, Thursday's when the market is closed on Wednesday, else Tuesday's, as the book (footnote 4, pdf p.132). The day is chosen for the whole market, not stock by stock as in the book (no stock in the held files misses it); a stock without a price on that day is left out of that week's portfolio. The week of 10 September 2001 has only a Monday price and is skipped. The run starts on 3 January 2000, the vault's usual start for US results. ",
    "Three choices are ours: (1) the universe is every stock the vault holds that was ever in the S&P 500 (option: today's members); members' dates are unknown, so a stock is traded whenever it has prices. The stocks held today are survivors, which flatters a rule that buys losers; the book names the same bias in its own sample (p.149). (2) The book's dollar position has no fixed scale: here long and short are each half of equity, so there is no borrowing; the book's 1.1% of the long side is therefore about 0.55% of equity. (3) Orders fill at the same close the signal is measured on, as in the book's arithmetic; a real order could not be placed that exactly. ",
    "One stock is left out: MIR-201012, whose file joins cancelled and new Mirant shares and shows 5-10 January 2006 at about fifteen times the real price. Much of the result rests on shares under 1 dollar (on the file's split-adjusted prices): 7,471 of 833,093 stock-weeks were entered below that, and the same run without them ends +332.7% instead of +1317.5% (+382.3% when only the ones since delisted are removed). Of those 7,471, 905 were entered below one cent and 685 on days with volume 0 (a carried price, no trade). They stay in; spreads and costs, large at such prices, are not deducted, and no minimum price is applied because the book prints none. ",
    "Short positions carry no borrow fee. Costs are the vault's fee and slippage setting (0 by default), and this rule replaces its whole book every week, so costs matter greatly. Stocks that miss the week's day are held to their next bar. The result is before costs. Each stock-week is one trade, so the trade list is very long and is shown in pages.");

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Weekly contrarian portfolio: buy last week's losers, short its winners, in proportion to the gap from the market", group: "Ch.5 · When are contrarian profits due to overreaction?",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "lomk",
        rules: &[
            "F|\"consider buying stocks at time t that were losers at time t - k and selling stocks at time t that were winners at time t - k, where winning and losing is determined with respect to the equal-weighted return on the market\" (pdf p.136)",
            "E|Weight of stock i = -(1/N) x (R(i,t-k) - R(market,t-k)); k = 1 week (eq. 5.3.1, pdf p.136); long the stocks below the market, short those above.",
            "X|Held one week, Wednesday to Wednesday (footnote 4, pdf p.132); the whole portfolio is formed again (pdf pp.136, 147)."],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((ID, "Lo and MacKinlay weekly contrarian", "stock basket, long/short"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "lag", label: "Which past week is the signal: 1 = last week (the book's main case; Table 5.3 also shows 2 to 4)", def: 1., min: 1., max: 4., step: 1. },
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The basket account runs this card (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
