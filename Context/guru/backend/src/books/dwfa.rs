//! David Williams, "Financial Astrology: How to Forecast Business, and the Stock Market" (1959; catalogue row D057531; book id `dwfa`), Chapter 13 "The Williams Solar Ingress Method" (PDF pp.155-161, printed pp.139-143,
//! Tables 30-33): at each Sun ingress into Aries, Cancer, Libra and Capricorn take the longitudes of the Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn, Uranus, Neptune and Pluto, count the aspects within the orbs
//! (conjunction 10 degrees, opposition 8, sextile, square and trine 5), give them the values conjunction 10, opposition 8, trine 6, sextile 4, square 4, the polarities sextile and trine positive, square and opposition negative
//! and conjunctions by Table 31, and "the excess of the sum of the aspect values is called the Net Aspect Value and determines the general direction of the Stock Market for the 3 months following the Solar Ingress:
//! (Up if positive, Down if negative)". Lane K3 (19 Dec 2026, TA category, R4 #502). Reference authors/conv-1123/K3/wsi/ (nav_proto.py, printed Table 32 values).
use crate::books::sctraub::days;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dwfa";
const ID: &str = "dwfa_solar_ingress";
const WHY: &str = "Held (R4 0j rule 3): the Net Aspect Value computed with the printed steps equals only 5 of the 61 printed Table 32 values (signs 46 of 61, mean difference 13 points); no orbs, body set, polarity or instant reproduces the printed table, so no trade results are published.";

const NOTE: &str = "[HELD, NotTestable: the printed table is not reproduced. Declared adaptation (R4 #340/#364, #502) + 4 counted unstated readings (#339/#400)] Printed (Ch.13, PDF pp.155-161, Tables 30-33): at each of the four Solar Ingresses (the Sun entering Aries, Cancer, Libra, Capricorn) the geocentric longitudes of the ten bodies are taken, every pair is tested for aspects within the orbs (conjunction 10 degrees, opposition 8, sextile, square and trine 5), valued (conjunction 10, opposition 8, trine 6, sextile and square 4) and signed (sextile and trine positive, square and opposition negative, conjunctions by the Table 31 polarity matrix read from the page image), and the Net Aspect Value gives the direction of the market for the 3 months after the ingress: up if positive, down if negative. Table 32 prints the Net Aspect Value of each ingress from 20 Mar 1964 with the author's forecast and its result against the Dow Jones averages (71 forecasts to 23 Sep 1981, 76 percent correct as the book reports); the author's published forecasts sometimes differ from the sign (for example +4 forecast as a decline), so the table is not a record of this rule. Positions: JPL Standish Table 1 Keplerian elements (1800-2050) for the planets and the Sun (from the Earth), the Meeus truncated lunar series (about 0.05 degree), precessed to the date. Check against the book (61 printed ingress values read from Table 32, authors/conv-1123/K3/wsi/printed_nav.txt): 59 of the 61 printed ingress dates agree with the computed ingress day (the other two, 22 Mar 1966 and 20 Jun 1972, differ from the true equinox and solstice dates); the computed Net Aspect Value has the printed sign on 46 of the 61 values (75 percent; chance for a sign is about 50 percent) and equals the printed value on 5 (22 Sep 1964, 21 Dec 1965, 21 Jun 1967, 21 Jun 1973, 22 Dec 1978, pinned by the unit test), a mean difference of 13 points that no orbs, body set, sign convention or instant tried (more than 1,000 variants, the best reproducing 12 values) removes, so the author's table was worked by hand with a method the printed steps do not fully specify; THE CARD IS HELD AS NotTestable and no results are published (R4 0j rule 3); the planet positions themselves were checked at 1 Jan 2000 (Mars 327.98, Jupiter 25.35, Saturn 40.24, Neptune 303.19, Pluto 251.45 degrees) and at the Jupiter-Saturn conjunction of 21 Dec 2020 (0.05 degree apart). Readings: (1) the instant is the computed ingress of the Sun in ephemeris time (TT, not converted to UT, about 69 seconds), the planets are taken at that instant, and its UT calendar date is the ingress date (the book prints the Washington date, which can be the day before: 22 Sep 1964 is 23 Sep 00:09 UT); (2) the trade is long from the close of the ingress date (the first trading day on or after it) to the close of the next ingress date when the Net Aspect Value is positive, one round trip per quarter, and flat when it is negative or zero (option p.short = 1 sells short when negative); (3) the market is the index series we hold, one fixed unit (the book forecasts the Dow Jones averages); (4) no stop, no sizing, no costs, a trade open at the end of the data is marked at the last close. The Running Total Aspect Method of pp.161-163 and the monthly forecasts are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Williams Solar Ingress Method: long for the quarter when the Net Aspect Value at the ingress is positive", group: "Financial astrology · Williams solar ingress", session: 0,
        dir: "Long", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|At each Solar Ingress (Aries, Cancer, Libra, Capricorn) take the planetary longitudes and count the aspects within the orbs: conjunction 10 degrees, opposition 8, sextile, square and trine 5 (PDF p.159, steps 1-4)",
            "E|Values: conjunctions 10, oppositions 8, trines 6, sextiles and squares 4; sextiles and trines positive, squares and oppositions negative, conjunctions by Table 31; \"the excess of the sum of the aspect values is called the Net Aspect Value ... (Up if positive, Down if negative)\" (PDF p.159, steps 5-7)",
            "X|The direction holds \"for the 3 months following the Solar Ingress\": the position ends at the next Solar Ingress (PDF p.159)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dwfa_solar_ingress", "Solar Ingress net aspect value", "quarterly, long when positive")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("short", "0 = flat when the Net Aspect Value is not positive; 1 = sell short when negative", 0., 0., 1., 1.)])
}

