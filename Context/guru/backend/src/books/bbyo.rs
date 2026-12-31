//! Thomas Busby, "Winning the DayTrading Game" (Wiley 2005), ch.9 "Getting Down to Brass Tacks", index-fund rule (printed p.120-121; copy read in full from
//! `Trading Books/Thomas Busby -  Winning the DayTrading Game/Thomas Busby -  Winning the DayTrading Game.pdf`). Book id `bbyo`. Lane K4 (Q383, 23 Nov 2026).
//! Daily NSE indices (the book trades the S&P 500 and Nasdaq 100 index funds; declared R4 #340 adaptation). Independent check authors/code-1123/ref/bbyo_ref.py.
use super::rbtie::mk;
use super::rrsim::{g, o, pd, run_ts, sdef, A, P};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const ID: &str = "bbyo_yearly_open";
const NOTE: &str = "[Declared adaptation, R4 #340] Busby's index-fund rule (ch.9): 'I begin each year by recording the opening price of the S&P 500 and Nasdaq 100 futures. I calculate a 2.5 percent deviation up and down from the opens. If either of these levels is achieved, I trade the index funds either long or short ... If the market goes against me ... I exit the position when the market goes 2.5 percent above [below] the yearly open. I do not reverse the position and re-enter the market. I wait until the beginning of the next quarter and begin the deviation process again. If the market is going in my favor, I evaluate at the beginning of the second quarter. I record the open of the second quarter and again calculate a 2.5 percent deviation above and below the open. If the market moves 2.5 percent against me, I get out.' The book trades index funds; the vault runs it on each of daily NIFTY 50 and NIFTYBANK separately (the book's 'which index is strongest' choice between two indices is not coded). [Declared readings] (1) the reference is the open of the first bar of the calendar year for the first quarter and the open of the first bar of each later calendar quarter (the book's 'open of the second quarter' extended to every quarter); in the first quarter of the data the first bar's open; (2) a 2.5% level touched during a bar is a stop order at that price (a gap through it fills at the open), the entry stop and the exit stop being the same two levels; (3) on a bar that reaches both levels the order inside the bar is read from the daily bar (nearer extreme first): the first level enters, the other only exits, and no position is reversed; (4) after an exit the rule waits for the next quarter (no re-entry the same quarter) and an open position is carried into the next quarter with the new bands. The book gives no result for the rule. One position.";

const FOOL: &str = "bbyo_bigger_fool";
const BONDS: &str = "bbyo_bonds";
const GOLD: &str = "bbyo_gold";

const NOTE_FOOL: &str = "[Declared application, 3 unstated choices] The book (p.3) tells this as the 'Bigger Fool Theory' a broker taught the author for OPTIONS on oil stocks: 'A stock price would rise one day, we bought it on the second day, and we sold it on the following day.' Running it on shares is a declared application, not the book's trade, and the book itself warns about the odds (the same page reports the author's first stocks going to zero with no stops). Choices: (1) a rise is a close above the previous close; (2) buy at the second day's open; (3) sell at the third day's close. No stop is printed and none is added; one position.";
const NOTE_BONDS: &str = "[Declared readings, 4 unstated choices] Busby's 30-year bond rule (pp.128-129) on the Norgate back-adjusted &ZB contract: from April, buy when the price is above the yearly open and above the three-month average of monthly opens (the latest three, the current month's included), short when below both; stop 'by about ten ticks' (10/32) beyond both; 'Once I am profitable by about 5 percent, I move my stock to break even. Then, I keep a 5 percent trailing stop.' Choices: (1) signals and stops are tested on the daily close and filled at the next open; (2) the initial stop is set from the yearly open and the average at the signal and does not move until break even; (3) the trail follows the best close; (4) after an exit the same side needs a new signal: no new trade in that direction until its condition has failed. 5 percent is of the unadjusted price at the signal (differences on the adjusted series equal real point moves). The stop is the only exit, so there is no reversal. The book gives no result.";
const NOTE_GOLD: &str = "[Declared readings, 4 unstated choices] Busby's gold rule (p.130) on the Norgate back-adjusted &GC contract: buy above the yearly open and the 65-day average, sell below both ('far more often than not, I am a buyer'); protective stop beyond the average of the last three monthly opens (the current month's included); 'profit goal is $10.00 to $15.00 ... exit enough of my positions to cover any potential loss on my remaining positions or I exit the trade entirely' (the whole-position alternative is used; 10 is the default, 15 an option). Choices: (1) entry, stop and target are tested on the daily close and filled at the next open; (2) $10 is read as dollars per ounce; (3) no entry while the close is already beyond the stop level; (4) after an exit the same side needs a new signal: no new trade in that direction until its condition has failed. No distance beyond the average is printed, so a close beyond it exits. No April wait: the book prints it for bonds and oil only. The book gives no result.";

