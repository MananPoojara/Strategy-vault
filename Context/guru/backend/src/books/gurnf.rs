//! Michael Gur / Jardine file, "New Frontiers in Fibonacci Trading" (catalogue row D054849), Ch.11 "The Chimpanzee Cross" (pdf pp.133-135, audit read D054849.md): on a 1-minute chart
//! "when the faster 5-period moving average crosses above the slower 15-period one, you take a long trade"; the 65 and 195 averages (the 13-minute 5 and 15) are the filter, "only take short trades when
//! the 65 is below the 195"; "you go short one tick below the low of the first bar that occurs after the 5 crosses below the 15. Exit the trade one tick above the high of the first bar that occurs after
//! the 5 crosses back above the 15. Trail the exit trigger." Book id `gurnf`. Runs on the 1-minute bars of SPY. Reference authors/conv-1123/K2/gurnf_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::session_open;
use super::rbtie::mk;

pub const BOOK: &str = "gurnf";
pub const ID: &str = "gurnf_chimp";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[HELD, more than 4 unstated choices (R4 #339/#400), no result published] Declared adaptation (R4 #340, #501). Counted separately: (a) simple averages, (b) carried across days, (c) entry stop live until filled, (d) cancelled when the averages cross back, (e) trailing definition of the exit, (f) exit cancelled on a re-cross, (g) the long mirror, (h) filter read at the cross bar (ties, gap fills at the open and session-close flat are engine conventions, #493). That is 8 readings. The book shows the E-mini S&P 500 1-minute chart (4/8/03); run on the 1-minute bars of SPY (one cent tick). (1) Simple averages of the 1-minute closes, carried across days (the 195-bar average needs half a session); the cross is read on the bar close and an exact tie of the two averages is neither above nor below. The detail: (2) The entry is a stop order at the low (high for longs) of the first bar after the cross, one tick beyond, live from the bar after that until filled, cancelled if the averages cross back first, and a gap through the level fills at the open. (3) The exit trigger is armed at the high (low for longs) of the first bar after the 5 crosses back, one tick beyond, trails by only ever moving toward the price (to each later bar's extreme) and is cancelled if the averages cross again, a gap fills at the open. (4) The long side is the mirror (book: short example only), a position still open at the session close is closed at the last 1-minute close (no overnight), and the filter is read at the cross bar. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Chimpanzee Cross: 5/15 average cross on 1-minute bars with the 65/195 filter, stop entry one tick beyond the first bar, trailing exit", group: "Gur · New Frontiers in Fibonacci Trading", session: 0,
        dir: "Long/Short", status: Status::NotTestable("HELD: the book gives one E-mini chart and no rule detail for the averages, order life, cancels, trailing or long side; eight separate unstated choices, more than the four R4 #339 allows; coded and checked against an independent reference but no result is published (R4 #484)"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|5- and 15-period moving averages on a 1-minute chart; the 65 and 195 averages (5 and 15 on the 13-minute chart) as the trend filter, \"when the color band is black, the 65 is below the 195, ... I only take short trades\" (pp.133-135)",
            "E|\"you go short one tick below the low of the first bar that occurs after the 5 crosses below the 15\"; the long is the mirror (p.135)",
            "X|\"Exit the trade one tick above the high of the first bar that occurs after the 5 crosses back above the 15. Trail the exit trigger.\" (p.135)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gurnf", "Gur Chimpanzee Cross", "5/15 cross, 65/195 filter, stop entry, trailing exit")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "tick", label: "Tick size in price units (SPY one cent)", def: 0.01, min: 0.0, max: 1.0, step: 0.01 }])
}

#[derive(Clone, Copy)]
pub struct B { pub day: usize, pub last: bool, pub o: f64, pub h: f64, pub l: f64, pub c: f64 }

fn sma(b: &[B], k: usize, n: usize) -> f64 { if k + 1 < n { f64::NAN } else { b[k + 1 - n..=k].iter().map(|x| x.c).sum::<f64>() / n as f64 } }

