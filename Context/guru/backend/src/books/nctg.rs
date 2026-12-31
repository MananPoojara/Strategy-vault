//! George Kleinman, "The New Commodity Trading Guide" (2009), Chapter 4 "The Voice from the Tomb (Super Seasonal #1)", pdf p.55-58 (D044736). Book id `nctg`.
//! Printed rule on wheat: Sell March wheat on January 10; Buy May wheat on February 22; Sell July wheat on May 10; Buy December wheat on July 1; Sell December wheat on
//! September 10; Buy March wheat on November 28. "I would buy or sell at the close of each date and risk 15 cents per bushel, or $750 per contract, to make 15 cents";
//! a Saturday date uses the Friday close, a Sunday date the Monday close. Run on the Norgate continuous wheat (futures::CARDS).
use super::k4x::{fut_bars_prices, Fb};
use crate::books::lg3k::tr;
use crate::connors::{claim as c, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "nctg";
pub const ID: &str = "nctg_vftt_wheat";
/// R4 #1323b: NIFTY / NIFTYBANK futures minutes, through the FUT1 re-open wrapper (fut1::REOPEN).
pub const NNM: &str = "nctg_nnm";
const DATES: [(u32, u32, f64); 6] = [(1, 10, -1.), (2, 22, 1.), (5, 10, -1.), (7, 1, 1.), (9, 10, -1.), (11, 28, 1.)];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Voice from the Tomb: wheat bought or sold at the close of six fixed dates, 15 cent stop and 15 cent target", group: "Chapter 4 · Super Seasonal #1", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: c("", "", "", "", "futures, wheat"),
        rules: &[
            "E|\"Sell March wheat on January 10; Buy May wheat on February 22; Sell July wheat on May 10; Buy December wheat on July 1; Sell December wheat on September 10; Buy March wheat on November 28\" (pdf p.56)",
            "E|\"I would buy or sell at the close of each date\"; \"If a date fell on a Saturday, I would take the trade on the Friday close; if the date fell on a Sunday, I would use the Monday close\" (pdf p.56)",
            "X|\"risk 15 cents per bushel, or $750 per contract, to make 15 cents, or $750 per contract\" (pdf p.56)"],
        notes: "This is the original version of the rule. The book's later \"one major modification\" (a signal due the day before the monthly crop report waits a day) is printed (pdf pp.50-51) but is not run, because the report dates are not held. Book: Kleinman's Voice from the Tomb wheat dates, traded with a 15 cent stop and 15 cent target; he reports 35 winners and 13 losers in 1999-2006 (eight years of real trading) and a bad 2007, from his own contracts and fills, so nothing is compared. Defaults are the printed dates and 15 cents (US$50 a point of wheat: 15 points = US$750). Declared choices (4): (1) the card runs on the continuous wheat contract instead of the named delivery months; (2) the stop and the target are checked from the bar after the entry, filled at their price or at the open when the bar gaps through them, the stop first when one bar reaches both; (3) a trade that reaches neither is closed at the close of the next date's bar, where the opposite trade opens (the book says nothing on how long to stay); (4) a date that is a holiday weekday uses the next trading day's close like the Sunday rule."
    }, StrategyDef { id: NNM, name: "Natural Number Method: stop entry at the next round number after a 180-bar weighted-average break, stop one number behind", group: "Chapter 6 · Day trading", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: c("", "", "", "", "futures, intraday"),
        rules: &[
            "F|A 180-period weighted moving average of bar closes; a bar closing beyond it is the setup, a trade beyond that bar's extreme confirms the trend (pp.99-110)",
            "E|After confirmation, a stop order at the next natural number; only trades in that direction until the opposite trend is confirmed (pp.99-110)",
            "X|Stop one natural number behind the entry, raised one number for every new number reached; positions are held overnight (pp.99-110)"],
        notes: "Declared application (R4 #1323): the book trades US commodity futures, whose intraday bars are not held, so the card runs on NIFTY 50 futures 1-minute prices only. Orders are walked minute by minute; inside one minute the stop is taken before a higher number. Choices, labelled: (1) 15-minute bars; (2) a natural number is every 100 index points; (3) after a stop-out the re-entry order follows the price down (up for shorts) one number at a time, as read from the corn example; (4) a setup or an untraded trend ends on a close back through the average. Round numbers are taken on the price of the contract traded that day; a level carried over a contract change keeps its distance in points. Order inside one minute cannot be known on 60 of 1201 trades (4.996%) at the default settings, just inside the 5% limit (#240). NIFTYBANK is held: 616 of 3083 trades (20.0%). Bars over 15 minutes and numbers under 100 points are not offered, since the unknown share goes over 5%. Gold and silver are not run. No result of the book is compared." }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("nctg_vftt_wheat", "Voice from the Tomb (Kleinman)", "Six fixed wheat dates with a 15 cent stop and target")), NNM => Some(("nctg_nnm", "Natural Number Method (Kleinman)", "Weighted-average break, entry at the next round number")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == NNM { return Some(vec![ParamDef { key: "bar", label: "Bar length, minutes", def: 15., min: 5., max: 15., step: 5. }, ParamDef { key: "number", label: "Natural number, index points", def: 100., min: 100., max: 500., step: 25. }]); }
    (id == ID).then(|| vec![ParamDef { key: "cents", label: "Stop and target, cents per bushel (points)", def: 15., min: 5., max: 40., step: 5. }])
}


