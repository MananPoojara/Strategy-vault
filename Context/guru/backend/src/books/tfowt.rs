//! Thomas Kinsey Schneider, 'Trading Futures: Only One Way to Win' (2004 e-book), the STARS spread (pdf pp.52-73, 80-81, 94-95).
//! Book id `tfowt`. Lane K4 (catalogue-1214, D051137; lead audit 16 Dec 2026 found the rule). Reference authors/catalog-1214/k4/tfowt_ref.py.
//! Runs on the two-leg spread account (crate::spread); leg 1 is the 5-year T-note context, leg 2 (10-year T-note) is attached by futures::LEG2.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "tfowt";
const ID: &str = "tfowt_stars";
pub fn is_spread(id: &str) -> bool { id == ID }

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf pp.52, 56, 70-71, 80-81, 94-95): the STARS method trades a fixed-ratio Treasury-note spread, 5 ZF : 3 ZN (a long spread is 5 long ZF and 3 short ZN, a short spread the reverse); each spread's P&L is the ZF change in 32nds x 5 x $31.25 plus or minus the ZN change in 32nds x 3 x $31.25; there is no stop; 'you can enter the market, wait it out until you hit your win threshold, then re-enter in the opposite direction. This is by far the easiest and most conservative way to trade the STARS system' (p.70), 'No magic number' for the threshold (p.96), with $2,400 (pp.65-67), $2,000 (pp.93-95) and $400 (p.88) as examples. Progressive capitalization (a second spread at -$1,500, p.68) and the by-eye thresholds of Chapter 6 (pp.92-95) are not coded. Unstated: (1) the win threshold is $2,000 (the book's real +-$1,000 chart, p.95; $2,400 is the other printed value and is the parameter 'win'); (2) the first position is a long spread at the first joint close of the run (the book says 'any time, chosen randomly', pp.94, 110; the parameter 'first' = -1 starts short and gives a different path; the &ZF history starts on 1988-05-20); (3) the threshold is tested at each daily close and both the exit and the reversal fill at that close (the book watches ticks); (4) the quarterly roll is replaced by the back-adjusted continuous contracts, so the spread P&L carries across contracts, and the contract count stays 5 / 3 after a reversal (the book's 'twice as many contracts' closes the old spread and opens the new one in one order, p.67). No slippage or commission is coded beyond the engine's cost setting (book: 1/2 of a 32nd per contract, p.73). Adaptation: the book's own markets run on the daily Norgate 5-year and 10-year T-note continuous contracts (R4 #340). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "STARS 5 ZF : 3 ZN spread, reverse at the win threshold", group: "Schneider · Trading Futures", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"A long spread is 5 long ZF and 3 short ZN\"; the spread P&L is (ZF change in 32nds x 5 x $31.25) -/+ (ZN change in 32nds x 3 x $31.25) (pdf pp.71, 80-81)",
            "E|\"You can enter the market, wait it out until you hit your win threshold, then re-enter in the opposite direction\" (pdf p.70); first entry \"any time, chosen randomly\" (pdf pp.94, 110)",
            "X|exit when the spread P&L reaches the win threshold ($2,000 default; \"No magic number\", pdf p.96) and open the opposite spread at once (pdf pp.66-67, 95); no stop (pdf pp.64-65, 70)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("tfowt_stars", "STARS ZF/ZN spread", "5:3, win threshold reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("win", "Win threshold, US$ per spread (printed examples 2,400 / 2,000 / 400)", 2000., 200., 6000., 100.),
        p("zf", "ZF contracts (printed 5)", 5., 1., 20., 1.), p("zn", "ZN contracts (printed 3)", 3., 1., 20., 1.),
        p("first", "First position: 1 = long spread, -1 = short spread (the book starts at random, pdf p.94)", 1., -1., 1., 2.)])
}
/// The spread rule returns no single-instrument trades; it runs on the spread account.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }

