//! Jeremy du Plessis, "The Definitive Guide to Point and Figure" (Harriman House 2005; catalogue row D016386; book id `dpfgp`), chapter 7 "Optimisation of Point and Figure Charts" (PDF pp.388-401; audit report
//! audit-reads/reports/D016386.md): log-scale 3-box reversal charts (box size in percent, Appendix C), entry on the first double-top buy, exit on the first double-bottom sell or a percentage trailing stop, 1.5% commission
//! on the price at entry and exit, prices dealt at the middle price of the period (p.394); Table 7-4 gives, for each S&P 100 stock, the optimised box size, close-only or high/low construction, and the stop (or the plain
//! double-bottom exit). Lane K5 (19 Dec 2026, TA category). Reference authors/conv-1214/K5/dpfgp/dpfgp_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dpfgp";
const ID: &str = "dpfgp_ch7_sp100";
const OBV: &str = "dpfgp_obv";

/// Table 7-4 rows (PDF p.400) for the stocks that are the same company in the vault's current S&P 500 list since 1998: (symbol, box %, high/low chart, trailing stop %, 0 = double-bottom exit)
const TAB: &[(&str, f64, bool, f64)] = &[
    ("AEP", 1.9, true, 6.0), ("AES", 0.5, true, 8.5), ("AIG", 2.0, false, 14.0), ("ALL", 1.2, true, 9.5), ("AMGN", 1.9, false, 0.0), ("AXP", 1.6, false, 0.0), ("BA", 1.0, false, 9.5), ("BAC", 0.7, false, 9.0),
    ("BAX", 2.1, true, 10.0), ("BMY", 2.4, true, 15.0), ("C", 2.4, true, 14.5), ("CI", 2.1, false, 0.0), ("CL", 0.7, true, 15.0), ("CPB", 1.6, false, 0.0), ("CSCO", 2.5, false, 0.0), ("DIS", 2.5, false, 12.5),
    ("ETR", 1.9, true, 14.0), ("EXC", 0.6, false, 9.0), ("F", 2.2, true, 13.5), ("GD", 2.5, false, 14.0), ("GE", 1.3, true, 14.0), ("HAL", 0.8, false, 14.0), ("HD", 1.2, false, 12.5), ("HIG", 1.2, true, 9.0),
    ("HON", 2.3, true, 14.5), ("HPQ", 1.6, false, 14.0), ("IBM", 1.3, true, 6.5), ("INTC", 2.3, false, 10.0), ("IP", 1.5, true, 15.0), ("JNJ", 0.7, false, 15.0), ("JPM", 1.2, false, 12.5), ("KO", 2.3, false, 13.0),
    ("MCD", 2.5, true, 11.0), ("MDT", 2.5, false, 12.0), ("MMM", 0.9, true, 15.0), ("MO", 1.1, false, 0.0), ("MRK", 2.2, false, 15.0), ("MSFT", 0.8, false, 7.5), ("NSC", 0.9, true, 12.5), ("ORCL", 1.6, false, 0.0),
    ("PEP", 0.6, false, 12.0), ("PFE", 2.5, false, 7.5), ("PG", 1.3, true, 13.0), ("ROK", 0.7, true, 13.0), ("SLB", 1.5, true, 13.0), ("SO", 0.5, false, 12.5), ("TXN", 2.5, false, 0.0), ("USB", 0.7, false, 8.0),
    ("VZ", 2.4, true, 13.5), ("WFC", 1.0, false, 0.0), ("WMB", 1.3, false, 9.5), ("WMT", 1.1, true, 13.5), ("WY", 0.8, false, 14.5), ("XOM", 1.5, true, 9.5), ("XRX", 2.1, false, 0.0)];

