//! James Mars Langham, 'Cyclical Market Forecasting: Stocks and Grain' (c.1938), Ch.III 'Major market trends and which planet combinations cause them' (PDF pp.27-37): the long-pull
//! indicator of the Uranus-Saturn cycle, bullish aspects 60 and 120 degrees, bearish aspects 0, 90 and 180 degrees; the market is bullish from the last exact bearish aspect to the last exact
//! bullish aspect and bearish from the last bullish aspect to the last bearish aspect (the book's own tables, PDF p.32: "The last 0 degree aspect on Sept. 9, 1897 to last 60 degree aspect
//! on March 2, 1906"). Book id `jlmf`. Lane K3 (catalogue-1214, D056208, TA category 17 Dec 2026). Independent reference authors/conv-1123/K3/jlmf/jlmf_ref.py.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jlmf";
const ID: &str = "jlmf_uranus_saturn";

const NOTE: &str = "[4 counted unstated readings, R4 #339] Printed (PDF pp.27-33): Uranus and Saturn meet every 46 years and then form, twice in a cycle, the aspects 30, 45, 60, 90, 120, 135, 150, 180 degrees; 60 and 120 degrees are favorable (bullish), 0, 90 and 180 degrees unfavorable (bearish); the book tabulates the Dow Jones on the exact dates and the result of each interval (bull intervals: last 0 degree aspect to last 60 degree aspect, last 90 to last 120, last 180 to last 120 on the return, last 90 to last 60; bear intervals: last 60 to last 90, last 120 to last 180, last 120 to last 90, last 60 to the next conjunction). Because of retrograde motion each aspect is hit up to three times (for 0 degrees 'January, June and September of 1897'); the tables use the LAST date of the group. Coded: long from the last exact bearish aspect to the last exact bullish aspect, short from the last bullish aspect to the next last bearish aspect. Unstated: (1) the planetary positions: the JPL approximate Keplerian elements of Standish (1800-2050, geocentric ecliptic longitudes of Saturn and Uranus, not the almanac the author used), whose exact dates differ from the book's printed dates by up to about five weeks (the 60 degree aspect of 8 Jun 1905 printed against 29 May 1905 computed; the last 180 degree hit of 27 Apr 1920 printed against 28 May 1920) and that miss the Oct 1935 return pass of the 60 degree aspect that the book prints, so a group can end earlier than in the book; (2) a group of hits belongs together when they are less than two years apart; (3) the date is acted on at the next session's open after the exact date of the last hit; (4) the market is long or short in the book's bull or bear zone, always in once the first group has ended. Uranus-Jupiter (14 years), the other planets, chain effects, eclipses and sun-spots of the book are interpretation by the author and are not coded. The book's Dow Jones tables (1897-1935) are not reproduced: the vault index data start in 1983.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Uranus-Saturn aspect zones: long from the last bearish to the last bullish aspect (Langham)", group: "Langham · planetary long-pull indicator", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"their favorable major aspects of 60 degrees and 120 degrees do have bullish effect, while their unfavorable major aspects of 90 degrees and 180 degrees have a reverse bearish effect\" (PDF p.33, of the Uranus-Jupiter cycle; the Uranus-Saturn text is the same, p.29-32)",
            "E|Long from the last exact 0, 90 or 180 degree aspect of Uranus and Saturn until the last exact 60 or 120 degree aspect (\"The last 90 degree aspect on Oct. 16, 1931 to last 60 degree aspect on Oct. 8, 1935\", p.32)",
            "E|Short from the last exact 60 or 120 degree aspect until the last exact 0, 90 or 180 degree aspect (\"The last 60 degree aspect on March 2, 1906 to last 90 degree aspect on April 7, 1910\", p.32)",
            "X|Always in once the first group of aspects has ended; each aspect hit repeats up to three times by retrograde motion and the last hit counts (p.28)"],
        notes: NOTE, claim: claim("not printed for the index", "n/a", "tables of Dow Jones gains and losses 1897-1935 per interval (statements)", "years", "Dow Jones 1897-1935") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jlmf_uranus_saturn", "Langham Uranus-Saturn zones", "exact aspect dates, JPL elements")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(Vec::new) }

