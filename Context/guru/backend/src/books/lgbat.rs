//! Jeanne Long, "Basic Astrotech: A New Technique for Trading Commodities Using Geocosmic Energy Fields with Technical Analysis" (galacticinvestor.com, c.1988), "Trading Mercury in Sagittarius" pp.25-33 (pdf pp.25-26, 32-33; catalogue row D042681, audit report
//! authors/audit-reads/reports/D042681.md): heliocentric Mercury in Sagittarius on gold futures: rule 1 buy at the ingress (sell if a KRD or 2DRD forms on the trade day), rule 2 the entry day,
//! rule 3 two contracts with the first taken at 5 points, rule 4 a $1.50 stop below the low of the entry day for three days, rule 5 the 45 degree line, rule 6 exit at the close two days before
//! Mercury leaves (one day for a pm ingress), rule 7 the last three days. Book id `lgbat`. HELD card (R4 #484): more than four labelled readings; the code and the independent reference are kept,
//! no result is published. Mercury positions: E. M. Standish, JPL approximate planetary positions 1800-2050 (Table 1) plus general precession to the date. Lane K6 (19 Dec 2026).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lgbat";
const ID: &str = "lgbat_merc_sag";

// a, a', e, e', I, I', L, L', long.peri, long.peri', long.node, long.node' (Mercury)
const MERCURY: [f64; 12] = [0.38709927, 0.00000037, 0.20563593, 0.00001906, 7.00497902, -0.00594749, 252.25032350, 149472.67411175, 77.45779628, 0.16047689, 48.33076593, -0.12534081];

/// Heliocentric tropical longitude of Mercury (degrees) at Julian day `jd` (UT).
pub fn mercury_lon(jd: f64) -> f64 {
    let el = &MERCURY;
    let t = (jd - 2451545.0) / 36525.0;
    let (a, e, inc) = (el[0] + el[1] * t, el[2] + el[3] * t, el[4] + el[5] * t);
    let (l, w, om) = (el[6] + el[7] * t, el[8] + el[9] * t, el[10] + el[11] * t);
    let m = ((l - w + 180.0).rem_euclid(360.0)) - 180.0;
    let mr = m.to_radians();
    let mut ee = mr + e * mr.sin();
    for _ in 0..40 { ee -= (ee - e * ee.sin() - mr) / (1.0 - e * ee.cos()); }
    let (xp, yp) = (a * (ee.cos() - e), a * (1.0 - e * e).sqrt() * ee.sin());
    let (wr, or, ir) = ((w - om).to_radians(), om.to_radians(), inc.to_radians());
    let x = (wr.cos() * or.cos() - wr.sin() * or.sin() * ir.cos()) * xp + (-wr.sin() * or.cos() - wr.cos() * or.sin() * ir.cos()) * yp;
    let y = (wr.cos() * or.sin() + wr.sin() * or.cos() * ir.cos()) * xp + (-wr.sin() * or.sin() + wr.cos() * or.cos() * ir.cos()) * yp;
    (y.atan2(x).to_degrees() + 1.3969713 * t).rem_euclid(360.0)
}
fn jd_of(y: i32, m: u32, d: u32) -> f64 {
    let (mut yy, mut mm) = (y, m as i32);
    if mm <= 2 { yy -= 1; mm += 12; }
    let a = yy.div_euclid(100); let b = 2 - a + a.div_euclid(4);
    (365.25 * (yy + 4716) as f64).floor() + (30.6001 * (mm + 1) as f64).floor() + d as f64 + b as f64 - 1524.5
}
fn jd_date(s: &str) -> f64 { let p: Vec<i32> = s.split('-').filter_map(|v| v.parse().ok()).collect(); jd_of(p[0], p[1] as u32, p[2] as u32) }
/// Julian days (UT) at which the heliocentric longitude of Mercury crosses `target` degrees going up, between jd0 and jd1.
pub fn crossings(target: f64, jd0: f64, jd1: f64) -> Vec<f64> {
    let f = |j: f64| (mercury_lon(j) - target + 180.0).rem_euclid(360.0) - 180.0;
    let (mut out, mut a) = (vec![], jd0);
    while a < jd1 {
        let (fa, fb) = (f(a), f(a + 0.25));
        if fa < 0.0 && fb >= 0.0 && fa > -20.0 {
            let (mut lo, mut hi) = (a, a + 0.25);
            for _ in 0..45 { let mid = 0.5 * (lo + hi); if f(mid) < 0.0 { lo = mid } else { hi = mid } }
            out.push(hi);
        }
        a += 0.25;
    }
    out
}

