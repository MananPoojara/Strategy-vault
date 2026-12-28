//! Sammy Chua, "Sammy Chua's Day Trade Your Way to Financial Freedom" (Wiley 2005), chapter 9 "Spotting Trends", MACD crossover
//! (printed pp.158-159, PDF pp.167-168; backtest of the same rule Fig. 6.1, p.63); research share Trading Knowledge; catalogue book
//! D041863, audit report authors/catalog-1214/audit-reads/reports/D041863.md. Book id `schmacd`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/schmacd_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["schmacd_x", "schmacd_sr_break", "schmacd_123",
    "schmacd_line_pullback", "schmacd_breakaway_gap", "schmacd_cont_gap", "schmacd_exhaust_gap"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Exponential averages use a = 2/(n+1) and are seeded with the first close (EMA 12 and 26) and the first MACD value (EMA 9 of the MACD line); the book gives no seed. (2) The book enters 'only when it closes above the line', so the signal is the bar's close; by default the order is filled at the next open (R4 #838). The option fill = 1 fills at the signal close, not tradable. The stored meaning of fill changed on 25 Dec 2026: before, 0 was the signal close and 1 the next open, so an old saved fill = 0 now gives the next open. (3) A cross = the MACD line is above the signal line now and was at or below it on the previous bar (a sell the mirror); signals are not taken until slow + signal bars (35) have passed, and the position is always in, long or short, reversing on the opposite cross; the very first position is taken at the first cross. (4) Daily bars (the KLAC example). Related cards: jsgsta_macd (Schwager, simple 9-day signal line) and lkqts_macd (MACD 12/26/9 crossover, another book). The book's other MACD signals (histogram slope, divergence, over-bought and over-sold) are separate rules and are not coded. No stop is printed for this rule.";

const SR_NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Support / resistance = the latest swing low / high: a low (high) strictly below (above) the k bars on each side, default k = 2, known k bars later (the book draws them by eye, p.83). (2) A break is a daily close beyond the level, the previous close not beyond it. (3) The entry is filled at the next session's open. (4) When several levels exist, the most recent one counts. The stop is a resting order (filled at the level, or at the open that gaps through it) and also works on the entry day; an open already beyond the initial stop exits at that open (R4 #427). The book trades US stocks intraday; here daily bars.";

/// Latest confirmed swing low and swing high as known at each close (strictly beyond the k bars on each side).
fn swing_levels(x: &Ctx, k: usize) -> (Vec<f64>, Vec<f64>) {
    let n = x.c.len();
    let (mut sup, mut res) = (vec![f64::NAN; n], vec![f64::NAN; n]);
    let (mut s, mut r) = (f64::NAN, f64::NAN);
    for t in 0..n {
        if t >= 2 * k {
            let j = t - k;
            if (j - k..=t).all(|i| i == j || x.l[j] < x.l[i]) { s = x.l[j]; }
            if (j - k..=t).all(|i| i == j || x.h[j] > x.h[i]) { r = x.h[j]; }
        }
        (sup[t], res[t]) = (s, r);
    }
    (sup, res)
}

/// A signal read on a close: side and the protective stop.
#[derive(Clone, Copy)]
struct Sig { dir: f64, stop: f64, tgt: f64, at: f64 }
/// Next-open entry, no target.
fn sig_open(dir: f64, stop: f64) -> Sig { Sig { dir, stop, tgt: f64::NAN, at: f64::NAN } }

