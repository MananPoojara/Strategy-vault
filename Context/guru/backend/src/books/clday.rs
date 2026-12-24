//! John Clayburg, "If At First You Don't Succeed" (Stocks & Commodities V20:3, Mar 2002, pp.38-42; research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V20/C03/046IF.pdf):
//! the short-side five-minute day system printed with its EasyLanguage. FastD(45) > 70; FastD(7) above 88 and then lower; sell stop at the lowest low of the last 10 bars; out at the end of the day.
//! Book id `clday`. Lane K1 (Q560, row A2950, 4 Dec 2026). Independent reference authors/conv-1123/K1/q560/clday_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, fill_px, session_open, Bar1, Level};

pub const BOOK: &str = "clday";
const ID: &str = "clday_fastd_short";

const NOTE: &str = "[Declared adaptation (R4 #340) + 2 card-specific unstated choices] The article prints its system rules: '1 FastD (a stochastic component) with a length of 45 must be greater than 70. 2 The FastD component of the system may only be satisfied on the day during which the trade will be entered. 3 FastD with a length of 7 must first be greater than 88 and then turn lower on the next bar. 4 When these conditions are true, we will sell the market at a specific support point ... the lowest low of the last 10 bars. 5 The system will be applied to a five-minute bar chart. 6 All positions will be exited at the end of the trading day.' The article develops only the sell side, for demonstration, and names no market in the rules; the EasyLanguage sets the condition false on the next-to-last bar of the day. Adaptation: run on the NSE indices from 1-minute data built into five-minute bars. Choices: (1) FastD = the 3-bar simple average of FastK = 100 (close - lowest low) / (highest high - lowest low) over the length (a flat range keeps the previous FastK); (2) the five-minute bars are counted from the session open and the stochastics and the 10-bar low run continuously over earlier days, while the two bars of rule 3 must fall on the same day. Once armed, the sell stop at the latest 10-bar low rests through the following bars up to the next-to-last bar; a stop fills at the level or at the minute's open if it gapped past; one trade a day, out at the last minute's close.";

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
    let mut a = 0;
    while a < bars.len() {
        let day = bars[a].day;
        let mut z = a;
        while z < bars.len() && bars[z].day == day { z += 1; }
        if day >= from {
            let mut armed = false;
            // orders rest in bars a+1 .. z-2: the condition is dropped on the next-to-last bar (index z-2), so no order reaches the last bar
            for k in a..z.saturating_sub(2) {
                if k > a && k >= look.max(ns + 2) && ds[k] > h1 && df[k - 1] > h2 && df[k] < df[k - 1] { armed = true; }
                if !armed || k + 1 < look { continue; }
                let level = Level { up: false, px: bars[k + 1 - look..=k].iter().map(|b| b.l).fold(f64::MAX, f64::min) };
                if let Some(m) = bars[k + 1].minutes.iter().find(|m| m.l <= level.px) {
                    let (px, end) = (fill_px(m, level), bars[z - 1].minutes[bars[z - 1].minutes.len() - 1].m);
                    out.push(crate::intraday::filled(&x.r[day].ticker, day_trade(-1.0, day, px, day, bars[z - 1].c, "closed at the end of the day", "stop", false), (m.m, crate::intraday_ep::Fill::level(m, px)), (end, crate::intraday_ep::Fill::Close)));
                    break;
                }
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
}
