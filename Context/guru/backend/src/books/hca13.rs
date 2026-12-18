//! Jeffrey A. Hirsch and John L. Person, "Commodity Trader's Almanac 2013" (Wiley 2012; research share epub excerpt, D037826): the dated seasonal trades the month-by-month text prints
//! with a market, a direction, an entry date and an exit date or a hold ("selling on or about January 4 and holding until on or about May 8 ... 30 times in the last 43 years").
//! Book id `hca13`. Lane K5 (15 Dec 2026), pattern of the hsst cards (Seasonal Sector Trades 2014 Q2). One card, hca13_dated_trades (R4 #492a, K3 17 Dec 2026: the 37 cards merged, methods unchanged); p.trade picks one printed trade, run on the Norgate continuous contract of the market chosen as the instrument (futures.rs CARDS_K5AL).
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hca13";
const NOTE: &str = "[Printed dated seasonal trades; unverified] The card is the almanac's month-by-month text: 37 printed trades, each a market, a direction, an entry and an exit date or a hold (the rule list). Choose the market as the instrument and the trade with p.trade (1 to 37 as listed; 0 = the first printed trade of that market only, not that market's whole calendar, several markets have several trades); a p.trade that belongs to another market is refused with a message. Trade numbers by Norgate market (the default p.trade 0 shows only the first of them): &6B 4,9,23,37; &6E 1,27; &6J 25; &6S 17,33,36; &CC 3,10,16,19,22,30; &CL 21; &GC 20,31; &HE 29; &HG 6,35; &KC 8,18; &LE 12; &NG 15; &SB 11; &SI 2,7,24; &SP 14,28; &ZB 5,32; &ZC 13; &ZS 26; &ZW 34. 4 card-wide unstated choices (R4 #339): (1) 'on or about' a date = the first session on or after it, at its close, in every year (a year whose first session lies more than 7 days after the date, as in the vault's first data year, is skipped); (2) 'holding for about N days' = N trading sessions; (3) the contract month the text names is the continuous Norgate contract (declared adaptation, R4 #340), so histories start where the vault's series start and differ from the book's 29-43 year records; (4) a win is a positive back-adjusted close-to-close move in the trade's direction, no costs. Trades whose text gives only one end, only a month, or no market are not coded.";
pub const ID: &str = "hca13_dated_trades";

/// (Norgate symbol, month, day, direction, exit kind, exit a, exit b) in the printed order (trade number = position + 1): kind 0 = calendar date (month a, day b, same or next year), kind 1 = a hold of a trading sessions
pub const ROWS: &[(&str, u32, u32, f64, u8, u32, u32)] = &[
    ("&6E", 1, 4, -1.0, 0, 5, 8), // 1
    ("&SI", 2, 20, -1.0, 0, 4, 25), // 2
    ("&CC", 3, 14, -1.0, 0, 4, 17), // 3
    ("&6B", 3, 21, 1.0, 0, 4, 23), // 4
    ("&ZB", 4, 24, 1.0, 0, 8, 19), // 5
    ("&HG", 5, 10, -1.0, 0, 5, 30), // 6
    ("&SI", 5, 14, -1.0, 0, 6, 25), // 7
    ("&KC", 5, 22, -1.0, 0, 8, 8), // 8
    ("&6B", 5, 29, -1.0, 0, 6, 10), // 9
    ("&CC", 6, 4, 1.0, 0, 7, 9), // 10
    ("&SB", 6, 17, 1.0, 1, 32, 0), // 11
    ("&LE", 6, 20, 1.0, 0, 2, 7), // 12
    ("&ZC", 6, 26, -1.0, 0, 8, 1), // 13
    ("&SP", 7, 15, -1.0, 0, 7, 24), // 14
    ("&NG", 7, 24, 1.0, 0, 10, 21), // 15
    ("&CC", 7, 25, -1.0, 0, 11, 1), // 16
    ("&6S", 8, 8, 1.0, 0, 10, 16), // 17
    ("&KC", 8, 16, 1.0, 0, 9, 5), // 18
    ("&CC", 8, 20, 1.0, 0, 9, 24), // 19
    ("&GC", 8, 26, 1.0, 0, 10, 1), // 20
    ("&CL", 9, 12, -1.0, 0, 12, 10), // 21
    ("&CC", 9, 16, -1.0, 0, 10, 31), // 22
    ("&6B", 9, 18, 1.0, 0, 11, 4), // 23
    ("&SI", 10, 4, -1.0, 0, 10, 29), // 24
    ("&6J", 10, 16, -1.0, 0, 2, 7), // 25
    ("&ZS", 10, 22, 1.0, 0, 11, 7), // 26
    ("&6E", 10, 24, 1.0, 0, 1, 2), // 27
    ("&SP", 10, 25, 1.0, 0, 12, 24), // 28
    ("&HE", 11, 4, 1.0, 0, 11, 21), // 29
    ("&CC", 11, 6, 1.0, 0, 12, 26), // 30
    ("&GC", 11, 19, 1.0, 0, 12, 4), // 31
    ("&ZB", 11, 20, -1.0, 0, 4, 28), // 32
    ("&6S", 11, 26, 1.0, 0, 12, 31), // 33
    ("&ZW", 12, 7, 1.0, 1, 20, 0), // 34
    ("&HG", 12, 13, 1.0, 0, 2, 24), // 35
    ("&6S", 12, 27, -1.0, 0, 2, 27), // 36
    ("&6B", 12, 27, -1.0, 0, 3, 20), // 37
];

