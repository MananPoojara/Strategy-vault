//! John Konnayil Vincent, "Profiting from Hedge Funds: Winning Strategies for the Little Guy" (Wiley 2013; D080591),
//! "Sector Rotation Model" (printed pp.185-188 = pdf pp.213-216, Table 18.3), "SMA Based Model" (printed pp.188-190 = pdf pp.216-218, Table 18.4) and the fixed Swensen mix (printed pp.183-185, Table 18.2). Book id `vinphf`.
//! Lane K4 (R4 #621, #632). All three run on the rotation account (books/rotation.rs); this file holds the quarter-date decisions.
//! Independent reference and the printed-table comparison: authors/code-1123/k4vin/.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vinphf";
pub const TOP2: &str = "vinphf_top2";
pub const SMA: &str = "vinphf_sma200";
pub const SWENSEN: &str = "vinphf_swensen";
/// Table 18.2 weights, in FUNDS order (printed p.183).
pub const WEIGHTS: [f64; 6] = [0.30, 0.15, 0.05, 0.20, 0.15, 0.15];
/// Swensen's six funds in the book's order (printed p.183). VTI, VEU, VWO and TIP come from extra_data/us/ETF_<T>.csv.
pub const FUNDS: [&str; 6] = ["VTI", "VEU", "VWO", "VNQ", "TLT", "TIP"];
const SERIES: &[&str] = &["ETF_VTI.Open", "ETF_VTI.Close", "ETF_VEU.Open", "ETF_VEU.Close", "ETF_VWO.Open", "ETF_VWO.Close", "ETF_TIP.Open", "ETF_TIP.Close"];

pub const BASIS: &str = "Rotation account over six funds: VNQ and TLT from the vault's US price file, VTI, VEU, VWO and TIP from separate US ETF price files; all split-adjusted, price only (dividends excluded). SPY supplies only the trading calendar and the buy-and-hold benchmark; the chart's price line is SPY's, while each trade's prices are those of the fund named in its reason. Positions are valued every day at their own fund's close; no price is filled in or carried. A run that starts between two quarter dates is in cash until the next one. Every quarter closes the positions and reopens the chosen ones in equal money (the Swensen mix: at its fixed weights), so a continuing holding is one trade per quarter; with nothing chosen the account is in cash and earns nothing. Costs: the vault fee and slippage setting is charged per side on each position (0 by default).";

const NOTE_TOP2: &str = "[Unverified] Each quarter the two of VTI, VEU, VWO, VNQ, TLT and TIP with the best price change over the previous quarter are held in equal money (printed pp.185-188, rule p.186; pdf pp.213-216). Price only: dividends are excluded. 3 unstated choices: (1) the quarter date is the 15th of February, May, August and November, or the next session (read from the printed column dates); (2) the previous quarter's performance is the close-to-close price change between two quarter dates; (3) the decision and the fill are both at the quarter date's close (option: fill at the next session's open). Table 18.3 (printed p.187), 15 Aug 2007 to 15 Aug 2012, $100,000: the book ends at $149,447, this rule on our prices at $168,621, ABOVE the book; most of that gap comes from the one quarter around 15 Feb 2010. The two funds are the printed ones at 17 of 21 quarter dates; the printed funds bought on our prices end at $161,014. Different quarters (ours / printed): 15 Aug 2007 TIP+VWO / VEU+TIP; 15 Nov 2007 VEU+VWO / VWO+TLT; 15 Feb 2008 TLT+TIP / VEU+TIP; 16 Feb 2010 VTI+VNQ / VTI+TIP. For the first three of these our price changes rank the funds otherwise, so slips in the book's table are probable, not proven. Column 2/15/2010 of both tables is a holiday that the book prices at the 12 Feb close (the card takes the next session, as for 2/17/2009): with the 12 Feb close for that column the holdings agree at 18 of 21 dates and the totals are $153,660 (Table 18.3; printed funds $158,343) and $157,147 (Table 18.4; printed funds $166,212). Dividend-adjusted closes were tried and fit the tables worse (14 of 21 holdings, $190,113 and $144,603), so the card is price only. Over the full history the card ends BELOW buy and hold of SPY from its first purchase on 15 Aug 2007 (+89.6% against +418.6% over the same dates). The text on p.186 names the second fund at the start as TLT for inflation protected securities; Table 18.3 has TIP. Twins: the dvetf cards also buy the two best ETFs, over other funds, look-backs and intervals. Runs from 15 Aug 2007 (VEU is listed in March 2007); no run before all six funds have two quarter dates.";
const NOTE_SMA: &str = "[Unverified] Each quarter every one of VTI, VEU, VWO, VNQ, TLT and TIP whose close is above its own 200-day average is held in equal money; with none above, the account is in cash (printed pp.188-190, rule p.188; pdf pp.216-218). A fund with fewer than 200 closes has no average and is not held (this matters only before 19 Dec 2007). Price only: dividends are excluded. 4 unstated choices: (1) the quarter date is the 15th of February, May, August and November, or the next session (read from the printed column dates); (2) the average is the 200 closes up to and including that day, and 'above' is strictly above; (3) the decision and the fill are both at the quarter date's close (option: fill at the next session's open); (4) the account is all cash when no fund is above its average (5 quarter dates: November 2015 and February, May, August and November 2022). Table 18.4 (printed p.190), 15 Aug 2007 to 15 Aug 2012, $100,000: the book ends at $166,136, this rule on our prices at $154,625. The funds are the printed ones at 17 of 21 quarter dates; the printed funds bought on our prices end at $166,471, close to the book. Different quarters (ours / printed): 15 Feb 2008 TLT+TIP / VEU+TLT+TIP (VEU was 7.64% below its 200-day average); 15 May 2008 all six / all but VNQ (VNQ 4.9% above its average); 15 May 2009 VWO+TIP / VEU+VWO+TIP (VEU 1.6% below); 16 Feb 2010 includes VEU / without VEU (VEU 2.4% above). For the first three of these quarters slips in the book's table are probable, not proven. Column 2/15/2010 of both tables is a holiday that the book prices at the 12 Feb close (the card takes the next session, as for 2/17/2009): with the 12 Feb close for that column the holdings agree at 18 of 21 dates and the totals are $153,660 (Table 18.3; printed funds $158,343) and $157,147 (Table 18.4; printed funds $166,212). Dividend-adjusted closes were tried and fit the tables worse (14 of 21 holdings, $190,113 and $144,603), so the card is price only. Over the full history the card ends BELOW buy and hold of SPY from its first purchase on 15 May 2007 (+132.5% against +385.8% over the same dates). Twins: fivy_sma10 and gadm_ma10_sp500 time one asset against its 10-month average; no live card holds every fund of a set that is above its 200-day average.";

