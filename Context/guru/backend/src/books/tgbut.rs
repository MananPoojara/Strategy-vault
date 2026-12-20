//! T. G. Butaney, "How to Forecast Prices and Winners in Horse-Races" (c.1943; catalogue D051333), Part I, pdf pp.92-93 "Effects of the planets, transitting sensitive points, on the trend of prices of commodities":
//! "The following rules have been tried and have yielded cent percent correct results: (1) When the Sun transits 0 to 13 degrees Cancer, prices of all commodities will rise for those 13 days. (2) When Mars transits
//! 0 to 13 degrees Cancer, prices will rise for 20 days." Planetary longitudes are computed (R4 #502; Standish/JPL elements and the Sun's apparent longitude, shared with dwfa.rs), not held data.
//! Audit report authors/catalog-1214/audit-reads/reports/D051333.md. Lane K2 (catalogue 1214, 20 Dec 2026). Independent check authors/catalog-1214/K2w/tgbut_ref.py.
use crate::books::sctraub::days;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tgbut";
const ID: &str = "tgbut_cancer";
const NOTE: &str = "[Declared adaptation (R4 #340): the book says 'prices of all commodities'; the card runs on cotton futures (Norgate &CT), the first commodity of its Part III. Planetary positions computed (R4 #502): apparent tropical longitudes (aberration, nutation), good to about 0.01 degree, so a signal day moves by one day only when an ingress falls within about 2 hours of 0h UT.] Printed rules (1) and (2) only: the Sun, or Mars, entering 0-13 degrees of Cancer (tropical, Sayana longitude 90-103) means rising prices for 13 days (Sun) or 20 days (Mars); if both are in the zone together the rise is 'hectic'. [4 counted unstated readings, R4 #339] (1) Timing: the longitude is taken at 0h UT of each calendar day; the first day on which a body is inside 90-103 degrees (after a day outside) is the signal day, and the long is bought at the open of the first session after that day. (2) The 13 and 20 days are calendar days counted from the signal day; the long is sold at the open of the first session on or after the last day (no stop, no target). (3) Long only, flat otherwise: nothing is shorted. (4) Both bodies in the zone together (and the 'hectic rise' of the book): one unit, the windows merge and the later exit applies; no extra size. Rules (3)-(18) are not coded: they give no duration or are combinations of judged transits (decline rules have no exit); the book prints no results.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Butaney: long while the Sun (13 days) or Mars (20 days) transits 0-13 degrees Cancer (cotton futures)", group: "Butaney · planetary transit rules",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"When the Sun transits 0\u{b0} to 13\u{b0} Cancer, prices of all commodities will rise for those 13 days.\" (pdf p.92)",
            "E|\"(2) When Mars transits 0\u{b0} to 13\u{b0} Cancer, prices will rise for 20 days.\" (pdf p.92)",
            "X|the rise lasts the stated days (13 for the Sun, 20 for Mars); if both transit together \"expect a hectic rise in prices for those days\" (pdf p.92)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Butaney Sun/Mars in Cancer", "long 13/20 days from the ingress")) }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("sun_days", "Days of rise after the Sun enters 0-13 degrees Cancer (13)", 13., 1., 40., 1.), p("mars_days", "Days of rise after Mars enters 0-13 degrees Cancer (20)", 20., 1., 60., 1.)])
}

fn in_zone(lon: f64) -> bool { (90.0..103.0).contains(&lon) }

