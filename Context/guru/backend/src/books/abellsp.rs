//! Howard Abell, "Spread Trading: Low-Risk Strategies for Profiting from Market Relationships" (Dearborn 1997; book id `abellsp`, catalogue row D001181), Ch.5 "Seasonal, cyclical and historical spread
//! relationships" (DjVu pp.69, 71, 94): Moore Research Center seasonal spread trades printed as fixed calendar rules: "Buy Mar Wheat (CBOT) / Sell Mar Corn (CBOT), enter on approximately 08/05, exit on
//! approximately 08/30" (15 years 1981-1995, 13 winners, 2 losers) and "Buy Mar Silver (CMX) / Sell Apr Gold (CMX), entry 1/11, exit 2/15" (15 years, 14 winners, 1 loser). Two-leg spread account
//! (spread.rs) on the two Norgate continuous contracts, joined by exact date (futures::LEG2). Lane K6 (17 Dec 2026), reference authors/conv-1214/K6/abellsp_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "abellsp";
/// (id, traded contract, second leg, (entry month, day), (exit month, day), name, printed rule)
pub const CARDS: &[(&str, &str, &str, (u32, u32), (u32, u32), &str, &str)] = &[
    ("abellsp_zw_zc_0805", "&ZW", "&ZC", (8, 5), (8, 30), "Seasonal spread: buy wheat / sell corn, 5 Aug to 30 Aug", "Buy Mar Wheat(CBOT) / Sell Mar Corn(CBOT). Enter on approximately 08/05 - Exit on approximately 08/30 (Ch.5, Moore Research; 15 years 1981-1995, 13 winners, 2 losers)"),
    ("abellsp_si_gc_0111", "&SI", "&GC", (1, 11), (2, 15), "Seasonal spread: buy silver / sell gold, 11 Jan to 15 Feb", "Buy Mar Silver(CMX) / Sell Apr Gold(CMX). Entry 1/11, Exit 2/15 (Ch.5 January Spreads table, Moore Research; 15 years, 14 winners, 1 loser)"),
];
pub fn is_spread(id: &str) -> bool { CARDS.iter().any(|c| c.0 == id) }

const NOTE: &str = "[Stated rule with printed 15-year results, audit row D001181 (rules_found, lead 05:56 order, R4 #474); 4 counted unstated choices (R4 #339/#400), a labelled adaptation] Printed (Ch.5, Moore Research Center seasonal spreads): 'Buy Mar Wheat / Sell Mar Corn, enter on approximately 08/05, exit on approximately 08/30' and 'Buy Mar Silver / Sell Apr Gold, entry 1/11, exit 2/15', one contract each (no ratio is printed), a time exit; the book prints a dollar 'Protective Stop' in its detail tables and says the results are not adjusted for commission and slippage. This card tests the front-month continuous-futures spread (Norgate wheat minus corn, silver minus gold), not Moore Research's contract-month trade, which cannot be built from the vault's data. The book scan has no text layer: the printed rules and results quoted here are from the independent audit's OCR read (audit D001181.md; the seasonal tables were read from page images), not from a text extraction. Counted readings: (1) the named contract months (Mar wheat/Mar corn, Mar silver/Apr gold) cannot be built from the vault's data, so the legs are the Norgate continuous contracts (back-adjusted for the signal, unadjusted for the exposure), whose front months in those dates differ from the printed ones: a labelled adaptation, not the book's contract spread, and the printed 15-year tables are not reproduced; (2) 'approximately' is read as the first trading day on or after the printed date, both legs having a bar, with fills at that close (the book prints settlement prices); (3) the printed protective stop is not applied; (4) costs are the vault's setting per side on each leg's value (the book prints none). Each year is a separate trade; years before the second leg's data, and a year whose entry falls before the run start, are skipped.";

pub fn catalogue() -> Vec<StrategyDef> {
    CARDS.iter().map(|c| StrategyDef { id: c.0, name: c.5, group: "Abell · Spread Trading (Ch.5 Moore seasonals)", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "F|Fixed calendar rule printed by Moore Research Center in Ch.5 (one contract of each leg, no stop in the rule).",
            "E|Enter the printed spread on approximately the printed date.",
            "X|Exit the spread on approximately the printed exit date (time exit).",
        ] }).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { is_spread(id).then_some(("abellsp", "Seasonal spreads", "Moore Research")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    let c = CARDS.iter().find(|c| c.0 == id)?;
    Some(seasonal(c, x, from, to))
}

pub fn seasonal(c: &(&str, &str, &str, (u32, u32), (u32, u32), &str, &str), x: &Ctx, from: usize, to: usize) -> Result<Vec<crate::options::Pos>, String> {
    let (_, s1, s2, ent, ext, _, _) = *c;
    let m1 = crate::futures::ctx_market(x).filter(|m| m.sym == s1).ok_or_else(|| format!("not_testable: this spread runs only in the Norgate {s1} context, with Norgate {s2} as the second leg"))?;
    let m2 = crate::futures::MARKETS.iter().find(|m| m.sym == s2).ok_or("needs_data: the second contract is not defined")?;
    let miss = || format!("needs_data: the Norgate {s2} leg or an unadjusted series is not loaded");
    let (a, a_raw) = (&x.c[..], x.series("RAW.Close").ok_or_else(miss)?);
    let (b, b_raw) = (x.series(&format!("{s2}.Close")).ok_or_else(miss)?, x.series(&format!("{s2}.RAW.Close")).ok_or_else(miss)?);
    let j = spread::joint(&[a, a_raw, b, b_raw]);
    let md = |i: usize| -> (u32, u32) { let d = &x.r[i].date; (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) };
    let yr = |i: usize| -> i32 { x.r[i].date[0..4].parse().unwrap_or(0) };
    let mut out = Vec::new();
    let years: std::collections::BTreeSet<i32> = j.iter().map(|&i| yr(i)).collect();
    for y in years {
        // first joint bar on or after the printed date, within the year (a January exit belongs to the entry year's following year when the exit month precedes the entry month)
        let ey = y; let xy = if ext.0 < ent.0 { y + 1 } else { y };
        let ei = j.iter().copied().find(|&i| yr(i) == ey && md(i) >= ent);
        let xi = j.iter().copied().find(|&i| yr(i) == xy && md(i) >= ext);
        let Some(ei) = ei else { continue };
        if ei < from || ei > to { continue; }
        let (xi, open) = match xi { Some(xi) if xi <= to => (xi, false), _ => (j.partition_point(|&i| i <= to).checked_sub(1).map(|q| j[q]).unwrap_or(ei), true) };
        if xi <= ei { continue; }
        let (ea, eb) = (crate::futures::usd_per_point(m1, &x.r[ei].date), crate::futures::usd_per_point(m2, &x.r[ei].date));
        let (Some(ea), Some(eb)) = (ea, eb) else { return Err(format!("needs_data: no contract multiplier on {}", x.r[ei].date)) };
        let legs = [Leg { qty: 1., px: a, base: a_raw, mult: ea }, Leg { qty: -1., px: b, base: b_raw, mult: eb }];
        let why = if open { "still open at the last bar (marked at its close)".to_string() } else { format!("time exit at the {} close", x.r[xi].date) };
        let reason = format!("buy {s1}, sell {s2} at the {} close (unadjusted {:.2} / {:.2}); {why}", x.r[ei].date, a_raw[ei], b_raw[ei]);
        out.push(spread::position(&legs, 1., ei, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[ei].date))?);
    }
    Ok(out)
}
