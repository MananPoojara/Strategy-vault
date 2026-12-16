//! Jeffrey A. Hirsch and John L. Person, "Commodity Trader's Almanac 2013" (Wiley 2012; research share epub excerpt, D037826): the dated seasonal trades the month-by-month text prints
//! with a market, a direction, an entry date and an exit date or a hold ("selling on or about January 4 and holding until on or about May 8 ... 30 times in the last 43 years").
//! Book id `hca13`. Lane K5 (15 Dec 2026), pattern of the hsst cards (Seasonal Sector Trades 2014 Q2). Each card runs only on the Norgate continuous contract of its own market (futures.rs CARDS_K5AL).
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hca13";
const NOTE: &str = "[Printed dated seasonal trades; unverified] Each card is one trade the almanac text prints with its market, direction and both ends or a hold. 4 card-wide unstated choices (R4 #339): (1) 'on or about' a date = the first session on or after it, at its close, in every year (a year whose first session lies more than 7 days after the date, as in the vault's first data year, is skipped); (2) 'holding for about N days' = N trading sessions; (3) the contract month the text names is the continuous Norgate contract (declared adaptation, R4 #340), so histories start where the vault's series start and differ from the book's 29-43 year records; (4) a win is a positive back-adjusted close-to-close move in the trade's direction, no costs. Trades whose text gives only one end, only a month, or no market are not coded.";

/// (id, month, day, direction, exit kind, exit a, exit b): kind 0 = calendar date (month a, day b, in the same or the next year), kind 1 = a hold of a trading sessions
pub const ROWS: &[(&str, u32, u32, f64, u8, u32, u32)] = &[
    ("hca13_6e_0104_0508", 1, 4, -1.0, 0, 5, 8),
    ("hca13_si_0220_0425", 2, 20, -1.0, 0, 4, 25),
    ("hca13_cc_0314_0417", 3, 14, -1.0, 0, 4, 17),
    ("hca13_6b_0321_0423", 3, 21, 1.0, 0, 4, 23),
    ("hca13_zb_0424_0819", 4, 24, 1.0, 0, 8, 19),
    ("hca13_hg_0510_0530", 5, 10, -1.0, 0, 5, 30),
    ("hca13_si_0514_0625", 5, 14, -1.0, 0, 6, 25),
    ("hca13_kc_0522_0808", 5, 22, -1.0, 0, 8, 8),
    ("hca13_6b_0529_0610", 5, 29, -1.0, 0, 6, 10),
    ("hca13_cc_0604_0709", 6, 4, 1.0, 0, 7, 9),
    ("hca13_sb_0617_h32", 6, 17, 1.0, 1, 32, 0),
    ("hca13_le_0620_0207", 6, 20, 1.0, 0, 2, 7),
    ("hca13_zc_0626_0801", 6, 26, -1.0, 0, 8, 1),
    ("hca13_sp_0715_0724", 7, 15, -1.0, 0, 7, 24),
    ("hca13_ng_0724_1021", 7, 24, 1.0, 0, 10, 21),
    ("hca13_cc_0725_1101", 7, 25, -1.0, 0, 11, 1),
    ("hca13_6s_0808_1016", 8, 8, 1.0, 0, 10, 16),
    ("hca13_kc_0816_0905", 8, 16, 1.0, 0, 9, 5),
    ("hca13_cc_0820_0924", 8, 20, 1.0, 0, 9, 24),
    ("hca13_gc_0826_1001", 8, 26, 1.0, 0, 10, 1),
    ("hca13_cl_0912_1210", 9, 12, -1.0, 0, 12, 10),
    ("hca13_cc_0916_1031", 9, 16, -1.0, 0, 10, 31),
    ("hca13_6b_0918_1104", 9, 18, 1.0, 0, 11, 4),
    ("hca13_si_1004_1029", 10, 4, -1.0, 0, 10, 29),
    ("hca13_6j_1016_0207", 10, 16, -1.0, 0, 2, 7),
    ("hca13_zs_1022_1107", 10, 22, 1.0, 0, 11, 7),
    ("hca13_6e_1024_0102", 10, 24, 1.0, 0, 1, 2),
    ("hca13_sp_1025_1224", 10, 25, 1.0, 0, 12, 24),
    ("hca13_he_1104_1121", 11, 4, 1.0, 0, 11, 21),
    ("hca13_cc_1106_1226", 11, 6, 1.0, 0, 12, 26),
    ("hca13_gc_1119_1204", 11, 19, 1.0, 0, 12, 4),
    ("hca13_zb_1120_0428", 11, 20, -1.0, 0, 4, 28),
    ("hca13_6s_1126_1231", 11, 26, 1.0, 0, 12, 31),
    ("hca13_zw_1207_h20", 12, 7, 1.0, 1, 20, 0),
    ("hca13_hg_1213_0224", 12, 13, 1.0, 0, 2, 24),
    ("hca13_6s_1227_0227", 12, 27, -1.0, 0, 2, 27),
    ("hca13_6b_1227_0320", 12, 27, -1.0, 0, 3, 20),
];
pub fn row(id: &str) -> Option<&'static (&'static str, u32, u32, f64, u8, u32, u32)> { ROWS.iter().find(|r| r.0 == id) }
pub fn reviewed(id: &str) -> bool { row(id).is_some() }

