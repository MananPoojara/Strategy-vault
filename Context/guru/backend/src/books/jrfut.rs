//! Lane K4 (18 Dec 2026, D001108): Joe Ross, "Futures-Trading: Positionsgeschaefte an den Futuresboersen" (German edition), Part 3 (the weekly oscillator, 3.4.2-3.4.4, pdf pp.147-155) and Part 4 (the daily oscillator
//! and the three-way test, 4.1.1-4.1.5, pdf pp.161-167). Book id `jrfut`. Daily bars on indices, ETFs and stocks (declared application, R4 #340). HELD: seven counted labelled choices (R4 #339, #484).
//! Independent reference authors/catalog-1214/k4/jrfut_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "jrfut";
pub const ID: &str = "jrfut_three_test";
pub const POLICY_KIND: (&str, &[&str]) = ("index_etf_or_stock", &["index", "etf", "individual_stock"]);
pub const POLICY_BASIS: &str = "Joe Ross, Futures-Trading (German edition) Part 4: the three-way test on futures daily charts; run on indices, index ETFs and stocks as a declared application (R4 #340), UNVERIFIED";

const NOTE: &str = "[HELD: 7 counted labelled choices (R4 #339, #484) + declared adaptation (R4 #340)] The book prints (Part 3-4): the weekly oscillator is the 10-week simple average of the closes minus the 20-week average, the difference smoothed by the sum of ten values divided by ten, recomputed every day with the last weekly bar made of the last 5 trading days; 'a section of the weekly oscillator moves up or down when its value has changed by 1 %'; the daily oscillator is the stochastic %D (5-day %K averaged over 3 days) on an absolute scale; the trade passes three tests: (1) the weekly section gives the direction (no trade when the market moves sideways), (2) the daily oscillator moves against it ('weekly section up but the daily oscillator falling: prepare a buy order'; if the daily oscillator is already oversold when the weekly signal comes, enter at once unless it is at the other extreme), (3) the buy stop is placed 'genau ueber dem Hoch des vorangegangenen Tages', the protective stop 'einen Tick unter dem Tief von gestern'; sells mirror. The stop goes to break-even 'as soon as possible' and then to the correction points. Counted choices: (1) the weekly closes are the closes 5, 10, 15 ... trading days back from today (the book's rolling last bar); (2) the 1 % section: the oscillator against its value 5 days earlier, up or down when it moved by at least 1 % of the earlier absolute value, otherwise sideways and no trade; (3) the daily oscillator is overbought at 80 and above, oversold at 20 and below (the book names no levels); (4) the setup is the weekly section up with %D falling or oversold and not overbought (sell: mirror); the refinement of 4.2.1 is not applied (the book calls it unnecessary for the basic method); (5) the order is placed for the next bar only, one tick above the signal bar's high (below its low), and the stop is one tick under the signal bar's low (above its high); (6) the break-even and the trail: after a close beyond the entry the stop moves to the entry price, then to one tick beyond the previous bar's extreme when that is better; (7) the stop only closes the trade: the book prints its initial stops as loss-limiting stops and also as reversal stops (Umkehrstopps) and leaves the choice to the trader, here the plain loss-limiting one. Not counted (R4 #404/#240): a bar that gaps through an order fills at its open; an entry bar that also reaches the stop is stopped out. HELD: more than four counted, so no result is shown.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ross three-way test: weekly oscillator section for direction, daily %D against it, buy stop over yesterday's high with the stop under yesterday's low", group: "Joe Ross · Futures-Trading",
        session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #339 / #484): seven counted labelled choices (the rolling weekly closes, the 1 % section test, the overbought and oversold levels, the setup reading, the one-bar order and stop, the break-even and trail, no reversal on the stop)"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|weekly oscillator (10-week minus 20-week average, smoothed by 10) section up by 1 percent; daily %D (5, 3) falling or oversold, not overbought (Part 3-4)",
            "E|buy stop one tick over yesterday's high for the next bar (sells mirror) (4.1.5)",
            "X|stop one tick under yesterday's low; break-even, then trail one tick beyond the previous bar (4.1.5)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Ross three-way test", "Joe Ross")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "ob", label: "Daily %D overbought level (the book names none)", def: 80., min: 60., max: 95., step: 5. }, ParamDef { key: "sect", label: "Weekly section change that counts, percent (printed 1)", def: 1., min: 0.5, max: 5., step: 0.5 }])
}

