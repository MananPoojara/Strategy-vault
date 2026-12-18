//! Emmanuel Acar and Pierre Lequeux, "Trading Rules Profits and the Underlying Time Series Properties", in Lequeux (ed.), "Financial Markets Tick by Tick" (Wiley 1998), printed pp.263-289
//! (pdf pp.290-316), Table 1 p.264 and Table 3 p.274; catalogue row D054436, audit report authors/audit-reads/reports/D054436.md, text D054436.txt (Table 1 read from the page image). Book id `ticbt`.
//! The rule family is a stop-and-reverse on LOG prices: short when Ln(C_t) < sum a_j Ln(C_(t-j)), otherwise long ("when the position is not short, it is long"). The simple moving average S(m)
//! has a_j = 1/m (m = 2, 3, 5, 9, 17, 32, 61, 117 in Table 3); the typical moving average T(m) compares Ln(C_t) with (1/m) sum Ln((H L)^(1/2)) over the last m bars (m = 1, 2, 3, 5, 9, 17, 32, 61, 117).
//! The book tests spot USD/DEM and USD/YEN on 30-minute to 8-hour bars (not held); run here, as a declared adaptation (R4 #381, #476, #501), on SPY 1-minute bars and on the NIFTY 50 near-month futures
//! minutes (FUT1, fut1::active), resampled to session-aligned N-minute bars carried across days. Lane K6 (19 Dec 2026). Independent check authors/conv-1214/K6/ticbt_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::session_open;
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["ticbt_ma_sar"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared adaptation (R4 #340, #476, #501) + 3 card-specific unstated choices (R4 #339), numbered one per item; UNVERIFIED] Printed (Table 1 p.264, Table 3 p.274): the signal is a stop-and-reverse on log prices, short when Ln(C_t) is below the average of the last m log closes (simple MA S(m)) or of the last m log geometric means of the high and the low (typical MA T(m)), otherwise long; the book's rows are S(2, 3, 5, 9, 17, 32, 61, 117) and T(1, 2, 3, 5, 9, 17, 32, 61, 117) on 30-minute to 8-hour spot USD/DEM and USD/YEN bars, with transaction costs of 0.2 and 0.05 percent a round turn in a separate table. The book's FX results are not reproduced here and are not compared (FX is not held). Counted readings: (1) the N-minute bars are session-aligned from the session open and the average runs over one continuous bar series across days (the book's FX market has no session gaps), (2) the position is taken at the close of the signal bar (the book decides on the close of bar t and earns bar t+1), (3) no trade before m bars exist, and the first signal opens the first position. Not counted: the printed form is Ln prices (no difference to the sign of the comparison with arithmetic means of the logs), no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "ticbt_ma_sar", name: "Acar-Lequeux moving-average stop-and-reverse: short below the log moving average of the last m bars, otherwise long (S(m) and T(m) variants)", group: "Financial Markets Tick by Tick · Trading rules profits (Table 1, Table 3)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "ticbt", rules: &[
            "E|\"Ln(C_t) < sum_{j=0}^{m-1} a_j Ln(C_{t-j})\" triggers a short position on the close of time t; \"when the position is not short, it is long\" (Table 1, p.264), a_j = 1/m for the simple MA",
            "X|the reverse signal closes and reverses (always in); the typical MA compares Ln(C_t) with (1/m) sum Ln((H_{t-j} L_{t-j})^(1/2)) (Table 1)",
            "F|rows S(2, 3, 5, 9, 17, 32, 61, 117) and T(1, 2, 3, 5, 9, 17, 32, 61, 117), bars of 30 minutes to 8 hours (Table 3, pp.264, 274)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "ticbt_ma_sar").then_some(("ticbt_ma_sar", "Acar-Lequeux MA stop-and-reverse", "S(17), 60-minute bars"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("kind", "Rule (0 simple MA S(m), 1 typical MA T(m))", 0., 0., 1., 1.), p("m", "Averaging length m in bars (printed rows 2, 3, 5, 9, 17, 32, 61, 117; typical MA also 1)", 17., 1., 250., 1.), p("bar", "Bar length in minutes (printed 30 to 480)", 60., 5., 480., 5.)])
}

struct Bar { day: usize, h: f64, l: f64, c: f64 }

/// +1 long, -1 short, 0 not yet defined, for every bar: short when Ln(C_t) < the average, otherwise long.
fn signals(bars: &[(f64, f64, f64)], m: usize, typical: bool) -> Vec<i8> {
    let n = bars.len();
    let r: Vec<f64> = bars.iter().map(|&(h, l, c)| if typical { 0.5 * (h.ln() + l.ln()) } else { c.ln() }).collect();
    let mut out = vec![0i8; n];
    for k in m.saturating_sub(1)..n {
        let avg = r[k + 1 - m..=k].iter().sum::<f64>() / m as f64;
        out[k] = if bars[k].2.ln() < avg { -1 } else { 1 };
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (typical, mut m, bm) = (g("kind") >= 0.5, g("m").round().max(1.) as usize, g("bar").round().max(1.) as u16);
    if !typical { m = m.max(2); }
    // SPY, and NIFTY 50 only inside the FUT1 re-open (fut1::active): the NSE cash-index minutes are not a tradable series; no other ticker runs (R4 #476)
    if x.r.first().map_or(true, |r| !(r.ticker == "SPY" || (r.ticker == "NIFTY 50" && crate::fut1::active()))) { return None; }
    let mm = x.minutes?;
    let mut bars: Vec<Bar> = vec![];
    for i in 0..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let mut slot = u16::MAX;
        for z in min.iter().filter(|b| b.m >= open) {
            let s = (z.m - open) / bm;
            if s != slot { slot = s; bars.push(Bar { day: i, h: z.h, l: z.l, c: z.c }); } else { let b = bars.last_mut().unwrap(); b.h = b.h.max(z.h); b.l = b.l.min(z.l); b.c = z.c; }
        }
    }
    if bars.len() <= m + 1 { return Some(vec![]); }
    let sig = signals(&bars.iter().map(|b| (b.h, b.l, b.c)).collect::<Vec<_>>(), m, typical);
    let mut out = vec![];
    let mut cur: Option<(i8, usize, f64, usize)> = None; // dir, entry day, entry price, signal day
    for k in 0..bars.len() {
        let d = sig[k];
        if d == 0 { continue; }
        let day = bars[k].day;
        if day > to { break; }
        match cur {
            Some((cd, ed, ep, sd)) if cd != d => {
                if ed >= from { out.push(mk(cd as f64, ed, ep, "close", day, bars[k].c, "opposite signal", false, sd)); }
                cur = Some((d, day, bars[k].c, day));
            }
            None => cur = Some((d, day, bars[k].c, day)),
            _ => {}
        }
    }
    if let Some((cd, ed, ep, sd)) = cur {
        if ed >= from {
            let last = bars.iter().rev().find(|b| b.day <= to).unwrap();
            out.push(mk(cd as f64, ed, ep, "close", last.day, last.c, "open", true, sd));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simple_and_typical_signals_follow_table_1() {
        // closes 10, 10, 12, 8 with m = 2: Ln(C) vs the mean of the last two Ln closes
        let b = [(10., 10., 10.), (10., 10., 10.), (12., 12., 12.), (8., 8., 8.)];
        assert_eq!(signals(&b, 2, false), vec![0, 1, 1, -1]); // flat -> not below -> long; 12 above 10 -> long; 8 below 10 -> short
        // typical: T(1) compares the close with the geometric mean of its own high and low
        let t = [(11., 9., 10.5), (11., 9., 9.0)]; // sqrt(99) = 9.95
        assert_eq!(signals(&t, 1, true), vec![1, -1]);
    }
    #[test]
    fn only_spy_runs_and_every_other_ticker_is_refused() {
        for tk in ["SPX", "NIFTY 50", "NIFTYBANK", "AAPL", "DIA"] {
            let r: Vec<crate::Row> = (0..300).map(|i| crate::Row { ticker: tk.into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
            let x = Ctx::new(&r, &r, &[]);
            assert!(run("ticbt_ma_sar", &x, 0, r.len() - 1, &Params::new()).is_none(), "{tk}");
        }
        let r: Vec<crate::Row> = (0..30).map(|i| crate::Row { ticker: "SPY".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("ticbt_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "ticbt" && reviewed(def.id),
    label: "The book tests the rule on spot USD/DEM and USD/YEN bars of 30 minutes to 8 hours; run on the 1-minute bars of SPY, and on the NIFTY 50 near-month futures minutes (FUT1), resampled to session-aligned N-minute bars as a declared adaptation (R4 #340, #476, #501); every other instrument is refused.",
    basis: "Acar and Lequeux, Trading Rules Profits and the Underlying Time Series Properties (Financial Markets Tick by Tick), Table 1 p.264, Table 3 p.274; independent check authors/conv-1214/K6/ticbt_ref.py",
};
