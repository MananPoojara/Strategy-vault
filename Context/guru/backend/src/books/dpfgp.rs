//! Jeremy du Plessis, "The Definitive Guide to Point and Figure" (Harriman House 2005; catalogue row D016386; book id `dpfgp`), chapter 7 "Optimisation of Point and Figure Charts" (PDF pp.388-401; audit report
//! audit-reads/reports/D016386.md): log-scale 3-box reversal charts (box size in percent, Appendix C), entry on the first double-top buy, exit on the first double-bottom sell or a percentage trailing stop, 1.5% commission
//! on the price at entry and exit, prices dealt at the middle price of the period (p.394); Table 7-4 gives, for each S&P 100 stock, the optimised box size, close-only or high/low construction, and the stop (or the plain
//! double-bottom exit). Lane K5 (19 Dec 2026, TA category). Reference authors/conv-1214/K5/dpfgp/dpfgp_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dpfgp";
const ID: &str = "dpfgp_ch7_sp100";
const OBV: &str = "dpfgp_obv";
const ROLL: &str = "dpfgp_rolling";
const SEMI: &str = "dpfgp_semicatapult";
const FUL: &str = "dpfgp_fulcrum";
const BP: &str = "dpfgp_bp_filter";

/// Table 7-4 rows (PDF p.400) for the stocks that are the same company in the vault's current S&P 500 list since 1998: (symbol, box %, high/low chart, trailing stop %, 0 = double-bottom exit)
const TAB: &[(&str, f64, bool, f64)] = &[
    ("AEP", 1.9, true, 6.0), ("AES", 0.5, true, 8.5), ("AIG", 2.0, false, 14.0), ("ALL", 1.2, true, 9.5), ("AMGN", 1.9, false, 0.0), ("AXP", 1.6, false, 0.0), ("BA", 1.0, false, 9.5), ("BAC", 0.7, false, 9.0),
    ("BAX", 2.1, true, 10.0), ("BMY", 2.4, true, 15.0), ("C", 2.4, true, 14.5), ("CI", 2.1, false, 0.0), ("CL", 0.7, true, 15.0), ("CPB", 1.6, false, 0.0), ("CSCO", 2.5, false, 0.0), ("DIS", 2.5, false, 12.5),
    ("ETR", 1.9, true, 14.0), ("EXC", 0.6, false, 9.0), ("F", 2.2, true, 13.5), ("GD", 2.5, false, 14.0), ("GE", 1.3, true, 14.0), ("HAL", 0.8, false, 14.0), ("HD", 1.2, false, 12.5), ("HIG", 1.2, true, 9.0),
    ("HON", 2.3, true, 14.5), ("HPQ", 1.6, false, 14.0), ("IBM", 1.3, true, 6.5), ("INTC", 2.3, false, 10.0), ("IP", 1.5, true, 15.0), ("JNJ", 0.7, false, 15.0), ("JPM", 1.2, false, 12.5), ("KO", 2.3, false, 13.0),
    ("MCD", 2.5, true, 11.0), ("MDT", 2.5, false, 12.0), ("MMM", 0.9, true, 15.0), ("MO", 1.1, false, 0.0), ("MRK", 2.2, false, 15.0), ("MSFT", 0.8, false, 7.5), ("NSC", 0.9, true, 12.5), ("ORCL", 1.6, false, 0.0),
    ("PEP", 0.6, false, 12.0), ("PFE", 2.5, false, 7.5), ("PG", 1.3, true, 13.0), ("ROK", 0.7, true, 13.0), ("SLB", 1.5, true, 13.0), ("SO", 0.5, false, 12.5), ("TXN", 2.5, false, 0.0), ("USB", 0.7, false, 8.0),
    ("VZ", 2.4, true, 13.5), ("WFC", 1.0, false, 0.0), ("WMB", 1.3, false, 9.5), ("WMT", 1.1, true, 13.5), ("WY", 0.8, false, 14.5), ("XOM", 1.5, true, 9.5), ("XRX", 2.1, false, 0.0)];

