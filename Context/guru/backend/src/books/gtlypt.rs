//! Ed Gately, "Forecasting Profits Using Price & Time" (Wiley Trader's Exchange 1998), Ch.5 "The Monday Phenomenon", book p.86.
//! Book id `gtlypt`. Ch.4 pp.68-71 adds the RSI and OBV crossings (R4 #1018, K5). Ch.5 rule: on each of the two Mondays before monthly options expiration (third Friday) buy at the open and sell
//! at the same day's close, no stop. Lane K1 (16 Dec 2026). Independent check authors/titles-1030/K1w/k1_gately_ref.py.
use crate::connors::{dm_gt, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::lwlts::dow;

pub const REVIEWED: &[&str] = &["gtlypt_monday_exp", "gtlypt_rsi12_ma45", "gtlypt_obv_ma39"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] (1) 'The two Mondays before options expiration' = the Monday of expiration week (4 days before the third Friday) and the Monday one week earlier (11 days before). (2) A Monday that is not a trading day is skipped (no substitute day). (3) Run on the instrument's own daily open and close; no commission, slippage or contract roll is added. The book gives the 62% up-Monday figure for these days and 50% for the first two weeks after expiration (Ted Gately's study); it prints no trade results for the rule.";

pub fn catalogue() -> Vec<StrategyDef> {
    let osc = |id, name, needs_volume, rules, notes| StrategyDef { id, name, group: "Gately Forecasting Profits Using Price & Time, Ch.4", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume, needs_vix: false, needs_series: &[], book: "gtlypt", rules, notes, claim: None };
    vec![StrategyDef { id: "gtlypt_monday_exp", name: "Monday phenomenon: buy the open and sell the close on the two Mondays before monthly options expiration", group: "Gately Forecasting Profits Using Price & Time, Ch.5",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "gtlypt", rules: &[
            "F|\"Options expiration, which occurs every third Friday of the month\" (p.86)",
            "E|\"on the two Mondays before options expiration to buy an S&P futures contract on the open\" (p.86)",
            "X|\"and sell it on the close. Krutsinger suggests doing it without a stop\" (p.86)"],
        notes: NOTE, claim: None },
        osc("gtlypt_rsi12_ma45", "RSI(12) crossing its 45-day average (Cardwell)", false, &[
            "E|\"plot a 45-day moving average of the RSI, buying when the RSI goes above the moving average and selling when it goes below\" (printed p.68)",
            "F|12-day RSI, after Andrew Cardwell (p.68)",
            "X|\"selling when it goes below\": the sell closes the long and opens a short; no stop (printed p.68)"],
            "No printed result. The book warns that the method \"tends to generate a lot of whipsaws during consolidation phases\" (p.68). Declared readings: (1) simple moving average; (2) Wilder's RSI smoothing; (3) 'selling' closes the long and goes short, so the card is always in the market after the first cross; the order is filled at the next open."),
        osc("gtlypt_obv_ma39", "On-balance volume against its 39-day average", true, &[
            "E|\"Buys are initiated when the OBV is above the moving average.\" (printed p.70)",
            "X|The sell side is not printed; it is read as the mirror: sell when the OBV goes below the average (p.70)"],
            "No printed result. The book finds the method \"subject to whipsaws during consolidation periods\" and says OBV is probably best used as a confirming indicator (pp.70-71). Declared readings: (1) simple moving average; (2) the sell side is implied, not printed; (3) a sell closes the long and goes short; a cross is filled at the next open; (4) days before the first day with volume are left out of the balance and its average (NIFTY 50: volume starts in 1997).")]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "gtlypt_monday_exp" => Some(("gtlypt_monday_exp", "Gately Monday before options expiration", "buy open, sell close")),
        "gtlypt_rsi12_ma45" => Some(("gtlypt_rsi12_ma45", "Gately RSI against its average", "")),
        "gtlypt_obv_ma39" => Some(("gtlypt_obv_ma39", "Gately OBV against its average", "")),
        _ => None,
    }
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

/// Third Friday (day of month) of the month of YYYY-MM-DD.
fn third_friday(d: &str) -> i64 { let first = dow(&format!("{}-01", &d[..7])) as i64; 1 + (5 - first + 7) % 7 + 14 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    if id == "gtlypt_rsi12_ma45" {
        let v = crate::books::as51ts::rsi(&x.c, 12);
        return Some(cross_reverse(x, &v, &mean(&v, 45), from, to));
    }
    if id == "gtlypt_obv_ma39" {
        let v = obv(x);
        return Some(cross_reverse(x, &v, &mean(&v, 39), from, to));
    }
    let mut out = vec![];
    for i in from..=to {
        let d = &x.r[i].date;
        if dow(d) != 1 { continue; }
        let day: i64 = d[8..10].parse().ok()?;
        let fri = third_friday(d);
        if day != fri - 4 && day != fri - 11 { continue; }
        out.push(mk(1., i, x.o[i], "open", i, x.c[i], "sold at the close", false, i));
    }
    Some(out)
}

/// Simple average of the last `n` values; NaN until all of them exist.
pub fn mean(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|t| if t + 1 < n { f64::NAN } else { v[t + 1 - n..=t].iter().sum::<f64>() / n as f64 }).collect()
}

/// On-balance volume from the first bar that has a volume; NaN before it, so no average rests on missing volume.
fn obv(x: &Ctx) -> Vec<f64> {
    let k = x.r.iter().position(|r| r.volume.is_some_and(|v| v > 0.)).unwrap_or(x.c.len());
    let (mut v, mut sum) = (vec![f64::NAN; x.c.len()], 0.);
    for i in k..v.len() {
        if i > k { let d = x.c[i] - x.c[i - 1]; sum += (if d > 0. { 1. } else if d < 0. { -1. } else { 0. }) * x.r[i].volume.unwrap_or(0.); }
        v[i] = sum;
    }
    v
}