// R4 #1323b nctg_nnm: Kleinman's Natural Number Method (pp.99-110) on N-minute bars, orders walked on the 1-minute bars inside.
/// Natural number strictly above / below `p` for unit `u`.
// 1e-6: removing the roll offset leaves float dust that must not move a price off its round number
fn above(p: f64, u: f64) -> f64 { ((p / u + 1e-6).floor() + 1.) * u }
fn below(p: f64, u: f64) -> f64 { ((p / u - 1e-6).ceil() - 1.) * u }

fn nnm(fb: &Fb, from: usize, u: f64) -> Vec<Trade> {
    let n = fb.c.len();
    // linear weighted average of 180 closes
    let wma: Vec<f64> = (0..n).map(|i| if i < 179 { f64::NAN } else { fb.c[i - 179..=i].iter().enumerate().map(|(k, c)| (k + 1) as f64 * c).sum::<f64>() / (180. * 181. / 2.) }).collect();
    let (mut out, mut trend, mut traded) = (vec![], 0.0f64, false);
    // unconfirmed setup: (side, the setup bar's extreme); working entry level of the trend
    let (mut setup, mut lvl): (Option<(f64, f64)>, f64) = (None, f64::NAN);
    // open position: (side, entry bar, entry price, stop)
    let mut pos: Option<(f64, usize, f64, f64)> = None;
    let trade = |p: (f64, usize, f64, f64), k: usize, px: f64, open: bool| fb.emit(crate::intraday::day_trade(p.0, fb.day[p.1], p.2, fb.day[k], px, if open { "open" } else { "stop" }, "stop", open), p.1, false, k, open);
    for k in 180..n {
        let side = if fb.c[k - 1] > wma[k - 1] { 1.0 } else if fb.c[k - 1] < wma[k - 1] { -1.0 } else { 0.0 };
        // natural numbers are round prices of the contract traded: the series is back-adjusted, adjusted = raw + the day's offset
        let sh = crate::fut1::minute_shift(&fb.date[k]);
        let above = |p: f64, u: f64| above(p - sh, u) + sh;
        let below = |p: f64, u: f64| below(p - sh, u) + sh;
        for m in &fb.m[k] {
            // the trailing stop first: within one minute the adverse extreme is taken to come first
            if let Some(p) = pos {
                let (d, stop) = (p.0, p.3);
                if d * (if d > 0. { m.l } else { m.h } - stop) <= 0. {
                    out.push(trade(p, k, if d > 0. { m.o.min(stop) } else { m.o.max(stop) }, false));
                    pos = None;
                    lvl = if d > 0. { above(stop, u) } else { below(stop, u) };
                }
            }
            if let Some((s, x)) = setup {
                if (s > 0. && m.h > x) || (s < 0. && m.l < x) {
                    (trend, traded, setup) = (s, false, None);
                    lvl = if s > 0. { above(x, u) } else { below(x, u) };
                }
            }
            if trend != 0. && pos.map_or(true, |p| p.0 != trend) && side == trend && fb.day[k] >= from {
                if traded { lvl = if trend > 0. { lvl.min(above(m.l, u) + u) } else { lvl.max(below(m.h, u) - u) }; }
                if (trend > 0. && m.h >= lvl) || (trend < 0. && m.l <= lvl) {
                    let px = if trend > 0. { m.o.max(lvl) } else { m.o.min(lvl) };
                    if let Some(p) = pos { out.push(trade(p, k, px, false)); }
                    let stop = if trend > 0. { below(px, u) } else { above(px, u) };
                    pos = Some((trend, k, px, stop));
                    traded = true;
                    if (trend > 0. && m.l <= stop) || (trend < 0. && m.h >= stop) {
                        out.push(trade(pos.take().unwrap(), k, stop, false));
                        lvl = if trend > 0. { above(stop, u) } else { below(stop, u) };
                    }
                }
            }
            // raise / lower the stop one number behind the furthest number reached
            if let Some(p) = pos.as_mut() {
                p.3 = if p.0 > 0. { p.3.max(((m.h - sh) / u + 1e-6).floor() * u - u + sh) } else { p.3.min(((m.l - sh) / u - 1e-6).ceil() * u + u + sh) };
            }
        }
        // the bar's close: a new setup, or the end of one
        let (c, w) = (fb.c[k], wma[k]);
        if let Some((s, _)) = setup { if s * (c - w) < 0. { setup = None; } }
        if trend != 0. && !traded && trend * (c - w) < 0. { trend = 0.; }
        if setup.is_none() {
            if c > w && trend <= 0. { setup = Some((1., fb.h[k])); }
            if c < w && trend >= 0. { setup = Some((-1., fb.l[k])); }
        }
    }
    if let Some(p) = pos { out.push(trade(p, n - 1, fb.c[n - 1], true)); }
    out
}

