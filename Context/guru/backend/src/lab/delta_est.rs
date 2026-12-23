//! Estimated buying and selling volume, for daily bars of a ticker without a footprint file (trades at bid/ask).
//! Sessions in `<extra_data>/delta/<TICKER>__DELTA.csv` (library/orderflow/delta_from_minutes.py) use the near future's
//! 1-minute candles under TradingView's published Volume Delta rule; the file holds shares of the session's volume, which are
//! applied to the bar's own volume. Every other bar uses the daily candle: delta = EOD × volume × (close − open) ÷ (high − low).
//! Checked 2026-12-23 against 1-minute delta over ~855 sessions: the daily formula has the same direction on 83% of NIFTY and
//! BANKNIFTY days and 74–81% of RELIANCE, HDFCBANK and INFY days (90–99% on the strongest quarter).
use super::bars::Bars;
use super::fo;

/// The least-squares scale of the daily formula on 1-minute delta (NIFTY 0.160, BANKNIFTY 0.181, three stocks 0.143–0.158).
const EOD: f64 = 0.16;
/// Ids an estimate can serve. Everything that reads volume per price (imbalances, absorption, profiles, ...) needs real trades.
pub const IDS: &[&str] = &["volume_delta", "cvd", "up_down_volume", "delta_percent", "delta_divergence", "buy_sell_vwap", "exhaustion",
    "bid_ask_volume_ratio", "delta_min_max", "delta_since_high_low", "extreme_delta"];
/// The ones that need the order inside the session, which a footprint file does not have.
pub const PATH_IDS: &[&str] = &["delta_min_max", "delta_since_high_low"];

#[derive(Clone, Debug)]
pub struct Session { pub buy: f64, pub sell: f64, pub inside: Option<Inside> }
/// Only from 1-minute candles: the session's running delta and average prices.
#[derive(Clone, Debug)]
pub struct Inside { pub min: f64, pub max: f64, pub since_high: f64, pub since_low: f64, pub vwap: [f64; 3] }

