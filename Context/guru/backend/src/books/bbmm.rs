//! Graham Bates and Jane Chrzanowska Bowles, "Money and the Markets: An Astrological Guide" (1994; catalogue row D056818; book id `bbmm`), Chapter 4 "New Moons, Full Moons and the Annual Cycle"
//! (PDF pp.71-72, printed pp.131-133): for the UK market "If you are thinking of buying when the Sun is in Capricorn, it's best to do so at the New Moon, which is the start of the strong period. If you wish to
//! sell when the Sun is in Capricorn, do it at the Full Moon, straight after the strong rise"; "If you want to buy when the Sun is in Aries, do so at the Full Moon ... if you are selling when the Sun is in Aries,
//! do so at the New Moon, just as the strong period draws to a close." Lane K3 (19 Dec 2026, TA category, R4 #502). Moon dates from the Meeus series (ctcn::phase_jde, shared with tgfa).
//! Reference authors/conv-1123/K3/bbmm/bbmm_ref.py (printed Appendix A Moon dates of the tgfa book and a different Sun formula).
use crate::books::ctcn::phase_jde;
use crate::books::sctraub::days;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bbmm";
const ID: &str = "bbmm_sun_moon";

const NOTE: &str = "[Declared adaptation (R4 #340/#364, #502) + 4 counted unstated readings (#339/#400)] Printed (Ch.4, PDF pp.71-72): the UK market rises strongly when the Sun is in Capricorn (December-January) and in Aries (March-April); the New and Full Moon change the picture within those months (average moves of a 3,000 point index in seven-day periods before and after each Moon, 81 percent of large moves up in the best period); the trading rule is: Sun in Capricorn, buy at the New Moon and sell at the Full Moon, Sun in Aries, buy at the Full Moon and sell at the New Moon. The book says the results are for the UK market and should not be assumed for others and that the indicator sometimes works and sometimes not; the average-move tables are the book's own and are not reproduced. Coded as round trips, long only, four readings: (1) each New Moon whose Sun is in Capricorn is bought and sold at the next Full Moon, and each Full Moon whose Sun is in Aries is bought and sold at the next New Moon, whatever sign the Sun is in on the sale date (the book gives the sell dates as the Moon of the same sign, which can fall a few days into the next sign); (2) the sign is taken at the instant of the phase as tropical longitude 270 to 300 degrees (Capricorn) and 0 to 30 degrees (Aries), Meeus low-accuracy solar longitude; (3) a Moon date that is not a trading day is the first trading day on or after it, for the buy and for the sell, and trades are at the close of the day (one unit, long only, no costs; the UK index is not in the vault, so the rule runs on the index series we hold); (4) the Meeus Moon and Sun series are in ephemeris time (TT) and are not converted to UT (about 69 seconds today), so a Moon within a minute of midnight UT could fall on the neighbouring date. The Moon-Pluto conjunction near the Ascendant rule of Chapter 5 needs the Ascendant at the exchange and the list of events, which the book does not print, and is not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Sun in Capricorn: buy New Moon, sell Full Moon; Sun in Aries: buy Full Moon, sell New Moon (Bates and Bowles)", group: "Financial astrology · Sun and Moon cycles", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"There are two periods each year when the UK stock market rises strongly: when the Sun is in Capricorn (December/January) and when it is in Aries (March/April).\" (PDF p.71)",
            "E|\"If you are thinking of buying when the Sun is in Capricorn, it's best to do so at the New Moon, which is the start of the strong period.\" (PDF p.72); \"If you want to buy when the Sun is in Aries, do so at the Full Moon, just after the 'weak' seven-day period.\" (PDF p.72)",
            "X|\"If you wish to sell when the Sun is in Capricorn, do it at the Full Moon, straight after the strong rise\"; with the Sun in Aries sell at the New Moon, \"just as the strong period draws to a close\" (PDF p.72)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bbmm_sun_moon", "Sun sign and Moon phase", "Capricorn New to Full Moon, Aries Full to New Moon")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("capricorn", "Trade the Sun in Capricorn window (1 = yes)", 1., 0., 1., 1.), p("aries", "Trade the Sun in Aries window (1 = yes)", 1., 0., 1., 1.)])
}