const NOTE: &str = "[HELD: stated rules, audit read D042681 rules_found (R4 #502), but 7 labelled readings, more than the 4 allowed (#468(a), #484); coded with every reading listed, never presented as the book's own result] Printed (Basic Astrotech pp.25-33, gold futures, 12 trades 1986-88 with $18,850 printed): buy when heliocentric Mercury enters Sagittarius (sell if a KRD or 2DRD forms on the trade day, all rules reversed), enter at the close of the day before an am ingress or at the open of the day of a pm ingress (the previous trading day if it is a Sunday), two contracts, the first sold at +5 points, a stop $1.50 below the low of the entry day for the first three days, a 45-degree line from the last low after the close of day three with the stop .50 under it, exit at the close two days before Mercury leaves Sagittarius (one day for a pm departure), and in the last three days a stop .50 under the previous low and an exit on a KRD or 2DRD. Ingress dates computed from the JPL elements agree with the printed ones (7 Jan 1986 am, 18 Jan am, 5 Apr am, 15 Jun). Readings: (1) the printed dates and am or pm are Universal Time (the printed entries of 1986-88 fit UT, a Sunday or Monday-am ingress is taken at the Monday open, and the printed 16 Apr 1986 pm departure is 04:56 UT, which UT calls am); (2) KRD = a high above the previous high and at least 3 points above the last five highs with the close in the lowest third of the bar, 2DRD = a day closing within a tenth of its range of a new high followed by a day closing within a tenth of its range of its low; (3) the 45 degree line rises one point per day from the lowest low of the five bars before entry and the three after, and the regular trend line is not used; (4) a rule 4A reversal on a KRD or 2DRD in the first three days closes the trade at that close and opens the opposite trade; (5) the stop is checked before the target when one bar holds both; (6) entry at the printed day price on the back-adjusted series; (7) rule 7's exit on a KRD or 2DRD uses the same definitions.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Long heliocentric Mercury in Sagittarius on gold: buy at the ingress, two contracts, 5-point target, 45-degree stop, exit before Mercury leaves (HELD, 7 readings)", group: "Basic Astrotech \u{b7} Mercury in Sagittarius", dir: "Long/Short",
        status: Status::NotTestable("Withheld (R4 #339 / #484, lead REV-1219ad): honest count 6 to 8, more than four: KRD and 2DRD definitions, the 45 degree line (bundles three choices), rule 4A reverse-after-stop-out (not coded), Sunday ingress taken the previous day or the Monday open, the pm-ingress sell test, the UT reading; the Python reference mirrors the Rust code and is not independent, the #175 share is unmeasured; the code is kept, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Always BUY when Mercury enters Sagittarius. Unless on the day you are taking the trade a KRD or 2DRD forms, in which case SELL.\" (Rule 1, p.25)",
            "E|\"If Mercury enters Sagittarius on January 7 in the pm = take a trade on the OPEN on January 7. ... in the am = take a trade on the CLOSE of January 6.\" (Rule 2)",
            "X|Rule 3: two contracts, the first takes profit at 5 points ($500); Rule 4: stop $1.50 below the low of the entry day for three days; Rule 5: 45 degree line, stop .50 under it; Rule 6: exit at the close two days before Mercury leaves Sagittarius; Rule 7: last three days, stop .50 below the previous low, exit on a KRD or 2DRD",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Long Mercury in Sagittarius", "5-point target, 1.50 stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("tgt", "First contract target in points (printed 5)", 5., 1., 50., 0.5), p("stp", "Initial stop below the entry-day low in points (printed 1.50)", 1.5, 0.5, 20., 0.5)])
}