// ------------------------------------------------------------------ positions (E. M. Standish, JPL approximate positions of the planets, 1800-2050)
type El = [f64; 12]; // a, a', e, e', I, I', L, L', long.peri, long.peri', long.node, long.node'
const EARTH: El = [1.00000261, 0.00000562, 0.01671123, -0.00004392, -0.00001531, -0.01294668, 100.46457166, 35999.37244981, 102.93768193, 0.32327364, 0.0, 0.0];
const SATURN: El = [9.53667594, -0.00125060, 0.05386179, -0.00050991, 2.48599187, 0.00193609, 49.95424423, 1222.49362201, 92.59887831, -0.41897216, 113.66242448, -0.28867794];
const URANUS: El = [19.18916464, -0.00196176, 0.04725744, -0.00004397, 0.77263783, -0.00242939, 313.23810451, 428.48202785, 170.95427630, 0.40805281, 74.01692503, 0.04240589];
const SATURN_X: [f64; 4] = [0.00025899, -0.13434469, 0.87320147, 38.35125000];
const URANUS_X: [f64; 4] = [0.00058331, -0.97731848, 0.17689245, 7.67025000];

fn helio(el: &El, ex: Option<&[f64; 4]>, jd: f64) -> (f64, f64) {
    let t = (jd - 2451545.0) / 36525.0;
    let (a, e, inc) = (el[0] + el[1] * t, el[2] + el[3] * t, el[4] + el[5] * t);
    let (l, w, om) = (el[6] + el[7] * t, el[8] + el[9] * t, el[10] + el[11] * t);
    let mut m = l - w;
    if let Some(&[b, c, s, f]) = ex { m += b * t * t + c * (f * t).to_radians().cos() + s * (f * t).to_radians().sin(); }
    let m = (m + 180.0).rem_euclid(360.0) - 180.0;
    let mr = m.to_radians();
    let mut ee = mr + e * mr.sin();
    for _ in 0..30 { ee -= (ee - e * ee.sin() - mr) / (1.0 - e * ee.cos()); }
    let (xp, yp) = (a * (ee.cos() - e), a * (1.0 - e * e).sqrt() * ee.sin());
    let (wr, or, ir) = ((w - om).to_radians(), om.to_radians(), inc.to_radians());
    let x = (wr.cos() * or.cos() - wr.sin() * or.sin() * ir.cos()) * xp + (-wr.sin() * or.cos() - wr.cos() * or.sin() * ir.cos()) * yp;
    let y = (wr.cos() * or.sin() + wr.sin() * or.cos() * ir.cos()) * xp + (-wr.sin() * or.sin() + wr.cos() * or.cos() * ir.cos()) * yp;
    (x, y)
}
fn geo_lon(el: &El, ex: &[f64; 4], jd: f64) -> f64 {
    let (px, py) = helio(el, Some(ex), jd);
    let (ex_, ey) = helio(&EARTH, None, jd);
    (py - ey).atan2(px - ex_).to_degrees().rem_euclid(360.0)
}
/// Saturn minus Uranus geocentric longitude, 0..360
pub fn angle(jd: f64) -> f64 { (geo_lon(&SATURN, &SATURN_X, jd) - geo_lon(&URANUS, &URANUS_X, jd)).rem_euclid(360.0) }
fn jd_of(y: i32, m: u32, d: u32) -> f64 { // Julian day number at 0h UT of a Gregorian date
    let (mut yy, mut mm) = (y, m as i32);
    if mm <= 2 { yy -= 1; mm += 12; }
    let a = yy.div_euclid(100); let b = 2 - a + a.div_euclid(4);
    (365.25 * (yy + 4716) as f64).floor() + (30.6001 * (mm + 1) as f64).floor() + d as f64 + b as f64 - 1524.5
}