/// Weekly oscillator at day t: closes 5, 10, ... days back; SMA10 - SMA20, then the sum of ten such differences / 10. NaN until defined (t >= 140).
fn weekly_osc(c: &[f64], t: usize) -> f64 {
    if t < 140 { return f64::NAN; }
    let sma = |s: usize, n: usize| (0..n).map(|i| c[s - 5 * i]).sum::<f64>() / n as f64;
    (0..10).map(|j| { let s = t - 5 * j; sma(s, 10) - sma(s, 20) }).sum::<f64>() / 10.0
}
/// %D: 3-day average of the 5-day %K; NaN where the range is zero or the data is short.
fn pct_d(x: &Ctx) -> Vec<f64> {
    let m = x.c.len();
    let k: Vec<f64> = (0..m).map(|i| {
        if i < 4 { return f64::NAN; }
        let hh = x.h[i - 4..=i].iter().cloned().fold(f64::MIN, f64::max);
        let ll = x.l[i - 4..=i].iter().cloned().fold(f64::MAX, f64::min);
        if hh > ll { 100.0 * (x.c[i] - ll) / (hh - ll) } else { f64::NAN }
    }).collect();
    (0..m).map(|i| if i < 2 { f64::NAN } else { (k[i - 2] + k[i - 1] + k[i]) / 3.0 }).collect()
}

