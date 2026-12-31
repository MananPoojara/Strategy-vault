//! Steven B. Achelis, "Technical Analysis from A to Z" (Equis online edition); catalogue book D016473 (audit text
//! authors/catalog-1214/text/D016473.txt, `=== page N ===` numbering). Book id `sbaaz`. Lane K2 (31 Dec 2026), R4 #1318.
//! Each card is a standing target (1 long, -1 short, 0 out) per bar, read at the close and filled at the next open.
//! Independent check: authors/conv-1123/k2sb/ref.py.
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sbaaz";
const IDS: &[&str] = &["sbaaz_pcr_ma", "sbaaz_prime_sp50w", "sbaaz_ad_ratio", "sbaaz_ad_issues", "sbaaz_arms21", "sbaaz_prime_roc4", "sbaaz_ma50_nhnl", "sbaaz_roc12", "sbaaz_stix"];
const AD: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && IDS.contains(&def.id),
    label: "Achelis draws these signals on the S&P 500, the Dow, the NYSE index and single US stocks; runs on other indices, ETFs and stocks, US and India, are a declared application. The market figures are US ones.",
    basis: "Steven B. Achelis, Technical Analysis from A to Z, pages 45, 46, 68, 71, 78, 161, 206, 253, 258, 278 (R4 #1318); independent check authors/conv-1123/k2sb/ref.py.",
};