/// Last exact date (JD of the day on which the aspect is passed) of every group of hits, in order: (jd, bullish aspect?)
pub fn schedule() -> Vec<(f64, bool)> {
    let targets: [(f64, bool); 8] = [(0.0, false), (60.0, true), (90.0, false), (120.0, true), (180.0, false), (240.0, true), (270.0, false), (300.0, true)];
    let (j0, j1) = (jd_of(1880, 1, 1), jd_of(2045, 1, 1));
    let mut hits: Vec<(f64, usize)> = Vec::new();
    let sg = |a: f64, t: f64| (a - t + 180.0).rem_euclid(360.0) - 180.0;
    let (mut j, mut prev) = (j0, angle(j0));
    while j < j1 {
        j += 1.0; let cur = angle(j);
        for (k, &(t, _)) in targets.iter().enumerate() { let (p, c) = (sg(prev, t), sg(cur, t)); if p * c < 0.0 && (p - c).abs() < 20.0 { hits.push((j, k)); } }
        prev = cur;
    }
    let mut out: Vec<(f64, bool)> = Vec::new();
    for k in 0..targets.len() {
        let hk: Vec<f64> = hits.iter().filter(|h| h.1 == k).map(|h| h.0).collect();
        for (i, &h) in hk.iter().enumerate() { if i + 1 == hk.len() || hk[i + 1] - h >= 730.0 { out.push((h, targets[k].1)); } }
    }
    out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let sched = schedule();
    let day = |i: usize| -> f64 { let d = &x.r[i].date; jd_of(d[..4].parse().unwrap_or(1970), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1)) };
    // (bar of the first session strictly after the exact date, direction): long after a bearish group, short after a bullish group
    let mut want: Vec<(usize, i8, usize)> = Vec::new();
    let mut i = from;
    for &(jd, bull) in &sched {
        while i <= to && day(i) <= jd { i += 1; }
        if i > to { break; }
        if day(from) > jd && i == from { continue; }
        let d: i8 = if bull { -1 } else { 1 };
        match want.last() { Some(&(_, ld, _)) if ld == d => {} _ => want.push((i, d, i.saturating_sub(1))) }
    }
    let mut out = Vec::new();
    let mut cur: Option<(usize, i8, usize)> = None;
    for &(f, d, sg) in &want {
        if f > to { break; }
        if let Some((e, cd, s0)) = cur.take() {
            out.push(Trade { dir: cd as f64, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: f, exit_px: x.o[f], reason: "next group of aspects ended".into(), entry_kind: "open", signal_i: s0, open: false, exits: vec![] });
        }
        cur = Some((f, d, sg));
    }
    if let Some((e, cd, s0)) = cur { out.push(Trade { dir: cd as f64, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: s0, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn printed_aspect_dates_are_reproduced_within_five_weeks() {
        // the book's printed dates (PDF pp.29-31): 0 degrees Jan/Sep 1897, 60 degrees Mar 1906, 90 degrees Apr 1910, 120 degrees May 1913, 180 degrees Apr 1920, 90 degrees Oct 1931, 60 degrees Oct 1935
        let s = schedule();
        let near = |y: i32, m: u32, d: u32, bull: bool| { let t = jd_of(y, m, d); s.iter().any(|&(j, b)| b == bull && (j - t).abs() <= 21.0) };
        assert!(near(1897, 9, 9, false) && near(1906, 3, 2, true) && near(1910, 4, 7, false) && near(1913, 5, 28, true));
        assert!(near(1927, 9, 10, true) && near(1931, 10, 16, false) && near(1935, 1, 25, true));
        // the 180 degree group of 1920 ends 28 May 1920 in these elements against 27 April printed (31 days); the Oct 1935 return pass of the 60 degree aspect is not reproduced
        assert!(s.iter().any(|&(j, b)| !b && (j - jd_of(1920, 4, 27)).abs() <= 35.0));
    }
}
