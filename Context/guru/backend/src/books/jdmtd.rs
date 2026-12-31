//! Joe Duarte, "Market Timing for Dummies" (Wiley; edition with 2007-08 examples; research share Trading Knowledge I/
//! Joe Duarte - Marking Timing for Dummies/Market_Timing_For_Dummies.pdf). Book id `jdmtd`. Live: two calendar rules from
//! chapter 6, printed p.90 - the broad seasonal calendar for an S&P 500 or Dow index fund, and the small-cap January
//! effect window (31 December to 28 February). Lane K6 (titles loop, 31 Oct 2026); independent check
//! authors/titles-1030/K6w/k6_ref.py (header).
use crate::books::mpts::sma;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

/// Admitted ids (authors/titles-1030/K6w/k6_ref.py (header)).
pub const REVIEWED: &[&str] = &["jdmtd_seasonal", "jdmtd_january_effect", "jdmtd_holiday", "jdmtd_new_year", "jdmtd_santa",
    "jdmtd_summation_zero", "jdmtd_short50", "jdmtd_breakout_3ma"];
const TIMING: &[&str] = &["jdmtd_holiday", "jdmtd_new_year", "jdmtd_santa", "jdmtd_summation_zero", "jdmtd_short50", "jdmtd_breakout_3ma"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE_S: &str = "[Declared readings] 'In' months: November, December, January, March, April, July and August. A month's position is taken at the close of the last trading day before it and closed at the close of the last 'in' trading day (sell at the end of January, buy back at the end of February, out at the end of April, buy back at the end of June, out at the end of August). August is held by default ('take it or leave it in August'); option: out at the end of July. Cash earns nothing. The book's rule is for an S&P 500 or Dow index fund; other indices, ETFs and US/India stocks are a declared application. The book prints no test of this calendar.";
const NOTE_J: &str = "[Declared readings] Bought at the close of the last trading day of December and sold at the close of the last trading day of February (the book: 'starts on December 31, and extends until February 28'); option: sold at the close of the last trading day on or before 15 February ('If you sell by February 15, you don't lose much'). The book measures the window on the Russell 2000 (average +6.6%); the vault's closest held small-cap series are IWM (US) and NIFTY MIDCAP 100 (India, a mid-cap index); every other index, ETF or stock is a declared application. Cash earns nothing.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Duarte Market Timing for Dummies", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "jdmtd", rules, notes, claim: None };
    vec![
        d("jdmtd_seasonal", "Seasonal calendar: in November-January, March-April and July-August, out otherwise", &[
            "E|\"own an S&P 500 or Dow index fund in November, December, and January\"; \"buy back in March and April\"; \"buy back in July\" (p.90)",
            "X|\"sell at the end of January and stay out in February\"; out May and June; \"take it or leave it in August\"; \"Get out by September\" (p.90)"], NOTE_S),
        d("jdmtd_january_effect", "January effect window: 31 December to 28 February", &[
            "E|\"The most profitable period ... starts on December 31\" (p.90)",
            "X|\"and extends until February 28, with the average return, as measured by the Russell 2000 index of small stocks being 6.6 percent\"; \"If you sell by February 15, you don't lose much (6.5%)\" (p.90)"], NOTE_J),
        d("jdmtd_holiday", "Holidays: in the day before, out at the close of the day after", &[
            "E|\"move your money in on the day before\" all holidays (p.91)", "X|\"sell it at the close of the market on the day after the holiday\" (p.91)"],
            "[Declared] Bought at the close of the day before; the eight US market holidays (India: every NSE closure)."),
        d("jdmtd_new_year", "Three days before New Year's Eve to the third day of January", &[
            "E|\"The three days before New Year's Eve and the first three trading days of the New Year are your best holiday bet\" (p.92)",
            "X|the close of the third trading day of January (p.92)"],
            "[Declared] One continuous holding, New Year's Eve included; bought at the close of the day before the three days."),
        d("jdmtd_santa", "Santa Claus rally: 21 December to 7 January", &[
            "E|\"the 17-day stretch from December 21 to January 7\" (p.92)", "X|the last close on or before 7 January (p.92)"],
            "[Declared] Bought at the first close on or after 21 December."),
        StrategyDef { needs_series: &["NYSE_ADV", "NYSE_DECL"], ..d("jdmtd_summation_zero", "McClellan Summation Index: out below zero", &[
            "X|\"A move below the zero line by the MCSI is a precursor to a bear market\" (p.112)", "E|back in when the index is above zero again (our choice)"],
            "[Declared] Summation = running sum of the 19-day minus the 39-day exponential average of NYSE advances less declines, from March 1965 (the zero point depends on the start). Read on the close, filled at the next open. Data to 10 February 2020.") },
        StrategyDef { dir: "Short", ..d("jdmtd_short50", "Short the break below the 50-day average", &[
            "E|sell short \"as the stock broke below the 50-day moving average and again as it broke below its 200-day moving average\" (p.159)",
            "X|cover on a close back above the average (our choice)"],
            "[Declared] No cover rule is printed: close back above the average. Signals on the close, filled at the next open. The 200-day break is an option.") },
        StrategyDef { needs_volume: true, ..d("jdmtd_breakout_3ma", "Breakout above the 20, 50 and 200-day averages on rising volume", &[
            "E|\"broke well above the 20-, 50-, and 200-day moving averages in rising volume\" (p.305)",
            "X|\"put a sell stop ... somewhere near 5 to 8 percent below the purchase price\", \"ratchet up the stop as the stock rises\" (p.269)"],
            "[Declared] First close above all three; volume above its 50-day average; bought at the next open. The stop is under the purchase price on the entry day, then trails the highest close. 'Strongest in its sector' is not modelled.") },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "jdmtd_seasonal" => Some(("jdmtd_seasonal", "Duarte seasonal calendar", "Nov-Jan, Mar-Apr, Jul-Aug")),
        "jdmtd_january_effect" => Some(("jdmtd_january_effect", "Duarte January effect", "31 Dec - 28 Feb")),
        "jdmtd_holiday" | "jdmtd_new_year" | "jdmtd_santa" => Some(("jdmtd_holidays", "Duarte holiday windows", "")),
        "jdmtd_summation_zero" => Some(("jdmtd_summation_zero", "Duarte summation index", "zero line")),
        "jdmtd_short50" | "jdmtd_breakout_3ma" => Some(("jdmtd_averages", "Duarte moving-average breaks", "")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "jdmtd_seasonal" => Some(vec![p("aug", "Hold August (1, default) or sell at the end of July (0)", 1., 0., 1., 1.)]),
        "jdmtd_january_effect" => Some(vec![p("feb15", "Sell at the end of February (0, default) or by 15 February (1)", 0., 0., 1., 1.)]),
        "jdmtd_holiday" | "jdmtd_new_year" | "jdmtd_santa" | "jdmtd_summation_zero" => Some(vec![]),
        "jdmtd_short50" => Some(vec![p("ma", "Average broken: 50 or 200 days", 50., 50., 200., 150.)]),
        "jdmtd_breakout_3ma" => Some(vec![p("stop", "Trailing sell stop, % (book: 5 to 8)", 8., 5., 8., 1.)]),
        _ => None,
    }
}

