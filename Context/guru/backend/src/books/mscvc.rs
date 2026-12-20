//! D. Metelski & J. Sobieraj, "Trading volume concentration ... S&P 500", Journal of Risk and Financial Management (MDPI), 2022
//! (reprint pdf p.113-137). Book id `mscvc`. Page refs are the reprint's pdf pages. The one rule (Sec. 2.2, pdf p.121) holds the
//! 30 S&P 500 stocks with the highest daily share of total trading volume, membership re-ranked daily. It runs in books::rotation on the
//! vault's US stock basket (us_sp500_past on SPY, #239; India withheld) as a declared application; check authors/code-1123/K4-d034069-ref.py.
//! `run` returns None.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mscvc";

const NOTE: &str = "EP5 basket ranking (lane K4). Declared application: the paper holds the 30 largest-volume stocks of the S&P 500, 2 Jan 2020 - 30 Dec 2022 (756 sessions); the vault's Norgate stock files end on 11 Sep 2020, so only 2 Jan - 11 Sep 2020 can be run and the printed 10.66% against 5.89% (Table 3, pdf p.130) is not comparable. Unstated choices, four, numbered singly: (1) universe = every stock ever in the S&P 500 (us_sp500_past on the SPY calendar), ranked on every day it has a bar; membership dates are not known, so a stock can be ranked before it joined the index (decision #239); p.members = 1 ranks today's list only (labelled option, survivorship bias); (2) \"share of total trading volume\" read as dollar volume (volume x close), ranked at the close; p.volume = 1 ranks on the share count instead (labelled option); (3) equal weight: 1/30 of the account each on the first day; (4) no daily re-weighting: holders are not brought back to equal, and the cash a day's sales free is shared equally among that day's entrants (one choice, the split follows from not re-weighting). Engine conventions, not counted: the top 30 are bought, or kept, at the next open (#372) and a stock that leaves the top 30 is sold at that next open; no costs. p.volume = 1 ranks on the share count instead (labelled option). India: withheld (#239 (2)).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: "mscvc_top30_volume", name: "Daily rotation into the 30 highest-volume S&P 500 stocks",
        group: "Sec. 2.2 · Experimental design (Fig. 8, Table 3)", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"our experimental portfolio consisted of the 30 stocks with the highest daily share of total trading volume among all 500 S&P 500 companies.\" (Sec. 2.2, pdf p.121)",
            "E|\"The portfolio was rebalanced daily, with stocks falling out of the top 30 being sold and replaced by new entrants.\" (Sec. 2.2, pdf p.121)",
            "X|A stock is sold when it is no longer among the 30 highest-volume stocks; the paper gives no stop, target or time exit",
            "F|[Declared reading] ranked at each close on that day's volume x close; bought and sold at the next open (#372); 1/30 of the account per stock at entry",
            "F|Published (Table 3, pdf p.130), 2 Jan 2020 - 30 Dec 2022: annualised return 10.66% against 5.89% for the S&P 500; Sharpe (Rf 1%) 0.325 against 0.19; std dev 29.43% against 25.48%; max drawdown 0.377 against 0.339. Not comparable with the vault run, which ends 11 Sep 2020",
        ],
        notes: NOTE,
        claim: claim("daily rotation", "n/a", "10.66% a year vs 5.89% for the index (Table 3)", "until the stock leaves the top 30", "2 Jan 2020 - 30 Dec 2022, S&P 500 (756 sessions)"),
    }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "mscvc_top30_volume" => ("mscvc_top30", "Top-30 volume daily rotation", "30"),
        _ => return None,
    })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "mscvc_top30_volume").then(|| vec![
        ParamDef { key: "n", label: "Stocks held (printed: 30)", def: 30., min: 1., max: 100., step: 1. },
        ParamDef { key: "volume", label: "Ranking volume: 0 = dollar volume (volume x close, default), 1 = share count (labelled option)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the index (us_sp500_past, default, #239), 1 = today's members only (us_sp500, labelled option)", def: 0., min: 0., max: 1., step: 1. },
    ])
}
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_live_on_the_basket_account_and_owned() {
        let c = super::catalogue();
        assert!(!c.is_empty());
        for s in &c {
            assert!(s.id.starts_with("mscvc_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::Live) && crate::books::rotation::is_basket(s.id));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
