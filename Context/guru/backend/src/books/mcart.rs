//! Bennett A. McDowell, 'The ART of Trading' (Wiley 2008; research share copy), ch.18 'Pyramid Trading Points (P and MP)' printed pp.97-104:
//! the Pyramid Trading Point (PTP) trade: enter one tick beyond the apex, initial stop one tick beyond the base leg. Book id `mcart`.
//! Lane K4 (catalogue-1214, D042971; lead spot check 15 Dec 2026 found the rule). Independent reference authors/catalog-1214/k4/mcart_ref.py.
use crate::connors::{rsi, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mcart";
const ID: &str = "mcart_pyramid_point";
const BRK: &str = "mcart_bracket_breakout";
const ONE: &str = "mcart_one_bar_reversal";
const TWO: &str = "mcart_two_bar_reversal";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book shows Pyramid Trading Points on QQQ daily, Nasdaq 100 E-mini 1-minute and other charts; here the printed bar rule runs on daily bars of actual stocks, ETFs and indices (US and NSE) with a one-cent tick (R4 #340).",
    basis: "Bennett A. McDowell, The ART of Trading ch.18 printed pp.97-104; independent check authors/catalog-1214/k4/mcart_ref.py; bracket and reversal cards ch.20 and ch.26, authors/catalog-1214/k1/mcart_ref2.py.",
};

const NOTE: &str = "[9 card-specific unstated choices: HELD (R4 #339 allows 4; the audit report counted 4 - MinScore filter, void condition, fills, position handling - the review count is nine)] The book prints (p.98-101): 'Bullish Pyramid Trading Point Trading Rules: Apex always points in the direction of the trend; Enter one-tick above the Apex; Initial Stop-Loss Exit one-tick below the Base-Leg'; bearish: one tick below the apex, stop one tick above the base leg; 'The minimum requirements of a bullish Pyramid Trading Point are two previous bars with higher highs and higher lows and the following two bars of lower highs and lower lows'; 'A trade exit signal is generated when prices reverse one tick past the base leg'. The book's software 'may pass on some even though they meet the minimum requirements' and separates primary from minor points; that selection is not printed. Unstated: (1) bar reading: two rising bars are bars each higher (high and low) than the bar before, the apex is the high (bearish: low) of the last rising (falling) bar and the base leg the low (high) of the second pullback bar; only the two-bar minimum pullback is modelled (the book's longer pullbacks, 'when prices pull back more than the minimum requirements you can draw the base leg', are not), and every point meeting the minimum is taken, with no primary / minor filter; (2) the entry is a stop order at apex + 1 tick working until the base leg is broken by a tick (a gap above fills at the open); (3) the exit is the stop one tick past the base leg (a gap through it fills at the open; a bar that fills the entry and reaches the stop is a stop-out), with no profit target; (4) an opposite point that fills while a trade is open closes it at that fill and reverses (stop-and-reverse; without it a trade would run until a stale base leg breaks). The nine choices in all: (1) apex = the last rising bar's high; (2) base leg = the second pullback bar's low; (3) the rising bars read bar by bar; (4) two-bar minimum pullback; (5) no primary / minor trend filter; (6) the stop entry works until the base leg breaks; (7) gap fills at the open and a same-bar stop-out; (8) no profit target; (9) stop-and-reverse on an opposite point. Daily bars and a tick of 0.01 are the data adaptation (R4 #340); on index levels near 20,000 the 0.01 tick is negligible.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pyramid Trading Point: stop entry one tick beyond the apex, stop one tick beyond the base leg", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #403, lead ruling REV-1216f): more than four unstated choices, nine in all: (1) apex = the last rising bar's high; (2) base leg = the second pullback bar's low; (3) the rising bars read bar by bar; (4) two-bar minimum pullback; (5) no primary / minor trend filter; (6) the stop entry works until the base leg breaks; (7) gap fills at the open and a same-bar stop-out; (8) no profit target; (9) stop-and-reverse on an opposite point. Code and reference (authors/catalog-1214/k4/mcart_ref.py, 0 mismatches) are kept."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The minimum requirements of a bullish Pyramid Trading Point are two previous bars with higher highs and higher lows and the following two bars of lower highs and lower lows\" (p.99-101); bearish is the mirror",
            "E|\"Enter one-tick above the Apex\" (bullish), \"Enter one-tick below the Apex\" (bearish) (p.98-99)",
            "X|\"Initial Stop-Loss Exit one-tick below the Base-Leg\" (bullish); \"one-tick above the Base-Leg\" (bearish); \"A trade exit signal is generated when prices reverse one tick past the base leg\" (p.98-99, 102)"],
        notes: NOTE, claim: None }
    ,
    StrategyDef { id: BRK, name: "Bracket breakout: stop orders one tick outside a sideways channel, stop at the other side", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Look for a consolidation with at least 20 price bars\"; \"place your long trade entry one tick above the upper consolidation band and your short trade entry one tick below the lower consolidation band\" (pp.169-170)",
            "X|\"Your initial stop loss is placed one tick under the lower band and adjusted upward as market activity warrants\" (p.175); bearish is the mirror",
            "X|\"An initial stop loss is set as on the base leg of the Pyramid Trading Point\" (p.170)"],
        notes: "[4 unstated choices: (1) the bracket is the high and low of the 20 bars before the last 20, the last 20 all inside them; (2) after the fill the stop follows the base leg of each new Pyramid Trading Point in the trade direction (two rising bars then two falling, bearish mirror), only in the favourable direction; (3) the two orders stay until one fills, and no new bracket is taken while a trade is open; (4) tick 0.01.] Nearest live card is the four-week reversal rule (cov_tc_4week_reversal): that one takes every new 20-day extreme and reverses at the other; this one needs 20 quiet bars first, keeps a stop at the other band and trails by Pyramid points. Options, off by default: the exit only on a close beyond the base leg, and scalping reversal bars within 3 percent of a band out to the other band.", claim: None },
    StrategyDef { id: ONE, name: "One-Bar Reversal: elongated bar on rising volume, stop entry one tick beyond it", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Elongated price bar. At least one third longer than the previous five bars\"; \"higher volume than the previous two price bars\" (p.122)",
            "E|\"Go long on the next bar if prices go one tick above\" the bullish signal bar; bearish: one tick below (pp.123-124)",
            "E|The signal is void if price goes beyond the other side of the signal bar first; a new reversal bar cancels the previous one (p.123)",
            "X|Stop one tick beyond the other side of the signal bar (p.124); \"move your initial stop loss up one tick under the first pullback\" once the trend makes a new high (p.125)"],
        notes: "[4 unstated choices: (1) a bullish signal bar closes above its open (bearish below); (2) the trend before it: the bar makes a lower low (bearish: higher high) than each of the previous five bars; (3) the trail: a pullback is two falling bars after two rising bars (mirror), and the stop moves one tick under it once price makes a new high above it; (4) no profit target by default: the trade ends at the stop or when an opposite reversal fills (stop and reverse); the printed 38 to 50 percent retracement exit is the option retrace, its prior trend measured from the extreme of the last span (20) bars.] \"At least one third longer than the previous five bars\" is read as at least 4/3 of the longest of the five ranges. The book says some reversals occur on bars that are not elongated and gives this one as the highest-probability form; only that form is coded. Options, all off by default: countertrend or with-trend entries by the last Pyramid Point, the scalping stop-and-reverse, the 5/35 oscillator and the RSI(9) confirmation, entries only after three or four losing trades, the NQ minus ES spread filter, and confirmation by the accumulation/distribution or on-balance volume line.", claim: None },
    StrategyDef { id: TWO, name: "Two-Bar Reversal: a bar against its reverse, stop entry one tick beyond the signal bar", group: "McDowell · The ART of Trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Go long on the next price bar if prices go one tick above the signal bar\", the second bar of the pair; bearish: one tick below (p.134)",
            "E|\"Signal is voided if prices on the next price bars go below the signal bar before going above it\" (p.134)",
            "X|\"Set your initial stop loss one tick under the low of the first price bar in the bullish ART Two-Bar Reversal pattern\" (p.134); bearish is the mirror",
            "X|\"Move your initial stop loss up one tick under the first pullback\" once the trend makes a new high (p.125)"],
        notes: "[4 unstated choices: (1) the pair as drawn (pp.133-134): the first bar closes below its open, the second closes above its open and above the first bar's open, without going below the first bar's low (bearish mirror); (2) the trend before it: the first bar makes a lower low (higher high) than each of the five bars before it; (3) the trail: a pullback is two falling bars after two rising bars (mirror), and the stop moves one tick under it once price makes a new high above it; (4) no profit target by default: the trade ends at the stop or when an opposite reversal fills; the printed retracement exit is the option retrace.] Same options as the One-Bar card, off by default. No volume minimum (printed, p.133).", claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some(("mcart_pyramid_point", "Pyramid Trading Point", "bar pattern breakout")),
        BRK => Some(("mcart_bracket", "Bracket breakout", "channel breakout")),
        ONE | TWO => Some(("mcart_reversal", "ART reversal bar", "bar pattern breakout")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if ![ID, BRK, ONE, TWO].contains(&id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let mut v = vec![p("tick", "Tick (printed: one tick; 0.01)", 0.01, 0.0001, 1., 0.0001)];
    v.extend(match id {
        ID => vec![p("revexit", "Scalp (p.151): also exit one tick beyond an opposite One-Bar Reversal (0/1)", 0., 0., 1., 1.)],
        BRK => vec![p("close_exit", "Alternate exit (p.170): a Pyramid base leg is broken only on a close (0/1)", 0., 0., 1., 1.),
            p("scalp3", "Scalp the channel (p.175): reversal bars within 3% of a band, out at the other band (0/1)", 0., 0., 1., 1.)],
        _ => vec![p("retrace", "Exit at this % retracement of the prior trend (pp.125, 143: 38 or 50; 0 = off)", 0., 0., 50., 1.),
            p("span", "Bars back: start of the prior trend (retracement) and the previous high of the flow line", 20., 5., 250., 1.),
            p("trend", "Last Pyramid Point: 0 ignore, 1 trade with it, -1 countertrend only (pp.141-143, 147-151)", 0., -1., 1., 1.),
            p("points", "Countertrend only after this many Pyramid Points in a row (p.143: 4; 0 = off)", 0., 0., 4., 1.),
            p("sar", "Scalp between reversals (pp.147, 186): no trailing stop, stop and reverse (0/1)", 0., 0., 1., 1.),
            p("osc", "5/35 oscillator on lows (pp.207-212): 0 off, methods 1-3 filter the entry, 4 = its exit", 0., 0., 4., 1.),
            p("rsi", "RSI(9) 80/20 (p.227): buy only if the last band broken was 80, sell only if 20 (0/1)", 0., 0., 1., 1.),
            p("losses", "Trade only after this many losing trades in a row, skipped ones counted (p.242: 3 or 4; 0 = off)", 0., 0., 4., 1.),
            p("spread", "NQ minus ES close against the bar before: rising = longs only, falling = shorts only (pp.235-236) (0/1)", 0., 0., 1., 1.),
            p("flow", "Line must make a higher high at the signal (shorts: lower low) over span bars: 1 accumulation/distribution, 2 on-balance volume (figs 30.2, 30.3; 0 = off)", 0., 0., 2., 1.)],
    });
    Some(v)
}

#[derive(Clone, Copy)]
struct Setup { apex: f64, base: f64, sig: usize }
struct Pos { dir: f64, e: usize, px: f64, stop: f64, sig: usize }

fn finish(p: Pos, k: usize, px: f64, why: &str) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: p.sig, open: false, exits: vec![] }
}

