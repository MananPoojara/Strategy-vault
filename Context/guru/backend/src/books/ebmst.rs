//! Edward (Ed) Burke, "How I Won: Making Money in Stock Trends" (Big Wednesday Capital Management, 2009, CNBC Million
//! Dollar Challenge e-book; book id `ebmst`; printed page = PDF page - 3). Reading: claude-continuation-20261020/authors/
//! burke (admission/hiw_ref.py). Live: the 3-6-18 exponential average continuation system of Ch.5 "Basic System Rules"
//! (p.23; logic Ch.3-4 p.10-22): buy when the 3-day EMA crosses above the 6-day EMA while the 6-day is above the 18-day,
//! sell when the 3 crosses back below the 6; the short side is the mirror. Not coded: the
//! IBD RS 99 / float screens (ranking data not held), the other EMA suites (5-10-50, 3-13-39, 5-20-100) are options only
//! by length. Second card `ebmst_tut_continuation`: Tutorial #1 entry, Tutorial #3 bounce test, Tutorial #5 trade
//! management (added 7 Dec 2026, lane K3, Q576; reference authors/conv-1123/K3/Q576/ref.py). Book: US stocks on daily charts (CAT, IBM); indices, ETFs and US/India stocks here are a declared application.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::tilma::ema;
/// Admitted ids (authors/burke/admission/hiw_ref.py (header)).
pub const REVIEWED: &[&str] = &["ebmst_ema_3_6_18", "ebmst_tut_continuation"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] EMA alpha = 2/(n+1), started at the first close the vault holds (full history warms it; the book does not give a start value). Cross above = today's 3-EMA above the 6-EMA after yesterday's at or below it (below: the mirror). The 6-versus-18 test is read on the cross day. The book gives no order type: signals are taken at the close and filled at the next day's open (fill 1 = the signal close). A cross down exits a long and, when the 6-EMA is below the 18-EMA, opens the short at the same price (and the mirror). A signal on the last bar is not filled; a position still open on the last bar is marked at its close. No stop or target: the tutorials' breakeven management is not in this e-book.";