type El = [f64; 12]; // a, a', e, e', I, I', L, L', long.peri, long.peri', long.node, long.node'
const MER: El = [0.38709927, 0.00000037, 0.20563593, 0.00001906, 7.00497902, -0.00594749, 252.25032350, 149472.67411175, 77.45779628, 0.16047689, 48.33076593, -0.12534081];
const VEN: El = [0.72333566, 0.00000390, 0.00677672, -0.00004107, 3.39467605, -0.00078890, 181.97909950, 58517.81538729, 131.60246718, 0.00268329, 76.67984255, -0.27769418];
const EAR: El = [1.00000261, 0.00000562, 0.01671123, -0.00004392, -0.00001531, -0.01294668, 100.46457166, 35999.37244981, 102.93768193, 0.32327364, 0.0, 0.0];
const MAR: El = [1.52371034, 0.00001847, 0.09339410, 0.00007882, 1.84969142, -0.00813131, -4.55343205, 19140.30268499, -23.94362959, 0.44441088, 49.55953891, -0.29257343];
const JUP: El = [5.20288700, -0.00011607, 0.04838624, -0.00013253, 1.30439695, -0.00183714, 34.39644051, 3034.74612775, 14.72847983, 0.21252668, 100.47390909, 0.20469106];
const SAT: El = [9.53667594, -0.00125060, 0.05386179, -0.00050991, 2.48599187, 0.00193609, 49.95424423, 1222.49362201, 92.59887831, -0.41897216, 113.66242448, -0.28867794];
const URA: El = [19.18916464, -0.00196176, 0.04725744, -0.00004397, 0.77263783, -0.00242939, 313.23810451, 428.48202785, 170.95427630, 0.40805281, 74.01692503, 0.04240589];
const NEP: El = [30.06992276, 0.00026291, 0.00859048, 0.00005105, 1.77004347, 0.00035372, -55.12002969, 218.45945325, 44.96476227, -0.32241464, 131.78422574, -0.00508664];
const PLU: El = [39.48211675, -0.00031596, 0.24882730, 0.00005170, 17.14001206, 0.00004818, 238.92903833, 145.20780515, 224.06891629, -0.04062942, 110.30393684, -0.01183482];