/// +1 buy, -1 sell, 0 none, decided at the close of bar t.
fn signal(d: &[f64], w: &[f64], t: usize, ob: f64, sect: f64) -> i32 {
    if t < 145 || !w[t].is_finite() || !w[t - 5].is_finite() || !d[t].is_finite() || !d[t - 1].is_finite() { return 0; }
    let ch = (w[t] - w[t - 5]) / w[t - 5].abs();
    let os = 100.0 - ob;
    let dir = if w[t - 5] == 0.0 { 0 } else if ch >= sect / 100.0 { 1 } else if ch <= -sect / 100.0 { -1 } else { 0 };
    if dir > 0 && (d[t] < d[t - 1] || d[t] <= os) && d[t] < ob { return 1; }
    if dir < 0 && (d[t] > d[t - 1] || d[t] >= ob) && d[t] > os { return -1; }
    0
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (ob, sect) = (g("ob"), g("sect"));
    let tick = x.market_tick();
    let d = pct_d(x);
    let w: Vec<f64> = (0..x.c.len()).map(|t| weekly_osc(&x.c, t)).collect();
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64, f64, bool)> = None; // dir, entry bar, price, stop, trailing armed
    let mut pend: Option<(i32, f64, f64)> = None; // dir, entry level, stop
    for k in from..=to {
        // entry order placed at the close of k-1 works during bar k
        if let Some((s, lvl, stop)) = pend.take() {
            if pos.is_none() {
                let hit = if s > 0 { x.h[k] >= lvl } else { x.l[k] <= lvl };
                if hit {
                    let ep = if s > 0 { x.o[k].max(lvl) } else { x.o[k].min(lvl) };
                    if (s > 0 && ep > stop) || (s < 0 && ep < stop) { pos = Some((s as f64, k, ep, stop, false)); }
                }
            }
        }
        if let Some((dd, ei, ep, stop, armed)) = pos {
            let hit = if dd > 0.0 { x.l[k] <= stop } else { x.h[k] >= stop };
            if hit {
                let px = if dd > 0.0 { x.o[k].min(stop) } else { x.o[k].max(stop) };
                out.push(day_trade(dd, ei, ep, k, px, "stop", "stop", false)); pos = None;
            } else {
                // break-even after a close beyond the entry, then trail one tick beyond the previous bar
                let beyond = if dd > 0.0 { x.c[k] > ep } else { x.c[k] < ep };
                let arm = armed || beyond;
                let mut ns = stop;
                if arm {
                    if dd > 0.0 { ns = ns.max(ep).max(x.l[k] - x.dollars(k, tick)); } else { ns = ns.min(ep).min(x.h[k] + x.dollars(k, tick)); }
                }
                pos = Some((dd, ei, ep, ns, arm));
            }
        }
        if k == to { break; }
        let s = signal(&d, &w, k, ob, sect);
        if s != 0 && pos.is_none() {
            let (lvl, stop) = if s > 0 { (x.h[k] + x.dollars(k, tick), x.l[k] - x.dollars(k, tick)) } else { (x.l[k] - x.dollars(k, tick), x.h[k] + x.dollars(k, tick)) };
            pend = Some((s, lvl, stop));
        }
    }
    if let Some((dd, ei, ep, _, _)) = pos { out.push(day_trade(dd, ei, ep, to, x.c[to], "open at the end of the data", "stop", true)); }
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
    fn the_weekly_oscillator_of_a_straight_rise_is_positive_and_a_flat_market_has_no_signal() {
        let c: Vec<f64> = (0..200).map(|i| 100.0 + i as f64).collect();
        // SMA10 - SMA20 of a line with slope 5 per weekly step is 5 * 5 = 25 (10 weeks back on average vs 5), constant, so its smoothing is 25
        assert!((weekly_osc(&c, 190) - 25.0).abs() < 1e-9, "{}", weekly_osc(&c, 190));
        assert!(weekly_osc(&c, 100).is_nan());
        let b: Vec<(f64, f64, f64, f64)> = (0..300).map(|i| { let p = 100.0 + (i % 2) as f64; (p, p + 1.0, p - 1.0, p) }).collect();
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, 299, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn the_setup_needs_the_weekly_section_and_a_daily_oscillator_against_it() {
        let m = 200;
        let mut w = vec![f64::NAN; m];
        let mut d = vec![50.0; m];
        w[150] = 10.0; w[155] = 10.2; // +2 percent: section up
        d[155] = 40.0; d[154] = 45.0; // %D falling, between the levels
        assert_eq!(signal(&d, &w, 155, 80.0, 1.0), 1);
        d[155] = 50.0; d[154] = 45.0; // %D rising: no buy
        assert_eq!(signal(&d, &w, 155, 80.0, 1.0), 0);
        d[155] = 15.0; // oversold counts even when rising
        assert_eq!(signal(&d, &w, 155, 80.0, 1.0), 1);
        d[155] = 85.0; d[154] = 90.0; // falling but still overbought: the other extreme, no buy
        assert_eq!(signal(&d, &w, 155, 80.0, 1.0), 0);
        d[155] = 40.0; d[154] = 45.0; w[155] = 10.05; // +0.5 percent: sideways
        assert_eq!(signal(&d, &w, 155, 80.0, 1.0), 0);
        w[155] = 9.7; d[155] = 60.0; d[154] = 55.0; // section down, %D rising: sell
        assert_eq!(signal(&d, &w, 155, 80.0, 1.0), -1);
    }
    #[test]
    fn a_trending_market_with_pullbacks_makes_real_trades_that_obey_the_printed_orders() {
        // a deterministic noisy uptrend (linear congruential steps), long enough for the 140-day warm-up
        let (mut seed, mut c) = (12345u64, 100.0f64);
        let b: Vec<(f64, f64, f64, f64)> = (0..900).map(|_| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let st = ((seed >> 33) % 1000) as f64 / 1000.0 - 0.42; let o = c; c += 3.0 * st; (o, o.max(c) + 0.8, o.min(c) - 0.8, c) }).collect();
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 899, &Params::new()).unwrap();
        assert!(t.len() >= 3, "too few trades on a noisy uptrend: {}", t.len());
        let tick = x.market_tick();
        for tr in &t {
            let ei = tr.legs[0].i;
            let (h, l) = (x.h[ei - 1], x.l[ei - 1]);
            if tr.dir > 0.0 { assert!(tr.legs[0].px >= h + tick - 1e-9 && x.h[ei] >= h + tick - 1e-9, "buy stop not over yesterday's high: {tr:?}"); }
            else { assert!(tr.legs[0].px <= l - tick + 1e-9 && x.l[ei] <= l - tick + 1e-9, "sell stop not under yesterday's low: {tr:?}"); }

            if !tr.open && tr.reason == "stop" { assert!(x.l[tr.exit_i] - 1e-9 <= tr.exit_px && tr.exit_px <= x.h[tr.exit_i] + 1e-9, "a stop fill outside the exit bar's range: {tr:?}"); }
        }
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/jrfut_ref.py.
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
        let tick = x.market_tick();
        let mut s = format!("#tick\t{tick}\n");
        for (tag, kv) in [("", ""), ("|ob=70", "ob=70"), ("|sect=2", "sect=2")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