fn md(d: &str) -> (u32, u32) { (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    if TIMING.contains(&id) { return Some(timing(id, x, from, to, &g)); }
    let (aug, feb15) = (g("aug").round() >= 1., g("feb15").round() >= 1.);
    let inside = |(m, day): (u32, u32)| if id == "jdmtd_seasonal" { matches!(m, 11 | 12 | 1 | 3 | 4 | 7) || (m == 8 && aug) } else { m == 1 || (m == 2 && (!feb15 || day <= 15)) };
    let n = x.r.len();
    // held over the next bar? decided at this bar's close (the last bar of the data looks at its own date)
    let tgt: Vec<i8> = (0..n).map(|i| inside(md(&x.r[(i + 1).min(n - 1)].date)) as i8).collect();
    Some(target_trades(x, &tgt, from, to, false, "calendar exit"))
}

/// Weekdays after `d` up to 30 December that are not the Christmas closure.
fn days_left_december(d: &str) -> usize {
    let (y, day): (i64, i64) = (d[..4].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0));
    let wd = |k: i64| (crate::release::days(&format!("{y}-12-{k:02}")) + 3).rem_euclid(7); // 0 = Monday
    let xmas = match wd(25) { 5 => 24, 6 => 26, _ => 25 };
    (day + 1..=30).filter(|&k| wd(k) < 5 && k != xmas).count()
}

