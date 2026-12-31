//! Tony Oz, 'Stock Trading Wizard: Advanced Short-Term Trading Strategies for Swing and Daytrading' (Tony Oz Publications, 1999), Section Five Real-Time Scan Formulas:
//! 'Long Swing 1' and the 'Short Swing Trade Scan' (pdf pp.137-138), held 2-10 days, with the standard stop (pdf p.127) and the break-even rule (pdf p.23).
//! Book id `stwiz`. Lane K4 (catalogue-1214, D051033; lead audit 16 Dec 2026 found the rule, borderline). Independent reference authors/catalog-1214/k4/stwiz_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "stwiz";
const ID: &str = "stwiz_swing";
/// US-only (dollar amounts as printed): refused on Indian instruments by instrument_policy::connors_final_symbol_issue.
pub const US_ONLY: &[&str] = &[ID];
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book scans 1999 US stocks over $5 with average volume above 500,000 shares and keeps its amounts in dollars (5/8, 7/8, $5, $8): the dollar amounts mean what the book meant only on US prices, so the card runs on US stocks as printed and on US indices and ETFs as a labelled application; Indian instruments get no result (user rule on dollar amounts).",
    basis: "Tony Oz, Stock Trading Wizard pdf pp.23, 127, 137-138; independent check authors/catalog-1214/k4/stwiz_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf pp.137-138): Long Swing 1 = '1. AvgVol20>500K 2. Vol>AvgVol20%Q X 1.25 3. NetChange>=5/8 4. Last>5 5. Last>=RangeTop10%', RangeTop10% = High-[(high-low) x 0.1], 'If a stock closes at the top 10% of its trading range it has an 85% chance to make a higher high the next day', 'considered as a long position for 2-10 days'; the Short Swing Trade Scan is the mirror (AvgVol20>500K, Vol>AvgVol20%Q x 1.25, NetChange<=-5/8, Last>8, Last<=RangeBottom10%); the stop 'normally at 7/8 loss from my entry point' (p.127) and 'If you are in the money (stock price is higher than your entry price by 5/8 or more) set a stop at even (flat)' (p.23). The book prints no trade results for the scan beyond the 85 percent next-day claim (pp.138, 147). Unstated: (1) the scan is read at the close and the fill is the next open (the book runs it in real time); the holding period inside '2-10 days' is the 10th trading day, sold at its close (parameter 'hold'); (2) AvgVol20 is the average volume of the 20 days ending on the signal day and the full-day volume replaces the intraday pace '%Q'; (3) 'a good solid chart' (pp.138-139) cannot be coded and is left out, so every scan hit is a trade; (4) the stop is 7/8 from the entry fill from the entry bar on (a gap beyond it fills at the open), and the stop moves to the entry price from the bar after the price has traded 5/8 beyond the entry (the same bar keeps the old stop); one position at a time. US-only (user rule on dollar amounts): the printed amounts (5/8, 7/8, $5, $8) are 1999 US dollars and are kept as printed, so the card gives no result on Indian instruments (instrument policy needs_data); US stocks are the book's universe, US indices and ETFs a labelled application. The reference checks used SPY, QQQ and eight US stocks of the held Norgate S&P 500 basket.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Long / Short Swing scan: volume pace, 5/8 net change, close in the top / bottom 10 percent, 7/8 stop, 2-10 day hold", group: "Oz · Stock Trading Wizard", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|Long Swing 1: \"AvgVol20>500K; Vol>AvgVol20%Q X 1.25; NetChange>=5/8; Last>5; Last>=RangeTop10%\" (RangeTop10% = High-[(high-low) x 0.1]); \"a long position for 2-10 days\" (pdf p.138); Short Swing: the mirror with NetChange<=-5/8, Last>8, Last<=RangeBottom10% (pdf pp.137-138)",
            "X|\"stop loss orders ... normally at 7/8 loss from my entry point\" (pdf p.127); \"in the money by 5/8 or more, set a stop at even (flat)\" (pdf p.23); time exit after 2-10 days (pdf p.138)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("stwiz_swing", "Swing scan", "vol 1.25x, 5/8, 7/8 stop, 10 days")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("avgvol", "Average volume floor, shares (printed 500,000)", 500000., 0., 5000000., 50000.), p("volx", "Volume multiple (printed 1.25)", 1.25, 1., 5., 0.05),
        p("net", "Net change, price units (printed 5/8)", 0.625, 0., 10., 0.125), p("stop", "Stop, price units (printed 7/8)", 0.875, 0.125, 20., 0.125),
        p("be", "Break-even trigger, price units (printed 5/8)", 0.625, 0.125, 20., 0.125), p("hold", "Holding days (printed 2-10)", 10., 2., 10., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (avf, vx, net, stp, be, hold) = (g("avgvol", 500000.), g("volx", 1.25), g("net", 0.625), g("stop", 0.875), g("be", 0.625), g("hold", 10.).round().max(1.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let vol = |t: usize| x.r[t].volume.filter(|v| v.is_finite());
    let mut out = Vec::new();
    // dir, entry bar, entry px, signal bar, stop level, breakeven trigger armed from the next bar
    let mut pos: Option<(f64, usize, f64, usize, f64, f64)> = None;
    let mut sig: Option<(f64, usize)> = None;
    let mut arm = false;
    for t in from.max(21)..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        if let Some((d, sg)) = sig.take() { if pos.is_none() {
            pos = Some((d, t, o[t], sg, o[t] - d * x.dollars(t, stp), d * x.dollars(t, be))); arm = false; } }
        if let Some((d, e, ep, sg, mut st, bet)) = pos {
            let mut exit: Option<(f64, &'static str)> = None;
            if (d > 0. && o[t] <= st) || (d < 0. && o[t] >= st) { exit = Some((o[t], "stop (gap at the open)")); }
            else if (d > 0. && l[t] <= st) || (d < 0. && h[t] >= st) { exit = Some((st, if arm { "break-even stop" } else { "7/8 stop" })); }
            else if t + 1 >= e + hold { exit = Some((c[t], "time exit")); }
            if let Some((px, why)) = exit {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: sg, open: false, exits: vec![] });
                pos = None;
            } else {
                // the break-even stop applies from the next bar once the price has traded 5/8 beyond the entry
                if !arm && ((d > 0. && h[t] >= ep + bet) || (d < 0. && l[t] <= ep + bet)) { arm = true; st = ep; }
                pos = Some((d, e, ep, sg, st, bet));
            }
        }
        if pos.is_none() && t < to {
            let (Some(v), true) = (vol(t), t >= 20) else { continue };
            let avg: Option<f64> = (t - 19..=t).map(vol).sum();
            let Some(avg) = avg.map(|s| s / 20.) else { continue };
            let rng = h[t] - l[t];
            if avg > avf && v > avg * vx {
                if x.printed(t, c[t] - c[t - 1]) >= net && x.printed(t, c[t]) > 5. && c[t] >= h[t] - 0.1 * rng { sig = Some((1., t)); }
                else if x.printed(t, c[t] - c[t - 1]) <= -net && x.printed(t, c[t]) > 8. && c[t] <= l[t] + 0.1 * rng { sig = Some((-1., t)); }
            }
        }
    }
    if let Some((d, e, ep, sg, _, _)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: sg, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn run_bars(v: &[(f64, f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: Some(b.4) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    fn flat() -> Vec<(f64, f64, f64, f64, f64)> { (0..25).map(|_| (20., 20.5, 19.5, 20., 600_000.)).collect() }
    #[test]
    fn long_scan_buys_the_next_open_and_the_seven_eighths_stop_fills_at_its_level() {
        let mut v = flat();
        v.push((20., 21., 20., 20.95, 900_000.)); // net +0.95, vol 900k > 1.25 x ~615k, close in the top 10% of the range
        v.push((20.9, 21., 20., 20.5, 600_000.)); // buy at 20.9; stop 20.025; low 20 -> stopped at 20.025
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1., 26, 26));
        assert!((t[0].legs[0].px - 20.9).abs() < 1e-9 && (t[0].exit_px - 20.025).abs() < 1e-9);
    }
    #[test]
    fn break_even_stop_applies_from_the_bar_after_the_trigger_and_time_exit_is_the_tenth_close() {
        let mut v = flat();
        v.push((20., 21., 20., 20.95, 900_000.));
        v.push((20.9, 21.6, 20.5, 21.4, 600_000.)); // buy 20.9; high 21.6 >= 20.9 + 0.625: break-even armed
        v.push((21.4, 21.5, 20.8, 21.0, 600_000.)); // low 20.8 <= 20.9: stopped at 20.9
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert!((t[0].exit_px - 20.9).abs() < 1e-9 && t[0].reason == "break-even stop");
    }
    /// Dumps the card's trades on one ticker of us_data.csv (STWIZ_CSV, STWIZ_T, STWIZ_DUMP) for authors/catalog-1214/k4/stwiz_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("STWIZ_CSV"), std::env::var("STWIZ_T"), std::env::var("STWIZ_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: c[6].parse().ok() });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
