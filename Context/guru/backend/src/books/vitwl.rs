//! Pascal Willain, 'Value in Time: Better Trading through Effective Volume' (Wiley 2008), ch.5 'Performance', the sample trading strategy (pdf pp.242, 251-262, 276) with the
//! next-open fill convention of ch.6 (pdf p.292). Book id `vitwl`. Lane K4 (catalogue-1214, D044231; lead audit 16 Dec 2026 found the rule). The book's own Effective Volume,
//! Active Boundaries and supply-model systems need 1-minute single-stock bars and share counts and are not coded. Independent reference authors/catalog-1214/k4/vitwl_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vitwl";
const ID: &str = "vitwl_sma9";
const RIDE: &str = "vitwl_ride"; // R4 #1044, lane K2; reference authors/k2-1044/ref.py
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "vitwl_sma9: the book's sample strategy runs on 159 unnamed US stocks, 2001-2006 (pdf p.240); here the same daily price rule runs on daily bars of actual stocks, one per run (US and NSE); indices and ETFs are a labelled application, and the checks used SPY, QQQ and eight US stocks of the held Norgate S&P 500 basket (R4 #340). vitwl_ride: a one-line price-trend tool (pdf p.333) with no printed result, run on daily bars.",
    basis: "Pascal Willain, Value in Time: vitwl_sma9 ch.5 pdf pp.242, 251-262 (check authors/catalog-1214/k4/vitwl_ref.py); vitwl_ride pdf p.333 (check authors/k2-1044/ref.py).",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf pp.242, 252, 258, 262): 'buying a stock whenever the price is higher than its nine-day average, and keeping it unless obliged to sell due to one of the tuning parameters'; 'as soon as we take our profit, the trading strategy will quickly indicate that the stock price is above the nine-day average and force us to buy'; the headline tuning parameters are a 20 percent profit target and a -10 percent stop loss (the author's own balance is -12.5 percent, p.258; a 30-day time limit variant, p.276); costs of 0.25 percent per side (p.248). The author calls it 'not a very good strategy' and 'not much different from a buy-and-hold strategy' (pp.248, 252): it is a vehicle for studying the exits. The book prints distributions and yearly expected returns of 159 stocks, not trade lists. Unstated: (1) the average is the 9-day simple average of closes and the card is long whenever it is flat and the close is above it (so it re-enters on the day after any exit); (2) the signal is read at the close and the fill is the next open, for the buy and for the sell ('evaluate the signals at the close, but use the next day's opening price', p.292); (3) the profit target and the stop are tested on each close against the entry fill price, so a gap through the stop fills at the next open beyond it (the book's RHT trade of 24-26 Oct 2006 lost 23.64 percent against a -10 percent stop, Table 5.3); (4) no time limit (Fig. 5.19 names only the target and the stop); the parameter 'limit' adds the 30-day variant. Costs are the engine's cost setting, not built in. Adaptation: one stock per run (US and NSE), instead of the book's 159-stock sample; indices and ETFs are a labelled application. This is the author's illustrative test vehicle, not his Effective Volume method.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Sample strategy: long above the 9-day average, 20 percent profit target and -10 percent stop", group: "Willain · Value in Time", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The sample strategy ... consists of buying a stock whenever the price is higher than its nine-day average, and keeping it unless obliged to sell due to one of the tuning parameters\" (pdf p.242); signals at the close, next day's opening price as the buying price (pdf p.292)",
            "X|profit target 20 percent and stop loss -10 percent (the sample strategy of Fig. 5.19, pdf p.262); \"as soon as we take our profit, the trading strategy will quickly indicate that the stock price is above the nine-day average and force us to buy\" (pdf p.252)"],
        notes: NOTE, claim: None },
    StrategyDef { id: RIDE, name: "Price riding between the 5-day and 10-day averages, out below the 20-day", group: "Willain · Value in Time", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Price must ride between the 5-day moving average and the 10-day moving average to be a good play\" (pdf p.333)",
            "X|\"the 10-day moving average is the first stop level in case of pullback. The 20-day moving average is the 'always' exit point\" (pdf p.333)"],
        notes: RIDE_NOTE, claim: None }]
}
const RIDE_NOTE: &str = "A one-line price-trend tool in the book (pdf p.333), with no printed result and no worked trades. Our labelled choices: (1) simple averages of closes; (2) uptrend means the 5-day average is above the 10-day; (3) enter when the close is below the 5-day and above the 10-day average, and not already below the exit average. Signals are read at the close and filled at the next open (p.292). The exit is a close below the 20-day average; the parameter 'stop10' exits on a close below the 10-day average instead (the book's first stop). Costs are the engine's cost setting.";

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some(("vitwl_sma9", "Sample strategy: 9-day average with target and stop", "20 / -10")),
    RIDE => Some(("vitwl_ride", "Price riding the 5- and 10-day averages", "5 / 10 / 20")),
    _ => None,
} }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == RIDE { return Some(vec![p("stop10", "Exit below the 10-day average instead of the 20-day (1 = yes)", 0., 0., 1., 1.)]); }
    if id != ID { return None; }
    Some(vec![p("sma", "Average length, days (printed nine)", 9., 2., 100., 1.), p("target", "Profit target, percent (printed 20)", 20., 1., 100., 1.),
        p("stop", "Stop loss, percent (printed 10; the author's balance 12.5)", 10., 1., 50., 0.5), p("limit", "Time limit, days (0 = none; the book's variant 30)", 0., 0., 250., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == RIDE { return Some(ride(x, from, to, p)); }
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (n, tg, sl, lim) = (g("sma", 9.).round().max(2.) as usize, g("target", 20.) / 100., g("stop", 10.) / 100., g("limit", 0.).round() as usize);
    let (o, c) = (&x.o, &x.c);
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, usize)> = None; // entry bar, entry fill, signal bar
    let mut sell: Option<&'static str> = None;
    let mut buy: Option<usize> = None;
    for t in from.max(n)..=to {
        if !(o[t].is_finite() && c[t].is_finite()) { continue; }
        if let Some(sg) = buy.take() { if pos.is_none() { pos = Some((t, o[t], sg)); } }
        if let Some(why) = sell.take() { if let Some((e, ep, sg)) = pos.take() {
            out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: o[t], reason: why.into(), entry_kind: "open", signal_i: sg, open: false, exits: vec![] }); } }
        if let Some((e, ep, _)) = pos {
            if c[t] >= ep * (1. + tg) { sell = Some("profit target"); }
            else if c[t] <= ep * (1. - sl) { sell = Some("stop loss"); }
            else if lim > 0 && t - e + 1 >= lim { sell = Some("time limit"); }
        } else if t < to && c[t] * n as f64 > c[t + 1 - n..=t].iter().sum::<f64>() + 1e-9 { buy = Some(t); } // a tie to rounding is not above
    }
    if let Some((e, ep, sg)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: sg, open: true, exits: vec![] }); }
    Some(out)
}

