//! Marc Rivalland, "Marc Rivalland on Swing Trading" (catalogue row D044396): the point-and-figure signals and the two ways of
//! combining them with swing charts (R4 #1055 rows 866, 871-874). Lane K4, 28 Dec 2026. Column engine of pnf.rs,
//! swing chart of rvsw.rs.
use super::dotip::{level, level_low, price_of};
use super::pnf::{davis_level, ext, opp, step, Col};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

const IDS: [&str; 5] = ["rvpnf_bullish_signal", "rvpnf_high_pole", "rvpnf_shakeout", "rvpnf_index_filter", "rvpnf_integrated"];
const BOOK: &str = super::rvsw::BOOK;

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, dir: &'static str, status: Status, notes: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Point-and-figure patterns (3-box)",
        session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(IDS[0], "Rivalland bullish / bearish signal: rising highs and lows over five or more columns", "Long/Short", Status::Live, "R4 #1055. Rivalland's 3-box point-and-figure chart of daily highs and lows. Trades match an independent reference on SPX, NDX and SPY; printed results have not been compared. [2 counted unstated choices] (1) the box sizes are Dorsey's standard ladder (the book picks a box per chart); (2) the position is closed on the opposite simple signal.", &[
            "E|Buy a double top whose column and the one before it each made a higher high, with rising lows: 5 columns or more (pdf p.112-113, 133); short mirror",
            "X|out on the opposite simple signal (our reading)"]),
        d(IDS[1], "Rivalland high pole: sell short in a downtrend when more than half of a tall X column is given back", "Short", Status::NotTestable("Held (R4 #339 / #1366): coded and reference-checked, over the limit of 4. [6 counted unstated choices] (1) the box sizes are Dorsey's standard ladder (the book picks a box per chart); (2) the position is closed on the opposite simple signal; (3) the stop is one box above the pole's top (pdf p.134: no good place for one); (4) downtrend = the share's own swing chart points down; (5) complex swings are not coded in the swing chart (rvsw_swing_chart note, reading 1); (6) the swing chart has no trend until the first breach of a confirmed swing point."), "R4 #1055. Rivalland's 3-box point-and-figure chart of daily highs and lows. Trades match an independent reference on SPX, NDX and SPY; printed results have not been compared. [6 counted unstated choices] (1) the box sizes are Dorsey's standard ladder (the book picks a box per chart); (2) the position is closed on the opposite simple signal; (3) the stop is one box above the pole's top (pdf p.134: no good place for one); (4) downtrend = the share's own swing chart points down; (5) complex swings are not coded in the swing chart (rvsw_swing_chart note, reading 1); (6) the swing chart has no trend until the first breach of a confirmed swing point.", &[
            "E|An X column at least 3 boxes above the X column before, more than half given back by the next O column: sell short in a downtrend; in an uptrend it is only a warning (pdf p.131-134)",
            "X|stop above the pole's top, or a double top buy signal (our readings)",
            "F|downtrend = the share's own swing chart points down (pdf p.134 turns to the swing charts)"]),
        d(IDS[2], "Rivalland shakeout: buy the reversal up after a double bottom is breached by 1 to 3 boxes, stop and reverse 4 boxes away", "Long/Short", Status::Live, "R4 #1055. Rivalland's 3-box point-and-figure chart of daily highs and lows. Trades match an independent reference on SPX, NDX and SPY; printed results have not been compared. [2 counted unstated choices] (1) the box sizes are Dorsey's standard ladder (the book picks a box per chart); (2) the reversed position gets the same 4-box stop and 6-box target, and is not reversed again.", &[
            "E|The signal before was a buy, a double bottom is breached by 1 to 3 boxes, then a 3-box reversal up: buy (pdf p.139-143); short mirror",
            "X|stop and reverse 4 boxes away; profit at 5 to 7 boxes (6); stop to entry after 4 boxes"]),
        d(IDS[3], "Rivalland: share point-and-figure signals only in the direction of the index swing chart", "Long/Short", Status::Live, "R4 #1055. Rivalland's 3-box point-and-figure chart of daily highs and lows. Trades match an independent reference on SPX, NDX and SPY; printed results have not been compared. [4 counted unstated choices] (1) the box sizes are Dorsey's standard ladder (the book picks a box per chart); (2) the position is closed on the opposite simple signal; (3) complex swings are not coded in the swing chart (rvsw_swing_chart note, reading 1); (4) the swing chart has no trend until the first breach of a confirmed swing point.", &[
            "E|Act on a triple top and variations, shakeout or signal reversed only when the index swing chart points the same way (pdf p.152, 155-157, 163) and the share's own chart does not point the other way",
            "X|half at 10 percent and the rest at 15 (the book says 9-10 and 11-18); stop to entry after 12 percent; or the opposite simple signal (our reading)"]),
        d(IDS[4], "Rivalland integrated point-and-figure and swing charts (the Sage outline)", "Long/Short", Status::NotTestable("Held (R4 #339 / #1366): coded and reference-checked, over the limit of 4. [5 counted unstated choices] (1) the box sizes are Dorsey's standard ladder (the book picks a box per chart); (2) the position is closed on the opposite simple signal; (3) complex swings are not coded in the swing chart (rvsw_swing_chart note, reading 1); (4) the swing chart has no trend until the first breach of a confirmed swing point; (5) a continuation order and a change of trend on one day: the change of trend is taken."), "R4 #1055. Rivalland's 3-box point-and-figure chart of daily highs and lows. Trades match an independent reference on SPX, NDX and SPY; printed results have not been compared. [5 counted unstated choices] (1) the box sizes are Dorsey's standard ladder (the book picks a box per chart); (2) the position is closed on the opposite simple signal; (3) complex swings are not coded in the swing chart (rvsw_swing_chart note, reading 1); (4) the swing chart has no trend until the first breach of a confirmed swing point; (5) a continuation order and a change of trend on one day: the change of trend is taken.", &[
            "E|Enter on a triple top and variations, shakeout or signal reversed unless the share's swing chart points the other way, or on its first continuation signal (pdf p.167, 214); double up on that signal in a linear phase",
            "X|stop to entry after 12 percent; take profits on extreme 5-day RSI (pdf p.175: half from 84, all above 88; mirror); or the opposite simple signal (our reading)"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let i = IDS.iter().position(|x| *x == id)?;
    Some(("rvsw", "Rivalland point-and-figure", ["Bullish signal", "High pole", "Shakeout", "Index filter", "Integrated"][i]))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !IDS.contains(&id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "rvpnf_bullish_signal" => vec![p("short", "Also sell short (1 = yes)", 1., 0., 1., 1.)],
        "rvpnf_high_pole" => vec![p("trend", "Only in a downtrend (1 = yes)", 1., 0., 1., 1.)],
        "rvpnf_shakeout" => vec![p("target", "Profit target, boxes (5-7)", 6., 5., 7., 1.), p("short", "Also sell short (1 = yes)", 1., 0., 1., 1.)],
        "rvpnf_index_filter" => vec![p("half", "First target, percent (9-10)", 10., 9., 10., 1.), p("full", "Second target, percent (11-18)", 15., 11., 18., 1.), p("be", "Stop to entry after, percent (12)", 12., 5., 25., 1.), p("short", "Also sell short (1 = yes)", 1., 0., 1., 1.)],
        _ => vec![p("be", "Stop to entry after, percent (12)", 12., 5., 25., 1.), p("short", "Also sell short (1 = yes)", 1., 0., 1., 1.)],
    })
}

