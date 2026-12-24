//! Lane K4 (19 Dec 2026, D058279; lead assignment 06:46, ruling authors/catalog-1214/audit-reads/reports/LEAD-1219-stein.md): Ben Stein and Phil DeMuth, "Yes, You Can Time the Market!", the year-end rule of Chapter 2
//! (pdf pp.23-24, 31-33): "Suppose we buy stocks only when the market is below the 15-year trend ... we looked at where the market stood at the end of each year ... above or below the 15-year moving average", on the
//! inflation-adjusted S&P 500; hold 5, 10, 15 or 20 years. Book id `sdytm`. Daily bars of the S&P 500 and its ETF (declared application, R4 #340); CPI from its release date (R4 #372).
//! The earnings, dividend, Tobin Q, book value, sales and cash-flow versions of Chapter 7 are rules_need_data. Independent reference authors/catalog-1214/k4/sdytm_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "sdytm";
pub const ID: &str = "sdytm_real_15y_ma";
/// R4 #743 point 2: the dividend-yield timer (printed pp.56-63), a second card of the same book. Lane K1. Reference: authors/conv-1123/divt/ref.py.
pub const DIV: &str = "sdytm_yield_15y_ma";
const DIV_NOTE: &str = "UNVERIFIED: the book's lump-sum result (total real return 20 years after a signal year 467% against 337% after any year, rolling periods of the century, with dividends) is not reproduced: ours is price only, not adjusted for inflation, on S&P 500 Index (Norgate $SPX), where the first decision is 1942 and only 20-year periods ending by 2019 exist. The yield built from our dividend and price data agrees with the book's Table 4.1 (above or below the average) in 59 of the 60 comparable years, 1942-2001 (the miss is 1947). Unstated choices: (1) the holding period is 20 years (the book averages 5, 10, 15 and 20: parameter hold); (2) the 15-year average is the simple average of the last 15 year-end yields including the current one, a tie is not above; (3) the dividends are the S&P 500's 12-month dividends (Robert Shiller's series), a quarter's figure used from three months after its end (without this delay all 60 years agree with the table); (4) the buy and the sell fill at the next session's open (parameter fill; 1 = at the year-end close that decides the signal, the book's literal \"bought at the end of each year\" - fills at the signal close, not tradable). One holding at a time: a signal while holding is ignored. On SPX the first decision is 1997 and there is one holding, bought after the 2007 year end and still open: no 20-year period is complete. Fill prices in the index file: it has no real opens before 1962 (open = that day's close) and mostly repeats the previous close as the open in 1962-1981, so the 1970 purchase is in effect at the year-end close. With every purchase at the close of the first session of the new year instead (sales unchanged) the holdings return 536.09%, 280.00% and 136.81% on S&P 500 Index (Norgate $SPX) and 409.86% on SPX.";
pub const POLICY_KIND: (&str, &[&str]) = ("index_or_etf", &["index", "etf"]);
pub const POLICY_BASIS: &str = "Ben Stein and Phil DeMuth, Yes You Can Time the Market ch.2 pp.23-24, 31-33: the year-end rule on the inflation-adjusted S&P 500 against its 15-year average; run on the S&P 500 and its ETF with the US CPI as a declared application (R4 #340), UNVERIFIED";

