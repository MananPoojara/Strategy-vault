//! Lane K4 (19 Dec 2026, D038449; lead assignment 07:15): Martin Pring, "The Investor's Guide to Active Asset Allocation" (McGraw-Hill 2006), Ch.10 "the 120% rule" (pdf pp.232-235): the S&P Composite above its 12-month
//! moving average AND the 3-month rate below its 12-month moving average ("Shaded areas indicate when the S&P is above its 12-month MA and 3-month Commercial Paper Yield is below its 12-month MA"; "Equities ... quickly fell below
//! their 12-month MA, thereby removing the buy signal"). Book id `pring120`. DTB3 stands in for the commercial-paper yield (declared, R4 #340); the rate is used with the R4 #372 lag. Reference authors/catalog-1214/k4/pring120_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "pring120";
pub const ID: &str = "pring120_rule";
pub const POLICY_KIND: (&str, &[&str]) = ("index_or_etf", &["index", "etf"]);
pub const POLICY_BASIS: &str = "Pring, The Investor's Guide to Active Asset Allocation (2006) ch.10 pp.232-235, the 120% rule on the S&P Composite with the 3-month rate; run on the S&P 500 and its ETF with DTB3 for the commercial-paper yield as a declared application (R4 #340), UNVERIFIED";

const NOTE: &str = "[Rule with printed charts that are not reproduced; 4 card-specific unstated choices (R4 #339), declared adaptation (R4 #340)] The book prints (ch.10, pdf pp.232-235): the equity market is favourable while the S&P Composite is above its 12-month moving average and the 3-month Commercial Paper Yield is below its 12-month moving average; the buy signal is removed when equities fall below their average. Counted choices: (1) both averages are simple averages (not exponential or weighted); (2) the current month is one of the 12 values; (3) the rate of a month is the last published DTB3 value of that month and the price is the last close of the month (month-end sampling of both); (4) both conditions are strict inequalities. Not counted: long or flat only (the book's rule is to overweight equities while it holds and the buy signal is removed otherwise; the bearish mirror of Chart 10-4 describes weak periods, no short rule); a month with a missing value among the 24 is flat (data); the R4 #372 lag (the month-end state is used from the close of the next trading day) and the #404 fill at the following open. Declared adaptation (R4 #340): DTB3 stands in for the commercial-paper yield, which the vault does not hold; price only, no dividends. SPX opens before 2014 are stale component prints (R4 #179), so the card runs on SPX from 2014 and on SPY in full. The book's results are risk/reward scatter plots (Figure 10-4, 1900-2005) with no table, so none is reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pring 120% rule: S&P above its 12-month average and the 3-month rate below its 12-month average", group: "Pring · Active Asset Allocation",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK, rules: &[
            "F|at the last trading day of a month the S&P close is above its 12-month moving average AND the 3-month rate is below its 12-month moving average (ch.10 p.233)",
            "E|buy while the filter holds (state used from the next trading day's close, filled at the following open, R4 #372)",
            "X|go to cash when either condition fails (p.232: the buy signal is removed)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Pring 120% rule", "Pring")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "months", label: "Moving average length in months (printed 12)", def: 12., min: 3., max: 24., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let k = super::jb624::getp(id, p, "months").round().max(1.) as usize;
    let Some(tb) = x.extra.get("DTB3") else { return Some(vec![]) };
    let n = x.c.len();
    let me: Vec<usize> = (0..n - 1).filter(|&i| x.r[i].date[..7] != x.r[i + 1].date[..7]).collect();
    // month-end rate: last finite value of the month
    let rate = |m: usize| -> f64 { let a = if m == 0 { 0 } else { me[m - 1] + 1 }; (a..=me[m]).rev().map(|i| tb[i]).find(|q| q.is_finite()).unwrap_or(f64::NAN) };
    let (mut tgt, mut state) = (vec![0i8; n], 0i8);
    for m in 0..me.len() {
        if m + 1 >= k {
            let w = m + 1 - k..=m;
            let (sm, rm) = (w.clone().map(|j| x.c[me[j]]).sum::<f64>() / k as f64, w.clone().map(rate).sum::<f64>() / k as f64);
            let r = rate(m);
            state = if rm.is_finite() && r.is_finite() && x.c[me[m]] > sm && r < rm { 1 } else { 0 };
        }
        let end = if m + 1 < me.len() { me[m + 1] } else { n };
        for t in me[m]..end { tgt[t] = state; }
    }
    // R4 #372: usable from the close of the next trading day, fills at the following open
    let tgt: Vec<i8> = std::iter::once(0).chain(tgt.iter().cloned()).take(n).collect();
    Some(crate::books::rbtie::target_trades(x, &tgt, from, to, true, "one of the two conditions failed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn long_only_while_price_is_above_its_average_and_the_rate_is_below_its_average() {
        // 60 months of 2 bars: price rises throughout; the rate rises 3 years then falls
        let mut r = vec![]; let mut tb = vec![];
        for m in 0..60 { for d in [3, 25] { let p = 100.0 + m as f64; r.push(Row { ticker: "T".into(), date: format!("{}-{:02}-{:02}", 2000 + m / 12, m % 12 + 1, d), open: p, high: p, low: p, close: p, volume: None }); tb.push(if m < 36 { 1.0 + m as f64 * 0.1 } else { 4.6 - (m - 35) as f64 * 0.2 }); } }
        let mut x = Ctx::new(&r, &r, &[]); x.extra.insert("DTB3".into(), tb);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        // the rate first sits below its 12-month average at month 37 (index 36): decided at its last bar, used a bar later, filled at the open after
        assert!(r[t[0].legs[0].i].date.starts_with("2003-")); assert!(t[0].open);
        // without DTB3 there is no run
        let y = Ctx::new(&r, &r, &[]); assert!(run(ID, &y, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DTB3=<DTB3.csv> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/pring120_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out), Ok(dt)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP"), std::env::var("K4_DTB3")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let mut x = Ctx::new(&r, &r, &[]);
        let m: std::collections::BTreeMap<String, f64> = std::fs::read_to_string(dt).unwrap().lines().skip(1).filter_map(|l| { let c: Vec<&str> = l.split(',').collect(); Some((c.get(0)?.to_string(), c.get(1)?.parse().ok()?)) }).collect();
        x.extra.insert("DTB3".into(), r.iter().map(|w| m.get(&w.date).copied().unwrap_or(f64::NAN)).collect());
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|months=6", "months=6")] {
            let mut p = Params::new();
            if let Some((k, vv)) = kv.split_once('=') { p.insert(k.into(), vv.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
