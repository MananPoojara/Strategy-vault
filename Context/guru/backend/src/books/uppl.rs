//! Floyd Upperman, 'Commitments of Traders: Strategies for Tracking the Market and Trading Profitably' (Wiley 2006; research share copy), ch.6 'Plunger Patterns',
//! printed pp.82-85 (pdf p.103-105) and the 18-day moving average two-day rule (pdf p.66, p.111-112). Book id `uppl`.
//! Lane K4 (catalogue-1214, D057227; lead audit 16 Dec 2026 found the rule). The COT-based IMPA system is not coded. Independent reference authors/catalog-1214/k4/uppl_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "uppl";
const ID: &str = "uppl_plunger";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book shows plunger patterns on daily futures charts (S&P, wheat, copper, 10-year notes, hogs); here the price-only pattern runs on daily bars of actual stocks, ETFs and indices (US and NSE); the book's COT-based IMPA method is not coded (R4 #340).",
    basis: "Floyd Upperman, Commitments of Traders ch.6 printed pp.82-85 and the 18-day two-day rule; independent check authors/catalog-1214/k4/uppl_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints (pdf p.103-105): a forward plunger = the market meets or exceeds its 10-day low and closes in the upper 30 percent of the day's range, the day's range at least one-third of an average day's range; a reverse plunger is the mirror at a 10-day high; the market must exceed the plunger-day high (low) within three days or the plunger expires; the opposite plunger extreme must not be exceeded on a closing basis in those three days, or the plunger has failed; a secondary plunger within three days replaces the levels; the stop is the plunger-day low (high), best as a stop on the close only; 'I avoid buying or selling gap-opens'. The 18-day moving average two-day rule (p.66, 111-112) is the trend exit. Unstated: (1) the average day's range is the mean high-low range of the 20 days before the plunger day, and the 10-day window excludes the plunger day; (2) the entry is a stop order at the plunger-day high (low) on days 1 to 3 after it, a gap open beyond the entry level cancels the plunger, and a trade is entered only when flat; (3) the exit is the first close beyond the plunger-day extreme (stop on the close, filled at the next open), or two consecutive closes the other side of the 18-day average counted from the entry, filled at the next open (book p.111-112: 'the closing price must close over/under the 18-day moving average for two consecutive days'; the optional 'second close beyond the first' is not coded); (4) the two-day rule is applied to the whole position (the book uses it for the remaining 50 percent, which is not coded) ; the optional reading that it counts only once the 10-day average is above the 18-day average with both rising (simple averages of closes; shorts mirror) is not the default and is exposed as the parameter `armed` (1); no profit target. Daily stock, ETF and index bars are the data adaptation (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Plunger pattern: 10-day extreme reversal day, entry on the 1-3 day follow-through, close stop and 18-day two-day trailing exit", group: "Upperman · Commitments of Traders", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"A forward plunger occurs when the market meets or exceeds its 10-day low and then reverses intraday and closes in the upper 30 percent of the day's range\"; the range must be at least one-third of an average day's range (pdf p.103)",
            "E|\"the market must exceed the plunger day high within three days following the plunger; otherwise, the plunger expires\"; \"I avoid buying or selling gap-opens\" (pdf p.103, 105); reverse plunger is the mirror",
            "X|\"Stop placement on a forward plunger should be at the low of the plunger\", on the close only (pdf p.104-105); 18-day moving average two-day rule (pdf p.66, 111-112)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("uppl_plunger", "Plunger pattern", "reversal day follow-through")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("armed", "Two-day rule counts only after the 10-day average is above the 18-day average, both rising (1 = yes; a reading, not printed; default 0 = count from the entry)", 0., 0., 1., 1.), p("lookback", "Extreme lookback in days (printed 10)", 10., 3., 60., 1.), p("avg_range", "Average-range days (unstated; 20)", 20., 5., 100., 1.)])
}

struct Pos { dir: f64, e: usize, px: f64, ext: f64, armed: bool, below: u8, sig: usize }
#[derive(Clone, Copy)]
struct Setup { ph: f64, pl: f64, s: usize }