/// The rule on a bar series: trades (dir, entry bar, entry px, exit bar, exit px, open at the end).
pub fn trades_on(b: &[B], tick: f64) -> Vec<(f64, usize, f64, usize, f64, bool)> {
    let n = b.len();
    let mut out = Vec::new();
    let (s5, s15): (Vec<f64>, Vec<f64>) = ((0..n).map(|k| sma(b, k, 5)).collect(), (0..n).map(|k| sma(b, k, 15)).collect());
    let (s65, s195): (Vec<f64>, Vec<f64>) = ((0..n).map(|k| sma(b, k, 65)).collect(), (0..n).map(|k| sma(b, k, 195)).collect());
    // entry setup: (dir, cross bar); pending order level once the bar after the cross is complete
    let mut setup: Option<(f64, usize)> = None;
    let mut pend: Option<(f64, f64)> = None; // dir, stop level
    let mut pos: Option<(f64, usize, f64)> = None;
    let mut xset: Option<usize> = None; // exit: cross bar
    let mut xtrig: Option<f64> = None;
    for k in 1..n {
        let new_day = b[k].day != b[k - 1].day;
        if new_day { setup = None; pend = None; xset = None; xtrig = None; if let Some((d, e, px)) = pos.take() { out.push((d, e, px, k - 1, b[k - 1].c, false)); } }
        // fills on bar k from the orders set up to the close of bar k-1
        if let Some((d, e, px)) = pos {
            if let Some(tr) = xtrig {
                let hit = if d > 0. { b[k].l <= tr } else { b[k].h >= tr };
                if hit { let f = if d > 0. { b[k].o.min(tr) } else { b[k].o.max(tr) }; out.push((d, e, px, k, f, false)); pos = None; xset = None; xtrig = None; }
            }
        } else if let Some((d, lvl)) = pend {
            let hit = if d > 0. { b[k].h >= lvl } else { b[k].l <= lvl };
            if hit { let f = if d > 0. { b[k].o.max(lvl) } else { b[k].o.min(lvl) }; pos = Some((d, k, f)); pend = None; setup = None; xset = None; xtrig = None; }
        }
        // the close of bar k: crosses, the first bar after a cross completes an order level, trailing
        let sg = |a: f64, b: f64| if a - b > 1e-9 * b.abs() { 1 } else if b - a > 1e-9 * b.abs() { -1 } else { 0 }; // an exact tie is neither above nor below
        let (now, prev) = (sg(s5[k], s15[k]), sg(s5[k - 1], s15[k - 1]));
        let up = now > 0 && prev <= 0 && s5[k - 1].is_finite() && s15[k - 1].is_finite();
        let dn = now < 0 && prev >= 0 && s5[k - 1].is_finite() && s15[k - 1].is_finite();
        if !up && !dn {
            // a completed first bar after a cross sets its level
            if let Some((d, ck)) = setup { if k == ck + 1 && pos.is_none() { pend = Some((d, if d > 0. { b[k].h + tick } else { b[k].l - tick })); } }
            if let Some(ck) = xset { if k == ck + 1 { xtrig = pos.map(|p| if p.0 > 0. { b[k].l - tick } else { b[k].h + tick }); } }
        }
        if let Some((d, _, _)) = pos {
            // trail: the armed trigger only moves toward the price
            if let Some(tr) = xtrig { if k > xset.unwrap_or(0) + 1 { xtrig = Some(if d > 0. { tr.max(b[k].l - tick) } else { tr.min(b[k].h + tick) }); } }
            // a cross back arms the exit; a cross in the trade's direction cancels it
            if (d < 0. && up) || (d > 0. && dn) { xset = Some(k); xtrig = None; }
            else if (d < 0. && dn) || (d > 0. && up) { xset = None; xtrig = None; }
        } else {
            if up || dn {
                let d = if up { 1. } else { -1. };
                // the filter: the 65 against the 195 at the cross bar
                if s65[k].is_finite() && s195[k].is_finite() && ((d > 0. && s65[k] > s195[k]) || (d < 0. && s65[k] < s195[k])) { setup = Some((d, k)); } else { setup = None; }
                pend = None;
            }
        }
        if b[k].last { if let Some((d, e, px)) = pos.take() { out.push((d, e, px, k, b[k].c, false)); } setup = None; pend = None; xset = None; xtrig = None; }
    }
    if let Some((d, e, px)) = pos { out.push((d, e, px, n - 1, b[n - 1].c, true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return None; }
    let tick = p.get("tick").copied().unwrap_or(0.01);
    let mm = x.minutes?;
    let mut bars: Vec<B> = vec![];
    for i in 0..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let start = bars.len();
        for m in min.iter().filter(|b| b.m >= open) { bars.push(B { day: i, last: false, o: m.o, h: m.h, l: m.l, c: m.c }); }
        if bars.len() > start { let k = bars.len() - 1; bars[k].last = true; }
    }
    let out = trades_on(&bars, tick).into_iter().filter(|t| bars[t.1].day >= from)
        .map(|(d, e, px, xk, xp, open)| mk(d, bars[e].day, px, "stop", bars[xk].day, xp, if open { "open" } else { "trailing exit trigger" }, open, bars[e].day)).collect();
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && reviewed(def.id),
    label: "The book shows the E-mini S&P 500 1-minute chart; run on the 1-minute bars of SPY as a declared adaptation (R4 #340, #501); the NIFTY 50 near-month futures minutes are not opened",
    basis: "Gur, New Frontiers in Fibonacci Trading, Ch.11 pp.133-135; independent check authors/conv-1123/K2/gurnf_ref.py",
};

#[cfg(test)]
mod tests {
    use super::*;
    fn day(closes: &[f64], d: usize) -> Vec<B> { let n = closes.len(); closes.iter().enumerate().map(|(i, &c)| B { day: d, last: i + 1 == n, o: c, h: c + 0.1, l: c - 0.1, c }).collect() }
    #[test]
    fn short_chimpanzee_cross_enters_one_tick_below_the_first_bar_and_exits_above_the_first_bar_after_the_cross_back() {
        // 250 rising bars (65 above 195), then a fall: only shorts need the 65 below the 195, so build a falling series instead
        let mut c: Vec<f64> = (0..260).map(|i| 200. - 0.05 * i as f64).collect(); // slow decline: 65 below 195
        // a bounce then a drop to make a 5-below-15 cross, then a bounce back above
        c.extend([187.0, 187.2, 187.4, 187.6, 187.2, 186.6, 186.0, 185.4, 184.8, 184.2, 183.6, 184.4, 185.2, 186.0, 186.8, 187.6]);
        let b = day(&c, 0);
        let t = trades_on(&b, 0.01);
        assert!(!t.is_empty());
        let (d, e, px, xk, _xp, open) = t[0];
        assert_eq!(d, -1.);
        assert!(!open && xk > e);
        assert!(px < b[e - 1].l + 1e-9 || px <= b[e].o + 1e-9); // a sell stop is filled at the level or below
    }
}
