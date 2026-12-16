//! Jeffrey A. Hirsch & John L. Person, 'Seasonal Sector Trades: 2014 Q2 Strategies' (Wiley, 2014; research share Jitin/#Manan/ ... Seasonal Sector Trades 2014 Q2, 104 pages): the 14 dated
//! seasonal trades the text prints with an entry date, an exit date or a hold, the market and the book's own win count ('on or about May 14 ... hold until on or about June 25 ... 28 times in 41
//! years'). Book id `hsst`. Lane K4 (catalogue 14 Dec 2026, D013813, reopened by LEAD AUDIT 3). Each card runs only on the Norgate continuous contract of its own market (futures.rs cards).
//! Independent reference authors/catalog-1214/k4/hsst_ref.py.
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hsst";
const NOTE: &str = "[Printed dated seasonal trades; unverified] Each card is one trade the Q2 book prints with both ends: 'sell silver on or about May 14 and hold until on or about June 25 ... declines 28 times [in 41 years]' (p.16), '... going long the September 30-year bond on or about April 25, and exiting the position on or about August 20 ... 25 wins with only 11 losses [36 years]', and so on (pages are cited in each gate row). Four card-wide readings (R4 #339): (1) 'on or about' a date = the first session of the continuous contract on or after that calendar date, at its close, in every year of the series; an exit date, likewise; (2) 'holding for about N days' = N trading sessions after the entry session (the Almanac's trade boxes count the hold in trading days, and 36 sessions from June 6 reaches 'the end of July' as the soybean text says); (3) the book's named contract month (September bonds, December wheat, ...) is the Norgate continuous contract of the same market, a declared adaptation (R4 #340), so counts can differ from the book's contract-by-contract history; (4) a win is a positive close-to-close move of the back-adjusted series in the trade's direction, no costs. The trades the text names with only an exit, a loose window ('mid-June') or a bare tendency are not coded.";

/// (id, month, day, direction, exit kind, exit a, exit b): kind 0 = calendar date (month a, day b, in the same or the next year), kind 1 = a hold of a trading sessions
pub const ROWS: &[(&str, u32, u32, f64, u8, u32, u32)] = &[
    ("hsst_zb_0425_0820", 4, 25, 1.0, 0, 8, 20),
    ("hsst_sp_0425_0605", 4, 25, 1.0, 0, 6, 5),
    ("hsst_si_0514_0625", 5, 14, -1.0, 0, 6, 25),
    ("hsst_kc_0522_0808", 5, 22, -1.0, 0, 8, 8),
    ("hsst_6b_0529_0610", 5, 29, -1.0, 0, 6, 10),
    ("hsst_zb_0603_0617", 6, 3, 1.0, 0, 6, 17),
    ("hsst_cc_0603_h24", 6, 3, 1.0, 1, 24, 0),
    ("hsst_zs_0606_h36", 6, 6, -1.0, 1, 36, 0),
    ("hsst_zw_0609_1105", 6, 9, 1.0, 0, 11, 5),
    ("hsst_sb_0616_h32", 6, 16, 1.0, 1, 32, 0),
    ("hsst_le_0619_0206", 6, 19, 1.0, 0, 2, 6),
    ("hsst_zc_0625_0731", 6, 25, -1.0, 0, 7, 31),
    ("hsst_6b_0627_t16", 6, 27, 1.0, 1, 16, 0),
    ("hsst_hg_0512_0530", 5, 12, -1.0, 0, 5, 30),
];
pub fn row(id: &str) -> Option<&'static (&'static str, u32, u32, f64, u8, u32, u32)> { ROWS.iter().find(|r| r.0 == id) }
pub fn reviewed(id: &str) -> bool { row(id).is_some() }

