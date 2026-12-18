//! Earik Beann, "Techniques of an Astrotrader" (82 pp.; Ch.9 buy-the-open demonstration) (catalogue row D013619). Book id `baat`.
//! LIVE (R4 #487b, K3 17 Dec 2026), the one mechanical demonstration only: buy the open with a 2 point stop and 4 point target, on SPY minutes with the points scaled by price (the astro method itself is not coded). Was held; the old text: a coin-flip illustration the author says is not the Holy Grail, on E-mini points so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).

use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

pub const BOOK: &str = "baat";
const ID: &str = "baat_open_2_4";
/// Coded minute rule (admitted through intraday_ep::US: SPY and SPX).
pub const INTRA: &[&str] = &[ID];
const NOTE: &str = "[Declared adaptation (R4 #340/#380), 2 counted readings (#339), the illustration only] Printed (Ch.9): buy the open of the E-mini S&P every day with a 2-point protective stop, a 4-point profit target and an exit on the close (July 2007: 18 trades, 8 winners, net +7.25 points, 62.50 dollars a contract); selling the open with the same rules gave 7 winners of 18 and +6.75 points. The author uses it to show that a 2:1 win to loss ratio profits from any direction and says it is not the Holy Grail, so it is an illustration, not his method, and his astro timing method (planetary aspects, an energy measure, 5-minute reversals) is not coded: it needs an ephemeris and judgement. The vault holds no E-mini data, so it runs on the 1-minute bars of SPY (the tradable), with the 2 and 4 points scaled by price: the stop and the target are 2 and 4 index points at the index level of July 2007, taken as 1500 (parameter ref_level), so they are 0.1333 and 0.2667 percent of the day's first open. Counted readings: (1) that price scaling and the 1500 reference level; (2) when the stop and the target are both inside one minute the stop is taken first and the trade is flagged as an ambiguous minute. Conventions: one trade a day at the first minute's open (9:30 ET), exit at the session's last minute close, a stop or target fills at its level or at the minute's open when the minute opens through it, params dir (+1 buy, -1 sell, the printed sell version). Nothing is compared with the printed July 2007 figures (a different instrument and a month of 18 days, and an E-mini is not SPY); they are not shown as our result. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Astrotrader demonstration: buy (or sell) the open, 2 point stop, 4 point target, exit at the close", group: "E-mini open demonstration", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|Buy the open of the E-mini S&P every day (the sell version mirrors) (Ch.9)",
            "X|2 point protective stop, 4 point profit target, exit on the close (Ch.9)",
        ],
        notes: NOTE, claim: claim("18 trades July 2007", "n/a", "+7.25 points, 8 winners of 18 (buy); +6.75 points, 7 of 18 (sell)", "intraday", "E-mini S&P, July 2007") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("baat", "Astrotrader open demonstration", "2 point stop, 4 point target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "dir", label: "Direction (1 buy, -1 sell)", def: 1., min: -1., max: 1., step: 2. },
        ParamDef { key: "stop_pts", label: "Stop, index points (2)", def: 2., min: 0.5, max: 10., step: 0.5 },
        ParamDef { key: "tgt_pts", label: "Target, index points (4)", def: 4., min: 0.5, max: 20., step: 0.5 },
        ParamDef { key: "ref_level", label: "Index level the points are quoted at (1500, July 2007) [labelled]", def: 1500., min: 500., max: 5000., step: 50. },
    ])
}

/// One day's trade on the minute bars (None = no bar at or after the open).
fn day_walk(m: &[Bar1], open: u16, d: f64, stop_f: f64, tgt_f: f64) -> Option<(f64, f64, f64, &'static str, bool)> {
    let bars: Vec<&Bar1> = m.iter().filter(|z| z.m >= open).collect();
    let first = bars.first()?;
    let ep = first.o;
    let (stop, tgt) = (ep - d * ep * stop_f, ep + d * ep * tgt_f);
    for z in &bars {
        let (hit_s, hit_t) = if d > 0. { (z.l <= stop, z.h >= tgt) } else { (z.h >= stop, z.l <= tgt) };
        let open_s = if d > 0. { z.o <= stop } else { z.o >= stop };
        let open_t = if d > 0. { z.o >= tgt } else { z.o <= tgt };
        if open_s { return Some((ep, z.o, d, "stop", false)); }
        if open_t { return Some((ep, z.o, d, "target", false)); }
        if hit_s { return Some((ep, stop, d, "stop", hit_t)); }
        if hit_t { return Some((ep, tgt, d, "target", false)); }
    }
    Some((ep, bars[bars.len() - 1].c, d, "square-off", false))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (d, sf, tf) = (if g("dir") < 0. { -1.0 } else { 1.0 }, g("stop_pts") / g("ref_level"), g("tgt_pts") / g("ref_level"));
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let Some((ep, xp, dd, why, amb)) = day_walk(&m, open, d, sf, tf) else { continue };
        let mut z = day_trade(dd, i, ep, i, xp, why, "open", false);
        if amb { z.reason.push_str(super::as51ts::AMB); }
        out.push(z);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(m: u16, o: f64, h: f64, l: f64, c: f64) -> Bar1 { Bar1 { m, o, h, l, c } }
    #[test]
    fn target_stop_and_square_off() {
        let (sf, tf) = (0.002, 0.004); // stop 0.2 percent, target 0.4 percent of the first open (100.0)
        let up = [b(570, 100.0, 100.1, 99.9, 100.0), b(571, 100.0, 100.5, 100.0, 100.4)];
        assert_eq!(day_walk(&up, 570, 1.0, sf, tf), Some((100.0, 100.4, 1.0, "target", false)));
        let dn = [b(570, 100.0, 100.1, 99.9, 100.0), b(571, 100.0, 100.0, 99.7, 99.8)];
        let r = day_walk(&dn, 570, 1.0, sf, tf).unwrap();
        assert!((r.1 - 99.8).abs() < 1e-9 && r.3 == "stop" && !r.4);
        let flat = [b(570, 100.0, 100.1, 99.9, 100.0), b(571, 100.0, 100.1, 99.9, 100.05)];
        assert_eq!(day_walk(&flat, 570, 1.0, sf, tf), Some((100.0, 100.05, 1.0, "square-off", false)));
        let both = [b(570, 100.0, 100.5, 99.7, 100.0)];
        assert_eq!(day_walk(&both, 570, 1.0, sf, tf).map(|r| (r.3, r.4)), Some(("stop", true)));
        let sell = [b(570, 100.0, 100.1, 99.5, 99.6)];
        assert_eq!(day_walk(&sell, 570, -1.0, sf, tf).map(|r| (r.3, r.2)), Some(("target", -1.0)));
        assert!(day_walk(&[b(560, 1., 1., 1., 1.)], 570, 1.0, sf, tf).is_none());
    }
    #[test]
    fn catalogue_is_live_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("baat_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::Live));
            assert!(super::family_of(s.id).is_some() && super::params(s.id).is_some());
        }
    }
}
