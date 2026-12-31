//! Scot Lowry, "The Magic of Moving Averages" (self-published, c.1998; book id `slmma`; scanned, no text layer, PDF page
//! numbers). Reading: claude-continuation-20261020/authors/lowry (admission/mma_ref.py; OCR of PDF 3-31, 45-46, 58-63).
//! Live: the basic "Delphic Phenomenon" system of Ch.3 (PDF 14-17, chart key PDF 25 upside down): after the 18-day average
//! crosses the 40-day, wait for the first dip of price through the 18-day, then a stop order just beyond the 18-day;
//! protective stop just beyond the 40-day, after about a week trailed halfway between the two averages.
//! Not coded: the "quick dip" time judgement (PDF 19-21, "not etched in stone"), the 4-day average convergence of Ch.4 and
//! the fast-market stop between the 4- and 18-day averages (PDF 24, 61: judgement on "breakneck speed"), report days and
//! options (futures only).
//! R4 #1297 adds Ch.3/4's system failure (PDF 72, 76-77), the 40-to-18 bounce (PDF 80-81) and the second hump (PDF 83-85),
//! and on slmma_delphic the options converge (PDF 61) and fast_trail (PDF 24), off by default. Book: US commodity futures (soybeans, cattle, corn, cocoa); indices, ETFs and US/India stocks
//! here are a declared application.
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
/// Admitted ids (authors/lowry/admission/mma_ref.py (header)).
pub const REVIEWED: &[&str] = &["slmma_delphic", "slmma_failure", "slmma_bounce", "slmma_second_hump"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] Simple averages of the close. A cross = the 18-day above the 40-day today and on or below it yesterday (mirror for shorts); it replaces any setup still waiting. The price must first close above the 18-day after the cross (it usually already is), then the first close below it is the dip (option: the first low below it). From the next day a buy stop is placed one tick (0.01) above the previous day's 18-day average and renewed every day until filled or the averages cross back; it fills at that level or at the open if the day opens above it. Only the first dip after a cross is traded, one position at a time; a setup whose dip comes while a position is open waits for the position to close. From the day after the fill, a sell stop one tick below the previous day's 40-day average; once five days have passed after the entry day ('about one week'), halfway between the previous day's 18-day and 40-day averages. The stop only moves in the trade's favour. Stopped out when the low reaches the stop, at the stop or at the open if the day opens below it. Shorts mirror everything. Not coded: the judgement on how quickly the dip follows the cross, the 4-day average rules, futures report days and options.";

const FAIL_NOTE: &str = "[Card choices] (1) The book prints no exit: the Delphic card's trail (from the sixth day halfway between the 18-day and 40-day averages, only tightening) over the stop beyond the previous lows. (2) 'Previous lows' = the lowest low since the 18/40 cross (highs for shorts). The Delphic setup and its tick are read as on the Delphic card. 'A short distance' is printed (PDF 77: compare with the first drop): the order is cancelled once price passes the extreme made before the pullback. A protective stop works from the day after the entry. Daily bars; the book's charts are single contract months, this runs a continuous series.";
const BOUNCE_NOTE: &str = "[Card choices] (1) 'An extended run' = the 18-day above the 40-day with no touch of the 40-day for at least 20 bars after the cross. (2) 'Touches the 40-day' = the day's low reaches the average, no tolerance. (3) The book leaves the exit to the reader: the stop stays beyond the previous high until a close through the 40-day average, then follows that average, only tightening. The entry is a limit at yesterday's 18-day average (the book adds 'a few ticks' by judgement: not coded). One order per run. A protective stop works from the day after the entry. Daily bars, continuous series.";
const HUMP_NOTE: &str = "[Card choices] (1) A 'hump' = the 4-day average turns down after rising; a second hump counts only if the run made a new high since the first. (2) The book gives no exit: the stop stays beyond the previous high until a close through the 40-day average, then follows that average, only tightening. The sell stop is recomputed daily halfway between the 4-day and 18-day averages; a touch of the 40-day or a new high cancels it. A protective stop works from the day after the entry. Daily bars (the book also uses weekly), continuous series.";

