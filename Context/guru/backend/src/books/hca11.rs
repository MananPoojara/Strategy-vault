//! Jeffrey A. Hirsch and John L. Person, "Commodity Trader's Almanac 2011" (catalogue row D013811): the 60 dated seasonal trades of the weekly calendar (pdf pp.14-120). Book id `hca11`.
//! One card, `hca11_calendar_trades` (R4 #487c: one card per book with every calendar trade in its rule list). Each weekly day block prints "Start Long|Short market (contract month) - accuracy since a year - End date - Page n";
//! the start dates were read from the page images by OCR (RapidOCR, authors/conv-1214/k3/ocr/D013811, weekdays checked against the 2011 calendar). The card runs on the Norgate continuous contract of the market chosen as the
//! instrument (futures.rs CARDS_K3HC); p.trade picks one of the 60 printed trades (0 = the first printed trade of that market), because several trades of a market overlap in time. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hca11";
pub const ID: &str = "hca11_calendar_trades";
const NOTE: &str = "[Printed dated seasonal trades; unverified] The card is the almanac's weekly calendar: 60 printed trades, each a direction, a market with its contract month, a start day in the 2011 calendar, an end date and the printed accuracy since a year (the rule list). Choose the market as the instrument and the trade with p.trade (1 to 60 as listed; 0 = the first printed trade of that market). 4 card-wide unstated choices (R4 #339): (1) the start and end are the 2011 calendar's month and day, used in every year, and a date is taken as the first session on or after it, at its close (a year whose first session lies more than 7 days after the date, as in the vault's first data year, is skipped); (2) the exit is the next occurrence of the printed end date after the start (the same or the next year); (3) the contract month the line names is the continuous contract of the market, a declared adaptation (R4 #340); (4) a win is a positive back-adjusted close-to-close move in the trade's direction, no costs. The default run (p.trade 0) shows trade 1 of the chosen market only, not the almanac's whole calendar for that market (T-Bond has four printed trades: 5, 17, 24 and 53); a p.trade that belongs to another market is refused with a message naming the right market Trade numbers by Norgate market (the default p.trade 0 shows only the first of them): &6B 16,23,31,42,59; &6E 2,15,39,47; &6J 6,14,45; &6S 35,55,60; &CC 13,25,34,37,41,51; &CL 8,40; &GC 9,38,43,52; &HE 50; &HG 20,58; &KC 22,36; &LE 19,29; &NG 12,33; &SB 11,28,54; &SI 10,21,44; &SP 1,4,18,32,48; &ZB 5,17,24,53; &ZC 30,49,57; &ZS 7,26,46; &ZW 3,27,56.. The weekdays of the start days were read from the page images and agree with the 2011 calendar. The book prints a year-by-year table for each trade (entry date and price per contract) that is not coded; the printed accuracy is a statement, compared in the gate row over the same years.";

