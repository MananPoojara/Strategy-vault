//! Futures and options indicators of Indian indices and stocks on the daily NSE F&O files `<extra_data>/fo/<TICKER>__FO.csv`,
//! built by library/fo/fo_daily_from_bhavcopy.py from the NSE F&O bhavcopy. A ticker's file is read when one of these
//! indicators runs on it (attach), so charts, scans and portfolios without them read nothing. Daily bars take that day's row
//! (NaN = none); longer bars carry each period's last value, traded volumes summed.
use super::bars::Bars;
use super::catalogue::{int, n, p, real, IndicatorDef, Needs, Output, ParamSpec, Params, Placement};

use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Arc, Mutex, OnceLock}};

const CAT: &str = "Derivatives market data";
const DERIV: Needs = Needs { derivatives: true, ..Needs::NONE };
const NAN: f64 = f64::NAN;

/// One ticker's F&O file: ascending dates as YYYYMMDD and its columns (NaN = empty).
pub(super) struct File { dates: Vec<u32>, cols: Vec<(String, Vec<f64>)> }
impl File {
    pub(super) fn at(&self, date: &str, col: &str) -> Option<f64> {
        let i = self.dates.binary_search(&ymd(date)?).ok()?;
        self.cols.iter().find(|c| c.0 == col).map(|c| c.1[i]).filter(|x| x.is_finite())
    }
}
fn ymd(d: &str) -> Option<u32> { d.replace('-', "").parse().ok() }
pub(super) fn parse(text: &str) -> Option<File> {
    let mut lines = text.lines();
    let mut f = File { dates: vec![], cols: lines.next()?.split(',').skip(1).map(|h| (h.trim().to_string(), vec![])).collect() };
    for l in lines.filter(|l| !l.trim().is_empty()) {
        let mut c = l.split(',');
        let d = ymd(c.next()?)?;
        if f.dates.last().is_some_and(|p| *p >= d) { return None; }
        f.dates.push(d);
        for (_, v) in &mut f.cols { v.push(c.next().and_then(|x| x.trim().parse().ok()).unwrap_or(NAN)); }
    }
    Some(f)
}
// shortcut: files stay cached until the engine restarts, as every other data file does; key on the file time if F&O updates must show live
static CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<File>>>> = OnceLock::new();
fn read(path: &Path) -> Option<Arc<File>> {
    let cache = CACHE.get_or_init(Default::default);
    if let Some(f) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(path) { return Some(f.clone()); }
    let text = std::fs::read_to_string(path).ok()?;
    let Some(f) = parse(&text) else { eprintln!("F&O: {} rejected: dates must be ascending YYYY-MM-DD", path.display()); return None };
    let f = Arc::new(f);
    cache.lock().unwrap_or_else(|e| e.into_inner()).insert(path.into(), f.clone());
    Some(f)
}
/// The bars with their ticker's F&O columns and nearest expiry, or None without a file or a common date.
/// `<extra_data>/<dir>/<TICKER>__<KIND>.csv` of a ticker.
pub(super) fn ticker_file(dir: &str, kind: &str, ticker: &str) -> Option<Arc<File>> {
    // an AmiBroker database stock is named `ami:<db>:<SYMBOL>`; every database reads the symbol's one NSE file
    let sym = ticker.rsplit(':').next().filter(|t| !t.is_empty() && !t.contains(['/', '\\']))?;
    read(&Path::new(crate::books::kets::EXTRA_DIR.get()?).join(dir).join(format!("{}__{kind}.csv", sym.replace(' ', "_"))))
}
pub fn attach(b: &Bars) -> Option<Bars> { join(b, &*ticker_file("fo", "FO", &b.fo_ticker)?) }
fn join(b: &Bars, f: &File) -> Option<Bars> {
    let daily = b.end.iter().enumerate().all(|(i, e)| i == *e);
    let mut from = 0;
    let spans: Vec<std::ops::Range<usize>> = b.date.iter().enumerate().map(|(i, d)| {
        let d = ymd(d).unwrap_or(0);
        let to = f.dates.partition_point(|x| *x <= d);
        // the first period starts as many sessions back as it has bars
        let start = if daily { if to > 0 && f.dates[to - 1] == d { to - 1 } else { to } } else if i == 0 { to.saturating_sub(b.end[0] + 1) } else { from };
        from = to;
        start..to
    }).collect();
    if spans.iter().all(|s| s.is_empty()) { return None; }
    let mut out = b.clone();
    for (k, v) in &f.cols {
        let sum = k.ends_with("_VOL") || k.ends_with("_VOL_TOTAL");
        out.fo.insert(k.clone(), spans.iter().map(|s| {
            let mut x = v[s.clone()].iter().copied().filter(|x| x.is_finite());
            if sum { x.reduce(|a, b| a + b) } else { x.next_back() }.unwrap_or(NAN)
        }).collect());
    }
    out.expiry = Some(out.fo.get("EXP_NEAR")?.iter().map(|x| if x.is_finite() { let d = *x as i64; format!("{:04}-{:02}-{:02}", d / 10000, d / 100 % 100, d % 100) } else { String::new() }).collect());
    out.expiry_sessions = Some(out.fo.get("SESS_NEAR")?.clone());
    Some(out)
}

