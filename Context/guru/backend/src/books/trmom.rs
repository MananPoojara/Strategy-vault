//! Ken Wolff with Chris Schumacher and Jeff Tappan, 'Trading on Momentum: Advanced Techniques for High-Percentage Day Trading' (McGraw-Hill 2002),
//! ch.14 'Momentum Investing': the QQQ daily-chart example, pdf pp.266-268 (printed pp.251-253) and 'Closing Combinations' (mid-range, pdf p.259 / p.266).
//! Book id `trmom`. Lane K4 (catalogue-1214, D055298; lead audit 16 Dec 2026 found the rule). The rest of the book is discretionary intraday news / Level 2 trading and is not coded.
//! Independent reference authors/catalog-1214/k4/trmom_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "trmom";
const ID: &str = "trmom_alert";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book trades the QQQ from a daily Nasdaq composite chart; here the same daily price rule runs on daily bars of actual stocks, ETFs and indices (US and NSE), the QQQ and the Nasdaq-100 / Nifty indices being the closest matches (R4 #340).",
    basis: "Ken Wolff, Trading on Momentum ch.14 pdf pp.266-268 (printed pp.251-253); independent check authors/catalog-1214/k4/trmom_ref.py.",
};

const NOTE: &str = "A close at exactly 80 percent of the day's range can be rejected by computer rounding (SPY 1 September 2016). [4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf pp.259, 266-268): 'Up = ending above mid-range point, Down = ending below mid-range point'; 'Following a two-day downturn in a climbing market, we had one day where the market ended at the high ... we bought at the QQQ at the end of the day'; a 'yellow alert' is a gap DOWN open or a day ending below mid-range (or at the low); 'if the market ends below mid-range, we EXIT'; 'If the market gaps DOWN, it would be two yellow alerts in a row, so we would exit'; a gap UP day that ends strong clears the alert; 'You can reverse the procedure and do the same thing with negative momentum'. The book prints one worked example (QQQ, 8-20 Jan 2001) and no statistics. Printed, not choices: a gap 'even' day is not a gap down (the book's 12 Jan 2001: 'the market gaps even and ends down, which is a yellow alert' - the close is the alert), a gap-down day that ends strong clears itself (10 and 11 Jan), 'if the market gaps DOWN, it would be two yellow alerts in a row, so we would exit' (exit at the open). Unstated: (1) 'a climbing market' = the close above its 50-day simple average (a falling market, for the short side, below it); (2) 'a two-day downturn' = two lower closes in a row, and 'ended at the high' = a close in the top 20 percent of the day's range (the buy at that close is printed) (the short mirror: two higher closes, close in the bottom 20 percent, below the 50-day average); (3) a gap 'down' is an open below the previous close, and the book's 'may end the trade' after a gap-even alert is not coded; (4) one position at a time, a new setup only after the exit (with the default next-open exit a new setup can be bought at the close of the exit day; with fill = 1 the exit close itself may reverse), no profit target (the 10 percent profit-taking guideline, pdf p.262, is not coded). Adaptation: the book's Nasdaq-composite signal and QQQ trade are one daily series here (QQQ, or any stock, ETF or index with daily bars).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Market-momentum yellow alerts (QQQ example, run on any daily series): buy the strong close after a two-day pullback, exit on two alerts in a row", group: "Wolff · Trading on Momentum", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Following a two-day downturn in a climbing market, we had one day where the market ended at the high ... Let's pretend we bought at the QQQ at the end of the day\" (pdf p.267)",
            "X|a yellow alert is a gap DOWN open or a day ending below mid-range; \"if the market ends below mid-range, we EXIT\"; \"If the market gaps DOWN, it would be two yellow alerts in a row, so we would exit\" (pdf pp.267-268)",
            "F|\"You can reverse the procedure and do the same thing with negative momentum\" (pdf p.268); mid-range = the middle of the day's high-low range (pdf pp.259, 266)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("trmom_alert", "Momentum yellow alerts", "two alerts in a row exit")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("trend", "Climbing market: close above the n-day average (reading, not printed)", 50., 10., 200., 5.),
        p("near", "Ended at the high: top fraction of the day's range, percent (reading, not printed)", 20., 5., 50., 5.),
        p("down", "Two-day downturn: number of lower closes (printed two)", 2., 1., 5., 1.), crate::connors::fill_param()])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (nt, near, nd) = (g("trend", 50.).round().max(2.) as usize, g("near", 20.).max(0.) / 100., g("down", 2.).round().max(1.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, usize)> = None; // dir, entry bar, entry price, signal bar
    let mut pending = false;
    let close_fill = crate::connors::at_close(p);
    let mut free = 0usize; // no new entry while an exit is still waiting for its open
    let ok = |t: usize| [o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite());
    for t in from.max(nt).max(nd + 1)..=to {
        if !ok(t) || !ok(t - 1) { continue; }
        let mid = (h[t] + l[t]) / 2.;
        if let Some((d, e, ep, sg)) = pos {
            // "against" = the alert direction for this side: long -> gap down / close below mid; short -> gap up / close above mid
            let gap = if d > 0. { o[t] < c[t - 1] } else { o[t] > c[t - 1] };
            let weak = if d > 0. { c[t] < mid } else { c[t] > mid };
            let ex = if pending && gap { Some((o[t], "second yellow alert: gap open against the position")) }
                else if (pending || gap) && weak { Some((c[t], if pending { "second yellow alert: another close beyond mid-range" } else { "gap open then a close beyond mid-range" })) }
                else { None };
            // the gap exit is already at the open; a close reading is filled at the next open
            let ex = ex.and_then(|(px, why)| if close_fill || why == "second yellow alert: gap open against the position" { Some((t, px, why)) } else { crate::connors::next_real(x, t, to).map(|j| (j, o[j], why)) });
            if let Some((xi, px, why)) = ex {
                free = xi;
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: xi, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: sg, open: false, exits: vec![] });
                pos = None; pending = false;
            } else { pending = weak; }
        }
        if pos.is_none() && t >= free {
            let sma = c[t + 1 - nt..=t].iter().sum::<f64>() / nt as f64;
            let rng = h[t] - l[t];
            if rng > 0. && sma.is_finite() {
                let (lo, hi) = (|a: usize| (0..nd).all(|k| c[a - k] < c[a - k - 1]), |a: usize| (0..nd).all(|k| c[a - k] > c[a - k - 1]));
                let pos_in = (c[t] - l[t]) / rng;
                if c[t] > sma && lo(t - 1) && pos_in >= 1. - near { pos = Some((1., t, c[t], t)); pending = false; }
                else if c[t] < sma && hi(t - 1) && pos_in <= near { pos = Some((-1., t, c[t], t)); pending = false; }
            }
        }
    }
    if let Some((d, e, ep, sg)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: sg, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn run_bars(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let mut p = BTreeMap::new();
        p.insert("trend".to_string(), 10.);
        run(ID, &x, 0, r.len() - 1, &p).unwrap()
    }
    /// 12 rising bars, two lower closes, a day closing at its high (buy), then the book's alert sequence.
    fn base() -> Vec<(f64, f64, f64, f64)> {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..12).map(|i| { let b = 100. + i as f64; (b, b + 1., b - 1., b + 0.5) }).collect();
        v.push((111., 111.5, 109., 110.)); // lower close 1 (110 < 111.5)
        v.push((110., 110.5, 108., 109.)); // lower close 2
        v.push((109., 112., 108.5, 111.9)); // ends at the high (96% of the range) above the 10-day average: buy at 111.9
        v
    }
    #[test]
    fn two_alerts_in_a_row_exit_at_the_gap_open_and_a_strong_gap_down_day_clears() {
        let mut v = base();
        v.push((111., 114., 110., 113.5)); // gap down (open 111 < 111.9) but ends above mid: alert cleared
        v.push((114., 115., 112., 112.1)); // gap up, ends below mid (113.5): alert pending
        v.push((111., 113., 110., 112.)); // gap down open with an alert pending: exit at 111
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1., 14, 17));
        assert!((t[0].legs[0].px - 111.9).abs() < 1e-9 && (t[0].exit_px - 111.).abs() < 1e-9);
    }
    #[test]
    fn a_gap_down_day_that_closes_below_mid_exits_at_the_close_and_gap_even_is_no_alert() {
        let mut v = base();
        v.push((111.9, 113., 110., 111.)); // gap even, ends below mid 111.5: alert pending only
        v.push((111., 113., 110., 112.5)); // gap even again (open 111 = close 111), ends above mid: cleared
        v.push((113., 113.5, 109., 110.)); // gap up (open 113 > 112.5), ends below mid: pending
        v.push((111., 112., 108., 109.)); // not a gap down? open 111 > close 110: gap up; close below mid 110: second close below mid: exit at 109
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].exit_i, 18);
        assert!((t[0].exit_px - 109.).abs() < 1e-9, "{}", t[0].exit_px);
    }
    /// Dumps the card's trades on one ticker of us_data.csv (TRMOM_CSV, TRMOM_T, TRMOM_DUMP) for authors/catalog-1214/k4/trmom_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("TRMOM_CSV"), std::env::var("TRMOM_T"), std::env::var("TRMOM_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