const NOTE: &str = "[Declared adaptation (R4 #340/#364); WITHHELD, five counted readings > 4 (R4 #484), no figures] Printed (PDF pp.125-130, 150, 394-401, App. C): a log-scale point-and-figure chart with a 3-box reversal, the box a percentage of the price (the ladder is the logged start price plus multiples of ln(1 + box)), built from the close only or from the daily high and low (the trend takes precedence over the reversal); buy on the first double-top buy signal (an X column exceeds the previous X column) and ignore later ones; sell on the first double-bottom sell, or, where Table 7-4 gives a stop, on a percentage trailing stop from the highest price reached, whichever comes first; 1.5% commission on the price at entry and exit; 'prices dealt are always the middle price of the period'. Table 7-4 (optimised on January 1998 to about 2005 S&P 100 data) gives each stock's box size, close-only or high/low chart and stop (or 'Double-bottom'); the card holds the 55 of its 96 rows that are the same company in the vault's current S&P 500 (2020-era data, survivorship #239; the table's own parameters, in-sample, are not re-optimised). The book prints the averages (box 1.4%, 36% high/low) but no profit or trade count for the S&P 100, so nothing is compared, and it warns the parameters cannot be expected to stay best. Five counted readings: (1) fills are real by default, not the printed middle price (which is the look-ahead of dealing at the signal day's middle): a close-only chart signals on the close and deals at the next open, a high/low chart deals in the bar at the box edge, buy at the larger of the open and the edge, sell at the smaller (parameter mid = 1 gives the printed middle price of the signal day, labelled); (2) the trailing stop is taken from the highest close (close-only) or high (high/low) through the previous bar, so a bar cannot raise the peak and hit it, tested on the close or the low, and the entry bar is not tested; (3) after an exit the next entry needs a fresh double-top buy (a column newly exceeding the previous X column); (4) the ladder starts at the close of the first day of the run and the box edges are the ladder prices; (5) one unit, long only (the book also tests shorts, not coded), and a long open at the end is marked at the last close. An O box is filled only when the low (or close) has reached its price (pp.132-136 worked example; R4 #1051).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "du Plessis ch.7: log-scale 3-box P&F double-top buy, exit on the double-bottom sell or a trailing stop, per-stock box and stop from Table 7-4", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::NotTestable("withheld: five counted readings (R4 #484), no figures"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"3-box reversal charts only. Log scale charts only. Box size range from 0.5% to 5% ... Test using close only and the high/low construction methods.\" The box size, construction and stop per stock are Table 7-4 (PDF p.394, 400)",
            "E|\"Buy on first occurrence of a double-top buy signal. Ignore any subsequent double-top buys.\" (PDF p.394)",
            "X|\"Sell on first occurrence of a double-bottom sell\" or the percentage trailing stop where Table 7-4 gives one; \"1.5% commission on the price is applied on entry and exit. Prices dealt are always the middle price of the period.\" (PDF pp.394, 398-400)"],
        notes: NOTE, claim: None },
    StrategyDef { id: OBV, name: "du Plessis: point and figure of on-balance volume, buy the double-top buy, sell the first double-bottom sell", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"use an arithmetic box size which is 1 % of the range of OBV values\"; 3-box reversal (p.382 of the file)",
            "E|The buy signal on the OBV chart, \"analysed and interpreted in exactly the same way as any other Point and Figure chart\" (p.382); here the double-top buy (an X column passes the previous X column)",
            "X|\"take profits or sell on the first OBV sell signal\" (R4 #1190, p.382): the double-bottom sell"],
        notes: "Readings the book does not state: the 1 % box is taken from the OBV range of the last 250 days (option span) and the chart is redrawn from that window each day; the buy signal is the double top (the page also shows a broken down trend line and a triple top); fills at the next open. Long only; the adding on later double tops is not run.", claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("dpfgp_ch7_sp100", "P&F log-scale double top buy, Table 7-4 parameters", "per-stock box size, chart type and stop")), OBV => Some(("dpfgp_obv", "P&F of on-balance volume", "1 % of the 250-day range, 3-box")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == OBV { return Some(vec![ParamDef { key: "span", label: "Days whose OBV range sets the 1 % box", def: 250., min: 20., max: 750., step: 10. }]); }
    if id != ID { return None; }
    Some(vec![ParamDef { key: "cost", label: "Commission per side, percent of price (printed 1.5)", def: 1.5, min: 0., max: 3., step: 0.5 },
        ParamDef { key: "mid", label: "Deal at the signal day's middle price (book wording, look-ahead) instead of the next open or box level (0/1)", def: 0., min: 0., max: 1., step: 1. }])
}