struct B<'a> { x: &'a Ctx<'a>, d: f64 }
impl<'a> B<'a> {
    // bar k in direction coordinates: a sell is the mirror image of a buy
    fn o(&self, k: usize) -> f64 { self.d * self.x.o[k] }
    fn h(&self, k: usize) -> f64 { if self.d > 0. { self.x.h[k] } else { -self.x.l[k] } }
    fn l(&self, k: usize) -> f64 { if self.d > 0. { self.x.l[k] } else { -self.x.h[k] } }
    fn c(&self, k: usize) -> f64 { self.d * self.x.c[k] }
    /// the adverse reversal (KRD / 2DRD for a buy) on bar k
    fn adverse(&self, k: usize) -> bool {
        if k < 6 { return false; }
        let (h, l, c) = (self.h(k), self.l(k), self.c(k));
        let r = h - l;
        let hi5 = (k - 5..k).map(|j| self.h(j)).fold(f64::MIN, f64::max);
        let kr = h > self.h(k - 1) && h >= hi5 + 3.0 && c <= l + r / 3.0;
        let (h1, l1, c1) = (self.h(k - 1), self.l(k - 1), self.c(k - 1));
        let dr = h1 > self.h(k - 2) && c1 >= h1 - (h1 - l1) / 10.0 && c <= l + r / 10.0;
        kr || dr
    }
}