/// (id, name, rule line, Norgate symbol)
pub const SYMS: &[(&str, &str, &str, &str)] = &[
    ("hca13_6e_0104_0508", "Short euro fx Jan 4 to May 8", "\"selling on or about January 4 and holding until on or about May 8\" (the almanac's month text; printed record: 30 times in 43 years, 69.8%)", "&6E"),
    ("hca13_si_0220_0425", "Short silver Feb 20 to Apr 25", "\"selling on or about February 20 and holding until about April 25\" (the almanac's month text; printed record: 30 times in 40 years, 75.0%)", "&SI"),
    ("hca13_cc_0314_0417", "Short cocoa Mar 14 to Apr 17", "\"Selling on or about March 14 ... and holding until on or about April 17\" (the almanac's month text; printed record: 31 of the past 40 years)", "&CC"),
    ("hca13_6b_0321_0423", "Long british pound Mar 21 to Apr 23", "\"Entering on or about March 21, holding a long position for 22 trading days, and exiting on or about April 23\" (the almanac's month text; printed record: winners the last seven years in a row (2005-2011))", "&6B"),
    ("hca13_zb_0424_0819", "Long us t-bond Apr 24 to Aug 19", "\"going long the September 30-year bond on or about April 24 and exiting the position on or about August 19\" (the almanac's month text; printed record: 70.6% in the last 34 years)", "&ZB"),
    ("hca13_hg_0510_0530", "Short copper May 10 to May 30", "\"Getting short copper on or about May 10 and exiting on or about May 30\" (the almanac's month text; printed record: 25 wins out of 40 years)", "&HG"),
    ("hca13_si_0514_0625", "Short silver May 14 to Jun 25", "\"sell silver on or about May 14 and hold through June 25\" (the almanac's month text; printed record: 66.7% win ratio, 39 years, cumulative $60,495)", "&SI"),
    ("hca13_kc_0522_0808", "Short coffee May 22 to Aug 8", "\"sell short on or about May 22 and hold through August 8\" (the almanac's month text; printed record: not printed in this text)", "&KC"),
    ("hca13_6b_0529_0610", "Short british pound May 29 to Jun 10", "\"shorted on or about May 29 and held through June 10\" (the almanac's month text; printed record: not printed in this text)", "&6B"),
    ("hca13_cc_0604_0709", "Long cocoa Jun 4 to Jul 9", "\"Enter new long cocoa position on or about June 4; exit on or about July 9\" (the almanac's month text; printed record: not printed in this text)", "&CC"),
    ("hca13_sb_0617_h32", "Long sugar no. 11 Jun 17 hold 32 sessions", "\"going long sugar on or about June 17 and holding for about 32 days\" (the almanac's month text; printed record: 23 wins in 37 years, 61.2%, total gain $20,026)", "&SB"),
    ("hca13_le_0620_0207", "Long live cattle Jun 20 to Feb 7", "\"enter a long position in the April contract of the following year on or about June 20 and exit around February 7\" (the almanac's month text; printed record: not printed in this text)", "&LE"),
    ("hca13_zc_0626_0801", "Short corn Jun 26 to Aug 1", "\"Look to sell on or about June 26 and hold through August 1\" (the almanac's month text; printed record: 27 wins in 42 years, 64.3%)", "&ZC"),
    ("hca13_sp_0715_0724", "Short s&p 500 Jul 15 to Jul 24", "\"Sell the September S&P 500 on or about July 15 and hold until on or about July 24\" (the almanac's month text; printed record: not printed in this text)", "&SP"),
    ("hca13_ng_0724_1021", "Long natural gas Jul 24 to Oct 21", "\"Buy natural gas futures on or about July 24 and hold until about October 21\" (the almanac's month text; printed record: not printed in this text)", "&NG"),
    ("hca13_cc_0725_1101", "Short cocoa Jul 25 to Nov 1", "\"selling cocoa on or about July 25 and holding until around November 1\" (the almanac's month text; printed record: 27 times in 39 years)", "&CC"),
    ("hca13_6s_0808_1016", "Long swiss franc Aug 8 to Oct 16", "\"Go long the December Swiss franc contract ... on or about August 8, and hold until about October 16\" (the almanac's month text; printed record: not printed in this text)", "&6S"),
    ("hca13_kc_0816_0905", "Long coffee Aug 16 to Sep 5", "\"enter a new long position on or about August 16 and hold this position until about September 5\" (the almanac's month text; printed record: not printed in this text)", "&KC"),
    ("hca13_cc_0820_0924", "Long cocoa Aug 20 to Sep 24", "\"take a secondary long trade on or about August 20 and exit on approximately September 24\" (the almanac's month text; printed record: not printed in this text)", "&CC"),
    ("hca13_gc_0826_1001", "Long gold Aug 26 to Oct 1", "\"enter long positions on or about August 26 and hold until October 1\" (the almanac's month text; printed record: 22 wins in 37 years, 59.5%)", "&GC"),
    ("hca13_cl_0912_1210", "Short crude oil Sep 12 to Dec 10", "\"Selling the February futures contract on or before September 12 and holding until on or about December 10\" (the almanac's month text; printed record: 18 winning trades in 29 years)", "&CL"),
    ("hca13_cc_0916_1031", "Short cocoa Sep 16 to Oct 31", "\"sell a December futures contract short on or about September 16 and hold until on or about October 31\" (the almanac's month text; printed record: not printed in this text)", "&CC"),
    ("hca13_6b_0918_1104", "Long british pound Sep 18 to Nov 4", "\"go long around September 18, holding until about November 4\" (the almanac's month text; printed record: not printed in this text)", "&6B"),
    ("hca13_si_1004_1029", "Short silver Oct 4 to Oct 29", "\"short silver on or about October 4 until about October 29\" (the almanac's month text; printed record: not printed in this text)", "&SI"),
    ("hca13_6j_1016_0207", "Short japanese yen Oct 16 to Feb 7", "\"sell the yen on or about October 16 and hold until about February 7\" (the almanac's month text; printed record: not printed in this text)", "&6J"),
    ("hca13_zs_1022_1107", "Long soybeans Oct 22 to Nov 7", "\"go long January soybeans on or about October 22, holding until about November 7\" (the almanac's month text; printed record: not printed in this text)", "&ZS"),
    ("hca13_6e_1024_0102", "Long euro fx Oct 24 to Jan 2", "\"going long on or about October 24 and holding until about January 2\" (the almanac's month text; printed record: 8 wins and 5 losses, 61.5%)", "&6E"),
    ("hca13_sp_1025_1224", "Long s&p 500 Oct 25 to Dec 24", "\"long the March futures contract on or about the 25th and holds until December 24\" (the almanac's month text; printed record: 30 years, cumulative gain $231,888)", "&SP"),
    ("hca13_he_1104_1121", "Long lean hogs Nov 4 to Nov 21", "\"buy lean hogs on or about November 4 and exit on or about November 21\" (the almanac's month text; printed record: not printed in this text)", "&HE"),
    ("hca13_cc_1106_1226", "Long cocoa Nov 6 to Dec 26", "\"Enter a long March cocoa position on or about November 6 and hold until on or about December 26\" (the almanac's month text; printed record: not printed in this text)", "&CC"),
    ("hca13_gc_1119_1204", "Long gold Nov 19 to Dec 4", "\"go long a gold February futures contract on or about November 19 until about December 4\" (the almanac's month text; printed record: not printed in this text)", "&GC"),
    ("hca13_zb_1120_0428", "Short us t-bond Nov 20 to Apr 28", "\"short bond position on or about November 20 and holding until approximately April 28\" (the almanac's month text; printed record: not printed in this text)", "&ZB"),
    ("hca13_6s_1126_1231", "Long swiss franc Nov 26 to Dec 31", "\"go long the Swiss franc on or about November 26 and hold through year end\" (the almanac's month text; printed record: not printed in this text)", "&6S"),
    ("hca13_zw_1207_h20", "Long wheat Dec 7 hold 20 sessions", "\"Enter long positions on the May contract on or about December 7, and exit about 20 days later\" (the almanac's month text; printed record: 61.9% in 42 years, total gain $9,462)", "&ZW"),
    ("hca13_hg_1213_0224", "Long copper Dec 13 to Feb 24", "\"Go long May copper futures on or about December 13 and hold through on or about February 24\" (the almanac's month text; printed record: not printed in this text)", "&HG"),
    ("hca13_6s_1227_0227", "Short swiss franc Dec 27 to Feb 27", "\"go short the March contract on or about December 27 until on or about February 27\" (the almanac's month text; printed record: not printed in this text)", "&6S"),
    ("hca13_6b_1227_0320", "Short british pound Dec 27 to Mar 20", "\"Sell the June British pound on or around December 27 and hold until about March 20\" (the almanac's month text; printed record: not printed in this text)", "&6B"),
];