fn helio(el: &El, jd: f64) -> (f64, f64) {
    let t = (jd - 2451545.0) / 36525.0;
    let (a, e, inc) = (el[0] + el[1] * t, el[2] + el[3] * t, el[4] + el[5] * t);
    let (l, w, om) = (el[6] + el[7] * t, el[8] + el[9] * t, el[10] + el[11] * t);
    let mr = ((l - w + 180.0).rem_euclid(360.0) - 180.0).to_radians();
    let mut ee = mr + e * mr.sin();
    for _ in 0..30 { ee -= (ee - e * ee.sin() - mr) / (1.0 - e * ee.cos()); }
    let (xp, yp) = (a * (ee.cos() - e), a * (1.0 - e * e).sqrt() * ee.sin());
    let (wr, or, ir) = ((w - om).to_radians(), om.to_radians(), inc.to_radians());
    let x = (wr.cos() * or.cos() - wr.sin() * or.sin() * ir.cos()) * xp + (-wr.sin() * or.cos() - wr.cos() * or.sin() * ir.cos()) * yp;
    let y = (wr.cos() * or.sin() + wr.sin() * or.cos() * ir.cos()) * xp + (-wr.sin() * or.sin() + wr.cos() * or.cos() * ir.cos()) * yp;
    (x, y)
}
/// Meeus ch.47 truncated lunar longitude (degrees, of date)
fn moon(jd: f64) -> f64 {
    let t = (jd - 2451545.0) / 36525.0;
    let r = |d: f64| d.to_radians();
    let lp = 218.3164477 + 481267.88123421 * t; let d = 297.8501921 + 445267.1114034 * t; let m = 357.5291092 + 35999.0502909 * t;
    let mp = 134.9633964 + 477198.8675055 * t; let f = 93.2720950 + 483202.0175233 * t;
    let s = 6.288774 * r(mp).sin() + 1.274027 * r(2. * d - mp).sin() + 0.658314 * r(2. * d).sin() + 0.213618 * r(2. * mp).sin() - 0.185116 * r(m).sin()
        - 0.114332 * r(2. * f).sin() + 0.058793 * r(2. * d - 2. * mp).sin() + 0.057066 * r(2. * d - m - mp).sin() + 0.053322 * r(2. * d + mp).sin()
        + 0.045758 * r(2. * d - m).sin() - 0.040923 * r(m - mp).sin() - 0.034720 * r(d).sin() - 0.030383 * r(m + mp).sin();
    (lp + s).rem_euclid(360.0)
}
/// geocentric ecliptic longitudes of date: Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn, Uranus, Neptune, Pluto
fn longitudes(jd: f64) -> [f64; 10] {
    let t = (jd - 2451545.0) / 36525.0;
    let prec = 1.3969713 * t + 0.0003086 * t * t;
    let (ex, ey) = helio(&EAR, jd);
    let mut out = [0.0; 10];
    out[0] = ((-ey).atan2(-ex).to_degrees() + prec - 0.0057).rem_euclid(360.0); // minus the aberration of the Sun, 0.0057 degree
    out[1] = moon(jd);
    for (k, el) in [&MER, &VEN, &MAR, &JUP, &SAT, &URA, &NEP, &PLU].iter().enumerate() {
        let (px, py) = helio(el, jd);
        out[2 + k] = ((py - ey).atan2(px - ex).to_degrees() + prec).rem_euclid(360.0);
    }
    out
}
/// Table 31 (printed p.141): polarity of conjunctions, [row body][later column body], bodies in the order above
const T31: [[i8; 10]; 10] = [
    [0, 1, 1, 1, -1, 1, -1, 1, -1, -1],
    [0, 0, 1, 1, -1, 1, -1, -1, 1, -1],
    [0, 0, 0, 1, -1, 1, -1, 1, 1, -1],
    [0, 0, 0, 0, -1, 1, -1, 1, 1, 1],
    [0, 0, 0, 0, 0, -1, -1, -1, -1, -1],
    [0, 0, 0, 0, 0, 0, -1, 1, 1, -1],
    [0, 0, 0, 0, 0, 0, 0, -1, -1, -1],
    [0, 0, 0, 0, 0, 0, 0, 0, -1, -1],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, -1],
    [0; 10],
];
/// the Net Aspect Value at a Julian day
pub fn net_aspect_value(jd: f64) -> i32 {
    let p = longitudes(jd);
    let mut tot = 0;
    for i in 0..10 { for j in i + 1..10 {
        let mut s = (p[i] - p[j]).abs() % 360.0; if s > 180.0 { s = 360.0 - s; }
        tot += if s <= 10.0 { 10 * T31[i][j] as i32 } else if (s - 180.0).abs() <= 8.0 { -8 } else if (s - 60.0).abs() <= 5.0 { 4 } else if (s - 90.0).abs() <= 5.0 { -4 } else if (s - 120.0).abs() <= 5.0 { 6 } else { 0 };
    } }
    tot
}
fn jd_of(y: i32, m: u32, d: u32) -> f64 { // Julian day number at 0h of a Gregorian date
    let (mut yy, mut mm) = (y, m as i32);
    if mm <= 2 { yy -= 1; mm += 12; }
    let a = yy.div_euclid(100); let b = 2 - a + a.div_euclid(4);
    (365.25 * (yy + 4716) as f64).floor() + (30.6001 * (mm + 1) as f64).floor() + d as f64 + b as f64 - 1524.5
}
/// the Julian day (ephemeris time) at which the Sun reaches the longitude `target` (0, 90, 180, 270) in the year `y`
pub fn ingress(y: i32, target: f64) -> f64 {
    let (m, d) = match target as i32 { 0 => (3, 20), 90 => (6, 21), 180 => (9, 23), _ => (12, 21) };
    let (mut lo, mut hi) = (jd_of(y, m, d) - 3.0, jd_of(y, m, d) + 3.0);
    for _ in 0..50 {
        let mid = (lo + hi) / 2.0;
        if (longitudes(mid)[0] - target + 180.0).rem_euclid(360.0) - 180.0 > 0.0 { hi = mid } else { lo = mid }
    }
    (lo + hi) / 2.0
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let short = p.get("short").copied().unwrap_or(0.) >= 0.5;
    let dd: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let first_on_or_after = |d: i64| dd.partition_point(|&v| v < d);
    let year = |i: usize| x.r[i].date[0..4].parse::<i32>().unwrap_or(2000);
    let mut ing: Vec<(f64, i32)> = Vec::new(); // (jd, net aspect value)
    for y in year(from) - 1..=year(to) + 1 { for tgt in [0.0, 90.0, 180.0, 270.0] { let jd = ingress(y, tgt); ing.push((jd, net_aspect_value(jd))); } }
    let day = |jd: f64| (jd - 2440587.5).floor() as i64;
    let mk = |d: f64, e: usize, t: usize, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: if open { "open".into() } else { "next solar ingress".into() }, entry_kind: "close", signal_i: e, open, exits: vec![] };
    let mut out: Vec<Trade> = Vec::new();
    for w in ing.windows(2) {
        let (b, s) = (first_on_or_after(day(w[0].0)), first_on_or_after(day(w[1].0)));
        let dir = if w[0].1 > 0 { 1.0 } else if w[0].1 < 0 && short { -1.0 } else { continue };
        if day(w[0].0) < dd[from] || b > to || b >= dd.len() { continue; } // an ingress before the first bar of the run is not traded
        if s <= to && s > b { out.push(mk(dir, b, s, false)); } else if s > to { out.push(mk(dir, b, to, true)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn equinox_instant_and_printed_net_aspect_values() {
        // March equinox 2000: 20 Mar 07:35 UT = JD 2451623.816 (within 10 minutes, 0.01 degree)
        assert!((ingress(2000, 0.0) - 2451623.816).abs() * 1440.0 < 10.0);
        // Table 32 printed Net Aspect Values that the computation reproduces exactly (5 of the 61 printed values): 22 Sep 1964 +10, 21 Dec 1965 -32, 21 Jun 1967 +12, 21 Jun 1973 -8, 22 Dec 1978 +14
        for (y, tgt, want) in [(1964, 180.0, 10), (1965, 270.0, -32), (1967, 90.0, 12), (1973, 90.0, -8), (1978, 270.0, 14)] {
            assert_eq!(net_aspect_value(ingress(y, tgt)), want, "{y} {tgt}");
        }
    }
    #[test]
    fn planet_longitudes_match_known_astronomical_events() {
        // Sun at J2000 noon: 280.37 degrees; the Uranus-Pluto geocentric conjunction of 9 Oct 1965 (separation under 0.05 degree at 0h UT that day);
        // the Jupiter-Saturn conjunction of 21 Dec 2020 (about 0.1 degree apart at 18:20 UT); Moon at J2000 noon about 223.3 degrees
        let l = longitudes(2451545.0);
        assert!((l[0] - 280.37).abs() < 0.03 && (l[1] - 223.3).abs() < 0.3, "{:?}", &l[..2]);
        let up = longitudes(jd_of(1965, 10, 9));
        assert!((up[7] - up[9]).abs() < 0.05, "{}", (up[7] - up[9]).abs());
        let js = longitudes(jd_of(2020, 12, 21) + 18.3 / 24.0);
        assert!((js[5] - js[6]).abs() < 0.2);
    }
    #[test]
    fn the_saturn_uranus_opposition_of_1965_66() {
        // the triple Saturn-Uranus opposition of 1965-66 (about 175 to 180 degrees apart through the 61 printed ingresses of those years): near-exact passes on 29 Aug 1965, 24 Feb 1966 and 10 Nov 1966
        for (y, m, d) in [(1965, 8, 29), (1966, 2, 24), (1966, 11, 10)] {
            let l = longitudes(jd_of(y, m, d));
            let s = (l[6] - l[7]).abs() % 360.0; let s = if s > 180.0 { 360.0 - s } else { s };
            assert!((s - 180.0).abs() < 0.05, "{y}-{m}-{d}: {s}");
        }
        // at the printed ingresses of 23 Sep 1965 and 22 Mar 1966 the pair is within the 8 degree opposition orb
        for jd in [ingress(1965, 180.0), ingress(1966, 0.0)] { let l = longitudes(jd); let s = (l[6] - l[7]).abs() % 360.0; let s = if s > 180.0 { 360.0 - s } else { s }; assert!((s - 180.0).abs() <= 8.0); }
    }
    #[test]
    fn a_positive_quarter_is_long_from_ingress_to_ingress() {
        // the ingress of 22 Sep 1964 Washington time is 23 Sep 00:09 UT (NAV +10): long from the 23 Sep close to 21 Dec 1964; the 21 Dec 1964 quarter computes -2 (printed +4), so it is flat
        let mut r: Vec<Row> = Vec::new();
        let start = days("1964-09-01");
        for i in 0..260 {
            let z = start + i + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
            let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 }); let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            r.push(Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", y, m, d), open: 100., high: 101., low: 99., close: 100. + i as f64, volume: None });
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let ds = |i: usize| r[i].date.as_str();
        assert!(t.iter().any(|t| ds(t.legs[0].i) == "1964-09-23" && ds(t.exit_i) == "1964-12-21"));
        assert!(!t.iter().any(|t| ds(t.legs[0].i) == "1964-12-21") && !t.iter().any(|t| ds(t.legs[0].i) == "1965-03-20"));
        assert_eq!(net_aspect_value(ingress(1964, 270.0)), -2);
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
    }
}