fn manage(b: &B, e: usize, open_entry: bool, xbar: usize, tgt: f64, stp: f64, depth: u8, out: &mut Vec<Trade>, to: usize) {
    let d = b.d;
    let entry = if open_entry { b.o(e) } else { b.c(e) };
    let (target, mut stop) = (entry + tgt, b.l(e) - stp);
    let (mut c1, mut exits): (bool, Vec<(usize, f64, f64)>) = (true, vec![]);
    let mut line: Option<(usize, f64)> = None;
    let mut reversed: Option<usize> = None;
    let mut open = false;
    let k0 = if open_entry { e } else { e + 1 };
    let mut k = k0;
    let finish = |exits: &mut Vec<(usize, f64, f64)>, k: usize, px: f64, c1: bool| { exits.push((k, px, if c1 { 1.0 } else { 0.5 })); };
    loop {
        if k > to.min(xbar) { open = true; let kk = to.min(xbar); finish(&mut exits, kk, b.c(kk), c1); break; }
        let (o, h, l, c) = (b.o(k), b.h(k), b.l(k), b.c(k));
        if c1 && k > e && o >= target { exits.push((k, o, 0.5)); c1 = false; } // R4 #910: the half at its target fills at the open, before the stop
            if k > e && l <= stop { finish(&mut exits, k, if o <= stop { o } else { stop }, c1); break; }
        if c1 && h >= target { exits.push((k, if o >= target { o } else { target }, 0.5)); c1 = false; }
        if k == xbar { finish(&mut exits, k, c, c1); break; }
        let days = k - e;
        if days <= 3 && k > e && b.adverse(k) { finish(&mut exits, k, c, c1); reversed = Some(k); break; }
        if days == 3 { let lo = (e.saturating_sub(4)..=e + 3).fold((e, f64::MAX), |a, j| if b.l(j) < a.1 { (j, b.l(j)) } else { a }); line = Some(lo); }
        if let Some((jl, vl)) = line { stop = stop.max(vl + (k + 1 - jl) as f64 - 0.5); }
        if k + 3 >= xbar { if b.adverse(k) { finish(&mut exits, k, c, c1); break; } stop = stop.max(l - 0.5); }
        k += 1;
    }
    let exit_i = exits.last().map(|v| v.0).unwrap_or(e);
    let frac: f64 = exits.iter().map(|v| v.2).sum();
    let px = exits.iter().map(|v| v.1 * v.2).sum::<f64>() / frac.max(1e-9);
    out.push(Trade { dir: d, legs: vec![Leg { i: e, px: d * entry, w: 1.0 }], exit_i, exit_px: d * px, reason: if open { "open".into() } else if reversed.is_some() { "reversal pattern".into() } else { "stop or exit rule".into() },
        entry_kind: if open_entry { "open" } else { "close" }, signal_i: e, open, exits: exits.iter().map(|&(i, p, f)| (i, d * p, f)).collect() });
    if let (Some(r), true) = (reversed, depth < 2) {
        let nb = B { x: b.x, d: -d };
        if r < xbar { manage(&nb, r, false, xbar, tgt, stp, depth + 1, out, to); }
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (tgt, stp) = (g("tgt", 5.0), g("stp", 1.5));
    let bj: Vec<f64> = x.r.iter().map(|r| jd_date(&r.date)).collect();
    let first_ge = |j: f64| bj.partition_point(|&v| v < j - 1e-9); // index of the first bar on or after day jd0 j
    let (j0, j1) = (bj[from] - 10.0, bj[to] + 60.0);
    let sag = crossings(240.0, j0, j1);
    let cap = crossings(270.0, j0, j1);
    let ut_day = |ut: f64| { let day = (ut + 0.5).floor() - 0.5; (day, (ut - day) * 24.0) }; // the printed dates and am / pm are Universal Time (reading 1)
    let mut out = vec![];
    for &s in &sag {
        let Some(&cx) = cap.iter().find(|&&c| c > s) else { continue };
        let (sd, sh) = ut_day(s); let (cd, ch) = ut_day(cx);
        let si = first_ge(sd);
        let on_day = si < bj.len() && (bj[si] - sd).abs() < 1e-6;
        let prev_day = si > 0 && (bj[si - 1] - (sd - 1.0)).abs() < 1e-6;
        // am: the close of the calendar day before, else the open of the next trading day; pm: the open of the day, else the open of the next trading day
        let (e, open_entry) = if sh >= 12.0 { (si, true) } else if prev_day { (si - 1, false) } else { (si, true) };
        let _ = on_day;
        if e >= bj.len() { continue; }
        let ci = first_ge(cd);
        let cdi = ci < bj.len() && (bj[ci] - cd).abs() < 1e-6;
        let xbar = { let back = if ch >= 12.0 { 1 } else { 2 }; // last bar on or before day-1 (pm) or day-2 (am)
            let lim = cd - back as f64; bj.partition_point(|&v| v <= lim + 1e-9).saturating_sub(1) };
        let _ = cdi;
        if e < from || e < 6 || e >= to || xbar <= e + 1 { continue; }
        let sell = { let bb = B { x, d: 1.0 }; bb.adverse(if open_entry { e - 1 } else { e }) };
        let b = B { x, d: if sell { -1.0 } else { 1.0 } };
        manage(&b, e, open_entry, xbar, tgt, stp, 0, &mut out, to);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mercury_ingress_dates_match_the_printed_ones() {
        // printed (Basic Astrotech p.26, p.32): into Sagittarius 7 Jan 1986 am, 5 Apr 1986 am; into Capricorn 18 Jan 1986 am, 15 Jun 1988 (day before 16 Jun)
        let day = |j: f64| ((j - 5.0 / 24.0 + 0.5).floor()) as i64;
        let s = crossings(240.0, jd_of(1985, 12, 1), jd_of(1986, 6, 1));
        assert_eq!(day(s[0]), day(jd_of(1986, 1, 7) + 0.5)); assert_eq!(day(s[1]), day(jd_of(1986, 4, 5) + 0.5));
        let c = crossings(270.0, jd_of(1986, 1, 1), jd_of(1986, 2, 1));
        assert_eq!(day(c[0]), day(jd_of(1986, 1, 18) + 0.5));
        assert!((mercury_lon(s[0]) - 240.0).abs() < 1e-6);
    }
}

#[cfg(test)]
mod withheld_tests { #[test] fn withheld_not_live() { assert!(matches!(super::catalogue()[0].status, crate::connors::Status::NotTestable(_))); } }
