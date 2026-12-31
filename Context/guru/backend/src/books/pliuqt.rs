//! Peng Liu, "Quantitative Trading Strategies Using Python" (Apress 2023; catalogue row D041750; book id `pliuqt`), chapter 8 "Statistical Arbitrage with Hypothesis Testing", the pairs trading case
//! (printed pp.250-254): Google and Microsoft, the spread is the residual of an OLS of GOOG on MSFT, converted to z-scores with a 10-day rolling mean and standard deviation, long GOOG / short MSFT
//! when z < -2 and stock 1 has no position, short GOOG / long MSFT when z > 2 and stock 2 has no position, both legs closed when |z| < 1, otherwise held (Listing 8-12); daily return = position of the
//! previous day x daily percentage change of each stock, the two legs added (Listing 8-13); the book prints a 14.1 percent total for 2022. The SMA 3 / 20 rule of chapter 5 is ks151_two_ma. Lane K6
//! (18 Dec 2026, lead audit D041750). Runs on the two-leg spread account (crate::spread::rebalanced, the book's fixed money per leg) on the SPY calendar. Reference authors/conv-1214/K6/pliuqt_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::spread;

pub const BOOK: &str = "pliuqt";
pub const PAIR: &str = "pliuqt_zscore_pair";
const SYMS: [&str; 2] = ["GOOG", "MSFT"];

const NOTE: &str = "[Declared data adaptation (R4 #340) + 3 counted unstated choices (R4 #339); unverified] Printed (Listings 8-9 to 8-13): spread = GOOG - (a + b x MSFT) from one OLS over the whole sample; z = (spread - rolling mean) / rolling standard deviation over 10 days (pandas, sample standard deviation); long GOOG / short MSFT when z < -2 and the GOOG position is flat, short GOOG / long MSFT when z > 2 and the MSFT position is flat, both closed when |z| < 1, otherwise held; each stock's return is the previous day's position times its daily percentage change and the two returns are added. The book runs calendar 2022 (first z on 14 January) and prints 14.1 percent; the vault's GOOG and MSFT files end on 11 September 2020 (Norgate, GOOG from 27 March 2014), so the rule runs on the dates the vault holds and the printed 2022 figure cannot be reproduced or compared. Counted readings: (1) the regression is fitted once over the whole run window (the book fits and trades the same year; the fit therefore looks ahead and the run depends on the window chosen), (2) an order given on a signal day's close fills at that close (the book's shift(1) of the position is the same), (3) one position at a time, a z beyond the opposite threshold while a position is open does not reverse it (the printed loop only tests the flat leg). Not counted: pandas rolling statistics with the sample standard deviation (printed code), the first z is the tenth spread and the loop starts one day later (printed), fixed money per leg re-set at every close (the printed return sum, spread::rebalanced), no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: PAIR, name: "Z-score pairs trade: Google against Microsoft, 10-day z-score of the regression spread, in at 2, out at 1", group: "Peng Liu · Statistical Arbitrage with Hypothesis Testing", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|spread = GOOG - (a + b x MSFT) from an OLS of GOOG on MSFT; z = (spread - rolling mean) / rolling standard deviation over a 10-day window (Listings 8-9, 8-11, pp.245, 249)",
            "E|\"Long stock 1 and short stock 2 if the z-score is below -2 and stock 1 has no prior position. Short stock 1 and long stock 2 if the z-score is above 2 and stock 2 has no prior position\" (p.252)",
            "X|\"Exit the position in both stock 1 and stock 2 if the z-score is between -1 and 1. Maintain the position ... for the rest of the cases\" (p.252)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == PAIR).then_some(("pliuqt", "Liu z-score pairs", "z 2 in, 1 out, 10-day window")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != PAIR { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("win", "Rolling window of the z-score, days (printed 10)", 10., 5., 120., 1.), p("z", "Entry |z| (printed 2)", 2., 0.5, 4., 0.25), p("exit", "Exit |z| (printed 1)", 1., 0.1, 3., 0.1)])
}
pub fn is_pair(id: &str) -> bool { id == PAIR }
pub fn pair_key(sym: &str) -> String { format!("PAIR.{sym}.Close") }
/// GOOG and MSFT daily closes from the vault's S&P 500 basket files on the SPY calendar (exact date).
pub fn pair_series(cat: &crate::baskets::Catalogue) -> Vec<((String, String), std::collections::BTreeMap<String, f64>)> {
    let mut out = Vec::new();
    for sym in SYMS {
        let key = format!("basket:us_sp500:{sym}");
        if !cat.contains(&key) { continue; }
        match cat.adjusted_rows(&key) {
            Ok(rows) => out.push((("SPY".to_string(), pair_key(sym)), rows.into_iter().map(|r| (r.date, r.close)).collect())),
            Err(e) => eprintln!("warning: pliuqt stock {key} not loaded: {e}"),
        }
    }
    out
}
fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == PAIR).then(|| pair(x, from, to, p)) }