macro_rules! NOTE {($extra:literal)=>{concat!("[Declared adaptation, R4 #1318; unverified] Achelis shows signal arrows on a chart, not a tested system: read at the close, filled at the next open. 'Sell' means out; p.short = 1 also sells short (the book does not say short). ", $extra)}}

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, needs_series, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series, book: BOOK, rules, notes, claim: None };
    vec![
        d("sbaaz_pcr_ma", "Put/call ratio: 10-day average, buy above 80, sell below 45", "Put/Call Ratio", &["CBOE_EQ_PCR"], &[
            "E|\"Excessively Bearish (buy): greater than 80\" (10-day moving average of the put/call ratio, Table 12, p.258; written here as 0.80)",
            "X|\"Excessively Bullish (sell): less than 45\" (p.258)",
            "F|p.hi = 0.85 is the level on p.45; p.len = 20, p.hi = 0.70, p.lo = 0.40 is the 4-week column of Table 12",
        ], NOTE!("The page does not say which put/call ratio: the CBOE equity ratio is used (held October 2003 to October 2019). Its 10-day average rarely goes below 0.45 (about 3 days in 4,000), so the sell almost never fires and a run is close to buy and hold after the first buy.")),
        d("sbaaz_prime_sp50w", "Prime rate below and S&P above their 50-week averages", "Interest rates and trend", &["BOU_PRIME"], &[
            "E|long while \"the Prime Rate was below its 50-week moving average ... and when the S&P was above its 50-week moving average\" (p.46)",
            "X|out when either condition fails",
            "F|p.prime_only = 1: the prime rate alone, buy when it crosses below its average, sell when it crosses above (p.45)",
        ], NOTE!("[1 unstated] weekly closes and weekly prime values, decided on the last bar of the week. The S&P average is that of the chosen symbol.")),
        d("sbaaz_ad_ratio", "NYSE advance/decline ratio, 15-day average: buy below 0.90, sell above 1.25", "Breadth", AD, &[
            "E|buy when the 15-day average of advances / declines enters \"the oversold level below 0.90\" (p.68)",
            "X|sell when it enters \"the overbought level above 1.25\" (p.68)",
        ], NOTE!("NYSE advances and declines, held to 10 February 2020.")),
        d("sbaaz_ad_issues", "NYSE advancing minus declining issues, 40-day average", "Breadth", AD, &[
            "E|buy when the 40-day average of advances minus declines \"rose above -50\" (p.71)",
            "X|sell \"when it fell below 125\" (p.71)",
            "F|p.buy = -100, p.sell = 100: \"Normally, I would use 100\" (p.71)",
        ], NOTE!("The levels are the author's example for one chart; they are issue counts, so they do not scale with the number of listed stocks.")),
        d("sbaaz_arms21", "Arms Index (TRIN), 21-day average: buy a peak above 1.08, sell a bottom below 0.85", "Breadth", &["TRIN"], &[
            "E|buy \"when the Arms Index peaked above 1.08\" (21-day average, p.78)",
            "X|sell \"when the Index bottomed below 0.85\" (p.78)",
            "F|other lengths and levels: p.len, p.buy, p.sell (Table 5, p.78)",
        ], NOTE!("[1 unstated] a peak (bottom) is the first day the average turns down (up).")),
        d("sbaaz_prime_roc4", "4-month change of the prime rate: buy below zero, sell above", "Interest rates and trend", &["BOU_PRIME"], &[
            "E|buy when \"interest rates were falling (the indicator was below zero)\": 4-month rate of change of the prime rate (p.161)",
            "X|sell when \"rates were rising\" (above zero)",
        ], NOTE!("[2 unstated] the change is against the rate four calendar months earlier; at exactly zero the position is kept.")),
        d("sbaaz_ma50_nhnl", "S&P above its 50-day average, bought only with new highs minus new lows positive", "Breadth", &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"], &[
            "E|buy \"when the S&P 500 rose above its 50-day moving average, but only if the 10-day moving average of the NH-NL indicator was above zero\" (p.206)",
            "X|sell \"anytime the S&P 500 fell below its moving average\" (p.206)",
            "F|p.filter = 0 drops the new highs/lows condition, to compare with the book's claim of half the trades and 9% more profit",
        ], NOTE!("NYSE new 52-week highs and lows.")),
        d("sbaaz_roc12", "12-day rate of change: buy back above -6.5, sell back below +6.5", "Momentum", &[], &[
            "E|buy \"each time the ROC fell below, and then rose above, the oversold level of -6.5\" (12-day ROC in percent, p.253)",
            "X|sell \"each time the ROC rose above, and then fell below, the overbought level of +6.5\" (p.253)",
        ], NOTE!("The author fitted 6.5 by eye to one stock (Walgreen) and says the best level varies by security (p.253): p.level changes it.")),
        d("sbaaz_stix", "STIX: buy back above 45, sell back below 56", "Breadth", AD, &[
            "E|buy when the STIX \"fell below, and then rose above, the oversold level of 45\" (21-period exponential average of 100 x advances / (advances + declines), p.278)",
            "X|sell when it \"rose above, and then fell below, the overbought level of 56\" (p.278)",
        ], NOTE!("NYSE advances and declines, held to 10 February 2020.")),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    Some((d.id, d.name, "Book rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let short = p("short", "1 = the sell signal also goes short", 0., 0., 1., 1.);
    let mut v = match id {
        "sbaaz_pcr_ma" => vec![p("len", "Average length, days", 10., 4., 40., 1.), p("hi", "Buy: average above", 0.8, 0.6, 1.0, 0.05), p("lo", "Sell: average below", 0.45, 0.3, 0.6, 0.05)],
        "sbaaz_prime_sp50w" => vec![p("prime_only", "1 = the prime rate alone", 0., 0., 1., 1.)],
        "sbaaz_ad_issues" => vec![p("buy", "Buy: average rises above", -50., -200., 0., 25.), p("sell", "Sell: average falls below", 125., 0., 200., 25.)],
        "sbaaz_arms21" => vec![p("len", "Average length, days", 21., 4., 55., 1.), p("buy", "Buy: peak above", 1.08, 1.0, 1.3, 0.01), p("sell", "Sell: bottom below", 0.85, 0.7, 1.0, 0.01)],
        "sbaaz_ma50_nhnl" => vec![p("filter", "1 = require new highs minus new lows above zero", 1., 0., 1., 1.)],
        "sbaaz_roc12" => vec![p("level", "Oversold / overbought level, percent", 6.5, 2., 20., 0.5)],
        "sbaaz_ad_ratio" | "sbaaz_prime_roc4" | "sbaaz_stix" => vec![],
        _ => return None,
    };
    v.push(short);
    Some(v)
}

/// State machine: `f(k)` gives the new side at row k, or None to keep the side.
fn states(n: usize, mut f: impl FnMut(usize) -> Option<i8>) -> Vec<i8> {
    let mut s = 0;
    (0..n).map(|k| { if k > 0 { s = f(k).unwrap_or(s); } s }).collect()
}

/// Exponential average seeded with the first value.
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut prev = f64::NAN;
    v.iter().map(|&x| { prev = if prev.is_nan() { x } else { prev + a * (x - prev) }; prev }).collect()
}

