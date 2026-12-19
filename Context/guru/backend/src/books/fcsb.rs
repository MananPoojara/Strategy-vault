//! William G. Foster, "Commodology: Secret of Soybeans: A Study of Astrology and the Commodity Market" (catalogue row D050785; book id `fcsb`), Exhibits 18 and 26 (PDF pp.40-41, 43-44): "If you were to buy long on the
//! full moon (a time of rising prices), and sell on the dark moon (a time prices turn down until the next full moon), you would have made money 85 percent of the time assuming you had enough margin up front to hold the
//! contract through the entire period. On the down side you would have made money 62 percent of the time." Lane K3 (19 Dec 2026, TA category, R4 #502). Moon dates from the Meeus series shared with tgfa and bbmm.
//! Reference authors/conv-1123/K3/fcsb/fcsb_ref.py (the Full and New Moons printed in the Pesavento and Smoleny book Appendix A).
use crate::books::ctcn::phase_jde;
use crate::books::sctraub::days;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fcsb";
const ID: &str = "fcsb_full_new_moon";

const NOTE: &str = "[Declared adaptation (R4 #340/#364, #502) + 4 counted unstated readings (#339/#400)] Printed (Exhibits 18 and 26, PDF pp.40-41, 43-44): the soybean market rises from the full moon to the new (dark) moon cycle point and falls from the new moon to the next full moon; 'if you were to buy long on the full moon (a time of rising prices), and sell on the dark moon (a time prices turn down until the next full moon), you would have made money 85 percent of the time assuming you had enough margin up front to hold the contract through the entire period. On the down side you would have made money 62 percent of the time'; the average swing is about 30 cents per two-week cycle over two years and the turn comes about 3 calendar days after the full moon (the book also says to trade that turn, which is not a rule). The book prints the two win rates, kept apart from ours (book-reported, no trade list, the years are not stated). It is the opposite phase pairing to the Sun-sign rules of bbmm_sun_moon and the New Moon window of tgfa_newmoon (a different book, a different market). Run on the Norgate soybean continuous future. Unstated: (1) the day: the close of the first session on or after the UT date of the phase instant (Meeus series in ephemeris time, not converted to UT, about 69 seconds); (2) both sides: long from each Full Moon to the next New Moon and short from each New Moon to the next Full Moon, always in the market (option p.short = 0 trades the long side only); (3) the market: the continuous back-adjusted soybean contract instead of the book's single contract months, no rollover cost; (4) no stop, one unit, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Soybeans: long from the Full Moon to the New Moon, short from the New Moon to the Full Moon (Foster)", group: "Commodology · lunar cycle", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"If you were to buy long on the full moon (a time of rising prices) ...\" (PDF p.40, Exhibit 18)",
            "X|\"... and sell on the dark moon (a time prices turn down until the next full moon), you would have made money 85 percent of the time ... On the down side you would have made money 62 percent of the time.\" (PDF pp.40-41)",
            "F|Book-reported only: long win rate 85 percent, short side 62 percent; average swing 30 cents per two-week cycle over two years (Exhibit 26, PDF pp.43-44)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fcsb_full_new_moon", "Full Moon long, New Moon short", "soybeans lunar cycle")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("short", "1 = also short from each New Moon to the next Full Moon (printed 62 percent side); 0 = long side only", 1., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let short = p.get("short").copied().unwrap_or(1.0) >= 0.5;
    let dd: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let first_on_or_after = |d: i64| dd.partition_point(|&v| v < d);
    let k0 = ((dd[from] as f64 / 365.2425 + 1970. - 2000.) * 12.3685).floor() as i64 - 2;
    let k1 = ((dd[to] as f64 / 365.2425 + 1970. - 2000.) * 12.3685).ceil() as i64 + 2;
    let day = |jde: f64| (jde - 2440587.5).floor() as i64;
    let mut out: Vec<Trade> = Vec::new();
    let mk = |d: f64, e: usize, t: usize, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    for k in k0..=k1 {
        let (nm, fm, nm2) = (phase_jde(k as f64, false), phase_jde(k as f64 + 0.5, true), phase_jde(k as f64 + 1.0, false));
        for (d, a, b, why) in [(1.0, fm, nm2, "sold at the dark moon"), (-1.0, nm, fm, "covered at the full moon")] {
            if d < 0.0 && !short { continue; }
            let (bi, si) = (first_on_or_after(day(a)), first_on_or_after(day(b)));
            if day(a) < dd[from] || bi > to || bi >= dd.len() { continue; }
            if si <= to && si > bi { out.push(mk(d, bi, si, why, false)); } else if si > to { out.push(mk(d, bi, to, "open", true)); }
        }
    }
    out.sort_by_key(|t| t.legs[0].i);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn full_moon_long_to_new_moon_and_new_moon_short_to_full_moon() {
        // 2000: new moon 6 Jan (18:14 UT), full moon 21 Jan (04:40 UT), new moon 5 Feb (13:03 UT): short 6-21 Jan, long 21 Jan-5 Feb
        let r: Vec<Row> = (0..60).map(|i| { let d = 1 + i; let (m, dd) = if d <= 31 { (1, d) } else { (2, d - 31) }; Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", m, dd), open: 100., high: 101., low: 99., close: 100. + i as f64, volume: None } }).filter(|r| r.date.as_str() <= "2000-02-29").collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let ds = |i: usize| r[i].date.as_str();
        assert!(t.iter().any(|t| t.dir > 0. && ds(t.legs[0].i) == "2000-01-21" && ds(t.exit_i) == "2000-02-05"));
        assert!(t.iter().any(|t| t.dir < 0. && ds(t.legs[0].i) == "2000-01-06" && ds(t.exit_i) == "2000-01-21"));
        let mut p = Params::new(); p.insert("short".into(), 0.);
        assert!(run(ID, &x, 0, r.len() - 1, &p).unwrap().iter().all(|t| t.dir > 0.));
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
    }
}
