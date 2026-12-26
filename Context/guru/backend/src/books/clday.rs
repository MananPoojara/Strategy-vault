//! John Clayburg, "If At First You Don't Succeed" (Stocks & Commodities V20:3, Mar 2002, pp.38-42; research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V20/C03/046IF.pdf):
//! the short-side five-minute day system printed with its EasyLanguage. FastD(45) > 70; FastD(7) above 88 and then lower; sell stop at the lowest low of the last 10 bars; out at the end of the day.
//! Book id `clday`. Lane K1 (Q560, row A2950, 4 Dec 2026). Independent reference authors/conv-1123/K1/q560/clday_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, fill_px, session_open, Bar1, Level};

pub const BOOK: &str = "clday";
const ID: &str = "clday_fastd_short";

const NOTE: &str = "[Declared adaptation (R4 #340) + 2 card-specific unstated choices] The article prints its system rules: '1 FastD (a stochastic component) with a length of 45 must be greater than 70. 2 The FastD component of the system may only be satisfied on the day during which the trade will be entered. 3 FastD with a length of 7 must first be greater than 88 and then turn lower on the next bar. 4 When these conditions are true, we will sell the market at a specific support point ... the lowest low of the last 10 bars. 5 The system will be applied to a five-minute bar chart. 6 All positions will be exited at the end of the trading day.' The article develops only the sell side, for demonstration, and names no market in the rules; the EasyLanguage sets the condition false on the next-to-last bar of the day, after that bar's order line, so the next-to-last bar's order rests on the last bar; a condition first true on the last bar gives no order: rule 2 keeps it on the day of the trade, and the article says a Monday signal could not trigger a trade on Tuesday morning (the listing itself would carry it over; R4 #953). Adaptation: run on the NSE indices from 1-minute data built into five-minute bars. Choices: (1) FastD = the 3-bar simple average of FastK = 100 (close - lowest low) / (highest high - lowest low) over the length (a flat range keeps the previous FastK); (2) the five-minute bars are counted from the session open and the stochastics and the 10-bar low run continuously over earlier days, while the two bars of rule 3 must fall on the same day. Once armed, the sell stop at the latest 10-bar low rests through the following bars up to the next-to-last bar; a stop fills at the level or at the minute's open if it gapped past; one trade a day, out at the last minute's close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Clayburg five-minute stochastic short: FastD(45) > 70 and FastD(7) turning down from above 88 arms a sell stop at the 10-bar low; out at day end", group: "Clayburg · If At First You Don't Succeed (S&C V20:3)", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"1 FastD (a stochastic component) with a length of 45 must be greater than 70.\" \"3 FastD with a length of 7 must first be greater than 88 and then turn lower on the next bar.\" \"5 The system will be applied to a five-minute bar chart.\"",
            "E|\"4 When these conditions are true, we will sell the market at a specific support point. For our purposes, we will define the support point as the lowest low of the last 10 bars.\"",
            "X|\"6 All positions will be exited at the end of the trading day.\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("clday_fastd_short", "Clayburg five-minute stochastic short", "stochastic arming with a support-break stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("slow", "Length of the filter FastD (printed 45)", 45., 20., 90., 1.), p("fast", "Length of the trigger FastD (printed 7)", 7., 3., 20., 1.), p("hi1", "Filter FastD must be above (printed 70)", 70., 50., 90., 1.), p("hi2", "Trigger FastD must be above, then turn down (printed 88)", 88., 70., 97., 1.), p("look", "Bars of the lowest low for the sell stop (printed 10)", 10., 3., 30., 1.)])
}

struct B5 { day: usize, h: f64, l: f64, c: f64, minutes: Vec<Bar1> }

