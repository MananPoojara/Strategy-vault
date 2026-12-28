//! Mark Rubinstein, "Rubinstein on Derivatives" (Risk Books 1999; catalogue row D054999). Book id `rubpi`. Sections 7.2-7.3 (pdf pp.357-377): one-year, zero-percent-floor portfolio insurance by
//! dynamic replication, run by the book on the S&P 500 and a one-year T-bill for 1981, 1982 and 1985. Lane K1 (R4 #540).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rubpi";
const ID: &str = "rubpi_floor0";

const NOTE: &str = "[Declared readings, R4 #339/#554; unverified] Printed (pdf pp.357-377): each one-year policy starts with a 0% floor; the upside capture comes from Black-Scholes on the volatility relative to cash and is recalculated, with a new volatility estimate, before every trade; the S&P 500 share is delta x index / insured value and the rest is held in one-year T-bills; trade when the index return divided by the bill return since the last trade is close to 1.04 or 0.96, or after 32 trading days; if cash alone only just reaches the floor, hold 100% cash to the payoff date. Four choices the book leaves open: (1) the relative volatility is the standard deviation of the daily index-over-bill log returns of the trailing 504 trading days, annualised with 252 (the book says 'based on the last couple of years'; this measures its relative volatility of p.368 directly, so the cash volatility and correlation are not separate inputs); (2) 'close to 1.04 or 0.96' = the first close at or beyond them; (3) the plan restarts at each year's last close; (4) the 32-day clause fires on the 32nd trading day after the last trade (the book's printed dates are mostly 33 days apart, one is 32). The 0% floor is an aim and is not held: 14 of the 31 calendar years 1996-2026 end below zero, the worst 2020 at -1.32%. Data adaptations (#340): the bill leg is the held 3-month DTB3 bill index (actual/360), with the same print discounting the floor (the previous day's print is not yet out at the close), in place of the one-year bill; time to the payoff date is calendar days / 365; runs on SPY only; SPY closes carry no reinvested dividends, so results are below the book's S&P 500 fund. The 4% and 32-day tests and the share use the account really held, from the fill prices (p.371). In years with bill yields near zero there is almost no room for risk, so the plan sits in cash. The book assumes no costs; the engine's costs are charged on the whole position at each revision.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Portfolio insurance: one-year 0% floor by dynamic replication (4% moves or 32 days)", group: "Portfolio insurance", session: 0,
        dir: "Long only", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK,
        rules: &[
            "F|At each year's last close start a new one-year plan that aims not to lose money (0% floor); the Black-Scholes formula sets how much goes into the S&P 500 fund, the rest earns bill interest (pdf pp.367-371)",
            "E|Recalculate and trade when the fund has gained or lost 4% against bills since the last trade, or after 32 trading days (p.367)",
            "X|Stop-out: all cash to year end once cash alone only just reaches the floor (p.363); otherwise out at the year's last close",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("rubpi", "Rubinstein portfolio insurance", "dynamic floor replication")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "window", label: "Volatility look-back, trading days (two years)", def: 504., min: 63., max: 1260., step: 21. },
        ParamDef { key: "move", label: "Relative move that triggers a trade, %", def: 4., min: 1., max: 15., step: 0.5 },
        ParamDef { key: "days", label: "Maximum trading days between trades", def: 32., min: 5., max: 128., step: 1. },
        ParamDef { key: "floor_steps", label: "1 = ask for a +0.6% floor and lower it to 0.4, 0.2, 0% on each stop-out (pp.375-376)", def: 0., min: 0., max: 1., step: 1. },
        crate::connors::fill_param(),
    ])
}