/// The book's trade handling (p.83-88): enter at the next open (opposite position closed there), resting stop, stop moved to the
/// support (resistance) after each further close beyond a resistance (support). `chase` > 0: no entry further than that fraction
/// beyond the signal level, a limit waits there until filled or a close beyond the stop. `at`: a stop order at that price, good for
/// the next bar only. `tgt`: resting sale (cover) of the whole position. `risk` > 0: weight = risk / stop distance, at most 1.
fn sr_trades(x: &Ctx, from: usize, to: usize, sig: &[Option<(Sig, f64)>], sup: &[f64], res: &[f64], chase: f64, risk: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let done = |mut t: Trade, i: usize, px: f64, why: &str, signal_i: usize| { (t.exit_i, t.exit_px, t.reason, t.signal_i, t.open) = (i, px, why.into(), signal_i, false); t };
    let (mut out, mut cur, mut stop, mut pend, mut tgt) = (vec![], None::<Trade>, 0.0, None::<(Sig, f64)>, f64::NAN);
    for t in from..=to {
        if let Some((s, level)) = pend {
            let lim = level * (1.0 + s.dir * chase);
            let beyond = chase > 0.0 && s.dir * (o[t] - lim) > 0.0;
            let px = if s.at.is_finite() {
                if s.dir * (o[t] - s.at) >= 0.0 { Some((o[t], "open")) } else if (s.dir > 0.0 && h[t] >= s.at) || (s.dir < 0.0 && l[t] <= s.at) { Some((s.at, "stop")) } else { pend = None; None }
            } else if !beyond { Some((o[t], "open")) } else if (s.dir > 0.0 && l[t] <= lim) || (s.dir < 0.0 && h[t] >= lim) { Some((lim, "limit")) } else { None };
            if let Some((px, kind)) = px {
                pend = None;
                if let Some(tr) = cur.take() { out.push(done(tr, t, px, "opposite break", t - 1)); }
                let dist = s.dir * (px - s.stop) / px;
                let w = if risk > 0.0 && dist > 0.0 { (risk / dist).min(1.0) } else { 1.0 };
                let tr = Trade { dir: s.dir, legs: vec![Leg { i: t, px, w }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: kind, signal_i: to, open: true, exits: vec![] };
                if dist <= 0.0 { out.push(done(tr, t, px, "open beyond the stop", t)); } else { (cur, stop, tgt) = (Some(tr), s.stop, s.tgt); }
            }
        }
        if let Some(d) = cur.as_ref().map(|tr| tr.dir) {
            if (d > 0.0 && l[t] < stop) || (d < 0.0 && h[t] > stop) {
                let px = if d > 0.0 { o[t].min(stop) } else { o[t].max(stop) };
                out.push(done(cur.take().unwrap(), t, px, "stop", t));
            } else if (d > 0.0 && h[t] >= tgt) || (d < 0.0 && l[t] <= tgt) {
                let px = if d > 0.0 { o[t].max(tgt) } else { o[t].min(tgt) };
                out.push(done(cur.take().unwrap(), t, px, "target", t));
            } else if t > 0 {
                let broke = if d > 0.0 { c[t] > res[t] && c[t - 1] <= res[t] } else { c[t] < sup[t] && c[t - 1] >= sup[t] };
                let level = if d > 0.0 { sup[t] } else { res[t] };
                if broke && d * (c[t] - level) > 0.0 && d * (level - stop) > 0.0 { stop = level; }
            }
        }
        if pend.is_some_and(|(s, _)| s.dir * (c[t] - s.stop) < 0.0) { pend = None; }
        if t < to { if let Some(s) = sig[t] { if cur.as_ref().map_or(true, |tr| tr.dir != s.0.dir) { pend = Some(s); } } }
    }
    out.extend(cur);
    out
}

const NOTE_123: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) A swing high / low stands above / below the k = 2 bars on each side. (2) The trend is the last n = 100 bars: C is its lowest low, A the highest high before C, B the last swing high between A and C that lies below A; no high from A to C lies above the line A-B. (3) A successful test = the first swing low confirmed after the break of the line that holds above C. (4) A break is a daily close beyond the line or level, and D is the highest high between C and the test. Short mirrored. Daily bars (the book trades intraday). Stop and trail: the book's general rule (p.83-88).";

fn swing_at(v: &[f64], j: usize, k: usize, up: bool) -> bool { j >= k && j + k < v.len() && (j - k..=j + k).all(|i| i == j || if up { v[i] < v[j] } else { v[i] > v[j] }) }

/// p.92-93, downtrend seen from close t: (C = lowest low of the last n bars, first close above the line A-B after C, the line).
fn line_break(h: &[f64], l: &[f64], c: &[f64], k: usize, n: usize, t: usize) -> Option<(usize, usize, (usize, f64, f64))> {
    let w = t + 1 - n;
    let cc = (w..=t).fold(w, |m, i| if l[i] <= l[m] { i } else { m });
    let a = (w..=cc).fold(w, |m, i| if h[i] > h[m] { i } else { m });
    let b = (a + 1..cc).rev().find(|&j| swing_at(h, j, k, true) && h[j] < h[a])?;
    let slope = (h[b] - h[a]) / (b - a) as f64;
    let line = |i: usize| h[a] + slope * (i - a) as f64;
    if (a..=cc).any(|i| h[i] > line(i) + 1e-9) { return None; }
    let brk = (cc + 1..=t).find(|&i| c[i] > line(i))?;
    Some((cc, brk, (a, h[a], slope)))
}