pub fn catalogue() -> Vec<StrategyDef> {
    static CAT: std::sync::OnceLock<Vec<StrategyDef>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| {
        let rules: &'static [&'static str] = Box::leak(vec![
            "E|Trade 1: \"selling on or about January 4 and holding until on or about May 8\" (the almanac's month text; printed record: 30 times in 43 years, 69.8%)",
            "E|Trade 2: \"selling on or about February 20 and holding until about April 25\" (the almanac's month text; printed record: 30 times in 40 years, 75.0%)",
            "E|Trade 3: \"Selling on or about March 14 ... and holding until on or about April 17\" (the almanac's month text; printed record: 31 of the past 40 years)",
            "E|Trade 4: \"Entering on or about March 21, holding a long position for 22 trading days, and exiting on or about April 23\" (the almanac's month text; printed record: winners the last seven years in a row (2005-2011))",
            "E|Trade 5: \"going long the September 30-year bond on or about April 24 and exiting the position on or about August 19\" (the almanac's month text; printed record: 70.6% in the last 34 years)",
            "E|Trade 6: \"Getting short copper on or about May 10 and exiting on or about May 30\" (the almanac's month text; printed record: 25 wins out of 40 years)",
            "E|Trade 7: \"sell silver on or about May 14 and hold through June 25\" (the almanac's month text; printed record: 66.7% win ratio, 39 years, cumulative $60,495)",
            "E|Trade 8: \"sell short on or about May 22 and hold through August 8\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 9: \"shorted on or about May 29 and held through June 10\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 10: \"Enter new long cocoa position on or about June 4; exit on or about July 9\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 11: \"going long sugar on or about June 17 and holding for about 32 days\" (the almanac's month text; printed record: 23 wins in 37 years, 61.2%, total gain $20,026)",
            "E|Trade 12: \"enter a long position in the April contract of the following year on or about June 20 and exit around February 7\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 13: \"Look to sell on or about June 26 and hold through August 1\" (the almanac's month text; printed record: 27 wins in 42 years, 64.3%)",
            "E|Trade 14: \"Sell the September S&P 500 on or about July 15 and hold until on or about July 24\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 15: \"Buy natural gas futures on or about July 24 and hold until about October 21\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 16: \"selling cocoa on or about July 25 and holding until around November 1\" (the almanac's month text; printed record: 27 times in 39 years)",
            "E|Trade 17: \"Go long the December Swiss franc contract ... on or about August 8, and hold until about October 16\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 18: \"enter a new long position on or about August 16 and hold this position until about September 5\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 19: \"take a secondary long trade on or about August 20 and exit on approximately September 24\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 20: \"enter long positions on or about August 26 and hold until October 1\" (the almanac's month text; printed record: 22 wins in 37 years, 59.5%)",
            "E|Trade 21: \"Selling the February futures contract on or before September 12 and holding until on or about December 10\" (the almanac's month text; printed record: 18 winning trades in 29 years)",
            "E|Trade 22: \"sell a December futures contract short on or about September 16 and hold until on or about October 31\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 23: \"go long around September 18, holding until about November 4\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 24: \"short silver on or about October 4 until about October 29\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 25: \"sell the yen on or about October 16 and hold until about February 7\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 26: \"go long January soybeans on or about October 22, holding until about November 7\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 27: \"going long on or about October 24 and holding until about January 2\" (the almanac's month text; printed record: 8 wins and 5 losses, 61.5%)",
            "E|Trade 28: \"long the March futures contract on or about the 25th and holds until December 24\" (the almanac's month text; printed record: 30 years, cumulative gain $231,888)",
            "E|Trade 29: \"buy lean hogs on or about November 4 and exit on or about November 21\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 30: \"Enter a long March cocoa position on or about November 6 and hold until on or about December 26\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 31: \"go long a gold February futures contract on or about November 19 until about December 4\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 32: \"short bond position on or about November 20 and holding until approximately April 28\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 33: \"go long the Swiss franc on or about November 26 and hold through year end\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 34: \"Enter long positions on the May contract on or about December 7, and exit about 20 days later\" (the almanac's month text; printed record: 61.9% in 42 years, total gain $9,462)",
            "E|Trade 35: \"Go long May copper futures on or about December 13 and hold through on or about February 24\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 36: \"go short the March contract on or about December 27 until on or about February 27\" (the almanac's month text; printed record: not printed in this text)",
            "E|Trade 37: \"Sell the June British pound on or around December 27 and hold until about March 20\" (the almanac's month text; printed record: not printed in this text)",
            "X|Trade 1: closed 'on or about' the printed exit date (5/8) = the first session on or after it, at its close",
            "X|Trade 2: closed 'on or about' the printed exit date (4/25) = the first session on or after it, at its close",
            "X|Trade 3: closed 'on or about' the printed exit date (4/17) = the first session on or after it, at its close",
            "X|Trade 4: closed 'on or about' the printed exit date (4/23) = the first session on or after it, at its close",
            "X|Trade 5: closed 'on or about' the printed exit date (8/19) = the first session on or after it, at its close",
            "X|Trade 6: closed 'on or about' the printed exit date (5/30) = the first session on or after it, at its close",
            "X|Trade 7: closed 'on or about' the printed exit date (6/25) = the first session on or after it, at its close",
            "X|Trade 8: closed 'on or about' the printed exit date (8/8) = the first session on or after it, at its close",
            "X|Trade 9: closed 'on or about' the printed exit date (6/10) = the first session on or after it, at its close",
            "X|Trade 10: closed 'on or about' the printed exit date (7/9) = the first session on or after it, at its close",
            "X|Trade 11: closed after about 32 trading sessions, at the close",
            "X|Trade 12: closed 'on or about' the printed exit date (2/7) = the first session on or after it, at its close",
            "X|Trade 13: closed 'on or about' the printed exit date (8/1) = the first session on or after it, at its close",
            "X|Trade 14: closed 'on or about' the printed exit date (7/24) = the first session on or after it, at its close",
            "X|Trade 15: closed 'on or about' the printed exit date (10/21) = the first session on or after it, at its close",
            "X|Trade 16: closed 'on or about' the printed exit date (11/1) = the first session on or after it, at its close",
            "X|Trade 17: closed 'on or about' the printed exit date (10/16) = the first session on or after it, at its close",
            "X|Trade 18: closed 'on or about' the printed exit date (9/5) = the first session on or after it, at its close",
            "X|Trade 19: closed 'on or about' the printed exit date (9/24) = the first session on or after it, at its close",
            "X|Trade 20: closed 'on or about' the printed exit date (10/1) = the first session on or after it, at its close",
            "X|Trade 21: closed 'on or about' the printed exit date (12/10) = the first session on or after it, at its close",
            "X|Trade 22: closed 'on or about' the printed exit date (10/31) = the first session on or after it, at its close",
            "X|Trade 23: closed 'on or about' the printed exit date (11/4) = the first session on or after it, at its close",
            "X|Trade 24: closed 'on or about' the printed exit date (10/29) = the first session on or after it, at its close",
            "X|Trade 25: closed 'on or about' the printed exit date (2/7) = the first session on or after it, at its close",
            "X|Trade 26: closed 'on or about' the printed exit date (11/7) = the first session on or after it, at its close",
            "X|Trade 27: closed 'on or about' the printed exit date (1/2) = the first session on or after it, at its close",
            "X|Trade 28: closed 'on or about' the printed exit date (12/24) = the first session on or after it, at its close",
            "X|Trade 29: closed 'on or about' the printed exit date (11/21) = the first session on or after it, at its close",
            "X|Trade 30: closed 'on or about' the printed exit date (12/26) = the first session on or after it, at its close",
            "X|Trade 31: closed 'on or about' the printed exit date (12/4) = the first session on or after it, at its close",
            "X|Trade 32: closed 'on or about' the printed exit date (4/28) = the first session on or after it, at its close",
            "X|Trade 33: closed 'on or about' the printed exit date (12/31) = the first session on or after it, at its close",
            "X|Trade 34: closed after about 20 trading sessions, at the close",
            "X|Trade 35: closed 'on or about' the printed exit date (2/24) = the first session on or after it, at its close",
            "X|Trade 36: closed 'on or about' the printed exit date (2/27) = the first session on or after it, at its close",
            "X|Trade 37: closed 'on or about' the printed exit date (3/20) = the first session on or after it, at its close",
        ].into_boxed_slice());
        vec![StrategyDef { id: ID, name: "Commodity Trader's Almanac 2013: the 37 dated seasonal trades (p.trade picks one)", group: "Commodity Trader's Almanac 2013 · dated trades", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }]
    }).clone()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hca13", "Commodity Trader's Almanac 2013 · dated trades", "calendar")) }