pub(crate) fn ncdf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * x.abs());
    let poly = t * (0.319_381_530 + t * (-0.356_563_782 + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let tail = (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt() * poly;
    if x >= 0.0 { 1.0 - tail } else { tail }
}

/// Target fraction in the index: value v = pv + call(z, pv) with z = upside capture x index; mix = z N(d1) / v.
fn mix(v: f64, pv: f64, sd: f64) -> f64 {
    if v <= pv { return 0.0; }
    if sd <= 1e-9 { return 1.0; }
    let (mut lo, mut hi) = (0.0f64, 4.0 * v + 4.0 * pv);
    for _ in 0..80 {
        let z = 0.5 * (lo + hi);
        let d1 = (z / pv).ln() / sd + 0.5 * sd;
        if z * ncdf(d1) - pv * ncdf(d1 - sd) > v - pv { hi = z } else { lo = z }
    }
    (lo * ncdf((lo / pv).ln() / sd + 0.5 * sd) / v).clamp(0.0, 1.0)
}

/// Revisions as (bar, share in the index, reason); the rest of the account is in bills. `s` = index closes, `bill` = the bill index
/// (rotation.rs bills()), `tb` = the raw DTB3 prints used to discount the floor. A revision at bar k uses nothing after k.
pub fn events(x: &Ctx, s: &[f64], o: Option<(&[f64], &[f64])>, bill: &[f64], tb: &[f64], from: usize, to: usize, p: &Params) -> Vec<(usize, f64, String)> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, mv, maxd) = (g("window", 504.).max(2.) as usize, g("move", 4.) / 100., g("days", 32.) as usize);
    let year_end = |i: usize| i + 1 < x.r.len() && x.r[i + 1].date[..4] != x.r[i].date[..4];
    let vol = |k: usize| -> f64 {
        if k < n { return f64::NAN; }
        let r: Vec<f64> = (k + 1 - n..=k).map(|i| (s[i] / s[i - 1]).ln() - (bill[i] / bill[i - 1]).ln()).collect();
        let m = r.iter().sum::<f64>() / n as f64;
        (r.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (n - 1) as f64 * 252.).sqrt()
    };
    // share for insured value v (the floor is 1) at bar k, with the day count to 31 December of the payoff year
    let steps: &[f64] = if g("floor_steps", 0.) > 0.5 { &[1.006, 1.004, 1.002, 1.] } else { &[1.] };
    let target = |k: usize, v: f64, end: i64, floor: f64| -> Option<(f64, bool, f64)> {
        let rate = (k.saturating_sub(9)..k.saturating_sub(1)).rev().map(|i| tb[i]).find(|r| r.is_finite())? / 100.; // same print as rotation::bills(): k-1's is not out by the close of k
        let days = (end - crate::day_number(&x.r[k].date)).max(0) as f64;
        let pv = floor * (1. + rate / 360.).powf(-days);
        let sd = vol(k);
        if !sd.is_finite() { return None; }
        Some((mix(v, pv, sd * (days / 365.).sqrt()), v <= pv, sd))
    };
    let mut out = Vec::new();
    let mut step = 0;
    // a stop-out above the last floor lowers the floor instead of leaving the index
    let lowering = |k: usize, v: f64, end: i64, step: &mut usize| {
        let mut t = target(k, v, end, steps[*step]);
        while t.is_some_and(|t| t.1) && *step + 1 < steps.len() { *step += 1; t = target(k, v, end, steps[*step]); }
        t
    };
    // R4 #893 (3), p.371: the account really held. v = its value when the holdings (share w) were last traded, at prices sr / br;
    // an order decided at one close is filled at the next real open (at the close itself when `o` is None).
    let (mut v, mut w, mut sr, mut br, mut last, mut end, mut live, mut held) = (1.0, 0.0, 1.0, 1.0, 0usize, 0i64, false, false);
    let mut pending: Option<(usize, f64)> = None;
    for k in from..=to {
        if let (Some((f, share)), Some((so, bo))) = (pending, o) {
            if f <= k { v *= if held { w * so[f] / sr + (1. - w) * bo[f] / br } else { 1. }; (w, sr, br, last, held, pending) = (share, so[f], bo[f], f, true, None); }
        }
        if pending.is_some() { continue; }
        let now = if held { v * (w * s[k] / sr + (1. - w) * bill[k] / br) } else { 1.0 };
        let (order, why) = if year_end(k) && k < to {
            // restart: a new one-year policy from this close, the account at this close = 1
            end = crate::day_number(&format!("{}-12-31", &x.r[k + 1].date[..4]));
            v /= now;
            live = false;
            step = 0;
            let Some((share, _, sd)) = lowering(k, 1., end, &mut step) else { continue };
            live = true;
            (share, format!("new one-year policy, volatility {:.1}%, {:.1}% in the index", sd * 100., share * 100.))
        } else {
            if !live { continue; }
            let ratio = (s[k] / sr) / (bill[k] / br);
            let was = step;
            let Some((share, stop, sd)) = lowering(k, now, end, &mut step) else { continue };
            if !(stop || step > was || ratio >= 1. + mv || ratio <= 1. - mv || k - last >= maxd) { continue; }
            live = !stop;
            if stop { (0., "stop-out: all cash until the payoff date".into()) } else { (share, format!("revision, volatility {:.1}%, {:.1}% in the index", sd * 100., share * 100.)) }
        };
        out.push((k, order, why));
        match o {
            None => { v *= if held { w * s[k] / sr + (1. - w) * bill[k] / br } else { 1. }; (w, sr, br, last, held) = (order, s[k], bill[k], k, true); }
            Some(_) => match crate::connors::next_real(x, k, to) { Some(f) => pending = Some((f, order)), None => break },
        }
    }
    out
}