/// Two bars up then two bars down ending at t (dir 1), or the mirror (dir -1): (apex, base).
fn point(x: &Ctx, t: usize, dir: f64) -> Option<(f64, f64)> {
    let (h, l) = (&x.h, &x.l);
    let step = |i: usize, d: f64| if d > 0. { h[i] > h[i - 1] && l[i] > l[i - 1] } else { h[i] < h[i - 1] && l[i] < l[i - 1] };
    if t < 4 || !(step(t - 3, dir) && step(t - 2, dir) && step(t - 1, -dir) && step(t, -dir)) { return None; }
    Some(if dir > 0. { (h[t - 2], l[t]) } else { (l[t - 2], h[t]) })
}
fn ratchet(q: &mut Pos, base: f64, tick: f64) {
    q.stop = if q.dir > 0. { q.stop.max(base - tick) } else { q.stop.min(base + tick) };
}
/// Closes the open trade if this bar reaches its stop (a gap fills at the open).
fn stop_out(x: &Ctx, t: usize, pos: &mut Option<Pos>, out: &mut Vec<Trade>) {
    let Some(q) = pos.take() else { return };
    let hit = if q.dir > 0. { x.l[t] <= q.stop } else { x.h[t] >= q.stop };
    if !hit { *pos = Some(q); return; }
    let px = if q.dir > 0. { x.o[t].min(q.stop) } else { x.o[t].max(q.stop) };
    out.push(finish(q, t, px, "stop"));
}