/// Meeus ch.25 low-accuracy true solar longitude in degrees (0.01 degree) at a Julian Day (ephemeris time)
pub(crate) fn sun_longitude(jde: f64) -> f64 {
    let t = (jde - 2451545.0) / 36525.0;
    let r = |d: f64| d.to_radians();
    let l0 = 280.46646 + 36000.76983 * t + 0.0003032 * t * t;
    let m = 357.52911 + 35999.05029 * t - 0.0001537 * t * t;
    let c = (1.914602 - 0.004817 * t - 0.000014 * t * t) * r(m).sin() + (0.019993 - 0.000101 * t) * r(2. * m).sin() + 0.000289 * r(3. * m).sin();
    (l0 + c).rem_euclid(360.0)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let on = |k: &str| p.get(k).copied().unwrap_or(1.0) >= 0.5;
    let (cap, ari) = (on("capricorn"), on("aries"));
    let dd: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let first_on_or_after = |d: i64| dd.partition_point(|&v| v < d);
    let k0 = ((dd[from] as f64 / 365.2425 + 1970. - 2000.) * 12.3685).floor() as i64 - 2;
    let k1 = ((dd[to] as f64 / 365.2425 + 1970. - 2000.) * 12.3685).ceil() as i64 + 2;
    let day = |jde: f64| (jde - 2440587.5).floor() as i64;
    let mut out: Vec<Trade> = Vec::new();
    for k in k0..=k1 {
        let (nm, fm, nm2) = (phase_jde(k as f64, false), phase_jde(k as f64 + 0.5, true), phase_jde(k as f64 + 1.0, false));
        let lon = |jde: f64| sun_longitude(jde);
        let mut trips: Vec<(f64, f64)> = Vec::new();
        if cap && (270.0..300.0).contains(&lon(nm)) { trips.push((nm, fm)); }
        if ari && (0.0..30.0).contains(&lon(fm)) { trips.push((fm, nm2)); }
        for (b, s) in trips {
            let (bi, si) = (first_on_or_after(day(b)), first_on_or_after(day(s)));
            if bi < from || bi > to || bi >= dd.len() { continue; }
            let mk = |e: usize, t: usize, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
            if si <= to && si > bi { out.push(mk(bi, si, "sold at the Moon of the book rule", false)); }
            else if si > to { out.push(mk(bi, to, "open", true)); }
        }
    }
    out.sort_by_key(|t| t.legs[0].i);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    /// days since 1970-01-01 to (year, month, day) (Hinnant)
    fn civil(z: i64) -> (i64, i64, i64) {
        let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (if m <= 2 { y + 1 } else { y }, m, d)
    }
    #[test]
    fn solar_longitude_at_the_solstice_and_equinox() {
        // March equinox 2000: 20 Mar 07:35 UT = JD 2451623.816; December solstice 2000: 21 Dec 13:37 UT = JD 2451900.068 (tolerance 0.02 degree, a few minutes)
        assert!(sun_longitude(2451623.816).rem_euclid(360.) < 0.05 || sun_longitude(2451623.816) > 359.95);
        assert!((sun_longitude(2451900.068) - 270.).abs() < 0.05);
    }
    #[test]
    fn capricorn_new_moon_to_full_moon_round_trip() {
        // new moon 2000-01-06 (Sun at 285 degrees, Capricorn) -> full moon 2000-01-21; the Aries full moon of 2000-04-18 -> new moon 2000-05-04
        let r: Vec<Row> = (0..140).map(|i| { let (y, m, d) = civil(crate::books::sctraub::days("2000-01-01") + i); Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", y, m, d), open: 100., high: 101., low: 99., close: 100. + i as f64, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let ds = |i: usize| r[i].date.as_str();
        assert!(t.iter().any(|t| ds(t.legs[0].i) == "2000-01-06" && ds(t.exit_i) == "2000-01-21"), "{:?}", t.iter().map(|t| (ds(t.legs[0].i), ds(t.exit_i))).collect::<Vec<_>>());
        assert!(t.iter().any(|t| ds(t.legs[0].i) == "2000-04-18" && ds(t.exit_i) == "2000-05-04"));
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
    }
}
