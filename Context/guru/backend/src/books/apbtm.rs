//! Gerald Appel, "Beat the Market: Win with Proven Stock Selection and Market Timing Tools" (FT Press 2008; catalogue row D016340). Book id `apbtm`. Ch5 the Weekly Breadth Signal (pdf pp.81-82, 87, 92, 96-100, 104-107):
//! Weekly Breadth Reading = (NYSE advancing issues minus declining issues for the week) over total issues traded; a six-week EMA (constant .286, seeded with a six-week simple average); buy or hold while it is above .25,
//! hold until it declines to -.05 or below; trade on the first day of the subsequent week (p.100). Published stand-alone record 1970-2007: Table 5.2 (p.101) and the trade list of Table 5.3 (pp.105-106, 26 trades). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "apbtm";
const ID: &str = "apbtm_weekly_breadth";
const SERIES: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.Unchanged"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] Printed (pdf pp.81-107): Weekly Breadth Reading = (NYSE advancing issues minus declining issues for the week) over the total issues traded that week; its six-week exponential moving average (smoothing constant 2/7 = .286, seeded with a six-week simple average); 'Buy (or hold, if you are already invested) signals are generated when the six-week EMA ... rises to above .25'; positions are held 'until the six-week EMA of the Weekly Breadth Reading declines to -.05 or below'; trade dates are the first days of the subsequent week (p.100); stand-alone record 1970-2007 on the NYSE Index: 24.8 percent of the time invested, 20.1 percent a year while invested (Table 5.2, p.101), 26 trades with 19 winners and +7.33 percent average (Table 5.3, pp.105-106). Choices: (1) the book's weekly advances and declines (issues up and down over the week) are not held, so the weekly net is built from the held daily NYSE breadth as the sum over the week's trading days of advances minus declines, divided by the average daily issues traded (advances plus declines plus unchanged); dividing by the week's summed totals instead gives readings five times smaller whose six-week EMA never reached .25 on the vault data (peak .234), so the average-issues divisor was chosen because the other divisor never produced a signal at the book .25 level (picked from the signal level, not from trade results); (2) the order is filled at the open of the first bar of the next week; (3) above .25 means strictly above (p.96; p.97 says reaches or rises above), and -.05 or below sells; (4) cash earns nothing, and the held NYSE breadth starts 1965 so the first signal needs six weeks; the reading and its average run over the whole breadth file, whatever the traded market, and a buy already in force when the traded market's data start is not entered. The exception that sells when both bond-stock models are most bearish (pp.97-98) belongs to the combined use and is not coded. Run on the S&P 500 and SPY; the book's NYSE Index is not held. The printed record is not compared (a different price series and the vault breadth). No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Weekly Breadth Signal: 6-week EMA of the weekly NYSE advance-decline reading, buy above .25, sell at -.05 or below", group: "Appel market timing", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "F|Weekly Breadth Reading = (advancing issues minus declining issues for the week) / total issues traded; six-week EMA, smoothing .286 (pdf pp.81-82, 87)",
            "E|\"Buy (or hold, if you are already invested) signals are generated when the six-week EMA of the Weekly Breadth Reading rises to above .25\" (p.96)",
            "X|\"you hold your positions until the six-week EMA ... declines to -.05 (-5%) or below\" (p.97); trades on the first day of the subsequent week (p.100)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("apbtm", "Appel weekly breadth signal", "6-week EMA of the weekly breadth reading")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("buy", "Buy above (0.25)", 0.25, 0., 1., 0.01), p("sell", "Sell at or below (-0.05)", -0.05, -1., 1., 0.01), p("n", "EMA length in weeks (6)", 6., 2., 26., 1.)])
}

fn day_number(date: &str) -> i64 {
    let (y, m, d): (i64, i64, i64) = (date[0..4].parse().unwrap_or(1970), date[5..7].parse().unwrap_or(1), date[8..10].parse().unwrap_or(1));
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146_097 + (yoe * 365 + yoe / 4 - yoe / 100 + doy) - 719_468
}
fn week_id(date: &str) -> i64 { (day_number(date) + 3).div_euclid(7) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (buy, sell, n) = (g("buy", 0.25), g("sell", -0.05), g("n", 6.).round().max(2.) as usize);
    let columns = [x.series(SERIES[0])?, x.series(SERIES[1])?, x.series(SERIES[2])?];
    // R4 #933: the breadth file is market-wide, so the average and the signal run over its own days, not the traded market's
    let days: Vec<(&str, f64, f64, f64)> = match super::full_series(SERIES[0]) {
        Some(adv) => {
            let (dec, unc) = (super::full_series(SERIES[1])?, super::full_series(SERIES[2])?);
            adv.iter().map(|(d, &v)| (d.as_str(), v, dec.get(d).copied().unwrap_or(f64::NAN), unc.get(d).copied().unwrap_or(f64::NAN))).collect()
        }
        None => x.r.iter().enumerate().map(|(i, r)| (r.date.as_str(), columns[0][i], columns[1][i], columns[2][i])).collect(), // tests without the server
    };
    let weeks = weekly_signals(&days, buy, sell, n);
    let tgt = targets(x, &weeks, to);
    Some(super::rbtie::target_trades(x, &tgt, from.max(1), to, true, "weekly breadth signal"))
}