fn bracket(x: &Ctx, from: usize, to: usize, tick: f64, close_exit: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let max = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::MAX, f64::min);
    let mut out = Vec::new();
    let mut pos: Option<Pos> = None;
    let mut band: Option<(f64, f64, usize)> = None;
    let mut leg: Option<f64> = None; // close_exit: the level a close must break
    for t in from..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        stop_out(x, t, &mut pos, &mut out);
        if let Some((up, dn, sig)) = band {
            let (buy, sell) = (up + tick, dn - tick);
            let dir = if o[t] <= sell { -1. } else if h[t] >= buy { 1. } else if l[t] <= sell { -1. } else { 0. };
            if dir != 0. {
                let (px, stop) = if dir > 0. { (o[t].max(buy), sell) } else { (o[t].min(sell), buy) };
                band = None;
                leg = None;
                let q = Pos { dir, e: t, px, stop, sig };
                if (dir > 0. && l[t] <= stop) || (dir < 0. && h[t] >= stop) { out.push(finish(q, t, stop, "stop")); } else { pos = Some(q); }
            }
        }
        if let Some(q) = pos.as_mut() {
            if leg.is_some_and(|v| (c[t] - v) * q.dir < 0.) {
                let q = pos.take().unwrap(); out.push(finish(q, t, c[t], "close beyond the base leg"));
            } else if t > q.e {
                if let Some((_, base)) = point(x, t, q.dir) {
                    if close_exit { let v = base - q.dir * tick; leg = Some(leg.map_or(v, |w| if q.dir > 0. { w.max(v) } else { w.min(v) })); }
                    else { ratchet(q, base, tick); }
                }
            }
        } else if band.is_none() && t >= from + 39 {
            let (up, dn) = (max(&h[t - 39..t - 19]), min(&l[t - 39..t - 19]));
            if max(&h[t - 19..=t]) <= up && min(&l[t - 19..=t]) >= dn { band = Some((up, dn, t)); }
        }
    }
    if let Some(q) = pos { let mut t = finish(q, to, c[to], "open"); t.open = true; out.push(t); }
    out
}

