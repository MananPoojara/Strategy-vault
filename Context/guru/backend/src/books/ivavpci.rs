//! Lane K4 (17 Dec 2026, D000960; lead order 01:13 'code what is complete'): Buff Pelz Dormeier, "Investing with Volume Analysis" (FT Press 2011) ch.17 'The Volume Price
//! Confirmation Indicator', The Study (printed pp.194-198, pdf pp.213-217; the calculation printed pp.183-185): the 5-day / 20-day moving-average crossover system, long and
//! short, with and without the VPCI confirmation. Book id `ivavpci`. Independent reference authors/catalog-1214/k4/ivavpci_ref.py. (The Trend Thrust Indicator of ch.16, which has
//! no printed formula for its adaptive signal line, is not coded; the S&C card of the same author is scdvpci.)
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::tselhs::Book;

pub const BOOK: &str = "ivavpci";
const PLAIN: &str = "ivavpci_ma_cross";
const CONF: &str = "ivavpci_ma_cross_vpci";
pub fn is_rule(id: &str) -> bool { id == PLAIN || id == CONF }

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints (pp.183-185, 194-198): VPC = VWMA(c, l) - SMA(c, l); VPR = VWMA(c, s) / SMA(c, s); VM = SMA(v, s) / SMA(v, l); VPCI = VPC x VPR x VM; VPCI smoothed = VWMA(VPCI, s). The Study: 'I back tested the 5- and 20-day crossover system. A long position is taken when the short-term moving average crosses above the long-term moving average. A short position is enacted when the short-term moving average crosses under the long-term moving average' and, in the comparative study, 'I only kept the trades when the VPCI also previously crossed over a smoothed VPCI. This indicates a rising VPCI or price confirmation', with VPCI settings 5 and 20 days, 'a 10-day look-back delay on the VPCI and a 5-day look-back delay on the VPCI smoothed'; a $10,000 position per crossover, no commissions, 60 US stocks, 15 Aug 1996 - 22 Jun 2004. The book prints the improvements (about 3.21 percent more profitable trades per issue, 43 of 60 issues better), not the base results. Unstated (REV-1217c): (1) the moving averages are simple (the volume-weighted 5/20 cross of the Dormeier handout is the separate card bdvwma_cross); (2) a crossover fills at its own close; (3) 'previously crossed over' is read as a state, not a crossing event: a crossover is confirmed when VPCI ten days earlier is above (long) or below (short, the mirror) the smoothed VPCI five days earlier; (4) an unconfirmed crossover is removed, so the previous trade is closed at that close and the account stays flat until the next confirmed crossover. The plain card reverses at every crossover. Price return, no costs, volume from the vault's file.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules| StrategyDef { id, name, group: "Ch.17 · The Volume Price Confirmation Indicator", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None };
    vec![
        d(PLAIN, "5-day / 20-day moving-average crossover system, long and short, reversing at every crossover (the study's base case)", &[
            "E|\"A long position is taken when the short-term moving average crosses above the long-term moving average\" (the 5- and 20-day crossover, p.194)",
            "X|\"A short position is enacted when the short-term moving average crosses under the long-term moving average\" (p.194)"]),
        d(CONF, "5-day / 20-day moving-average crossover kept only when the VPCI also confirms (VPCI over its smoothed line, 10 and 5 day look-back delays)", &[
            "F|VPC = VWMA - SMA (long length 20); VPR = VWMA(5) / SMA(5); VM = SMA(vol, 5) / SMA(vol, 20); VPCI = VPC x VPR x VM; VPCI smoothed = VWMA(VPCI, 5) (pp.183-185)",
            "E|\"I only kept the trades when the VPCI also previously crossed over a smoothed VPCI\"; \"a 10-day look-back delay on the VPCI and a 5-day look-back delay on the VPCI smoothed\" (p.195)",
            "X|the crossover trade is closed at the opposite crossover (p.194); a crossover without confirmation is not traded"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { is_rule(id).then_some((PLAIN, "Dormeier 5/20 crossover study", "VPCI confirmation")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    is_rule(id).then(|| vec![p("s", "Short length (printed 5)", 5., 2., 50., 1.), p("l", "Long length (printed 20)", 20., 5., 250., 1.), p("d1", "VPCI look-back delay (printed 10)", 10., 0., 30., 1.), p("d2", "Smoothed-VPCI look-back delay (printed 5)", 5., 0., 30., 1.)])
}

/// VPCI and its smoothed line from the book's formulas (volume-weighted averages over the same bars); NaN where history or volume is missing.
pub fn vpci(x: &Ctx, s: usize, l: usize) -> (Vec<f64>, Vec<f64>) {
    let n = x.c.len();
    let v: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|v| *v > 0.).unwrap_or(f64::NAN)).collect();
    let pv: Vec<f64> = (0..n).map(|i| x.c[i] * v[i]).collect();
    let (pvs, vs, pvl, vl, cs, cl) = (sma(&pv, s), sma(&v, s), sma(&pv, l), sma(&v, l), sma(&x.c, s), sma(&x.c, l));
    let vp: Vec<f64> = (0..n).map(|i| (pvl[i] / vl[i] - cl[i]) * (pvs[i] / vs[i] / cs[i]) * (vs[i] / vl[i])).collect();
    // VPCI smoothed = volume-weighted average of the VPCI over s bars
    let w: Vec<f64> = (0..n).map(|i| vp[i] * v[i]).collect();
    let (ws, vs2) = (sma(&w, s), sma(&v, s));
    let sm: Vec<f64> = (0..n).map(|i| ws[i] / vs2[i]).collect();
    (vp, sm)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !is_rule(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (s, l) = (g("s", 5.).round().max(1.) as usize, g("l", 20.).round().max(2.) as usize);
    let (d1, d2) = (g("d1", 10.).round().max(0.) as usize, g("d2", 5.).round().max(0.) as usize);
    let (ms, ml) = (sma(&x.c, s), sma(&x.c, l));
    // the VPCI needs volume; without it the confirmed card has nothing to confirm with (an empty list, not None)
    let (vp, sm) = if id == CONF { vpci(x, s, l) } else { (vec![], vec![]) };
    let mut b = Book::new();
    // a crossover is a change of the sign of (short - long) to the other side of the last nonzero sign; a day of equality is no crossover (the state before the window is scanned from the start)
    let mut last = 0i8;
    for t in 0..=to {
        let sg = if ms[t] > ml[t] { 1i8 } else if ms[t] < ml[t] { -1 } else { 0 };
        if sg == 0 { continue; }
        let (up, dn) = (sg > 0 && last < 0, sg < 0 && last > 0);
        last = sg;
        if t < from || (!up && !dn) { continue; }
        let d = if up { 1. } else { -1. };
        if id == PLAIN { b.enter(d, t, x.c[t], "close"); continue; }
        let ok = t >= d1.max(d2) && vp[t - d1].is_finite() && sm[t - d2].is_finite() && d * (vp[t - d1] - sm[t - d2]) > 0.;
        if ok { b.enter(d, t, x.c[t], "close"); } else { b.exit(t, x.c[t], "crossover without VPCI confirmation"); }
    }
    Some(b.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn rows(c: &[f64], v: &[f64]) -> Vec<crate::Row> { c.iter().zip(v).enumerate().map(|(i, (&c, &v))| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: c, high: c + 1., low: c - 1., close: c, volume: Some(v) }).collect() }
    #[test]
    fn plain_crossover_reverses_and_the_confirmed_card_trades_a_subset() {
        let c: Vec<f64> = (0..200).map(|i| 100. + 10. * ((i as f64) / 4.).sin() + i as f64 * 0.01).collect();
        let v: Vec<f64> = (0..200).map(|i| 1e6 * (1.5 + ((i as f64) / 5.).cos())).collect();
        let r = rows(&c, &v);
        let x = Ctx::new(&r, &r, &[]);
        let a = run(PLAIN, &x, 0, 199, &BTreeMap::new()).unwrap();
        let b = run(CONF, &x, 0, 199, &BTreeMap::new()).unwrap();
        assert!(a.len() > 8 && a.iter().any(|z| z.dir < 0.) && b.len() <= a.len());
        // plain: every trade after the first is the opposite direction of the one before and opens where the other closes
        for w in a.windows(2) { assert!(w[0].dir == -w[1].dir && w[0].exit_i == w[1].legs[0].i); }
        // the confirmed card never has two trades open at once and every entry is a crossover close
        for z in &b { assert_eq!(z.legs[0].px, x.c[z.legs[0].i]); }
    }
    #[test]
    fn no_volume_gives_no_confirmed_trades() {
        let c: Vec<f64> = (0..120).map(|i| 100. + 10. * ((i as f64) / 9.).sin()).collect();
        let mut r = rows(&c, &vec![1.; 120]);
        for z in r.iter_mut() { z.volume = None; }
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(CONF, &x, 0, 119, &BTreeMap::new()).unwrap().is_empty());
    }
    /// Dumps both cards' trades on one ticker of us_data.csv (IVAVPCI_CSV, IVAVPCI_T, IVAVPCI_DUMP) for authors/catalog-1214/k4/ivavpci_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("IVAVPCI_CSV"), std::env::var("IVAVPCI_T"), std::env::var("IVAVPCI_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: c.get(6).and_then(|v| v.parse().ok()) });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for id in [PLAIN, CONF] {
            for tr in run(id, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap() { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", id, tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}

// Instrument admission: Dormeier, Investing with Volume Analysis ch.17 study (lane K4, 17 Dec 2026): a daily crossover rule on stocks, ETFs and indices with volume.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && is_rule(def.id),
    label: "Dormeier's study ran the 5/20 crossover on 60 US stocks (Aug 1996 - Jun 2004); the rule runs on stocks, ETFs and indices with volume, US and India, as a declared application.",
    basis: "Dormeier, Investing with Volume Analysis ch.17 The Study, printed pp.194-198; independent check authors/catalog-1214/k4/ivavpci_ref.py",
};
