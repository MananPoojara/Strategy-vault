//! Shaun Downey, 'Trading Time: New Methods in Technical Analysis' (Wiley 2007; research share copy), the daily Range Deviation Bands (OaR), printed pp.13-14 (pdf p.14) and
//! 'The use of OaR Range Deviation Bands in isolation' (pdf p.40-42). Book id `dtrdb`. Lane K4 (catalogue-1214, D043469; lead audit 16 Dec 2026 found the rule).
//! The 10-minute Euro-Bund Volatility Time Bands system needs intraday Bund bars and is not coded. Independent reference authors/catalog-1214/k4/dtrdb_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dtrdb";
const ID: &str = "dtrdb_third_band";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf p.14, 40-42): on daily charts the bands are 'simply reduced to be a user-defined average of range. These are referred to as Range Deviation Bands. Then 1, 2 and 3 standard deviations are placed around the opening price'; the default is 25 days; 'the sole use of the 3rd band for confirmation and end of trend'; price closing beyond the 3rd standard deviation up signals a strong market, a close below the 3rd standard deviation down is 'an exit point for longs', and 'price closes back above the 3rd standard deviation up, indicating that the trend has restarted'; the case studies are daily soybeans, natural gas and silver. Unstated: (1) the band width is 3 x the standard deviation (population) of the daily high-low range of the 25 days before the day, placed at the day's open, so the bands are known at the open; (2) a close beyond the 3rd band is the signal and the fill is the next open; (3) the card is always in the market: a close beyond the opposite 3rd band reverses (the book uses both 'exit point for longs' and 'stop and reverse'), a close beyond the same band again does nothing. Adaptation: the book's markets run on the daily Norgate continuous contracts of soybeans, natural gas and silver (R4 #340). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor. The same daily rule also runs on the admitted index, ETF and stock markets as a declared adaptation (R4 #893 (7)).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Range Deviation Bands: daily close beyond the 3rd band, stop and reverse", group: "Downey · Trading Time", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"On daily charts the time element is removed and the study is simply reduced to be a user-defined average of range ... Then 1, 2 and 3 standard deviations are placed around the opening price\" (pdf p.14); default 25 days (pdf p.40)",
            "E|\"price closes beyond the 3rd standard deviation indicating a strong market\"; \"the sole use of the 3rd band for confirmation and end of trend\" (pdf p.40-41)",
            "X|\"an exit point for longs\": a close below the 3rd standard deviation down; \"price closes back above the 3rd standard deviation up, indicating that the trend has restarted\" (pdf p.42)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dtrdb_third_band", "Range Deviation Bands", "volatility band reversal")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("days", "Range average days (printed default 25)", 25., 5., 100., 1.), p("band", "Band in standard deviations (printed 3rd)", 3., 1., 4., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, k) = (g("days", 25.).round().max(2.) as usize, g("band", 3.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64, usize)> = None; // dir, entry bar, entry price, signal bar
    let mut pend: Option<(f64, usize)> = None;
    for t in from.max(n)..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        if let Some((d, s)) = pend.take() {
            if cur.map_or(true, |q| q.0 != d) {
                if let Some((qd, e, ep, qs)) = cur.take() { out.push(Trade { dir: qd, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: o[t], reason: "opposite 3rd band".into(), entry_kind: "open", signal_i: qs, open: false, exits: vec![] }); }
                cur = Some((d, t, o[t], s));
            }
        }
        let rg: Vec<f64> = (1..=n).map(|j| h[t - j] - l[t - j]).collect();
        let m = rg.iter().sum::<f64>() / n as f64;
        let sd = (rg.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n as f64).sqrt();
        if t < to {
            if c[t] > o[t] + k * sd { pend = Some((1., t)); } else if c[t] < o[t] - k * sd { pend = Some((-1., t)); }
        }
    }
    if let Some((d, e, ep, s)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: s, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn ctx_run(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), v.iter().map(|b| b.3).collect());
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn close_beyond_the_third_band_buys_at_the_next_open_and_the_opposite_close_reverses() {
        // 30 days with ranges alternating 2 and 4: mean 3, sd 1 -> band = open +/- 3
        let mut v: Vec<(f64, f64, f64, f64)> = (0..30).map(|i| if i % 2 == 0 { (100., 101., 99., 100.) } else { (100., 102., 98., 100.) }).collect();
        v.push((100., 105., 99., 104.)); // close 104 > 100 + 3 -> long at the next open
        v.push((104., 105., 103., 104.));
        v.push((104., 104., 95., 96.)); // close 96 < 104 - 3 -> reverse at the next open
        v.push((96., 97., 95., 96.));
        let t = ctx_run(&v);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1., 31, 33));
        assert_eq!((t[1].dir, t[1].legs[0].i), (-1., 33));
    }
    #[test]
    fn inside_the_band_nothing_happens() {
        let v: Vec<(f64, f64, f64, f64)> = (0..40).map(|i| if i % 2 == 0 { (100., 101., 99., 100.5) } else { (100., 102., 98., 99.5) }).collect();
        assert!(ctx_run(&v).is_empty());
    }
    /// Dumps the card's trades on a real Norgate file (DTRDB_DUMP=<out.tsv>, DTRDB_DIR=<norgate dir>, DTRDB_SYM=&ZB) for authors/catalog-1214/k4/dtrdb_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(dir), Ok(sym)) = (std::env::var("DTRDB_DUMP"), std::env::var("DTRDB_DIR"), std::env::var("DTRDB_SYM")) else { return };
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
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\n", tr.dir, dates[tr.legs[0].i], dates[tr.exit_i], tr.reason, tr.legs[0].px, tr.exit_px); }
        std::fs::write(out, s).unwrap();
    }
}