/// The account is simulated by books/rotation.rs (two legs: the fund and the bill index).
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    use crate::Row;
    #[test]
    fn mix_matches_the_books_1985_trades() {
        // start (p.370): 9.4% bill, 11.3% volatility, one year -> 0.746
        assert!((super::mix(1.0, 1.0 / 1.094, 0.113) - 0.746).abs() < 0.002);
        // first trade (p.371): value 1,039, 9.1% for 49 weeks, volatility 12.0% -> 0.835
        let t = 49.0_f64 / 52.0;
        assert!((super::mix(1.039, 1.091_f64.powf(-t), 0.120 * t.sqrt()) - 0.835).abs() < 0.003);
        assert_eq!(super::mix(0.9, 0.91, 0.1), 0.0);
    }
    /// R4 #893 (3), p.371: the triggers and the share use the account really held, so "since the last trade" starts at the fill.
    #[test]
    fn a_move_is_measured_from_the_fill_not_from_the_signal_close() {
        let rows: Vec<Row> = (0..720).map(|i| { let c = if i < 672 { 100. + 0.3 * (i % 2) as f64 } else { 110. + 0.3 * (i % 2) as f64 };
            Row { ticker: "SPY".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 336, (i / 28) % 12 + 1, i % 28 + 1), open: c, high: c + 1., low: c - 1., close: c, volume: None } }).collect();
        let mut x = crate::connors::Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DTB3".into(), vec![5.0; rows.len()]);
        let data = std::collections::BTreeMap::from([("SPY".to_string(), rows.clone())]);
        let acc = crate::books::rotation::account(super::ID, &x, 0, rows.len() - 1, 0., &crate::connors::Params::new(), Some(&data)).unwrap().unwrap();
        let mut fills: Vec<usize> = acc.trades.iter().map(|t| t.legs[0].i).collect();
        fills.sort();
        fills.dedup();
        assert!(fills[0] == 672 && fills[1] - fills[0] >= 32, "{fills:?}");
    }
    /// R4 #1056, pp.375-376: with cash at 0.5% a year a 0.6% floor cannot be bought, so the plan drops to 0.4% and holds less than the 0% plan.
    #[test]
    fn floor_steps_lower_an_unaffordable_floor() {
        let s: Vec<f64> = (0..200).map(|i| 100. + (i % 2) as f64).collect();
        let rows: Vec<Row> = (0..200).map(|i| Row { ticker: "SPY".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 100, i / 10 % 10 + 1, i % 10 + 1), open: s[i], high: s[i], low: s[i], close: s[i], volume: None }).collect();
        let x = crate::connors::Ctx::new(&rows, &rows, &[]);
        let (bill, tb) = (vec![1.0; 200], vec![0.5; 200]);
        let first = |steps: f64| super::events(&x, &s, None, &bill, &tb, 0, 199, &crate::connors::Params::from([("window".into(), 63.), ("floor_steps".into(), steps)]))[0].1;
        assert!(first(1.) > 0. && first(1.) < first(0.), "{} {}", first(1.), first(0.));
    }
    #[test]
    #[ignore]
    fn rubpi_dump() {
        let Ok(out) = std::env::var("RUBPI_DUMP") else { return };
        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(f64::NAN);
        let mut rows: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string("/home/server/.cache/strategy-vault-webapp/data/us_data.csv").unwrap().lines().skip(1) {
            let mut q = false;
            let l: String = l.chars().filter_map(|ch| match ch { '"' => { q = !q; None } ',' if q => None, _ => Some(ch) }).collect();
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != "SPY" { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            let date = if d[0].len() == 4 { c[1].to_string() } else { format!("{}-{}-{}", d[2], d[1], d[0]) };
            rows.push(Row { ticker: "SPY".into(), date, open: num(c[2]), high: num(c[3]), low: num(c[4]), close: num(c[5]), volume: None });
        }
        rows.sort_by(|a, b| a.date.cmp(&b.date));
        let bill: std::collections::HashMap<String, f64> = std::fs::read_to_string("/home/server/.cache/strategy-vault-webapp/data/extra_data/us/DTB3.csv").unwrap()
            .lines().skip(1).filter_map(|l| l.split_once(',').map(|(d, v)| (d.to_string(), num(v)))).collect();
        let mut x = crate::connors::Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DTB3".into(), rows.iter().map(|r| bill.get(&r.date).copied().unwrap_or(f64::NAN)).collect());
        let data = std::collections::BTreeMap::from([("SPY".to_string(), rows.clone())]);
        let acc = crate::books::rotation::account(super::ID, &x, 0, rows.len() - 1, 0., &crate::connors::Params::new(), Some(&data)).unwrap().unwrap();
        let b = crate::books::rotation::bills(&x).unwrap();
        let ev = super::events(&x, &x.c, Some((&x.o, &b)), &b, x.extra.get("DTB3").unwrap(), 0, rows.len() - 1, &crate::connors::Params::new());
        let mut o = String::new();
        for (k, w, why) in ev { o += &format!("W\t{}\t{:.6}\t{}\n", rows[k].date, w, why.starts_with("stop") as u8); }
        for (k, v) in acc.equity.iter().enumerate() { o += &format!("E\t{}\t{:.6}\n", rows[k].date, v); }
        std::fs::write(out, o).unwrap();
    }
}