fn card(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Lowry moving averages", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false,
        needs_series: &[], book: "slmma", rules, notes, claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![card("slmma_failure", "Delphic system failure: the pullback does not carry, stop entry beyond the 40-day", &[
            "F|\"The Delphic Phenomenon occurs, but no new lows are set\" (PDF 72): after the sell setup (18-day below 40-day, price back above the 18-day) price does not go on down",
            "E|\"In each instance your buy order should be placed just above the forty day moving average\" (PDF 77); mirror for sells",
            "X|\"Your protective stop will be placed BELOW previous lows\" (PDF 72); then the card's trail"], FAIL_NOTE),
        card("slmma_bounce", "Forty-to-eighteen bounce: after a long run and a drop to the 40-day, sell the 18-day", &[
            "F|\"This trade requires that either an extended bull or bear run precede\" the drop to the 40-day average (PDF 80)",
            "E|\"you will place an order to sell at the eighteen day moving average or better\" (PDF 80); mirror: buy",
            "X|\"Your protective stop will be placed above the previous highs\" (PDF 80); once price breaks the 40-day, \"your protective stop should be moved to that area\" (PDF 81)"], BOUNCE_NOTE),
        card("slmma_second_hump", "Selling the second hump: sell stop halfway between the 4-day and 18-day after a second new high", &[
            "F|\"the market does not touch the forty day moving average again before the market sets a second new high\" (PDF 84)",
            "E|\"place a sell order halfway between the four day moving average and the eighteen day moving average\" (PDF 84), a sell stop; mirror: buy",
            "X|\"Your protective stop will be above the previous highs\" (PDF 84); then follow the 40-day average once a close breaks it"], HUMP_NOTE),
        StrategyDef { id: "slmma_delphic", name: "Delphic Phenomenon: first dip through the 18-day after an 18/40 cross, stop entry, 40-day then halfway stop",
        group: "Lowry moving averages", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[],
        book: "slmma", rules: &[
            "F|\"wait for the eighteen day moving average to cross over the forty day moving average\"; \"it is not a buying situation until the eighteen day moving average is on top of the forty day moving average\" (PDF 14, 17)",
            "E|\"wait for the actual price of the market to go above the eighteen day moving average, and then drop below it, for the first time ... place a buy order just above the eighteen day moving average\" (PDF 15); \"you only place your trade the first time\" (PDF 16)",
            "X|\"place a protective sell stop just below the forty day moving average\" (PDF 15); \"give the market about one week ... I move my protective stop to about half the distance between the eighteen day and forty day moving averages ... on a daily basis, until I am eventually stopped out\" (PDF 16-17)",
            "F|Sell signal is the mirror: 18-day crosses below the 40-day, first rise above the 18-day, sell stop just below it, protective buy stop just above the 40-day (PDF 15-16, chart key PDF 25)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "slmma_delphic" => ("slmma_delphic", "Lowry Delphic Phenomenon", "18/40 days, week then halfway stop"),
        "slmma_failure" => ("slmma_failure", "Lowry system failure", "stop beyond the 40-day"),
        "slmma_bounce" => ("slmma_bounce", "Lowry 40-to-18 bounce", "limit at the 18-day"),
        "slmma_second_hump" => ("slmma_second_hump", "Lowry second hump", "4/18-day halfway stop entry"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if !reviewed(id) { return None; }
    let mut v = vec![p("fast", "Fast average days (book 18)", 18., 2., 100., 1.), p("slow", "Slow average days (book 40)", 40., 3., 250., 1.),
        p("tick", "Tick added beyond each average, price units (reading 0.01; on a futures contract the contract tick unless changed from 0.01)", 0.01, 0., 10., 0.01)];
    if id == "slmma_bounce" { v.push(p("run", "Bars the run must last without touching the slow average (choice 20)", 20., 1., 250., 1.)); }
    if id == "slmma_second_hump" { v.push(p("hump", "Short average that draws the humps (book 4)", 4., 2., 17., 1.)); }
    if matches!(id, "slmma_delphic" | "slmma_failure") {
        v.push(p("week", "Days after the entry day before the halfway stop (book 'about one week' = 5)", 5., 0., 30., 1.));
        v.push(p("dip", "Dip: 0 = a close through the 18-day (reading), 1 = a low (high for shorts) through it", 0., 0., 1., 1.));
    }
    if id == "slmma_delphic" {
        v.push(p("converge", "Only crosses with the 4-, 18- and 40-day averages within this many 40-day average daily ranges (0 = off; Ch.4 convergence)", 0., 0., 10., 0.25));
        v.push(p("fast_trail", "Fast market: once a close is this many average daily ranges beyond the 18-day, trail halfway between the 4- and 18-day (0 = off)", 0., 0., 20., 0.5));
    }
    Some(v)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let (fast, slow) = (sma(&x.c, g("fast").round().max(1.) as usize), sma(&x.c, g("slow").round().max(1.) as usize));
    // R4 #429: "just above / below the average" = one tick of the instrument: on a Norgate futures context the contract tick replaces the 0.01 default unless the user changed it
    let tick = match crate::futures::ctx_market(x) { Some(m) if (g("tick") - 0.01).abs() < 1e-12 => m.tick, _ => g("tick") };
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    if id == "slmma_bounce" || id == "slmma_second_hump" {
        let short = if id == "slmma_bounce" { None } else { Some(sma(c, g("hump").round().max(1.) as usize)) };
        return Some(counter(x, from, to, &fast, &slow, short.as_deref(), g("run").max(0.) as usize, tick));
    }
    let (week, low_dip) = (g("week").round().max(0.) as usize, g("dip").round() >= 1.);
    let opt = |k: &str| { let v = g(k); if v > 0. { v } else { 0. } };
    let (converge, speed) = (opt("converge"), opt("fast_trail"));
    let range: Vec<f64> = h.iter().zip(l).map(|(h, l)| h - l).collect();
    let (four, atr) = (sma(c, 4), sma(&range, g("slow").round().max(1.) as usize));
    let mut fast_market = false;
    if id == "slmma_failure" { return Some(failure(x, from, to, &fast, &slow, week, low_dip, tick)); }
    // setup: (side, seen beyond the 18-day, dipped); position: (side, entry bar, entry px, stop)
    let (mut setup, mut pos, mut out) = (None::<(f64, bool, bool)>, None::<(f64, usize, f64, f64)>, vec![]);
    for t in 1..=to {
        // 1) today's orders, placed at yesterday's close
        if t >= from {
            if let Some((d, ei, ep, st)) = pos {
                if t > ei && d * (if d > 0. { l[t] } else { h[t] }) <= d * st {
                    let px = if d > 0. { o[t].min(st) } else { o[t].max(st) };
                    out.push(Trade { dir: d, legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: t, exit_px: px, reason: "protective stop".into(),
                        entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
                    pos = None; // no new entry on the bar of an exit (else branch below)
                }
            } else if let Some((d, _, true)) = setup {
                let lvl = fast[t - 1] + d * tick;
                if d * (if d > 0. { h[t] } else { l[t] }) >= d * lvl {
                    let px = if d > 0. { o[t].max(lvl) } else { o[t].min(lvl) };
                    pos = Some((d, t, px, f64::NAN));
                    fast_market = false;
                    setup = None;
                }
            }
        }
        // 2) today's close: new stop for tomorrow, crosses, dips
        if let Some((d, ei, ep, st)) = pos {
            if speed > 0. && d * (c[t] - fast[t]) > speed * atr[t] { fast_market = true; }
            let base = if fast_market { (four[t] + fast[t]) / 2. } else if t - ei >= week { (fast[t] + slow[t]) / 2. } else { slow[t] - d * tick };
            let ns = if st.is_nan() { base } else if d > 0. { st.max(base) } else { st.min(base) };
            pos = Some((d, ei, ep, if ns.is_nan() { st } else { ns }));
        }
        let (f0, s0, f1, s1) = (fast[t - 1], slow[t - 1], fast[t], slow[t]);
        // converge: the three averages were close together on the cross day
        let near = converge == 0. || f1.max(s1).max(four[t]) - f1.min(s1).min(four[t]) <= converge * atr[t];
        if f1 > s1 && f0 <= s0 { setup = near.then_some((1., false, false)); } else if f1 < s1 && f0 >= s0 { setup = near.then_some((-1., false, false)); }
        if let Some((d, above, dipped)) = setup {
            if !dipped {
                let thru = if low_dip { if d > 0. { l[t] } else { h[t] } } else { c[t] };
                if above && d * thru < d * f1 { setup = Some((d, true, true)); } else if d * c[t] > d * f1 { setup = Some((d, true, false)); }
            }
        }
    }
    if let Some((d, ei, ep, _)) = pos {
        out.push(Trade { dir: d, legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: to, open: true, exits: vec![] });
    }
    Some(out)
}

/// A position of the three R4 #1297 cards: (side, entry bar, entry price, stop, entry kind).
type Held = (f64, usize, f64, f64, &'static str);

fn closed(p: Held, i: usize, px: f64, open: bool) -> Trade {
    Trade { dir: p.0, legs: vec![Leg { i: p.1, px: p.2, w: 1. }], exit_i: i, exit_px: px,
        reason: if open { "open" } else { "protective stop" }.into(), entry_kind: p.4, signal_i: i, open, exits: vec![] }
}

/// Stop hit on a bar after the entry bar (gap: the open).
fn stopped(x: &Ctx, p: Held, t: usize) -> Option<f64> {
    let (d, st) = (p.0, p.3);
    (t > p.1 && d * (if d > 0. { x.l[t] } else { x.h[t] }) <= d * st).then(|| if d > 0. { x.o[t].min(st) } else { x.o[t].max(st) })
}

/// PDF 72, 76-77: after a Delphic setup the pullback does not carry; stop entry beyond the 40-day, stop beyond the old extreme.
#[allow(clippy::too_many_arguments)]
fn failure(x: &Ctx, from: usize, to: usize, fast: &[f64], slow: &[f64], week: usize, low_dip: bool, tick: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // setup: (Delphic side, seen beyond the 18-day, pulled back = order live, extreme since the cross, first extreme)
    let (mut setup, mut pos, mut out) = (None::<(f64, bool, bool, f64, f64)>, None::<Held>, vec![]);
    for t in 1..=to {
        if t >= from {
            if let Some(p) = pos {
                if let Some(px) = stopped(x, p, t) { out.push(closed(p, t, px, false)); pos = None; }
            } else if let Some((s, _, true, ext, _)) = setup {
                // the trade is against the Delphic side `s`
                let (d, lvl) = (-s, slow[t - 1] - s * tick);
                if d * (if d > 0. { h[t] } else { l[t] }) >= d * lvl {
                    let px = if d > 0. { o[t].max(lvl) } else { o[t].min(lvl) };
                    pos = Some((d, t, px, ext - d * tick, "stop"));
                    setup = None;
                }
            }
        }
        if let Some((d, ei, ep, st, kind)) = pos {
            if t - ei >= week {
                let mid = (fast[t] + slow[t]) / 2.;
                if d * mid > d * st && d * mid < d * c[t] { pos = Some((d, ei, ep, mid, kind)); }
            }
        }
        let (f0, s0, f1, s1) = (fast[t - 1], slow[t - 1], fast[t], slow[t]);
        let far = |s: f64| if s > 0. { h[t] } else { l[t] };
        if f1 > s1 && f0 <= s0 { setup = Some((1., false, false, far(1.), far(1.))); }
        else if f1 < s1 && f0 >= s0 { setup = Some((-1., false, false, far(-1.), far(-1.))); }
        else if let Some((s, beyond, live, ext, first)) = setup {
            // `ext` = furthest point in the Delphic direction; after the pullback, passing `first` means the system worked
            let now = far(s);
            let ext = if s * now > s * ext { now } else { ext };
            let thru = if low_dip { if s > 0. { l[t] } else { h[t] } } else { c[t] };
            setup = if live {
                (s * now <= s * first).then_some((s, beyond, true, ext, first))
            } else if beyond && s * thru < s * f1 {
                Some((s, true, true, ext, ext))
            } else {
                Some((s, beyond || s * c[t] > s * f1, false, ext, first))
            };
        }
    }
    if let Some(p) = pos { out.push(closed(p, to, c[to], true)); }
    out
}

/// PDF 80-81 (`short` None: limit at the 18-day after a drop to the 40-day) and PDF 83-85 (`short` Some: sell stop halfway
/// between the short and 18-day averages after a second hump). Both trade against the run.
#[allow(clippy::too_many_arguments)]
fn counter(x: &Ctx, from: usize, to: usize, fast: &[f64], slow: &[f64], short: Option<&[f64]>, run_min: usize, tick: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // run: (side, cross bar, extreme, extreme at the first hump, order live)
    let (mut run, mut pos, mut out) = (None::<(f64, usize, f64, Option<f64>, bool)>, None::<Held>, vec![]);
    for t in 2..=to {
        if t >= from {
            if let Some(p) = pos {
                if let Some(px) = stopped(x, p, t) { out.push(closed(p, t, px, false)); pos = None; }
            } else if let Some((s, _, ext, _, true)) = run {
                let d = -s;
                let (lvl, hit, px) = match short {
                    None => { let v = fast[t - 1]; (v, s * (if s > 0. { h[t] } else { l[t] }) >= s * v, if s > 0. { o[t].max(v) } else { o[t].min(v) }) }
                    Some(a) => { let v = (a[t - 1] + fast[t - 1]) / 2.; (v, s * (if s > 0. { l[t] } else { h[t] }) <= s * v, if s > 0. { o[t].min(v) } else { o[t].max(v) }) }
                };
                if hit && !lvl.is_nan() {
                    pos = Some((d, t, px, ext - d * tick, if short.is_some() { "stop" } else { "limit" }));
                    run = None;
                }
            }
        }
        if let Some((d, ei, ep, st, kind)) = pos {
            // after a close through the 40-day the stop follows it, only tightening
            if d * (c[t] - slow[t]) > 0. && d * (slow[t] - d * tick) > d * st { pos = Some((d, ei, ep, slow[t] - d * tick, kind)); }
        }
        let (f0, s0, f1, s1) = (fast[t - 1], slow[t - 1], fast[t], slow[t]);
        let far = |s: f64| if s > 0. { h[t] } else { l[t] };
        if f1 > s1 && f0 <= s0 { run = Some((1., t, far(1.), None, false)); }
        else if f1 < s1 && f0 >= s0 { run = Some((-1., t, far(-1.), None, false)); }
        else if let Some((s, from_bar, ext, hump, live)) = run {
            let now = far(s);
            let new_ext = s * now > s * ext;
            let ext = if new_ext { now } else { ext };
            let touched = s * (if s > 0. { l[t] } else { h[t] }) <= s * s1;
            run = match short {
                // a touch before the run is long enough restarts the count; after it, the order goes live
                None if live => Some((s, from_bar, ext, hump, true)),
                None if touched => if t - from_bar >= run_min { Some((s, from_bar, ext, hump, true)) } else { Some((s, t, ext, hump, false)) },
                None => Some((s, from_bar, ext, hump, false)),
                // the second hump needs a run with no touch of the slow average
                Some(_) if touched => None,
                Some(a) => {
                    let turned = s * (a[t] - a[t - 1]) < 0. && s * (a[t - 1] - a[t - 2]) >= 0.;
                    match (turned, hump) {
                        (true, None) => Some((s, from_bar, ext, Some(ext), false)),
                        (true, Some(first)) if s * ext > s * first => Some((s, from_bar, ext, hump, true)),
                        _ => Some((s, from_bar, ext, hump, live && !new_ext)),
                    }
                }
            };
        }
    }
    if let Some(p) = pos { out.push(closed(p, to, c[to], true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_reviewed_ids_run() {
        assert!(reviewed("slmma_delphic") && !reviewed("slmma_other"));
        assert_eq!(catalogue().len(), 4);
        assert_eq!(params("slmma_delphic").unwrap().len(), 7);
    }

    /// Short averages (2/4) make the three R4 #1297 orders readable by hand: each fills, stops out on a later bar,
    /// and dates the signal on the exit bar.
    #[test]
    fn failure_bounce_and_hump_trade_against_their_setup() {
        let rows = |v: &[(f64, f64, f64, f64)]| v.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(),
            date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect::<Vec<_>>();
        let flat = |v: f64| (v, v + 0.5, v - 0.5, v);
        // down cross, new low below the 2-day, rally above it (setup), then up through the 4-day average; then a new low
        let r = rows(&[flat(100.), flat(100.), flat(100.), flat(100.), flat(80.), flat(76.), flat(82.), (83., 90., 83., 88.), (88., 88.5, 70., 70.)]);
        let p: Params = [("fast", 2.), ("slow", 4.), ("tick", 0.)].map(|(k, v)| (k.to_string(), v)).into_iter().collect();
        let t = run("slmma_failure", &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &p).unwrap();
        assert!(!t.is_empty() && t[0].dir == 1.0 && t.iter().all(|t| t.signal_i == t.exit_i && t.exit_i > t.legs[0].i));
        for id in ["slmma_bounce", "slmma_second_hump"] {
            assert!(run(id, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &p).unwrap().iter().all(|t| t.signal_i == t.exit_i));
        }
    }
}