const NOTE_LP: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Swing strength k = 2 bars on each side. (2) The up trend is the last n = 100 bars: C its highest high, A the lowest low before C, B the last swing low between them above A; no low from A to C under the line A-B. (3) The break is a daily close below the line. (4) Close to the line = within 0.5 %; only the first such return counts, and only if that close is not above the line. Entry next open.";
const NOTE_BG: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Volume increase is against the average of the 20 days before. (2) Congestion = the 10 days before the gap span no more than (3) 10 %, and the gap opens beyond all of them. (4) Swing strength of the trail k = 2. Volume is known at the close: entry next open. Daily bars.";
const NOTE_CG: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Volume increase is against the average of the 20 days before. (2) The base of the move is the last swing low (high) with k = 2, the swing strength of the trail too. (3) Several days = 2 days of higher highs (lower lows) with the gap unfilled; entry next open. (4) The leg is measured from the base to the gap's near rim and projected from that rim; the position is sold there. Daily bars.";
const NOTE_EG: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) A trend before the gap = the close before it is beyond the close 20 days earlier. (2) The return into the gap must come within 5 days: a stop order at the gap day's far extreme. (3) High volume = above the average of the 20 days before. (4) Swing strength of the trail k = 2. The protective stop also counts on the entry day. Daily bars.";

/// Full gap (p.98) on bar g: +1 up, -1 down, 0 none. With it the volume against the average of the 20 days before.
fn gap(x: &Ctx, g: usize) -> Option<(f64, f64)> {
    if g < 21 { return None; }
    let d = if x.o[g] > x.h[g - 1] { 1.0 } else if x.o[g] < x.l[g - 1] { -1.0 } else { return None };
    let vol = |i: usize| x.r[i].volume.filter(|&v| v > 0.0);
    let avg = (g - 20..g).map(vol).sum::<Option<f64>>()? / 20.0;
    Some((d, vol(g)? / avg))
}