/// One F&O column, or the engine's "needs contract data" (series.rs turns it into a Data needed answer).
fn col<'a>(b: &'a Bars, k: &str) -> Result<&'a Vec<f64>, String> {
    b.fo.get(k).filter(|v| v.len() == b.len()).ok_or_else(|| "needs contract data".to_string())
}
fn ratio(a: &[f64], b: &[f64], scale: f64) -> Vec<f64> { a.iter().zip(b).map(|(x, y)| if *y > 0. { scale * x / y } else { NAN }).collect() }

fn open_interest(b: &Bars, _: &Params) -> Output { Ok(vec![col(b, "FUT_OI_TOTAL")?.clone(), col(b, "FUT_NEAR_OI")?.clone(), col(b, "FUT_NEXT_OI")?.clone()]) }
fn pcr(b: &Bars, _: &Params) -> Output {
    Ok(vec![ratio(col(b, "PUT_OI")?, col(b, "CALL_OI")?, 1.), ratio(col(b, "PUT_VOL")?, col(b, "CALL_VOL")?, 1.)])
}
fn rollover(b: &Bars, _: &Params) -> Output {
    let (near, total) = (col(b, "FUT_NEAR_OI")?, col(b, "FUT_OI_TOTAL")?);
    Ok(vec![near.iter().zip(total).map(|(n, t)| if *t > 0. { 100. * (t - n) / t } else { NAN }).collect()])
}
fn basis(b: &Bars, _: &Params) -> Output {
    let f = col(b, "FUT_NEAR_CLOSE")?;
    Ok(vec![f.iter().zip(&b.close).map(|(f, c)| f - c).collect(), f.clone()])
}
fn premium(b: &Bars, _: &Params) -> Output {
    Ok(vec![col(b, "FUT_NEAR_CLOSE")?.iter().zip(&b.close).map(|(f, c)| if *c > 0. { 100. * (f - c) / c } else { NAN }).collect()])
}
fn index_price(b: &Bars, _: &Params) -> Output { col(b, "FUT_NEAR_CLOSE")?; Ok(vec![b.close.clone()]) }
fn contract_high_low(b: &Bars, _: &Params) -> Output { Ok(vec![col(b, "CONTRACT_HIGH")?.clone(), col(b, "CONTRACT_LOW")?.clone()]) }
fn implied_volatility(b: &Bars, _: &Params) -> Output { Ok(vec![col(b, "ATM_IV")?.clone()]) }

