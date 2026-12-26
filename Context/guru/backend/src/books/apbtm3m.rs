//! Gerald Appel and Marvin Appel, "Beating the Market, 3 Months at a Time" (FT Press 2008; D016338), chapter 4, pdf pp.77-82:
//! each quarter the two of IWD, IVW, IWN, IJT and EFA with the best total return are held. Chapter 9, pdf pp.182-183: the
//! Definitive Portfolio over ten funds (R4 #639, #649). Book id `apbtm3m`. Lane K4.
//! Runs on the rotation account (books/rotation.rs); this file holds the quarter-end decisions. References: authors/code-1123/k4appel/, k4defport/.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "apbtm3m";
pub const ID: &str = "apbtm3m_top2";
/// Chapter 4's five funds, in Table 4.1's order. Trade prices: EFA from the US price file, the other four from extra_data/us/ETF_<T>.csv.
pub const FUNDS: [&str; 5] = ["IWD", "IVW", "IWN", "IJT", "EFA"];
/// Dividend-adjusted closes (extra_data/us/ADJ_<T>.csv), used for the ranking only.
const SERIES: &[&str] = &["ETF_IWD.Open", "ETF_IWD.Close", "ETF_IVW.Open", "ETF_IVW.Close", "ETF_IWN.Open", "ETF_IWN.Close", "ETF_IJT.Open", "ETF_IJT.Close",
    "ADJ_IWD", "ADJ_IVW", "ADJ_IWN", "ADJ_IJT", "ADJ_EFA"];

/// Chapter 9 (pdf pp.182-183): five domestic-and-EAFE funds (two held), three international (one held), AGG, a high-yield fund.
pub const DEF: &str = "apbtm3m_definitive";
pub const DEF_FUNDS: [&str; 10] = ["IJS", "IJT", "IWD", "IWF", "EFA", "EEM", "EWJ", "IEV", "AGG", "NTHEX"];
const DEF_SERIES: &[&str] = &["ETF_IJS.Open", "ETF_IJS.Close", "ETF_IJT.Open", "ETF_IJT.Close", "ETF_IWD.Open", "ETF_IWD.Close", "ETF_IWF.Open", "ETF_IWF.Close",
    "ETF_IEV.Open", "ETF_IEV.Close", "ETF_NTHEX.Open", "ETF_NTHEX.Close",
    "ADJ_IJS", "ADJ_IJT", "ADJ_IWD", "ADJ_IWF", "ADJ_EFA", "ADJ_EEM", "ADJ_EWJ", "ADJ_IEV", "ADJ_AGG", "ADJ_NTHEX"];