const TUT_NOTE: &str = "[Declared readings] EMA alpha = 2/(n+1) from the first close held. Bounce = a bar of the counter-trend (from the 3 crossing under the 6 up to the bar before the trigger) whose low reaches the 18 EMA; one or two such bars, consecutive (one bounce). The stop entry is good for the next day only [book silent] and fills at the worse of the open and the stop price. Targets are measured from the fill. On the entry day only the protective stop is tested; on later days the stop is tested before a target. A swing low is a bar with a lower low than both neighbours, acted on at the close of the first later day whose high exceeds the highest high from entry up to the bar before it. [Adaptation] The weekly Dow filter is read on the market benchmark (SPX for US, NIFTY 50 for India), as the weekly chart stands at the signal close (forming week included). [Not coded] IBD relative-strength 99 stock screen (ranking data not held), trailing under bars that break horizontal levels (levels not defined), chart-pattern setups, and the optional alternative exits. UNVERIFIED: the tutorials print chart examples, no trade list.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "ebmst_ema_3_6_18", name: "3-6-18 EMA continuation: 3 crosses the 6 on the side of the 18, exit on the cross back", group: "Burke stock trends",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "ebmst",
        rules: &["F|\"For the exact system supplied by this eBook, we will use the 3 EMA. The SHORT TERM TREND will use the 6 EMA ... the LONG TERM TREND EMA is 18 (3 x 6 = 18)\" (p.10)",
            "E|\"Enter LONG (Buy) when the 3 EMA crosses above the 6 EMA in an established UP TREND (the 6 EMA is trading above the 18 EMA).\" (p.23)",
            "X|\"CLOSE (exit) the LONG position when the PRICE EMA crosses BELOW the SHORT TERM EMA ... Exit when the 3 EMA crosses BELOW the 6 EMA.\" (p.23)",
            "E|\"Enter SHORT (Sell) when the 3 EMA crosses below the 6 EMA in an established DOWN TREND (the 6 EMA is trading below the 18 EMA).\" (p.23)",
            "X|\"Exit when the 3 EMA crosses ABOVE the 6 EMA.\" (short exit, p.23)"],
        notes: NOTE, claim: None },
    StrategyDef { id: "ebmst_tut_continuation", name: "3x6 continuation after an 18-EMA bounce: stop entry, sell 1/3 at 1R, rest at 3R", group: "Burke stock trends",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "ebmst",
        rules: &["F|\"Wait for a pullback from a high after a strong uptrend. The 3 EMA should cross over the 6 EMA DOWN ... Ensure the trend is strong (both 3 and 6 EMAs are trading above the 18 EMA)\" (Tutorial #1 steps 2-3)",
            "F|\"CONFINE YOUR ENTRIES TO ONLY THOSE WHICH INCLUDE A 1 or 2-BAR BOUNCE ON YOUR LONGEST EMA PRIOR TO THE 3 RE-CROSSING THE 6\" (Tutorial #3)",
            "E|\"Enter LONG when the 3 EMA crosses UP over the 6 EMA. Enter a BUYSTOP 0.01 above the high of the trigger bar\" (Tutorial #1 step 4); shorts reversed",
            "F|\"Perform steps 1 through 4 when the 3 EMA is trading over the 6 EMA on a WEEKLY CHART of the DOW\" (Tutorial #1 step 5)",
            "X|\"SELLSTOP 0.01 below the lowest price of your TRIGGER BAR\"; TRIGGER BAR HIGH - LOW = MAXIMUM RISK (Tutorial #5 step 1)",
            "X|At a profit of 1 x maximum risk sell 1/3 and move the stop to 0.01 below the entry bar low; at 3 x maximum risk close the remaining 2/3 (Tutorial #5 steps 2-3)",
            "X|\"Place trailing stops 0.01 below any swing low bars (pullbacks) where price resumes trend and makes higher high\" (Tutorial #5, trailing stops)"],
        notes: TUT_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { "ebmst_ema_3_6_18" => Some(("ebmst_ema_3_6_18", "Burke 3-6-18 EMA continuation", "3 / 6 / 18")),
        "ebmst_tut_continuation" => Some(("ebmst_tut_continuation", "Burke tutorial 18-EMA bounce continuation", "1R / 3R")), _ => None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "ebmst_ema_3_6_18" => Some(vec![p("side", "Sides: 0 = long and short (book), 1 = long only, 2 = short only", 0., 0., 2., 1.),
            p("fast", "Price EMA (book 3)", 3., 1., 20., 1.), p("mid", "Short-term trend EMA (book 6)", 6., 2., 50., 1.),
            p("slow", "Long-term trend EMA (book 18 = 3 x 6)", 18., 3., 200., 1.),
            p("fill", "Fill: 0 = next day's open, 1 = signal close [book silent]", 0., 0., 1., 1.)]),
        "ebmst_tut_continuation" => Some(vec![p("side", "Sides: 0 = long and short (book), 1 = long only, 2 = short only", 0., 0., 2., 1.),
            p("market", "Weekly market filter: 1 = on (book), 0 = off", 1., 0., 1., 1.),
            p("bounce", "Most consecutive bars in the one bounce on the 18 EMA (book 2)", 2., 1., 10., 1.),
            p("t1", "First target in maximum-risk units, sells 1/3 (book 1)", 1., 0.5, 5., 0.5),
            p("t2", "Final target in maximum-risk units (book 3)", 3., 1., 10., 0.5),
            p("trail", "Swing-low trailing stop: 1 = on (book), 0 = off", 1., 0., 1., 1.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("3 EMA crossed back over the 6 EMA", "{fast} EMA crossed back over the {mid} EMA")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    if id == "ebmst_tut_continuation" { return Some(tutorial(x, from, to, p, &schema)); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let u = |k: &str| g(k).round().max(1.) as usize;
    let side = g("side").round() as i64;
    let at_close = g("fill").round() >= 1.;
    let (f, m, s) = (ema(&x.c, u("fast")), ema(&x.c, u("mid")), ema(&x.c, u("slow")));
    let kind = if at_close { "close" } else { "open" };
    let fill = |t: usize| if at_close { (t, x.c[t]) } else { (t + 1, x.o[t + 1]) };
    let (mut out, mut cur) = (vec![], None::<(f64, usize, f64)>);
    for t in from.max(1)..to {
        let up = f[t] > m[t] && f[t - 1] <= m[t - 1];
        let dn = f[t] < m[t] && f[t - 1] >= m[t - 1];
        if let Some((d, ei, ep)) = cur {
            if (d > 0. && dn) || (d < 0. && up) {
                let (xi, xp) = fill(t);
                out.push(Trade { dir: d, legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: "3 EMA crossed back over the 6 EMA".into(),
                    entry_kind: kind, signal_i: t, open: false, exits: vec![] });
                cur = None;
            }
        }
        if cur.is_none() {
            let (xi, xp) = fill(t);
            if up && m[t] > s[t] && side != 2 { cur = Some((1., xi, xp)); }
            else if dn && m[t] < s[t] && side != 1 { cur = Some((-1., xi, xp)); }
        }
    }
    if let Some((d, ei, ep)) = cur {
        out.push(Trade { dir: d, legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: kind, signal_i: to, open: true, exits: vec![] });
    }
    Some(out)
}

/// Monday-based week number of an ISO date.
fn week(d: &str) -> i64 {
    let n = |a: usize, b: usize| d.get(a..b).and_then(|v| v.parse::<i64>().ok()).unwrap_or(1);
    let (y, m, dd) = (n(0, 4), n(5, 7), n(8, 10));
    let (y, m) = if m <= 2 { (y - 1, m + 12) } else { (y, m) };
    (365 * y + y / 4 - y / 100 + y / 400 + (153 * (m - 3) + 2) / 5 + dd - 719469 + 3).div_euclid(7)
}

/// Per bar: sign of (3 EMA - 6 EMA) on the benchmark's weekly chart as it stands at that day's close: completed weeks
/// plus the forming week at its latest close (0 = no completed week yet).
fn weekly_market(x: &Ctx) -> Vec<f64> {
    let (mut closes, mut cur, mut last) = (Vec::<f64>::new(), None::<i64>, f64::NAN);
    x.r.iter().enumerate().map(|(i, r)| {
        let w = week(&r.date);
        if cur.is_some_and(|c| c != w) && last.is_finite() {
            closes.push(last);
            last = f64::NAN;
        }
        cur = Some(w);
        if x.bench_c[i].is_finite() { last = x.bench_c[i]; }
        if closes.is_empty() { return 0.; }
        if last.is_finite() { closes.push(last); }
        let (a, b) = (ema(&closes, 3), ema(&closes, 6));
        let d = a[a.len() - 1] - b[b.len() - 1];
        if last.is_finite() { closes.pop(); }
        if d > 0. { 1. } else if d < 0. { -1. } else { 0. }
    }).collect()
}

/// Tutorials #1, #3 and #5. Shorts are the mirror: prices are negated so one long-side rule serves both.
fn tutorial(x: &Ctx, from: usize, to: usize, p: &Params, schema: &[ParamDef]) -> Vec<Trade> {
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let (side, use_mkt, trail) = (g("side").round() as i64, g("market") >= 0.5, g("trail") >= 0.5);
    let (most, t1, t2) = (g("bounce").round() as usize, g("t1"), g("t2"));
    let (f, m, s) = (ema(&x.c, 3), ema(&x.c, 6), ema(&x.c, 18));
    let mkt = weekly_market(x);
    let hi = |d: f64, i: usize| if d > 0. { x.h[i] } else { -x.l[i] };
    let lo = |d: f64, i: usize| if d > 0. { x.l[i] } else { -x.h[i] };
    // trigger: d-ward re-cross with both averages beyond the 18, after a counter-trend that bounced on the 18
    let setup = |d: f64, t: usize| -> bool {
        if !(d * (f[t] - m[t]) > 0. && d * (f[t - 1] - m[t - 1]) <= 0. && d * (f[t] - s[t]) > 0. && d * (m[t] - s[t]) > 0.) { return false; }
        if use_mkt && mkt[t] != d { return false; }
        let mut k = t - 1;
        // the touching bars are one consecutive bounce: count, and first/last touching index
        let (mut touches, mut first, mut end) = (0, 0, 0);
        while k > 0 && d * (f[k] - m[k]) <= 0. {
            if lo(d, k) <= d * s[k] {
                if touches == 0 { end = k; }
                first = k;
                touches += 1;
            }
            if d * (f[k - 1] - m[k - 1]) > 0. { return touches >= 1 && touches <= most && end - first + 1 == touches; }
            k -= 1;
        }
        false
    };
    let mut out = vec![];
    let mut t = from.max(1);
    while t < to {
        let Some(d) = [1., -1.].into_iter().find(|&d| side != if d > 0. { 2 } else { 1 } && setup(d, t)) else { t += 1; continue };
        let (trig, risk) = (hi(d, t) + 0.01, hi(d, t) - lo(d, t));
        let e = t + 1;
        if hi(d, e) < trig || risk <= 0. { t += 1; continue; }
        let entry = trig.max(d * x.o[e]); // signed price
        let mut stop = lo(d, t) - 0.01;
        let (mut left, mut exits, mut why) = (1.0_f64, Vec::<(usize, f64, f64)>::new(), String::new());
        for i in e..=to {
            let open = d * x.o[i];
            // R4 #934: a target the open has passed fills at the open, before the stop is tested
            if i > e && open > stop {
                if left > 0.9 && open >= entry + t1 * risk {
                    exits.push((i, x.o[i], 1. / 3.));
                    left -= 1. / 3.;
                    stop = stop.max(lo(d, e) - 0.01);
                }
                if left < 0.9 && open >= entry + t2 * risk {
                    exits.push((i, x.o[i], left));
                    why = "final target".into();
                    left = 0.;
                    break;
                }
            }
            if lo(d, i) <= stop {
                exits.push((i, d * if i == e { stop } else { stop.min(open) }, left));
                why = "stop".into();
                left = 0.;
                break;
            }
            if i > e {
                if left > 0.9 && hi(d, i) >= entry + t1 * risk {
                    exits.push((i, d * open.max(entry + t1 * risk), 1. / 3.));
                    left -= 1. / 3.;
                    stop = stop.max(lo(d, e) - 0.01);
                }
                if left < 0.9 && hi(d, i) >= entry + t2 * risk {
                    exits.push((i, d * open.max(entry + t2 * risk), left));
                    why = "final target".into();
                    left = 0.;
                    break;
                }
                if trail {
                    for k in e + 1..i {
                        if lo(d, k) < lo(d, k - 1) && lo(d, k) < lo(d, k + 1) {
                            let before = (e..k).map(|j| hi(d, j)).fold(f64::NEG_INFINITY, f64::max);
                            if hi(d, i) > before { stop = stop.max(lo(d, k) - 0.01); }
                        }
                    }
                }
            }
        }
        let open = left > 0.;
        if open { exits.push((to, x.c[to], left)); why = "open".into(); }
        let exit_i = exits[exits.len() - 1].0;
        let exit_px = exits.iter().map(|z| z.1 * z.2).sum::<f64>();
        if exits.len() == 1 { exits.clear(); }
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: d * entry, w: 1. }], exit_i, exit_px, reason: why, entry_kind: "stop", signal_i: exit_i, open, exits });
        if open { break; }
        t = exit_i.max(t + 1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn hand_checked_continuation_trades() {
        // EMAs start at the first close. Bar 1: 3 crosses above 6 with 6 above 18 -> buy bar 2's open (11.75); bar 18:
        // 3 (19.27) under 6 (19.51) -> sell bar 19's open; bar 26: 3 back above 6 but 6 (13.47) under 18 (14.55) -> no
        // long; bar 27: 3 crosses under 6 with 6 under 18 -> short bar 28's open (4.75), still open on the last bar.
        let cl = [10., 11., 12., 13., 14., 15., 16., 17., 18., 19., 20., 19., 18., 19., 20., 21., 22., 20., 18., 16., 14., 12., 10., 11., 9., 8., 20., 6., 5., 5.];
        let r: Vec<Row> = cl.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2020-02-{:02}", i + 1), open: c - 0.25, high: c + 1., low: c - 1., close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("ebmst_ema_3_6_18", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let got: Vec<_> = t.iter().map(|z| (z.dir, z.legs[0].i, z.legs[0].px, z.signal_i, z.exit_i, z.exit_px, z.open)).collect();
        assert_eq!(got, vec![(1., 2, 11.75, 18, 19, 15.75, false), (-1., 28, 4.75, 29, 29, 5., true)]);
        assert!(run("ebmst_x", &x, 0, r.len() - 1, &Params::new()).is_none());
    }
    #[test]
    fn tutorial_bounce_stop_entry_and_scale_out() {
        // a steady rise, a three-bar dip whose last low reaches the 18 EMA, then the re-cross and a rally
        let mut cl: Vec<f64> = (0..30).map(|i| 100. + i as f64).collect();
        cl.extend([127., 125., 124., 130., 133., 136., 139., 142., 145., 148.]);
        let mut r: Vec<Row> = cl.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: c - 0.5, high: c + 1., low: c - 1., close: c, volume: None }).collect();
        r[32].low = 117.;
        let x = Ctx::new(&r, &r, &[]);
        let p: Params = [("market".to_string(), 0.)].into_iter().collect();
        let t = run("ebmst_tut_continuation", &x, 0, r.len() - 1, &p).unwrap();
        assert_eq!(t.len(), 1);
        let z = &t[0];
        // trigger bar 33 (high 131, low 129): buy stop 131.01, filled at bar 34's open 132.5; risk 2: targets 134.5 and 138.5
        assert_eq!((z.dir, z.legs[0].i, z.legs[0].px, z.reason.as_str()), (1., 34, 132.5, "final target"));
        let got: Vec<_> = z.exits.iter().map(|e| (e.0, (e.1 * 100.).round() / 100.)).collect();
        assert_eq!(got, vec![(35, 135.5), (36, 138.5)]);
    }
    #[test]
    fn a_target_passed_at_the_open_fills_before_the_stop() {
        // same setup, but bar 36 opens over the 138.5 target and falls through the stop
        let mut cl: Vec<f64> = (0..30).map(|i| 100. + i as f64).collect();
        cl.extend([127., 125., 124., 130., 133., 136., 139.]);
        let mut r: Vec<Row> = cl.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: c - 0.5, high: c + 1., low: c - 1., close: c, volume: None }).collect();
        r[32].low = 117.;
        (r[36].open, r[36].high, r[36].low) = (140., 141., 100.);
        let x = Ctx::new(&r, &r, &[]);
        let p: Params = [("market".to_string(), 0.)].into_iter().collect();
        let t = run("ebmst_tut_continuation", &x, 0, r.len() - 1, &p).unwrap();
        assert_eq!((t[0].exits.last().map(|e| (e.0, e.1)), t[0].reason.as_str()), (Some((36, 140.)), "final target"));
    }
}


// Instrument admission: Edward Burke 2026-10-29 (lane K1) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/burke/admission/hiw_ref.py (header)); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="ebmst" && crate::books::ebmst::reviewed(def.id),
    label: "Ed Burke shows the 3-6-18 EMA system on US stocks (IBM, CAT); runs on indices, ETFs and other US/India stocks are a declared application, not the author's test.",
    basis: "Edward Burke, How I Won: Making Money in Stock Trends (2009), Ch.3-5 p.10-23; email Tutorials #1, #3, #5",
};
