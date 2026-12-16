//! Keith Schap, 'The Complete Guide to Spread Trading' (McGraw-Hill 2005), ch.8 'Kansas City Wheat-Chicago Corn' (pdf pp.121-131; book page = pdf page - 9).
//! Book id `scgsp`. Lane K4 (catalogue-1214, D055308; lead audit 16 Dec 2026 found the rule). Reference authors/catalog-1214/k4/scgsp_ref.py.
//! Runs on the two-leg spread account (crate::spread); leg 1 is the Norgate KC HRW wheat context (&KE), leg 2 (corn &ZC) is attached by futures::LEG2.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "scgsp";
const ID: &str = "scgsp_kc_wheat_corn";
/// HELD (REV audit 04:26): not routed to the spread account; the code stays for the independent reference.
pub fn is_spread(_id: &str) -> bool { false }
/// 0.3214 lb-ratio of corn (18 lb / 56 lb) over 0.1753 for wheat (10.52 lb / 60 lb): the protein-indifference value of wheat is this times corn (pdf pp.121-122).
const A: f64 = 0.3214;
const C: f64 = 0.1753;

const NOTE: &str = "[HELD, 5 counted choices (R4 #339, lead audit 17 Dec 2026) + declared adaptation (R4 #340)] The book prints (pdf pp.121-130): the indifference price of wheat is D = A x B / C with A = 0.3214 (18 lb of corn / 56 lb), B the corn price and C = 0.1753 (10.52 lb of wheat / 60 lb), i.e. 1.8335 x corn; the signal is the difference D - KC wheat; 'One possible definition of sizable difference is anything greater or less than one standard deviation - ... any difference greater than 1.57 [mean 1.4017 + 1 SD 0.1682] suggests a time to buy the spread because cattle feeders are likely to be buying wheat' (buy = long KC wheat, short corn, one 5,000-bushel contract each); 'you will sell wheat and buy corn any time the indifference-actual wheat value is one or more standard deviations below its mean'; 'If your trading goal was to unwind at or close to the spread mean ... your trade would have earned $1,625 per spread'. No stop. The book computes the mean and standard deviation over the month it trades (in-sample). Counted choices: (1) the mean and standard deviation are those of the difference over the 252 closes before the signal day (a trailing window, no look-ahead, R4 #373; parameter win); the book prints them only for one month in-sample (June 2004: mean 1.4017, SD 0.1682, p.123) and gives different ones for September (mean 0.4926, SD 0.2390, p.126), so they are ex-post statistics; (2) the exit is the first close at which the difference is back at its mean; the book names several goals (the mean, +1 SD, a later date, 'rule of thumb', pp.123-130), none as the rule; (3) the printed sell threshold reads 'any difference greater than 1.23 suggests a time to sell' (p.123) and is read as a difference below the lower band (mean - 1 SD = 1.2335); (4) the continuous Norgate contracts replace the December contracts of the examples, and the difference is computed on the unadjusted closes (a roll can move it); the P&L is on the back-adjusted series; (5) entries and exits are filled at the signal day's close, one contract each, no costs. Adaptation: Norgate continuous KC HRW wheat (&KE) and corn (&ZC), US futures with dollar-per-cent contract values (US only).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "KC wheat / Chicago corn protein-indifference spread: buy / sell at one standard deviation, unwind at the mean", group: "Schap · Spread Trading ch.8", session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #339, lead audit 17 Dec 2026): five counted choices (the ex-post one-month mean and standard deviation read as a trailing 252-close window, the exit among the book's several goals, the misprinted sell threshold, the continuous contracts, fills at the signal close); the code and the independent reference are kept, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|indifference wheat D = 0.3214 x corn / 0.1753; signal = D - KC wheat price (pdf pp.121-122)",
            "E|buy the spread (long KC wheat, short corn, one contract each) when the signal is more than one standard deviation above its mean; sell it (short wheat, long corn) when more than one standard deviation below (pdf pp.123, 128-129)",
            "X|unwind at or close to the spread mean (pdf pp.128-129); no stop"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("scgsp_kc_wheat_corn", "KC wheat / corn spread", "protein indifference, 1 SD")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("win", "Trailing window for the mean and standard deviation (closes before the signal day; the book uses the trading month)", 252., 20., 1000., 1.), p("k", "Entry distance in standard deviations (printed 1)", 1., 0.5, 3., 0.5)])
}
/// The spread rule returns no single-instrument trades; it runs on the spread account.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == ID).then(|| trade(x, from, to, p)) }
fn trade(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    let (a, b) = ("&KE", "&ZC");
    let ma = crate::futures::ctx_market(x).filter(|m| m.sym == a).ok_or_else(|| format!("not_testable: this rule runs only in the Norgate {a} context, with {b} as the second leg"))?;
    let mb = crate::futures::MARKETS.iter().find(|m| m.sym == b).ok_or_else(|| format!("needs_data: the {b} contract is not defined"))?;
    let miss = || format!("needs_data: the {b} leg (back-adjusted and unadjusted close) is not loaded");
    let (c1, raw1) = (&x.c[..], x.series("RAW.Close").ok_or_else(miss)?);
    let (c2, raw2) = (x.series(&format!("{b}.Close")).ok_or_else(miss)?, x.series(&format!("{b}.RAW.Close")).ok_or_else(miss)?);
    let (win, k) = (num(p, "win", 252.).round().max(20.) as usize, num(p, "k", 1.));
    let j: Vec<usize> = spread::joint(&[c1, raw1, c2, raw2]).into_iter().filter(|&i| i <= to).collect();
    let d: Vec<f64> = j.iter().map(|&i| A * raw2[i] / C - raw1[i]).collect();
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    let mk = |ke: usize, kx: usize, dir: f64, why: String, open: bool| {
        let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(ma, &x.r[j[ke]].date), crate::futures::usd_per_point(mb, &x.r[j[ke]].date)) else {
            return Err(format!("needs_data: no contract multiplier on {}", x.r[j[ke]].date)) };
        let legs = [Leg { qty: 1., px: c1, base: raw1, mult: ua }, Leg { qty: -1., px: c2, base: raw2, mult: ub }];
        let side = if dir > 0. { format!("bought the spread: long {a}, short {b}") } else { format!("sold the spread: short {a}, long {b}") };
        spread::position(&legs, dir, j[ke], j[kx], format!("{side} at the {} close; {why}", x.r[j[ke]].date), open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[j[ke]].date))
    };
    for t in win..j.len() {
        let w = &d[t - win..t];
        let mean = w.iter().sum::<f64>() / win as f64;
        let sd = (w.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / win as f64).sqrt();
        if let Some((ke, dir)) = pos {
            if (dir > 0. && d[t] <= mean) || (dir < 0. && d[t] >= mean) {
                out.push(mk(ke, t, dir, format!("unwound: the indifference difference {:+.1} is back at its mean {:+.1} at the {} close", d[t], mean, x.r[j[t]].date), false)?);
                pos = None;
            }
        } else if j[t] >= from && sd > 0. {
            if d[t] > mean + k * sd { pos = Some((t, 1.)); } else if d[t] < mean - k * sd { pos = Some((t, -1.)); }
        }
    }
    if let Some((ke, dir)) = pos { out.push(mk(ke, j.len() - 1, dir, "still open at the last bar (marked at its close)".into(), true)?); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_indifference_value_is_1_8335_times_corn() {
        assert!((A / C - 1.83342).abs() < 1e-4);
        // the book's example: mean difference 1.4017, +1 SD 1.57 (SD 0.1682)
        assert!((1.4017f64 + 0.1682 - 1.5699).abs() < 1e-9);
    }
    #[test]
    fn rule_is_registered_and_has_a_second_leg() {
        assert!(!is_spread(ID) && !is_spread("x"));
        assert!(crate::futures::LEG2.contains(&("&KE", "&ZC")));
        assert!(crate::futures::MARKETS.iter().any(|m| m.sym == "&KE"));
    }
    /// Dumps the card's positions on the Norgate files (SCGSP_DIR, SCGSP_DUMP; optional SCGSP_WIN, SCGSP_K, SCGSP_FROM) for authors/catalog-1214/k4/scgsp_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(dir)) = (std::env::var("SCGSP_DUMP"), std::env::var("SCGSP_DIR")) else { return };
        let rd = |f: String| -> std::collections::BTreeMap<String, [f64; 4]> {
            std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1).filter_map(|l| {
                let c: Vec<&str> = l.split(',').map(|s| s.trim_matches('"')).collect();
                Some((c[0].to_string(), [c[3].parse().ok()?, c[4].parse().ok()?, c[5].parse().ok()?, c[6].parse().ok()?]))
            }).collect()
        };
        let (raw_a, adj_a, raw_b, adj_b) = (rd("&KE.csv".into()), rd("&KE_CCB.csv".into()), rd("&ZC.csv".into()), rd("&ZC_CCB.csv".into()));
        let dates: Vec<String> = adj_a.keys().filter(|d| raw_a.contains_key(*d)).cloned().collect();
        let tk = crate::futures::ticker(crate::futures::MARKETS.iter().find(|m| m.sym == "&KE").unwrap());
        let r: Vec<crate::Row> = dates.iter().map(|d| { let a = adj_a[d]; crate::Row { ticker: tk.clone(), date: d.clone(), open: a[0], high: a[1], low: a[2], close: a[3], volume: Some(0.) } }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let nan = f64::NAN;
        x.extra.insert("RAW.Close".into(), dates.iter().map(|d| raw_a[d][3]).collect());
        x.extra.insert("&ZC.Close".into(), dates.iter().map(|d| adj_b.get(d).map_or(nan, |v| v[3])).collect());
        x.extra.insert("&ZC.RAW.Close".into(), dates.iter().map(|d| raw_b.get(d).map_or(nan, |v| v[3])).collect());
        let mut p = Params::new();
        for (k, e) in [("win", "SCGSP_WIN"), ("k", "SCGSP_K")] { if let Ok(w) = std::env::var(e) { p.insert(k.to_string(), w.parse().unwrap()); } }
        let pos = positions(ID, &x, 0, r.len() - 1, &p).unwrap().unwrap();
        let mut s = String::new();
        for q in &pos { s += &format!("{}\t{}\t{}\t{}\t{:.4}\n", q.dir, dates[q.entry_i], dates[q.exit_i], q.open, q.pnl.last().unwrap()); }
        std::fs::write(out, s).unwrap();
    }
}