/// The date `m` months earlier as a string to compare with (the day may be past the month's end; the compare still works).
fn months_back(d: &str, m: i32) -> String {
    let t = d[0..4].parse::<i32>().unwrap_or(0) * 12 + d[5..7].parse::<i32>().unwrap_or(1) - 1 - m;
    format!("{:04}-{:02}{}", t.div_euclid(12), t.rem_euclid(12) + 1, &d[7..])
}

/// (history rows before bar 0, target over history + bars). None when a series is missing.
fn target(id: &str, x: &Ctx, g: &dyn Fn(&str) -> f64) -> Option<(usize, Vec<i8>)> {
    let off: i8 = if g("short") >= 0.5 { -1 } else { 0 };
    let n = x.c.len();
    match id {
        "sbaaz_roc12" => {
            let level = g("level");
            let roc: Vec<f64> = (0..n).map(|k| if k < 12 { f64::NAN } else { 100. * (x.c[k] / x.c[k - 12] - 1.) }).collect();
            return Some((0, states(n, |k| if roc[k - 1] < -level && roc[k] > -level { Some(1) } else if roc[k - 1] > level && roc[k] < level { Some(off) } else { None })));
        }
        "sbaaz_prime_sp50w" => {
            let prime = x.series("BOU_PRIME")?;
            let week = |k: usize| (crate::day_number(&x.r[k].date) + 3).div_euclid(7);
            let ends: Vec<usize> = (0..n).filter(|&k| prime[k].is_finite() && if k + 1 < n { week(k + 1) != week(k) } else { (crate::day_number(&x.r[k].date) + 3).rem_euclid(7) == 4 }).collect();
            let c: Vec<f64> = ends.iter().map(|&k| x.c[k]).collect();
            let p: Vec<f64> = ends.iter().map(|&k| prime[k]).collect();
            let (cm, pm) = (sma(&c, 50), sma(&p, 50));
            let alone = g("prime_only") >= 0.5;
            let w = states(ends.len(), |j| if !pm[j].is_finite() { None } else if p[j] < pm[j] - 1e-9 && (alone || c[j] > cm[j]) { Some(1) } else if alone && p[j] <= pm[j] + 1e-9 { None } else { Some(off) });
            let (mut tgt, mut j, mut s) = (vec![0; n], 0, 0);
            for k in 0..n { if j < ends.len() && ends[j] == k { s = w[j]; j += 1; } tgt[k] = s; }
            return Some((0, tgt));
        }
        _ => {}
    }
    let series: &[&str] = match id { "sbaaz_pcr_ma" => &["CBOE_EQ_PCR"], "sbaaz_arms21" => &["TRIN"], "sbaaz_prime_roc4" => &["BOU_PRIME"], "sbaaz_ma50_nhnl" => &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"], _ => AD };
    let (past, v) = super::history(x, series)?;
    let total = past + n;
    // the averages run over the series' own rows, so a blank day does not empty a window
    let at: Vec<usize> = (0..total).filter(|&k| v.iter().all(|c| c[k].is_finite())).collect();
    let v: Vec<Vec<f64>> = v.iter().map(|c| at.iter().map(|&k| c[k]).collect()).collect();
    let m = at.len();
    let own = match id {
        "sbaaz_pcr_ma" => {
            let (a, hi, lo) = (sma(&v[0], g("len") as usize), g("hi"), g("lo"));
            states(m, |k| if a[k] > hi + 1e-9 { Some(1) } else if a[k] < lo - 1e-9 { Some(off) } else { None })
        }
        "sbaaz_ad_ratio" => {
            let r: Vec<f64> = (0..m).map(|k| v[0][k] / v[1][k]).collect();
            let a = sma(&r, 15);
            states(m, |k| if a[k] < 0.90 - 1e-9 { Some(1) } else if a[k] > 1.25 + 1e-9 { Some(off) } else { None })
        }
        "sbaaz_ad_issues" => {
            let r: Vec<f64> = (0..m).map(|k| v[0][k] - v[1][k]).collect();
            let (a, buy, sell) = (sma(&r, 40), g("buy"), g("sell"));
            states(m, |k| if a[k - 1] <= buy && a[k] > buy { Some(1) } else if a[k - 1] >= sell && a[k] < sell { Some(off) } else { None })
        }
        "sbaaz_arms21" => {
            let (a, buy, sell) = (sma(&v[0], g("len") as usize), g("buy"), g("sell"));
            states(m, |k| if a[k - 1] > buy + 1e-9 && a[k] < a[k - 1] - 1e-9 { Some(1) } else if a[k - 1] < sell - 1e-9 && a[k] > a[k - 1] + 1e-9 { Some(off) } else { None })
        }
        "sbaaz_prime_roc4" => {
            let all = super::history_dates(x, series[0]);
            let d: Vec<&String> = at.iter().map(|&k| &all[k]).collect();
            states(m, |k| {
                let then = months_back(d[k], 4);
                let j = d.partition_point(|x| x.as_str() <= then.as_str()).checked_sub(1)?;
                if v[0][k] < v[0][j] { Some(1) } else if v[0][k] > v[0][j] { Some(off) } else { None }
            })
        }
        "sbaaz_stix" => {
            let r: Vec<f64> = (0..m).map(|k| 100. * v[0][k] / (v[0][k] + v[1][k])).collect();
            let a = ema(&r, 21);
            states(m, |k| if a[k - 1] < 45. && a[k] > 45. { Some(1) } else if a[k - 1] > 56. && a[k] < 56. { Some(off) } else { None })
        }
        "sbaaz_ma50_nhnl" => {
            // price rule on the bars, filter from the new highs/lows rows
            let net: Vec<f64> = (0..m).map(|k| v[0][k] - v[1][k]).collect();
            let net10 = sma(&net, 10);
            let mut filt = vec![f64::NAN; n];
            for (j, &k) in at.iter().enumerate() { if k >= past { filt[k - past] = net10[j]; } }
            let avg = sma(&x.c, 50);
            let filter = g("filter") >= 0.5;
            return Some((0, states(n, |k| if x.c[k - 1] <= avg[k - 1] && x.c[k] > avg[k] && (!filter || filt[k] > 0.) { Some(1) } else if x.c[k] < avg[k] { Some(off) } else { None })));
        }
        _ => return None,
    };
    let (mut tgt, mut j) = (vec![0; total], 0);
    for k in 0..total {
        if j < m && at[j] == k { j += 1; }
        if j > 0 { tgt[k] = own[j - 1]; }
    }
    Some((past, tgt))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let defs = params(id)?;
    let g = |key: &str| p.get(key).copied().unwrap_or_else(|| defs.iter().find(|d| d.key == key).map_or(0., |d| d.def));
    let Some((past, tgt)) = target(id, x, &g) else { return Some(vec![]) };
    let t = super::past_targets(tgt, past, from);
    Some(super::rbtie::target_trades(x, &t, from, to, true, "book signal"))
}