/// Signals of the pullback and gap cards, one per close.
fn gap_signals(id: &str, x: &Ctx, sup: &[f64], res: &[f64], g_: &dyn Fn(&str) -> f64) -> Vec<Option<(Sig, f64)>> {
    let n = x.c.len();
    let mut sig: Vec<Option<(Sig, f64)>> = vec![None; n];
    let (h, l, c) = (&x.h, &x.l, &x.c);
    // the side's rim before the gap, and the far side of bar i
    let rim = |d: f64, g: usize| if d > 0.0 { h[g - 1] } else { l[g - 1] };
    for t in 0..n {
        if id == "schmacd_line_pullback" {
            let (k, len, tol) = (g_("k").round().max(1.) as usize, g_("n").round().max(10.) as usize, g_("tol") / 100.0);
            if t < len { continue; }
            // up trend = down trend of the negated prices
            let neg = |v: &[f64]| v[t + 1 - len..=t].iter().map(|a| -a).collect::<Vec<f64>>();
            let (nh, nl, nc) = (neg(l), neg(h), neg(c));
            let Some((_, br, (a, ha, slope))) = line_break(&nh, &nl, &nc, k, len, len - 1) else { continue };
            let line = |i: usize| ha + slope * (i - a) as f64;
            let first = (br + 1..len).find(|&i| nl[i] <= line(i) + tol * line(i).abs());
            if first == Some(len - 1) && nc[len - 1] >= line(len - 1) {
                let stop = if res[t] > c[t] { res[t] } else { -nl[(0..len).fold(0, |m, i| if nl[i] < nl[m] { i } else { m })] };
                sig[t] = Some((sig_open(-1.0, stop), 0.0));
            }
        } else if id == "schmacd_breakaway_gap" {
            let Some((d, v)) = gap(x, t) else { continue };
            let m = g_("days").round().max(2.) as usize;
            if t < m { continue; }
            let hi = h[t - m..t].iter().copied().fold(f64::MIN, f64::max);
            let lo = l[t - m..t].iter().copied().fold(f64::MAX, f64::min);
            let out = if d > 0.0 { x.o[t] > hi } else { x.o[t] < lo };
            if v >= 1.0 + g_("vol") / 100.0 && (hi - lo) / lo <= g_("range") / 100.0 && out && d * (c[t] - rim(d, t)) > 0.0 { sig[t] = Some((sig_open(d, rim(d, t)), 0.0)); }
        } else if id == "schmacd_cont_gap" {
            let m = g_("days").round().max(1.) as usize;
            if t < m + 1 { continue; }
            let g = t - m;
            let Some((d, v)) = gap(x, g) else { continue };
            let base = if d > 0.0 { sup[g - 1] } else { res[g - 1] };
            let new = (g + 1..=t).all(|i| if d > 0.0 { h[i] > h[i - 1] && l[i] > rim(d, g) } else { l[i] < l[i - 1] && h[i] < rim(d, g) });
            let tgt = rim(d, g) + (rim(d, g) - base);
            if v >= 1.0 + g_("vol") / 100.0 && d * (rim(d, g) - base) > 0.0 && new && d * (tgt - c[t]) > 0.0 && d * (c[t] - rim(d, g)) > 0.0 {
                sig[t] = Some((Sig { tgt, ..sig_open(d, rim(d, g)) }, 0.0));
            }
        } else {
            // exhaustion: an order for the next bar while the gap of the last `days` bars is still untouched
            let days = g_("days").round().max(1.) as usize;
            for g in (t.saturating_sub(days - 1)..=t).rev() {
                let Some((d, v)) = gap(x, g) else { continue };
                if v <= 1.0 || d * (c[g - 1] - c[g - 21]) <= 0.0 { continue; }
                // d = direction of the gap; the trade is -d, the order at the gap day's extreme nearest the old close
                let at = if d > 0.0 { l[g] } else { h[g] };
                if (g + 1..=t).any(|i| if d > 0.0 { l[i] <= at } else { h[i] >= at }) { continue; }
                let stop = if d > 0.0 { h[g..=t].iter().copied().fold(f64::MIN, f64::max) } else { l[g..=t].iter().copied().fold(f64::MAX, f64::min) };
                sig[t] = Some((Sig { at, ..sig_open(-d, stop) }, 0.0));
                break;
            }
        }
    }
    sig
}

