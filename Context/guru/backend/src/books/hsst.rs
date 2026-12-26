//! Jeffrey A. Hirsch & John L. Person, 'Seasonal Sector Trades: 2014 Q2 Strategies' (Wiley, 2014; research share Jitin/#Manan/ ... Seasonal Sector Trades 2014 Q2, 104 pages): the 14
//! seasonal trade boxes (R4 #955: the box, not the dates of the prose) ('on or about May 14 ... hold until on or about June 25 ... 28 times in 41
//! years'). Book id `hsst`. Lane K4 (catalogue 14 Dec 2026, D013813, reopened by LEAD AUDIT 3). Each card runs only on the Norgate continuous contract of its own market (futures.rs cards).
//! Independent reference authors/catalog-1214/k4/hsst_box_ref.py.
use crate::connors::{Ctx, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hsst";
const NOTE: &str = "[Printed seasonal trade boxes; unverified] R4 #955: each page prints a trade box (Trading Day N, Hold H Days) with a year table whose entry dates move from year to year; the box is the rule, not the dates the prose names ('on or about May 14 ... until on or about June 25'). Buy (sell short) at the close of the Nth session of the box's month, close H sessions later. Four card-wide readings (R4 #339): (1) Nth session = counted on the continuous contract's own bars from the month's first bar, filled at that close; (2) 'Hold: H Days' = H sessions after the entry session, at that close; (3) the named contract month (September bonds, December wheat, ...) is the Norgate continuous contract of the same market, a declared adaptation (R4 #340), so prices and counts differ from the book's table; (4) a win is a positive close-to-close move of the back-adjusted series in the trade's direction, no costs. The same boxes are live from the Commodity Trader's Almanac (hcta, and hcta12m for sugar): each card gives the same trades as the twin it names, except the S&P 500 card: same trade box, but the twin runs on the S&P 500 cash index, so a few dates differ by a session (R4 #965). The trades the text names without a box are not coded.";

/// (id, twin): the card is the trade box its page prints (R4 #955), which another card already runs from the Almanac
pub const ROWS: &[(&str, &str)] = &[
    ("hsst_zb_0425_0820", "hcta_30_year_bond_apr_long"),
    ("hsst_sp_0425_0605", "hcta_sp_apr_long"),
    ("hsst_si_0514_0625", "hcta_silver_may_short"),
    ("hsst_kc_0522_0808", "hcta_coffee_may_short"),
    ("hsst_6b_0529_0610", "hcta_british_pound_may_short"),
    ("hsst_zb_0603_0617", "hcta_30_year_bond_jun_long"),
    ("hsst_cc_0603_h24", "hcta_cocoa_jun_long"),
    ("hsst_zs_0606_h36", "hcta_soybeans_jun_short"),
    ("hsst_zw_0609_1105", "hcta_wheat_jun_long"),
    ("hsst_sb_0616_h32", "hcta12m_06_l_sb_11"),
    ("hsst_le_0619_0206", "hcta_cattle_jun_long"),
    ("hsst_zc_0625_0731", "hcta_corn_jun_short"),
    ("hsst_6b_0627_t16", "hcta_british_pound_jun_long"),
    ("hsst_hg_0512_0530", "hcta_copper_may_short"),
];
pub fn row(id: &str) -> Option<&'static (&'static str, &'static str)> { ROWS.iter().find(|r| r.0 == id) }
pub fn reviewed(id: &str) -> bool { row(id).is_some() }

/// (id, name, rule line, Norgate symbol)
pub const SYMS: &[(&str, &str, &str, &str)] = &[
    ("hsst_zb_0425_0820", "Long 30-year bond: April trading day 18, hold 81", "trade box p.10 'Trading Day: 18 - Hold: 81 Days' (April); the text: \"going long the September 30-year bond on or about April 25, and exiting the position on or about August 20 ... 25 wins with only 11 losses\" (36 years). Same trade as hcta_30_year_bond_apr_long", "&ZB"),
    ("hsst_sp_0425_0605", "Long S&P 500: April trading day 18, hold 28", "trade box p.11 'Trading Day: 18 - Hold: 28 Days' (April); the text: \"going long the September futures contract on or about April 25 and holding until on or about June 5 has worked 21 times in 32 years\". Same trade box as hcta_sp_apr_long; the twin runs on the S&P 500 cash index, so a few dates differ by a session", "&SP"),
    ("hsst_si_0514_0625", "Short silver: May trading day 10, hold 29", "trade box p.16 'Trading Day: 10 - Hold: 29 Days' (May); the text: \"sell silver on or about May 14 and hold until on or about June 25. In the past 41 years, this trade has seen declines 28 times for a success rate of 68.3%\". Same trade as hcta_silver_may_short", "&SI"),
    ("hsst_kc_0522_0808", "Short coffee: May trading day 16, hold 54", "trade box p.17 'Trading Day: 16 - Hold: 54 Days' (May); the text: \"sell short on or about May 22 and hold through August 8. This trade has worked 29 out of the last 40 years with a 72.5% success rate\". Same trade as hcta_coffee_may_short", "&KC"),
    ("hsst_6b_0529_0610", "Short British pound: May trading day 20, hold 8", "trade box p.18 'Trading Day: 20 - Hold: 8 Days' (May); the text: \"sell on or about May 29 and hold until on or about June 10 ... worked in the past 39-year history 25 times, for a success rate of 64.1%\". Same trade as hcta_british_pound_may_short", "&6B"),
    ("hsst_zb_0603_0617", "Long 30-year bond: June trading day 2, hold 10", "trade box p.21 'Trading Day: 2 - Hold: 10 Days' (June); the text: \"new longs in the September 30-year bond on or about June 3 and exit the position on or about June 17 ... 23 wins and 12 losses with a 63.9% success rate\" (36 years). Same trade as hcta_30_year_bond_jun_long", "&ZB"),
    ("hsst_cc_0603_h24", "Long cocoa: June trading day 2, hold 24", "trade box p.22 'Trading Day: 2 - Hold: 24 Days' (June); the text: \"Going long the September contract on or about June 3 and holding for about 24 days has racked up 26 gains in 41 years for a success rate of 63.4%\". Same trade as hcta_cocoa_jun_long", "&CC"),
    ("hsst_zs_0606_h36", "Short soybeans: June trading day 5, hold 36", "trade box p.23 'Trading Day: 5 - Hold: 36 Days' (June); the text: \"Going short the September beans contract on or about June 6 and holding for about 36 days into the end of July has produced 28 gains in 44 years for a success rate of 63.6%\". Same trade as hcta_soybeans_jun_short", "&ZS"),
    ("hsst_zw_0609_1105", "Long wheat: June trading day 6, hold 105", "trade box p.25 'Trading Day: 6 - Hold: 105 Days' (June); the text: \"Enter long positions in the December contract on or about June 9 and then exit on or about November 5. Out of the past 44 years, this trade has worked 24 times for a 54.5% success rate\". Same trade as hcta_wheat_jun_long", "&ZW"),
    ("hsst_sb_0616_h32", "Long sugar: June trading day 11, hold 32", "trade box p.27 'Trading Day: 11 - Hold: 32 Days' (June); the text: \"going long sugar on or about June 16 and holding for about 32 days has delivered gains 24 times for a success rate of 61.5%\" (39 years). Same trade as hcta12m_06_l_sb_11", "&SB"),
    ("hsst_le_0619_0206", "Long live cattle: June trading day 14, hold 160", "trade box p.28 'Trading Day: 14 - Hold: 160 Days' (June); the text: \"Enter long positions on or about June 19 then exit on or about February 6. Out of the past 43 years, this trade has worked 29 times for a 67.4% success rate\". Same trade as hcta_cattle_jun_long", "&LE"),
    ("hsst_zc_0625_0731", "Short corn: June trading day 18, hold 25", "trade box p.29 'Trading Day: 18 - Hold: 25 Days' (June); the text: \"Look to sell on or about June 25 and hold through July 31 ... a win in 27 of those years for a success rate of 63.6%\" (44 years). Same trade as hcta_corn_jun_short", "&ZC"),
    ("hsst_6b_0627_t16", "Long British pound: June trading day 20, hold 16", "trade box p.30 'Trading Day: 20 - Hold: 16 Days' (June); the text: \"entering on or about June 27, holding a long position for 16 trading days, and exiting on or about July 22 has been positive 28 times for a success rate of 71.8%\" (39 years). Same trade as hcta_british_pound_jun_long", "&6B"),
    ("hsst_hg_0512_0530", "Short copper: May trading day 8, hold 13", "trade box p.15 'Trading Day: 8 - Hold: 13 Days' (May); the text: \"Shorting copper on or about May 12 and exiting on or about May 30 has produced 26 wins out of 41 years\". Same trade as hcta_copper_may_short", "&HG"),
];

pub fn catalogue() -> Vec<StrategyDef> {
    static CAT: std::sync::OnceLock<Vec<StrategyDef>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| SYMS.iter().map(|&(id, name, rule, _)| {
        let dir = dir_of(id);
        let line: &'static str = Box::leak(format!("E|{rule} (Seasonal Sector Trades: 2014 Q2 Strategies; the gate row cites the text page)").into_boxed_str());
        let rules: &'static [&'static str] = Box::leak(vec![line, "X|the same box: the position is closed H sessions after the entry session, at that close"].into_boxed_slice());
        StrategyDef { id, name, group: "Seasonal Sector Trades 2014 Q2 · dated trades", session: 0, dir: if dir > 0.0 { "Long" } else { "Short" },
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
    }).collect()).clone()
}
fn dir_of(id: &str) -> f64 { if ["hsst_si_0514_0625", "hsst_kc_0522_0808", "hsst_6b_0529_0610", "hsst_zs_0606_h36", "hsst_zc_0625_0731", "hsst_hg_0512_0530"].contains(&id) { -1.0 } else { 1.0 } }
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("hsst", "Seasonal Sector Trades 2014 Q2 · dated trades", "calendar")) }
pub fn params(_id: &str) -> Option<Vec<crate::connors::ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let &(_, twin) = row(id)?;
    let p = Params::new();
    if twin.starts_with("hcta12m_") { super::hcta12m::run(twin, x, from, to, &p) } else { super::hcta::run(twin, x, from, to, &p) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_row_runs_and_orders() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(catalogue().len(), ROWS.len());
        assert_eq!(SYMS.len(), ROWS.len());
        for (id, ..) in ROWS {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.iter().all(|z| z.exit_i >= z.legs[0].i));
        }
    }
}
