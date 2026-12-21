//! Martin D. Weiss, "Crash Profits: Make Money When Stocks Sink and Soar" (Wiley 2003), "Crash Profits from Reverse Index Funds", printed pp.229-231 (pdf 239-241), Steps 1-8;
//! catalogue book D012708 (audit text authors/catalog-1214/text/D012708.txt lines 10060-10190). Book id `mwcp`. Lane K5 (21 Dec 2026, lead ruling R4 #518).
//! Independent reference authors/conv-1214/k5/mwcp/mwcp_ref.py. Rally mode (pp.68-69, sell half) is a discretionary note, not coded.
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::mkits::ema;
use super::rbtie::mk;
use crate::options::{week_of, ymd};

pub const REVIEWED: &[&str] = &["mwcp_ursa"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared adaptation (R4 #518)] The book trades the Rydex Ursa fund (RYURX, a daily -1x S&P 500 fund) and reads its own chart; the fund is not held, so it is built from the closes of the instrument the card runs on: u(t) = u(t-1) x (1 - (c(t)/c(t-1) - 1)), start 100 (a daily-reset -1x series, as kpss.rs treats the inverse funds), and each held day is one short day trade close to close. Rule (Steps 7-8, once each week): Q1 = Ursa above its 20-day simple average; Q2 = MACD(12,26) above its 9-day EMA ('MACD EMA (9)'); both yes and not holding: buy the Ursa; both no and holding: sell it all; one yes and one no: no action (hold, or stay out). [Unstated choices, 4, counted singly (R4 #339/#518)] (1) the Ursa series is synthetic from the instrument's closes, no fund fees or tracking error; (2) the weekly look is the last trading close of each calendar week, and the order is filled at the NEXT trading day's close (the book looks on a weekend and a mutual fund trades at the next net asset value, R4 #520); (3) EMAs are seeded with the simple average of their first values and the MACD EMA(9) starts once 9 MACD values exist, charting-site conventions are not stated; (4) a buy puts the whole account in the Ursa (the book says 'funds you can afford to risk', no size). Engine convention, not counted: a window starts flat. Not coded: the 'Rally mode' note (pp.68-69), a discretionary sell-half instruction. The book prints no result for this procedure.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mwcp_ursa", name: "Weiss Crash Profits: buy the inverse (Ursa) fund when it is above its 20-day average and MACD above its signal, sell when both are below, checked weekly",
        group: "Weiss Crash Profits", session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "mwcp", rules: &[
            "F|\"Moving Average = SMA and 20\"; \"Lower Indicator1 = MACD\"; \"MACD (12,26)\" and \"MACD EMA (9)\"; Rydex Ursa fund RYURX, daily (Steps 4-6, pp.229-230)",
            "E|\"If the answer to both questions is 'yes' and you have funds you can afford to risk for crash profits, buy the Rydex Ursa fund\"; the questions: \"is the Rydex Ursa (black line) above the 20-day moving average\" and \"is the 'MACD (12,26)' (blue line) above the 'MACD EMA (9)'\", asked \"once each week (preferably on a weekend)\" (Steps 7-8, p.231)",
            "X|\"If the answer to both questions is 'no' and you have shares in the Rydex Ursa fund, sell them all. If the answer to one of the questions is 'yes' and one is 'no,' do not take any action\" (Step 8, p.231)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "mwcp_ursa").then_some(("mwcp_ursa", "Weiss Crash Profits Ursa", "weekly SMA(20) and MACD(12,26,9) on a daily -1x fund"))
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

/// Held flag per bar: true if the synthetic Ursa is held from the close of bar i to the close of bar i+1 (decision at the last close of each week, effective from the next bar).
pub fn held_after(dates: &[u32], c: &[f64], from: usize) -> Vec<bool> {
    let n = c.len();
    let mut u = vec![100.0f64; n];
    for i in 1..n { u[i] = u[i - 1] * (2.0 - c[i] / c[i - 1]); }
    let avg = sma(&u, 20);
    let (e12, e26) = (ema(&u, 12), ema(&u, 26));
    let macd: Vec<f64> = e12.iter().zip(&e26).map(|(a, b)| a - b).collect();
    let sig = ema(&macd, 9);
    let (mut held, mut out) = (false, vec![false; n]);
    for i in 0..n {
        out[i] = held; // R4 #520: a week-end decision is filled at the next trading day's close (mutual-fund NAV), so it holds from bar i+1
        if i >= from && i + 1 < n && week_of(dates[i]) != week_of(dates[i + 1]) && avg[i].is_finite() && sig[i].is_finite() {
            let (q1, q2) = (u[i] > avg[i], macd[i] > sig[i]);
            if q1 && q2 { held = true } else if !q1 && !q2 { held = false }
        }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let dates: Vec<u32> = x.r.iter().map(|r| ymd(&r.date)).collect();
    let h = held_after(&dates, &x.c, from);
    // one short trade per held day (daily-reset inverse fund), close to close
    Some((from + 1..=to).filter(|&t| h[t - 1]).map(|t| mk(-1., t - 1, x.c[t - 1], "close", t, x.c[t], "daily-reset inverse fund day · close", false, t - 1)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_when_both_yes_sells_when_both_no_and_one_short_trade_per_held_day() {
        // the market falls 120 days (the Ursa rises) then rallies 180 days (the Ursa falls); weekdays from Mon 2020-01-06
        let c: Vec<f64> = (0..300).map(|i| if i < 120 { 200. - i as f64 * 0.6 } else { 128. + (i - 120) as f64 * 0.7 }).collect();
        let (mut y, mut m, mut d, mut wd) = (2020, 1, 6, 0);
        let mut rows = vec![];
        for &v in &c {
            rows.push(Row { ticker: "T".into(), date: format!("{y}-{m:02}-{d:02}"), open: v, high: v, low: v, close: v, volume: None });
            let dim = [31, if y % 4 == 0 { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1];
            let step = if wd == 4 { 3 } else { 1 };
            wd = (wd + 1) % 5; d += step;
            while d > dim { d -= dim; m += 1; if m > 12 { m = 1; y += 1; } if d <= [31, if y % 4 == 0 { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1] { break; } }
        }
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run("mwcp_ursa", &x, 0, rows.len() - 1, &Params::new()).unwrap();
        let dates: Vec<u32> = rows.iter().map(|r| ymd(&r.date)).collect();
        let h = held_after(&dates, &x.c, 0);
        assert!(!t.is_empty() && !h[30] && h[100], "bought during the fall");
        assert!(!h[299], "out after the rally");
        assert_eq!(t.len(), (0..299).filter(|&i| h[i]).count());
        for z in &t { assert!(z.dir < 0. && z.exit_i == z.legs[0].i + 1 && h[z.legs[0].i]); }
        // decisions only on the last bar of a week (a Friday here)
        for i in 1..299 { if h[i] != h[i - 1] { assert!(week_of(dates[i - 1]) != week_of(dates[i])); } }
        assert!(run("mwcp_x", &x, 0, 5, &Params::new()).is_none());
    }
}

// Instrument admission: Martin D. Weiss (Crash Profits) 2026-12-21 (lane K5, R4 #518).
// Admission only for the module REVIEWED lists. Runs on actual indices and ETFs, US and India (a declared adaptation: the Ursa series is derived from the instrument's closes).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "mwcp" && crate::books::mwcp::reviewed(def.id),
    label: "Martin Weiss applies this to the Rydex Ursa fund (an inverse S&P 500 fund); here the inverse fund is built from the daily closes of the instrument it runs on (-1x, reset daily, no fees), a declared adaptation. Indices and ETFs only, US and India (NIFTY 50); the book prints no result for it.",
    basis: "Martin D. Weiss, Crash Profits (2003), 'Crash Profits from Reverse Index Funds', pp.229-231, Steps 1-8 (20-day SMA and MACD(12,26) with its 9-day EMA on the Rydex Ursa fund, a weekly look)",
};
