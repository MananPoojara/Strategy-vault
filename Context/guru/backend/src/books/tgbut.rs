//! T. G. Butaney, "How to Forecast Prices and Winners in Horse-Races" (c.1943; catalogue D051333), Part I, pdf pp.92-93 "Effects of the planets, transitting sensitive points, on the trend of prices of commodities":
//! "The following rules have been tried and have yielded cent percent correct results: (1) When the Sun transits 0 to 13 degrees Cancer, prices of all commodities will rise for those 13 days. (2) When Mars transits
//! 0 to 13 degrees Cancer, prices will rise for 20 days." Planetary longitudes are computed (R4 #502; Standish/JPL elements and the Sun's apparent longitude, shared with dwfa.rs), not held data.
//! Audit report authors/catalog-1214/audit-reads/reports/D051333.md. Lane K2 (catalogue 1214, 20 Dec 2026); rules 1-18 recoded by lane K6 (R4 #1094, 28 Dec 2026). Independent check authors/conv-1123/k6-held/tgbut_ref.py.
use crate::books::sctraub::days;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tgbut";
const LONG: &str = "tgbut_cancer"; // id kept from the first card (rules 1 and 2, Cancer)
const SHORT: &str = "tgbut_fall";
const LONG_RULES: &[i64] = &[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 13, 16];
const SHORT_RULES: &[i64] = &[3, 14, 17, 18];
const NOTE: &str = "[3 card-specific unstated choices, R4 #1094] Pdf pp.92-94 (printed 88-90), 'The following rules have been tried and have yielded cent percent correct results', 18 rules; the book prints no trades or statistics. The position is held while the printed planet position holds; option rule= picks one rule. Unstated: (1) fill: the position read at 0h UT of the day before a bar is taken or closed at that bar's open; (2) zone edge: 'x to y degrees' is read as longitude from x up to, not including, y; (3) the market, since most rules say 'all commodities' (rules 6 and 13 name grains and cotton and give no trade elsewhere). Fixed by the book or the ruling: tropical longitudes (the note names Raphael's Ephemeris), computed (R4 #502); Rahu and Ketu = the mean lunar node and its opposite; rule 5: any one of the three bodies is a signal ('a combination of the above two'); 'hectic' and 'severe' change no size; rule 10's seventh house = the opposite sign; rule 18 retrograde = longitude below the day before. Rules 12 and 15 are not coded: none of their markets (linseed, mustardseed, cottonseed, groundnuts, toria, ghee, cloth) is held.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, status| StrategyDef { id, name, group: "Butaney · planetary transit rules", session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None };
    vec![
        d(LONG, "Butaney: long while a printed planet position holds (rule= 1, 2, 4-11, 13, 16; default 1, Sun in 0-13 Cancer)", "Long", &[
            "E|\"(1) When the Sun transits 0\u{b0} to 13\u{b0} Cancer, prices of all commodities will rise for those 13 days.\" (pdf p.92; the other rising rules, pdf pp.92-94, by option rule=)",
            "X|the rise lasts while the printed position holds"], Status::Live),
        d(SHORT, "Butaney: short while a printed planet position holds (rule= 3, 14, 17, 18; default 3, Mercury, Venus or Mars in 10-23 Leo)", "Short", &[
            "E|\"(3) When either Mercury or Venus or Mars transits 10\u{b0} to 23\u{b0} Leo, prices will decline.\" (pdf p.92; the other falling rules, p.94, by option rule=)",
            "X|the fall lasts while the printed position holds"], Status::Live),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        LONG => Some((LONG, "Butaney planetary rules", "long while the printed position holds")),
        SHORT => Some((LONG, "Butaney planetary rules", "short while the printed position holds")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |def, min, max| vec![ParamDef { key: "rule", label: "Printed rule number (pdf pp.92-94)", def, min, max, step: 1. }];
    match id { LONG => Some(p(1., 1., 16.)), SHORT => Some(p(3., 3., 18.)), _ => None }
}

/// tropical longitudes of date for a day since 1970-01-01, 0h UT: Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn, mean lunar node (Rahu)
fn sky(day: i64) -> [f64; 8] {
    let jd = day as f64 + 2440587.5;
    let l = super::dwfa::longitudes(jd);
    let t = (jd - 2451545.0) / 36525.0;
    let node = 125.04452 - 1934.136261 * t;
    let nut = -0.00478 * node.to_radians().sin(); // Meeus ch.25: nutation in longitude
    std::array::from_fn(|k| (if k < 7 { l[k] + nut } else { node }).rem_euclid(360.0))
}

/// does the printed position of `rule` hold on this day?
pub fn holds(rule: i64, day: i64) -> bool {
    const SU: usize = 0; const MO: usize = 1; const ME: usize = 2; const VE: usize = 3; const MA: usize = 4; const JU: usize = 5; const SA: usize = 6;
    let l = sky(day);
    // zone "a to b degrees of sign s" (0 = Aries)
    let z = |x: f64, s: i64, a: i64, b: i64| (30 * s + a..30 * s + b).contains(&(x as i64));
    let sign = |k: usize| (l[k] / 30.0) as i64;
    let (ari, tau, gem, cnc, leo, vir, lib, sco, sag, cap, aqu, pis) = (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11);
    match rule {
        1 => z(l[SU], cnc, 0, 13),
        2 => z(l[MA], cnc, 0, 13),
        3 => [ME, VE, MA].iter().any(|&k| z(l[k], leo, 10, 23)),
        4 => (z(l[SA], sco, 26, 30) || z(l[SA], sag, 0, 10)) && z(l[JU], sag, 10, 23),
        5 => z(l[SA], sag, 23, 30) || z(l[SA], cap, 0, 6) || z(l[ME], sco, 0, 13) || z(l[MO], leo, 23, 30) || z(l[MO], vir, 0, 6),
        6 => [l[ME], l[MA], l[7], (l[7] + 180.0) % 360.0].iter().any(|&x| z(x, aqu, 3, 16)),
        7 => z(l[MA], aqu, 16, 30) && z(l[SA], aqu, 16, 30),
        8 => z(l[JU], pis, 0, 13) || z(l[MA], lib, 16, 30),
        9 => sign(SU) == sign(ME) && sign(SU) == sign(VE),
        10 => { let v = [sign(MA), sign(SA), sign(JU)];
            (0..3).any(|k| { let (a, b) = (v[(k + 1) % 3], v[(k + 2) % 3]); a == b && (v[k] == a || v[k] == (a + 6) % 12) }) }
        11 => z(l[MA], leo, 23, 30) || z(l[MA], vir, 0, 6) || z(l[VE], lib, 16, 30) || z(l[SA], gem, 3, 16),
        13 => z(l[MA], gem, 3, 16) || z(l[MA], cnc, 0, 13) || z(l[MA], lib, 16, 30) || z(l[MA], sco, 13, 26) || z(l[MA], pis, 13, 30) || z(l[MA], ari, 0, 10),
        14 => z(l[VE], tau, 20, 30) || z(l[VE], gem, 0, 16) || z(l[VE], leo, 10, 23) || z(l[VE], sco, 0, 13),
        16 => z(l[SA], cnc, 0, 13),
        17 => z(l[SA], vir, 6, 20) || z(l[SA], lib, 16, 30) || z(l[SA], sco, 0, 13),
        18 => (z(l[JU], leo, 23, 30) || z(l[JU], vir, 0, 6)) && (l[JU] - sky(day - 1)[JU] + 540.0).rem_euclid(360.0) < 180.0,
        _ => false,
    }
}

/// rules 6 (grains) and 13 (cotton and grains) name their markets
fn market_ok(rule: i64, ticker: &str) -> bool {
    let has = |syms: &[&str]| syms.iter().any(|s| ticker.contains(&format!("&{s})")));
    let grain = ["ZW", "ZC", "ZS", "ZO", "ZR", "KE", "MWE"];
    match rule { 6 => has(&grain), 13 => has(&grain) || has(&["CT"]), _ => true }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from >= to || to >= x.r.len() { return None; }
    let rule = p.get("rule").copied().unwrap_or(schema[0].def).round() as i64;
    let (rules, dir) = if id == LONG { (LONG_RULES, 1.0) } else { (SHORT_RULES, -1.0) };
    let mut out = vec![];
    if !rules.contains(&rule) || !market_ok(rule, &x.r[to].ticker) { return Some(out); }
    let trade = |e: usize, xi: usize, px: f64, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: xi, exit_px: px, reason: if open { "open".into() } else { "planet position over".into() }, entry_kind: "open", signal_i: e.saturating_sub(1), open, exits: vec![] };
    let mut pos = None;
    for i in from..=to {
        let on = holds(rule, days(&x.r[i].date) - 1);
        match pos { None if on => pos = Some(i), Some(e) if !on => { out.push(trade(e, i, x.o[i], false)); pos = None; } _ => {} }
    }
    if let Some(e) = pos { out.push(trade(e, to, x.c[to], true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn d(y: i32, m: u32, dd: u32) -> i64 { days(&format!("{y}-{m:02}-{dd:02}")) }
    #[test]
    fn solstice_ingress_dates_and_mars_opposition() {
        // Sun enters Cancer (summer solstice): 2000-06-21 01:48 UT; 2020-06-20 21:44 UT; 2008-06-20 23:59 UT
        for (y, first) in [(2000, 22), (2008, 21), (2020, 21)] { assert!(!holds(1, d(y, 6, first - 1)) && holds(1, d(y, 6, first)), "{y}"); }
        // Mars at opposition (2018-07-27 ~ Sun + 180 degrees), tolerance 1 degree
        let l = sky(d(2018, 7, 27));
        let dif = ((l[4] - l[0] - 180.0 + 540.0).rem_euclid(360.0)) - 180.0;
        assert!(dif.abs() < 1.0, "{dif}");
        // Jupiter retrograde in Virgo in early 2016 (almanac: 8 Jan - 9 May 2016, 23 to 13 degrees Virgo) is outside 23 Leo - 6 Virgo
        assert!(!holds(18, d(2016, 3, 1)));
    }
    fn rows(t: &str) -> Vec<Row> {
        (0..60).map(|i| Row { ticker: t.into(), date: if i < 21 { format!("2000-06-{:02}", 10 + i) } else if i < 52 { format!("2000-07-{:02}", i - 20) } else { format!("2000-08-{:02}", i - 51) }, open: 100. + i as f64, high: 200., low: 1., close: 100. + i as f64, volume: None }).collect()
    }
    #[test]
    fn holds_from_the_open_after_the_first_day_in_the_zone_and_keeps_grain_rules_to_grains() {
        let r = rows("T");
        let x = Ctx::new(&r, &r, &[]);
        let t = run(LONG, &x, 0, r.len() - 1, &Params::new()).unwrap(); // Sun in the zone 22 Jun .. 4 Jul at 0h -> bars 23 Jun .. 5 Jul
        assert_eq!(t.len(), 1);
        assert_eq!((r[t[0].legs[0].i].date.as_str(), r[t[0].exit_i].date.as_str()), ("2000-06-23", "2000-07-06"));
        assert!(run(LONG, &x, 0, r.len() - 1, &Params::from([("rule".to_string(), 13.)])).unwrap().is_empty());
        assert!(run(LONG, &x, 0, r.len() - 1, &Params::from([("rule".to_string(), 3.)])).unwrap().is_empty());
        assert!(run("tgbut_x", &x, 0, 5, &Params::new()).is_none());
    }
}
