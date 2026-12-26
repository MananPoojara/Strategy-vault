//! Richard Anderson, Market Timing Models (Irwin, 1997): monthly regressions on macro series. The stock model is
//! coded; its inputs are monthly files read from the extra-data folder at run time. Zweig's Four Percent Model (p.174) is
//! already in the vault as mbsot_zweig4. Source notes: library/ramtm/README.md.
use crate::connors::{Claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "ramtm";

const NOTE_STOCK: &str = "Anderson's simulation (pp.137-139) re-estimates the Table 4-1 regression every month on all months since 1964 whose six-month result is known; this card does the same from December 1983 and holds the S&P 500 while the forecast is positive (chapter 8 strategy 1: fully in stocks if the probability of beating T-bills is above 50%), otherwise it is out. It reads nine files from the extra-data folder and reports needs data when one is missing or lacks a month. In the 1964-1993 refit on these inputs the free-reserves coefficient is 0.010 against 0.05 printed (R-squared 0.37 against 0.41). Unstated choices (4): (1) free reserves are taken one month older (the option on p.136, so no unpublished figure is used); (2) dividend = the four-quarter S&P dividend of Shiller's quarterly series (SHIL_DIV4Q), used from the date the held file says it was released (three months after the quarter end); using it from the quarter end instead gives 19 trades, 14 wins, +554.8% compounded instead of +534.1%, but uses a figure before its release date; (3) the month's decision is filled at the close of the first trading day of the next month; (4) strategy 1 of the three printed allocation rules. Declared data substitution: the book's T-bill return is Ibbotson's one-month T-bill index, which is not held; the Goyal-Welch monthly Rfree is used instead (the vault's 3-month bill series DTB3 in its place changes the signal in 1 month). Declared: out of the market earns nothing (the book holds T-bills); the data end with the free-reserve series, so the card is flat from August 2013; #175 n/a: close-based. Aaa, Baa, excess reserves and borrowings are today's revised series; the Aaa/Baa monthly average is published early in the next month, around the trade date. CPI is the latest change released by the trade date, normally that of the month before; January 1964 (out 3 March 1964) and March 1987 (out 22 May 1987) were late, so the month before stands in for them. Excess reserves 1959-1983 were checked against 106 printed months (no trade changes); 1965-70, 1972-73 and 1975-83 were not compared. No result is printed for this allocation rule, so the card is unverified. US series: S&P 500 only.";
const HELD_DY: &str = "Held: chapter 1 prints a one-year forecast as a regression lesson, no buy or sell rule.";
const ND_BOND: &str = "needs the S&P oil and gold stock indexes (pp.86-90), which are not held over the book's years (only the S&P 500 oil index from 1989 is; $XOI and $XAU are other indexes); long government bond returns, CPI and T-bill returns are held";
const HELD_SIZE: &str = "Held: at least five unstated choices (limit 4): which small-cap series stands for the Ibbotson small stocks, price-only large stocks, the fixed Table 6-2 coefficients instead of the chapter 9 monthly re-estimation, the year trading starts, and all-or-nothing against probability-weighted allocation.";
const ND_CAD: &str = "needs the S&P oil stock index (pp.111-114), held only from 1989; Canadian CPI is public but not fetched";
const ND_ALLOC: &str = "needs the bond model forecast, which lacks the S&P oil and gold stock indexes (Ch.10, pp.145-168)";
const NT_KERSCHNER: &str = "not testable: inputs are Kerschner's proprietary survey of normalized dividends and growth (pp.176-181)";
const NT_GARZ: &str = "not testable: 14 indicators scored negative/neutral/positive; the scoring of each is not disclosed (pp.181-186)";

pub fn catalogue() -> Vec<StrategyDef> {
    let make = |id, name, group, dir, status, rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir, status, rules, notes,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim,
    };
    vec![
        make("ramtm_stock_model", "Anderson stock market model: hold the S&P 500 while the forecast beats T-bills", "Ch 4 / Ch 9 · Stock market model", "Long", Status::Live,
            &["F|Forecast variable: six-month excess return (S6/S0) - (TB6/TB0), S&P 500 total return less 1-month T-bills (pp.62-63)",
              "F|Predictors: dividend yield d0/P0; 12-month CPI-U change (CPI-1/CPI-13)-1; 12-month change in Baa-Aaa spread; ln(P0/P-24) of the S&P 500; free reserves / 1,000 (pp.63-66)",
              "F|Table 4-1 (1964-1993): constant -0.11; X-coefficients 0.07, -2.03, 0.09, -0.18, 0.05; R-squared 0.41 (p.67). The card re-estimates them monthly and does not use these fixed values",
              "E|Buy when the month's forecast of the excess return turns positive (probability of beating T-bills above 50%, chapter 8 strategy 1)",
              "X|Sell when the forecast turns zero or negative"],
            NOTE_STOCK,
            Some(Claim { trades: "monthly, weight = P (not this card's rule)", win: "-", avg: "14.2% CAGR (S&P 500 14.9%); SD 8.7% vs 15.5%; turnover 90%", hold: "-", period: "1984-1993 (Table 9-4, p.139)" })),
        make("ramtm_dy_single", "Single-variable dividend-yield model", "Ch 1 · Single predictor", "Long", Status::NotTestable(HELD_DY),
            &["F|Year-end dividend yield of the S&P 500 regressed on the next year's total return (Table 1-1, pp.3-17)"],
            "Teaching example; the book itself warns its yield buckets are in-sample hindsight (p.5).", None),
        make("ramtm_bond_model", "Bond market model", "Ch 5 · Bond model", "Long", Status::NeedsData(ND_BOND),
            &["F|Predictors include real interest rate, CPI-61/CPI-13, (P0/P-24)-1 of S&P total return, (TB0/TB-6)-1, 12-month change in oil and gold stocks (pp.86-90)"], ND_BOND, None),
        make("ramtm_size_model", "Large vs small capitalization model", "Ch 6 · Size model", "Long/Short", Status::NotTestable(HELD_SIZE),
            &["F|12-month change CPIU 5.17, yield curve CM10-CM1 0.08, 12-month change credit spread -0.06, constant 0.66 (Table 6-2, p.101)"], HELD_SIZE, None),
        make("ramtm_cad_model", "Canadian dollar model", "Ch 7 · Currency model", "Long/Short", Status::NeedsData(ND_CAD),
            &["F|Relative Canada/US CPI 0.60, 2-yr change oil stocks 0.07, 2-yr change C$/US$ -0.34, Canadian T-bill -0.01, constant 0.72 (Table 7-1, p.114)"], ND_CAD, None),
        make("ramtm_three_asset", "Three-asset allocation (stocks / bonds / bills)", "Ch 10 · Investment strategy", "Long", Status::NeedsData(ND_ALLOC),
            &["F|Turn the model forecasts into stock, bond and bill weights (pp.145-168)"], ND_ALLOC, None),
        make("ramtm_kerschner", "Kerschner dividend discount model allocation", "Ch 11 · Wall Street strategists", "Long", Status::NotTestable(NT_KERSCHNER),
            &["F|r = D/P + g from survey-normalized dividends; compare stock/bond/cash spreads with their 20-year averages; \"flexible\" portfolio: stock allocation equals the probability that stocks outperform bonds and cash (pp.179-181)"], NT_KERSCHNER, None),
        make("ramtm_garzarelli", "Garzarelli 14-indicator composite (buy >= 65, sell <= 20)", "Ch 11 · Wall Street strategists", "Long", Status::NotTestable(NT_GARZ),
            &["E|\"records a buy signal when the indicators reach 65 or higher\"", "X|\"remains in place until the score falls to 20 or below\" (p.182)"], NT_GARZ, None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if !id.starts_with("ramtm_") { return None; }
    Some(("ramtm_models", "Anderson regression timing models", "Monthly macro regressions"))
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

/// Month number: year * 12 + month - 1.
fn month(y: &str, m: &str) -> usize { y.parse::<usize>().unwrap_or(0) * 12 + m.parse::<usize>().unwrap_or(1) - 1 }

/// Least squares by Gauss-Jordan on the normal equations (the regressors are not collinear).
fn ols(rows: &[([f64; 6], f64)]) -> [f64; 6] {
    let mut a = [[0.0; 7]; 6];
    for (x, y) in rows {
        for i in 0..6 {
            for j in 0..6 { a[i][j] += x[i] * x[j]; }
            a[i][6] += x[i] * y;
        }
    }
    for i in 0..6 {
        for r in 0..6 {
            if r == i { continue; }
            let f = a[r][i] / a[i][i];
            for j in 0..7 { a[r][j] -= f * a[i][j]; }
        }
    }
    std::array::from_fn(|i| a[i][6] / a[i][i])
}

/// Price (monthly average), dividend, CPI change over 12 months (percent), Aaa, Baa, excess reserves ($bn), borrowings ($mn), S&P total return, T-bill return.
const FILES: [&str; 9] = ["SPCOMP_M", "SHIL_DIV4Q", "CPIAUCNS_yoy_release", "AAA_M", "BAA_M", "EXCRESNS_M", "BORROW_M", "SPTR_M", "RFREE_M"];

/// (month described, month the value is known, value) from `<dir>/<name>.csv` (columns Date, `by` and Value).
fn read(dir: &std::path::Path, name: &str, by: &str) -> Option<Vec<(usize, usize, f64)>> {
    let text = std::fs::read_to_string(dir.join(format!("{name}.csv"))).ok()?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next()?.split(',').map(str::trim).collect();
    let col = |n: &str| head.iter().position(|h| *h == n);
    let (d, k, v) = (col("Date")?, col(by)?, col("Value")?);
    Some(lines.filter_map(|l| {
        let f: Vec<&str> = l.split(',').collect();
        let ym = |date: &str| Some(month(date.get(..4)?, date.get(5..7)?));
        let mut known = ym(f.get(k)?)?;
        // a release on the 1st is known by that month's trade date (the first trading day), so it serves the month before
        if by == "ReleaseDate" && f[k].get(8..10) == Some("01") { known -= 1; }
        Some((ym(f.get(d)?)?, known, f.get(v)?.trim().parse().ok().filter(|v: &f64| v.is_finite())?))
    }).collect())
}

/// (month, forecast six-month excess return) from December 1983, each fitted only on results known that month.
/// Err says which input file is missing, or which month it lacks.
fn forecasts_from(dir: &std::path::Path) -> Result<Vec<(usize, f64)>, String> {
    let mut raw = Vec::with_capacity(FILES.len());
    // dividend and CPI are keyed by the date they were released (R4 #346, #373), the others by the month they describe
    for name in FILES {
        let by = if matches!(name, "SHIL_DIV4Q" | "CPIAUCNS_yoy_release") { "ReleaseDate" } else { "Date" };
        raw.push(read(dir, name, by).filter(|v| !v.is_empty()).ok_or(format!("{name}.csv is not there or has no values"))?);
    }
    // the free-reserve series ends the card; every other input must reach one month further, with no month left out
    let last = raw[5].iter().map(|r| r.0).max().unwrap_or(0);
    for (k, name) in FILES.iter().enumerate() {
        let have: std::collections::BTreeSet<usize> = raw[k].iter().map(|r| r.0).collect();
        let to = if k == 5 { last } else { last + 1 };
        // the dividend series is quarterly: March, June, September, December
        if let Some(gap) = (month("1962", "01")..=to).find(|m| (k != 1 || m % 3 == 2) && !have.contains(m)) {
            return Err(format!("{name}.csv has no value for {}-{:02}", gap / 12, gap % 12 + 1));
        }
    }
    let m: Vec<std::collections::BTreeMap<usize, f64>> = raw.into_iter().map(|v| v.into_iter().map(|r| (r.1, r.2)).collect()).collect();
    let first = month("1962", "01");
    let at = |k: usize, i: usize| m[k].get(&(first + i)).copied().unwrap_or(f64::NAN);
    // the latest value released by the month's trade date
    let released = |k: usize, i: usize| -> f64 { m[k].range(..=first + i).next_back().map_or(f64::NAN, |(_, v)| *v) };
    let x = |i: usize| -> [f64; 6] {
        [1.0, released(1, i) / at(0, i) * 100.0, released(2, i) / 100.0, (at(4, i) - at(3, i)) - (at(4, i - 12) - at(3, i - 12)),
         (at(0, i) / at(0, i - 24)).ln(), at(5, i - 1) - at(6, i - 1) / 1000.0]
    };
    let y = |i: usize| -> f64 {
        (i + 1..=i + 6).map(|j| 1.0 + at(7, j)).product::<f64>() - (i + 1..=i + 6).map(|j| 1.0 + at(8, j)).product::<f64>()
    };
    let (from, start) = (month("1964", "01") - first, month("1983", "12") - first);
    let end = (last + 2).saturating_sub(first);
    if end <= start { return Err("EXCRESNS_M.csv ends before December 1983".into()); }
    Ok((start..end).map(|i| {
        let train: Vec<_> = (from..=i - 6).map(|s| (x(s), y(s))).collect();
        let f = ols(&train).iter().zip(x(i)).map(|(b, v)| b * v).sum::<f64>();
        (first + i, f)
    }).collect())
}

/// The forecasts from the engine's extra-data folder, read once.
fn stock_forecasts() -> Result<&'static [(usize, f64)], &'static str> {
    static F: std::sync::OnceLock<Result<Vec<(usize, f64)>, String>> = std::sync::OnceLock::new();
    let Some(dir) = super::kets::EXTRA_DIR.get() else { return Err("the extra-data folder is not set") };
    F.get_or_init(|| forecasts_from(std::path::Path::new(dir))).as_ref().map(Vec::as_slice).map_err(String::as_str)
}

/// Why the card cannot run, if an input file is missing or has a gap.
pub fn input_issue(id: &str) -> Option<String> {
    if id != "ramtm_stock_model" { return None; }
    stock_forecasts().err().map(|f| format!("This rule reads monthly US series from the extra-data folder; {f}."))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != "ramtm_stock_model" || from > to || to >= x.c.len() { return None; }
    let f = stock_forecasts().unwrap_or(&[]); // missing files: no trades (readiness reports needs data)
    // a month's decision applies from the first bar of the next month
    let tgt: Vec<i8> = x.r.iter().map(|r| {
        let m = month(&r.date[..4], &r.date[5..7]);
        f.binary_search_by_key(&(m - 1), |v| v.0).map_or(0, |k| (f[k].1 > 0.0) as i8)
    }).collect();
    Some(target_trades(x, &tgt, from, to, false, "forecast not positive or data ended"))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == "ramtm_stock_model",
    label: "Anderson forecasts the S&P 500 from US monthly series: S&P 500 index only; not ETFs, stocks, futures or NIFTY; one unit per trade, out of the market earns nothing",
    basis: "Richard Anderson, Market Timing Models (Irwin, 1997), chapters 4, 8 and 9",
};

#[cfg(test)]
mod tests {
    #[test]
    fn walk_forward_forecasts() {
        // synthetic inputs (no market data in Git), 1960-01 to 2000-12
        let dir = std::env::temp_dir().join(format!("ramtm-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (k, name) in super::FILES.iter().enumerate() {
            let k = k as f64;
            // the free-reserve series ends a month before the others
            let rows: String = (0..if *name == "EXCRESNS_M" { 491 } else { 492 }).map(|i| {
                let wave = (i as f64 * (0.07 + 0.013 * k)).sin();
                let v = if k >= 7.0 { 0.01 * wave } else { 100.0 + 10.0 * k + 5.0 * wave + 0.01 * i as f64 };
                let d = format!("{}-{:02}-28", 1960 + i / 12, i % 12 + 1);
                format!("{d},{d},{v}\n")
            }).collect();
            std::fs::write(dir.join(format!("{name}.csv")), format!("Date,ReleaseDate,Value\n{rows}")).unwrap();
        }
        std::fs::write(dir.join("day1.csv"), "Date,ReleaseDate,Value\n1995-12-01,1996-02-01,1\n1996-01-01,1996-02-28,2\n").unwrap();
        let r = super::read(&dir, "day1", "ReleaseDate").unwrap();
        assert_eq!(r, vec![(1995 * 12 + 11, 1996 * 12, 1.0), (1996 * 12, 1996 * 12 + 1, 2.0)]);
        let f = super::forecasts_from(&dir).unwrap();
        assert_eq!((f[0].0, f[f.len() - 1].0), (1983 * 12 + 11, 2000 * 12 + 11));
        assert!(f.windows(2).all(|w| w[1].0 == w[0].0 + 1));
        // one blank month stops everything and is named
        let baa = std::fs::read_to_string(dir.join("BAA_M.csv")).unwrap();
        let cut = baa.lines().map(|l| if l.starts_with("1970-01") { "1970-01-28,1970-01-28,." } else { l }).collect::<Vec<_>>().join("\n");
        std::fs::write(dir.join("BAA_M.csv"), cut).unwrap();
        assert_eq!(super::forecasts_from(&dir), Err("BAA_M.csv has no value for 1970-01".to_string()));
        std::fs::remove_file(dir.join("BAA_M.csv")).unwrap();
        assert_eq!(super::forecasts_from(&dir), Err("BAA_M.csv is not there or has no values".to_string()));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(super::catalogue().iter().filter(|d| d.status == crate::connors::Status::Live).count(), 1);
    }
}