fn timing(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let n = x.r.len();
    match id {
        "jdmtd_holiday" => {
            let tgt: Vec<i8> = crate::books::kpss::holiday_offsets(x).iter().map(|h| h.iter().any(|&(_, k)| k == -1) as i8).collect();
            target_trades(x, &tgt, from, to, false, "close of the day after the holiday")
        }
        "jdmtd_new_year" => {
            let mut nth = vec![0usize; n]; // trading day of the month
            for i in 0..n { nth[i] = if i > 0 && x.r[i - 1].date[..7] == x.r[i].date[..7] { nth[i - 1] + 1 } else { 1 }; }
            let held = |j: usize| { let d = &x.r[j].date; match md(d) { (12, _) => days_left_december(d) <= 2, (1, _) => nth[j] <= 3, _ => false } };
            let tgt: Vec<i8> = (0..n).map(|i| held((i + 1).min(n - 1)) as i8).collect();
            target_trades(x, &tgt, from, to, false, "third trading day of January")
        }
        "jdmtd_santa" => {
            let inside = |i: usize| { let (m, d) = md(&x.r[i].date); (m == 12 && d >= 21) || (m == 1 && d <= 7) };
            let tgt: Vec<i8> = (0..n).map(|i| (inside(i) && inside((i + 1).min(n - 1))) as i8).collect();
            target_trades(x, &tgt, from, to, false, "7 January")
        }
        "jdmtd_summation_zero" => {
            let Some((past, ad)) = super::history(x, &["NYSE_ADV", "NYSE_DECL"]) else { return vec![] };
            let (mut tgt, mut sum, mut seed, mut e) = (vec![0i8; n], 0., vec![], None::<(f64, f64)>);
            for k in 0..ad[0].len() {
                let v = ad[0][k] - ad[1][k];
                let mut known = false;
                if v.is_finite() {
                    e = match e {
                        Some((a, b)) => Some((a + (v - a) * 0.1, b + (v - b) * 0.05)),
                        None => { seed.push(v); (seed.len() == 39).then(|| {
                            let mean = |s: &[f64]| s.iter().sum::<f64>() / s.len() as f64;
                            let a = seed[19..].iter().fold(mean(&seed[..19]), |a, v| a + (v - a) * 0.1);
                            (a, mean(&seed))
                        }) }
                    };
                    if let Some((a, b)) = e { sum += a - b; known = true; }
                }
                // a bar without breadth keeps the position
                if k >= past { let i = k - past; tgt[i] = if known { (sum > 0.) as i8 } else if i > 0 && v.is_nan() { tgt[i - 1] } else { 0 }; }
            }
            // no position after the breadth series ends
            if let Some(last) = ad[0][past..].iter().rposition(|v| v.is_finite()) { for t in tgt.iter_mut().skip(last + 1) { *t = 0; } }
            target_trades(x, &tgt, from, to, true, "summation index below zero")
        }
        "jdmtd_short50" => {
            let m = sma(&x.c, g("ma").round().max(2.) as usize);
            let mut tgt = vec![0i8; n];
            for i in 1..n {
                let broke = x.c[i] < m[i] && x.c[i - 1] >= m[i - 1];
                if broke || (tgt[i - 1] == -1 && x.c[i] <= m[i]) { tgt[i] = -1; }
            }
            target_trades(x, &tgt, from, to, true, "close back above the average")
        }
        _ => breakout(x, from, to, g("stop") / 100.),
    }
}