pub const DEF_BASIS: &str = "Rotation account over ten funds: EFA, EEM, EWJ and AGG from the vault's US price file, IJS, IJT, IWD, IWF, IEV and the mutual fund Northeast Investors Trust, NTHEX (one price a day, its net asset value), from separate price files; all split-adjusted, price only. Dividends enter the decisions (dividend-adjusted closes) but not the account's returns. SPY supplies only the trading calendar and the buy-and-hold benchmark. The chart's price line is SPY's, while each trade's prices are those of the fund named in its reason. Positions are valued every day at their own fund's close; no price is filled in or carried. Every quarter closes the positions and reopens them at the fixed weights; an unused high-yield eighth stays in cash at 0%. Costs: the vault fee and slippage setting is charged per side on each position (0 by default).";
const DEF_NOTE: &str = "[Unverified] Chapter 9's whole portfolio, rebuilt every quarter end: 1/8 AGG; 1/8 a high-yield fund, only after a quarter in which its total return was positive; 28.125% each in the best two of IJS, IJT, IWD, IWF, EFA; 18.75% in the best of EEM, EWJ, IEV (pdf pp.182-183, printed pp.161-162). The book reports 14.7% a year with a 20% drawdown, 1979-2007, on index data the vault does not hold, so it is not compared. The account here earns price changes only: distributions are used to rank the ETFs and to judge the high-yield fund, but are not added to the returns. A quarter of the money is in bonds whose return is mostly interest, so the account is understated. On that price-only basis it is BELOW buy and hold: 30 Sep 2003 to 21 Dec 2026, +298.0% against +631.8% for SPY, worst drawdown -49.7% against -56.5%. Second figure, computed by the lane: the same decisions on dividend-adjusted closes (distributions reinvested) give +549.8% with a worst drawdown of -48.3%; it is not comparable with the price-only SPY figure. Win rate 63.0% = 271 of 430 closed holdings (a fund kept for several quarters counts each quarter); 71.7% of 92 closed quarters were positive. The high-yield fund is Northeast Investors Trust (NTHEX), one of the three safest no-load funds named on pdf p.167. The same page says Vanguard High Yield has a minimum one-year holding period, which quarterly switching cannot respect, so that fund is not used; the book also found that timing these funds did not improve their returns. 5 unstated choices: (1) the high-yield fund, NTHEX; (2) total return is the ratio of dividend-adjusted closes; (3) the idle high-yield eighth earns 0% (cash itself is the book's, pdf p.160); (4) the decision and the fill are both at the quarter's last close (the book says after the close, so this is one session early; option: the next session's open); (5) the weights are restored to these shares at every quarter's end (pdf p.183 says each chosen fund \"will represent 28.125%\", not that the whole portfolio is rebalanced). The first decision is 30 Sep 2003, when every ranked fund and the high-yield fund have a full quarter and AGG has its first price.";

/// The funds of a rule, in the order its asset indices refer to.
pub fn funds(id: &str) -> &'static [&'static str] { if id == DEF { &DEF_FUNDS } else { &FUNDS } }

pub const BASIS: &str = "Rotation account over five funds: EFA from the vault's US price file, IWD, IVW, IWN and IJT from separate US ETF price files; all split-adjusted, price only. Dividends enter the ranking (dividend-adjusted closes) but not the account's returns. SPY supplies only the trading calendar and the buy-and-hold benchmark; the chart's price line is SPY's, while each trade's prices are those of the fund named in its reason. Positions are valued every day at their own fund's close; no price is filled in or carried. Every quarter closes the positions and reopens the two chosen ones in equal money, so a continuing holding is one trade per quarter. Costs: the vault fee and slippage setting is charged per side on each position (0 by default).";