struct Unit { d: i64, e: usize, ep: f64, stop: Option<f64>, arm: bool, goal: Option<i64>, left: f64, exits: Vec<(usize, f64, f64)>, reversed: bool }

fn close(u: &Unit, i: usize, px: f64, why: &str, open: bool) -> Trade {
    let mut exits = u.exits.clone();
    let mut exit_px = px;
    if !exits.is_empty() { exits.push((i, px, u.left)); exit_px = exits.iter().map(|e| e.1 * e.2).sum(); }
    Trade { dir: u.d as f64, legs: vec![Leg { i: u.e, px: u.ep, w: 1. }], exit_i: i, exit_px, reason: why.into(), entry_kind: "stop", signal_i: i, open, exits }
}

/// Trend of the index swing chart after each bar, built from the benchmark's bars on this ticker's dates.
fn index_trend(x: &Ctx, to: usize) -> Vec<f64> {
    let at: Vec<usize> = (0..=to).filter(|&i| x.bench_c[i].is_finite() && x.bench_hl[i].0.is_finite()).collect();
    let rows: Vec<crate::Row> = at.iter().map(|&i| crate::Row { ticker: "INDEX".into(), date: x.r[i].date.clone(), open: x.bench_c[i], high: x.bench_hl[i].0, low: x.bench_hl[i].1, close: x.bench_c[i], volume: None }).collect();
    let mut out = vec![0.0; to + 1];
    if rows.len() > 1 {
        let ix = Ctx::new(&rows, &rows, &[]);
        let trend = super::rvsw::chart(&ix, rows.len() - 1).0;
        for (k, &i) in at.iter().enumerate() { out[i..].fill(trend[k]); }
    }
    out
}

