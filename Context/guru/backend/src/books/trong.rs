//! Anthony Trongone, "Trading In Restrictive Intraday Price Ranges", Technical Analysis of Stocks & Commodities V.24:10 (Oct 2006) pp.34-36
//! (research share Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008)/VOLUMES/V24/C10/190TRON.pdf). Book id `trong`.
//! The '120-60' system: eight consecutive 15-minute bars whose open-to-close difference is under 2 index points, buy at the close of the
//! eighth, sell after four more bars (one hour). Run here on real 1-minute bars aggregated to 15 minutes. Lane K4 (27 Nov 2026, Q424).
//! Independent reference: authors/code-1123/ref/trong_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "trong";
const ID: &str = "trong_120_60";

const NOTE: &str = "[Declared readings] Trongone '120-60' (pp.34-36, read in full). 15-minute bars from the session open; a bar is stagnant when |close - open| is under the limit (printed: 'less than 2 points', e-mini NASDAQ 100 near 1,700). After eight consecutive stagnant bars buy at the close of the eighth bar (printed); offset the long after four more bars (60 minutes of trading time; printed: an overnight position is counted in session time, 'offset your position at 9:00 am (3:45-4:15 pm = 30 minutes) + (8:30-9:00 am = 30 minutes)'). Long only. Four numbered unstated choices (R4 #400): (1) the run of stagnant bars is counted inside one session (it restarts every morning); (2) 'less than 2 points' (definitions) is read strictly, not 'within' (text); (3) one position at a time, and a run completed on the exit bar's close opens a new position at that same close; (4) a run that has triggered restarts from zero (a ninth stagnant bar does not trigger again until eight new ones). Declared adaptation (#340, not counted): the NQ point limit is scaled to 0.1176 percent of the bar's open (2 points at the 1,700 reference) and the ET session becomes the NSE session 09:15-15:30 IST on NIFTY 50 and NIFTYBANK 1-minute bars (25 bars a day). The clock times of the 09:15 open hold since 18 Oct 2010. Before that NSE opened at 09:55 (to 31 Dec 2009) and at 09:00 (4 Jan to 15 Oct 2010), and the bars start at that open (23 and 26 bars a day, the last of 09:55 days partial).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trongone 120-60: eight stagnant 15-minute bars, long for one hour", group: "Trongone · Restrictive Intraday Price Ranges", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"The '120-60' system offers a trading opportunity when there are eight consecutive 15-minute bars all within a $40 range (2.00 index points) ... Stagnant bar: A 15-minute bar in which the difference between the opening price of the bar and the closing price is less than 2 points ($40)\"",
            "E|\"Thereafter, you take a long position at the closing price of the eight consecutive bars\"",
            "X|\"You close your position after one hour of trading ... (that is, after four 15-minute bars) of trading\""],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("run", "Consecutive stagnant bars (printed 8)", 8., 3., 16., 1.), p("hold", "Bars held (printed 4)", 4., 1., 12., 1.),
              p("lim", "Stagnant limit, % of the bar's open (printed 2 points at the 1,700 reference = 0.1176%)", 0.1176, 0.05, 0.4, 0.005)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("trong_120_60", "Trongone 120-60", "eight stagnant 15-minute bars, long for one hour"))
}

const BAR: u16 = 15;

/// Entry at the close of minute `em`, exit (or mark) at the close of minute `xm`: registered for MAE/MFE (R4 #725).
fn at_closes(ticker: &str, t: Trade, em: u16, xm: u16) -> Trade {
    use crate::intraday_ep::Fill;
    crate::intraday::filled(ticker, t, (em, Fill::Close), (xm, Fill::Close))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nrun, hold, lim) = (g("run", 8.) as usize, g("hold", 4.) as usize, g("lim", 0.1176) / 100.);
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, usize, u16)> = None; // (entry, entry day index, bars held, entry minute)
    let mut last: Option<(usize, f64, u16)> = None;
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        let m0 = crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date); // grid from the session open (R4 #662)
        let mut cs: Vec<(f64, f64, u16)> = vec![]; // (open, close, minute of the close)
        let mut kk: Vec<u16> = vec![];
        for z in b.iter() {
            let q = z.m.saturating_sub(m0) / BAR;
            if kk.last() == Some(&q) { let n = cs.last_mut().unwrap(); (n.1, n.2) = (z.c, z.m); } else { kk.push(q); cs.push((z.o, z.c, z.m)); }
        }
        let mut run = 0usize;
        for &(o, c, m) in cs.iter() {
            if let Some((en, ej, held, em)) = pos.as_mut() {
                *held += 1;
                if *held == hold { let (en, ej, em) = (*en, *ej, *em); out.push(at_closes(&x.r[ej].ticker, Trade { dir: 1., legs: vec![Leg { i: ej, px: en, w: 1.0 }], exit_i: j, exit_px: c, reason: "one hour".into(), entry_kind: "close", signal_i: ej, open: false, exits: vec![] }, em, m)); pos = None; }
            }
            if (c - o).abs() < lim * o { run += 1; } else { run = 0; }
            if run == nrun { run = 0; if pos.is_none() { pos = Some((c, j, 0, m)); } }
        }
        last = cs.last().map(|v| (j, v.1, v.2));
    }
    if let (Some((en, ej, _, em)), Some((lj, lc, lm))) = (pos, last) {
        out.push(at_closes(&x.r[ej].ticker, Trade { dir: 1., legs: vec![Leg { i: ej, px: en, w: 1.0 }], exit_i: lj, exit_px: lc, reason: "open".into(), entry_kind: "close", signal_i: ej, open: true, exits: vec![] }, em, lm));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_one_hour_trade_registers_the_minutes_of_its_two_closes() {
        let _s = crate::intraday::fill_scope();
        let t = Trade { dir: 1., legs: vec![Leg { i: 3, px: 10.0, w: 1.0 }], exit_i: 3, exit_px: 11.0, reason: "one hour".into(), entry_kind: "close", signal_i: 3, open: false, exits: vec![] };
        let t = at_closes("T", t, 689, 749);
        assert_eq!(crate::intraday::fill_minutes("T", &t), Some((689, 749, true)));
    }
}