pub fn attach(id: &str, b: &Bars) -> Result<Bars, String> {
    // `footprint_file` is set on daily ticker bars only
    if !IDS.contains(&id) { return Err(format!("needs order-flow data|{}", b.footprint_file)); }
    if b.footprint_file.is_empty() { return Err("needs daily bars".into()); }
    if !b.day_volume.iter().any(|v| *v > 0.) { return Err("needs volume".into()); }
    let mut out = b.clone();
    out.delta = Some(sessions(b, &b.day_volume, fo::ticker_file("delta", "DELTA", &b.fo_ticker).as_deref()));
    Ok(out)
}
fn sessions(b: &Bars, v: &[f64], file: Option<&fo::File>) -> Vec<Option<Session>> {
    let row = |i: usize, k: &str| file.and_then(|f| f.at(&b.date[i], k));
    (0..b.len()).map(|i| {
        let (o, h, l, c, v) = (b.open[i], b.high[i], b.low[i], b.close[i], v[i]);
        if !(v > 0.) { return None; }
        let Some(up) = row(i, "UP") else {
            let d = if h > l { EOD * (c - o) / (h - l) } else { 0. };
            return Some(Session { buy: v * (1. + d) / 2., sell: v * (1. - d) / 2., inside: None });
        };
        let x = |k: &str, by: f64| row(i, k).map_or(f64::NAN, |r| r * by);
        Some(Session { buy: v * up, sell: v * (1. - up), inside: Some(Inside { min: x("MIN", v), max: x("MAX", v), since_high: x("SINCE_HIGH", v),
            since_low: x("SINCE_LOW", v), vwap: [x("VWAP", c), x("BUY_VWAP", c), x("SELL_VWAP", c)] }) })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::catalogue::{get, run};

    fn bars() -> Bars {
        let rows: Vec<crate::Row> = [("2023-06-29", 100., 110., 90., 105., 1000.), ("2023-06-30", 100., 110., 90., 105., 1000.), ("2023-07-03", 100., 110., 90., 105., 400.), ("2023-07-04", 100., 100., 100., 100., 200.)]
            .iter().map(|r| crate::Row { ticker: "T".into(), date: r.0.into(), open: r.1, high: r.2, low: r.3, close: r.4, volume: Some(r.5) }).collect();
        let mut b = Bars::from_rows(&rows);
        b.footprint_file = "T__FOOTPRINT.csv".into();
        b
    }
    fn est() -> Bars {
        let b = bars();
        let f = fo::parse("Date,UP,MIN,MAX,SINCE_HIGH,SINCE_LOW,VWAP,BUY_VWAP,SELL_VWAP\n2023-06-30,0.4,-0.3,0.1,-0.25,0.05,1.01,1.02,1.0\n2023-07-03,0.75,0,0.5,0,0.5,1,1,\n").unwrap();
        let mut out = b.clone();
        out.delta = Some(sessions(&b, b.volume.as_ref().unwrap(), Some(&f)));
        out
    }
    fn go(id: &str, b: &Bars) -> Vec<Vec<f64>> { get(id).unwrap().compute.unwrap()(b, &crate::lab::catalogue::resolve_params(&get(id).unwrap(), &Default::default()).unwrap()).unwrap() }
    fn same(a: &[f64], b: &[f64]) { assert!(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x.is_nan() && y.is_nan()) || (x - y).abs() < 1e-9), "{a:?} vs {b:?}"); }
    const NA: f64 = f64::NAN;

    #[test] fn minute_sessions_use_the_file_and_other_bars_the_daily_candle() {
        let b = est();
        same(&go("volume_delta", &b)[0], &[40., -200., 200., 0.]); // 0.16 × 1000 × 5 ÷ 20; (0.4 − 0.6) × 1000; a one-price day has no direction
        same(&go("cvd", &b)[0], &[40., -160., 40., 40.]);
        same(&go("delta_percent", &b)[0], &[4., -20., 50., 0.]);
        let u = go("up_down_volume", &b);
        same(&u[0], &[520., 400., 300., 100.]); same(&u[1], &[-480., -600., -100., -100.]);
    }
    #[test] fn what_happens_inside_the_day_is_empty_on_daily_estimates() {
        let b = est();
        let m = go("delta_min_max", &b);
        same(&m[0], &[NA, -300., 0., NA]); same(&m[1], &[NA, 100., 200., NA]);
        let s = go("delta_since_high_low", &b);
        same(&s[0], &[NA, -250., 0., NA]); same(&s[1], &[NA, 50., 200., NA]);
        same(&go("delta_divergence", &b)[0], &[NA, 1., 0., NA]); // the daily formula takes its sign from the candle
        let w = go("buy_sell_vwap", &b);
        same(&w[0], &[NA, 106.05, 105., NA]); same(&w[2], &[NA, 105., NA, NA]);
    }
    #[test] fn estimates_never_serve_price_level_studies_or_other_timeframes() {
        let b = bars();
        for id in IDS { assert!(get(id).unwrap().name.ends_with("(estimated)"), "{id}"); assert!(run(&get(id).unwrap(), &b, &Default::default()).is_ok(), "{id}"); }
        for id in ["footprint_imbalance", "absorption", "trapped_traders", "unfinished_auction", "volume_profile"] {
            assert_eq!(run(&get(id).unwrap(), &b, &Default::default()).unwrap_err(), "needs order-flow data|T__FOOTPRINT.csv", "{id}");
        }
        assert!(run(&get("exhaustion").unwrap(), &b, &[("rule".to_string(), 1.)].into()).unwrap_err().starts_with("needs order-flow data"));
        let mut w = b.clone(); w.footprint_file.clear();
        assert_eq!(run(&get("cvd").unwrap(), &w, &Default::default()).unwrap_err(), "needs daily bars");
        assert!(matches!(crate::lab::series::catalogue_error(&get("cvd").unwrap(), "needs daily bars".into()), crate::lab::rules::LabError::NeedsData(m) if m.ends_with("daily (D) bars only")));
        let mut n = b.clone(); n.day_volume = vec![NA; 4];
        assert_eq!(run(&get("cvd").unwrap(), &n, &Default::default()).unwrap_err(), "needs volume");
        n = b.clone(); n.volume = None; n.day_volume[1] = NA; // one day without volume is blank, the rest still count
        same(&run(&get("cvd").unwrap(), &n, &Default::default()).unwrap()[0], &[40., NA, 56., 56.]);
    }
}