fn busby_fool(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (mut out, mut s) = (Vec::new(), from.max(1));
    while s < to {
        if x.c[s] <= x.c[s - 1] { s += 1; continue; }
        let (e, z) = (s + 1, s + 2);
        if z > to { out.push(mk(1., e, x.o[e], "open", to, x.c[to], "open", true, to)); break; }
        out.push(mk(1., e, x.o[e], "open", z, x.c[z], "third-day close", false, z));
        s = z;
    }
    out
}

/// (year's first open, average of the last three monthly opens) on each bar; None until January and three months are seen.
/// so that a close equal to an average compares as equal, not by float rounding
fn tie(v: f64) -> f64 { (v * 1e8).round() / 1e8 }

fn levels(x: &Ctx) -> Vec<Option<(f64, f64)>> {
    let (mut yo, mut months, mut ym) = (None, Vec::new(), "");
    x.r.iter().enumerate().map(|(i, b)| {
        let m = &b.date[0..7];
        if m != ym {
            if m.ends_with("-01") { yo = Some(x.o[i]); } else if !ym.is_empty() && ym[0..4] != m[0..4] { yo = Some(x.o[i]); }
            months.push(x.o[i]);
            ym = m;
        }
        let n = months.len();
        yo.filter(|_| n >= 3).map(|y| (y, tie(months[n - 3..].iter().sum::<f64>() / 3.)))
    }).collect()
}

