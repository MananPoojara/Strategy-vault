//! Gerald Appel and Marvin Appel, "Beating the Market, 3 Months at a Time" (FT Press 2008; D016338), chapter 4, pdf pp.77-82:
//! each quarter the two of IWD, IVW, IWN, IJT and EFA with the best total return are held. Book id `apbtm3m`. Lane K4.
//! Runs on the rotation account (books/rotation.rs); this file holds the quarter-end decisions. Reference: authors/code-1123/k4appel/.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "apbtm3m";
pub const ID: &str = "apbtm3m_top2";
/// Table 4.1's order. Trade prices: EFA from the US price file, the other four from extra_data/us/ETF_<T>.csv.
pub const FUNDS: [&str; 5] = ["IWD", "IVW", "IWN", "IJT", "EFA"];
/// Dividend-adjusted closes (extra_data/us/ADJ_<T>.csv), used for the ranking only.
const SERIES: &[&str] = &["ETF_IWD.Open", "ETF_IWD.Close", "ETF_IVW.Open", "ETF_IVW.Close", "ETF_IWN.Open", "ETF_IWN.Close", "ETF_IJT.Open", "ETF_IJT.Close",
    "ADJ_IWD", "ADJ_IVW", "ADJ_IWN", "ADJ_IJT", "ADJ_EFA"];

pub const BASIS: &str = "Rotation account over five funds: EFA from the vault's US price file, IWD, IVW, IWN and IJT from separate US ETF price files; all split-adjusted, price only. Dividends enter the ranking (dividend-adjusted closes) but not the account's returns. SPY supplies only the trading calendar and the buy-and-hold benchmark; the chart's price line is SPY's, while each trade's prices are those of the fund named in its reason. Positions are valued every day at their own fund's close; no price is filled in or carried. Every quarter closes the positions and reopens the two chosen ones in equal money, so a continuing holding is one trade per quarter. Costs: the vault fee and slippage setting is charged per side on each position (0 by default).";

const NOTE: &str = "[Unverified] On the last trading day of each calendar quarter the two of IWD, IVW, IWN, IJT and EFA with the best total return over that quarter are held in equal money for the next quarter (pdf pp.78-82, printed pp.57-61). Table 4.2 (first quarter 2007) is reproduced to within 0.13 of a percentage point and picks the same two, IJT and EFA. The book's long record (Table 4.3, 16.2% a year 1979-2007, worst quarterly drawdown -25%) is on index data that the vault does not hold, so it is not compared. Win rate 70.2% = 139 of 198 closed holdings; a fund kept for several quarters counts each quarter. By quarter it is 70.0% of 100. BELOW buy and hold: 31 Dec 2001 to 21 Dec 2026 the account makes +425.6% price only against +540.0% for SPY over the same dates, with a worst drawdown of -58.5% against -56.5%. The book ignores taxes and costs (pdf p.80) and warns that Yahoo adjusted prices can omit distributions (pdf p.83); the dividend-adjusted series here are Yahoo's, and against the issuer's distribution history they give the same top two at all 100 decisions. The account here earns price changes only: dividends rank the funds but are not added to the returns. 4 unstated choices: (1) total return is the ratio of dividend-adjusted closes (the book adds the distributions to the price change and divides by the starting price); (2) the decision and the fill are both at the quarter's last close (option: fill at the next session's open); (3) both holdings are reset to equal money every quarter; (4) equal returns go to the order of Table 4.1 (IWD, IVW, IWN, IJT, EFA). Runs from 31 Dec 2001, the first quarter end with a full previous quarter for EFA. Chapter 9 builds a whole portfolio (other five funds, one of three international funds, bonds); it is not part of this card.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Appel quarterly momentum: the two best of five style ETFs", group: "Appel Beating the Market, 3 Months at a Time", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &["E|\"On the last trading day of each calendar quarter, calculate the total return for each of the five ETFs ... Place your assets into the top two for the coming quarter (equal amounts in each).\" (pdf p.79, printed 58)",
            "X|\"hold for the upcoming quarter\" (pdf p.81, printed 60): the holdings are replaced at the next quarter end"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Appel quarterly ETF momentum", "two best of the quarter")) }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "fill", label: "Fill: 0 = the quarter's last close, 1 = the next session's open", def: 0., min: 0., max: 1., step: 1. }])
}

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

/// First quarter end in [from, to] where a fund that has already started has no adjusted close (at that end or the one before):
/// the ranking cannot be made and the run is refused instead of keeping the old pair.
pub fn gap(dates: &[&str], adj: &[&[f64]], from: usize, to: usize) -> Option<(usize, usize)> {
    let ends = quarter_ends(dates);
    ends.windows(2).filter(|w| w[1] >= from && w[1] <= to).find_map(|w| {
        adj.iter().position(|a| a[..=w[0]].iter().any(|v| v.is_finite()) && !(a[w[0]].is_finite() && a[w[1]].is_finite())).map(|f| (w[1], f))
    })
}

fn quarter_ends(dates: &[&str]) -> Vec<usize> {
    let quarter = |d: &str| (d[..4].to_string(), (d[5..7].parse::<u8>().unwrap_or(1) - 1) / 3);
    (0..dates.len().saturating_sub(1)).filter(|&k| quarter(dates[k]) != quarter(dates[k + 1])).collect()
}

/// (signal bar, the two funds as indices into FUNDS). `adj` holds the dividend-adjusted closes aligned to the calendar.
pub fn decisions(dates: &[&str], adj: &[&[f64]]) -> Vec<(usize, [usize; 2])> {
    quarter_ends(dates).windows(2).filter(|w| adj.iter().all(|a| a[w[0]].is_finite() && a[w[1]].is_finite())).map(|w| {
        let mut rank: Vec<usize> = (0..adj.len()).collect();
        rank.sort_by(|&a, &b| (adj[b][w[1]] / adj[b][w[0]]).total_cmp(&(adj[a][w[1]] / adj[a][w[0]])));
        (w[1], [rank[0], rank[1]])
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_best_at_calendar_quarter_ends() {
        let dates = ["2001-03-30", "2001-04-02", "2001-06-29", "2001-07-02", "2001-09-28", "2001-10-01"];
        let adj: [&[f64]; 3] = [&[10., 10., 11., 11., 11., 11.], &[10., 10., 9., 9., 12., 12.], &[10., 10., 12., 12., 11., 11.]];
        assert_eq!(decisions(&dates, &adj), [(2, [2, 0]), (4, [1, 0])]); // no decision at the first quarter end, none on the last bar
        assert_eq!(gap(&dates, &adj, 0, 5), None);
        let holed: [&[f64]; 3] = [adj[0], adj[1], &[10., 10., 12., 12., f64::NAN, 11.]];
        assert_eq!(gap(&dates, &holed, 0, 5), Some((4, 2)));
        assert_eq!(gap(&dates, &holed, 0, 3), None); // outside the window
        let late: [&[f64]; 1] = [&[f64::NAN, f64::NAN, f64::NAN, 12., 11., 11.]];
        assert_eq!(gap(&dates, &late, 0, 5), None); // not started yet is not a gap
    }
}
