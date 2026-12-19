//! Giuseppe Migliorino, "Timing - Gli oscillatori piu precisi per comprare e vendere in Borsa" (Italian, research share copy D056791), chapters 21-22 (OVM, Migliorino volume oscillators), pp.76-84 of the OCR text.
//! The volume indicator is the daily volume minus its moving average (100 days for the one-year cycle, 20 days for the intermediate cycle); "operare solo in tendenza con il ciclo a un anno": with the one-year cycle up, buy when the intermediate-cycle indicator turns up (its 10-day average crosses above its 30-day average) and sell what was bought at the opposite crossing, standing aside otherwise; the one-year cycle is up when the 25-day average of the 100-day indicator is above its own 100-day average.
//! Book id `ovmig`. Lane K5 (19 Dec 2026), lead assignment D056791 (audit report authors/catalog-1214/audit-reads/reports/D056791.md). Daily bars with volume, long only by default. Independent reference authors/conv-1214/k5/ovmig/ovmig_ref.py.
use super::rbtie::target_trades;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ovmig";
pub const ID: &str = "ovmig_vol_cycle";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Declared reading of an Italian text, unverified] Volume V. One-year cycle: A = V - SMA100(V); the cycle is up when SMA25(A) > SMA100(A). Intermediate cycle: B = V - SMA20(V); signals when SMA10(B) crosses SMA30(B). Long when SMA10(B) crosses above SMA30(B) while the one-year cycle is up; out only when SMA10(B) crosses below SMA30(B); flat otherwise; the cycle state is tested at the entry only. Engine defaults, not counted (R4 #404): signals read at a close and filled at the next open (R4 #373), first signal after 210 bars. 4 unstated choices (R4 #339): (1) 'one-year cycle up' = the 25-day average of the 100-day volume indicator above its 100-day average (the text says the crossing of the two marks the cycle highs and lows, figures 77-80); (2) the book's short side (shorts only when the one-year cycle is down) is not coded, long only; (3) all averages are simple (SMA); (4) a 'cross' is the strict sign change between consecutive closes (a tie counts as not yet crossed). The cash index files SPX, NDX and DJI are not run (no instrument volume: their Volume column is an aggregate of unknown provenance), they return no trades. The book shows hindsight charts of the Italian Mibtel index only and prints no result; the other chapters (ROC, RSI, stochastic, directional indices, advance/decline) give indicator definitions and warnings, not complete rules.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Migliorino volume cycles: buy when the 10-day average of volume minus its 20-day average crosses above its 30-day average in a one-year volume uptrend, sell on the opposite cross", group: "Timing · OVM volume oscillators", session: 0, dir: "Long", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"operare solo in tendenza con il ciclo a un anno\": the one-year cycle from the volume minus its 100-day average, its 25-day average against its 100-day average (chapters 21-22, figures 77-80)",
            "E|the intermediate-cycle volume indicator (volume minus its 20-day average): 10-day average crossing above its 30-day average, with the one-year cycle up (p.80-82)",
            "X|the opposite crossing closes the long and the investor stays flat (p.82)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Migliorino volume cycles", "volume MA 100 / 20")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("long_n", "Volume average for the one-year cycle (printed 100)", 100., 40., 250., 5.), p("mid_n", "Volume average for the intermediate cycle (printed 20)", 20., 5., 60., 1.)])
}
fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()];
    for i in 0..v.len() { if i + 1 >= n { let w = &v[i + 1 - n..=i]; if w.iter().all(|z| z.is_finite()) { o[i] = w.iter().sum::<f64>() / n as f64; } } }
    o
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite() && *v >= 2.).unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def) as usize;
    let (ln, mn) = (g("long_n"), g("mid_n"));
    if matches!(x.r.first().map(|r| r.ticker.as_str()), Some("SPX" | "NDX" | "DJI")) { return Some(vec![]); }
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|v| *v > 0.).unwrap_or(f64::NAN)).collect();
    let n = vol.len();
    let ma_l = sma(&vol, ln);
    let a: Vec<f64> = (0..n).map(|i| vol[i] - ma_l[i]).collect();
    let (a25, a100) = (sma(&a, 25), sma(&a, ln));
    let ma_m = sma(&vol, mn);
    let b: Vec<f64> = (0..n).map(|i| vol[i] - ma_m[i]).collect();
    let (m10, m30) = (sma(&b, 10), sma(&b, 30));
    let mut tgt = vec![0i8; n];
    let mut long = false;
    for i in 1..n {
        if i >= 210 && m10[i].is_finite() && m30[i].is_finite() && m10[i - 1].is_finite() && m30[i - 1].is_finite() && a25[i].is_finite() && a100[i].is_finite() {
            let up_cycle = a25[i] > a100[i];
            let (cu, cd) = (m10[i - 1] <= m30[i - 1] && m10[i] > m30[i], m10[i - 1] >= m30[i - 1] && m10[i] < m30[i]);
            if long { if cd { long = false; } } else if cu && up_cycle { long = true; }
        }
        tgt[i] = if long { 1 } else { 0 };
    }
    Some(target_trades(x, &tgt, from, to, true, "opposite volume cycle signal"))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "ovmig" && reviewed(def.id),
    label: "The book draws the volume-cycle signals on the Italian Mibtel index and on Italian shares; it is run here on US and Indian indices, ETFs and stocks with daily volume as a declared application, long only.",
    basis: "Giuseppe Migliorino, Timing (Italian), chapters 21-22, figures 77-80: volume minus its 100-day and 20-day averages as one-year and intermediate cycle indicators, long in the intermediate cycle only while the one-year cycle is up.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn trades_with_volume_cycles() {
        let r: Vec<Row> = (0..3000).map(|i| { let v = 100. + 5. * (i as f64 / 30.).sin(); Row { ticker: "T".into(), date: format!("{}", i), open: v, high: v + 1., low: v - 1., close: v, volume: Some(1000. + 400. * (i as f64 / 11.).sin() + 600. * (i as f64 / 70.).sin() + (i % 7) as f64 * 20.) } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 3 && t.iter().all(|z| z.dir == 1.), "trades {}", t.len());
        assert!(run("ovmig_x", &x, 0, 5, &Params::new()).is_none());
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![100., 20.]);
    }
}