fn breakout(x: &Ctx, from: usize, to: usize, pct: f64) -> Vec<Trade> {
    let (a, b, c) = (sma(&x.c, 20), sma(&x.c, 50), sma(&x.c, 200));
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.map_or(f64::NAN, |v| v as f64)).collect();
    let above = |i: usize| x.c[i] > a[i] && x.c[i] > b[i] && x.c[i] > c[i];
    let mut out = vec![];
    let mut cur: Option<(usize, f64)> = None; // entry bar, highest of the purchase price and the closes since
    let mk = |e: usize, i: usize, px: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: i, open, exits: vec![] };
    let mut buy = false; // signalled at the last close: bought at this open
    for i in from.max(200)..=to {
        if std::mem::take(&mut buy) { cur = Some((i, x.o[i])); }
        if let Some((e, high)) = cur {
            let stop = high * (1. - pct); // on the entry day: under the purchase price
            if x.l[i] <= stop { out.push(mk(e, i, x.o[i].min(stop), "trailing sell stop", false)); cur = None; }
            else { cur = Some((e, high.max(x.c[i]))); }
        } else if above(i) && !above(i - 1) && vol[i] > vol[i - 50..i].iter().sum::<f64>() / 50. {
            buy = true;
        }
    }
    if let Some((e, _)) = cur { out.push(mk(e, to, x.c[to], "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn short_covers_on_the_close_back_above_and_dates_the_exit_bar() {
        let mut c = vec![10.; 51];
        c.extend([9., 8.9, 12., 12.]);
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v, high: v, low: v, close: v, volume: None }).collect();
        let t = run("jdmtd_short50", &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].signal_i), (-1., 52, 54, 53));
        assert_eq!((days_left_december("2026-12-28"), days_left_december("2026-12-24")), (2, 3));
    }
    #[test]
    fn breakout_buys_the_next_open_and_the_stop_works_that_day() {
        let mut r: Vec<Row> = (0..202).map(|i| Row { ticker: "T".into(), date: format!("{i:04}"), open: 10., high: 10., low: 10., close: 10., volume: Some(100.) }).collect();
        (r[200].high, r[200].close, r[200].volume) = (11., 11., Some(200.));
        (r[201].open, r[201].high, r[201].close) = (11., 11., 11.);
        let t = run("jdmtd_breakout_3ma", &Ctx::new(&r, &r, &[]), 0, 201, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].signal_i, t[0].reason.as_str()), (201, 201, 201, "trailing sell stop"));
        assert!((t[0].exit_px - 10.12).abs() < 1e-9);
    }
    #[test]
    fn calendar_windows_switch_at_month_end_closes() {
        let days = ["2000-10-30", "2000-10-31", "2000-11-01", "2001-01-31", "2001-02-01", "2001-02-15", "2001-02-16", "2001-02-28", "2001-03-01", "2001-04-30", "2001-05-01", "2001-06-29", "2001-07-02", "2001-07-31", "2001-08-01", "2001-08-31", "2001-09-04"];
        let r: Vec<Row> = days.iter().enumerate().map(|(i, d)| Row { ticker: "T".into(), date: d.to_string(), open: 10. + i as f64, high: 10. + i as f64, low: 10. + i as f64, close: 10. + i as f64, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let s = |id, p: &Params| run(id, &x, 0, r.len() - 1, p).unwrap().iter().map(|z| (z.legs[0].i, z.exit_i)).collect::<Vec<_>>();
        assert_eq!(s("jdmtd_seasonal", &Params::new()), vec![(1, 3), (7, 9), (11, 15)]);
        let no_aug: Params = [("aug".to_string(), 0.)].into_iter().collect();
        assert_eq!(s("jdmtd_seasonal", &no_aug), vec![(1, 3), (7, 9), (11, 13)]);
        // bar 2 is the last bar before a January bar (the test data skip December); out at the last February close
        assert_eq!(s("jdmtd_january_effect", &Params::new()), vec![(2, 7)]);
        let f15: Params = [("feb15".to_string(), 1.)].into_iter().collect();
        assert_eq!(s("jdmtd_january_effect", &f15), vec![(2, 5)]);
        assert!(run("jdmtd_x", &x, 0, 3, &Params::new()).is_none());
    }
}

// Instrument admission: Joe Duarte (Market Timing for Dummies) 2026-10-31 (titles lane K6).
// Admission only for the module REVIEWED lists (authors/titles-1030/K6w/k6_ref.py (header)).
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "jdmtd" && crate::books::jdmtd::reviewed(def.id) && !TIMING.contains(&def.id),
    label: "Joe Duarte states the calendar for an S&P 500 or Dow index fund and the January window on the Russell 2000; other indices, ETFs and US/India stocks are a declared application.",
    basis: "Joe Duarte, Market Timing for Dummies, chapter 6, printed p.90",
};
pub const ADMISSION_TIMING: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "jdmtd" && TIMING.contains(&def.id),
    label: "Joe Duarte applies these timing rules to US stocks, ETFs and the NYSE; other indices, ETFs and US/India stocks are a declared application.",
    basis: "Joe Duarte, Market Timing for Dummies, printed p.91-92, 112, 159, 269, 305; R4 #1287; independent Python reference (authors/k4-build/ref-stack); no costs.",
};