/// (id, name, rule line, Norgate symbol)
pub const SYMS: &[(&str, &str, &str, &str)] = &[
    ("hsst_zb_0425_0820", "Long 30-year bond Apr 25 to Aug 20", "\"going long the September 30-year bond on or about April 25, and exiting the position on or about August 20 ... 25 wins with only 11 losses\" (36 years)", "&ZB"),
    ("hsst_sp_0425_0605", "Long S&P 500 Apr 25 to Jun 5", "\"going long the September futures contract on or about April 25 and holding until on or about June 5 has worked 21 times in 32 years\"", "&SP"),
    ("hsst_si_0514_0625", "Short silver May 14 to Jun 25", "\"sell silver on or about May 14 and hold until on or about June 25. In the past 41 years, this trade has seen declines 28 times for a success rate of 68.3%\"", "&SI"),
    ("hsst_kc_0522_0808", "Short coffee May 22 to Aug 8", "\"sell short on or about May 22 and hold through August 8. This trade has worked 29 out of the last 40 years with a 72.5% success rate\"", "&KC"),
    ("hsst_6b_0529_0610", "Short British pound May 29 to Jun 10", "\"sell on or about May 29 and hold until on or about June 10 ... worked in the past 39-year history 25 times, for a success rate of 64.1%\"", "&6B"),
    ("hsst_zb_0603_0617", "Long 30-year bond Jun 3 to Jun 17", "\"new longs in the September 30-year bond on or about June 3 and exit the position on or about June 17 ... 23 wins and 12 losses with a 63.9% success rate\" (36 years)", "&ZB"),
    ("hsst_cc_0603_h24", "Long cocoa Jun 3, hold 24 sessions", "\"Going long the September contract on or about June 3 and holding for about 24 days has racked up 26 gains in 41 years for a success rate of 63.4%\"", "&CC"),
    ("hsst_zs_0606_h36", "Short soybeans Jun 6, hold 36 sessions", "\"Going short the September beans contract on or about June 6 and holding for about 36 days into the end of July has produced 28 gains in 44 years for a success rate of 63.6%\"", "&ZS"),
    ("hsst_zw_0609_1105", "Long wheat Jun 9 to Nov 5", "\"Enter long positions in the December contract on or about June 9 and then exit on or about November 5. Out of the past 44 years, this trade has worked 24 times for a 54.5% success rate\"", "&ZW"),
    ("hsst_sb_0616_h32", "Long sugar Jun 16, hold 32 sessions", "\"going long sugar on or about June 16 and holding for about 32 days has delivered gains 24 times for a success rate of 61.5%\" (39 years)", "&SB"),
    ("hsst_le_0619_0206", "Long live cattle Jun 19 to Feb 6", "\"Enter long positions on or about June 19 then exit on or about February 6. Out of the past 43 years, this trade has worked 29 times for a 67.4% success rate\"", "&LE"),
    ("hsst_zc_0625_0731", "Short corn Jun 25 to Jul 31", "\"Look to sell on or about June 25 and hold through July 31 ... a win in 27 of those years for a success rate of 63.6%\" (44 years)", "&ZC"),
    ("hsst_6b_0627_t16", "Long British pound Jun 27, hold 16 sessions", "\"entering on or about June 27, holding a long position for 16 trading days, and exiting on or about July 22 has been positive 28 times for a success rate of 71.8%\" (39 years)", "&6B"),
    ("hsst_hg_0512_0530", "Short copper May 12 to May 30", "\"Shorting copper on or about May 12 and exiting on or about May 30 has produced 26 wins out of 41 years\"", "&HG"),
];

pub fn catalogue() -> Vec<StrategyDef> {
    static CAT: std::sync::OnceLock<Vec<StrategyDef>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| SYMS.iter().map(|&(id, name, rule, _)| {
        let dir = row(id).map_or(1.0, |r| r.3);
        let line: &'static str = Box::leak(format!("E|{rule} (Seasonal Sector Trades: 2014 Q2 Strategies; the gate row cites the text page)").into_boxed_str());
        let exit_line: &'static str = Box::leak(match row(id) { Some(&(_, _, _, _, 0, a, b)) => format!("X|the same sentence: the position is closed 'on or about' the printed exit date ({a}/{b}) = the first session on or after it, at its close"), Some(&(_, _, _, _, _, a, _)) => format!("X|the same sentence: the position is held 'about' {a} days (read as {a} trading sessions) and closed at that close"), None => String::new() }.into_boxed_str());
        let rules: &'static [&'static str] = Box::leak(vec![line, exit_line].into_boxed_slice());
        StrategyDef { id, name, group: "Seasonal Sector Trades 2014 Q2 · dated trades", session: 0, dir: if dir > 0.0 { "Long" } else { "Short" },
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
    }).collect()).clone()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("hsst", "Seasonal Sector Trades 2014 Q2 · dated trades", "calendar")) }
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
