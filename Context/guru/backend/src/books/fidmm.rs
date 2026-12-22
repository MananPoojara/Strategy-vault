//! Peter G. Martin and Byron B. McCann, "The Investor's Guide to Fidelity Funds" (Venture Catalyst 1992 printing of the Wiley 1989 book), Ch.7 "Passive Investment Strategies",
//! "Market Timing with Moving Averages" (printed pp.91-96; research share copy, text layer, catalogue row D054505, audit-found rule). Book id `fidmm`. Rule: exponential smoothing of the
//! monthly S&P 500 close, E_t = alpha*P_t + (1-alpha)*E_(t-1), E_1 = P_1; "When the market is above the trend ... a good time to be in stocks ... if the market is below its moving average,
//! it is best to be in money markets" (p.92); alpha 0.1 to 0.6 tested, 0.4 best (Table 7-1, p.95); the 3% filter is the book's optional secondary rule (p.92). Lane K2 (22 Dec 2026).
//! The out-of-market leg is the book's 90-day T-bills: the DTB3 bill index of books::rotation (K2, review fix 22 Dec 08:03). The weekly fund-switching system (Ch.9, 12) and the SVI timing model (Ch.10) need Fidelity fund NAVs and S&P P/E, yield and T-bill series and are not coded here.
//! Independent reference authors/conv-1123/K2/fidmm_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fidmm";
const ID: &str = "fidmm_ema04";

const NOTE: &str = "[Declared adaptation (R4 #340/#364): price index, no dividends + 3 counted unstated choices] The book tests the monthly S&P 500 close 1967-1988 with dividends reinvested and 90-day Treasury bills as the cash leg (Table 7-1, p.95); the run uses the SPX, NIFTY 50 and NIFTYBANK price index series only (no dividends; SPX starts in 1983, so the printed 1967-1988 results are not matched, R4 #368). The smoothing is the book's recursion E(t) = alpha x P(t) + (1 - alpha) x E(t-1) with E(1) = P(1) on the month-end closes of the whole series (alpha 0.4 is the printed best, 'roughly a five-month simple moving average'; 0.1 to 0.6 are the other Table 7-1 rows). In stocks while the month-end close is above E, in cash while it is below (p.92). (1) 'Monthly close' is the close of the last trading day of the calendar month in the series, and the position changes at that same close (the book's test decides at each month's end for the next month); the last month of the series is never a month-end, so an unfinished month gives no signal. (2) A close exactly equal to E (and the first month, where E(1) = P(1)) changes nothing: the position stays as it is. (3) No dividends are added (price index), and a position still held at the last bar is marked at that close. The book's optional 3% filter (switch in only when the index is more than 3% above its average, out only when more than 3% below, p.92) is the 'filter' parameter, default 0 = the plain rule. The out-of-market leg is the book's own: 90-day T-bills, here the FRED DTB3 rate compounded into a bill index (rate printed before the previous close, actual/360, as the other T-bill cash cards) and shown as T-bill trades between stock holdings; the 'cash' parameter 0 makes cash earn nothing. DTB3 is a US rate: the default runs on SPX only; NIFTY 50 and NIFTYBANK run with cash = 0 (a labelled option, no Indian bill series is held). Long only, one position, no costs (the book allows for neither trading costs nor taxes).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Martin/McCann market timing: long while the month-end close is above its exponential average (alpha 0.4), cash otherwise", group: "Martin & McCann · Fidelity Funds, Ch.7",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK, session: 0,
        rules: &[
            "F|\"Et = (alpha x Pt) + [(1 - alpha) x Et-1] ... The method is initialized by setting the first smoothed price E1 equal to P1.\" (p.93)",
            "E|\"When the market is above the trend, it is believed to be a good time to be in stocks.\" (p.92)",
            "X|\"Conversely, if the market is below its moving average, it is best to be in money markets.\" (p.92)",
            "F|\"For the moving average technique we used exponential smoothing with alpha values of 0.1 through 0.6, in steps of 0.1 ... The best value for the smoothing constant was 0.4\" (p.94-95, Table 7-1)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fidmm", "Martin/McCann EMA market timing", "month-end close vs exponential average, long or cash")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "alpha", label: "Smoothing constant alpha (printed 0.4 best; Table 7-1 tests 0.1 to 0.6)", def: 0.4, min: 0.1, max: 0.6, step: 0.1 },
        ParamDef { key: "filter", label: "Filter in percent (0 = plain rule; the book's example is 3)", def: 0., min: 0., max: 10., step: 1. },
        ParamDef { key: "cash", label: "Cash leg earns the 90-day T-bill (DTB3) as printed (1); 0 = cash earns nothing", def: 1., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let a = p.get("alpha").copied().unwrap_or(0.4).clamp(0.01, 1.);
    let f = p.get("filter").copied().unwrap_or(0.).max(0.) / 100.;
    // the out-of-market leg: the book holds 90-day T-bills (Table 7-1, p.94); the synthetic DTB3 bill index of books::rotation (rate known before the previous close, no look-ahead)
    let bill = if p.get("cash").copied().unwrap_or(1.) >= 0.5 { Some(super::rotation::bills(x)?) } else { None };
    let len = x.r.len();
    // month-end bars: the last bar of each calendar month followed by a bar of a later month (the unfinished final month never counts)
    let me: Vec<usize> = (0..len).filter(|&i| i + 1 < len && x.r[i].date.get(..7) != x.r[i + 1].date.get(..7)).collect();
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<usize> = None;
    let mut cash: Option<usize> = Some(from); // in bills from the first bar of the window until the first signal
    let mut e = f64::NAN;
    let stock = |s: usize, t: usize, open: bool, why: &str| Trade { dir: 1., legs: vec![Leg { i: s, px: x.c[s], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: if open { s } else { t }, open, exits: vec![] };
    let bills_trade = |s: usize, t: usize, open: bool| bill.as_ref().map(|b| Trade { dir: 1., legs: vec![Leg { i: s, px: b[s], w: 1.0 }], exit_i: t, exit_px: b[t], reason: if open { "open".into() } else { "T-bill cash (DTB3) until the stock signal".into() }, entry_kind: "close", signal_i: if open { s } else { t }, open, exits: vec![] });
    for &t in &me {
        let c = x.c[t];
        if !c.is_finite() { continue; }
        e = if e.is_nan() { c } else { a * c + (1. - a) * e };
        if t > to { break; }
        match pos {
            None if c > e * (1. + f) && t >= from => {
                if let Some(s) = cash.take() { if t > s { out.extend(bills_trade(s, t, false)); } }
                pos = Some(t);
            }
            Some(s) if c < e * (1. - f) => {
                out.push(stock(s, t, false, "month-end close below the exponential average"));
                pos = None; cash = Some(t);
            }
            _ => {}
        }
    }
    if let Some(s) = pos { out.push(stock(s, to, true, "open")); }
    else if let Some(s) = cash { if to > s { out.extend(bills_trade(s, to, true)); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fidmm_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("DTB3".into(), vec![5.; r.len()]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i));
        assert!(t.iter().any(|t| t.reason.contains("T-bill") || t.open));
    }
}