pub fn params(id: &str) -> Option<Vec<crate::connors::ParamDef>> {
    (id == ID).then(|| vec![crate::connors::ParamDef { key: "trade", label: "Printed trade 1 to 37 as listed in the rules (0 = the first printed trade of the chosen market)", def: 0., min: 0., max: 37., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let sym = crate::futures::ctx_market(x).map(|m| m.sym); // None only for a synthetic test context
    let want = p.get("trade").copied().unwrap_or(0.).round().clamp(0., ROWS.len() as f64) as usize;
    let k = if want == 0 { match sym { Some(s) => ROWS.iter().position(|r| r.0 == s)?, None => 0 } } else { want - 1 };
    let &(rs, em, ed, dir, kind, a, b) = ROWS.get(k)?;
    if let Some(s) = sym.filter(|s| *s != rs) {
        let own: Vec<String> = ROWS.iter().enumerate().filter(|(_, r)| r.0 == s).map(|(i, _)| (i + 1).to_string()).collect();
        crate::fut1::refuse(format!("not_testable: printed trade {} belongs to the market {rs}, not the chosen {s}; open the card on {rs}, or on {s} use p.trade 0 or one of {}", k + 1, own.join(", ")));
        return None;
    }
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
        out.push(Trade { dir, legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: if open { "open".into() } else { format!("printed trade {}: calendar exit · close", k + 1) },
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
    fn one_card_with_thirty_seven_trades_and_each_runs() {
        let r = bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let c = catalogue();
        assert_eq!(c.len(), 1);
        assert_eq!(ROWS.len(), 37);
        assert_eq!(c[0].rules.iter().filter(|l| l.starts_with("E|Trade ")).count(), 37);
        assert_eq!(c[0].rules.iter().filter(|l| l.starts_with("X|Trade ")).count(), 37);
        for k in 1..=ROWS.len() {
            let mut p = Params::new(); p.insert("trade".into(), k as f64);
            let t = run(ID, &x, 0, r.len() - 1, &p).unwrap();
            assert!(!t.is_empty() && t.iter().all(|z| z.exit_i >= z.legs[0].i), "trade {k}");
        }
    }
}