/// (Norgate symbol, start month, start day, direction, end month, end day), in the printed order (trade number = position + 1)
pub const ROWS: &[(&str, u32, u32, f64, u32, u32)] = &[
    ("&SP", 1, 4, -1.0, 1, 21), // 1
    ("&6E", 1, 5, -1.0, 2, 9), // 2
    ("&ZW", 1, 5, -1.0, 5, 9), // 3
    ("&SP", 1, 24, 1.0, 2, 2), // 4
    ("&ZB", 2, 3, -1.0, 4, 7), // 5
    ("&6J", 2, 8, 1.0, 5, 9), // 6
    ("&ZS", 2, 11, 1.0, 5, 27), // 7
    ("&CL", 2, 14, 1.0, 5, 11), // 8
    ("&GC", 2, 17, -1.0, 3, 15), // 9
    ("&SI", 2, 17, -1.0, 4, 25), // 10
    ("&SB", 2, 18, -1.0, 4, 15), // 11
    ("&NG", 2, 23, 1.0, 4, 21), // 12
    ("&CC", 3, 14, -1.0, 4, 14), // 13
    ("&6J", 3, 14, -1.0, 4, 1), // 14
    ("&6E", 3, 15, -1.0, 3, 28), // 15
    ("&6B", 3, 21, 1.0, 4, 20), // 16
    ("&ZB", 4, 27, 1.0, 8, 22), // 17
    ("&SP", 4, 27, 1.0, 6, 7), // 18
    ("&LE", 5, 3, -1.0, 6, 15), // 19
    ("&HG", 5, 11, -1.0, 5, 31), // 20
    ("&SI", 5, 13, -1.0, 6, 24), // 21
    ("&KC", 5, 23, -1.0, 8, 9), // 22
    ("&6B", 5, 27, -1.0, 6, 9), // 23
    ("&ZB", 6, 2, 1.0, 6, 16), // 24
    ("&CC", 6, 2, 1.0, 7, 7), // 25
    ("&ZS", 6, 7, -1.0, 7, 28), // 26
    ("&ZW", 6, 8, 1.0, 11, 4), // 27
    ("&SB", 6, 15, 1.0, 8, 1), // 28
    ("&LE", 6, 20, 1.0, 2, 7), // 29
    ("&ZC", 6, 24, -1.0, 8, 1), // 30
    ("&6B", 6, 28, 1.0, 7, 21), // 31
    ("&SP", 7, 15, -1.0, 7, 26), // 32
    ("&NG", 7, 26, 1.0, 10, 21), // 33
    ("&CC", 7, 27, -1.0, 11, 3), // 34
    ("&6S", 8, 8, 1.0, 10, 14), // 35
    ("&KC", 8, 16, 1.0, 9, 2), // 36
    ("&CC", 8, 18, 1.0, 9, 22), // 37
    ("&GC", 8, 24, 1.0, 9, 29), // 38
    ("&6E", 9, 8, 1.0, 9, 30), // 39
    ("&CL", 9, 13, -1.0, 12, 9), // 40
    ("&CC", 9, 15, -1.0, 11, 1), // 41
    ("&6B", 9, 19, 1.0, 11, 3), // 42
    ("&GC", 10, 4, -1.0, 11, 8), // 43
    ("&SI", 10, 5, -1.0, 10, 31), // 44
    ("&6J", 10, 18, -1.0, 2, 9), // 45
    ("&ZS", 10, 24, 1.0, 11, 9), // 46
    ("&6E", 10, 26, 1.0, 1, 4), // 47
    ("&SP", 10, 27, 1.0, 12, 27), // 48
    ("&ZC", 10, 28, 1.0, 5, 10), // 49
    ("&HE", 11, 2, 1.0, 11, 21), // 50
    ("&CC", 11, 4, 1.0, 12, 23), // 51
    ("&GC", 11, 17, 1.0, 12, 2), // 52
    ("&ZB", 11, 18, -1.0, 4, 25), // 53
    ("&SB", 11, 23, -1.0, 2, 7), // 54
    ("&6S", 11, 25, 1.0, 12, 30), // 55
    ("&ZW", 12, 7, 1.0, 1, 6), // 56
    ("&ZC", 12, 8, 1.0, 1, 11), // 57
    ("&HG", 12, 14, 1.0, 2, 23), // 58
    ("&6B", 12, 28, -1.0, 3, 20), // 59
    ("&6S", 12, 28, -1.0, 2, 28), // 60
];