fn ride(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    if from >= to || to >= x.r.len() { return Vec::new(); }
    let out_n = if p.get("stop10").copied().unwrap_or(0.) >= 0.5 { 10 } else { 20 };
    let (o, c) = (&x.o, &x.c);
    let avg = |t: usize, n: usize| c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, usize)> = None; // entry bar, entry fill, signal bar
    let (mut sell, mut buy) = (false, None);
    let done = |(e, ep, sg): (usize, f64, usize), i: usize, px: f64, why: &str, open: bool|
        Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: sg, open, exits: vec![] };
    for t in from.max(19)..=to {
        if !(o[t].is_finite() && c[t].is_finite()) { continue; }
        if let Some(sg) = buy.take() { pos = Some((t, o[t], sg)); }
        if std::mem::take(&mut sell) { if let Some(q) = pos.take() { out.push(done(q, t, o[t], "close below the average", false)); } }
        if pos.is_some() { sell = c[t] < avg(t, out_n) - 1e-9; }
        else if t < to && c[t] < avg(t, 5) - 1e-9 && c[t] > avg(t, 10) + 1e-9 && c[t] >= avg(t, out_n) - 1e-9 { buy = Some(t); } // close between implies SMA5 > SMA10
    }
    if let Some(q) = pos { out.push(done(q, to, c[to], "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn run_bars(v: &[(f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.0.max(b.1), low: b.0.min(b.1), close: b.1, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn buys_the_next_open_above_the_average_and_sells_the_next_open_after_a_close_beyond_the_stop() {
        let mut v: Vec<(f64, f64)> = (0..9).map(|_| (100., 100.)).collect();
        v.push((100., 101.)); // close 101 > average 100.1 -> signal
        v.push((101.5, 102.)); // buy at 101.5
        v.push((102., 90.)); // close 90 <= 91.35: stop signal
        v.push((88., 89.)); // sell at the open 88
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (10, 12));
        assert!((t[0].legs[0].px - 101.5).abs() < 1e-9 && (t[0].exit_px - 88.).abs() < 1e-9);
    }
    #[test]
    fn a_close_at_the_profit_target_sells_the_next_open_and_the_stock_is_bought_again_while_above_the_average() {
        let mut v: Vec<(f64, f64)> = (0..9).map(|_| (100., 100.)).collect();
        v.push((100., 101.));
        v.push((101., 122.)); // buy 101; close 122 >= 121.2: target
        v.push((123., 124.)); // sell at 123; close 124 above the average: buy signal
        v.push((124.5, 125.)); // buy again at 124.5
        let t = run_bars(&v);
        assert_eq!(t.len(), 2);
        assert!((t[0].exit_px - 123.).abs() < 1e-9 && t[0].reason == "profit target");
        assert!(t[1].open && (t[1].legs[0].px - 124.5).abs() < 1e-9);
    }
    #[test]
    fn ride_buys_between_the_averages_and_sells_below_the_twenty_day() {
        let mut v: Vec<f64> = (0..20).map(|i| 100. + i as f64).collect();
        v.extend([117.2, 118., 90., 89.]); // close between SMA10 and SMA5, fill, close below SMA20, sell
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: c, high: c, low: c, close: c, volume: None }).collect();
        let t = run(RIDE, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &BTreeMap::new()).unwrap();
        assert_eq!((t.len(), t[0].signal_i, t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 20, 21, 23, 89.));
    }
    #[test]
    fn ride_does_not_buy_below_the_exit_average() {
        let mut v = vec![200.; 10];
        v.extend((0..10).map(|i| 100. + i as f64));
        v.extend([107.2, 108.]); // between SMA10 and SMA5 but below SMA20
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: c, high: c, low: c, close: c, volume: None }).collect();
        assert!(run(RIDE, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &BTreeMap::new()).unwrap().is_empty());
    }
    /// Dumps the card's trades on one ticker of us_data.csv (VITWL_CSV, VITWL_T, VITWL_DUMP) for authors/catalog-1214/k4/vitwl_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("VITWL_CSV"), std::env::var("VITWL_T"), std::env::var("VITWL_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