/// The 1B (elongated bar, rising volume) or 2B (bar and its reverse) signal at t in direction dir: (entry side, extreme).
fn signal(x: &Ctx, t: usize, two: bool, dir: f64) -> Option<(f64, f64)> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let vol = |i: usize| x.r[i].volume.unwrap_or(f64::NAN);
    if t < if two { 6 } else { 5 } { return None; }
    // the extreme bar: the signal bar itself (1B) or the bar before it (2B)
    let e = if two { t - 1 } else { t };
    if !two {
        let longest = (t - 5..t).map(|i| h[i] - l[i]).fold(0., f64::max);
        if !(h[t] - l[t] > 0. && h[t] - l[t] >= longest * 4. / 3. && vol(t) > vol(t - 1) && vol(t) > vol(t - 2)) { return None; }
    }
    let body = |i: usize| (c[i] - o[i]) * dir;
    let extreme = (e - 5..e).all(|i| if dir > 0. { l[e] < l[i] } else { h[e] > h[i] });
    let inside = if dir > 0. { l[t] >= l[e] } else { h[t] <= h[e] };
    let pair = !two || (body(e) < 0. && (c[t] - o[e]) * dir > 0. && inside);
    (body(t) > 0. && extreme && pair).then(|| (if dir > 0. { h[t] } else { l[t] }, if dir > 0. { l[e] } else { h[e] }))
}

/// The printed variants of the reversal cards; all off by default.
struct Filters { retrace: f64, span: usize, trend: f64, points: usize, sar: bool, osc: u8, rsi: bool, spread: bool, flow: u8 }

