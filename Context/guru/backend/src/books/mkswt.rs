//! J.D. Markman, 'Swing Trading: Power Strategies to Cut Risk and Boost Profits' (Wiley 2003), chapter 1 'Terry Bedford: Price Is Everything' (the research share holds this chapter only,
//! 'Intro to TechAnalysis & Swing Trading'), the cup with handle, pdf pp.63-65. Book id `mkswt`. Lane K4 (catalogue-1214, D056546; lead audit 16 Dec 2026 found the rule, borderline).
//! The other patterns of the chapter are drawn by eye or have no exit and are not coded. Independent reference authors/conv-1123/k6-held/mkswt_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mkswt";
const ID: &str = "mkswt_cup";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book describes the cup with handle on daily stock charts; here the same numeric definition runs on daily bars of actual stocks, ETFs and indices (US and NSE), one per run (R4 #340).",
    basis: "J.D. Markman, Swing Trading ch.1 pdf pp.63-65; independent check authors/conv-1123/k6-held/mkswt_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices, R4 #1094] The book prints (pdf pp.63-65): 'a cup with handle is a rally to a new high, a decline of 20 percent to 50 percent over 8 to 12 weeks, a rally falling just short of making a new high, a second decline of 8 percent to 20 percent over one to four weeks, followed by a breakout to fresh new highs on strong volume'; 'most cup with handle patterns are completed over 9 to 16 weeks'; 'To swing-trade, place a buy stop order a fraction above the rim of the cup. ... Place a sell stop approximately 5 percent below the breakout'; the technical target 'is derived by adding the height of the cup portion of the pattern to the eventual breakout from the handle portion'. The book prints no result for the pattern. Unstated: (1) the first top is the highest high of its preceding 252 trading days ('a new high'); (2) how the points are located, using only the printed durations (week = 5 days): the first top is the highest high of the 80 bars (16 weeks) before the breakout bar ahead of the rim, the rim is the highest high of the last 20 bars (4 weeks) and nothing between the cup low and the breakout bar is above it, the cup low is the lowest low between the two tops, 40-60 bars after the first, and the handle low the lowest low after the rim, 5-20 bars after it; (3) 'falling just short' = the rim is below the first top and at most 5 percent under it; (4) 'a fraction above' = 0.1 percent. Engine conventions: a gap over the buy stop fills at the open, the 5 percent stop and the target (fill plus the cup height) are measured from the fill, a bar touching both exits at the stop, one position at a time, each rim once. 'Strong volume' is not used: it is unknown when a buy stop fills. Option close = 1 (default off): exit at the close when it is back below the rim, 'If the stock closes below this level (now support) for any reason, the pattern becomes invalid' (pdf p.65). 9 to 16 weeks is what 'most' patterns take, so the 80-bar limit is the span setting. Option target_pct (default off): sell that percent above the entry instead of at the cup height; O'Neil's selling rules are a 7-8 percent loss stop and 20-25 percent profit (stop 7.5, target_pct 20; R4 #1105).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Cup with handle: buy stop above the rim, 5 percent stop, cup-height target", group: "Markman · Swing Trading", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["SPX_CLOSE"], book: BOOK,
        rules: &[
            "F|\"a rally to a new high, a decline of 20 percent to 50 percent over 8 to 12 weeks, a rally falling just short of making a new high, a second decline of 8 percent to 20 percent over one to four weeks, followed by a breakout to fresh new highs\" (pdf p.63); 9 to 16 weeks in all (pdf p.64)",
            "E|\"To swing-trade, place a buy stop order a fraction above the rim of the cup\" (pdf p.65)",
            "X|\"Place a sell stop approximately 5 percent below the breakout\" (pdf p.65); target = the breakout plus the height of the cup (pdf p.64); option: a close back below the rim (pdf p.65)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mkswt_cup", "Cup with handle", "20-50 / 8-20 / 5 stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("high", "New-high lookback for the first top, days (reading)", 252., 60., 504., 21.), p("short", "Rim at most this percent under the first top (reading)", 5., 1., 20., 1.),
        p("offset", "Buy stop above the rim, percent (a fraction: reading)", 0.1, 0., 2., 0.05), p("stop", "Stop below the entry, percent (printed about 5)", 5., 1., 20., 0.5), p("span", "Longest pattern from the first top, bars (the book says most take 9-16 weeks)", 80., 45., 200., 5.),
        p("target_pct", "Sell this percent above the entry instead of at the cup height (0 = the cup-height target; O'Neil sell rules: 20, with stop 7.5; R4 #1105)", 0., 0., 50., 5.),
        p("close", "Also exit on a close back below the rim (1 = yes)", 0., 0., 1., 1.),
        p("market", "1 = buy only in a rising market: the S&P 500 closed above its 200-day average the day before (Navarro p.137)", 0., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let span = g("span", 80.).round().max(45.) as usize;
    let (close_exit, tp) = (g("close", 0.) >= 0.5, g("target_pct", 0.) / 100.);
    let (hl, short, off, stp) = (g("high", 252.).round().max(20.) as usize, g("short", 5.) / 100., g("offset", 0.1) / 100., g("stop", 5.) / 100.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let ok = |t: usize| [o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite());
    let argmax = |a: usize, b: usize| (a..=b).fold(a, |m, i| if h[i] > h[m] { i } else { m });
    let argmin = |a: usize, b: usize| (a..=b).fold(a, |m, i| if l[i] < l[m] { i } else { m });
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64, f64, usize)> = None; // entry bar, entry, stop, target, signal bar (rim)
    let mut used: Option<usize> = None;
    let first = from.max(hl + span);
    let market = if g("market", 0.) >= 0.5 { let Some(ix) = x.series("SPX_CLOSE") else { return Some(Vec::new()) }; Some(ix) } else { None };
    let rising = |t: usize| market.as_ref().map_or(true, |ix| t > 200 && ix[t - 1] > ix[t - 200..t].iter().sum::<f64>() / 200.);
    for t in first..=to {
        if !ok(t) { continue; }
        if pos.is_none() {
            let i3 = argmax(t - 20, t - 1); // the rim: top of the last four weeks
            let h3 = h[i3];
            let trig = h3 * (1. + off);
            if h[t] >= trig && rising(t) && used != Some(i3) && i3 + 5 < t && (t - span..t).all(ok) {
                let i1 = argmax(t - span, i3 - 1);
                let i2 = argmin((i1 + 1).min(i3 - 1), i3 - 1);
                let i4 = argmin(i3 + 1, t - 1);
                let (h1, l2, l4) = (h[i1], l[i2], l[i4]);
                let cup = (h1 - l2) / h1;
                let hand = (h3 - l4) / h3;
                let new_high = i1 >= hl && (i1 - hl..i1).all(|i| h[i] <= h1);
                if new_high && (0.20..=0.50).contains(&cup) && (40..=60).contains(&i2.saturating_sub(i1)) && h3 < h1 && h3 >= h1 * (1. - short)
                    && (i2 + 1..t).all(|i| h[i] <= h3) && (0.08..=0.20).contains(&hand) && (5..=20).contains(&(i4 - i3)) {
                    let ep = o[t].max(trig);
                    used = Some(i3);
                    pos = Some((t, ep, ep * (1. - stp), if tp > 0. { ep * (1. + tp) } else { ep + (h1 - l2) }, i3));
                }
            }
        }
        if let Some((e, ep, st, tg, sg)) = pos {
            let exit = if o[t] <= st && t > e { Some((o[t], "stop (gap at the open)")) }
                else if l[t] <= st { Some((st, "5 percent stop")) }
                else if o[t] >= tg && t > e { Some((o[t], "target (gap at the open)")) }
                else if h[t] >= tg { Some((tg, if tp > 0. { "percent target" } else { "cup-height target" })) }
                else if close_exit && c[t] < h[sg] { Some((c[t], "close back below the rim")) } else { None };
            if let Some((px, why)) = exit {
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: sg, open: false, exits: vec![] });
                pos = None;
            }
        }
    }
    if let Some((e, ep, _, _, sg)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: sg, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn run_hl(v: &[(f64, f64)]) -> Vec<Trade> { run_p(v, &BTreeMap::new()) }
    fn run_p(v: &[(f64, f64)], p: &Params) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 336, 1 + (i / 28) % 12, 1 + i % 28), open: (b.0 + b.1) / 2., high: b.0, low: b.1, close: (b.0 + b.1) / 2., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, p).unwrap()
    }
    /// 260 flat-rising bars, a top at 100, a 26-percent cup over 50 bars, a rim at 98, a 10-percent handle over 10 bars, a breakout bar.
    fn cup() -> Vec<(f64, f64)> {
        let mut v: Vec<(f64, f64)> = (0..260).map(|i| (60. + i as f64 * 0.1, 59. + i as f64 * 0.1)).collect();
        v.push((100., 99.)); // top 1
        for k in 1..=50 { let f = k as f64 / 50.; v.push((100. - 25. * f, 99. - 25. * f)); } // down to the cup low 74 (low)
        for k in 1..=15 { let f = k as f64 / 15.; v.push((75. + 23. * f, 74. + 23. * f)); } // up to the rim: high 98
        for k in 1..=10 { let f = k as f64 / 10.; v.push((98. - 9. * f, 97. - 9. * f)); } // handle low 88 (10 percent under the rim)
        v
    }
    #[test]
    fn cup_with_handle_buys_the_stop_above_the_rim_and_sells_the_cup_height_target() {
        let mut v = cup();
        v.push((98.5, 95.)); // breakout bar: high 98.5 >= 98 x 1.001 = 98.098 -> buy at 98.098
        v.push((120., 99.)); // high 120 >= 98.098 + (100 - 74) = 124.098? no
        v.push((126., 100.)); // high 126 >= 124.098 -> target
        let t = run_hl(&v);
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 98.098).abs() < 1e-6, "{}", t[0].legs[0].px);
        assert!((t[0].exit_px - 124.098).abs() < 1e-6 && t[0].reason == "cup-height target", "{} {}", t[0].exit_px, t[0].reason);
    }
    #[test]
    fn close_option_sells_a_close_back_below_the_rim() {
        let mut v = cup();
        v.push((98.5, 95.)); // fills 98.098, closes 96.75 under the rim 98
        v.push((126., 100.));
        let t = run_p(&v, &BTreeMap::from([("close".to_string(), 1.)]));
        assert!(t.len() == 1 && (t[0].exit_px - 96.75).abs() < 1e-6, "{}", t[0].exit_px);
    }
    #[test]
    fn fewer_than_252_prior_bars_give_no_trade_and_no_panic() {
        let v: Vec<(f64, f64)> = (0..120).map(|i| (100. + (i % 7) as f64, 90. + (i % 5) as f64)).collect();
        assert!(run_hl(&v).is_empty());
    }
    #[test]
    fn a_handle_deeper_than_twenty_percent_is_no_pattern() {
        let mut v = cup();
        let n = v.len();
        v[n - 1] = (79.0, 70.); // handle low 70 is 28.6 percent under the rim
        v.push((98.5, 90.));
        v.push((126., 100.));
        assert!(run_hl(&v).is_empty());
    }
    /// Dumps the card's trades on one ticker of us_data.csv (MKSWT_CSV, MKSWT_T, MKSWT_DUMP) for authors/conv-1123/k6-held/mkswt_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("MKSWT_CSV"), std::env::var("MKSWT_T"), std::env::var("MKSWT_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: c[6].parse().ok() });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let p: Params = ["span", "close"].iter().filter_map(|k| Some((k.to_string(), std::env::var(format!("MKSWT_{}", k.to_uppercase())).ok()?.parse().ok()?))).collect();
        let t = run(ID, &x, 0, r.len() - 1, &p).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
    #[test]
    fn the_percent_target_option_sells_that_far_above_the_entry() {
        let mut v = cup();
        v.push((98.5, 95.));
        v.push((120., 99.)); // high 120 >= 98.098 x 1.2 = 117.72; the cup-height target 124.098 is not reached
        let t = run_p(&v, &BTreeMap::from([("target_pct".to_string(), 20.), ("stop".to_string(), 7.5)]));
        assert_eq!((t.len(), t[0].reason.as_str()), (1, "percent target"));
        assert!((t[0].exit_px - t[0].legs[0].px * 1.2).abs() < 1e-9);
    }
}
