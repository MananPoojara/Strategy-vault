//! Victor Sperandeo, "Trader Vic II: Principles of Professional Speculation" (Wiley, 1994).
//! Most trading rules in the book need chart judgement or lack an exit; only the 2B sell-stop rule (printed pp.76-78) is coded (K1, 19 Dec 2026, D037891).
//! The 200-day MA rule (p. 156) repeats svmws_200d_gordon and the 2B / 1-2-3 repeat svmws_2b / svmws_123 (noted, not re-listed
//! except where the wording adds a mechanical detail). Source: library/svtv2/.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "svtv2";
const ID_2B: &str = "svtv2_2b_stop";
const ID_4D: &str = "svtv2_four_day";
const ID_4C: &str = "svtv2_four_day_corollary";
const ID_LB: &str = "svtv2_line_breakout";
const NOTE_LB: &str = "Four counted choices (R4 #1136, #1185): (1) the line is the range of the last 20 days (parameter; the book: any of the three trends) (2) heavy volume is more than 1.5 times the range days' average (skipped where there is no volume, as printed, pdf p.79) (3) the profit exit is the opposite breakout (none is printed; the stop is) (4) 'buy the market' fills at the next open, because the day's volume is known only at its close. The range is at most 5 percent high, the size of the book's own trading-range example (pdf p.110). No trade if that open is already back through the line.";
const NOTE_4: &str = "Four counted choices (R4 #1136, #1185): (1) an 'intermediate move' is a move of at least 10 percent (the book gives no size; it calls the intermediate trend weeks to months, pdf p.54) (2) measured over the last 63 days (parameter) (3) the profit exit is the opposite signal of the same rule (none is printed; the stop is) (4) the fill at the next open after the signal's close. Long and short.";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && (def.id == ID_2B || def.id == ID_4D || def.id == ID_4C || def.id == ID_LB),
    label: "The book shows these rules on index and futures charts (p.78, 160-162); here they run on daily bars of actual indices, ETFs and stocks (US and NSE), long and short as printed (R4 #340).",
    basis: "Victor Sperandeo, Trader Vic II pp.76-78, 160-162 (R4 #1136); independent check authors/needs-data-1224/k1-973/svtv2b_cmp.py.",
};
const NOTE_2B: &str = "[8 counted unstated readings, one per item; more than four, so the card stays withheld (R4 #400, #403)] Page numbers are the pdf pages of the extracted file. (1) the previous high (low) = the highest high (lowest low) of the previous 20 days (the book: a short-term, intermediate or major swing, pdf p.76; n is a parameter); (2) 'in an uptrend' (downtrend) = the close before the penetration is above (below) its 50-day average; (3) 'immediately drop below' = within the next 2 days (the printed 1 to 2 days short-term window; 7 to 10 days is the intermediate one); (4) 'fail to carry through' = no close beyond the penetration extreme before the drop; (5) the sell stop fills at the previous high, or at the open if it gaps lower (buy stop above the previous low for the mirror); (6) the profit exit is not printed (only the buy stop at the 2B high, the highest high since the penetration day): the position is closed at the close of the 10th bar after entry (parameter); (7) the stop is tested from the bar after the entry bar, because the order of the entry and the stop inside the entry bar is unknown (R4 #175: the entry bar reaches the stop in 41.5 percent of the SPY and 44.4 percent of the QQQ trades). Long and short as printed. (8) while the sell (buy) stop order works, a new 2B setup is skipped, also after the order is cancelled or runs out; the next one is read from the close of that bar (R4 #973). The book shows one worked NASDAQ trade (sell 640, stop 644) and no result table.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir: "Long/Short", status, needs_volume: false, needs_vix: false, needs_series: &[],
        book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    let g10 = "Ch. 10 The Technical Principles of Market Analysis Applied";
    vec![
        d("svtv2_2b_stop", "2B rule: sell on a stop below the previous high after a failed new high, buy stop at the 2B high", g10,
          NotTestable("Withheld (R4 #175, K1 19 Dec 2026): coded and checked, but on daily bars the entry bar itself reaches the buy stop at the 2B high in 41.5 percent of the SPY trades and 44.4 percent of the QQQ trades (limit 5 percent), so the order of the entry and the stop inside the bar cannot be known; it needs minute bars to sequence. Eight counted readings (R4 #400, more than four) are on the card."),
          &["E|\"In an uptrend, if prices penetrate the previous high, fail to carry through, and then immediately drop below the previous high, then the trend is apt to reverse\" (pdf p.76)",
            "E|\"the ideal way to capitalize on a 2B is to sell on a stop when prices break below the previous high\" (pdf p.77); the short-term 2B drops back within 1-2 days (pdf p.76); the mirror buys on a stop above the previous low",
            "X|\"After selling, you then put in a buy stop at the 2B high\" (pdf p.77); the worked NASDAQ example sells at 640 with the buy stop at 644 (pdf p.78)"],
          NOTE_2B),
        d(ID_LB, "Trading a market that draws a line", g10, Live,
          &["F|\"Draw horizontal lines corresponding to the highest and lowest points of the trading range\" (p. 151) [choice 1: the last 20 days; at most 5 percent high, pdf p.110]",
            "E|\"If the market breaks out above the top horizontal line on heavy volume, buy the market with a sell stop at the point of the breakout\"; below the bottom line, sell with a buy stop (p. 151) [choice 2: heavy volume = 1.5 times the range average]; next open [choice 4]",
            "X|[choice 3] Exit at the next open after the opposite breakout"],
          NOTE_LB),
        d(ID_4D, "Four-day rule", g10, Live,
          &["E|\"When the market has a reversal, in the form of a 4-day up or down sequence from a high or a low, after an intermediate move has taken place, the odds of the trend having changed is very high\" (p. 160): four higher closes right after the low (lower closes after the high) [choices 1-2: the move is at least 10 percent within 63 days]; next open [choice 4]",
            "X|Stop at that low (high for a short): \"it should never trade below the low\" (p. 160)",
            "X|[choice 3] Exit at the next open after the opposite four-day signal"],
          NOTE_4),
        d(ID_4C, "Four-day corollary", g10, Live,
          &["E|\"After a long move of intermediate proportions, when you have a 4day (or longer) sequence in the direction of the trend, the first day in the opposite direction often signifies the top or bottom\" (p. 161) [choices 1-2: a move of at least 10 percent within 63 days]; next open [choice 4]",
            "X|\"use the high of the 5-day sequence as your stop\" (p. 162; the low for a long)",
            "X|[choice 3] Exit at the next open after the opposite corollary signal"],
          NOTE_4),
        d("svtv2_gap_rule", "Gap rule", "Ch. 11 The Principles of Technical Analysis Applied",
          NotTestable("needs the hand-drawn trend line; no entry order or exit"),
          &["E|\"when you have a gap above or below a trend line, it indicates an important change ... The gap must break the trend line\" (p. 168)"], "Not coded."),
        d("svtv2_3day_hl", "High-low 3-day rule", "Ch. 11 The Principles of Technical Analysis Applied",
          NotTestable("entry needs 'a reversal' 'after a large move (subjective)' and a trend-line break (p. 169); 'the high or low of the third day' is not identified"),
          &["E|\"When a reversal occurs, to the extent that it goes above or below a three day high or low, you go long or short\" (p. 168)",
            "X|\"You use the high or low of the third day as your stop, and if that stop is hit, you then reverse your position\" (p. 168)"],
          "Book: lumber Jan-Jun 1993 'would have made $15,000 per contract' using it as a system (p. 194); he does not use it alone. Not coded."),
        d("svtv2_opening_range", "S&P futures opening-range day trade", "Ch. 13 A Professional Method of Day Trading",
          NotTestable("opening-range length undefined; half the position exits 1 point above the open, the other half has no exit; intraday futures"),
          &["E|\"if the market trades above the opening range today, you should buy with a stop one tick below the high of the range\" (p. 230)",
            "X|\"a key point to take a partial profit ... is one point (one 'handle') above the opening price ... you sell one-half your position\" (p. 231)"],
          "Not coded."),
        d("svtv2_life_expectancy", "Market life-expectancy profiles", "Ch. 9 The Technical Basis of Risk-Reward Analysis",
          NotTestable("a statistical description of Dow trend durations used for odds; no entry or exit"),
          &["F|Duration and extent percentiles of Dow primary/intermediate swings (Ch. 9)"], "Not coded."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id.starts_with("svtv2_") && catalogue().iter().any(|s| s.id == id) {
        return Some(("svtv2_rules", "Trader Vic II chart rules", "chart rules"));
    }
    None
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == ID_LB {
        return Some(vec![p("len", "[choice] Days of the trading range", 20., 10., 63., 1.), p("height", "Range at most this high, percent (book's example: 5, pdf p.110)", 5., 2., 15., 1.), p("vol", "[choice] Heavy volume: times the range average (0 off)", 1.5, 0., 3., 0.25)]);
    }
    if id == ID_4D || id == ID_4C {
        return Some(vec![p("move", "[choice] Intermediate move, percent", 10., 5., 30., 1.), p("days", "[choice] Days the move is measured over", 63., 21., 252., 21.)]);
    }
    (id == ID_2B).then(|| vec![p("n", "Days of the previous high (low)", 20., 5., 60., 5.), p("trend", "Days of the uptrend average", 50., 20., 200., 10.), p("win", "Days to drop back (printed 1-2; 7-10 intermediate)", 2., 1., 10., 1.), p("hold", "Profit exit: close of the nth bar after entry", 10., 2., 40., 2.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    use crate::connors::Leg;
    if id == ID_4D || id == ID_4C {
        if from > to || to >= x.r.len() { return None; }
        let q = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return Some(with_stop(x, from, to, |i| four_signal(x, i, id == ID_4C, q("move", 10.) / 100., q("days", 63.).round().max(2.) as usize)));
    }
    if id == ID_LB {
        if from > to || to >= x.r.len() { return None; }
        let q = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return Some(with_stop(x, from, to, |i| line_signal(x, i, q("len", 20.).round().max(2.) as usize, q("height", 5.) / 100., q("vol", 1.5))));
    }
    if id != ID_2B || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let (n, tr, win, hold) = (g("n", 20.), g("trend", 50.), g("win", 2.), g("hold", 10.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let sma = |t: usize| c[t + 1 - tr..=t].iter().sum::<f64>() / tr as f64;
    let mk = |d: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] };
    let mut out = Vec::new();
    let mut t0 = from.max(n.max(tr) + 1);
    while t0 < to {
        // a 2B high: penetration of the previous n-day high in an uptrend (short), or of the previous low in a downtrend (long)
        let ph = h[t0 - n..t0].iter().cloned().fold(f64::MIN, f64::max);
        let pl = l[t0 - n..t0].iter().cloned().fold(f64::MAX, f64::min);
        let m = sma(t0 - 1);
        let side = if h[t0] > ph && c[t0 - 1] > m { -1. } else if l[t0] < pl && c[t0 - 1] < m { 1. } else { t0 += 1; continue };
        let lvl = if side < 0. { ph } else { pl };
        let (mut ext, mut found, mut end) = (if side < 0. { h[t0] } else { l[t0] }, None, t0 + win);
        for t in t0 + 1..=(t0 + win).min(to) {
            let hit = if side < 0. { l[t] < lvl } else { h[t] > lvl };
            if hit { found = Some((t, ext)); break; }
            // no carry through: a close beyond the penetration extreme cancels the setup
            if (side < 0. && c[t] > ext) || (side > 0. && c[t] < ext) { end = t; break; }
            if side < 0. { ext = ext.max(h[t]); } else { ext = ext.min(l[t]); }
        }
        // R4 #973: the older order holds; the next setup is read at the close of the bar on which it ends
        let Some((t, stop)) = found else { t0 = end.max(t0 + 1); continue };
        let px = if side < 0. { o[t].min(lvl) } else { o[t].max(lvl) };
        let last = (t + hold).min(to);
        let mut ex = None;
        for k in t + 1..=last {
            let sh = if side < 0. { h[k] >= stop } else { l[k] <= stop };
            if sh { ex = Some((k, if side < 0. { o[k].max(stop) } else { o[k].min(stop) }, "buy stop at the 2B high")); break; }
            if k == t + hold { ex = Some((k, c[k], "time exit")); break; }
        }
        match ex {
            Some((k, xp, why)) => { out.push(mk(side, t, px, k, xp, why, false)); t0 = k + 1; }
            None => { out.push(mk(side, t, px, to, c[to], "open", true)); break; }
        }
    }
    Some(out)
}

/// The four-day rule's signal at the close of bar i: side (+1 long, -1 short) and the printed stop level.
fn four_signal(x: &Ctx, i: usize, corollary: bool, mv: f64, n: usize) -> Option<(f64, f64)> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    if i < n + 4 { return None; }
    let max = |a: usize, b: usize| h[a..=b].iter().cloned().fold(f64::MIN, f64::max);
    let min = |a: usize, b: usize| l[a..=b].iter().cloned().fold(f64::MAX, f64::min);
    for side in [1., -1.] {
        // `up(j)`: bar j closed in the direction `side`
        let up = |j: usize| side * (c[j] - c[j - 1]) > 0.;
        if !corollary {
            let e = i - 4; // the low (high) the sequence starts from
            if !(e + 1..=i).all(up) { continue; }
            let a = e + 1 - n;
            let ok = if side > 0. { l[e] <= min(a, e) && min(e + 1, i) > l[e] && 1. - l[e] / max(a, e) >= mv }
                     else { h[e] >= max(a, e) && max(e + 1, i) < h[e] && h[e] / min(a, e) - 1. >= mv };
            if ok { return Some((side, if side > 0. { l[e] } else { h[e] })); }
        } else {
            // the run of closes against `side` that ends at i-1, then the first close with `side` at i
            if !up(i) { continue; }
            let mut s = i - 1;
            while s > n && side * (c[s] - c[s - 1]) < 0. { s -= 1; }
            if i - 1 - s < 4 { continue; }
            let a = i + 1 - n;
            let (ok, stop) = if side < 0. { let top = max(s + 1, i); (top >= max(a, i) && top / min(a, i) - 1. >= mv, top) }
                             else { let bot = min(s + 1, i); (bot <= min(a, i) && 1. - bot / max(a, i) >= mv, bot) };
            if ok { return Some((side, stop)); }
        }
    }
    None
}

/// A breakout on bar i from the range of the n bars before it: side and the line broken (the stop).
fn line_signal(x: &Ctx, i: usize, n: usize, height: f64, vol: f64) -> Option<(f64, f64)> {
    if i < n { return None; }
    let top = x.h[i - n..i].iter().cloned().fold(f64::MIN, f64::max);
    let bot = x.l[i - n..i].iter().cloned().fold(f64::MAX, f64::min);
    let (up, down) = (x.h[i] > top, x.l[i] < bot);
    if up == down || (top - bot) / bot > height { return None; }
    let v = |j: usize| x.r[j].volume.unwrap_or(0.);
    let avg = (i - n..i).map(v).sum::<f64>() / n as f64;
    if vol > 0. && avg > 0. && v(i) > 0. && v(i) <= vol * avg { return None; }
    Some(if up { (1., top) } else { (-1., bot) })
}

/// Enter at the open after a signal with its stop; leave on the stop or at the open after the opposite signal.
fn with_stop(x: &Ctx, from: usize, to: usize, signal: impl Fn(usize) -> Option<(f64, f64)>) -> Vec<Trade> {
    use crate::connors::Leg;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut cur: Option<(Trade, f64)> = None;
    let mut sig: Option<(f64, f64)> = None; // signal of the previous close
    for i in from..=to {
        let mut inside = false; // R4 #1164: stopped inside bar i, so no new entry at bar i's open
        if let Some((mut t, stop)) = cur.take() {
            let gone = sig.is_some_and(|s| s.0 != t.dir);
            let through = if t.dir > 0. { l[i] <= stop } else { h[i] >= stop };
            let gap = t.dir * (o[i] - stop) <= 0.;
            if gap || gone || through {
                (t.exit_i, t.signal_i) = (i, i);
                t.exit_px = if gap || gone { o[i] } else { stop };
                t.reason = if gap || (!gone && through) { "stop".into() } else { "opposite signal".into() };
                inside = !gap && !gone;
                out.push(t);
            } else { cur = Some((t, stop)); }
        }
        if cur.is_none() && !inside {
            if let Some((d, stop)) = sig {
                if d * (o[i] - stop) > 0. {
                    let mut t = Trade { dir: d, legs: vec![Leg { i, px: o[i], w: 1. }], exit_i: i, exit_px: o[i], reason: String::new(), entry_kind: "open", signal_i: i - 1, open: false, exits: vec![] };
                    if if d > 0. { l[i] <= stop } else { h[i] >= stop } { t.exit_px = stop; t.reason = "stop".into(); t.signal_i = i; out.push(t); }
                    else { cur = Some((t, stop)); }
                }
            }
        }
        sig = signal(i);
    }
    if let Some((mut t, _)) = cur { (t.exit_i, t.exit_px, t.signal_i, t.open, t.reason) = (to, c[to], to, true, "open".into()); out.push(t); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stop_inside_the_bar_allows_no_entry_at_that_bars_open() {
        let r = super::super::sctraub::tests::bars(1200);
        let x = Ctx::new(&r, &r, &[]);
        // a long signal every day with a stop just under the close: stops inside bars are frequent
        let t = with_stop(&x, 1, r.len() - 1, |i| Some((1., x.c[i] * 0.995)));
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i && (w[1].legs[0].i > w[0].exit_i || w[0].exit_px == x.o[w[0].exit_i])); }
    }
    #[test]
    fn two_b_trades_in_order_with_a_stop_above_the_short_entry() {
        let r = super::super::sctraub::tests::bars(1200);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID_2B, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        for z in &t {
            let e = z.legs[0].i;
            assert!(z.exit_i > e || z.open);
            // a short sells at or below the previous 20-day high, a long buys at or above the previous 20-day low
            if z.dir < 0. { assert!(z.legs[0].px <= x.h[e - 20..e].iter().cloned().fold(f64::MIN, f64::max) + 1e-9); }
            else { assert!(z.legs[0].px >= x.l[e - 20..e].iter().cloned().fold(f64::MAX, f64::min) - 1e-9); }
            if !z.open && z.reason == "buy stop at the 2B high" { assert!(if z.dir < 0. { z.exit_px >= z.legs[0].px } else { z.exit_px <= z.legs[0].px }); }
        }
        assert!(run("svtv2_x", &x, 0, 5, &Params::new()).is_none());
    }
    #[test]
    fn a_setup_that_appears_while_the_order_waits_is_not_traded_later() {
        let mut r = super::super::sctraub::tests::bars(70);
        for (i, b) in r.iter_mut().enumerate() {
            let c = if i < 60 { 100. + 0.01 * i as f64 } else { 102. };
            (b.open, b.high, b.low, b.close) = (c, c + 0.5, c - 0.5, c);
        }
        (r[60].open, r[60].high, r[60].low) = (101., 103., 101.);
        (r[61].high, r[61].low, r[61].close) = (104., 101.6, 102.5); // newer setup while the first order waits
        (r[62].high, r[62].low) = (103.5, 101.5);
        r[60].low = 101.2;
        let t = run(ID_2B, &Ctx::new(&r, &r, &[]), 0, 69, &Params::new()).unwrap();
        assert!(t.iter().all(|z| z.legs[0].i < 60), "{:?}", t.iter().map(|z| z.legs[0].i).collect::<Vec<_>>());
    }
}