/// Run one stock. Fills (default, R4 0j): a close-only chart signals on the close and fills at the next open; a high/low chart fills in the bar at the box level, buy at max(open, level), sell at min(open, level).
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == OBV && from < to && to < x.r.len() { return Some(run_obv(x, from, to, p.get("span").copied().unwrap_or(250.).round().max(2.) as usize)); }
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let sym = x.r[from].ticker.rsplit(':').next().unwrap_or("");
    let Some(&(_, box_pct, hl, stop)) = TAB.iter().find(|t| t.0 == sym) else { return Some(vec![]) };
    let cost = p.get("cost").copied().unwrap_or(1.5) / 100.;
    let mid = p.get("mid").copied().unwrap_or(0.) > 0.5;
    let (base, step) = (x.c[from].ln(), (1. + box_pct / 100.).ln());
    let bx = |v: f64| ((v.ln() - base) / step + 1e-9).floor() as i64;
    // a low fills an O box only on reaching its price (p.132-136: low 1108 plots down to the 1110 box, 1080 needed for the next reversal)
    let bx_low = |v: f64| ((v.ln() - base) / step - 1e-9).ceil() as i64;
    let lvl = |b: i64| (base + step * b as f64).exp();
    let mut cols: Vec<(bool, i64, i64)> = vec![(true, 0, 0)];
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, highest reference price through the previous bar
    let mut pend: Option<bool> = None; // close-only: a buy (true) or exit (false) signalled on the last close, dealt at this open
    let mut out: Vec<Trade> = Vec::new();
    let mk = |e: usize, epx: f64, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: epx, w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: if hl || mid { "stop" } else { "open" }, signal_i: e, open, exits: vec![] };
    for i in from + 1..=to {
        let (hi, lo) = if hl { (x.h[i], x.l[i]) } else { (x.c[i], x.c[i]) };
        if let Some(b) = pend.take() {
            if b && pos.is_none() { pos = Some((i, x.o[i] * (1. + cost), x.o[i])); }
            else if !b { if let Some((e, epx, _)) = pos.take() { out.push(mk(e, epx, i, x.o[i] * (1. - cost), "signal at the close", false)); } }
        }
        let (hb, lb) = (bx(hi), bx_low(lo));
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
        let (mut buy_lvl, mut sell_lvl) = (0., f64::MAX);
        if let Some(ps) = prev_same {
            buy = cur.0 && cur.2 > cols[ps].2 && (created || old_hi <= cols[ps].2);
            sell = !cur.0 && cur.1 < cols[ps].1 && (created || old_lo >= cols[ps].1);
            buy_lvl = lvl(cols[ps].2 + 1); sell_lvl = lvl(cols[ps].1 - 1);
        }
        let mid_px = (x.h[i] + x.l[i]) / 2.;
        if let Some((e, epx, pk)) = pos {
            if i == e { pos = Some((e, epx, pk.max(hi))); continue; } // the entry bar itself is not tested
            let sl = if stop > 0. { pk * (1. - stop / 100.) } else { 0. }; // the peak is the previous bar's, so a bar cannot raise it and hit it
            let hit_stop = stop > 0. && lo <= sl;
            if hl && !mid {
                if sell || hit_stop {
                    let lv = if sell && hit_stop { sell_lvl.max(sl) } else if sell { sell_lvl } else { sl };
                    out.push(mk(e, epx, i, x.o[i].min(lv) * (1. - cost), if sell { "double bottom sell" } else { "trailing stop" }, false)); pos = None;
                }
            } else if mid { if sell || hit_stop { out.push(mk(e, epx, i, mid_px * (1. - cost), if sell { "double bottom sell" } else { "trailing stop" }, false)); pos = None; } }
            else if sell || hit_stop { pend = Some(false); }
            if let Some((e2, e2px, pk2)) = pos { pos = Some((e2, e2px, pk2.max(hi))); }
        } else if buy && pend.is_none() {
            if mid { pos = Some((i, mid_px * (1. + cost), hi)); }
            else if hl { pos = Some((i, x.o[i].max(buy_lvl) * (1. + cost), hi)); }
            else { pend = Some(true); }
        }
    }
    if let Some((e, epx, _)) = pos { out.push(mk(e, epx, to, x.c[to], "open", true)); }
    Some(out)
}

