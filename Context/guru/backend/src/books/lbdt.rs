//! Le Beau and Lucas, "Day Trading Systems and Methods" (pdf pp.39-41): Swing Reversals plus Stochastics. (The 5-25 Envelope Method of pp.8-9 is the same rule as the withheld lebcafm_dt_5_25 and is not a second card; REV-1217a: 37.3% of its 30-minute SPY trades depend on the order inside a bar.) Old text: a bar closes 5 points outside a 5-period envelope of 0.25 percent, enter against it when
//! the next bar closes back inside, stop at the extreme just before the entry, stop to break-even after 75 points, target the opposite envelope boundary; (b) Swing Reversals plus Stochastics: a three-bar reversal with the
//! 9-period slow stochastic %D below 30 (above 70), buy the open of bar 4, stop a tick or two beyond the swing, exit on an opposite reversal or at the close; catalogue book D039330, audit report
//! authors/catalog-1214/audit-reads/reports/D039330.md. Book id `lbdt`. Lane K2 (catalogue 1214, 17 Dec 2026). Independent check authors/catalog-1214/K2w/lbdt_ref.py. SPY 1-minute bars, R4 #476.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::session_open;

pub const BOOK: &str = "lbdt";
pub const SWING: &str = "lbdt_swing_stoch";
fn ours(id: &str) -> bool { id == SWING }
pub fn reviewed(id: &str) -> bool { ours(id) }