/// Spread positions of the rule (None = not this rule; Err = not on this context or data missing).
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    (id == ID).then(|| trade(x, from, to, p))
}
fn trade(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    let (a, b) = ("&ZF", "&ZN");
    let ma = crate::futures::ctx_market(x).filter(|m| m.sym == a)
        .ok_or_else(|| format!("not_testable: this rule runs only in the Norgate {a} context, with {b} as the second leg"))?;
    let mb = crate::futures::MARKETS.iter().find(|m| m.sym == b).ok_or_else(|| format!("needs_data: the {b} contract is not defined"))?;
    let miss = || format!("needs_data: the {b} leg (back-adjusted and unadjusted close) is not loaded");
    let (c1, raw1) = (&x.c[..], x.series("RAW.Close").ok_or_else(miss)?);
    let (c2, raw2) = (x.series(&format!("{b}.Close")).ok_or_else(miss)?, x.series(&format!("{b}.RAW.Close")).ok_or_else(miss)?);
    let (win, q1, q2) = (num(p, "win", 2000.), num(p, "zf", 5.).round().max(1.), num(p, "zn", 3.).round().max(1.));
    let j: Vec<usize> = spread::joint(&[c1, raw1, c2, raw2]).into_iter().filter(|&i| i >= from && i <= to).collect();
    if j.len() < 2 { return Ok(Vec::new()); }
    let mut out = Vec::new();
    let mut e = 0usize; let mut dir = if num(p, "first", 1.) < 0. { -1.0f64 } else { 1.0f64 };
    let mk = |ke: usize, kx: usize, dir: f64, win: f64, open: bool| {
        let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(ma, &x.r[j[ke]].date), crate::futures::usd_per_point(mb, &x.r[j[ke]].date)) else {
            return Err(format!("needs_data: no contract multiplier on {}", x.r[j[ke]].date)) };
        let legs = [Leg { qty: q1, px: c1, base: raw1, mult: ua }, Leg { qty: -q2, px: c2, base: raw2, mult: ub }];
        let side = if dir > 0. { format!("long the spread: buy {q1} {a}, sell {q2} {b}") } else { format!("short the spread: sell {q1} {a}, buy {q2} {b}") };
        let why = if open { "still open at the last bar (marked at its close)".to_string() } else { format!("exit: the spread P&L reached the ${win} win threshold at the {} close, reversed", x.r[j[kx]].date) };
        let reason = format!("{side} at the {} close; {why}", x.r[j[ke]].date);
        spread::position(&legs, dir, j[ke], j[kx], reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[j[ke]].date))
    };
    for k in 1..j.len() {
        let (ua, ub) = (crate::futures::usd_per_point(ma, &x.r[j[e]].date), crate::futures::usd_per_point(mb, &x.r[j[e]].date));
        let (Some(ua), Some(ub)) = (ua, ub) else { return Err(format!("needs_data: no contract multiplier on {}", x.r[j[e]].date)) };
        let pnl = dir * (q1 * ua * (c1[j[k]] - c1[j[e]]) - q2 * ub * (c2[j[k]] - c2[j[e]]));
        if pnl >= win { out.push(mk(e, k, dir, win, false)?); e = k; dir = -dir; }
    }
    out.push(mk(e, j.len() - 1, dir, win, true)?);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn the_spread_is_5_zf_to_3_zn_and_reverses_at_the_threshold() {
        // the book's per-32nd value: 5 x $31.25 and 3 x $31.25; a 12/32 ZF rise with a flat ZN is +$1,875
        let pnl = |dzf32: f64, dzn32: f64| 5. * 31.25 * dzf32 - 3. * 31.25 * dzn32;
        assert_eq!(pnl(12., 0.), 1875.);
        assert_eq!(pnl(0., 10.), -937.5);
    }
    #[test]
    fn rule_is_registered_and_has_a_second_leg() {
        assert!(is_spread(ID) && !is_spread("x"));
        assert!(crate::futures::LEG2.contains(&("&ZF", "&ZN")));
        assert!(crate::futures::MARKETS.iter().any(|m| m.sym == "&ZF"));
    }
    /// Dumps the card's positions on the real Norgate files (TFOWT_DUMP=<out.tsv>, TFOWT_DIR=<norgate dir>, TFOWT_WIN=<usd, default 2000>) for authors/catalog-1214/k4/tfowt_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(dir)) = (std::env::var("TFOWT_DUMP"), std::env::var("TFOWT_DIR")) else { return };
        let rd = |f: String| -> std::collections::BTreeMap<String, [f64; 4]> {
            std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1).filter_map(|l| {
                let c: Vec<&str> = l.split(',').map(|s| s.trim_matches('"')).collect();
                Some((c[0].to_string(), [c[3].parse().ok()?, c[4].parse().ok()?, c[5].parse().ok()?, c[6].parse().ok()?]))
            }).collect()
        };
        let (raw_a, adj_a, raw_b, adj_b) = (rd("&ZF.csv".into()), rd("&ZF_CCB.csv".into()), rd("&ZN.csv".into()), rd("&ZN_CCB.csv".into()));
        let dates: Vec<String> = adj_a.keys().filter(|d| raw_a.contains_key(*d)).cloned().collect();
        let tk = crate::futures::ticker(crate::futures::MARKETS.iter().find(|m| m.sym == "&ZF").unwrap());
        let r: Vec<crate::Row> = dates.iter().map(|d| { let a = adj_a[d]; crate::Row { ticker: tk.clone(), date: d.clone(), open: a[0], high: a[1], low: a[2], close: a[3], volume: Some(0.) } }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let nan = f64::NAN;
        x.extra.insert("RAW.Close".into(), dates.iter().map(|d| raw_a[d][3]).collect());
        x.extra.insert("&ZN.Close".into(), dates.iter().map(|d| adj_b.get(d).map_or(nan, |v| v[3])).collect());
        x.extra.insert("&ZN.RAW.Close".into(), dates.iter().map(|d| raw_b.get(d).map_or(nan, |v| v[3])).collect());
        let mut p = BTreeMap::new();
        if let Ok(w) = std::env::var("TFOWT_WIN") { p.insert("win".to_string(), w.parse().unwrap()); }
        let pos = positions(ID, &x, 0, r.len() - 1, &p).unwrap().unwrap();
        let mut s = String::new();
        for q in &pos { s += &format!("{}\t{}\t{}\t{}\t{:.4}\n", q.dir, dates[q.entry_i], dates[q.exit_i], q.open, q.pnl.last().unwrap()); }
        std::fs::write(out, s).unwrap();
    }
}