/// The signal the last value of `v` makes on a 3-box chart of `v` with boxes of 1 % of its range: 1 = a new double-top buy,
/// -1 = a new double-bottom sell, 0 = neither.
fn obv_signal(v: &[f64]) -> i8 {
    let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), &y| (a.min(y), b.max(y)));
    let size = (hi - lo) / 100.;
    if !(size > 0.) { return 0; }
    let mut cols: Vec<(bool, i64, i64)> = vec![(true, 0, 0)];
    let mut signal = 0;
    for &y in &v[1..] {
        let b = (y - v[0]) / size;
        let (hb, lb) = ((b + 1e-9).floor() as i64, (b - 1e-9).ceil() as i64);
        let n0 = cols.len();
        let (old_hi, old_lo) = (cols[n0 - 1].2, cols[n0 - 1].1);
        let mut created = false;
        let cur = &mut cols[n0 - 1];
        if cur.0 {
            if hb > cur.2 { cur.2 = hb; } else if lb <= cur.2 - 3 { let c = (false, lb, cur.2 - 1); cols.push(c); created = true; }
        } else if lb < cur.1 { cur.1 = lb; } else if hb >= cur.1 + 3 { let c = (true, cur.1 + 1, hb); cols.push(c); created = true; }
        let n = cols.len();
        let cur = cols[n - 1];
        signal = match (0..n - 1).rev().find(|&k| cols[k].0 == cur.0) {
            Some(ps) if cur.0 && cur.2 > cols[ps].2 && (created || old_hi <= cols[ps].2) => 1,
            Some(ps) if !cur.0 && cur.1 < cols[ps].1 && (created || old_lo >= cols[ps].1) => -1,
            _ => 0,
        };
    }
    signal
}

/// R4 #1190, row 2669. OBV from the first bar of the file; the chart needs a full `span` of days.
fn run_obv(x: &Ctx, from: usize, to: usize, span: usize) -> Vec<Trade> {
    let mut obv = vec![0.0f64; to + 1];
    for i in 1..=to {
        let v = x.r[i].volume.unwrap_or(0.);
        obv[i] = obv[i - 1] + if x.c[i] > x.c[i - 1] { v } else if x.c[i] < x.c[i - 1] { -v } else { 0. };
    }
    let mut out = Vec::new();
    let mut pos: Option<(usize, usize)> = None; // entry bar, signal bar
    let mk = |(e, s): (usize, usize), t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "open", signal_i: s, open, exits: vec![] };
    for i in from.max(span - 1)..to {
        match (obv_signal(&obv[i + 1 - span..=i]), pos) {
            (1, None) => pos = Some((i + 1, i)),
            (-1, Some(t)) => { out.push(mk(t, i + 1, x.o[i + 1], "double bottom sell on the OBV chart", false)); pos = None; }
            _ => {}
        }
    }
    if let Some(t) = pos { out.push(mk(t, to, x.c[to], "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    // MSFT row of Table 7-4: 0.8% box, close-only, 7.5% stop. Closes sit on box n = 100 * 1.008^n.
    #[test]
    fn obv_chart_double_top_and_double_bottom() {
        assert_eq!(obv_signal(&[0., 100., 50., 150.]), 1);
        assert_eq!(obv_signal(&[0., 100., 50., 150., 160.]), 0, "a signal counts only on the day the column first passes");
        assert_eq!(obv_signal(&[0., 100., 50., 150., 160., 20.]), -1);
        assert_eq!(obv_signal(&[5., 5., 5.]), 0);
    }
    fn row(i: usize, v: f64) -> Row { Row { ticker: "basket:us_sp500:MSFT".into(), date: format!("2000-01-{:02}", i + 3), open: v, high: v, low: v, close: v, volume: None } }
    #[test]
    fn hand_built_column_gives_the_double_top_buy_at_the_next_open_and_the_stop_exit_at_the_next_open() {
        let b = |n: f64| 100. * 1.008f64.powf(n);
        // X column to box 5 (bars 0-5), 3-box reversal down to box 2 (bar 8), back up: X column 3..5 (bar 11, no new top), box 6 on bar 12 passes the old top 5 = double top buy on that close
        let mut c: Vec<f64> = [0., 1., 2., 3., 4., 5., 4., 3., 2., 3., 4., 5., 6., 7.].iter().map(|n| b(*n + 0.01)).collect();
        c.push(b(7.) * 0.92); // bar 14: 8% under the high close of the entry bar: the 7.5% stop (and a double bottom sell) on the close
        c.push(b(7.) * 0.91); // bar 15: the exit is dealt at this open
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| row(i, *v)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs[0].i, 13, "the buy signal is the close of bar 12, dealt at bar 13's open");
        assert!((t[0].legs[0].px - c[13] * 1.015).abs() < 1e-9);
        assert_eq!(t[0].exit_i, 15);
        assert!((t[0].exit_px - c[15] * 0.985).abs() < 1e-9);
        // a ticker outside Table 7-4 trades nothing
        let mut r2 = r.clone(); for q in &mut r2 { q.ticker = "basket:us_sp500:ZZZ".into(); }
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(run(ID, &x2, 0, r2.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