fn fastd(bars: &[B5], n: usize) -> Vec<f64> {
    let mut k = vec![f64::NAN; bars.len()];
    for t in n - 1..bars.len() {
        let w = &bars[t + 1 - n..=t];
        let hh = w.iter().map(|b| b.h).fold(f64::MIN, f64::max);
        let ll = w.iter().map(|b| b.l).fold(f64::MAX, f64::min);
        k[t] = if hh > ll { 100.0 * (bars[t].c - ll) / (hh - ll) } else if t > 0 && k[t - 1].is_finite() { k[t - 1] } else { 0.0 };
    }
    (0..bars.len()).map(|t| if t >= 2 { (k[t] + k[t - 1] + k[t - 2]) / 3.0 } else { f64::NAN }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (ns, nf, h1, h2, look) = (g("slow", 45.).round() as usize, g("fast", 7.).round() as usize, g("hi1", 70.), g("hi2", 88.), g("look", 10.).round() as usize);
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut bars: Vec<B5> = Vec::new();
    for i in 0..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let mut slot = u16::MAX;
        for m in min.iter().filter(|b| b.m >= open) {
            let s = (m.m - open) / 5;
            if s != slot { slot = s; bars.push(B5 { day: i, h: m.h, l: m.l, c: m.c, minutes: vec![*m] }); }
            else { let b = bars.last_mut().unwrap(); b.h = b.h.max(m.h); b.l = b.l.min(m.l); b.c = m.c; b.minutes.push(*m); }
        }
    }
    if bars.len() <= ns.max(nf) + 3 { return Some(vec![]); }
    let (ds, df) = (fastd(&bars, ns), fastd(&bars, nf));
    let mut out = Vec::new();
    // the listing's Condition1: set at a bar's close, its sell stop rests on the next bar, cleared after the next-to-last bar's order.
    // Printed rule 2 (p.38): it holds only on the day of the trade, so nothing set on the last bar reaches the next day (R4 #953).
    let (mut done, mut a) = (usize::MAX, 0);
    while a < bars.len() {
        let day = bars[a].day;
        let mut z = a;
        while z < bars.len() && bars[z].day == day { z += 1; }
        let mut armed = false;
        for k in a..z {
            if k > a && k >= look.max(ns + 2) && ds[k] > h1 && df[k - 1] > h2 && df[k] < df[k - 1] { armed = true; }
            let order = armed && k + 1 >= look && k + 1 < z && bars[k + 1].day >= from && bars[k + 1].day != done;
            if k + 2 == z { armed = false; }
            if !order { continue; }
            let n = &bars[k + 1];
            let level = Level { up: false, px: bars[k + 1 - look..=k].iter().map(|b| b.l).fold(f64::MAX, f64::min) };
            if let Some(m) = n.minutes.iter().find(|m| m.l <= level.px) {
                let last = bars[k + 1..].iter().take_while(|b| b.day == n.day).last().unwrap();
                let (px, end) = (fill_px(m, level), last.minutes[last.minutes.len() - 1].m);
                out.push(crate::intraday::filled(&x.r[n.day].ticker, day_trade(-1.0, n.day, px, n.day, last.c, "closed at the end of the day", "stop", false), (m.m, crate::intraday_ep::Fill::level(m, px)), (end, crate::intraday_ep::Fill::Close)));
                done = n.day;
            }
        }
        a = z;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clday_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn clday_signal_of_the_last_bar_does_not_reach_the_next_day() {
        let dir = std::env::temp_dir().join(format!("clday{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // one minute per five-minute bar; FastD of length 1: four closes on the high, then one on the low, then the break
        let (up, turn, brk) = ("100,101,99,101", "101,102,99,99", "99,99,90,91");
        let trades = |name: &str, days: &[&[&str]]| {
            let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
            for (d, bars) in days.iter().enumerate() {
                let start = body.len();
                for (k, ohlc) in bars.iter().enumerate() { body.push_str(&format!("2020-01-0{},09:{},{ohlc}\n", d + 1, 30 + 5 * k)); }
                idx.push_str(&format!("2020-01-0{},{start},{}\n", d + 1, body.len() - start));
            }
            std::fs::write(dir.join(format!("{name}.m1.csv")), &body).unwrap();
            std::fs::write(dir.join(format!("{name}.m1idx.csv")), &idx).unwrap();
            let r: Vec<crate::Row> = (1..=2).map(|d| crate::Row { ticker: "T".into(), date: format!("2020-01-0{d}"), open: 100., high: 102., low: 90., close: 91., volume: None }).collect();
            let mut x = Ctx::new(&r, &r, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), name).unwrap())));
            run(ID, &x, 0, 1, &[("slow", 1.), ("fast", 1.), ("hi1", 0.), ("hi2", 50.), ("look", 3.)].map(|(k, v)| (k.to_string(), v)).into()).unwrap().len()
        };
        assert_eq!(trades("same", &[&[up, up, up, up, turn, brk], &[up]]), 1); // the next-to-last bar's order fills on the last bar
        assert_eq!(trades("next", &[&[up, up, up, up, turn], &[brk]]), 0);
    }
}
