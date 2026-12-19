//! Jeremy du Plessis, "The Definitive Guide to Point and Figure" (Harriman House 2005; catalogue row D016386; book id `dpfgp`), chapter 7 "Optimisation of Point and Figure Charts" (PDF pp.388-401; audit report
//! audit-reads/reports/D016386.md): log-scale 3-box reversal charts (box size in percent, Appendix C), entry on the first double-top buy, exit on the first double-bottom sell or a percentage trailing stop, 1.5% commission
//! on the price at entry and exit, prices dealt at the middle price of the period (p.394); Table 7-4 gives, for each S&P 100 stock, the optimised box size, close-only or high/low construction, and the stop (or the plain
//! double-bottom exit). Lane K5 (19 Dec 2026, TA category). Reference authors/conv-1214/K5/dpfgp/dpfgp_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dpfgp";
const ID: &str = "dpfgp_ch7_sp100";

/// Table 7-4 rows (PDF p.400) for the stocks that are the same company in the vault's current S&P 500 list since 1998: (symbol, box %, high/low chart, trailing stop %, 0 = double-bottom exit)
const TAB: &[(&str, f64, bool, f64)] = &[
    ("AEP", 1.9, true, 6.0), ("AES", 0.5, true, 8.5), ("AIG", 2.0, false, 14.0), ("ALL", 1.2, true, 9.5), ("AMGN", 1.9, false, 0.0), ("AXP", 1.6, false, 0.0), ("BA", 1.0, false, 9.5), ("BAC", 0.7, false, 9.0),
    ("BAX", 2.1, true, 10.0), ("BMY", 2.4, true, 15.0), ("C", 2.4, true, 14.5), ("CI", 2.1, false, 0.0), ("CL", 0.7, true, 15.0), ("CPB", 1.6, false, 0.0), ("CSCO", 2.5, false, 0.0), ("DIS", 2.5, false, 12.5),
    ("ETR", 1.9, true, 14.0), ("EXC", 0.6, false, 9.0), ("F", 2.2, true, 13.5), ("GD", 2.5, false, 14.0), ("GE", 1.3, true, 14.0), ("HAL", 0.8, false, 14.0), ("HD", 1.2, false, 12.5), ("HIG", 1.2, true, 9.0),
    ("HON", 2.3, true, 14.5), ("HPQ", 1.6, false, 14.0), ("IBM", 1.3, true, 6.5), ("INTC", 2.3, false, 10.0), ("IP", 1.5, true, 15.0), ("JNJ", 0.7, false, 15.0), ("JPM", 1.2, false, 12.5), ("KO", 2.3, false, 13.0),
    ("MCD", 2.5, true, 11.0), ("MDT", 2.5, false, 12.0), ("MMM", 0.9, true, 15.0), ("MO", 1.1, false, 0.0), ("MRK", 2.2, false, 15.0), ("MSFT", 0.8, false, 7.5), ("NSC", 0.9, true, 12.5), ("ORCL", 1.6, false, 0.0),
    ("PEP", 0.6, false, 12.0), ("PFE", 2.5, false, 7.5), ("PG", 1.3, true, 13.0), ("ROK", 0.7, true, 13.0), ("SLB", 1.5, true, 13.0), ("SO", 0.5, false, 12.5), ("TXN", 2.5, false, 0.0), ("USB", 0.7, false, 8.0),
    ("VZ", 2.4, true, 13.5), ("WFC", 1.0, false, 0.0), ("WMB", 1.3, false, 9.5), ("WMT", 1.1, true, 13.5), ("WY", 0.8, false, 14.5), ("XOM", 1.5, true, 9.5), ("XRX", 2.1, false, 0.0)];

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 4 counted unstated readings (#339/#400)] Printed (PDF pp.125-130, 150, 394-401, App. C): a log-scale point-and-figure chart with a 3-box reversal, the box a percentage of the price (the ladder is the logged start price plus multiples of ln(1 + box), the start being the first price of the series), built from the close only or from the daily high and low (the trend takes precedence over the reversal); buy on the first double-top buy signal (an X column exceeds the previous X column) and ignore later ones; sell on the first double-bottom sell, or, where Table 7-4 gives a stop, on a percentage trailing stop from the highest price reached, whichever comes first; 1.5% commission on the price at entry and exit; prices dealt are always the middle price of the period. Table 7-4 (optimised in 1998-2005 data on the S&P 100) gives each stock's box size, close-only or high/low chart and stop (or 'Double-bottom' for the plain exit): 55 of its rows, the stocks that are the same company in the vault's current S&P 500, are held in the card (stocks whose ticker now means another company, merged away or held under another symbol are left out; the table's own parameters, in-sample, are not re-optimised). The book prints the parameters and their averages (box 1.4%, 36% high/low) but no profit or trade count for the S&P 100, so nothing is compared. The book warns that the parameters cannot be expected to remain best for any length of time. Unstated: (1) the deal price is the middle of the day's high and low on the day of the signal; (2) the trailing stop is taken from the highest close since entry and tested on the close for a close-only chart, from the highest high and tested on the low for a high/low chart, from the day after the entry, and it is dealt at that day's middle price like the sell signal; (3) after an exit the next entry needs a fresh double-top buy (a column newly exceeding the previous X column), not the signal already standing; (4) a long open at the end of the data is marked at the last close, one unit, long only (the book also tests shorts, Tables 7-5/7-6, not coded). The ladder starts at the close of the first day of the run.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "du Plessis ch.7: log-scale 3-box P&F double-top buy, exit on the double-bottom sell or a trailing stop, per-stock box and stop from Table 7-4", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"3-box reversal charts only. Log scale charts only. Box size range from 0.5% to 5% ... Test using close only and the high/low construction methods.\" The box size, construction and stop per stock are Table 7-4 (PDF p.394, 400)",
            "E|\"Buy on first occurrence of a double-top buy signal. Ignore any subsequent double-top buys.\" (PDF p.394)",
            "X|\"Sell on first occurrence of a double-bottom sell\" or the percentage trailing stop where Table 7-4 gives one; \"1.5% commission on the price is applied on entry and exit. Prices dealt are always the middle price of the period.\" (PDF pp.394, 398-400)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dpfgp_ch7_sp100", "P&F log-scale double top buy, Table 7-4 parameters", "per-stock box size, chart type and stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "cost", label: "Commission per side, percent of price (printed 1.5)", def: 1.5, min: 0., max: 3., step: 0.5 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let sym = x.r[from].ticker.rsplit(':').next().unwrap_or("");
    let Some(&(_, box_pct, hl, stop)) = TAB.iter().find(|t| t.0 == sym) else { return Some(vec![]) };
    let cost = p.get("cost").copied().unwrap_or(1.5) / 100.;
    let (base, step) = (x.c[from].ln(), (1. + box_pct / 100.).ln());
    let bx = |v: f64| ((v.ln() - base) / step + 1e-9).floor() as i64;
    let mut cols: Vec<(bool, i64, i64)> = vec![(true, 0, 0)];
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, highest reference price
    let mut out: Vec<Trade> = Vec::new();
    let mk = |e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] };
    for i in from + 1..=to {
        let (hi, lo) = if hl { (x.h[i], x.l[i]) } else { (x.c[i], x.c[i]) };
        let (hb, lb) = (bx(hi), bx(lo));
        let mid = (x.h[i] + x.l[i]) / 2.;
        let n0 = cols.len();
        let (old_hi, old_lo) = (cols[n0 - 1].2, cols[n0 - 1].1);
        let mut created = false;
        let cur = &mut cols[n0 - 1];
        if cur.0 {
            if hb > cur.2 { cur.2 = hb; } else if lb <= cur.2 - 3 { let c = (false, lb, cur.2 - 1); cols.push(c); created = true; }
        } else if lb < cur.1 { cur.1 = lb; } else if hb >= cur.1 + 3 { let c = (true, cur.1 + 1, hb); cols.push(c); created = true; }
        let n = cols.len();
        let cur = cols[n - 1];
        let prev_same = (0..n - 1).rev().find(|&k| cols[k].0 == cur.0);
        let (mut buy, mut sell) = (false, false);
        if let Some(ps) = prev_same {
            buy = cur.0 && cur.2 > cols[ps].2 && (created || old_hi <= cols[ps].2);
            sell = !cur.0 && cur.1 < cols[ps].1 && (created || old_lo >= cols[ps].1);
        }
        if let Some((e, epx, peak)) = pos {
            let pk = peak.max(hi);
            pos = Some((e, epx, pk));
            if sell { out.push(mk(e, epx, i, mid * (1. - cost), "double bottom sell signal", false)); pos = None; }
            else if stop > 0. && lo <= pk * (1. - stop / 100.) { out.push(mk(e, epx, i, mid * (1. - cost), "trailing stop", false)); pos = None; }
        } else if buy { pos = Some((i, mid * (1. + cost), hi)); }
    }
    if let Some((e, epx, _)) = pos { out.push(mk(e, epx, to, x.c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_log_chart_buys_the_double_top_and_the_trailing_stop_sells() {
        // MSFT row: 0.8% box, close-only, 7.5% stop. Closes rise 1 box a day (x1.008), fall 3 boxes, rise past the old top (double top buy), then fall 8% (stop)
        let mut c = vec![100.0f64];
        let up = |v: f64| v * 1.008;
        for _ in 0..5 { c.push(up(*c.last().unwrap())); }
        for _ in 0..3 { c.push(*c.last().unwrap() / 1.008); } // O column of 3 boxes
        for _ in 0..5 { c.push(up(*c.last().unwrap())); }      // X column passing the old top: buy
        c.push(c.last().unwrap() * 0.92);                      // 8% fall: the 7.5% stop
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:MSFT".into(), date: format!("2000-01-{:02}", i + 3), open: *v, high: *v, low: *v, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.exit_i, t.legs[0].px, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
        assert_eq!(t[0].exit_i, c.len() - 1);
        assert!(t[0].legs[0].i > 8 && t[0].exit_px < t[0].legs[0].px); // the 8% fall is both a stop and a double bottom sell on the same day; the stop-only path is checked against the reference
        // a ticker outside Table 7-4 trades nothing
        let mut r2 = r.clone(); for q in &mut r2 { q.ticker = "basket:us_sp500:ZZZ".into(); }
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(run(ID, &x2, 0, r2.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
