//! Lane K4 (19 Dec 2026, D080844; lead assignment 01:30): John Person, "Moving Average Formula and Strategy Guide" (2007, 16 pp.), the entire-range stop-and-reverse (pdf pp.4, 6, 7): "a buy signal as two or more entire ranges are
//! above the moving average line. Then a sell signal is generated when two or more time period's entire ranges are below the moving average value." Book id `jpma`. Daily bars on the Norgate soybean and corn contracts the booklet
//! charts (&ZS, &ZC) and, as a declared application (R4 #340/#381), on indices, ETFs and stocks. Independent reference authors/catalog-1214/k4/jpma_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "jpma";
pub const ID: &str = "jpma_two_range";
pub const POLICY_KIND: (&str, &[&str]) = ("index_etf_or_stock", &["index", "etf", "individual_stock"]);
pub const POLICY_BASIS: &str = "John Person, Moving Average Formula and Strategy Guide (2007) pp.4-7: the entire-range moving-average rule on daily soybean and corn charts; run on the Norgate soybean and corn contracts and, as a declared application (R4 #340/#381), on daily indices, index ETFs and stocks, UNVERIFIED";
pub const FUTURES_BASIS: &str = "John Person, Moving Average Formula and Strategy Guide (2007) pp.4-7 (Figure 1 daily soybeans, Figure 2 weekly corn; the booklet prints no results): run on the Norgate continuous soybean and corn contracts, daily bars, UNVERIFIED";

const NOTE: &str = "[Illustrated rule, no book results; 4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340/#381)] The booklet prints (pp.4, 6): 'Another method is if the entire range of the price components (O, H, L, C) are trading above or below the moving average. Another filter is if those factors are for more than one session', 'a buy signal as two or more entire ranges are above the moving average line. Then a sell signal is generated when two or more time period's entire ranges are below the moving average value', and the exit 'confirmed once prices closed below a moving average and the entire range for more than one time period'; it draws the signals on a daily soybean chart (Figure 1) and a weekly corn chart (Figure 2). Counted choices: (1) the average length, 20 days (the booklet suggests 5, 20 and 40; the simple average of the close is the engine-wide default); (2) the tie rule: a bar is entirely above (below) the average when its low is over (its high is under) that bar's own average value, an exact tie within 1e-9 is neither; (3) two consecutive such bars give the signal at the second bar's close, traded at the next open as a stop and reverse (a sell signal also closes a long, a buy signal a short; R4 #723 option side=1: long only), flat until the first signal; (4) the optional filter 'if the moving average is rising ... the trend is considered up' is not applied. Near-twin: jb624 MAC_BAR uses a channel of the averages of the highs and lows, not one average of the close. The booklet's weekly corn chart is run on daily bars. The 'stochastic hook' and MACD filters of pp.9 and 12 are separate methods, not coded. No book results.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Person moving average: two bars entirely above the 20-day average buy, two entirely below sell, stop and reverse", group: "Person · Moving Average Formula and Strategy Guide",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|a bar's whole range (O, H, L, C) above the 20-day simple average is a bullish bar, wholly below it a bearish one (p.4)",
            "E|two or more consecutive bullish bars give a buy signal, two or more bearish bars a sell signal, at the next open (p.6)",
            "X|stop and reverse: the opposite signal closes the trade and opens the other way (pp.4, 6)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Person entire-range moving average", "Person")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "ma", label: "Moving average length (the booklet suggests 5, 20 or 40)", def: 20., min: 5., max: 100., step: 5. }, ParamDef { key: "bars", label: "Consecutive entire-range bars for a signal (two or more)", def: 2., min: 1., max: 5., step: 1. }, ParamDef { key: "side", label: "0 = buy and sell, stop and reverse (reading); 1 = long only (a sell only closes)", def: 0., min: 0., max: 1., step: 1. }])
}

/// a > b only beyond rounding noise (an exact tie is neither above nor below)
fn gt(a: f64, b: f64) -> bool { a - b > 1e-9 * b.abs().max(1.0) }
fn sma(c: &[f64], i: usize, n: usize) -> f64 { if i + 1 < n { f64::NAN } else { c[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, nb) = (g("ma").round() as usize, g("bars").round() as usize);
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, price
    let (mut up_run, mut dn_run) = (0usize, 0usize);
    for k in from..to {
        let m = sma(&x.c, k, n);
        if m.is_finite() {
            up_run = if gt(x.l[k], m) { up_run + 1 } else { 0 };
            dn_run = if gt(m, x.h[k]) { dn_run + 1 } else { 0 };
        } else { up_run = 0; dn_run = 0; }
        let want = if up_run >= nb { 1.0 } else if dn_run >= nb { -1.0 } else { 0.0 };
        if want == 0.0 { continue; }
        let o = x.o[k + 1];
        match pos {
            Some((d, ei, ep)) if d != want => {
                out.push(crate::connors::Trade { signal_i: k, ..day_trade(d, ei, ep, k + 1, o, "opposite signal", "open", false) }); // decided on the close of k (#561)
                pos = Some((want, k + 1, o));
            }
            None => pos = Some((want, k + 1, o)),
            _ => {}
        }
    }
    if let Some((d, ei, ep)) = pos { out.push(day_trade(d, ei, ep, to, x.c[to], "open at the end of the data", "open", true)); }
    if p.get("side").copied().unwrap_or(0.) >= 0.5 { out.retain(|t| t.dir > 0.); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 360, (i / 28) % 12 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn two_bars_entirely_over_the_average_buy_at_the_next_open_and_two_entirely_under_reverse() {
        // flat 100, then bars entirely above (low 106 > the ~100.6 average), then a collapse entirely below
        let mut b: Vec<(f64, f64, f64, f64)> = (0..30).map(|_| (100.0, 100.5, 99.5, 100.0)).collect();
        b.push((107.0, 109.0, 106.0, 108.0)); // bar 30: entirely above (one bar: no signal yet)
        b.push((108.0, 111.0, 107.0, 110.0)); // bar 31: second bar -> buy at the open of 32
        b.push((110.0, 112.0, 109.0, 111.0)); // bar 32
        for _ in 0..4 { b.push((90.0, 91.0, 89.0, 90.0)); } // bars 33-36 entirely below (the second, bar 34, gives the signal, traded at the open of 35) the average (~103)
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, b.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2, "{t:?}");
        assert!(t[0].dir > 0.0 && t[0].legs[0].i == 32 && (t[0].legs[0].px - 110.0).abs() < 1e-9, "{:?}", t[0]);
        assert!(t[0].exit_i == 35 && (t[0].exit_px - 90.0).abs() < 1e-9, "the first long must close at the open after the second bar entirely under: {:?}", t[0]);
        assert!(t[1].dir < 0.0 && t[1].legs[0].i == 35, "{:?}", t[1]);
        assert_eq!(t[0].signal_i, 34, "an open exit carries the bar it was decided on (#561)");
        let flat = rows(&vec![(100.0, 100.5, 99.5, 100.0); 100]);
        let xf = Ctx::new(&flat, &flat, &[]);
        assert!(run(ID, &xf, 0, 99, &Params::new()).unwrap().is_empty());
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/jpma_ref.py.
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
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|ma=40", "ma=40"), ("|bars=3", "bars=3")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