/// Signal bars: (bar index, direction), in date order.
fn signals(x: &Ctx) -> Vec<(usize, f64)> {
    let n = x.r.len();
    let (y0, y1): (i32, i32) = (x.r[0].date[..4].parse().unwrap_or(0), x.r[n - 1].date[..4].parse().unwrap_or(0));
    let mut out = vec![];
    for y in y0..=y1 {
        for &(m, d, dir) in &DATES {
            let t = format!("{y:04}-{m:02}-{d:02}");
            let wd = (crate::day_number(&t) + 3).rem_euclid(7); // Monday = 0
            let i = if wd == 5 { x.r.iter().rposition(|r| r.date.as_str() < t.as_str()) } else if wd == 6 { x.r.iter().position(|r| r.date.as_str() > t.as_str()) } else { x.r.iter().position(|r| r.date.as_str() >= t.as_str()) };
            if let Some(i) = i { if out.last().map_or(true, |&(j, _)| i > j) { out.push((i, dir)); } }
        }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from > to || to >= x.c.len() || x.c.is_empty() { return None; }
    if id == NNM {
        // only the futures minutes: never the cash-index or a US minute series
        if !crate::fut1::active() { return Some(vec![]); }
        let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(d);
        return Some(fut_bars_prices(x, from, to, g("bar", 15.) as u16).map_or(vec![], |fb| nnm(&fb, from, g("number", 100.))));
    }
    if id != ID { return None; }
    let w = p.get("cents").copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(15.);
    let sg = signals(x);
    let mut out = vec![];
    for (n, &(i, d)) in sg.iter().enumerate() {
        if i < from || i >= to { continue; }
        let e = x.c[i];
        let (stop, tgt) = (e - d * w, e + d * w);
        let last = sg.get(n + 1).map_or(to, |s| s.0.min(to));
        let mut done = false;
        for j in i + 1..=last {
            let (hit_s, hit_t) = if d > 0. { (x.l[j] <= stop, x.h[j] >= tgt) } else { (x.h[j] >= stop, x.l[j] <= tgt) };
            let hit_s = hit_s && !(d * (x.o[j] - tgt) >= 0.); // R4 #910
                if hit_s || hit_t {
                let (lvl, why) = if hit_s { (stop, "Stop") } else { (tgt, "Target") };
                let px = if hit_s { if d > 0. { x.o[j].min(lvl) } else { x.o[j].max(lvl) } } else if d > 0. { x.o[j].max(lvl) } else { x.o[j].min(lvl) };
                out.push(tr(d, i, e, j, px, why, "close", false));
                done = true;
                break;
            }
        }
        if !done {
            if last == to && sg.get(n + 1).map_or(true, |s| s.0 > to) { out.push(tr(d, i, e, to, x.c[to], "open", "close", true)); }
            else { out.push(tr(d, i, e, last, x.c[last], "Next date", "close", false)); }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "Wheat (Norgate &ZW)".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None } }
    /// 2022-01-10 is a Monday: sell at that close (500); 15 points up is the 515 stop, hit on 2022-01-12; the next signal (2022-02-22) is far off.
    #[test]
    fn sells_at_the_date_close_and_stops_at_fifteen_points() {
        let r = vec![bar("2022-01-07", 500., 505., 495., 500.), bar("2022-01-10", 500., 505., 495., 500.), bar("2022-01-11", 500., 510., 495., 505.), bar("2022-01-12", 505., 520., 500., 518.), bar("2022-01-13", 518., 520., 510., 515.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 1, 500., 3, 515.));
    }
    #[test]
    fn natural_numbers_ignore_float_dust() {
        let sh = 417.9_f64;
        for k in 100..600 {
            let p = k as f64 * 100. + sh;
            assert_eq!(super::below(p - sh, 100.), (k - 1) as f64 * 100.);
            assert_eq!(super::above(p - sh, 100.), (k + 1) as f64 * 100.);
        }
    }
}