/// The signal in force at each bar up to `to`: weeks before the bar's own, and its own week once complete. A buy already in force
/// before the first bar is a standing position (#926), not a new signal.
fn targets(x: &Ctx, weeks: &[(&str, i8)], to: usize) -> Vec<i8> {
    let state = |i: usize, this_week: bool| {
        let (date, wid) = (x.r[i].date.as_str(), week_id(&x.r[i].date));
        weeks.iter().rev().find(|w| week_id(w.0) < wid || (this_week && week_id(w.0) == wid && (i < to || w.0 <= date))).map_or(0, |w| w.1)
    };
    let mut cur = state(0, false);
    (0..=to).map(|i| {
        if i == to || week_id(&x.r[i + 1].date) != week_id(&x.r[i].date) { cur = state(i, true); }
        cur
    }).collect()
}

/// (last day of the week, 1 = buy / hold) for every week of the daily (date, advances, declines, unchanged) rows.
fn weekly_signals<'a>(days: &[(&'a str, f64, f64, f64)], buy: f64, sell: f64, n: usize) -> Vec<(&'a str, i8)> {
    let a = 2. / (n as f64 + 1.);
    let (mut cur, mut ema, mut seed): (i8, f64, Vec<f64>) = (0, f64::NAN, vec![]);
    let (mut sa, mut sd, mut st, mut nd) = (0., 0., 0., 0.);
    let mut out = vec![];
    for (i, &(date, adv, dec, unc)) in days.iter().enumerate() {
        if adv.is_finite() && dec.is_finite() { sa += adv; sd += dec; nd += 1.; st += adv + dec + if unc.is_finite() { unc } else { 0. }; }
        if days.get(i + 1).map_or(true, |next| week_id(next.0) != week_id(date)) {
            if st > 0. {
                let w = (sa - sd) / (st / nd);
                if ema.is_finite() { ema = a * w + (1. - a) * ema; }
                else { seed.push(w); if seed.len() == n { ema = seed.iter().sum::<f64>() / n as f64; } }
                if ema.is_finite() {
                    if ema > buy { cur = 1; } else if ema <= sell { cur = 0; }
                }
            }
            sa = 0.; sd = 0.; st = 0.; nd = 0.;
            out.push((date, cur));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn civil(z: i64) -> (i64, i64, i64) { let z = z + 719_468; let era = z.div_euclid(146_097); let doe = z - era * 146_097; let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (yoe + era * 400 + (m <= 2) as i64, m, d) }
    /// Six weeks of readings of +0.6 make the EMA 0.6 (above .25: long), then weeks of -0.6 pull it below -.05: out.
    #[test]
    fn apbtm_buys_above_and_sells_at_the_floor() {
        let mut r: Vec<Row> = vec![]; let (mut adv, mut dec, mut unc) = (vec![], vec![], vec![]);
        for w in 0..16usize { for d in 0..5usize {
            let (y, m, dd) = civil(w as i64 * 7 + d as i64 + 4); // 1970-01-05 is a Monday (day 4)
            let date = format!("{y:04}-{m:02}-{dd:02}");
            r.push(Row { ticker: "T".into(), date, open: 10., high: 10., low: 10., close: 10., volume: None });
            let up = w < 8; adv.push(if up { 80. } else { 20. }); dec.push(if up { 20. } else { 80. }); unc.push(0.);
        } }
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(SERIES[0].into(), adv); x.extra.insert(SERIES[1].into(), dec); x.extra.insert(SERIES[2].into(), unc);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        let e = t[0].legs[0].i; // the fill is the first bar of a week
        assert!(e > 0 && week_id(&r[e].date) != week_id(&r[e - 1].date));
        assert!(!t[0].open && t[0].exit_i > t[0].legs[0].i);
    }

    #[test]
    fn a_buy_already_in_force_at_the_first_bar_is_not_entered() {
        let mut r: Vec<Row> = vec![]; let (mut adv, mut dec, mut unc) = (vec![], vec![], vec![]);
        for w in 0..16usize { for d in 0..5usize {
            let (y, m, dd) = civil(w as i64 * 7 + d as i64 + 4);
            r.push(Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{dd:02}"), open: 10., high: 10., low: 10., close: 10., volume: None });
            adv.push(80.); dec.push(20.); unc.push(0.);
        } }
        // the traded market starts on a Wednesday of week 10, long after the breadth turned to buy
        let late = &r[52..];
        let x = Ctx::new(late, late, &[]);
        let days: Vec<(&str, f64, f64, f64)> = r.iter().enumerate().map(|(i, b)| (b.date.as_str(), adv[i], dec[i], unc[i])).collect();
        let tgt = targets(&x, &weekly_signals(&days, 0.25, -0.05, 6), late.len() - 1);
        assert!(tgt.iter().all(|&t| t == 1));
        assert!(super::super::rbtie::target_trades(&x, &tgt, 1, late.len() - 1, true, "t").is_empty());
    }
}