const NOTE: &str = "[Declared adaptation (R4 #340/#364); WITHHELD, the author says these per-stock tables should not be relied on after their date (p.401; R4 #1190), no figures. The card dpfgp_rolling chooses the box from the past year only] Printed (PDF pp.125-130, 150, 394-401, App. C): a log-scale point-and-figure chart with a 3-box reversal, the box a percentage of the price (the ladder is the logged start price plus multiples of ln(1 + box)), built from the close only or from the daily high and low (the trend takes precedence over the reversal); buy on the first double-top buy signal (an X column exceeds the previous X column) and ignore later ones; sell on the first double-bottom sell, or, where Table 7-4 gives a stop, on a percentage trailing stop from the highest price reached, whichever comes first; 1.5% commission on the price at entry and exit; 'prices dealt are always the middle price of the period'. Table 7-4 (optimised on January 1998 to about 2005 S&P 100 data) gives each stock's box size, close-only or high/low chart and stop (or 'Double-bottom'); the card holds the 55 of its 96 rows that are the same company in the vault's current S&P 500 (2020-era data, survivorship #239; the table's own parameters, in-sample, are not re-optimised). The book prints the averages (box 1.4%, 36% high/low) but no profit or trade count for the S&P 100, so nothing is compared, and it warns the parameters cannot be expected to stay best. Readings: (1) fills are real by default, not the printed middle price (which is the look-ahead of dealing at the signal day's middle): a close-only chart signals on the close and deals at the next open, a high/low chart deals in the bar at the box edge, buy at the larger of the open and the edge, sell at the smaller (parameter mid = 1 gives the printed middle price of the signal day, labelled); (2) the trailing stop is taken from the highest close (close-only) or high (high/low) through the previous bar, so a bar cannot raise the peak and hit it, tested on the close or the low, and the entry bar is not tested; (3) after an exit the next entry needs a fresh double-top buy (a column newly exceeding the previous X column); (4) the ladder starts at the close of the first day of the run and the box edges are the ladder prices; (5) one unit, long only (the book also tests shorts, not coded), and a long open at the end is marked at the last close. An O box is filled only when the low (or close) has reached its price (pp.132-136 worked example; R4 #1051).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "du Plessis ch.7: log-scale 3-box P&F double-top buy, exit on the double-bottom sell or a trailing stop, per-stock box and stop from Table 7-4", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::NotTestable("withheld: the author says the Table 7-4 parameters should not be relied on after their date (p.401), no figures"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"3-box reversal charts only. Log scale charts only. Box size range from 0.5% to 5% ... Test using close only and the high/low construction methods.\" The box size, construction and stop per stock are Table 7-4 (PDF p.394, 400)",
            "E|\"Buy on first occurrence of a double-top buy signal. Ignore any subsequent double-top buys.\" (PDF p.394)",
            "X|\"Sell on first occurrence of a double-bottom sell\" or the percentage trailing stop where Table 7-4 gives one; \"1.5% commission on the price is applied on entry and exit. Prices dealt are always the middle price of the period.\" (PDF pp.394, 398-400)"],
        notes: NOTE, claim: None },
    StrategyDef { id: OBV, name: "du Plessis: point and figure of on-balance volume, buy the double-top buy, sell the first double-bottom sell", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"use an arithmetic box size which is 1 % of the range of OBV values\"; 3-box reversal (p.347)",
            "E|The buy signal on the OBV chart, \"analysed and interpreted in exactly the same way as any other Point and Figure chart\" (p.347); here the double-top buy (an X column passes the previous X column)",
            "X|\"take profits or sell on the first OBV sell signal\" (R4 #1190, p.347): the double-bottom sell"],
        notes: "[3 counted unstated choices (R4 #1190); UNVERIFIED] Readings the book does not state: the 1 % box is taken from the OBV range of the last 250 days (option span) and the chart is redrawn from that window each day; the buy signal is the double top (the page also shows a broken down trend line and a triple top); fills at the next open. Long only; the adding on later double tops is not run.", claim: None },
    StrategyDef { id: SEMI, name: "du Plessis: 1-box semi-catapult, the breakout of a sideways pattern in an uptrend", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|1-box reversal log chart with the one-step-back: a reversal of one box shares the column when the column holds a single box (pp.61-63)",
            "E|Buy when an X breaks above the highest X of a sideways pattern entered from below (pp.120-122)",
            "X|Shallow pattern (\"perhaps 2 to 4 boxes deep\"): stop one box below the low of the pattern; deep pattern: one box below the pivot row, the row with most filled boxes (p.330). Also out on the mirror-image sell signal"],
        notes: "[4 counted unstated choices (R4 #1190); UNVERIFIED, no tested result printed] (1) a pattern is at least 3 columns wide (the simple 3-column example, p.122); (2) shallow means up to 4 boxes; (3) exit on the mirror-image sell, in profit or not; (4) dealt at the next open. Chart of closes, box 1 % (pp.362, 499). The pattern under the resistance starts at the column that first set it, and is entered from below (a continuation). Long only.", claim: None },
    StrategyDef { id: FUL, name: "du Plessis: 1-box fulcrum bottom, the catapult out of a base after a fall", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|1-box reversal log chart with the one-step-back: a reversal of one box shares the column when the column holds a single box (pp.61-63)",
            "E|After a fall into the congestion, buy when an X exceeds the highest X within it (pp.166-170); the fall is at least the pattern's height",
            "X|Stop one box below the pivot row, the row with most filled boxes (p.330, fulcrum bottoms). Also out on the mirror-image sell signal"],
        notes: "[4 counted unstated choices (R4 #1190); UNVERIFIED, no tested result printed] (1) a pattern is at least 3 columns wide; (2) the fall into the congestion is at least the pattern's height; (3) exit on the mirror-image sell, in profit or not; (4) dealt at the next open. Chart of closes, box 1 % (pp.362, 499). The pattern under the resistance starts at the column that first set it. Long only.", claim: None },
    StrategyDef { id: ROLL, name: "du Plessis: 3-box log chart re-optimised every month on the past year, double-top buy, double-bottom sell", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"3-box reversal charts only. Log scale charts only. Box size range from 0.5% to 5% ... Test using close only and the high/low construction methods\" over one year, moved forward a month at a time (pp.359-362)",
            "E|\"Buy on first occurrence of a double-top buy signal. Ignore any subsequent double-top buys.\" (p.359)",
            "X|\"Sell on first occurrence of a double-bottom sell\"; 1.5% commission a side in the test, and \"you must exclude any unrealised profit or loss\" (pp.359, 362)"],
        notes: "[4 counted unstated choices (R4 #1190); UNVERIFIED] Readings the book does not state: the year is 250 days and the chart is re-chosen at the first day of each month; the test sums percent returns at the printed middle price; equal results keep the smaller box, close-only first; no trade in a month when no box closed a trade; an open trade stays and waits for the sell of the new chart; dealt at the next open. The book also allows choosing weekly or daily.", claim: None },
    StrategyDef { id: BP, name: "du Plessis: double-top buy in an S&P 500 stock while the Bullish Percent chart is on a buy signal and in X's", group: "du Plessis · Point and Figure", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[super::pnf::BULL], book: BOOK,
        rules: &[
            "F|Bullish Percent: the share of index members whose last point-and-figure signal is a buy, itself drawn as a 1 point x 3 chart (pp.389-390)",
            "E|\"A double-top buy on the bullish percent chart is a signal to look for buying opportunities within the constituents of the index.\" A reversal into O's stops buying; a reversal back into X's resumes it (p.390)",
            "X|\"close long positions\" when the column of O's falls below the previous column of O's (p.390)"],
        notes: "[4 counted unstated choices (R4 #1190); UNVERIFIED] Readings the book does not state: the share is bought on a double-top buy of its own close-only chart (log boxes, 3-box); that chart uses the same box as the members' charts behind the Bullish Percent (2 percent; the book shows 1 and 2); members' signals are close-only; it is also sold on its own double-bottom sell; dealt at the next open. The level on the 0 to 100 scale (below 30, above 70) is left to risk judgement and not run; no shorts. Today's members only (survivorship).", claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { BP => Some(("dpfgp_bp_filter", "Bullish percent status filter", "double-top buy while the index chart is bullish")), ID => Some(("dpfgp_ch7_sp100", "P&F log-scale double top buy, Table 7-4 parameters", "per-stock box size, chart type and stop")), OBV => Some(("dpfgp_obv", "P&F of on-balance volume", "1 % of the 250-day range, 3-box")), SEMI => Some(("dpfgp_semicatapult", "1-box semi-catapult", "log 1-box chart of closes, box 1 %")), FUL => Some(("dpfgp_fulcrum", "1-box fulcrum bottom", "log 1-box chart of closes, box 1 %")), ROLL => Some(("dpfgp_rolling", "P&F box size re-chosen monthly", "best of box 0.5-5 % over the past year")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == BP { return Some(vec![ParamDef { key: "box", label: "Box of the share and member charts, percent", def: 2., min: 1., max: 10., step: 1. }]); }
    if id == OBV { return Some(vec![ParamDef { key: "span", label: "Days whose OBV range sets the 1 % box", def: 250., min: 20., max: 750., step: 10. }]); }
    if id == SEMI || id == FUL { let mut v = vec![ParamDef { key: "box", label: "Box size, percent", def: 1., min: 0.2, max: 5., step: 0.1 },
        ParamDef { key: "width", label: "Fewest columns in the pattern, breakout column included", def: 3., min: 3., max: 30., step: 1. },
        ParamDef { key: "shallow", label: "Deepest pattern, boxes, stopped under its low; deeper ones under the pivot row", def: 4., min: 2., max: 30., step: 1. }]; if id == FUL { v.pop(); } return Some(v); }
    if id == ROLL { return Some(vec![ParamDef { key: "span", label: "Days tested to choose the box (printed: one year)", def: 250., min: 60., max: 750., step: 10. }]); }
    if id != ID { return None; }
    Some(vec![ParamDef { key: "cost", label: "Commission per side, percent of price (printed 1.5)", def: 1.5, min: 0., max: 3., step: 0.5 },
        ParamDef { key: "mid", label: "Deal at the signal day's middle price (book wording, look-ahead) instead of the next open or box level (0/1)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The two 1-box patterns are plain chart patterns: any real index, ETF or stock, as a declared application.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == SEMI || def.id == FUL,
    label: "du Plessis draws these 1-box patterns on shares and indices; run on indices, ETFs and stocks, US and India, as a declared application.",
    basis: "Jeremy du Plessis, The Definitive Guide to Point and Figure: semi-catapult (PDF pp.155-157), fulcrum (pp.201-205), stops and exits (p.365); UNVERIFIED (no printed result compared).",
};

/// Run one stock. Fills (default, R4 0j): a close-only chart signals on the close and fills at the next open; a high/low chart fills in the bar at the box level, buy at max(open, level), sell at min(open, level).
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == OBV && from < to && to < x.r.len() { return Some(run_obv(x, from, to, p.get("span").copied().unwrap_or(250.).round().max(2.) as usize)); }
    if (id == SEMI || id == FUL) && from < to && to < x.r.len() {
        let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return Some(run_one_box(x, from, to, id == FUL, g("box", 1.), g("width", 3.) as usize, g("shallow", 4.) as i64));
    }
    if id == BP && from < to && to < x.r.len() {
        let pct = p.get("box").copied().unwrap_or(2.).round().clamp(1., 10.);
        let Some(v) = x.extra.get(&super::pnf::bull_key(pct as i64)) else { return Some(vec![]) };
        return Some(run_bp(x, from, to, pct, v));
    }
    if id == ROLL && from < to && to < x.r.len() { return Some(run_rolling(x, from, to, p.get("span").copied().unwrap_or(250.).round().max(20.) as usize)); }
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

/// 3-box double signals over bars given as (box of the high, box of the low): 1 = a new double-top buy on that bar,
/// -1 = a new double-bottom sell, 0 = neither. The first bar only places the chart.
fn dt_signals(bars: impl Iterator<Item = (i64, i64)>) -> Vec<i8> { dt_columns(bars).into_iter().map(|c| c.0).collect() }

/// `dt_signals` with the direction of the current column (true = X's) on each bar.
fn dt_columns(bars: impl Iterator<Item = (i64, i64)>) -> Vec<(i8, bool)> {
    let mut cols: Vec<(bool, i64, i64)> = vec![(true, 0, 0)];
    let mut out = Vec::new();
    for (k, (hb, lb)) in bars.enumerate() {
        if k == 0 { out.push((0, true)); continue; }
        let n0 = cols.len();
        let (old_hi, old_lo) = (cols[n0 - 1].2, cols[n0 - 1].1);
        let mut created = false;
        let cur = &mut cols[n0 - 1];
        if cur.0 {
            if hb > cur.2 { cur.2 = hb; } else if lb <= cur.2 - 3 { let c = (false, lb, cur.2 - 1); cols.push(c); created = true; }
        } else if lb < cur.1 { cur.1 = lb; } else if hb >= cur.1 + 3 { let c = (true, cur.1 + 1, hb); cols.push(c); created = true; }
        let n = cols.len();
        let cur = cols[n - 1];
        out.push((match (0..n - 1).rev().find(|&k| cols[k].0 == cur.0) {
            Some(ps) if cur.0 && cur.2 > cols[ps].2 && (created || old_hi <= cols[ps].2) => 1,
            Some(ps) if !cur.0 && cur.1 < cols[ps].1 && (created || old_lo >= cols[ps].1) => -1,
            _ => 0,
        }, cur.0));
    }
    out
}

/// R4 #1190 / row 2692: `bp` is the Bullish Percent by bar (NaN before it exists), drawn in boxes of 1 point (p.424).
fn run_bp(x: &Ctx, from: usize, to: usize, pct: f64, bp: &[f64]) -> Vec<Trade> {
    let mut out = Vec::new();
    let Some(start) = bp.iter().position(|v| v.is_finite()) else { return out };
    if start >= to { return out; }
    let own = log_signals(x, 0, to, pct, false);
    let mut last = bp[start];
    let index = dt_columns(bp[start..=to].iter().map(|&v| { if v.is_finite() { last = v; } ((last + 1e-9).floor() as i64, (last - 1e-9).ceil() as i64) }));
    let mut pos: Option<(usize, usize)> = None; // entry bar, signal bar
    let mk = |(e, _): (usize, usize), t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "open", signal_i: if open { t } else { t - 1 }, open, exits: vec![] };
    let mut bull = false; // the last signal of the index chart was a buy
    for t in start..to {
        let (sig, up) = index[t - start];
        if sig != 0 { bull = sig > 0; }
        if t < from { continue; }
        match pos {
            Some(q) if sig < 0 || own[t] < 0 => { out.push(mk(q, t + 1, x.o[t + 1], if sig < 0 { "double bottom sell on the bullish percent chart" } else { "double bottom sell" }, false)); pos = None; }
            None if bull && up && own[t] > 0 => pos = Some((t + 1, t)),
            _ => {}
        }
    }
    if let Some(q) = pos { out.push(mk(q, to, x.c[to], "open", true)); }
    out
}

/// The signal the last value of `v` makes on a chart of `v` with boxes of 1 % of its range.
fn obv_signal(v: &[f64]) -> i8 {
    let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), &y| (a.min(y), b.max(y)));
    let size = (hi - lo) / 100.;
    if !(size > 0.) { return 0; }
    let boxes = v.iter().map(|y| { let b = (y - v[0]) / size; ((b + 1e-9).floor() as i64, (b - 1e-9).ceil() as i64) });
    dt_signals(boxes).pop().unwrap_or(0)
}

/// Signals of the log chart of bars `a..=b` (ladder started at the close of `a`), box `pct` percent, close-only or high/low.
fn log_signals(x: &Ctx, a: usize, b: usize, pct: f64, hl: bool) -> Vec<i8> {
    let (base, step) = (x.c[a].ln(), (1. + pct / 100.).ln());
    dt_signals((a..=b).map(|i| {
        let (hi, lo) = if hl { (x.h[i], x.l[i]) } else { (x.c[i], x.c[i]) };
        (((hi.ln() - base) / step + 1e-9).floor() as i64, ((lo.ln() - base) / step - 1e-9).ceil() as i64)
    }))
}

/// The printed test (pp.394-397): every box from 0.5 to 5 % and both constructions over the window, buy the first
/// double-top buy, sell the first double-bottom sell, 1.5 % a side, open trades left out. None = no variant closed a trade.
fn best_chart(x: &Ctx, a: usize, b: usize) -> Option<(f64, bool)> {
    let mut best: Option<(f64, f64, bool)> = None;
    for k in 5..=50 {
        let pct = k as f64 / 10.;
        for hl in [false, true] {
            let (mut entry, mut sum, mut n) = (None, 0., 0);
            for (j, s) in log_signals(x, a, b, pct, hl).into_iter().enumerate() {
                let px = (x.h[a + j] + x.l[a + j]) / 2.; // pdf 394: prices dealt are the middle price of the period
                match (s, entry) {
                    (1, None) => entry = Some(px),
                    (-1, Some(e)) => { sum += px * 0.985 / (e * 1.015) - 1.; n += 1; entry = None; }
                    _ => {}
                }
            }
            if n > 0 && best.map_or(true, |q| sum > q.0) { best = Some((sum, pct, hl)); }
        }
    }
    best.map(|q| (q.1, q.2))
}

/// R4 #1190, row 2670: the chart is re-chosen at the first bar of each month from the `span` bars before it.
fn run_rolling(x: &Ctx, from: usize, to: usize, span: usize) -> Vec<Trade> {
    let mut out = Vec::new();
    let mut pos: Option<(usize, usize)> = None; // entry bar, signal bar
    let mk = |(e, _): (usize, usize), t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "open", signal_i: if open { t } else { t - 1 }, open, exits: vec![] };
    let mut i = from.max(span);
    while i < to {
        let month = &x.r[i].date[..7];
        let end = (i..=to).take_while(|&k| &x.r[k].date[..7] == month).last().unwrap_or(i);
        // the choice sees only bars before the month's first; the chart keeps that start through the month
        if let Some((pct, hl)) = best_chart(x, i - span, i - 1) {
            let sig = log_signals(x, i - span, end, pct, hl);
            for t in i..=end.min(to - 1) {
                match (sig[t - (i - span)], pos) {
                    (1, None) => pos = Some((t + 1, t)),
                    (-1, Some(q)) if t >= q.0 => { out.push(mk(q, t + 1, x.o[t + 1], "double bottom sell", false)); pos = None; }
                    _ => {}
                }
            }
        }
        i = end + 1;
    }
    if let Some(q) = pos { out.push(mk(q, to, x.c[to], "open", true)); }
    out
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
    let mk = |(e, _): (usize, usize), t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "open", signal_i: if open { t } else { t - 1 }, open, exits: vec![] };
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

/// A 1-box column: direction, lowest and highest box.
#[derive(Clone, Copy)]
struct Col { up: bool, lo: i64, hi: i64 }

/// Plot a close lying between boxes `lb` (floor for a fall) and `hb` (floor for a rise).
fn plot(cols: &mut Vec<Col>, hb: i64, lb: i64) {
    let n = cols.len();
    let c = &mut cols[n - 1];
    let single = c.lo == c.hi;
    if c.up {
        if hb > c.hi { c.hi = hb; }
        else if lb < c.hi { if single { c.up = false; c.lo = lb; } else { let t = c.hi; cols.push(Col { up: false, lo: lb, hi: t - 1 }); } }
    } else if lb < c.lo { c.lo = lb; }
    else if hb > c.lo { if single { c.up = true; c.hi = hb; } else { let b = c.lo; cols.push(Col { up: true, lo: b + 1, hi: hb }); } }
}

/// The last column breaks, this day, the resistance of the pattern to its left: (first column of the pattern, resistance, low).
fn breakout(cols: &[Col], old_hi: i64, width: usize) -> Option<(usize, i64, i64)> {
    let n = cols.len();
    let cur = cols[n - 1];
    if !cur.up { return None; }
    // the highest column to the left that today's column has only now passed
    let r = (0..n - 1).rev().map(|k| cols[k].hi).take_while(|&h| h < cur.hi).max()?;
    if old_hi > r { return None; }
    let mut j = None;
    for k in (0..n - 1).rev() { if cols[k].hi > r { break; } if cols[k].hi == r { j = Some(k); } }
    let j = j?;
    if n - j < width { return None; }
    let low = cols[j + 1..n].iter().map(|c| c.lo).min()?;
    Some((j, r, low))
}

/// R4 #1190, rows 2650 and 2657: close-only 1-box chart, long only, dealt at the next open.
fn run_one_box(x: &Ctx, from: usize, to: usize, fulcrum: bool, box_pct: f64, width: usize, shallow: i64) -> Vec<Trade> {
    let (base, step) = (x.c[from].ln(), (1. + box_pct / 100.).ln());
    let mut cols = vec![Col { up: true, lo: 0, hi: 0 }];
    let mut pos: Option<(usize, i64)> = None; // entry bar, stop box
    let mut out = Vec::new();
    let mk = |e: usize, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: tpx, reason: why.into(), entry_kind: "open", signal_i: if open { t } else { t - 1 }, open, exits: vec![] };
    for i in from + 1..to {
        let v = (x.c[i].ln() - base) / step;
        let last = cols[cols.len() - 1];
        plot(&mut cols, (v + 1e-9).floor() as i64, (v - 1e-9).ceil() as i64);
        let cur = cols[cols.len() - 1];
        if let Some((e, stop)) = pos {
            // the same detector on the chart turned upside down gives the sell
            let flip: Vec<Col> = cols.iter().map(|c| Col { up: !c.up, lo: -c.hi, hi: -c.lo }).collect();
            let why = if !cur.up && cur.lo <= stop { Some("stop under the pattern") }
                else if breakout(&flip, if last.up { i64::MIN } else { -last.lo }, width).is_some() { Some("mirror-image sell signal") }
                else { None };
            if let Some(w) = why { if i + 1 > e { out.push(mk(e, i + 1, x.o[i + 1], w, false)); pos = None; } }
            continue;
        }
        let Some((j, r, low)) = breakout(&cols, if last.up { last.hi } else { i64::MIN }, width) else { continue };
        let n = cols.len();
        let fell = cols[..=j].iter().any(|c| c.hi >= r + (r - low));
        let ok = if fulcrum { fell } else { cols[j].lo < low };
        if !ok { continue; }
        let stop = if !fulcrum && r - low <= shallow { low - 1 } else {
            let filled = |b: i64| cols[j..n - 1].iter().filter(|c| c.lo <= b && b <= c.hi).count();
            (low..=r).max_by_key(|&b| (filled(b), -b)).unwrap_or(low) - 1
        };
        pos = Some((i + 1, stop));
    }
    if let Some((e, _)) = pos { out.push(mk(e, to, x.c[to], "open", true)); }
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
    #[test]
    fn one_box_chart_shares_a_single_box_column_and_finds_the_breakout() {
        let mut c = vec![Col { up: true, lo: 0, hi: 0 }];
        for b in [1, 2, 3, 2, 3] { plot(&mut c, b, b); }
        assert_eq!(c.len(), 2, "one step back: the O and the next X share the second column");
        assert_eq!((c[1].lo, c[1].hi, c[1].up), (2, 3, true));
        plot(&mut c, 1, 1);
        assert_eq!(c.len(), 3);
        plot(&mut c, 3, 3);
        assert!(breakout(&c, 2, 3).is_none(), "a return to the resistance is no breakout");
        plot(&mut c, 4, 4);
        assert_eq!(breakout(&c, 3, 3).map(|(_, r, low)| (r, low)), Some((3, 1)));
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
    #[test]
    fn new_cards_date_the_signal_on_the_exit_bar() {
        // a fixed-seed random walk, so all the charts buy and sell
        let (mut seed, mut v) = (7u64, 100.0f64);
        let r: Vec<Row> = (0..3000).map(|i| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let up = (seed >> 63) == 0;
            v *= if up { 1.015 } else { 1. / 1.015 };
            Row { date: format!("{}-{:02}-{:02}", 2000 + i / 336, i / 28 % 12 + 1, i % 28 + 1), volume: Some(if up { 200. } else { 150. }), ..row(0, v) }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let bp: Vec<f64> = r.iter().map(|q| (q.close / 2.).rem_euclid(100.)).collect();
        let sets = [run_obv(&x, 1, r.len() - 1, 250), run_rolling(&x, 1, r.len() - 1, 250), run_bp(&x, 1, r.len() - 1, 2., &bp), run_one_box(&x, 1, r.len() - 1, false, 1., 3, 4)];
        for (n, t) in sets.iter().enumerate() {
            assert!(!t.is_empty(), "set {n} made no trade");
            for z in t { assert_eq!(z.signal_i, if z.open { z.exit_i } else { z.exit_i - 1 }, "set {n}"); }
        }
    }
}
