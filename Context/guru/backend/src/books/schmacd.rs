//! Sammy Chua, "Sammy Chua's Day Trade Your Way to Financial Freedom" (Wiley 2005), chapter 9 "Spotting Trends", MACD crossover
//! (printed pp.158-159, PDF pp.167-168; backtest of the same rule Fig. 6.1, p.63); research share Trading Knowledge; catalogue book
//! D041863, audit report authors/catalog-1214/audit-reads/reports/D041863.md. Book id `schmacd`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/schmacd_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["schmacd_x", "schmacd_sr_break", "schmacd_123"];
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
struct Sig { dir: f64, stop: f64 }

/// The book's trade handling (p.83-88): enter at the next open (opposite position closed there), resting stop, stop moved to the
/// support (resistance) after each further close beyond a resistance (support). `chase` > 0: no entry further than that fraction
/// beyond the signal level, a limit waits there until filled or a close beyond the stop. `risk` > 0: weight = risk / stop distance, at most 1.
fn sr_trades(x: &Ctx, from: usize, to: usize, sig: &[Option<(Sig, f64)>], sup: &[f64], res: &[f64], chase: f64, risk: f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let done = |mut t: Trade, i: usize, px: f64, why: &str, signal_i: usize| { (t.exit_i, t.exit_px, t.reason, t.signal_i, t.open) = (i, px, why.into(), signal_i, false); t };
    let (mut out, mut cur, mut stop, mut pend) = (vec![], None::<Trade>, 0.0, None::<(Sig, f64)>);
    for t in from..=to {
        if let Some((s, level)) = pend {
            let lim = level * (1.0 + s.dir * chase);
            let beyond = chase > 0.0 && s.dir * (o[t] - lim) > 0.0;
            let px = if !beyond { Some((o[t], "open")) } else if (s.dir > 0.0 && l[t] <= lim) || (s.dir < 0.0 && h[t] >= lim) { Some((lim, "limit")) } else { None };
            if let Some((px, kind)) = px {
                pend = None;
                if let Some(tr) = cur.take() { out.push(done(tr, t, px, "opposite break", t - 1)); }
                let dist = s.dir * (px - s.stop) / px;
                let w = if risk > 0.0 && dist > 0.0 { (risk / dist).min(1.0) } else { 1.0 };
                let tr = Trade { dir: s.dir, legs: vec![Leg { i: t, px, w }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: kind, signal_i: to, open: true, exits: vec![] };
                if dist <= 0.0 { out.push(done(tr, t, px, "open beyond the stop", t)); } else { (cur, stop) = (Some(tr), s.stop); }
            }
        }
        if let Some(d) = cur.as_ref().map(|tr| tr.dir) {
            if (d > 0.0 && l[t] < stop) || (d < 0.0 && h[t] > stop) {
                let px = if d > 0.0 { o[t].min(stop) } else { o[t].max(stop) };
                out.push(done(cur.take().unwrap(), t, px, "stop", t));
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

/// Long side of the 1-2-3 reversal (p.92-93): per close, the low of the successful test if the entry is signalled on that close.
/// The short side is the same scan on negated prices.
fn one_two_three(h: &[f64], l: &[f64], c: &[f64], k: usize, n: usize, brk: bool) -> Vec<Option<f64>> {
    let swing = |v: &[f64], j: usize, up: bool| j >= k && j + k < v.len() && (j - k..=j + k).all(|i| i == j || if up { v[i] < v[j] } else { v[i] > v[j] });
    let mut out = vec![None; c.len()];
    for t in n..c.len() {
        let w = t + 1 - n;
        let cc = (w..=t).fold(w, |m, i| if l[i] <= l[m] { i } else { m });
        let a = (w..=cc).fold(w, |m, i| if h[i] > h[m] { i } else { m });
        let Some(b) = (a + 1..cc).rev().find(|&j| swing(h, j, true) && h[j] < h[a]) else { continue };
        let line = |i: usize| h[a] + (h[b] - h[a]) * (i - a) as f64 / (b - a) as f64;
        if (a..=cc).any(|i| h[i] > line(i) + 1e-9) { continue; }
        let Some(brk_i) = (cc + 1..=t).find(|&i| c[i] > line(i)) else { continue };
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
        notes: NOTE_123, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "schmacd_x" => Some(("schmacd_x", "Chua MACD crossover", "MACD 12/26/9, stop and reverse")),
        "schmacd_sr_break" => Some(("schmacd_sr_break", "Chua support / resistance breakout", "swing levels, trailing stop")),
        "schmacd_123" => Some(("schmacd_123", "Chua 1-2-3 reversal", "trend line, failed test, trailing stop")),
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
            if x.c[t] > res[t] && x.c[t - 1] <= res[t] && sup[t] < x.c[t] { sig[t] = Some((Sig { dir: 1.0, stop: sup[t] }, res[t])); }
            else if x.c[t] < sup[t] && x.c[t - 1] >= sup[t] && res[t] > x.c[t] { sig[t] = Some((Sig { dir: -1.0, stop: res[t] }, sup[t])); }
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
            (Some(stop), _) => Some((Sig { dir: 1.0, stop: *stop }, 0.0)),
            (_, Some(stop)) => Some((Sig { dir: -1.0, stop: -stop }, 0.0)),
            _ => None,
        }).collect();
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
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "schmacd" && reviewed(def.id),
    label: "Chua shows these rules on US stocks (the MACD crossover on daily KLAC); they run on stocks, indices and ETFs, US and India.",
    basis: "Sammy Chua, Day Trade Your Way to Financial Freedom, ch.7 pp.66-67, 83-88, ch.9 pp.158-159 and Fig. 6.1; independent check authors/catalog-1214/K2w/schmacd_ref.py",
};