/// signal days (days since 1970-01-01) on which the body (0 = Sun, 1 = Mars) is inside the zone after a day outside it
pub fn signal_days(from_day: i64, to_day: i64, body: usize) -> Vec<i64> {
    // dwfa's longitudes carry the precession and (for the Sun) the aberration; the nutation in longitude (Meeus ch.25, -0.00478 sin(omega)) is added here so the ingress hour is right to ~2 hours
    let lon = |d: i64| { let jd = d as f64 + 2440587.5; let l = super::dwfa::longitudes(jd); let t = (jd - 2451545.0) / 36525.0; (if body == 0 { l[0] } else { l[4] } - 0.00478 * (125.04 - 1934.136 * t).to_radians().sin()).rem_euclid(360.0) };
    let mut out = vec![];
    let mut prev = in_zone(lon(from_day - 1));
    for d in from_day..=to_day { let z = in_zone(lon(d)); if z && !prev { out.push(d); } prev = z; }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def).round() as i64;
    let dd: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let (sun_n, mars_n) = (g("sun_days"), g("mars_days"));
    let mut w: Vec<(usize, usize, usize)> = vec![]; // (entry bar, exit bar, signal bar)
    for (body, n) in [(0usize, sun_n), (1, mars_n)] {
        for s in signal_days(dd[from] - 1, dd[to], body) {
            let e = dd.partition_point(|&v| v <= s);
            if e < from || e > to { continue; }
            w.push((e, dd.partition_point(|&v| v < s + n).max(e + 1), e.saturating_sub(1)));
        }
    }
    w.sort();
    let mut merged: Vec<(usize, usize, usize)> = vec![];
    for (e, x_, s) in w { match merged.last_mut() { Some(l) if e < l.1 => l.1 = l.1.max(x_), _ => merged.push((e, x_, s)) } }
    Some(merged.into_iter().map(|(e, xi, s)| if xi <= to {
        Trade { dir: 1.0, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: xi, exit_px: x.o[xi], reason: "rise period over".into(), entry_kind: "open", signal_i: s, open: false, exits: vec![] }
    } else {
        Trade { dir: 1.0, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: s, open: true, exits: vec![] }
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn solstice_ingress_dates_and_mars_opposition() {
        // Sun enters Cancer (summer solstice): 2000-06-21 01:48 UT -> the first 0h value inside the zone is 22 Jun; 2020-06-20 21:44 UT -> 21 Jun 0h is inside, 20 Jun 0h is not
        let d = |y: i32, m: u32, dd: u32| days(&format!("{y}-{m:02}-{dd:02}"));
        assert_eq!(signal_days(d(2000, 6, 1), d(2000, 7, 31), 0), vec![d(2000, 6, 22)]);
        assert_eq!(signal_days(d(2020, 6, 1), d(2020, 7, 31), 0), vec![d(2020, 6, 21)]);
        // 2008: the Sun enters Cancer at 23:59 UT on 20 June, a minute before 0h of the 21st -> signal 21 Jun
        assert_eq!(signal_days(d(2008, 6, 1), d(2008, 7, 31), 0), vec![d(2008, 6, 21)]);
        // Mars at opposition (2018-07-27 ~ Sun + 180 degrees), tolerance 1 degree
        let l = super::super::dwfa::longitudes(d(2018, 7, 27) as f64 + 2440587.5);
        let dif = ((l[4] - l[0] - 180.0 + 540.0).rem_euclid(360.0)) - 180.0;
        assert!(dif.abs() < 1.0, "{dif}");
    }
    #[test]
    fn long_from_the_open_after_the_ingress_to_the_open_after_the_stated_days() {
        let r: Vec<Row> = (0..60).map(|i| { let dt = days("2000-06-10") + i; let (y, m, dd) = ymd(dt); Row { ticker: "T".into(), date: format!("{y}-{m:02}-{dd:02}"), open: 100. + i as f64, high: 200., low: 1., close: 100. + i as f64, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        let z = &t[0]; // Mars signal 17 Jun (bar 7) -> buy 18 Jun (bar 8), 20 days to 7 Jul (bar 27); the Sun window (buy bar 13, sell bar 25) lies inside it, so the two merge into one trade with the later exit
        assert_eq!((z.legs[0].i, z.exit_i), (8, 27), "{:?}", t.iter().map(|z| (z.legs[0].i, z.exit_i)).collect::<Vec<_>>());
        assert!(run("tgbut_x", &x, 0, 5, &Params::new()).is_none());
    }
    fn ymd(d: i64) -> (i64, i64, i64) { let z = d + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097; let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (if m <= 2 { y + 1 } else { y }, m, dd) }
}