/// Position (+1 long GOOG / short MSFT, -1 the inverse, 0 flat) on every joint index of the run, as the printed Listing 8-12 loop sets it.
fn signals(spread_: &[f64], w: usize, zin: f64, zout: f64) -> Vec<i8> {
    let n = spread_.len();
    let mut z = vec![f64::NAN; n];
    for k in w - 1..n {
        let s = &spread_[k + 1 - w..=k];
        let m = s.iter().sum::<f64>() / w as f64;
        let sd = (s.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (w as f64 - 1.)).sqrt();
        z[k] = (spread_[k] - m) / sd;
    }
    let mut pos = vec![0i8; n]; // stock 1 (GOOG) position; stock 2 is its negative
    for k in w..n {
        // the printed tests read stock 1 for the long entry and stock 2 for the short entry; the two positions are always opposite, so both mean "flat"
        let flat = pos[k - 1] == 0;
        pos[k] = if z[k] < -zin && flat { 1 } else if z[k] > zin && flat { -1 } else if z[k].abs() < zout { 0 } else { pos[k - 1] };
    }
    pos
}

fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the Google / Microsoft pairs trade holds two actual stocks and runs only on the SPY calendar (the index ETF is the calendar and the benchmark, the trades are the two stocks)".into());
    }
    let miss = |s: &str| format!("needs_data: the {s} stock prices are not loaded in this engine; no price is filled in");
    let (g, m) = (x.series(&pair_key("GOOG")).ok_or_else(|| miss("GOOG"))?, x.series(&pair_key("MSFT")).ok_or_else(|| miss("MSFT"))?);
    let (w, zin, zout) = (num(p, "win", 10.).round().max(3.) as usize, num(p, "z", 2.), num(p, "exit", 1.));
    let j: Vec<usize> = spread::joint(&[g, m, &x.c]).into_iter().filter(|&i| i >= from && i <= to).collect();
    if j.len() < w + 2 { return Ok(vec![]); }
    let (ys, xs): (Vec<f64>, Vec<f64>) = j.iter().map(|&i| (g[i], m[i])).unzip();
    let n = ys.len() as f64;
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    let sxx: f64 = xs.iter().map(|a| (a - mx).powi(2)).sum();
    if !(sxx > 0.) { return Err("calculation_unavailable: flat MSFT series".into()); }
    let b = xs.iter().zip(&ys).map(|(a, c)| (a - mx) * (c - my)).sum::<f64>() / sxx;
    let a = my - b * mx;
    let sp: Vec<f64> = ys.iter().zip(&xs).map(|(y, xv)| y - (a + b * xv)).collect();
    let pos = signals(&sp, w, zin, zout);
    let mut out = Vec::new();
    let mk = |ke: usize, kx: usize, dir: f64, open: bool| {
        let (e, xi) = (j[ke], j[kx]);
        let reason = format!("{} GOOG {:.2} / {} MSFT {:.2} at the {} close; {}", if dir > 0. { "long" } else { "short" }, g[e], if dir > 0. { "short" } else { "long" }, m[e], x.r[e].date,
            if open { "still open at the last bar (marked at its close)".to_string() } else { format!("closed at the {} close, |z| < {zout}", x.r[xi].date) });
        spread::rebalanced(&[(g, 100.), (m, -100.)], dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive prices on {}", x.r[e].date))
    };
    let mut open_at: Option<(usize, i8)> = None;
    for k in 0..pos.len() {
        match (open_at, pos[k]) {
            (None, d) if d != 0 => open_at = Some((k, d)),
            (Some((ke, d)), v) if v != d => { out.push(mk(ke, k, d as f64, false)?); open_at = if v != 0 { Some((k, v)) } else { None }; }
            _ => {}
        }
    }
    if let Some((ke, d)) = open_at { out.push(mk(ke, pos.len() - 1, d as f64, true)?); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(t: &str, c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &v)| Row { ticker: t.into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v, high: v, low: v, close: v, volume: None }).collect()
    }
    #[test]
    fn signals_follow_the_printed_loop() {
        // a spread that is flat noise, then jumps down (z < -2: long), comes back (|z| < 1: exit)
        let mut s: Vec<f64> = (0..40).map(|i| if i % 2 == 0 { 0.1 } else { -0.1 }).collect();
        s[20] = -3.;
        let p = signals(&s, 10, 2., 1.);
        assert_eq!(p[19], 0);
        assert_eq!(p[20], 1);
        assert_eq!(p[21], 0); // the dip inflates the 10-day standard deviation, so |z| < 1 on the next day: both legs closed
    }
    #[test]
    fn pair_needs_the_spy_calendar_and_both_stocks() {
        let n = 60;
        let r = rows("SPY", &vec![100.; n]);
        let q = rows("QQQ", &vec![100.; n]);
        assert!(pair(&Ctx::new(&q, &q, &[]), 0, n - 1, &Params::new()).err().unwrap().starts_with("not_testable"));
        assert!(pair(&Ctx::new(&r, &r, &[]), 0, n - 1, &Params::new()).err().unwrap().starts_with("needs_data"));
        let gs: Vec<f64> = (0..n).map(|i| 50. + (i % 5) as f64 * 0.3 + if i == 30 { -6. } else { 0. }).collect();
        let ms: Vec<f64> = (0..n).map(|i| 40. + i as f64 * 0.05).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(pair_key("GOOG"), gs);
        x.extra.insert(pair_key("MSFT"), ms);
        let pos = pair(&x, 0, n - 1, &Params::new()).unwrap();
        assert!(!pos.is_empty() && pos[0].dir == 1. && pos[0].entry_i == 30);
    }
}