/// Long when `a` crosses above `b`, short when it crosses below: a cross at a close in [from, to) is filled at the next open,
/// reversing the open trade. Equality and NaN keep the last side.
pub fn cross_reverse(x: &Ctx, a: &[f64], b: &[f64], from: usize, to: usize) -> Vec<Trade> {
    let (mut out, mut side, mut open): (Vec<Trade>, f64, Option<(f64, usize, usize)>) = (vec![], 0., None);
    for t in 0..to {
        // R4 #928: sides within 1e-9 are equal (float noise of an exact tie is not a cross)
        let s = if dm_gt(a[t], b[t], b[t]) { 1. } else if dm_gt(b[t], a[t], b[t]) { -1. } else { continue };
        let crossed = side != 0. && s != side;
        side = s;
        if !crossed || t < from { continue; }
        if let Some((d, e, sig)) = open.take() { out.push(mk(d, e, x.o[e], "open", t + 1, x.o[t + 1], "opposite cross", false, sig)); }
        open = Some((s, t + 1, t));
    }
    if let Some((d, e, sig)) = open { out.push(mk(d, e, x.o[e], "open", to, x.c[to], "open", true, sig)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(date: &str, o: f64, c: f64) -> Row { Row { ticker: "T".into(), date: date.into(), open: o, high: o.max(c) + 1., low: o.min(c) - 1., close: c, volume: None } }
    #[test]
    fn mondays_before_third_friday() {
        // March 2024: third Friday = 15th -> Mondays 4th (11 days before) and 11th (4 days before); 18th and 25th are not
        let r: Vec<Row> = ["2024-03-04", "2024-03-11", "2024-03-18", "2024-03-25"].iter().enumerate().map(|(i, d)| row(d, 100. + i as f64, 101. + i as f64)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("gtlypt_monday_exp", &x, 0, 3, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| t.legs[0].i).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!((t[0].legs[0].px, t[0].exit_px), (100., 101.));
    }
    #[test]
    fn cross_reverses_at_the_next_open() {
        let r: Vec<Row> = (0..6).map(|i| row(&format!("2024-03-0{}", i + 1), 100. + i as f64, 100. + i as f64)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = cross_reverse(&x, &[0., 2., 2., 0., 0., 0.], &[1.; 6], 0, 5);
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>(), vec![(1., 2, 4, false), (-1., 4, 5, true)]);
    }
    #[test]
    fn an_exact_tie_with_float_noise_is_no_cross() {
        let r: Vec<Row> = (0..6).map(|i| row(&format!("2024-03-0{}", i + 1), 100., 100.)).collect();
        let x = Ctx::new(&r, &r, &[]);
        // as on SPY 1994-01-21: both averages 47.41252, one a rounding step below
        let t = cross_reverse(&x, &[47., 48., 47.41252 - 7e-15, 48., 48., 48.], &[47.41252; 6], 0, 5);
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i, t.open)).collect::<Vec<_>>(), vec![(1., 2, true)]);
    }
    #[test]
    fn obv_starts_at_the_first_bar_with_volume() {
        let mut r: Vec<Row> = (0..4).map(|i| row(&format!("2024-03-0{}", i + 1), 100., 100. + i as f64)).collect();
        r[2].volume = Some(5.); r[3].volume = Some(7.);
        let v = obv(&Ctx::new(&r, &r, &[]));
        assert!(v[1].is_nan() && v[2] == 0. && v[3] == 7.);
    }
    #[test]
    fn matches_independent_reference() {
        let txt = include_str!("../../testdata/gtlypt_ref.txt");
        let (mut r, mut want) = (vec![], vec![]);
        for l in txt.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f[0] == "B" { let v: Vec<f64> = f[2..].iter().map(|s| s.parse().unwrap()).collect(); r.push(Row { ticker: "T".into(), date: f[1].into(), open: v[0], high: v[1], low: v[2], close: v[3], volume: None }); }
            else { want.push((f[2].parse::<usize>().unwrap(), f[3].parse::<f64>().unwrap(), f[5].parse::<f64>().unwrap())); }
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run("gtlypt_monday_exp", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), want.len());
        assert!(want.len() > 40);
        for (a, w) in t.iter().zip(&want) { assert_eq!(a.legs[0].i, w.0); assert!((a.legs[0].px - w.1).abs() < 1e-9 && (a.exit_px - w.2).abs() < 1e-9); }
    }
}

// Instrument admission: Gately (lane K1, 16 Dec 2026). A declared application on S&P futures proxies: actual US indices and ETFs.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == "gtlypt_monday_exp",
    label: "A calendar day trade the book states for S&P 500 futures with no printed results; actual US indices and ETFs are a declared application (the third-Friday US options calendar; no stocks, no NSE instruments).",
    basis: "Ed Gately, Forecasting Profits Using Price & Time, Ch.5 The Monday Phenomenon, book p.86",
};
// The two indicator crossings (R4 #1018 item 3) need daily closes (and volume) only.
pub const ADMISSION_OSC: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == "gtlypt_rsi12_ma45" || def.id == "gtlypt_obv_ma39",
    label: "The book shows the indicator on daily charts and prints no result; runs on indices, ETFs and stocks are a declared application (the OBV card needs daily volume).",
    basis: "Ed Gately, Forecasting Profits Using Price & Time, Ch.4, printed pp.68-71",
};