/// The finite IVs of the `len` bars before i (today excluded), or None when fewer than half of them have a value.
fn window(iv: &[f64], i: usize, len: usize) -> Option<Vec<f64>> {
    if i < len { return None; }
    let w: Vec<f64> = iv[i - len..i].iter().copied().filter(|x| x.is_finite()).collect();
    (w.len() * 2 >= len).then_some(w)
}
fn iv_rank(b: &Bars, prm: &Params) -> Output {
    let (iv, len) = (col(b, "ATM_IV")?, n(prm, "length"));
    Ok(vec![(0..b.len()).map(|i| match (iv[i].is_finite(), window(iv, i, len)) {
        (true, Some(w)) => {
            let (lo, hi) = w.iter().fold((iv[i], iv[i]), |(l, h), x| (l.min(*x), h.max(*x)));
            if hi > lo { 100. * (iv[i] - lo) / (hi - lo) } else { NAN }
        }
        _ => NAN,
    }).collect()])
}
fn iv_percentile(b: &Bars, prm: &Params) -> Output {
    let (iv, len) = (col(b, "ATM_IV")?, n(prm, "length"));
    Ok(vec![(0..b.len()).map(|i| match (iv[i].is_finite(), window(iv, i, len)) {
        (true, Some(w)) => 100. * w.iter().filter(|x| **x < iv[i]).count() as f64 / w.len() as f64,
        _ => NAN,
    }).collect()])
}
/// On Balance Open Interest: OBV's running sum with open interest in place of volume (close up: + OI, down: − OI).
fn on_balance_open_interest(b: &Bars, _: &Params) -> Output {
    let oi = col(b, "FUT_OI_TOTAL")?;
    let mut s = 0.;
    Ok(vec![(0..b.len()).map(|i| {
        if i == 0 || !oi[i].is_finite() { return if i == 0 && oi[0].is_finite() { 0. } else if oi[i].is_finite() { s } else { NAN }; }
        if b.close[i] > b.close[i - 1] { s += oi[i]; } else if b.close[i] < b.close[i - 1] { s -= oi[i]; }
        s
    }).collect()])
}
/// sum(close × OI, length) / sum(OI, length); NaN while any OI in the window is missing.
fn oiwap(b: &Bars, prm: &Params) -> Output {
    let (oi, len) = (col(b, "FUT_OI_TOTAL")?, n(prm, "length"));
    Ok(vec![(0..b.len()).map(|i| {
        if i + 1 < len { return NAN; }
        let r = i + 1 - len..=i;
        let (num, den) = r.fold((0., 0.), |(a, d), j| (a + b.close[j] * oi[j], d + oi[j]));
        if num.is_finite() && den > 0. { num / den } else { NAN }
    }).collect()])
}
/// Herrick Payoff Index (MetaStock): K' = C·V·(M − M₋₁)·(1 ± 2·|OI − OI₋₁| / max(OI, OI₋₁)), + when M > M₋₁ and − when
/// M < M₋₁; HPI = HPI₋₁ + (K' − HPI₋₁)·S. M = (high + low)/2 of the instrument, V = futures contracts traded, OI = futures
/// open interest (all expiries), C = multiplier, output ÷ 100,000 as MetaStock prints it.
fn herrick_payoff_index(b: &Bars, prm: &Params) -> Output {
    let (v, oi, c, s) = (col(b, "FUT_VOL_TOTAL")?, col(b, "FUT_OI_TOTAL")?, p(prm, "multiplier"), p(prm, "smoothing"));
    let m = b.hl2();
    let mut hpi: Option<f64> = None;
    Ok(vec![(0..b.len()).map(|i| {
        if i == 0 { return NAN; }
        let g = oi[i].max(oi[i - 1]);
        if ![v[i], oi[i], oi[i - 1]].iter().all(|x| x.is_finite()) || g <= 0. { return NAN; } // no F&O data that day: no value
        let dm = m[i] - m[i - 1];
        let k = c * v[i] * dm * (1. + dm.signum() * 2. * (oi[i] - oi[i - 1]).abs() / g);
        let h = hpi.map_or(k, |h| h + (k - h) * s);
        hpi = Some(h);
        h / 1e5
    }).collect()])
}