/// bonds: target None; gold: Some(dollar target)
fn busby_trend(x: &Ctx, from: usize, to: usize, target: Option<f64>) -> Vec<Trade> {
    let lv = levels(x);
    let raw = x.series("RAW.Close").unwrap_or(&x.c);
    let mut avg65 = vec![None; x.c.len()];
    for i in 64..x.c.len() { avg65[i] = Some(tie(x.c[i - 64..=i].iter().sum::<f64>() / 65.)); }
    let cond = |i: usize| -> i8 {
        let Some((y, m)) = lv[i] else { return 0 };
        let c = x.c[i];
        let other = if target.is_some() { match avg65[i] { Some(a) => a, None => return 0 } } else if &x.r[i].date[5..7] < "04" { return 0 } else { m };
        if c > y && c > other { 1 } else if c < y && c < other { -1 } else { 0 }
    };
    let (mut out, mut blocked, mut i) = (Vec::new(), 0i8, from);
    while i < to {
        let d = cond(i);
        if d != blocked { blocked = 0; }
        let (Some((y, m)), true) = (lv[i], d != 0 && d != blocked) else { i += 1; continue };
        let s = d as f64;
        // gold: the stop must be on the protective side of the price
        if target.is_some() && s * (x.c[i] - m) <= 0. { i += 1; continue; }
        let (e, entry) = (i + 1, x.o[i + 1]);
        let first = if d > 0 { y.min(m) - 10. / 32. } else { y.max(m) + 10. / 32. };
        let five = 0.05 * raw[i];
        let (mut best, mut armed, mut exit) = (entry, false, (to, x.c[to], "open", true, to));
        for k in e..to {
            let c = x.c[k];
            let why = match target {
                Some(t) => {
                    if s * (c - entry) >= t { Some("profit target") }
                    else if lv[k].is_some_and(|(_, m)| s * (c - m) < 0.) { Some("three-month-open stop") }
                    else { None }
                }
                None => {
                    if s * (c - best) > 0. { best = c; }
                    armed |= s * (c - entry) >= five;
                    let stop = if armed { s * (s * entry).max(s * (best - s * five)).max(s * first) } else { first };
                    (s * (c - stop) < 0.).then_some(if armed { "break-even / 5% trail" } else { "initial stop" })
                }
            };
            if let Some(w) = why { exit = (k + 1, x.o[k + 1], w, false, k); break; }
        }
        out.push(mk(s, e, entry, "open", exit.0, exit.1, exit.2, exit.3, exit.4));
        if exit.3 { break; }
        blocked = d;
        i = exit.4; // the signal bar of the exit may give the other side
        if cond(i) == d { i += 1; }
    }
    out
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![sdef("bbyo", ID, "Busby yearly-open deviation: long / short at 2.5% above / below the quarter open, out at 2.5% against it, no re-entry until the next quarter", "Winning the DayTrading Game (ch.9 index rule)", "Long/Short", Status::Live, &[
        "F|\"I begin each year by recording the opening price of the S&P 500 and Nasdaq 100 Futures. I calculate a 2.5 percent deviation up and down from the opens.\" (second quarter: \"I record the open of the second quarter and again calculate a 2.5 percent deviation above and below the open\")",
        "E|\"If either of these levels is achieved, I trade the index funds either long or short, as indicated.\" (2.5% above the open = long, 2.5% below = short)",
        "X|\"If the market goes against me ... I exit the position when the market goes 2.5 percent above the yearly open. I do not reverse the position and re-enter the market. I wait until the beginning of the next quarter and begin the deviation process again.\"; \"If the market moves 2.5 percent against me, I get out.\"",
        ], NOTE),
        sdef("bbyo", FOOL, "Busby 'Bigger Fool': after an up day buy the next open, sell the following day's close", "Winning the DayTrading Game (ch.1)", "Long", Status::Live, &[
            "E|\"A stock price would rise one day, we bought it on the second day\" (p.3)", "X|\"and we sold it on the following day.\" (p.3)"], NOTE_FOOL),
        sdef("bbyo", BONDS, "Busby 30-year bond rule: yearly open and three monthly opens from April, ten-tick stop, break even and 5% trail", "Winning the DayTrading Game (ch.9)", "Long/Short", Status::Live, &[
            "E|\"if the bond price is above the yearly open and it is above the three-month moving average, I want to be a buyer\" (and the reverse to sell), from April (pp.128-129)",
            "X|\"stop is below the yearly open and the three-month moving average by about ten ticks ... profitable by about 5 percent ... break even ... 5 percent trailing stop\" (p.129)"], NOTE_BONDS),
        sdef("bbyo", GOLD, "Busby gold rule: yearly open and 65-day average, stop at the three monthly opens, $10 target", "Winning the DayTrading Game (ch.9)", "Long/Short", Status::Live, &[
            "E|\"If the price of gold is above the yearly open and above the 65-day moving average, I buy. If it is below ... I sell.\" (p.130)",
            "X|\"protective stop below the average price for the last three monthly opens. My profit goal is $10.00 to $15.00\" (p.130)"], NOTE_GOLD)]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some((ID, "Busby yearly-open deviation", "2.5% bands")), FOOL => Some((FOOL, "Busby Bigger Fool", "one-day follow-through")), BONDS => Some((BONDS, "Busby bonds", "yearly open trend")), GOLD => Some((GOLD, "Busby gold", "yearly open trend")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { match id { ID => Some(vec![pd("dev", "deviation from the open (percent)", 2.5, 0.5, 10., 0.5)]), GOLD => Some(vec![pd("target", "profit target, $ per ounce (printed 10 to 15)", 10., 1., 100., 1.)]), _ => None } }
fn quarter(d: &str) -> i32 { let (y, m): (i32, i32) = (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1)); y * 4 + (m - 1) / 3 }
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if matches!(id, FOOL | BONDS | GOLD) {
        if from >= to || to >= x.r.len() { return None; }
        return Some(match id { FOOL => busby_fool(x, from, to), BONDS => busby_trend(x, from, to, None), _ => busby_trend(x, from, to, Some(g(p, "target", 10.))) });
    }
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("at +2.5% of the open", "at +{dev}% of the open"), ("at -2.5% of the open", "at -{dev}% of the open")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let dev = g(p, "dev", 2.5) / 100.0;
    let (open, n) = (&x.o, x.c.len());
    let (mut r, mut locked, mut prev) = (open[0], false, 0i8);
    let mut armed: Option<(f64, f64)> = None;
    Some(run_ts(x, from, to, |i, st, _now, next| {
        if st.pos == 0 && prev != 0 { locked = true; }
        // a trade entered and closed on one bar never shows in the position: a touched entry stop locks too
        if let Some((up, dn)) = armed.take() { if st.pos == 0 && i > from && (crate::intraday::px_ge(x.h[i], up) || crate::intraday::px_le(x.l[i], dn)) { locked = true; } }
        prev = st.pos;
        if i + 1 >= n { return; }
        if quarter(&x.r[i + 1].date) != quarter(&x.r[i].date) { r = open[i + 1]; locked = false; }
        let (up, dn) = (r * (1.0 + dev), r * (1.0 - dev));
        match st.pos {
            // the exits stand before the entries: after an entry the other level only exits, never reverses (p.120)
            0 if !locked => {
                next.push(o(A::Xl, P::Stop(dn), "exit long at -2.5% of the open")); next.push(o(A::Xs, P::Stop(up), "exit short at +2.5% of the open"));
                next.push(o(A::Buy, P::Stop(up), "long at +2.5% of the open")); next.push(o(A::Sell, P::Stop(dn), "short at -2.5% of the open"));
                armed = Some((up, dn));
            }
            1 => next.push(o(A::Xl, P::Stop(dn), "exit long at -2.5% of the open")),
            -1 => next.push(o(A::Xs, P::Stop(up), "exit short at +2.5% of the open")),
            _ => {}
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_levels_in_one_bar() {
        let mut r = super::super::sctraub::tests::bars(100);
        for b in r.iter_mut() { (b.open, b.high, b.low, b.close) = (100., 100.5, 99.5, 100.); }
        let q2 = r.iter().position(|b| b.date.as_str() >= "2001-04-01").unwrap();
        (r[10].high, r[10].low) = (103., 97.);
        r[20].high = 103.;
        r[q2 + 3].high = 103.;
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2, "{:?}", t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i)).collect::<Vec<_>>());
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].open), (10, 10, false));
        assert_eq!((t[1].dir, t[1].legs[0].i), (1.0, q2 + 3));
    }
    #[test]
    fn busby_new_cards() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        for id in [FOOL, BONDS, GOLD] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty() && t.iter().all(|q| q.legs[0].i <= q.exit_i && q.signal_i <= q.exit_i), "{id}");
            assert!(t.windows(2).all(|w| w[0].exit_i <= w[1].legs[0].i), "{id} overlaps");
        }
        let t = run(FOOL, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let q = &t[0];
        assert!(x.c[q.legs[0].i - 1] > x.c[q.legs[0].i - 2] && q.exit_i == q.legs[0].i + 1 && q.signal_i == q.exit_i);
    }
    #[test]
    fn quarters_and_run() {
        assert_eq!(quarter("2026-03-31") + 1, quarter("2026-04-01"));
        assert_eq!(quarter("2025-12-31") + 1, quarter("2026-01-02"));
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        assert!(run("bbyo_x", &x, 0, 5, &Params::new()).is_none());
    }
}

// Instrument admission: Busby yearly-open rule 2026-11-23 (lane K4).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "bbyo" && def.id == "bbyo_yearly_open",
    label: "A rule for US index funds with no result shown; runs on daily NIFTY 50 and NIFTYBANK only (the two indices the independent reference covers; a declared application, R4 #340), not the author's test.",
    basis: "Busby, Winning the DayTrading Game ch.9 (index-fund rule); independent check authors/code-1123/ref/bbyo_ref.py",
};