pub fn catalogue() -> Vec<StrategyDef> {
    static CAT: std::sync::OnceLock<Vec<StrategyDef>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| {
        let rules: &'static [&'static str] = Box::leak(vec![
            "E|Trade 1: Start Short S&P 500 (H, March) on Jan 4 (Tuesday in the 2011 calendar), end Jan 21; printed accuracy 57.1 percent since 1983, table on page 14",
            "E|Trade 2: Start Short Euro FX (H, March) on Jan 5 (Wednesday in the 2011 calendar), end Feb 9; printed accuracy 91.7 percent since 1999, table on page 16",
            "E|Trade 3: Start Short Wheat (N, July) on Jan 5 (Wednesday in the 2011 calendar), end May 9; printed accuracy 68.3 percent since 1970, table on page 18",
            "E|Trade 4: Start Long S&P 500 (H, March) on Jan 24 (Monday in the 2011 calendar), end Feb 2; printed accuracy 71.4 percent since 1983, table on page 20",
            "E|Trade 5: Start Short US T-Bond (M, June) on Feb 3 (Thursday in the 2011 calendar), end Apr 7; printed accuracy 66.7 percent since 1978, table on page 126",
            "E|Trade 6: Start Long Japanese Yen (M, June) on Feb 8 (Tuesday in the 2011 calendar), end May 9; printed accuracy 55.9 percent since 1977, table on page 126",
            "E|Trade 7: Start Long Soybeans (N, July) on Feb 11 (Friday in the 2011 calendar), end May 27; printed accuracy 54.8 percent since 1969, table on page 24",
            "E|Trade 8: Start Long Crude Oil (N, July) on Feb 14 (Monday in the 2011 calendar), end May 11; printed accuracy 85.2 percent since 1984, table on page 26",
            "E|Trade 9: Start Short Gold (J, April) on Feb 17 (Thursday in the 2011 calendar), end Mar 15; printed accuracy 63.9 percent since 1975, table on page 126",
            "E|Trade 10: Start Short Silver (K, May) on Feb 17 (Thursday in the 2011 calendar), end Apr 25; printed accuracy 76.3 percent since 1973, table on page 28",
            "E|Trade 11: Start Short Sugar No. 11 (N, July) on Feb 18 (Friday in the 2011 calendar), end Apr 15; printed accuracy 55.3 percent since 1973, table on page 126",
            "E|Trade 12: Start Long Natural Gas (N, July) on Feb 23 (Wednesday in the 2011 calendar), end Apr 21; printed accuracy 75.0 percent since 1991, table on page 32",
            "E|Trade 13: Start Short Cocoa (N, July) on Mar 14 (Monday in the 2011 calendar), end Apr 14; printed accuracy 76.3 percent since 1973, table on page 34",
            "E|Trade 14: Start Short Japanese Yen (M, June) on Mar 14 (Monday in the 2011 calendar), end Apr 1; printed accuracy 73.5 percent since 1977, table on page 126",
            "E|Trade 15: Start Short Euro FX (M, June) on Mar 15 (Tuesday in the 2011 calendar), end Mar 28; printed accuracy 66.7 percent since 1999, table on page 126",
            "E|Trade 16: Start Long British Pound (M, June) on Mar 21 (Monday in the 2011 calendar), end Apr 20; printed accuracy 70.6 percent since 1976, table on page 36",
            "E|Trade 17: Start Long US T-Bond (U, September) on Apr 27 (Wednesday in the 2011 calendar), end Aug 22; printed accuracy 68.8 percent since 1978, table on page 42",
            "E|Trade 18: Start Long S&P 500 (U, September) on Apr 27 (Wednesday in the 2011 calendar), end Jun 7; printed accuracy 71.4 percent since 1982, table on page 126",
            "E|Trade 19: Start Short Live Cattle (V, October) on May 3 (Tuesday in the 2011 calendar), end Jun 15; printed accuracy 61.8 percent since 1976, table on page 44",
            "E|Trade 20: Start Short Copper (N, July) on May 11 (Wednesday in the 2011 calendar), end May 31; printed accuracy 62.2 percent since 1973, table on page 48",
            "E|Trade 21: Start Short Silver (N, July) on May 13 (Friday in the 2011 calendar), end Jun 24; printed accuracy 64.9 percent since 1973, table on page 50",
            "E|Trade 22: Start Short Coffee (U, September) on May 23 (Monday in the 2011 calendar), end Aug 9; printed accuracy 72.2 percent since 1974, table on page 52",
            "E|Trade 23: Start Short British Pound (U, September) on May 27 (Friday in the 2011 calendar), end Jun 9; printed accuracy 65.7 percent since 1975, table on page 126",
            "E|Trade 24: Start Long US T-Bond (U, September) on Jun 2 (Thursday in the 2011 calendar), end Jun 16; printed accuracy 65.6 percent since 1978, table on page 127",
            "E|Trade 25: Start Long Cocoa (U, September) on Jun 2 (Thursday in the 2011 calendar), end Jul 7; printed accuracy 64.9 percent since 1973, table on page 127",
            "E|Trade 26: Start Short Soybeans (U, September) on Jun 7 (Tuesday in the 2011 calendar), end Jul 28; printed accuracy 65.0 percent since 1970, table on page 127",
            "E|Trade 27: Start Long Wheat (Z, December) on Jun 8 (Wednesday in the 2011 calendar), end Nov 4; printed accuracy 55.0 percent since 1970, table on page 127",
            "E|Trade 28: Start Long Sugar No. 11 (V, October) on Jun 15 (Wednesday in the 2011 calendar), end Aug 1; printed accuracy 60.0 percent since 1975, table on page 58",
            "E|Trade 29: Start Long Live Cattle (J, April) on Jun 20 (Monday in the 2011 calendar), end Feb 7; printed accuracy 65.0 percent since 1970, table on page 60",
            "E|Trade 30: Start Short Corn (U, September) on Jun 24 (Friday in the 2011 calendar), end Aug 1; printed accuracy 67.5 percent since 1970, table on page 62",
            "E|Trade 31: Start Long British Pound (U, September) on Jun 28 (Tuesday in the 2011 calendar), end Jul 21; printed accuracy 68.6 percent since 1975, table on page 127",
            "E|Trade 32: Start Short S&P 500 (U, September) on Jul 15 (Friday in the 2011 calendar), end Jul 26; printed accuracy 67.9 percent since 1982, table on page 66",
            "E|Trade 33: Start Long Natural Gas (X, November) on Jul 26 (Tuesday in the 2011 calendar), end Oct 21; printed accuracy 60.0 percent since 1990, table on page 68",
            "E|Trade 34: Start Short Cocoa (Z, December) on Jul 27 (Wednesday in the 2011 calendar), end Nov 3; printed accuracy 67.6 percent since 1973, table on page 127",
            "E|Trade 35: Start Long Swiss Franc (Z, December) on Aug 8 (Monday in the 2011 calendar), end Oct 14; printed accuracy 71.4 percent since 1975, table on page 70",
            "E|Trade 36: Start Long Coffee (Z, December) on Aug 16 (Tuesday in the 2011 calendar), end Sep 2; printed accuracy 66.7 percent since 1974, table on page 72",
            "E|Trade 37: Start Long Cocoa (Z, December) on Aug 18 (Thursday in the 2011 calendar), end Sep 22; printed accuracy 67.6 percent since 1973, table on page 76",
            "E|Trade 38: Start Long Gold (Z, December) on Aug 24 (Wednesday in the 2011 calendar), end Sep 29; printed accuracy 60.0 percent since 1975, table on page 78",
            "E|Trade 39: Start Long Euro FX (Z, December) on Sep 8 (Thursday in the 2011 calendar), end Sep 30; printed accuracy 90.9 percent since 1999, table on page 127",
            "E|Trade 40: Start Short Crude Oil (G, February) on Sep 13 (Tuesday in the 2011 calendar), end Dec 9; printed accuracy 66.7 percent since 1983, table on page 80",
            "E|Trade 41: Start Short Cocoa (Z, December) on Sep 15 (Thursday in the 2011 calendar), end Nov 1; printed accuracy 70.3 percent since 1973, table on page 127",
            "E|Trade 42: Start Long British Pound (Z, December) on Sep 19 (Monday in the 2011 calendar), end Nov 3; printed accuracy 65.7 percent since 1975, table on page 84",
            "E|Trade 43: Start Short Gold (Z, December) on Oct 4 (Tuesday in the 2011 calendar), end Nov 8; printed accuracy 62.9 percent since 1975, table on page 127",
            "E|Trade 44: Start Short Silver (Z, December) on Oct 5 (Wednesday in the 2011 calendar), end Oct 31; printed accuracy 60.5 percent since 1972, table on page 86",
            "E|Trade 45: Start Short Japanese Yen (H, March) on Oct 18 (Tuesday in the 2011 calendar), end Feb 9; printed accuracy 61.8 percent since 1976, table on page 88",
            "E|Trade 46: Start Long Soybeans (F, January) on Oct 24 (Monday in the 2011 calendar), end Nov 9; printed accuracy 61.9 percent since 1968, table on page 92",
            "E|Trade 47: Start Long Euro FX (H, March) on Oct 26 (Wednesday in the 2011 calendar), end Jan 4; printed accuracy 72.7 percent since 1999, table on page 94",
            "E|Trade 48: Start Long S&P 500 (H, March) on Oct 27 (Thursday in the 2011 calendar), end Dec 27; printed accuracy 75.0 percent since 1982, table on page 96",
            "E|Trade 49: Start Long Corn (N, July) on Oct 28 (Friday in the 2011 calendar), end May 10; printed accuracy 50.0 percent since 1968, table on page 98",
            "E|Trade 50: Start Long Lean Hogs (G, February) on Nov 2 (Wednesday in the 2011 calendar), end Nov 21; printed accuracy 65.9 percent since 1969, table on page 102",
            "E|Trade 51: Start Long Cocoa (H, March) on Nov 4 (Friday in the 2011 calendar), end Dec 23; printed accuracy 52.6 percent since 1972, table on page 127",
            "E|Trade 52: Start Long Gold (G, February) on Nov 17 (Thursday in the 2011 calendar), end Dec 2; printed accuracy 54.3 percent since 1975, table on page 104",
            "E|Trade 53: Start Short US T-Bond (M, June) on Nov 18 (Friday in the 2011 calendar), end Apr 25; printed accuracy 54.5 percent since 1977, table on page 106",
            "E|Trade 54: Start Short Sugar No. 11 (H, March) on Nov 23 (Wednesday in the 2011 calendar), end Feb 7; printed accuracy 55.3 percent since 1972, table on page 127",
            "E|Trade 55: Start Long Swiss Franc (H, March) on Nov 25 (Friday in the 2011 calendar), end Dec 30; printed accuracy 54.3 percent since 1975, table on page 127",
            "E|Trade 56: Start Long Wheat (K, May) on Dec 7 (Wednesday in the 2011 calendar), end Jan 6; printed accuracy 60.0 percent since 1970, table on page 110",
            "E|Trade 57: Start Long Corn (N, July) on Dec 8 (Thursday in the 2011 calendar), end Jan 11; printed accuracy 65.0 percent since 1970, table on page 127",
            "E|Trade 58: Start Long Copper (K, May) on Dec 14 (Wednesday in the 2011 calendar), end Feb 23; printed accuracy 68.4 percent since 1972, table on page 112",
            "E|Trade 59: Start Short British Pound (M, June) on Dec 28 (Wednesday in the 2011 calendar), end Mar 20; printed accuracy 68.6 percent since 1975, table on page 114",
            "E|Trade 60: Start Short Swiss Franc (H, March) on Dec 28 (Wednesday in the 2011 calendar), end Feb 28; printed accuracy 74.3 percent since 1975, table on page 116",
            "X|Each trade is closed on the first session on or after its printed end date (the same or the next year), at the close",
        ].into_boxed_slice());
        vec![StrategyDef { id: ID, name: "Commodity Trader's Almanac 2011: the 60 dated seasonal calendar trades (p.trade picks one)", group: "Seasonal trades", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE,
            claim: claim("60 dated trades", "n/a", "accuracy since the 1960s and 1970s printed per trade (for example 57.1 percent S&P 500 short)", "days to months", "futures, 2011 edition") }]
    }).clone()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hca11", "Almanac 2011 calendar trades", "60 dated trades")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "trade", label: "Printed trade 1 to 60 as listed in the rules (0 = the first printed trade of the chosen market)", def: 0., min: 0., max: 60., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let sym = crate::futures::ctx_market(x).map(|m| m.sym); // None only for a synthetic test context
    let want = p.get("trade").copied().unwrap_or(0.).round().clamp(0., ROWS.len() as f64) as usize;
    let k = if want == 0 { match sym { Some(s) => ROWS.iter().position(|r| r.0 == s)?, None => 0 } } else { want - 1 };
    let &(rs, em, ed, dir, a, b) = ROWS.get(k)?;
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
        let xy = if (a, b) < (em, ed) { y + 1 } else { y };
        let xi = first_from(&format!("{xy:04}-{a:02}-{b:02}"), e);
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
    #[test]
    fn one_card_with_sixty_trades() {
        let c = catalogue();
        assert_eq!(c.len(), 1);
        assert_eq!(ROWS.len(), 60);
        assert_eq!(c[0].rules.iter().filter(|r| r.starts_with("E|Trade ")).count(), 60);
        assert!(family_of(ID).is_some() && params(ID).is_some());
    }
}