const NOTE_SWENSEN: &str = "[Unverified] The book's fixed Swensen mix: VTI 30%, VEU 15%, VWO 5%, VNQ 20%, TLT 15%, TIP 15%, brought back to these weights on every quarter date (printed pp.183-185, Table 18.2; pdf pp.211-213). Price only: dividends are excluded. 4 unstated choices: (1) the quarter date is the 15th of February, May, August and November, or the next session; (2) the rebalance is at that date's close (option: the next session's open); (3) the account starts on 15 May 2007, the first quarter date with all six funds, not at the book's 15 Aug 2007; (4) the whole account is sold and bought back every quarter. Table 18.2, 15 Aug 2007 to 15 Aug 2012, $100,000: the book ends at $113,707, this rule on our prices at $114,225. Column 2/15/2010 is a holiday that the book prices at the 12 Feb close: with that close 19 of the 20 printed totals after the start are within 0.6% of ours; 15 Nov 2007 is 3.0% off, cause unknown. After the February 2008 column every later total is 0.46-0.55% above the book; the gap comes from the 15 Nov 2007 and 15 Feb 2008 columns. What the book says against it (printed p.185): over 17 Aug 2009 to 15 Aug 2012 it returned 39.85% against 43.46% for the S&P 500; at 2/17/2009 it was down almost 35%; the drawdowns make it unsuitable for a plan aimed at absolute returns, and it suits passive investors only. The book also says the mix returned +13.71% over the five years, that this compares favorably to an S&P 500 that was flat, and that it shows some protection from drawdowns (printed p.185). With a fee or slippage above 0 the engine charges a full sale and purchase of all six funds every quarter, where the book needs only small adjustments, so costs are overstated. In the trade list win 60.5% and +0.91% count each fund in each quarter as one holding, a 5% VWO slice like the 30% VTI one; as a portfolio, 67.9% of 78 quarters were winners, +1.13% on average. Over the full history this card ends BELOW buy and hold of SPY from its first purchase on 15 May 2007 (+101.7% against +385.8% over the same dates). Twins: gaa_6040, fasi_6040 and fkpp_permanent are other fixed mixes over other funds and weights.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Vincent Profiting from Hedge Funds · Quarterly ETF models", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, rules, notes, claim: None };
    vec![
        d(TOP2, "Vincent sector rotation: each quarter the two best of six asset-class ETFs", &[
            "E|\"allocates assets equally among the two best-performing asset classes from the previous quarter\" (p.186)",
            "X|\"The existing positions (VEU and TLT) were liquidated, and the funds realized were equally distributed between TLT and VWO.\" (p.186)"][..], NOTE_TOP2),
        d(SMA, "Vincent 200-day average: each quarter every asset-class ETF above its average", &[
            "E|\"if the position considered is above the 200-day SMA, go long, else liquidate the position and stay in cash\" (p.188)",
            "X|\"else liquidate the position and stay in cash\" (p.188): a fund no longer above its average is sold at the quarter date",
            "E|\"At the end of each quarter, the rule is invoked again to decide which positions to go long in the following quarter. The assets are again distributed across the longs identified.\" (pp.188-189)"][..], NOTE_SMA),
        d(SWENSEN, "Vincent Swensen mix: six asset-class ETFs at fixed weights, rebalanced quarterly", &[
            "E|allocation percentages: Domestic equity: 30 percent, Foreign developed equity: 15 percent, Emerging markets equity: 5 percent, Real estate investment trusts (REIT): 20 percent, U.S. Treasury Bonds: 15 percent, Treasury inflation protected securities: 15 percent (p.183)",
            "X|\"position sizes were increased or decreased to retain the recommended allocation\" (p.185)"][..], NOTE_SWENSEN),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        TOP2 => Some((TOP2, "Vincent sector rotation", "two best of the previous quarter")),
        SMA => Some((SMA, "Vincent SMA model", "all funds above the 200-day average")),
        SWENSEN => Some((SWENSEN, "Vincent Swensen mix", "fixed weights, quarterly rebalance")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    matches!(id, TOP2 | SMA | SWENSEN).then(|| vec![ParamDef { key: "fill", label: "Fill: 0 = the quarter date's close, 1 = the next session's open", def: 0., min: 0., max: 1., step: 1. }])
}

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

/// Quarter-date decisions as (signal bar, funds to hold as indices into FUNDS). `c` holds the six funds' closes aligned to the calendar.
pub fn decisions(id: &str, dates: &[&str], c: &[Vec<f64>]) -> Vec<(usize, Vec<usize>)> {
    let due = |d: &str| matches!(&d[5..7], "02" | "05" | "08" | "11") && &d[8..] >= "15";
    let quarter: Vec<usize> = (1..dates.len()).filter(|&k| due(dates[k]) && !(due(dates[k - 1]) && dates[k - 1][..7] == dates[k][..7])).collect();
    let listed = |k: usize| c.iter().all(|a| a[k].is_finite());
    let mut out = vec![];
    for (n, &k) in quarter.iter().enumerate() {
        if !listed(k) { continue; }
        let hold = if id == SWENSEN {
            (0..c.len()).collect()
        } else if id == TOP2 {
            let Some(q) = n.checked_sub(1).map(|n| quarter[n]).filter(|&q| listed(q)) else { continue };
            let mut rank: Vec<usize> = (0..c.len()).collect();
            rank.sort_by(|&a, &b| (c[b][k] / c[b][q]).total_cmp(&(c[a][k] / c[a][q])));
            rank.truncate(2);
            rank
        } else {
            (0..c.len()).filter(|&a| {
                let last: Vec<f64> = c[a][..=k].iter().rev().copied().filter(|v| v.is_finite()).take(200).collect();
                last.len() == 200 && c[a][k] > last.iter().sum::<f64>() / 200.
            }).collect()
        };
        out.push((k, hold));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quarter_dates_top_two_and_the_200_day_average() {
        // every calendar day of 2001 and Jan-Feb 2002 as a session; fund a rises a+1 per day, fund 0 falls
        let dates: Vec<String> = [(2001, 12), (2002, 2)].iter().flat_map(|&(y, m)| (1..=m).flat_map(move |m| (1..=28).map(move |d| format!("{y}-{m:02}-{d:02}")))).collect();
        let dates: Vec<&str> = dates.iter().map(String::as_str).collect();
        let c: Vec<Vec<f64>> = (0..6).map(|a| (0..dates.len()).map(|k| if a == 0 { 1000. - k as f64 } else { 100. + (a * k) as f64 }).collect()).collect();
        let top = decisions(TOP2, &dates, &c);
        assert_eq!(top.iter().map(|d| dates[d.0]).collect::<Vec<_>>(), ["2001-05-15", "2001-08-15", "2001-11-15", "2002-02-15"]);
        assert!(top.iter().all(|d| d.1 == [5, 4]));
        let sma = decisions(SMA, &dates, &c);
        assert!(sma[0].1.is_empty() && dates[sma[0].0] == "2001-02-15"); // no average yet
        assert_eq!(sma.last().unwrap().1, [1, 2, 3, 4, 5]); // the falling fund is below its average
        assert!(decisions(SWENSEN, &dates, &c).iter().all(|d| d.1 == [0, 1, 2, 3, 4, 5]));
        assert_eq!(WEIGHTS.iter().sum::<f64>(), 1.0);
    }
}