/// Long side of the 1-2-3 reversal (p.92-93): per close, the low of the successful test if the entry is signalled on that close.
/// The short side is the same scan on negated prices.
fn one_two_three(h: &[f64], l: &[f64], c: &[f64], k: usize, n: usize, brk: bool) -> Vec<Option<f64>> {
    let swing = |v: &[f64], j: usize, up: bool| swing_at(v, j, k, up);
    let mut out = vec![None; c.len()];
    for t in n..c.len() {
        let Some((cc, brk_i, _)) = line_break(h, l, c, k, n, t) else { continue };
        // the test must be a swing low that is already confirmed on close t
        let Some(m) = (brk_i + 1..=t.saturating_sub(k)).find(|&m| swing(l, m, false) && l[m] > l[cc]) else { continue };
        let fire = if brk {
            let d = h[cc..=m].iter().copied().fold(f64::MIN, f64::max);
            c[t] > d && c[m + k..t].iter().all(|&x| x <= d)
        } else { t == m + k };
        if fire { out[t] = Some(l[m]); }
    }
    out
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "schmacd_x", name: "Chua MACD (12, 26, 9) crossover, stop and reverse: buy when MACD closes above its signal line, sell and sell short when it closes below", group: "Day Trade Your Way to Financial Freedom (MACD crossover)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "F|\"Calculate a 12-period EMA of the closing prices. Calculate a 26-period EMA ... Subtract ... MACD line. Calculate a 9-period EMA of the MACD line ... signal line.\" (p.158)",
            "E|\"A buy signal is generated when the MACD line crosses over the signal line from below to close above the signal line ... Only when it closes above the line will the entry be triggered.\" (p.159)",
            "X|\"A sell order is triggered only when the MACD line crosses the signal line and closes below it. This indicates a sell-to-close or sell-short-to-open position.\" (p.159); while the MACD line stays on one side, do not enter or exit"],
        notes: NOTE, claim: None },
    StrategyDef { id: "schmacd_sr_break", name: "Chua support / resistance breakout: buy the close above the last resistance, stop under the last support, move the stop up after every further break (short mirrored)", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"A break of a key resistance level is a sign that buyers have become aggressive ... Exit short positions and enter long positions\"; \"A break of a key support level ... we need to exit the position ... start considering a short position\" (p.83)",
            "X|\"The only time you want to move your stop-loss point is after prices break out of a resistance level ... your stop-loss point should be moved to the support level below it\" (p.87); short: \"the first place to put your stop-loss order would be the prior resistance\", moved down as each support breaks (p.87). No price target (p.87-88)",
            "F|Option size=1: \"Divide the maximum loss per trade by the possible loss per share\", 2 % of the account (p.66-67); the position is capped at the account value",
            "F|Option chase: \"Our plan was to chase the entry by no more than $0.25\" (p.38), \"If the stock runs up quickly, I will cancel the order and wait for a pullback\" (p.44, stock at $35 = 0.71 %)"],
        notes: SR_NOTE, claim: None },
    StrategyDef { id: "schmacd_123", name: "Chua 1-2-3 reversal: trend line broken, old low tested and held: buy the test, or the break of the last swing high (short mirrored)", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"A successful test at point 2 of that high set at resistance level C ... This is a good place to go short on the security\" (p.92); long: \"a successful test (2) of the support of the lowest low (C). This is good place to be long\" (p.93)",
            "E|Option entry=break: \"A break of support level D at point 3 confirms that the trend has, in fact, reversed\" (p.92, p.93 mirrored)",
            "X|\"The only time you want to move your stop-loss point is after prices break out of a resistance level\" (p.87); first stop at the low (high) of the test. No price target (p.87-88)"],
        notes: NOTE_123, claim: None },
    StrategyDef { id: "schmacd_line_pullback", name: "Chua pullback to a broken trend line: short the rebound to the line after the up trend line breaks", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"wait until there is a trendline break before going short. I would then wait for the price to rebound back or just close to the trendline and then enter the short position\" (p.94)",
            "X|Stop at the last resistance, moved down after each further support break (p.87). No price target"],
        notes: NOTE_LP, claim: None },
    StrategyDef { id: "schmacd_breakaway_gap", name: "Chua breakaway gap: full gap out of a tight range on double volume, go with it, stop at the gap rim, trail", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"prices take off from an area of congestion and start a new trend\"; \"a minimum 100 percent increase in volume\"; \"go long early and place a protective stop at the lower rim of the gap\" (p.99-100), down gap mirrored",
            "X|\"Once it is profitable, use a trailing stop to exit\" (p.100): the general trail of p.87"],
        notes: NOTE_BG, claim: None },
    StrategyDef { id: "schmacd_cont_gap", name: "Chua continuation gap: gap in mid-trend on 50 % more volume, confirmed by new extremes, target = first leg projected", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"A stock with a 50 percent increase in volume qualifies\"; confirmation \"when prices reach new highs or new lows for several days after a gap\" (p.102)",
            "X|\"A stop-loss order is placed just under the high of the previous day\" (p.103, down gap mirrored); \"measure the initial move from the base of the reversal to the gap. Then project this from the gap\" (p.102); trail of p.87"],
        notes: NOTE_CG, claim: None },
    StrategyDef { id: "schmacd_exhaust_gap", name: "Chua exhaustion gap: gap at the end of a trend on high volume, trade against it when price comes back into the gap", group: "Day Trade Your Way to Financial Freedom",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "schmacd", rules: &[
            "E|\"the trader would go long once prices break back into the gap\" (p.104), up gap mirrored; \"Volume comes in at a high level\" (p.104)",
            "X|\"A protective stop should be placed slightly below the most recent low\" (p.104); trail of p.87. No price target"],
        notes: NOTE_EG, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "schmacd_x" => Some(("schmacd_x", "Chua MACD crossover", "MACD 12/26/9, stop and reverse")),
        "schmacd_sr_break" => Some(("schmacd_sr_break", "Chua support / resistance breakout", "swing levels, trailing stop")),
        "schmacd_123" => Some(("schmacd_123", "Chua 1-2-3 reversal", "trend line, failed test, trailing stop")),
        "schmacd_line_pullback" => Some(("schmacd_line_pullback", "Chua pullback to a broken trend line", "trend line, short the rebound")),
        "schmacd_breakaway_gap" => Some(("schmacd_breakaway_gap", "Chua breakaway gap", "gap with volume")),
        "schmacd_cont_gap" => Some(("schmacd_cont_gap", "Chua continuation gap", "gap with volume")),
        "schmacd_exhaust_gap" => Some(("schmacd_exhaust_gap", "Chua exhaustion gap", "gap with volume")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == "schmacd_sr_break" {
        return Some(vec![p("k", "Swing strength: bars on each side of a swing low / high", 2., 1., 10., 1.), p("size", "1 = risk 2 % of the account per trade (p.66-67), 0 = full position", 0., 0., 1., 1.),
            p("chase", "Entry limit: percent beyond the broken level, 0 = no limit (p.38, p.44: 0.71)", 0., 0., 5., 0.01)]);
    }
    if id == "schmacd_123" {
        return Some(vec![p("k", "Swing strength: bars on each side of a swing low / high", 2., 1., 10., 1.), p("n", "Bars in which the trend and its extremes are looked for", 100., 20., 500., 10.),
            p("entry", "0 = at the successful test (p.92-93), 1 = at the break of the last swing level (point 3)", 0., 0., 1., 1.)]);
    }
    let k = || p("k", "Swing strength: bars on each side of a swing low / high", 2., 1., 10., 1.);
    let vol = |d| p("vol", "Volume above the 20-day average, percent", d, 0., 500., 10.);
    match id {
        "schmacd_line_pullback" => return Some(vec![k(), p("n", "Bars in which the trend and its extremes are looked for", 100., 20., 500., 10.), p("tol", "Close to the line: percent", 0.5, 0., 5., 0.1)]),
        "schmacd_breakaway_gap" => return Some(vec![k(), vol(100.), p("days", "Days of congestion before the gap", 10., 2., 60., 1.), p("range", "Widest congestion, percent", 10., 1., 50., 1.)]),
        "schmacd_cont_gap" => return Some(vec![k(), vol(50.), p("days", "Confirming days of new extremes", 2., 1., 10., 1.)]),
        "schmacd_exhaust_gap" => return Some(vec![k(), p("days", "Days for price to come back into the gap", 5., 1., 20., 1.)]),
        _ => {}
    }
    reviewed(id).then(|| vec![p("fast", "Fast EMA days (12)", 12., 2., 50., 1.), p("slow", "Slow EMA days (26)", 26., 5., 100., 1.), p("sig", "Signal EMA days (9)", 9., 2., 50., 1.),
        crate::connors::fill_param()])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for i in 0..v.len() { o.push(if i == 0 { v[0] } else { o[i - 1] + a * (v[i] - o[i - 1]) }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    if id == "schmacd_sr_break" {
        let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
        let mut sig = vec![None; x.c.len()];
        for t in 1..x.c.len() {
            if x.c[t] > res[t] && x.c[t - 1] <= res[t] && sup[t] < x.c[t] { sig[t] = Some((sig_open(1.0, sup[t]), res[t])); }
            else if x.c[t] < sup[t] && x.c[t - 1] >= sup[t] && res[t] > x.c[t] { sig[t] = Some((sig_open(-1.0, res[t]), sup[t])); }
        }
        return Some(sr_trades(x, from, to, &sig, &sup, &res, g("chase") / 100.0, if g("size") >= 0.5 { 0.02 } else { 0.0 }));
    }
    if id == "schmacd_123" {
        let (k, n, brk) = (g("k").round().max(1.) as usize, g("n").round().max(10.) as usize, g("entry") >= 0.5);
        let (sup, res) = swing_levels(x, k);
        let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
        let long = one_two_three(&x.h, &x.l, &x.c, k, n, brk);
        let short = one_two_three(&neg(&x.l), &neg(&x.h), &neg(&x.c), k, n, brk);
        let sig: Vec<_> = long.iter().zip(&short).map(|(l, s)| match (l, s) {
            (Some(stop), _) => Some((sig_open(1.0, *stop), 0.0)),
            (_, Some(stop)) => Some((sig_open(-1.0, -stop), 0.0)),
            _ => None,
        }).collect();
        return Some(sr_trades(x, from, to, &sig, &sup, &res, 0.0, 0.0));
    }
    if ["schmacd_line_pullback", "schmacd_breakaway_gap", "schmacd_cont_gap", "schmacd_exhaust_gap"].contains(&id) {
        let (sup, res) = swing_levels(x, g("k").round().max(1.) as usize);
        let sig = gap_signals(id, x, &sup, &res, &g);
        return Some(sr_trades(x, from, to, &sig, &sup, &res, 0.0, 0.0));
    }
    let (f, s, sg) = (g("fast").round().max(2.) as usize, g("slow").round().max(3.) as usize, g("sig").round().max(2.) as usize);
    let (ef, es) = (ema(&x.c, f), ema(&x.c, s));
    let macd: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sl = ema(&macd, sg);
    let warm = s + sg;
    let mut tgt = vec![0i8; x.c.len()];
    for t in 1..x.c.len() {
        tgt[t] = tgt[t - 1];
        if t < warm { continue; }
        let (d, d0) = (macd[t] - sl[t], macd[t - 1] - sl[t - 1]);
        if d > 0. && d0 <= 0. { tgt[t] = 1; } else if d < 0. && d0 >= 0. { tgt[t] = -1; }
    }
    Some(target_trades(x, &tgt, from, to, false, "opposite crossover"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_on_each_crossover() {
        let r: Vec<Row> = (0..800).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 7.).sin() + 4. * (f / 2.1).cos() + 0.02 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schmacd_x", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir); }
        assert!(run("schmacd_y", &x, 0, 5, &Params::new()).is_none());
    }
    #[test]
    fn breakout_stop_and_trail() {
        let q = [(10., 11., 9., 10.), (10., 10.5, 8., 9.), (9., 12., 9., 11.), (11., 11.5, 10., 11.), (11., 13., 11., 12.5), (12.6, 14., 12., 13.), (13., 13., 7., 7.5)];
        let r: Vec<Row> = q.iter().enumerate().map(|(i, q)| Row { ticker: "T".into(), date: format!("{i:05}"), open: q.0, high: q.1, low: q.2, close: q.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        // k = 1: support 8 (bar 1), resistance 12 (bar 2); bar 4 closes above it, entry at bar 5's open, stopped at 8 on bar 6
        let t = run("schmacd_sr_break", &x, 0, 6, &Params::from([("k".to_string(), 1.)])).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i), (1.0, 5, 12.6, 6));
        assert_eq!(t[0].exit_px, 8.0);
    }
    #[test]
    fn one_two_three_long() {
        // A = high 20, B = swing high 16, C = low 8, close 13 breaks the line, test low 10 confirmed one bar later
        let h = [18., 20., 15., 16., 12., 10., 14., 12., 13.];
        let l = [17., 18., 13., 14., 10., 8., 11., 10., 11.];
        let c = [17.5, 19., 14., 15., 11., 9., 13., 11., 12.];
        let s = one_two_three(&h, &l, &c, 1, 8, false);
        assert_eq!(s[8], Some(10.));
    }
    #[test]
    fn exhaustion_gap_stop_order() {
        // 21 falling days, a gap down on double volume, next bar trades back up through the gap day's high
        let mut q: Vec<(f64, f64, f64, f64, f64)> = (0..21).map(|i| { let c = 130. - i as f64; (c, c + 0.5, c - 0.5, c, 100.) }).collect();
        q.extend([(105., 106., 104., 105., 300.), (105., 108., 104.5, 107., 100.)]);
        let r: Vec<Row> = q.iter().enumerate().map(|(i, q)| Row { ticker: "T".into(), date: format!("{i:05}"), open: q.0, high: q.1, low: q.2, close: q.3, volume: Some(q.4) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("schmacd_exhaust_gap", &x, 0, 22, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1.0, 22, 106.0));
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "schmacd" && reviewed(def.id),
    label: "Chua shows these rules on US stocks (the MACD crossover on daily KLAC); they run on stocks, indices and ETFs, US and India.",
    basis: "Sammy Chua, Day Trade Your Way to Financial Freedom, ch.7 pp.66-67, 83-88, ch.9 pp.158-159 and Fig. 6.1; independent check authors/catalog-1214/K2w/schmacd_ref.py",
};
