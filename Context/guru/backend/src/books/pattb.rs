//! Bill Eykyn, "Price Action Trading: Day-Trading the T-Bonds off PAT" (2003; research share copy), ch.7 'The Oops trade' p.73-74 and glossary p.145:
//! Larry Williams' Oops rule as the book prints it: "If the market opens below Yesterday's Low and trades back to Yesterday's Low, then buy Yesterday's Low." Long only.
//! Book id `pattb`. Lane K4 (catalogue-1214, D001503; lead audit 16 Dec 2026 16:34 found the rule). Independent reference authors/catalog-1214/k4/pattb_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "pattb";
const ID: &str = "pattb_oops";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (p.73, glossary p.145): \"If the market opens below Yesterday's Low and trades back to Yesterday's Low, then buy Yesterday's Low\"; \"The concept does not usually work the other way round i.e. selling Yesterday's High\". The book is a day-trading book (flat by the close); its stops and profit exits are chart support / resistance and report stand-asides, which are not objective. Unstated: (1) the buy is a limit fill at yesterday's low on the day the high reaches it; (2) the position is closed at that day's close (day trade); (3) no stop is applied (the book's stop is read from support and resistance); (4) a day that opens at or above yesterday's low gives no trade, and the long side only is coded as printed. Adaptation: the book trades the FTSE 100 and the T-bond future intraday; no intraday bars are held, so the rule runs on daily bars of the Norgate FTSE 100 and US T-bond continuous futures (the open, the prior low and the touch are daily values). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Oops trade: open below yesterday's low, buy yesterday's low, exit at the close", group: "Price Action Trading (T-bonds) · Oops", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"If the market opens below Yesterday's Low and trades back to Yesterday's Low, then buy Yesterday's Low\" (p.73, glossary p.145)",
            "X|\"day trading\": the position is flat by the close of the day (the introduction, adaptation: closed at the day's close)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("pattb_oops", "Oops trade", "gap reversal")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() || x.series("RAW.Close").is_none() { return Some(Vec::new()); }
    let mut out = Vec::new();
    for t in from.max(1)..=to {
        let yl = x.l[t - 1];
        if ![x.o[t], x.h[t], yl, x.c[t]].iter().all(|v| v.is_finite()) { continue; }
        if x.o[t] < yl && x.h[t] >= yl {
            out.push(Trade { dir: 1., legs: vec![Leg { i: t, px: yl, w: 1. }], exit_i: t, exit_px: x.c[t], reason: "close".into(), entry_kind: "limit", signal_i: t, open: false, exits: vec![] });
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn run_bars(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "US T-Bond (Norgate &ZB)".into(), date: format!("2020-01-{:02}", i + 1), open: b.0, high: b.1, low: b.2, close: b.3, volume: Some(0.) }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), v.iter().map(|b| b.3).collect());
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn opens_below_yl_and_trades_back_buys_yl_and_exits_at_the_close() {
        let t = run_bars(&[(100., 102., 99., 101.), (98., 99.5, 97., 98.5)]);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].px, t[0].exit_px, t[0].dir), (99., 98.5, 1.));
    }
    #[test]
    fn no_trade_when_the_low_is_not_regained_or_the_open_is_not_below() {
        assert!(run_bars(&[(100., 102., 99., 101.), (98., 98.9, 97., 98.5)]).is_empty());
        assert!(run_bars(&[(100., 102., 99., 101.), (99., 100., 98., 98.5)]).is_empty());
    }
    /// Dumps the card's trades on a real Norgate file (PATTB_DUMP=<out.tsv>, PATTB_DIR=<norgate dir>, PATTB_SYM=&ZB) for authors/catalog-1214/k4/pattb_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(dir), Ok(sym)) = (std::env::var("PATTB_DUMP"), std::env::var("PATTB_DIR"), std::env::var("PATTB_SYM")) else { return };
        let rd = |f: String| -> std::collections::BTreeMap<String, [f64; 4]> {
            std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1).filter_map(|l| {
                let c: Vec<&str> = l.split(',').map(|s| s.trim_matches('"')).collect();
                Some((c[0].to_string(), [c[3].parse().ok()?, c[4].parse().ok()?, c[5].parse().ok()?, c[6].parse().ok()?]))
            }).collect()
        };
        let (raw, adj) = (rd(format!("{sym}.csv")), rd(format!("{sym}_CCB.csv")));
        let dates: Vec<String> = adj.keys().filter(|d| raw.contains_key(*d)).cloned().collect();
        let r: Vec<crate::Row> = dates.iter().map(|d| { let a = adj[d]; crate::Row { ticker: "x".into(), date: d.clone(), open: a[0], high: a[1], low: a[2], close: a[3], volume: Some(0.) } }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), dates.iter().map(|d| raw[d][3]).collect());
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{:.6}\t{:.6}\n", dates[tr.legs[0].i], tr.legs[0].px, tr.exit_px); }
        std::fs::write(out, s).unwrap();
    }
}