const NOTE_SWING: &str = "[Declared adaptation (R4 #340, #476) + 5 card-specific unstated choices, numbered one per item] The book trades 30-minute S&P futures: the card runs on the 1-minute bars of SPY resampled to 30-minute bars from the 09:30 open, one running series. Pattern (Exhibit 13): bar 2 makes a new low (below bar 1's low) and closes below bar 1's close; bar 3's low is above bar 2's low and its close above bar 2's close: buy at the open of bar 4 when the slow stochastic %D at bar 3 is below 30; sells are the mirror (new high, %D above 70). All three bars and bar 4 are in one session. (1) The slow stochastic is (9, 3, 3): the 9-bar raw %K ((close - lowest low) / (highest high - lowest low) x 100, 50 if flat), averaged over 3 for the slow %K, averaged over 3 for %D, which is the line the rule reads. (2) 'A new market low' = below bar 1's low (strict). (3) 'A tick or two' = 2 ticks of 0.01: the stop is 0.02 beyond bar 2's low (high). (4) The exit on an opposite pattern is the open of the bar after it (the same open reverses the position when that pattern's own stochastic condition holds); otherwise the close of the day's last bar. (5) Rule 4 also says 'If this stop is too far away to be comfortable, use a tighter dollar stop': no size is printed and it is not run. Labelled engine conventions, not counted: the stop is tested on each bar before the exit, a gap fills at the open, one position at a time, no costs. The book prints a chart illustration, no performance table.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id: &'static str, name: &'static str, notes: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Day Trading Systems and Methods (pp.8-9, 39-41)", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes, claim: None, rules };
    vec![
        mk(SWING, "Le Beau Swing Reversals plus Stochastics: 30-minute three-bar reversal with the 9-period slow stochastic %D below 30 (above 70)", NOTE_SWING, &[
            "F|\"Use 30-minute bars on the S&P futures and a nine-period slow stochastic.\" (pdf p.40); bar 2 makes a new low and closes below bar 1's close, bar 3's low is above bar 2's low and its close above bar 2's close, buy the open of bar 4 (Exhibit 13)",
            "E|\"Enter the trade when you've observed a key reversal pattern that is accompanied by a stochastic reading (%D) below 30 for a buy pattern, or above 70 if it's a sell pattern.\" (pdf p.40)",
            "X|\"Set a protective stop a tick or two outside the swing high or low. If this stop is too far away to be comfortable, use a tighter dollar stop. Exit on any key reversal patterns in the opposite direction or at the close.\" (pdf p.40; the tighter-stop sentence is not run)"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { SWING => Some(("lbdt_swing_stoch", "Le Beau swing reversal with stochastic", "30-minute three-bar reversal, %D 30 / 70")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        SWING => Some(vec![p("len", "Stochastic length (9)", 9., 3., 30., 1.), p("lo", "Buy below %D (30)", 30., 5., 50., 1.), p("hi", "Sell above %D (70)", 70., 50., 95., 1.), p("tick", "Stop beyond the swing, dollars (0.02 = two ticks)", 0.02, 0.01, 0.5, 0.01)]),
        _ => None,
    }
}

struct B { day: usize, o: f64, h: f64, l: f64, c: f64, last: bool }
fn bars30(x: &Ctx, to: usize) -> Option<Vec<B>> {
    let mm = x.minutes?;
    let mut v: Vec<B> = vec![];
    for i in 0..=to {
        let date = &x.r[i].date;
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(&x.r[i].ticker, date);
        let mut slot = u16::MAX;
        let start = v.len();
        for m in min.iter().filter(|b| b.m >= open && b.m < 16 * 60) {
            let s = (m.m - open) / 30;
            if s != slot { slot = s; v.push(B { day: i, o: m.o, h: m.h, l: m.l, c: m.c, last: false }); }
            else { let b = v.last_mut().unwrap(); b.h = b.h.max(m.h); b.l = b.l.min(m.l); b.c = m.c; }
        }
        if v.len() > start { v.last_mut().unwrap().last = true; }
    }
    Some(v)
}
fn sma(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }).collect() }
fn trade(d: f64, e: &(usize, f64), x: &(usize, f64), why: &str) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e.0, px: e.1, w: 1. }], exit_i: x.0, exit_px: x.1, reason: why.into(), entry_kind: "open", signal_i: x.0, open: false, exits: Vec::new() }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !ours(id) || from >= to || to >= x.r.len() { return None; }
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let b = bars30(x, to)?;
    let nb = b.len();
    let mut out = vec![];
    {
        let (n, lo, hi, tick) = (g("len").round() as usize, g("lo"), g("hi"), g("tick"));
        let mut raw = vec![f64::NAN; nb];
        for i in n - 1..nb {
            let hh = b[i + 1 - n..=i].iter().map(|z| z.h).fold(f64::MIN, f64::max); let ll = b[i + 1 - n..=i].iter().map(|z| z.l).fold(f64::MAX, f64::min);
            raw[i] = if hh > ll { (b[i].c - ll) / (hh - ll) * 100. } else { 50. };
        }
        let dline = sma(&sma(&raw, 3), 3);
        // pattern at bar i (completed on its close): +1 buy pattern, -1 sell pattern
        let pat = |i: usize| -> i8 {
            if i < 2 || b[i].day != b[i - 2].day { return 0; }
            let (p1, p2, p3) = (&b[i - 2], &b[i - 1], &b[i]);
            if p2.l < p1.l && p2.c < p1.c && p3.l > p2.l && p3.c > p2.c { 1 } else if p2.h > p1.h && p2.c > p1.c && p3.h < p2.h && p3.c < p2.c { -1 } else { 0 }
        };
        let mut i = n + 5;
        while i + 1 < nb {
            let pt = pat(i);
            let d = if pt > 0 && dline[i] < lo { 1. } else if pt < 0 && dline[i] > hi { -1. } else { i += 1; continue };
            if b[i + 1].day != b[i].day || b[i + 1].day < from { i += 1; continue; }
            if b[i + 1].day > to { break; }
            let (ent, day) = (b[i + 1].o, b[i + 1].day);
            let stop = if d > 0. { b[i - 1].l - tick } else { b[i - 1].h + tick };
            let mut res: Option<(usize, f64, &str)> = None;
            let mut j = i + 1;
            loop {
                let z = &b[j];
                if (d > 0. && z.l <= stop) || (d < 0. && z.h >= stop) { let px = if d > 0. { z.o.min(stop) } else { z.o.max(stop) }; res = Some((j, px, "stop")); break; }
                                if z.last { res = Some((j, z.c, "day end")); break; }
                if pat(j) == -(d as i8) { res = Some((j + 1, b[j + 1].o, "opposite reversal")); break; }
                j += 1;
            }
            let (xj, xp, why) = res.unwrap();
            out.push(trade(d, &(day, ent), &(b[xj].day, xp), why));
            i = if why == "opposite reversal" { xj - 1 } else { xj };
            if why != "opposite reversal" { i += 0; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spy_only_and_unknown_ids_are_refused() {
        for tk in ["SPY", "SPX", "NIFTY 50", "AAPL"] {
            let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: tk.into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
            let x = Ctx::new(&r, &r, &[]);
            assert!(run(SWING, &x, 0, 30, &Params::new()).is_none(), "{tk}");
            assert!(run("lbdt_x", &x, 0, 30, &Params::new()).is_none());
        }
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && reviewed(def.id),
    label: "The book trades 30-minute S&P 500 futures; run on the 1-minute bars of SPY resampled to 30-minute bars, point amounts as percentages of the 1990 level, a declared adaptation (R4 #340, #476); every other instrument is refused.",
    basis: "Le Beau and Lucas, Day Trading Systems and Methods, pp.8-9, 39-41; independent check authors/catalog-1214/K2w/lbdt_ref.py",
};