const NOTE: &str = "[Rule with printed results that are not reproduced; 4 card-specific unstated choices (R4 #339), declared adaptations (R4 #340)] The book prints (ch.2, pp.23-24, 31-33): buy stocks only when the real (CPI-deflated) S&P 500 stands below its 15-year moving average at the end of the year, and hold 5, 10, 15 or 20 years (lump sum or dollar-cost averaging). Counted choices: (1) the 15-year moving average is the simple average of the last 15 year-end real values including the current one, a value equal to it within 1e-9 is not below it; (2) the holding period is 10 years (the book tests 5, 10, 15 and 20; the 'hold' parameter); (3) one lump sum at a time: a buy signal while a position is held is ignored; (4) the exit is the close of the last trading day of December after the holding period. Declared adaptations (R4 #340, not counted): the real index of a year-end is the last December close divided by the CPI level known at that bar (the November CPI, released mid-December, R4 #372), where the vault holds the CPI only as year-over-year rates with release dates, so the level is chained from those rates with an arbitrary base, exact for the ratio of two year-ends because every year-end uses the same month of the CPI; and price only (the book's real index reinvests dividends, pp.20, 24; the vault holds Robert Shiller's S&P dividends, which this card does not reinvest). This card runs on SPX (from 1983, so the first signal is 1997 or later) and SPY; the vault also holds S&P 500 Index (Norgate $SPX) from 1928, on which this card is not run, and the book's long-history figures are not compared. The dividend-yield timer is a separate card; the earnings version is not coded; the Tobin Q, price-to-book, price-to-sales and price-to-cash-flow versions need series the vault does not hold.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Stein real S&P 500 below its 15-year average at year end: buy and hold ten years", group: "Stein · Yes, You Can Time the Market",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["CPIAUCNS_yoy_release"], book: BOOK, rules: &[
            "F|the inflation-adjusted S&P 500 at the year end is below its 15-year moving average (ch.2 pp.23-24)",
            "E|buy at the close of the last trading day of December when the filter holds and no position is held",
            "X|sell at the close of the last trading day of December after the holding period (the book holds 5, 10, 15 or 20 years, pp.31-33)"],
        notes: NOTE, claim: None },
        StrategyDef { id: DIV, name: "Stein S&P 500 dividend yield above its 15-year average at year end: buy and hold twenty years", group: "Stein · Yes, You Can Time the Market",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["SHIL_DIV4Q"], book: BOOK, rules: &[
            "E|\"we will buy when the dividend yield is historically high\" (printed p.57): the yield at the year's last close is above its 15-year moving average",
            "X|sell after the last close of the year that ends the holding period, at the next open (the book sells \"exactly 5, 10, 15, and 20 years later\", p.57)"],
        notes: DIV_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some((ID, "Stein real S&P 15-year average", "Stein")), DIV => Some((DIV, "Stein dividend-yield timer", "Stein")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == DIV { return Some(vec![ParamDef { key: "hold", label: "Holding period in years (the book tests 5, 10, 15 and 20)", def: 20., min: 5., max: 20., step: 5. }, ParamDef { key: "fill", label: "0 = next session's open; 1 = year-end close (fills at the signal close - not tradable)", def: 0., min: 0., max: 1., step: 1. }]); }
    (id == ID).then(|| vec![ParamDef { key: "hold", label: "Holding period in years (the book tests 5, 10, 15 and 20)", def: 10., min: 5., max: 20., step: 5. }, ParamDef { key: "ma", label: "Moving average length in year ends (printed 15)", def: 15., min: 5., max: 25., step: 1. }])
}

/// Position after each bar: bought at a year end (bar, year, yield) whose yield is above the average of the last 15, held `hold` years.
fn hold_after_high(ye: &[(usize, i32, f64)], n: usize, hold: i32) -> Vec<i8> {
    let mut tgt = vec![0i8; n];
    let mut until: Option<i32> = None;
    for (j, &(k, year, y)) in ye.iter().enumerate() {
        if until.is_some_and(|u| year >= u) { until = None; tgt[k..].fill(0); }
        else if until.is_none() && j >= 14 {
            let w = &ye[j - 14..=j];
            if year - w[0].1 == 14 && y > w.iter().map(|a| a.2).sum::<f64>() / 15.0 * (1.0 + 1e-9) { until = Some(year + hold); tgt[k..].fill(1); }
        }
    }
    tgt
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if to >= x.c.len() || from > to { return None; }
    if id == DIV {
        let Some(dv) = x.series("SHIL_DIV4Q") else { return Some(vec![]) };
        let ye: Vec<(usize, i32, f64)> = (0..x.c.len().saturating_sub(1)).filter(|&k| x.r[k].date[..4] != x.r[k + 1].date[..4])
            .map(|k| (k, x.r[k].date[..4].parse().unwrap_or(0), dv[k] / x.c[k])).collect();
        let tgt = hold_after_high(&ye, x.c.len(), super::jb624::getp(id, p, "hold").round() as i32);
        return Some(crate::books::rbtie::target_trades(x, &tgt, from.max(1), to, super::jb624::getp(id, p, "fill").round() as i32 == 0, "end of the holding period"));
    }
    if id != ID { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (hold, ma) = (g("hold").round() as usize, g("ma").round() as usize);
    let Some(cpi) = x.extra.get("CPIAUCNS_yoy_release") else { return Some(vec![]) }; // readiness refuses the card where the series is not loaded
    // year ends: the last bar of each calendar year (a December bar followed by a bar of another year)
    let ye: Vec<usize> = (0..x.c.len()).filter(|&k| k + 1 < x.c.len() && x.r[k].date[..4] != x.r[k + 1].date[..4]).collect();
    // real value of each year end: close / chained CPI level (level 1.0 at the first year end with a CPI rate, then x (1 + rate / 100) a year)
    let mut real: Vec<(usize, f64)> = vec![]; // (bar, real value)
    let mut lvl = f64::NAN;
    for &k in &ye {
        let r = cpi[k];
        if !r.is_finite() { lvl = f64::NAN; continue; }
        lvl = if lvl.is_finite() { lvl * (1.0 + r / 100.0) } else { 1.0 };
        real.push((k, x.c[k] / lvl));
    }
    let mut out = vec![];
    let mut pos: Option<(usize, f64, usize)> = None; // entry bar, price, year index of the entry
    for (j, &(k, v)) in real.iter().enumerate() {
        if k < from || k > to { continue; }
        if let Some((ei, ep, yj)) = pos {
            if j >= yj + hold { out.push(day_trade(1.0, ei, ep, k, x.c[k], "end of the holding period", "close", false)); pos = None; }
        }
        // the year ends must be consecutive years for the average to be a 15-year one
        if pos.is_none() && j + 1 >= ma {
            let w = &real[j + 1 - ma..=j];
            let consecutive = w.windows(2).all(|a| x.r[a[1].0].date[..4].parse::<i32>().ok() == x.r[a[0].0].date[..4].parse::<i32>().ok().map(|y| y + 1));
            let avg = w.iter().map(|a| a.1).sum::<f64>() / ma as f64;
            if consecutive && v < avg * (1.0 - 1e-9) { pos = Some((k, x.c[k], j)); }
        }
    }
    if let Some((ei, ep, _)) = pos { out.push(day_trade(1.0, ei, ep, to, x.c[to], "open at the end of the data", "close", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_real_dip_under_the_fifteen_year_average_buys_and_the_hold_sells() {
        // 40 years of 3 bars a year (the last is the December bar): flat price, CPI rising 3% a year makes the real value fall, so the real index is below its average at once
        let mut r = vec![]; let mut cpi = vec![];
        for y in 0..40 { for m in 0..3 { let p = 100.0 * (1.0 + 0.03f64).powi(y as i32) * if y == 20 { 0.5 } else { 1.0 }; r.push(Row { ticker: "T".into(), date: format!("{}-{:02}-{:02}", 1980 + y, [3, 7, 12][m], 20), open: p, high: p, low: p, close: p, volume: None }); cpi.push(3.0); } }
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("CPIAUCNS_yoy_release".into(), cpi);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        // price tracks the CPI, so the real value is flat except the 1980+20 halving: that year end is under the average -> buy there, sold ten year ends later
        assert!(!t.is_empty(), "{t:?}");
        assert_eq!(r[t[0].legs[0].i].date, "2000-12-20");
        assert_eq!(r[t[0].exit_i].date, "2010-12-20");
    }
    #[test]
    fn buys_a_high_yield_year_and_holds() {
        // one year end per bar; only year 2015 (index 15) yields above its average
        let ye: Vec<(usize, i32, f64)> = (0..22).map(|i| (i, 2000 + i as i32, if i == 15 { 2.0 } else { 1.0 })).collect();
        let t = hold_after_high(&ye, 22, 5);
        assert_eq!(t.iter().position(|&v| v == 1), Some(15));
        assert_eq!(t.iter().filter(|&&v| v == 1).count(), 5);
        assert_eq!(t[20], 0);
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_CPI=<CPIAUCNS_yoy_release.csv> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/sdytm_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let mut x = Ctx::new(&r, &r, &[]);
        let Ok(cp) = std::env::var("K4_CPI") else { return };
        let mut rel: Vec<(String, f64)> = std::fs::read_to_string(cp).unwrap().lines().skip(1).filter_map(|l| { let c: Vec<&str> = l.split(',').collect(); Some((c.get(1)?.to_string(), c.get(2)?.parse().ok()?)) }).collect();
        rel.sort_by(|a, b| a.0.cmp(&b.0));
        let mut v = vec![f64::NAN; r.len()]; let mut j = 0; let mut cur = f64::NAN;
        for (k, row) in r.iter().enumerate() { while j < rel.len() && rel[j].0.as_str() <= row.date.as_str() { cur = rel[j].1; j += 1; } v[k] = cur; }
        x.extra.insert("CPIAUCNS_yoy_release".into(), v);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|hold=5", "hold=5"), ("|ma=10", "ma=10")] {
            let mut p = Params::new();
            if let Some((k, vv)) = kv.split_once('=') { p.insert(k.into(), vv.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