const LEN252: &[ParamSpec] = &[int("length", "Lookback (sessions)", 252., 20., 2000.)];
const LEN20: &[ParamSpec] = &[int("length", "Length", 20., 1., 2000.)];
const HPI: &[ParamSpec] = &[real("multiplier", "Value of a one-point move", 1., 0.0001, 1e6, 0.01), real("smoothing", "Smoothing factor", 0.1, 0.001, 1., 0.001)];
const fn def(id: &'static str, name: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement,
    definition: &'static str, first: &'static [usize], compute: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category: CAT, params, outputs, placement, needs: DERIV, definition, first, sparse: true, compute: Some(compute), note: "" }
}
pub const DEFS: &[IndicatorDef] = &[
    def("open_interest", "Open Interest", &[], &["oi", "near", "next"], Placement::Pane,
        "Open interest of the instrument's futures: all expiries summed, the nearest expiry and the next one (NSE F&O bhavcopy, as published)", &[0, 0, 0], open_interest),
    def("pcr", "Put-Call Ratio", &[], &["oi", "volume"], Placement::Pane,
        "Put open interest / call open interest, and put contracts traded / call contracts traded, all strikes and expiries (NSE F&O bhavcopy)", &[0, 0], pcr),
    def("rollover", "Rollover %", &[], &["rollover"], Placement::Pane,
        "100 × open interest of the futures beyond the nearest expiry / open interest of all expiries (NSE's rollover %: positions already in the next contracts)", &[0], rollover),
    def("basis", "Basis", &[], &["basis", "futures"], Placement::Pane, "Nearest-expiry futures close − the index or stock close (and that futures close)", &[0, 0], basis),
    def("premium", "Premium", &[], &["premium"], Placement::Pane, "100 × (nearest-expiry futures close − index or stock close) / that close", &[0], premium),
    def("index_price", "Index price", &[], &["index"], Placement::Price, "The close of the index or stock the futures settle to (the chart's own close); needs the F&O series", &[0], index_price),
    def("contract_high_low", "Contract High/Low", &[], &["high", "low"], Placement::Price,
        "Highest high and lowest low of the nearest-expiry futures contract since its first traded session (NSE F&O bhavcopy)", &[0, 0], contract_high_low),
    def("implied_volatility", "Implied Volatility", &[], &["iv"], Placement::Pane,
        "At-the-money implied volatility (% a year) of the nearest monthly options (the next expiry inside its last 3 sessions): average of the call and put Black-76 IVs at the traded strike nearest the same-expiry futures close, T = calendar days / 365, rate 0 (declared)", &[0], implied_volatility),
    def("iv_rank", "Implied Volatility Rank", LEN252, &["rank"], Placement::Pane,
        "100 × (IV − lowest IV) / (highest IV − lowest IV) over the previous `length` sessions and today; at least half of those sessions must have an IV", &[252], iv_rank),
    def("iv_percentile", "Implied Volatility Percentile", LEN252, &["percentile"], Placement::Pane,
        "100 × share of the previous `length` sessions with an IV below today's; at least half of them must have an IV", &[252], iv_percentile),
    def("herrick_payoff_index", "Herrick Payoff Index", HPI, &["hpi"], Placement::Pane,
        "MetaStock Herrick Payoff Index: K' = C·V·(M − M₋₁)·(1 ± 2·|ΔOI| / max(OI, OI₋₁)), sign of M − M₋₁; HPI = HPI₋₁ + (K' − HPI₋₁)·S, ÷ 100,000. M = (high + low)/2 of the index or stock, V and OI = its futures (all expiries) [declared: the instrument's own prices with its futures' volume and OI]", &[1], herrick_payoff_index),
    def("on_balance_open_interest", "On Balance Open Interest", &[], &["oboi"], Placement::Pane,
        "Running sum of futures open interest (all expiries): + on an up close, − on a down close, unchanged otherwise (OBV with open interest)", &[0], on_balance_open_interest),
    def("oiwap", "Open Interest Weighted Average Price", LEN20, &["oiwap"], Placement::Price,
        "sum(close × futures open interest, length) / sum(futures open interest, length)", &[19], oiwap),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::catalogue::{get, run, Params};
    fn bars(n: usize) -> Bars {
        let mut b = Bars::default();
        for i in 0..n {
            let c = 100. + i as f64;
            b.date.push(format!("2024-01-{:02}", i + 1)); b.open.push(c); b.high.push(c + 1.); b.low.push(c - 1.); b.close.push(c); b.end.push(i);
        }
        b
    }
    fn with_fo(mut b: Bars) -> Bars {
        let n = b.len();
        let put = |b: &mut Bars, k: &str, v: Vec<f64>| { b.fo.insert(k.into(), v); };
        put(&mut b, "FUT_OI_TOTAL", (0..n).map(|i| 1000. + 10. * i as f64).collect());
        put(&mut b, "FUT_NEAR_OI", vec![600.; n]);
        put(&mut b, "FUT_NEXT_OI", vec![300.; n]);
        let fut = b.close.iter().map(|c| c + 2.).collect();
        put(&mut b, "FUT_NEAR_CLOSE", fut);
        put(&mut b, "PUT_OI", vec![150.; n]); put(&mut b, "CALL_OI", vec![100.; n]);
        put(&mut b, "PUT_VOL", vec![10.; n]); put(&mut b, "CALL_VOL", vec![0.; n]);
        put(&mut b, "FUT_VOL_TOTAL", vec![50.; n]);
        put(&mut b, "ATM_IV", (0..n).map(|i| if i == 3 { NAN } else { 10. + i as f64 }).collect());
        put(&mut b, "CONTRACT_HIGH", vec![200.; n]); put(&mut b, "CONTRACT_LOW", vec![90.; n]);
        b.expiry = Some(vec!["2024-01-25".into(); n]); b.expiry_sessions = Some(vec![5.; n]);
        b
    }
    fn out(id: &str, b: &Bars, prm: &[(&str, f64)]) -> Vec<Vec<f64>> {
        let p: Params = prm.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        run(&get(id).unwrap(), b, &p).unwrap()
    }
    #[test] fn without_the_fo_series_every_id_needs_contract_data() {
        for d in DEFS { assert_eq!(run(d, &bars(30), &Params::new()).unwrap_err(), "needs contract data", "{}", d.id); }
    }
    #[test] fn file_rows_join_daily_and_weekly_bars_by_date() {
        let f = parse("Date,EXP_NEAR,SESS_NEAR,FUT_OI_TOTAL,PUT_VOL\n2024-01-01,20240125,18,10,1\n2024-01-02,20240125,17,20,2\n2024-01-04,20240125,15,,4\n2024-01-08,20240125,13,50,8\n").unwrap();
        let mut b = bars(8); // 1-8 January; 3, 5, 6 and 7 January have no F&O row
        let d = join(&b, &f).unwrap();
        assert_eq!((d.fo["FUT_OI_TOTAL"][1], d.fo["PUT_VOL"][3], d.expiry.as_ref().unwrap()[7].as_str()), (20., 4., "2024-01-25"));
        assert!(d.fo["FUT_OI_TOTAL"][2].is_nan() && d.fo["FUT_OI_TOTAL"][3].is_nan() && d.expiry.as_ref().unwrap()[2].is_empty());
        let w = join(&crate::lab::resample::resample(&b, crate::lab::resample::Tf::W), &f).unwrap();
        assert_eq!((w.fo["FUT_OI_TOTAL"].clone(), w.fo["PUT_VOL"].clone()), (vec![20., 50.], vec![7., 8.])); // last value; volumes summed
        for d in &mut b.date { *d = d.replace("2024", "2020"); }
        assert!(join(&b, &f).is_none());
        assert!(parse("Date,X\n2024-01-02,1\n2024-01-01,1\n").is_none());
    }
    #[test] fn values_on_a_small_series() {
        let b = with_fo(bars(30));
        assert_eq!(out("pcr", &b, &[])[0][0], 1.5);
        assert!(out("pcr", &b, &[])[1][0].is_nan()); // no calls traded: no ratio
        assert_eq!(out("rollover", &b, &[])[0][0], 40.); // (1000 − 600)/1000
        assert_eq!(out("basis", &b, &[])[0][5], 2.);
        assert!((out("premium", &b, &[])[0][0] - 2.).abs() < 1e-12);
        assert_eq!(out("oiwap", &b, &[("length", 1.)])[0][7], b.close[7]);
        // rising closes: + OI each day from day 1
        assert_eq!(out("on_balance_open_interest", &b, &[])[0][2], 1010. + 1020.);
        // IV rises every day (one gap on day 3): today is the highest of the previous 20, so rank and percentile are 100
        assert!(out("iv_rank", &b, &[("length", 20.)])[0][19].is_nan()); // fewer than 20 previous sessions
        let lb = |id: &str| out(id, &b, &[("length", 20.)])[0][25];
        assert_eq!((lb("iv_rank"), lb("iv_percentile")), (100., 100.));
        assert_eq!(out("contract_high_low", &b, &[])[1][0], 90.);
    }
    #[test] fn herrick_payoff_index_first_value_is_k() {
        let b = with_fo(bars(5));
        // day 1: M rises by 1, OI 1000 → 1010: K' = 1 × 50 × 1 × (1 + 2 × 10/1010)
        let k = 50. * (1. + 20. / 1010.);
        let h = out("herrick_payoff_index", &b, &[]);
        assert!((h[0][1] - k / 1e5).abs() < 1e-12 && h[0][0].is_nan());
        let k2 = 50. * (1. + 20. / 1020.);
        assert!((h[0][2] - (k + (k2 - k) * 0.1) / 1e5).abs() < 1e-12);
    }
}
