//! Keith Schap, 'The Complete Guide to Spread Trading' (McGraw-Hill 2005), ch.8 'Kansas City Wheat-Chicago Corn' (pdf pp.121-131; book page = pdf page - 9).
//! Book id `scgsp`. Lane K4 (catalogue-1214, D055308; lead audit 16 Dec 2026 found the rule). Reference authors/catalog-1214/k4/scgsp_ref.py.
//! Runs on the two-leg spread account (crate::spread); leg 1 is the Norgate KC HRW wheat context (&KE), leg 2 (corn &ZC) is attached by futures::LEG2.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "scgsp";
const ID: &str = "scgsp_kc_wheat_corn";
pub fn is_spread(id: &str) -> bool { id == ID }
/// 0.3214 lb-ratio of corn (18 lb / 56 lb) over 0.1753 for wheat (10.52 lb / 60 lb): the protein-indifference value of wheat is this times corn (pdf pp.121-122).
const A: f64 = 0.3214;
const C: f64 = 0.1753;

const NOTE: &str = "[2 counted unstated readings (R4 #1093) + declared adaptation (R4 #340)] The book prints (pdf pp.121-130): the indifference price of wheat is D = A x B / C with A = 0.3214 (18 lb of corn / 56 lb), B the corn price and C = 0.1753 (10.52 lb of wheat / 60 lb), i.e. 1.8335 x corn; the signal is the difference D - KC wheat, traded when it is more than one standard deviation from its mean, one 5,000-bushel contract per leg, unwound when the KC wheat minus corn price spread is back at its own mean ('unwind at or close to the spread mean', pdf pp.128-129; R4 #1098), no stop. Readings: (1) the mean and standard deviation: the book's are one month, in sample (June 2004); here the trailing 252 closes before the signal day (param win); (2) the fill: the signal day's close, as the book's examples trade at that day's prices (param fill=1: the next open of both legs). The book also names holding until the price spread is one standard deviation past its mean (param exit=1, p.129). Option exit=2: unwind when the indifference difference is back at its own mean. p.123 words the lower side 'greater than 1.23'; p.130 prints 'one or more standard deviations below its mean'. Run on the Norgate KC HRW wheat and corn continuous contracts (US only). The book gives a few teaching trades and no statistics, so nothing is verified.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "KC wheat / Chicago corn protein-indifference spread: buy / sell at one standard deviation, unwind at the mean", group: "Schap · Spread Trading ch.8", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|indifference wheat D = 0.3214 x corn / 0.1753; signal = D - KC wheat price (pdf pp.121-122)",
            "E|buy the spread (long KC wheat, short corn, one contract each) when the signal is more than one standard deviation above its mean; sell it (short wheat, long corn) when more than one standard deviation below (pdf pp.123, 128-129)",
            "X|unwind at or close to the mean of the KC wheat minus corn price spread (pdf pp.128-129); no stop (options: hold to one standard deviation past it, p.129; unwind at the mean of the indifference difference)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("scgsp_kc_wheat_corn", "KC wheat / corn spread", "protein indifference, 1 SD")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("win", "Trailing window for the mean and standard deviation (closes before the signal day; the book uses the trading month)", 252., 20., 1000., 1.), p("k", "Entry distance in standard deviations (printed 1)", 1., 0.5, 3., 0.5), p("exit", "0 = price spread back at its mean; 1 = price spread one entry distance past its mean; 2 = indifference difference back at its mean", 0., 0., 2., 1.), p("fill", "0 = the signal close; 1 = the next open", 0., 0., 1., 1.)])
}
/// The spread rule returns no single-instrument trades; it runs on the spread account.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == ID).then(|| trade(x, from, to, p)) }
fn trade(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    let (a, b) = ("&KE", "&ZC");
    let ma = crate::futures::ctx_market(x).filter(|m| m.sym == a).ok_or_else(|| format!("not_testable: this rule runs only in the Norgate {a} context, with {b} as the second leg"))?;
    let mb = crate::futures::MARKETS.iter().find(|m| m.sym == b).ok_or_else(|| format!("needs_data: the {b} contract is not defined"))?;
    let miss = || format!("needs_data: the {b} leg (back-adjusted and unadjusted close, and open) is not loaded");
    let (c1, raw1) = (&x.c[..], x.series("RAW.Close").ok_or_else(miss)?);
    let (c2, raw2) = (x.series(&format!("{b}.Close")).ok_or_else(miss)?, x.series(&format!("{b}.RAW.Close")).ok_or_else(miss)?);
    let (win, k) = (num(p, "win", 252.).round().max(20.) as usize, num(p, "k", 1.));
    let o2 = x.series(&format!("{b}.Open")).ok_or_else(miss)?;
    let (mode, next) = (num(p, "exit", 0.).round() as u8, num(p, "fill", 0.) >= 0.5);
    let j: Vec<usize> = spread::joint(&[c1, raw1, c2, raw2, &x.o, o2]).into_iter().filter(|&i| i <= to).collect();
    let d: Vec<f64> = j.iter().map(|&i| A * raw2[i] / C - raw1[i]).collect();
    // the price spread actually traded: KC wheat minus corn, unadjusted
    let spr: Vec<f64> = j.iter().map(|&i| raw1[i] - raw2[i]).collect();
    let stats = |v: &[f64]| { let m = v.iter().sum::<f64>() / v.len() as f64; (m, (v.iter().map(|y| (y - m) * (y - m)).sum::<f64>() / v.len() as f64).sqrt()) };
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    let mk = |ke: usize, kx: usize, dir: f64, why: String, open: bool| {
        let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(ma, &x.r[j[ke]].date), crate::futures::usd_per_point(mb, &x.r[j[ke]].date)) else {
            return Err(format!("needs_data: no contract multiplier on {}", x.r[j[ke]].date)) };
        // next-open fill: the entry and exit bars are priced at their opens (an open position is still marked at the close)
        let (mut p1, mut p2) = (c1.to_vec(), c2.to_vec());
        if next { for i in [Some(j[ke]), (!open).then_some(j[kx])].into_iter().flatten() { p1[i] = x.o[i]; p2[i] = o2[i]; } }
        let legs = [Leg { qty: 1., px: &p1, base: raw1, mult: ua }, Leg { qty: -1., px: &p2, base: raw2, mult: ub }];
        let side = if dir > 0. { format!("bought the spread: long {a}, short {b}") } else { format!("sold the spread: short {a}, long {b}") };
        spread::position(&legs, dir, j[ke], j[kx], format!("{side} {}; {why}", if next { format!("at the {} open", x.r[j[ke]].date) } else { format!("at the {} close", x.r[j[ke]].date) }), open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[j[ke]].date))
    };
    let lag = next as usize;
    for t in win..j.len() {
        let (mean, sd) = stats(&d[t - win..t]);
        if let Some((ke, dir)) = pos {
            // a bought spread profits when the price spread rises and the indifference difference falls
            let (what, v, goal, up) = if mode == 2 { ("indifference difference", d[t], mean, -dir) } else {
                let (ms, ss) = stats(&spr[t - win..t]);
                ("KC wheat minus corn spread", spr[t], if mode == 1 { ms + dir * k * ss } else { ms }, dir) };
            if t >= ke && t + lag < j.len() && (v - goal) * up >= 0. {
                out.push(mk(ke, t + lag, dir, format!("unwound: the {what} {:+.1} reached {:+.1} at the {} close", v, goal, x.r[j[t]].date), false)?);
                pos = None;
            }
        } else if j[t] >= from && sd > 0. && t + lag < j.len() {
            if d[t] > mean + k * sd { pos = Some((t + lag, 1.)); } else if d[t] < mean - k * sd { pos = Some((t + lag, -1.)); }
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
        assert!(is_spread(ID) && !is_spread("x"));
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
        x.extra.insert("&ZC.Open".into(), dates.iter().map(|d| adj_b.get(d).map_or(nan, |v| v[0])).collect());
        for (k, e) in [("win", "SCGSP_WIN"), ("k", "SCGSP_K"), ("exit", "SCGSP_EXIT"), ("fill", "SCGSP_FILL")] { if let Ok(w) = std::env::var(e) { p.insert(k.to_string(), w.parse().unwrap()); } }
        let pos = positions(ID, &x, 0, r.len() - 1, &p).unwrap().unwrap();
        let mut s = String::new();
        for q in &pos { s += &format!("{}\t{}\t{}\t{}\t{:.4}\n", q.dir, dates[q.entry_i], dates[q.exit_i], q.open, q.pnl.last().unwrap()); }
        std::fs::write(out, s).unwrap();
    }
}
