//! Jay Kaeppel, "Stock timing to the discount rates" (Technical Analysis of Stocks & Commodities V.8:1, Jan 1990, p.31-32; research share Trading Knowledge I/
//! Stocks & Commodities DVD 11.26/VOLUMES/V08/C01/STOCTIM.PDF, text layer, read in full). Book id `kpdr`. Bullish signal: "11 previous cases when the Fed has cut
//! the discount rate, following one or more hikes"; bearish signal: "whenever the discount rate has been hiked three times in a row (known as the 'three steps
//! and a stumble' rule)". Exit (R4 #925): Figure 1's first hike after the buy; three hikes is the option p.hikes = 3. Lane K1 (23 Nov 2026, queue A807). Independent check authors/conv-1123/K1/kpdr_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kpdr";
pub const SERIES: &str = "RBI_REPO_RATE.ChangeBp";
/// Point 9 (R4 #921): the article's own rate, a level keyed by release date (#373); FRED DISCOUNT to 2002, DPCREDIT minus 1.5 points from 2003.
pub const US_SERIES: &str = "BOU_DISCOUNT";
pub const REVIEWED: &[&str] = &["kpdr_discount"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "The article uses the US Federal Reserve discount rate. Its Figure 1 (a picture, not in the text layer) prints ten S&P 500 round trips 1954-1987, +305.38 points in all: buy the first cut after a hike, sell the first hike after the buy. That is this card's default. The figure's prices are the index closes of its dates (the day of the rate change); this card fills later, at the close of the bar after the rate is known. The three-hikes-in-a-row signal (Figure 3, 12 cases 1919-1980, and 24 Feb 1989 as a 13th row without an outcome) is described as bearish with mixed results and is not an exit of the printed trades; p.hikes = 3 keeps it as an option. Figure 2 lists 11 cuts (1933-1984) with the S&P 500 higher 12 months later. The figure's short column is the change of the index while out, not a short trade. UNVERIFIED. On US indices the card reads the held discount rate (extra_data BOU_DISCOUNT: FRED DISCOUNT to 2002; from 2003 the primary credit rate less 1.5 points, so that the change of definition is not counted as a hike), each value from its publication day (R4 #373); S&P 500 and DJIA are the article's market, other US indices are our application. [Declared adaptation, R4 #340] On NIFTY 50 and NIFTY BANK it reads the RBI repo-rate change list (from 2003, extra_data RBI_REPO_RATE.ChangeBp, as as51_repo_rate): the RBI's policy rate, not a discount rate. [Declared readings, each an unstated detail] (1) The buy is read as: go long at the close of the bar AFTER the bar on which a cut is known, when the previous rate change was a hike (US: the publication day; India: the effective date, the announcement time not being in the data; AsOf event convention, R4 #372/#374); the sell ends the long at the next bar's close the same way; the 12 months are an evaluation window (p.hold > 0 adds an exit after that many trading bars as an option). (2) India: a change dated on a non-trading day gives no signal and is not counted; US: the publication is carried to the next trading bar. (3) Long or flat: no short trade.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "kpdr_discount", name: "Buy a rate cut that follows a hike, sell the next hike (discount rate on US indices, RBI repo rate on NSE indices, long/flat)",
        group: "Kaeppel discount-rate timing", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[SERIES, US_SERIES], book: "kpdr",
        rules: &[
            "F|\"One of the most useful interest rate measures is the Federal Reserve Board's (the Fed) discount rate\" (p.31); on NSE indices the RBI repo-rate changes instead",
            "E|\"there have been 11 previous cases when the Fed has cut the discount rate, following one or more hikes. In every case, the S&P 500 was higher 12 months later\" (Figure 2)",
            "X|Figure 1 \"Discount rate buy and sell signals\": each printed trade is sold at the first discount-rate hike after the buy (a table of 10 trades, 1954-1987)",
            "F|Option p.hikes = 3, not an exit of the printed trades: \"whenever the discount rate has been hiked three times in a row (known as the 'three steps and a stumble' rule), it was thought to be flashing a bearish signal for stock prices\" (Figure 3)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { "kpdr_discount" => Some(("kpdr_discount", "Kaeppel discount-rate timing", "cut after hike buys, next hike sells")), _ => None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "kpdr_discount" => Some(vec![p("hikes", "Hikes in a row that end the long (1 = Figure 1; 3 = three steps and a stumble)", 1., 1., 6., 1.),
            p("hold", "Option: also exit after N trading bars (0 = only the hike sell signal; article's evaluation window is 12 months = 252)", 0., 0., 504., 21.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
    let (nh, hold) = (g("hikes").round() as usize, g("hold").round() as usize);
    // A change per bar: India reads the RBI change list, the US the step in the discount-rate level.
    // R4 #933: the rate's own history before the first bar in front (`past` rows)
    let india = crate::books::tselhs::india(x);
    let Some((past, mut v)) = super::history(x, &[if india { SERIES } else { US_SERIES }]) else { return Some(vec![]) };
    let v = v.pop().unwrap_or_default();
    let bp = if india { v } else { (0..v.len()).map(|t| if t > 0 { v[t] - v[t - 1] } else { f64::NAN }).collect() };
    let c = &x.c;
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    let (mut last_hike, mut run_len) = (false, 0usize);
    // AsOf event convention (R4 #372/#374, as51_repo_rate precedent): the change is known from the first bar dated on or after its effective date; the announcement
    // time is not in the data, so the signal read on bar t is acted on at the close of the NEXT bar (t+1).
    let (mut buy, mut sell) = (false, false);
    for j in 0..=past + to {
        let (act_buy, act_sell) = (buy, sell);
        let v = bp.get(j).copied().unwrap_or(f64::NAN);
        buy = false; sell = false;
        if v.is_finite() && v != 0.0 {
            if v > 0.0 { run_len = if last_hike { run_len + 1 } else { 1 }; last_hike = true; sell = run_len >= nh; }
            else { buy = last_hike; last_hike = false; run_len = 0; }
        }
        let (buy_now, sell_now) = (act_buy, act_sell);
        if j <= past + from { continue; } // R4 #933 ADDENDUM 2: the signal of a bar before the window is not taken
        let t = j - past;
        if let Some((e, ep)) = cur {
            let why = if sell_now { Some(if nh <= 1 { "discount or repo rate hike" } else { "hikes in a row" }) } else if hold > 0 && t >= e + hold { Some("holding period over") } else { None };
            if let Some(w) = why {
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: w.into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
                cur = None;
            }
        } else if buy_now { cur = Some((t, c[t])); }
    }
    if let Some((e, ep)) = cur {
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn hike_then_cut_buys_and_next_hike_sells() {
        let r: Vec<Row> = (0..30).map(|i| Row { ticker: "NIFTY 50".into(), date: format!("2010-01-{:02}", i + 1), open: 100. + i as f64, high: 100. + i as f64, low: 100. + i as f64, close: 100. + i as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let mut bp = vec![f64::NAN; 30];
        bp[2] = 25.; bp[5] = -25.; bp[10] = 25.; bp[12] = 25.; bp[14] = 25.;
        let bp_steps = bp.clone();
        x.extra.insert(SERIES.into(), bp);
        let t = run("kpdr_discount", &x, 0, 29, &Params::default()).unwrap();
        assert!(run("kpdr_discount", &x, 6, 29, &Params::default()).unwrap().is_empty()); // R4 #933 ADDENDUM 2: the cut on bar 5 is before the window
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (6, 11)); // acted on the bar after the event
        let three = Params::from([("hikes".to_string(), 3.)]);
        assert_eq!(run("kpdr_discount", &x, 0, 29, &three).unwrap()[0].exit_i, 15);
        // US: the same moves as steps in the level
        let us: Vec<Row> = r.iter().cloned().map(|mut r| { r.ticker = "SPX".into(); r }).collect();
        let mut y = Ctx::new(&us, &us, &[]);
        let mut rate = 5.0;
        y.extra.insert(US_SERIES.into(), bp_steps.iter().map(|v| { if v.is_finite() { rate += v / 100.0; } rate }).collect());
        let u = run("kpdr_discount", &y, 0, 29, &Params::default()).unwrap();
        assert_eq!((u.len(), u[0].legs[0].i, u[0].exit_i), (1, 6, 11));
        assert!(run("kpdr_x", &x, 0, 29, &Params::default()).is_none());
    }
}
