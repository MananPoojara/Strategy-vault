//! ContiCommodity Research Services, "Seasonality in Agricultural Futures Markets" (1983; X-11 seasonality study), Chapter Six outright trading records (printed pp.59-136) and the Trading Calendar (printed pp.358-360, pdf pp.362-364): each outright is traded once a year,
//! "initiated in the month of the seasonal low, and liquidated in the month of the seasonal high" (bull) or the reverse (bear), at the average price of those months, one contract, rolls included, no commissions (pp.15-16, 22). Catalogue book D015972, audit report
//! authors/catalog-1214/audit-reads/reports/D015972.md. Book id `scagf`. Lane K2 (catalogue 1214, 17 Dec 2026). Independent check authors/catalog-1214/K2w/scagf_cmp.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "scagf";
pub const ID: &str = "scagf_calendar";
pub fn reviewed(id: &str) -> bool { id == ID }

/// (Norgate symbol, entry month, exit month, long): the "All Years" outright trading records, "Position in <entry> at / <exit> at", Initiate Long / Initiate Short.
pub const CAL: &[(&str, u32, u32, bool)] = &[
    ("&ZC", 4, 8, true), ("&ZO", 2, 3, false), ("&ZS", 1, 6, true), ("&ZM", 10, 6, true), ("&ZW", 10, 5, false),
    ("&LE", 5, 12, false), ("&HE", 3, 7, true), ("&CC", 1, 9, true), ("&KC", 10, 6, true), ("&CT", 11, 1, true), ("&OJ", 10, 1, false), ("&SB", 11, 7, false), ("&ZL", 1, 8, true), ("&GF", 4, 10, false),
];

pub const NOTE: &str = "[Declared adaptation (R4 #340) + 3 card-specific unstated choices (R4 #339), numbered one per item] Book rule (pp.15-16, 22, trading records ch.6, Trading Calendar pp.358-360): per commodity a fixed seasonal trade, long (bull) from the seasonal-low month to the seasonal-high month, or short (bear) from the high to the low; one contract a year, entry and exit at the average price of the month, rolls included, no commissions. The calendar run here is the book's 'All Years' outright record of each market held by the vault (corn Apr-Aug long, oats Feb-Mar short, soybeans Jan-Jun long, soybean meal Oct-Jun long, wheat Oct-May short, live cattle May-Dec short, hogs Mar-Jul long, cocoa Jan-Sep long, coffee Oct-Jun long, cotton Nov-Jan long, orange juice Oct-Jan short, sugar Nov-Jul short); soybean oil (Jan-Aug long) and feeder cattle (Apr-Oct short; the book's own feeder cattle page says 'No Seasonality', so this is the least supported trade of the calendar) are now registered as engine markets (&ZL, &GF) and coded; pork bellies and potatoes are not coded because the vault holds no Norgate series for them (missing series), spreads and crushes need contract-month data, and the bull-year and bear-year variants rest on the fundamental carryover judgement (declared omissions, not coded). Three counted choices: (1) the month-average price is replaced by the close of the first trading day on or after the 15th of the entry (exit) month (the middle of the month; the book's own best and worst scenarios bracket the average); (2) a trade needs both its entry and its exit inside the tested window, an exit after the last bar closes the position there, marked open; (3) the series is the Norgate back-adjusted continuous contract, whose entry-to-exit difference is the rolled position's result (the book's contract-by-contract rolls are not reproduced). Sugar's default run stops on 1980-07-15 after 2 trades: the engine's ruin stop ends it on the back-adjusted short, so its list is much shorter than the other markets'. The book's results are in-sample on 1971-80 and the held data start in 1977-80.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "ContiCommodity seasonal calendar: each outright bought (or sold) in its seasonal-low (high) month and closed in the seasonal-high (low) month", group: "ContiCommodity · Seasonality in Agricultural Futures Markets",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|(per-commodity record pages: corn p.63, oats p.67, soybeans p.71, soybean meal p.79, wheat p.95, live cattle p.103, lean hogs p.107, cocoa p.115, coffee p.119, cotton p.123, orange juice p.127, sugar p.135) \"A bull spread or long net position was initiated in the month of the seasonal low\" ... \"If a bear spread or short net position provided the most profitable seasonal move, it was initiated at the seasonal high\" (p.22); per commodity the trading record names the entry and exit month (Position in Apr at / Aug at ...)",
            "X|\"and it was liquidated in the month of the seasonal high\" / \"liquidated at the seasonal low\"; entry and exit at the average settlement price of the months, one contract a year, rollover included (pp.15-16, 22)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("scagf", "ContiCommodity seasonal calendar", "seasonal-low month to seasonal-high month")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "day", label: "Entry and exit on the first trading day on or after this day of the month (15)", def: 15., min: 1., max: 28., step: 1. }])
}

fn ym(d: &str) -> Option<(i32, u32, u32)> { Some((d.get(0..4)?.parse().ok()?, d.get(5..7)?.parse().ok()?, d.get(8..10)?.parse().ok()?)) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let sym = crate::futures::ctx_market(x)?.sym;
    let &(_, em, xm, long) = CAL.iter().find(|r| r.0 == sym)?;
    let schema = params(id)?;
    let day = p.get("day").copied().unwrap_or_else(|| schema[0].def).round() as u32;
    let c = &x.c;
    // first bar on or after `day` of the given month, within [from, to]
    let pick = |y: i32, m: u32| -> Option<usize> { (from..=to).find(|&t| ym(&x.r[t].date).map_or(false, |(yy, mm, dd)| yy == y && mm == m && dd >= day)) };
    let (y0, y1) = (ym(&x.r[from].date)?.0, ym(&x.r[to].date)?.0);
    let d = if long { 1. } else { -1. };
    let mut out = vec![];
    for y in y0..=y1 {
        let Some(e) = pick(y, em) else { continue };
        let xy = if xm > em { y } else { y + 1 };
        match pick(xy, xm) {
            Some(xi) if xi > e => out.push(mk(d, e, c[e], "close", xi, c[xi], "seasonal exit month", false, e)),
            _ => { if to > e && ym(&x.r[to].date).map_or(false, |(ty, tm, _)| (ty, tm) < (xy, xm)) { out.push(mk(d, e, c[e], "close", to, c[to], "open", true, e)); } }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("scagf_x", &x, 0, 30, &Params::new()).is_none());
        assert!(run(ID, &x, 0, 30, &Params::new()).is_none()); // not a held futures market: refused, never an empty list
    }
    #[test]
    fn calendar_symbols_exist_and_months_valid() {
        for &(s, e, x, _) in CAL { assert!(crate::futures::MARKETS.iter().any(|m| m.sym == s), "{s}"); assert!(e != x && (1..=12).contains(&e) && (1..=12).contains(&x)); }
    }
}
