//! Nicole Elliott, "Ichimoku Charts: An Introduction to Ichimoku Kinko Clouds" (Harriman House 2007), Ch.2 printed p.14.
//! Book id `elliottichi`. One rule: the 9/26-day moving-average crossover of the daily mid-price, always in the market.
//! Lane K1 (16 Dec 2026). Run on the instrument's own daily bars (declared application: the book shows the FTSE 100).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::{drop_first_state, target_trades};

pub const REVIEWED: &[&str] = &["elliottichi_tk"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] The book prints no results for this rule. (1) 'Moving average' is the simple average of the mid-price (high plus low divided by two, 'not adjusted for volume'). (2) The cross is read on a day's mid-price averages and filled at the next bar's open. (3) The first position is taken at the first cross after both averages exist; 'a position is held until these reverse' = stop and reverse, always long or short. (4) Equal averages keep the previous position.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "elliottichi_tk", name: "Ichimoku Tenkan-sen (9) over Kijun-sen (26) of the daily mid-price: long above, short below, stop and reverse", group: "Elliott Ichimoku Charts, Ch.2",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "elliottichi", rules: &[
            "F|\"Ichimoku charts ... 'mid-prices' are used. This method takes the average of the high and low price of the day (simply adding the high and low price and dividing by two)\" (p.14)",
            "F|\"two specific moving averages ... Tenkan-sen is a nine-day moving average, and Kijun-sen is a twenty six-day moving average\" (p.15)",
            "E|\"When the short term average is above the longer term one, the trend is to higher prices; when the short term average drops below the longer one, that is a sell signal.\" (p.14)",
            "X|\"A position is held until these reverse.\" (p.14)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "elliottichi_tk").then_some(("elliottichi_tk", "Ichimoku Tenkan/Kijun crossover (Elliott)", "9/26 mid-price"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "elliottichi_tk").then(|| vec![p("fast", "Tenkan-sen days (9)", 9., 2., 60., 1.), p("slow", "Kijun-sen days (26)", 26., 3., 120., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let (f, s) = (g("fast").round().max(1.) as usize, g("slow").round().max(2.) as usize);
    let mid: Vec<f64> = x.h.iter().zip(x.l.iter()).map(|(h, l)| (h + l) / 2.).collect();
    let sma = |n: usize, i: usize| -> f64 { if i + 1 < n { f64::NAN } else { mid[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } };
    let mut tgt = vec![0i8; x.r.len()];
    for i in 0..x.r.len() {
        let (a, b) = (sma(f, i), sma(s, i));
        tgt[i] = if !(a.is_finite() && b.is_finite()) { 0 } else if a > b { 1 } else if a < b { -1 } else if i > 0 { tgt[i - 1] } else { 0 };
    }
    if let Some(k) = tgt.iter().position(|&t| t != 0) { drop_first_state(&mut tgt, k); } // R4 #930: signals are the crossovers (p.14)
    Some(target_trades(x, &tgt, from, to, true, "Tenkan-sen crossed Kijun-sen"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn long_then_reverse() {
        // falling start (first known state, not a signal), then a rise and a fall
        let mut c: Vec<f64> = (0..60).map(|i| 200. - i as f64).collect();
        c.extend((0..60).map(|i| 140. + i as f64));
        c.extend((0..60).map(|i| 200. - 2. * i as f64));
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + i / 20, 1 + i % 20), open: v, high: v + 1., low: v - 1., close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("elliottichi_tk", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2);
        assert_eq!(t[0].dir, 1.);
        assert_eq!(t[1].dir, -1.);
        assert_eq!(t[0].exit_i, t[1].legs[0].i);
    }
    #[test]
    fn matches_independent_reference() {
        // authors/titles-1030/K1w/k1_ichi_ref.py (written from the book text, not from this module); R4 #930: its first trade, taken from the first known state, is removed
        let txt = include_str!("../../testdata/elliottichi_ref.txt");
        let (mut r, mut want) = (vec![], vec![]);
        for l in txt.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f[0] == "B" {
                let v: Vec<f64> = f[1..].iter().map(|s| s.parse().unwrap()).collect();
                let i = r.len();
                r.push(Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 360, 1 + (i % 360) / 30, 1 + i % 30), open: v[0], high: v[1], low: v[2], close: v[3], volume: None });
            } else { want.push((f[1].parse::<f64>().unwrap(), f[2].parse::<usize>().unwrap(), f[3].parse::<f64>().unwrap(), f[4].parse::<usize>().unwrap(), f[5].parse::<f64>().unwrap(), f[6] == "1")); }
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run("elliottichi_tk", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), want.len());
        assert!(want.len() > 5);
        for (a, w) in t.iter().zip(&want) {
            assert_eq!((a.dir, a.legs[0].i, a.exit_i, a.open), (w.0, w.1, w.3, w.5));
            assert!((a.legs[0].px - w.2).abs() < 1e-9 && (a.exit_px - w.4).abs() < 1e-9, "{:?} vs {:?}", (a.legs[0].px, a.exit_px), w);
        }
    }
}

// Instrument admission: Elliott, Ichimoku Charts (lane K1, 16 Dec 2026). A declared application on actual indices, ETFs and stocks.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "elliottichi" && crate::books::elliottichi::reviewed(def.id),
    label: "A moving-average crossover on the daily mid-price printed with no results; ETFs, US/India indices and stocks are a declared application.",
    basis: "Nicole Elliott, Ichimoku Charts, Ch.2 printed pp.14-15",
};