fn rsi5(c: &[f64]) -> Vec<f64> {
    let (mut u, mut d) = (0.0, 0.0);
    let mut out = vec![50.0; c.len()];
    for i in 1..c.len() {
        let k = i.min(5) as f64;
        u += ((c[i] - c[i - 1]).max(0.) - u) / k;
        d += ((c[i - 1] - c[i]).max(0.) - d) / k;
        if i >= 5 && u + d > 0. { out[i] = 100. * u / (u + d); }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (combined, index, integ) = (id == IDS[3] || id == IDS[4], id == IDS[3], id == IDS[4]);
    let shake = id == IDS[2];
    let short = id == IDS[1] || g("short") >= 0.5;
    let (swing, phases) = if combined || id == IDS[1] { super::rvsw::chart(x, to) } else { (vec![], vec![]) };
    let market = if index { index_trend(x, to) } else { vec![] };
    let r5 = if integ { rsi5(&x.c) } else { vec![] };
    let first = level(x.c[from]);
    let mut cols = vec![Col { up: true, lo: first, hi: first }];
    let mut out: Vec<Trade> = vec![];
    let mut units: Vec<Unit> = vec![];
    let (mut last_sig, mut before_sig) = (0i64, 0i64); // the latest simple signal and the latest one of the other side
    let mut used_pole = 0usize;
    for i in from + 1..=to {
        let (o, h, l, c) = (x.o[i], x.h[i], x.l[i], x.c[i]);
        let before = *cols.last().unwrap();
        let created = step(&mut cols, level(h), level_low(l));
        let n = cols.len();
        let cur = cols[n - 1];
        let d: i64 = if cur.up { 1 } else { -1 };
        let passed = |lv: i64| ext(cur, d) > lv && (created || ext(before, d) <= lv);
        let signal = n >= 3 && passed(ext(cols[n - 3], d));
        let (sig, sig_before) = (last_sig, before_sig); // as of yesterday, for the shakeout
        if signal && d != last_sig { before_sig = last_sig; last_sig = d; }
        let price = |k: i64, side: i64| price_of(side * k); // mirrored box -> price
        let worse = |px: f64, side: i64| if side > 0 { o.max(px) } else { o.min(px) }; // a stop order in direction `side`

        // exits
        let mut keep: Vec<Unit> = vec![];
        for mut u in std::mem::take(&mut units) {
            let s = u.d as f64;
            let long = u.d > 0;
            let adverse = if long { l } else { h };
            let favour = if long { h } else { l };
            // price stop (shakeout box stop, pole top, or entry once armed); a gap through it fills at the open
            if let Some(sp) = u.stop.filter(|&sp| s * (adverse - sp) <= 0.) {
                let px = if s * (o - sp) <= 0. { o } else { sp };
                out.push(close(&u, i, px, if u.arm { "stop at entry" } else { "stop" }, false));
                if shake && !u.reversed && !u.arm && (u.d < 0 || short) {
                    let m = -u.d;
                    let k = level(px) * m;
                    keep.push(Unit { d: m, e: i, ep: px, stop: Some(price(k - 4, m)), arm: false, goal: Some(k + g("target") as i64), left: 1., exits: vec![], reversed: true });
                }
                continue;
            }
            if let Some(k) = u.goal {
                let px = price(k, u.d);
                if s * (favour - px) >= 0. { out.push(close(&u, i, worse(px, u.d), "target in boxes", false)); continue; }
            }
            if index {
                let half = u.ep * (1. + s * g("half") / 100.);
                if u.left == 1. && s * (favour - half) >= 0. { u.exits.push((i, worse(half, u.d), 0.5)); u.left = 0.5; }
                let full = u.ep * (1. + s * g("full") / 100.);
                if u.left < 1. && s * (favour - full) >= 0. { out.push(close(&u, i, worse(full, u.d), "second target", false)); continue; }
            }
            if integ && i >= u.e + 3 {
                let v = if long { r5[i] } else { 100. - r5[i] };
                if v > 88. { out.push(close(&u, i, c, "5-day RSI above 88", false)); continue; }
                if v > 84. && u.left == 1. { u.exits.push((i, c, 0.5)); u.left = 0.5; }
            }
            if signal && d != u.d && !shake {
                let px = worse(price(ext(cols[n - 3], d) + 1, d), d);
                out.push(close(&u, i, px, "simple reversal signal", false));
                continue;
            }
            if combined && s * (favour - u.ep * (1. + s * g("be") / 100.)) >= 0. { u.arm = true; u.stop = Some(u.ep); }
            if shake && s * (favour - price(level(u.ep) * u.d + 4, u.d)) >= 0. { u.arm = true; u.stop = Some(u.ep); }
            keep.push(u);
        }
        units = keep;

        // the shakeout: today's column reverses an O column (mirrored) that broke the one before by 1 to 3 boxes
        let shakeout = created && n >= 4 && sig == -d && sig_before == d && {
            let (broke, prior) = (opp_end(cols[n - 2], d), opp_end(cols[n - 4], d));
            (1..=3).contains(&(prior - broke))
        };
        let turn = worse(price(opp(cur, d) + 2, d), d);
        let allowed = |side: i64| (side > 0 || short) && (!combined || swing[i - 1] != -side as f64) && (!index || market[i - 1] == side as f64);
        let unit = |side: i64, px: f64, stop: Option<f64>, goal: Option<i64>| Unit { d: side, e: i, ep: px, stop, arm: false, goal, left: 1., exits: vec![], reversed: false };

        // entries
        if units.is_empty() {
            let e = |k: usize| ext(cols[n - 1 - k], d);
            let og = |k: usize| opp(cols[n - 1 - k], d);
            let breakout = || worse(price(ext(cols[n - 3], d) + 1, d), d);
            if shake {
                if shakeout && allowed(d) {
                    let k = opp(cur, d) + 2;
                    units.push(unit(d, turn, Some(price(k - 4, d)), Some(k + g("target") as i64)));
                }
            } else if id == IDS[0] {
                if signal && n >= 5 && e(2) > e(4) && og(1) > og(3) && allowed(d) { units.push(unit(d, breakout(), None, None)); }
            } else if id == IDS[1] {
                if !cur.up && n >= 4 && used_pole != n {
                    let pole = cols[n - 2];
                    let b = pole_back(pole.lo, pole.hi);
                    if pole.hi >= cols[n - 4].hi + 3 && cur.lo <= b {
                        used_pole = n;
                        if g("trend") < 0.5 || swing[i - 1] < 0. { units.push(unit(-1, o.min(price_of(b)), Some(price_of(pole.hi + 1)), None)); }
                    }
                }
            } else {
                let triple = [2, 3, 4].iter().find_map(|&k| davis_level(&cols, k, d).filter(|&lv| passed(lv)));
                let reversed = signal && n >= 7 && e(2) < e(4) && e(4) < e(6) && og(1) < og(3) && og(3) < og(5);
                if shakeout && allowed(d) { units.push(unit(d, turn, None, None)); }
                else if let Some(lv) = triple.filter(|_| allowed(d)) { units.push(unit(d, worse(price(lv + 1, d), d), None, None)); }
                else if reversed && allowed(d) { units.push(unit(d, breakout(), None, None)); }
                else if let Some(&(_, px, s, _)) = phases.iter().find(|s| s.0 == i && s.3) {
                    // p.167: the first continuation signal of the share's swing chart, unless the latest point-and-figure signal is opposed
                    let side = s as i64;
                    if integ && last_sig != -side && (side > 0 || short) { units.push(unit(side, px, None, None)); }
                }
            }
        } else if integ && units.len() == 1 && units[0].left == 1. && units[0].e < i {
            if let Some(&(_, px, s, _)) = phases.iter().find(|s| s.0 == i && s.3) {
                // double up only when the first unit's stop is already at entry
                if s as i64 == units[0].d && units[0].arm { units.push(unit(units[0].d, px, None, None)); }
            }
        }
    }
    for u in &units { out.push(close(u, to, x.c[to], "open", true)); }
    Some(out)
}

/// The adverse end of an opposite column, mirrored (the low of an O column for the long side).
fn opp_end(c: Col, d: i64) -> i64 { if d > 0 { c.lo } else { -c.hi } }

/// First box of the O column with more than half of the pole (boxes lo..=hi) given back (p.131).
fn pole_back(lo: i64, hi: i64) -> i64 { hi - ((hi - lo + 1) / 2 + 1) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pole_gives_back_more_than_half() {
        assert_eq!((pole_back(1, 10), pole_back(1, 9)), (4, 4)); // 6 of 10 boxes, 5 of 9
    }
    #[test]
    fn every_card_runs_without_stacking_more_than_two_units() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for id in IDS {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i), "{id}");
            assert!(t.iter().all(|a| t.iter().filter(|b| b.legs[0].i <= a.legs[0].i && b.exit_i > a.legs[0].i).count() <= 2), "{id}");
        }
    }
}