fn reversal(x: &Ctx, from: usize, to: usize, tick: f64, two: bool, f: &Filters) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // 5/35 price oscillator on lows (simple averages)
    let (fast, slow) = (sma(&x.l, 5), sma(&x.l, 35));
    let hist: Vec<f64> = fast.iter().zip(&slow).map(|(a, b)| a - b).collect();
    let r = rsi(&x.c, 9);
    let nq_es = x.series("NQ_ES");
    let mut band = 0.; // the last RSI band broken: 1 = above 80, -1 = below 20
    let (mut last, mut run) = (0., 0usize); // direction of the last Pyramid Point and how many in a row
    let mut out = Vec::new();
    let mut pos: Option<Pos> = None;
    let mut target: Option<f64> = None;
    let mut order: Option<(f64, f64, Setup)> = None; // direction, void price, levels (apex = entry side, base = stop side)
    let mut pull: Option<(f64, f64)> = None; // pullback waiting for a new extreme
    for t in from..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        stop_out(x, t, &mut pos, &mut out);
        if let Some((dir, void, s)) = order {
            let (trig, stop) = (s.apex + dir * tick, s.base - dir * tick);
            let dead = if dir > 0. { l[t] < void } else { h[t] > void };
            let stopped = if dir > 0. { l[t] <= stop } else { h[t] >= stop };
            if if dir > 0. { h[t] >= trig } else { l[t] <= trig } {
                order = None;
                let fill = if dir > 0. { o[t].max(trig) } else { o[t].min(trig) };
                // the entry bar's low is not known at the fill: the lower of open and fill stands in for it
                let pass = f.osc == 0 || f.osc == 4 || (t >= 35 && {
                    let low = o[t].min(fill);
                    let now = hist[t - 1] + (low - l[t - 5]) / 5. - (low - l[t - 35]) / 35.;
                    match f.osc {
                        1 => (now - hist[t - 1]) * dir > 0.,
                        2 => (now - hist[t - 1]) * dir > 0. && now * dir > 0.,
                        _ => (now - hist[s.sig]) * dir > 0.,
                    }
                });
                if pass && pos.as_ref().map_or(true, |q| q.dir != dir) {
                    if let Some(q) = pos.take() { out.push(finish(q, t, fill, "opposite reversal")); }
                    let q = Pos { dir, e: t, px: fill, stop, sig: s.sig };
                    pull = None;
                    target = (f.retrace > 0.).then(|| {
                        let start = (s.sig.saturating_sub(f.span)..s.sig).map(|i| if dir > 0. { h[i] } else { l[i] }).fold(s.base, |a: f64, b| if dir > 0. { a.max(b) } else { a.min(b) });
                        s.base + f.retrace * (start - s.base)
                    }).filter(|v| (v - fill) * dir > 0.); // no target if the entry is already past the level
                    if stopped { out.push(finish(q, t, stop, "stop")); } else { pos = Some(q); }
                }
            } else if dead { order = None; }
        }
        if let (Some(q), Some(v)) = (pos.as_ref(), target) {
            if (q.dir > 0. && h[t] >= v) || (q.dir < 0. && l[t] <= v) {
                let px = if q.dir > 0. { o[t].max(v) } else { o[t].min(v) };
                let q = pos.take().unwrap(); out.push(finish(q, t, px, "retracement target"));
            }
        }
        if f.osc == 4 && t >= 34 {
            if pos.as_ref().is_some_and(|q| t > q.e && point(x, t, -q.dir).is_some() && hist[t] * q.dir < 0.) {
                let q = pos.take().unwrap(); out.push(finish(q, t, c[t], "minor point across the zero line"));
            }
        }
        if let Some(q) = pos.as_mut() {
            if let Some((apex, base)) = pull {
                if (q.dir > 0. && h[t] > apex) || (q.dir < 0. && l[t] < apex) { ratchet(q, base, tick); pull = None; }
            }
            if !f.sar && t > q.e { if let Some(p) = point(x, t, q.dir) { pull = Some(p); } }
        }
        if r[t] > 80. { band = 1.; } else if r[t] < 20. { band = -1.; }
        for d in [1., -1.] {
            if point(x, t, d).is_some() { run = if last == d { run + 1 } else { 1 }; last = d; }
        }
        if t < from + if two { 6 } else { 5 } { continue; }
        for dir in [1., -1.] {
            let Some((apex, base)) = signal(x, t, two, dir) else { continue };
            if f.trend != 0. && last != dir * f.trend { continue; }
            if f.points > 0 && !(last == -dir && run >= f.points) { continue; }
            if f.rsi && band != dir { continue; }
            if f.flow > 0 && !flow_confirms(x, t, f.span, f.flow == 2, dir) { continue; }
            // without the series the filter passes nothing
            if f.spread && !nq_es.is_some_and(|v| (v[t] - v[t - 1]) * dir > 0.) { continue; }
            // void: one tick beyond the signal bar's other side
            let void = if dir > 0. { l[t] - tick / 2. } else { h[t] + tick / 2. };
            order = Some((dir, void, Setup { apex, base, sig: t }));
        }
    }
    if let Some(q) = pos { let mut t = finish(q, to, c[to], "open"); t.open = true; out.push(t); }
    out
}

/// Figs 30.2 / 30.3: the accumulation/distribution (or on-balance volume) line at `t` is beyond its `n` + 1 values before, in direction `dir`.
fn flow_confirms(x: &Ctx, t: usize, n: usize, obv: bool, dir: f64) -> bool {
    if t < n + 1 { return false; }
    let step = |i: usize| {
        let v = x.r[i].volume.unwrap_or(f64::NAN);
        let (h, l, c) = (x.h[i], x.l[i], x.c[i]);
        if obv { if c > x.c[i - 1] { v } else if c < x.c[i - 1] { -v } else { v * 0. } }
        else if h > l { v * ((c - l) - (h - c)) / (h - l) } else { v * 0. }
    };
    let (mut s, mut best) = (0., 0f64);
    for i in t - n..t { s += step(i); best = best.max(s * dir); }
    (s + step(t)) * dir > best // a missing volume makes the sum NaN: not confirmed
}