fn sma(c: &[f64], t: usize, n: usize) -> f64 { c[t + 1 - n..=t].iter().sum::<f64>() / n as f64 }
fn finish(p: &Pos, k: usize, px: f64, why: &str, open: bool) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: p.sig, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let lb = p.get("lookback").copied().unwrap_or(10.).round().max(2.) as usize;
    let armed_req = p.get("armed").copied().unwrap_or(0.) >= 0.5;
    let ar = p.get("avg_range").copied().unwrap_or(20.).round().max(2.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let warm = lb.max(ar).max(19);
    let mut out = Vec::new();
    let (mut lg, mut sh): (Option<Setup>, Option<Setup>) = (None, None);
    let mut pos: Option<Pos> = None;
    let mut exit_next: Option<&'static str> = None;
    for t in from.max(warm + 1)..=to {
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        if let Some(why) = exit_next.take() { if let Some(q) = pos.take() { out.push(finish(&q, t, o[t], why, false)); } }
        if pos.is_none() {
            for dir in [1., -1.] {
                let s = if dir > 0. { lg } else { sh };
                let Some(s) = s else { continue };
                if t > s.s + 3 { if dir > 0. { lg = None } else { sh = None } continue; }
                let lvl = if dir > 0. { s.ph } else { s.pl };
                if (dir > 0. && o[t] > lvl) || (dir < 0. && o[t] < lvl) { if dir > 0. { lg = None } else { sh = None } continue; }
                if (dir > 0. && h[t] > lvl) || (dir < 0. && l[t] < lvl) {
                    if dir > 0. { lg = None } else { sh = None }
                    pos = Some(Pos { dir, e: t, px: lvl, ext: if dir > 0. { s.pl } else { s.ph }, armed: false, below: 0, sig: s.s });
                    break;
                }
            }
        }
        // closing-basis failure of a pending plunger
        if pos.is_none() {
            if let Some(s) = lg { if c[t] < s.pl { lg = None; } }
            if let Some(s) = sh { if c[t] > s.ph { sh = None; } }
        }
        // exits decided at this close
        if let Some(q) = pos.as_mut() {
            if (q.dir > 0. && c[t] < q.ext) || (q.dir < 0. && c[t] > q.ext) { exit_next = Some("close stop"); }
            else {
                let (f, s, f1, s1) = (sma(c, t, 10), sma(c, t, 18), sma(c, t - 1, 10), sma(c, t - 1, 18));
                let trend = if q.dir > 0. { f > s && f > f1 && s > s1 } else { f < s && f < f1 && s < s1 };
                if trend || !armed_req { q.armed = true; }
                let beyond = if q.dir > 0. { c[t] < s } else { c[t] > s };
                if q.armed { if beyond { q.below += 1 } else { q.below = 0 } if q.below >= 2 { exit_next = Some("18-day two-day rule"); } }
            }
        }
        // new plunger at this close
        let rng = h[t] - l[t];
        if rng > 0. {
            let avg = (1..=ar).map(|k| h[t - k] - l[t - k]).sum::<f64>() / ar as f64;
            let lo10 = (1..=lb).map(|k| l[t - k]).fold(f64::MAX, f64::min);
            let hi10 = (1..=lb).map(|k| h[t - k]).fold(f64::MIN, f64::max);
            let pos_in = (c[t] - l[t]) / rng;
            if rng >= avg / 3. {
                if l[t] <= lo10 && !crate::connors::dm_gt(0.7, pos_in, 0.7) { lg = Some(Setup { ph: h[t], pl: l[t], s: t }); }
                if h[t] >= hi10 && !crate::connors::dm_gt(pos_in, 0.3, 0.3) { sh = Some(Setup { ph: h[t], pl: l[t], s: t }); }
            }
        }
    }
    if let Some(q) = pos { out.push(finish(&q, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn run_bars(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn forward_plunger_enters_above_its_high_and_leaves_on_a_close_below_its_low() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..25).map(|_| (100., 102., 98., 100.)).collect();
        v.push((99., 99.5, 90., 98.)); // 10-day low undercut, close in the upper 30% (range 9.5, close at 84%), range >= 1/3 avg
        v.push((98., 100., 97., 99.)); // high 100 > plunger high 99.5: entry at 99.5
        v.push((99., 99., 85., 88.)); // close 88 < plunger low 90 -> exit at the next open
        v.push((87., 88., 86., 87.));
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1., 26, 28));
        assert!((t[0].legs[0].px - 99.5).abs() < 1e-9 && (t[0].exit_px - 87.).abs() < 1e-9);
    }
    #[test]
    fn a_gap_open_above_the_plunger_high_cancels_the_plunger() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..25).map(|_| (100., 102., 98., 100.)).collect();
        v.push((99., 99.5, 90., 98.));
        v.push((101., 103., 100., 102.)); // opens above 99.5
        v.push((102., 104., 101., 103.));
        assert!(run_bars(&v).is_empty());
    }
    /// Dumps the card's trades on one ticker of us_data.csv (UPPL_CSV, UPPL_T, UPPL_DUMP) for authors/catalog-1214/k4/uppl_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("UPPL_CSV"), std::env::var("UPPL_T"), std::env::var("UPPL_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
