//! Mark Leibovit, "The Trader's Book of Volume" (2011), Ch.11 Trend Identification Volume Overlay (pdf pp.424-426, A/D defined
//! in Ch.9 pdf pp.250-251): the weekly Accumulation/Distribution line and price both against their 40-week averages.
//! Book id `ltbvo`. Lane K3 (catalogue row D042201, lead 19 Dec 2026, audit-found rule). The "A/D line" of the book is the
//! volume-weighted close-location line, not the NYSE advance/decline line.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["ltbvo_ad_price_40w"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] Weekly bars built from the daily rows (high, low, close of the last day, volume summed). Accumulation/Distribution as the book defines it in Ch.9: close location value = ((close - low) - (high - close)) / (high - low) of the weekly bar (zero when the bar has no range), A/D line = the previous A/D value + CLV x the week's volume, started at zero on the first week of data. Both the A/D line and the weekly close are compared with their own 40-week simple average (the book: 'a 40-week SMA as an equivalent to a 200-day SMA'). Long (only, when flat) at the close of the week in which the A/D line and the close are both above their 40-week averages after the week before did not have both above; flat at the close of the week in which both are below ('reduce risk when both the A/D crosses and price closes below'). A week with one above and one below leaves the position as it was. Fills at the open of the first trading day after the signal week (option: the week's last close). Counted unstated choices (R4 #339): (1) the book's 'reduce risk' is a full exit and its 'increase risk' a full long position, long only; (2) a mixed week holds the prior state; (3) the fill at the next open; (4) the A/D line starts at zero on the first week of the data. The book shows the S&P 500 (Charts 11.1-11.2, 2008-2009) with no trade list or result, so there is nothing to compare; it needs volume, so it runs only on instruments whose data holds daily volume: US ETFs and stocks (an index series without volume gets no run). A day whose volume is missing adds 0 to its week's volume (data-gap handling, so one gap does not end every later signal).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "ltbvo_ad_price_40w", name: "Leibovit Trend Identification Volume Overlay: long while the weekly A/D line and price are both above their 40-week SMAs", group: "The Trader's Book of Volume (Ch.11)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "ltbvo", rules: &[
            "F|\"Accumulation/Distribution ... CLV = [(close - low) - (high - close)] / (high - low) ... A/D line = yesterday's A/D value + (CLV x period volume)\" (Ch.9, pdf pp.250-251); \"we will keep it simple and use a 40-week SMA as an equivalent to a 200-day SMA\" (pdf p.424)",
            "E|\"Buy signals are generated when the A/D line and price both close above their 40-week moving average.\" (pdf p.424)",
            "X|\"Traders should reduce risk when both the A/D crosses and price closes below the 40-week moving average.\" (pdf p.424)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "ltbvo_ad_price_40w").then_some(("ltbvo_ad_price_40w", "Leibovit A/D and price 40-week overlay", "40-week SMA"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("len", "Moving average length in weeks (40)", 40., 5., 104., 1.),
        p("open", "Fills: 1 = next trading day's open (default), 0 = signal week's close", 1., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> { run_trades(id, x, from, to, p) }

fn sma(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|k| if k + 1 >= n { v[k + 1 - n..=k].iter().sum::<f64>() / n as f64 } else { f64::NAN }).collect() }

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (n, nxt) = (g("len").round() as usize, g("open") > 0.5);
    let ends = crate::books::mpts::period_ends(x, false);
    // weekly bars: (last daily index, close, A/D line); a day with no volume value adds 0 to the week's volume (a NaN would end every later signal)
    let (mut idx, mut wc, mut ad) = (vec![], vec![], vec![]);
    let (mut hi, mut lo, mut vol, mut acc) = (f64::NEG_INFINITY, f64::INFINITY, 0., 0.);
    for i in 0..x.c.len() {
        hi = hi.max(x.h[i]); lo = lo.min(x.l[i]); vol += x.r[i].volume.filter(|v| v.is_finite()).unwrap_or(0.);
        if ends[i] {
            let clv = if hi > lo { ((x.c[i] - lo) - (hi - x.c[i])) / (hi - lo) } else { 0. };
            acc += clv * vol;
            idx.push(i); wc.push(x.c[i]); ad.push(acc);
            hi = f64::NEG_INFINITY; lo = f64::INFINITY; vol = 0.;
        }
    }
    let (sc, sa) = (sma(&wc, n), sma(&ad, n));
    let fill = |i: usize| if nxt { (i + 1, x.o[i + 1]) } else { (i, x.c[i]) };
    let kind = if nxt { "open" } else { "close" };
    let (mut out, mut cur, mut long) = (vec![], None::<(usize, f64, usize)>, false);
    for k in 0..idx.len() {
        if !(sc[k].is_finite() && sa[k].is_finite()) { continue; }
        let (pa, pp) = (ad[k] > sa[k], wc[k] > sc[k]);
        let was = long;
        if pa && pp { long = true; } else if !pa && !pp { long = false; }
        let i = idx[k];
        if i < from || i > to || (nxt && i >= to) || long == was { continue; }
        if long {
            let (ei, ep) = fill(i);
            cur = Some((ei, ep, i));
        } else if let Some((e, ep, sg)) = cur.take() {
            let (xi, xp) = fill(i);
            out.push(mk(1., e, ep, kind, xi, xp, "A/D line and price both below their 40-week averages", false, sg));
        }
    }
    if let Some((e, ep, sg)) = cur { out.push(mk(1., e, ep, kind, to, x.c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn long_while_the_ad_line_and_price_are_both_above_their_averages() {
        // ~12 years of 5-day weeks (dated by real weekdays), a 6-year price cycle, closes near the high on up weeks
        let r: Vec<Row> = (0..3200).map(|k| { let w = (k / 5) as f64; let c = 100. * (1. + 0.4 * (w / 156. * std::f64::consts::TAU).sin()) + 0.05 * w;
            let up = (w / 156. * std::f64::consts::TAU).cos() > 0.;
            let d = 4 + (k / 5) * 7 + k % 5; // day 4 since 1970-01-01 is a Monday
            let (y, m, dd) = civil(d as i64);
            Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{dd:02}"), open: c, high: c + 1., low: c - 1., close: if up { c + 0.9 } else { c - 0.9 }, volume: Some(1000. + (k % 7) as f64) } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("ltbvo_ad_price_40w", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2 && t.iter().all(|z| z.dir > 0.));
        for z in &t { assert_eq!(z.legs[0].px, x.o[z.legs[0].i]); }
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        let n = run("ltbvo_ad_price_40w", &x, 0, r.len() - 1, &Params::from([("open".to_string(), 0.)])).unwrap();
        for z in &n { assert_eq!(z.legs[0].px, x.c[z.legs[0].i]); }
        assert!(run("ltbvo_x", &x, 0, 5, &Params::new()).is_none());
    }
    /// Days since 1970-01-01 -> (year, month, day) (Howard Hinnant's civil_from_days).
    fn civil(z: i64) -> (i64, i64, i64) {
        let z = z + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097);
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (if m <= 2 { y + 1 } else { y }, m, d)
    }
}

// Instrument admission: Mark Leibovit, The Trader's Book of Volume, Ch.11 (lane K3, 19 Dec 2026).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "ltbvo" && reviewed(def.id),
    label: "Leibovit shows the overlay on the S&P 500 weekly (Charts 11.1-11.2, 2008-2009). It needs daily volume; runs on US ETFs and stocks that hold a volume, and on other symbols, are a declared application.",
    basis: "Mark Leibovit, The Trader's Book of Volume (2011), Ch.11 Trend Identification Volume Overlay pdf pp.424-426 and the A/D definition in Ch.9 pdf pp.250-251 (catalogue row D042201, audit report D042201.md)",
};