/// p.242: keep a trade only if the `n` trades before it all lost (the unfiltered run is the record, skipped ones included).
fn after_losses(all: Vec<Trade>, n: usize) -> Vec<Trade> {
    let lost: Vec<bool> = all.iter().map(|t| (t.exit_px - t.legs[0].px) * t.dir < 0.).collect();
    all.into_iter().enumerate().filter(|(i, _)| *i >= n && lost[i - n..*i].iter().all(|&v| v)).map(|(_, t)| t).collect()
}

/// p.175: inside a bracket, trade reversal bars that form within 3% of a band; out at the other band or the bar's stop.
fn channel_scalp(x: &Ctx, from: usize, to: usize, tick: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut pos: Option<Pos> = None;
    let mut target = 0.;
    let mut band: Option<(f64, f64)> = None;
    let mut order: Option<(f64, Setup)> = None;
    for t in from..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        stop_out(x, t, &mut pos, &mut out);
        if let Some((dir, s)) = order {
            let (trig, stop) = (s.apex + dir * tick, s.base - dir * tick);
            let dead = if dir > 0. { l[t] <= stop } else { h[t] >= stop };
            if if dir > 0. { h[t] >= trig } else { l[t] <= trig } {
                order = None;
                if let (None, Some((up, dn))) = (pos.as_ref(), band) {
                    let q = Pos { dir, e: t, px: if dir > 0. { o[t].max(trig) } else { o[t].min(trig) }, stop, sig: s.sig };
                    target = if dir > 0. { up } else { dn };
                    // a fill already at or past the other band has nothing left to scalp
                    if (target - q.px) * dir <= 0. {} else if dead { out.push(finish(q, t, stop, "stop")); } else { pos = Some(q); }
                }
            } else if dead { order = None; }
        }
        if pos.as_ref().is_some_and(|q| (q.dir > 0. && h[t] >= target) || (q.dir < 0. && l[t] <= target)) {
            let q = pos.take().unwrap();
            let px = if q.dir > 0. { if t == q.e { q.px.max(target) } else { o[t].max(target) } } else if t == q.e { q.px.min(target) } else { o[t].min(target) };
            out.push(finish(q, t, px, "other band"));
        }
        // a close outside ends the bracket
        if band.is_some_and(|(up, dn)| c[t] > up || c[t] < dn) { band = None; order = None; }
        if band.is_none() && t >= from + 39 {
            let up = h[t - 39..t - 19].iter().copied().fold(f64::MIN, f64::max);
            let dn = l[t - 39..t - 19].iter().copied().fold(f64::MAX, f64::min);
            if (t - 19..=t).all(|i| h[i] <= up && l[i] >= dn) { band = Some((up, dn)); }
        }
        let Some((up, dn)) = band else { continue };
        for (two, dir) in [(false, 1.), (false, -1.), (true, 1.), (true, -1.)] {
            let Some((apex, base)) = signal(x, t, two, dir) else { continue };
            let edge = if dir > 0. { dn } else { up };
            if (base - edge).abs() <= 0.03 * edge.abs() { order = Some((dir, Setup { apex, base, sig: t })); }
        }
    }
    if let Some(q) = pos { let mut t = finish(q, to, c[to], "open"); t.open = true; out.push(t); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ![ID, BRK, ONE, TWO].contains(&id) { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let tick = p.get("tick").copied().unwrap_or(0.01);
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| params(id).and_then(|v| v.into_iter().find(|d| d.key == k)).map_or(0., |d| d.def));
    if id == BRK { return Some(if g("scalp3") >= 0.5 { channel_scalp(x, from, to, tick) } else { bracket(x, from, to, tick, g("close_exit") >= 0.5) }); }
    if id == ONE || id == TWO {
        let f = Filters { retrace: g("retrace") / 100., span: g("span").max(5.) as usize, trend: g("trend"), points: g("points") as usize, sar: g("sar") >= 0.5, osc: g("osc") as u8, rsi: g("rsi") >= 0.5, spread: g("spread") >= 0.5, flow: g("flow") as u8 };
        return Some(after_losses(reversal(x, from, to, tick, id == TWO, &f), g("losses") as usize));
    }
    let revexit = g("revexit") >= 0.5;
    let mut rev: Option<(f64, f64, f64)> = None; // latest reversal bar: (direction, trigger, the other side)
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let (mut lg, mut sh): (Option<Setup>, Option<Setup>) = (None, None);
    let mut pos: Option<Pos> = None;
    for t in from..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        // 1. the open trade's stop
        if let Some(q) = pos.take() {
            let hit = if q.dir > 0. { l[t] <= q.stop } else { h[t] >= q.stop };
            if hit {
                let gap = if q.dir > 0. { o[t] <= q.stop } else { o[t] >= q.stop };
                let px = if gap { o[t] } else { q.stop }; out.push(finish(q, t, px, "stop"));
            } else { pos = Some(q); }
        }
        if let (Some(q), Some((d, trig, _))) = (pos.as_ref(), rev) {
            if q.dir != d && (if d > 0. { h[t] >= trig } else { l[t] <= trig }) {
                let px = if d > 0. { o[t].max(trig) } else { o[t].min(trig) };
                let q = pos.take().unwrap(); out.push(finish(q, t, px, "opposite reversal")); rev = None;
            }
        }
        if rev.is_some_and(|(d, _, void)| if d > 0. { l[t] < void } else { h[t] > void }) { rev = None; }
        // a reversal trigger reached with nothing to close is used up
        if rev.is_some_and(|(d, trig, _)| if d > 0. { h[t] >= trig } else { l[t] <= trig }) { rev = None; }
        if revexit && t >= from + 5 {
            for d in [1., -1.] { if let Some((apex, _)) = signal(x, t, false, d) { rev = Some((d, apex + d * tick, if d > 0. { l[t] } else { h[t] })); } }
        }
        // 2. working entry orders: long first, then short
        for dir in [1., -1.] {
            let s = if dir > 0. { lg } else { sh };
            let Some(s) = s else { continue };
            let trig = if dir > 0. { s.apex + tick } else { s.apex - tick };
            let stop = if dir > 0. { s.base - tick } else { s.base + tick };
            let dead = if dir > 0. { l[t] <= stop } else { h[t] >= stop };
            let fired = if dir > 0. { h[t] >= trig } else { l[t] <= trig };
            if !fired { if dead { if dir > 0. { lg = None } else { sh = None } } continue; }
            let fill = if dir > 0. { o[t].max(trig) } else { o[t].min(trig) };
            if dir > 0. { lg = None } else { sh = None }
            if let Some(q) = pos.as_ref() { if q.dir == dir { continue; } }
            if let Some(q) = pos.take() { out.push(finish(q, t, fill, "opposite point")); }
            let np = Pos { dir, e: t, px: fill, stop, sig: s.sig };
            let hit = if dir > 0. { l[t] <= stop } else { h[t] >= stop };
            if hit { out.push(finish(np, t, stop, "stop")); } else { pos = Some(np); }
        }
        // 3. new points known at this close
        if t >= from + 4 && t >= 4 {
            let up = |i: usize| h[i] > h[i - 1] && l[i] > l[i - 1];
            let dn = |i: usize| h[i] < h[i - 1] && l[i] < l[i - 1];
            if up(t - 3) && up(t - 2) && dn(t - 1) && dn(t) { lg = Some(Setup { apex: h[t - 2], base: l[t], sig: t }); }
            if dn(t - 3) && dn(t - 2) && up(t - 1) && up(t) { sh = Some(Setup { apex: l[t - 2], base: h[t], sig: t }); }
        }
    }
    if let Some(q) = pos { let mut t = finish(q, to, c[to], "open"); t.open = true; out.push(t); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn bars(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn flow_line_must_pass_its_previous_high() {
        let r: Vec<crate::Row> = [10., 11., 10.5, 12.].iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: c, high: c, low: c, close: c, volume: Some(if i == 3 { 200. } else { 100. }) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(flow_confirms(&x, 3, 2, true, 1.) && !flow_confirms(&x, 2, 1, true, 1.) && !flow_confirms(&x, 3, 2, true, -1.));
    }
    #[test]
    fn after_losses_counts_skipped_trades() {
        let t = |px: f64| finish(Pos { dir: 1., e: 0, px: 10., stop: 0., sig: 0 }, 1, px, "stop");
        let kept = after_losses(vec![t(9.), t(9.), t(9.), t(11.), t(12.)], 3);
        assert_eq!(kept.iter().map(|q| q.exit_px).collect::<Vec<_>>(), vec![11.]);
    }
    // bars 0..4: rising, rising, rising (bars 1 and 2 are the two printed rising bars), falling, falling: apex = high of bar 2, base = low of bar 4
    fn setup() -> Vec<(f64, f64, f64, f64)> {
        vec![(10., 11., 9., 10.), (11., 12., 10., 11.), (12., 14., 11., 13.), (13., 13.5, 10.5, 11.), (11., 12.5, 10., 11.)]
    }
    #[test]
    fn enters_one_tick_above_the_apex_and_stops_one_tick_below_the_base() {
        let mut v = setup();
        v.push((11., 14.5, 11., 14.)); // fills 14.01
        v.push((14., 14.2, 9.9, 10.)); // low 9.9 <= 9.99 stop
        let t = bars(&v);
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 14.01).abs() < 1e-9 && (t[0].exit_px - 9.99).abs() < 1e-9 && t[0].dir == 1.);
    }
    #[test]
    fn no_entry_when_the_base_leg_breaks_first() {
        let mut v = setup();
        v.push((11., 12., 9.5, 10.)); // base 10 broken
        v.push((10., 14.5, 9.8, 14.)); // apex pierced afterwards: the setup is dead
        assert!(bars(&v).is_empty());
    }
    #[test]
    fn gap_above_the_trigger_fills_at_the_open() {
        let mut v = setup();
        v.push((15., 16., 14.8, 15.5));
        let t = bars(&v);
        assert!((t[0].legs[0].px - 15.).abs() < 1e-9 && t[0].open);
    }
    fn go(id: &str, v: &[(f64, f64, f64, f64, f64)]) -> Vec<Trade> { go_with(id, v, &[]) }
    fn go_with(id: &str, v: &[(f64, f64, f64, f64, f64)], p: &[(&str, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("d{i:03}"), open: b.0, high: b.1, low: b.2, close: b.3, volume: Some(b.4) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let p: Params = p.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        run(id, &x, 0, r.len() - 1, &p).unwrap()
    }
    #[test]
    fn retracement_option_takes_profit_half_way_back() {
        let mut v = vec![(19., 20., 18., 19., 100.); 5];
        v.push((9., 11.6, 8.6, 11.4, 200.));
        v.push((11.4, 12., 11., 11.8, 100.));
        v.push((12., 15., 11.9, 14.8, 100.));
        let t = go_with(ONE, &v, &[("retrace", 50.)]);
        assert!(t.len() == 1 && (t[0].exit_px - 14.3).abs() < 1e-9);
    }
    #[test]
    fn bracket_buys_above_the_band_after_twenty_quiet_bars() {
        let mut v = vec![(10., 11., 9., 10., 1.); 40];
        v.push((10., 12., 10., 11.5, 1.));
        let t = go(BRK, &v);
        assert!(t.len() == 1 && t[0].dir == 1. && (t[0].legs[0].px - 11.01).abs() < 1e-9 && t[0].open);
    }
    #[test]
    fn one_bar_reversal_buys_one_tick_above_an_elongated_low_bar() {
        let mut v = vec![(10., 10.5, 9.5, 10., 100.); 5];
        v.push((9., 10.6, 8.6, 10.4, 200.));
        v.push((10.4, 11., 10., 10.8, 100.));
        let t = go(ONE, &v);
        assert!(t.len() == 1 && (t[0].legs[0].px - 10.61).abs() < 1e-9 && t[0].open);
    }
    #[test]
    fn two_bar_reversal_stops_under_the_first_bar() {
        let mut v = vec![(10., 10.5, 9.5, 10., 1.); 5];
        v.push((10., 10.1, 8., 8.5, 1.));
        v.push((8.4, 10.3, 8.2, 10.2, 1.));
        v.push((10.2, 10.6, 10., 10.4, 1.));
        v.push((10.4, 10.5, 7.9, 8., 1.));
        let t = go(TWO, &v);
        assert!(t.len() == 1 && (t[0].legs[0].px - 10.31).abs() < 1e-9 && (t[0].exit_px - 7.99).abs() < 1e-9);
    }
    /// Dumps the card's trades on one ticker of us_data.csv (MCART_CSV, MCART_T, MCART_DUMP) for authors/catalog-1214/k4/mcart_ref.py.
    #[test]
    fn dump_real() {
        let id = std::env::var("MCART_ID").unwrap_or(ID.into());
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("MCART_CSV"), std::env::var("MCART_T"), std::env::var("MCART_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: c.get(6).and_then(|v| v.parse().ok()) });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(&id, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