const NOTE: &str = "[Unverified] On the last trading day of each calendar quarter the two of IWD, IVW, IWN, IJT and EFA with the best total return over that quarter are held in equal money for the next quarter (pdf pp.78-82, printed pp.57-61). Table 4.2 (first quarter 2007) is reproduced to within 0.13 of a percentage point and picks the same two, IJT and EFA. The book's long record (Table 4.3, 16.2% a year 1979-2007, worst quarterly drawdown -25%) is on index data that the vault does not hold, so it is not compared. Win rate 70.2% = 139 of 198 closed holdings; a fund kept for several quarters counts each quarter. By quarter it is 70.0% of 100. BELOW buy and hold: 31 Dec 2001 to 21 Dec 2026 the account makes +425.6% price only against +540.0% for SPY over the same dates, with a worst drawdown of -58.5% against -56.5%. The book ignores taxes and costs (pdf p.80) and warns that Yahoo adjusted prices can omit distributions (pdf p.83); the dividend-adjusted series here are Yahoo's, and against the issuer's distribution history they give the same top two at all 100 decisions. The account here earns price changes only: dividends rank the funds but are not added to the returns. 4 unstated choices: (1) total return is the ratio of dividend-adjusted closes (the book adds the distributions to the price change and divides by the starting price); (2) the decision and the fill are both at the quarter's last close (option: fill at the next session's open); (3) both holdings are reset to equal money every quarter; (4) equal returns go to the order of Table 4.1 (IWD, IVW, IWN, IJT, EFA). Runs from 31 Dec 2001, the first quarter end with a full previous quarter for EFA. Chapter 9 builds a whole portfolio (other five funds, one of three international funds, bonds); it is not part of this card.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Appel quarterly momentum: the two best of five style ETFs", group: "Appel Beating the Market, 3 Months at a Time", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &["E|\"On the last trading day of each calendar quarter, calculate the total return for each of the five ETFs ... Place your assets into the top two for the coming quarter (equal amounts in each).\" (pdf p.79, printed 58)",
            "X|\"hold for the upcoming quarter\" (pdf p.81, printed 60): the holdings are replaced at the next quarter end"],
        notes: NOTE, claim: None },
        StrategyDef { id: DEF, name: "Appel Definitive Portfolio: bonds, high yield and quarterly ETF leaders", group: "Appel Beating the Market, 3 Months at a Time", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: DEF_SERIES, book: BOOK,
        rules: &["E|\"set aside 1/8 of your portfolio assets for placement in investment-grade bonds\" (AGG); \"If the prior calendar quarter's total return of your high yield fund was positive, invest in that fund for the coming quarter\" (1/8) (pdf p.182, printed 161)",
            "E|\"The two ETFs from this list that gained the most (or lost the least) in the preceding quarter should be in your portfolio\", 28.125% each, of IJS, IJT, IWD, IWF, EFA; \"Whichever one of these three had the best returns\", 18.75%, of EEM, EWJ, IEV (pdf p.183, printed 162)",
            "X|\"Repeat your calculations at the end of the quarter\": holdings are replaced at the next quarter end (pdf p.183, printed 162)"],
        notes: DEF_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some((ID, "Appel quarterly ETF momentum", "two best of the quarter")),
    DEF => Some((DEF, "Appel Definitive Portfolio", "25% bonds, 75% quarterly ETF leaders")),
    _ => None,
} }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID || id == DEF).then(|| vec![ParamDef { key: "fill", label: "Fill: 0 = the quarter's last close, 1 = the next session's open", def: 0., min: 0., max: 1., step: 1. }])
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

/// Chapter 9: (signal bar, (index into DEF_FUNDS, weight)). Weights under 1 leave the high-yield eighth in cash.
pub fn definitive(dates: &[&str], adj: &[&[f64]]) -> Vec<(usize, Vec<(usize, f64)>)> {
    // AGG (8) is always held, so it needs only a price at the decision; the others are judged on the quarter's return
    quarter_ends(dates).windows(2).filter(|w| adj.iter().enumerate().all(|(f, a)| (f == 8 || a[w[0]].is_finite()) && a[w[1]].is_finite())).map(|w| {
        let ret = |f: usize| adj[f][w[1]] / adj[f][w[0]];
        let best = |r: std::ops::Range<usize>| { let mut v: Vec<usize> = r.collect(); v.sort_by(|&a, &b| ret(b).total_cmp(&ret(a))); v };
        let (home, abroad) = (best(0..5), best(5..8));
        let mut hold = vec![(home[0], 0.28125), (home[1], 0.28125), (abroad[0], 0.1875), (8, 0.125)];
        if ret(9) > 1. { hold.push((9, 0.125)); }
        (w[1], hold)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn definitive_weights_and_the_high_yield_quarter_rule() {
        let dates = ["2001-03-30", "2001-04-02", "2001-06-29", "2001-07-02", "2001-09-28", "2001-10-01"];
        let v: Vec<[f64; 6]> = (0..10).map(|f| { let up = 10. + f as f64 * 0.1; let y = if f == 9 { 9. } else { up }; [10., 10., up, up, y * up / 10., 1.] }).collect();
        let mut v = v;
        v[8][0] = f64::NAN; // AGG starting inside the first quarter does not delay the first decision
        let adj: Vec<&[f64]> = v.iter().map(|a| &a[..]).collect();
        let d = definitive(&dates, &adj);
        assert_eq!(d[0], (2, vec![(4, 0.28125), (3, 0.28125), (7, 0.1875), (8, 0.125), (9, 0.125)]));
        assert_eq!(d[1], (4, vec![(4, 0.28125), (3, 0.28125), (7, 0.1875), (8, 0.125)])); // the high-yield fund lost in that quarter: cash
    }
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