pub fn catalogue() -> Vec<StrategyDef> {
    static CAT: std::sync::OnceLock<Vec<StrategyDef>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| SYMS.iter().map(|&(id, name, rule, _)| {
        let dir = row(id).map_or(1.0, |r| r.3);
        let line: &'static str = Box::leak(format!("E|{rule}").into_boxed_str());
        let exit_line: &'static str = Box::leak(match row(id) {
            Some(&(_, _, _, _, 0, a, b)) => format!("X|the same sentence: the position is closed 'on or about' the printed exit date ({a}/{b}) = the first session on or after it, at its close"),
            Some(&(_, _, _, _, _, a, _)) => format!("X|the same sentence: the position is closed after about {a} trading sessions, at the close"),
            None => String::new() }.into_boxed_str());
        let rules: &'static [&'static str] = Box::leak(vec![line, exit_line].into_boxed_slice());
        StrategyDef { id, name, group: "Commodity Trader's Almanac 2013 · dated trades", session: 0, dir: if dir > 0.0 { "Long" } else { "Short" },
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
    }).collect()).clone()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("hca13", "Commodity Trader's Almanac 2013 · dated trades", "calendar")) }
pub fn params(_id: &str) -> Option<Vec<crate::connors::ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let &(_, em, ed, dir, kind, a, b) = row(id)?;
    if from >= to || to >= x.r.len() { return None; }
    let n = x.r.len();
    // first session on or after a 'YYYY-MM-DD' date
    let first_from = |date: &str, lo: usize| -> usize { lo + x.r[lo..].partition_point(|r| r.date.as_str() < date) };
    let y0: i32 = x.r[0].date[..4].parse().ok()?;
    let y1: i32 = x.r[n - 1].date[..4].parse().ok()?;
    let mut out = Vec::new();
    for y in y0..=y1 {
        let e = first_from(&format!("{y:04}-{em:02}-{ed:02}"), 0);
        if e >= n || x.r[e].date[..4] != format!("{y:04}") || e < from || e >= to { continue; }
        // a year whose first session is more than 7 days after the printed date is a data gap (the file starts later), not the printed trade
        if crate::day_number(&x.r[e].date) - crate::day_number(&format!("{y:04}-{em:02}-{ed:02}")) > 7 { continue; }
        let xi = if kind == 0 {
            let xy = if (a, b) < (em, ed) { y + 1 } else { y };
            first_from(&format!("{xy:04}-{a:02}-{b:02}"), e)
        } else { e + a as usize };
        if xi >= n { continue; }
        let (xi, open) = if xi <= to { (xi, false) } else { (to, true) };
        out.push(Trade { dir, legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: if open { "open".into() } else { "calendar exit · close".into() },
            entry_kind: "close", signal_i: e, open, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bars(n: usize) -> Vec<Row> {
        let mut out = vec![]; let (mut y, mut m, mut d) = (2000, 1u32, 3u32);
        for i in 0..n { out.push(Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: 100. + i as f64, high: 101. + i as f64, low: 99. + i as f64, close: 100. + i as f64, volume: None });
            d += 1; if d > 28 { d = 1; m += 1; if m > 12 { m = 1; y += 1; } } }
        out
    }
    #[test]
    fn every_row_runs_and_orders() {
        let r = bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(catalogue().len(), ROWS.len());
        assert_eq!(SYMS.len(), ROWS.len());
        for (id, ..) in ROWS {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty() && t.iter().all(|z| z.exit_i >= z.legs[0].i));
        }
    }
}
