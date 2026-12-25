//! Catapult (catalogue row D056799; book id `catap`), Systemization pp.145-158 and the example system PDF pp.240-241: "Entry is to be at close on day of Venus hit to 11 Deg 54 axis. If day of hit is a weekend etc. then the next
//! market day close is entry point. Trade is contra trend (i.e. a short position would be taken if prices were rising into the trade.) A one (1) point stop above position entry price is used. Exit is close 5 days later.",
//! with the printed table of Walmart (WMT) trades 31 Jan 2001 to 20 Oct 2003, sum 29.9 per share before commissions. One dated-trades card (R4 #492a, #502): the 18 printed dates of the table, the mechanics as printed.
//! Lane K3 (19 Dec 2026, TA category). Reference authors/conv-1123/K3/cat/.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "catap";
const ID: &str = "catap_venus_axis_wmt";

const NOTE: &str = "[Book-printed dated trades, no rule beyond the list (R4 #492a, #502)] Printed (PDF pp.240-241): on the day Venus hits the 11 degree 54 minute axis of Walmart the trade is made at the close (the next market day if it is a weekend), against the trend (short if prices were rising into the trade), with a 1 point stop beyond the entry and an exit at the close 5 days later; the table prints 18 trades from 31 Jan 2001 to 20 Oct 2003 with entry, exit and dollars (sum 29.9 for one share before commissions). The card is the printed dated list of the 18 trades and contains no Venus code (the Venus hit dates are the printed ones, the chart of turns the table uses is not reproduced). Direction: the printed result gives the side of each trade (a profit with the exit below the entry is a short, above is a long); the two stopped trades print no entry, their side is the contra-trend rule with a 4-day look-back (readings). Unstated: (1) the day after the printed date is not used: the entry is the close of the first session on or after the printed date; (2) the look-back that defines rising into the trade (4 closes) for the two stopped trades; (3) the 5 days are 5 trading sessions and the 1 point stop is touched on the intraday high (short) or low (long) of the next five sessions and filled at the stop; (4) the hit orb and the geocentric or heliocentric Venus do not matter because the dates are the printed ones. One share, no commissions. Results are kept apart in the gate row.";

/// (printed entry date, side, printed entry, printed exit, printed dollars); NaN = stopped out, no entry or exit printed
pub const ROWS: &[(&str, f64, f64, f64, f64)] = &[
    ("2001-01-31", -1.0, 56.8, 54.6, 2.2),
    ("2001-03-23", 1.0, 47.5, 50.5, 3.0),
    ("2001-06-01", -1.0, 51.7, 51.0, 0.7),
    ("2001-09-18", 1.0, 44.0, 47.3, 3.3),
    ("2001-12-24", -1.0, f64::NAN, f64::NAN, -1.0),
    ("2002-01-16", 1.0, 56.0, 59.6, 3.6),
    ("2002-05-06", 1.0, 54.0, 55.0, 1.0),
    ("2002-05-17", -1.0, 58.3, 55.5, 2.8),
    ("2002-07-22", 1.0, 44.0, 49.6, 5.6),
    ("2002-08-05", 1.0, 45.6, 48.4, 2.8),
    ("2002-08-19", -1.0, 54.7, 53.4, 1.3),
    ("2002-09-05", 1.0, 50.9, 53.1, 2.2),
    ("2002-12-18", 1.0, f64::NAN, f64::NAN, -1.0),
    ("2003-02-14", -1.0, 49.1, 47.6, 1.5),
    ("2003-04-17", -1.0, 55.4, 55.0, 0.4),
    ("2003-05-01", -1.0, 55.9, 55.0, 0.9),
    ("2003-05-27", 1.0, 52.5, 52.8, 0.3),
    ("2003-10-20", -1.0, 58.5, 57.8, 0.3)];

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Catapult: Venus on the 11 degree 54 minute axis, contra-trend, 1 point stop, exit 5 days later (Walmart)", group: "Catapult · Venus axis", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Entry is to be at close on day of Venus hit to 11 Deg 54 axis. If Day of hit is a weekend etc. then the next market day close is entry point. Trade is contra trend (i.e. a short position would be taken if prices were rising into the trade.)\" (PDF p.241)",
            "X|\"A one (1) point stop above position entry price is used. Exit is close 5 days later.\" (PDF p.241)",
            "F|The 18 printed Walmart trades 31 Jan 2001 to 20 Oct 2003, sum 29.9 per share before commissions (PDF pp.241-242)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("catap_venus_axis_wmt", "Venus axis dated trades", "WMT, 18 printed trades")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = x.r.len();
    let mut out = Vec::new();
    for &(date, side, _, _, _) in ROWS {
        let i = x.r.partition_point(|r| r.date.as_str() < date);
        if i >= to || i >= n || i < from || x.r[i].date.as_str() > date_plus_7(date).as_str() { continue; }
        let e = x.c[i];
        // the 1 point stop over the next five sessions (intraday high for a short, low for a long), filled at the stop
        let hit = (i + 1..=(i + 5).min(to)).find(|&j| if side < 0.0 { x.h[j] >= e + 1.0 } else { x.l[j] <= e - 1.0 });
        // R4 #929: a window that ends inside the five sessions shows the trade open
        let open = hit.is_none() && i + 5 > to;
        let (xi, xp, why) = match hit { Some(j) => (j, if side < 0.0 { e + 1.0 } else { e - 1.0 }, "1 point stop"), None if open => (to, x.c[to], "open"), None => (i + 5, x.c[i + 5], "close 5 sessions later") };
        out.push(Trade { dir: side, legs: vec![Leg { i, px: e, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
    }
    Some(out)
}
/// the date 7 calendar days later ('YYYY-MM-DD'), to refuse a printed date that falls in a data gap
fn date_plus_7(d: &str) -> String {
    let n = crate::books::sctraub::days(d) + 7 + 719468; let era = n.div_euclid(146097); let doe = n - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let (dd, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 }); let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{:04}-{:02}-{:02}", y, m, dd)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn the_printed_table_sums_to_29_9() {
        let s: f64 = ROWS.iter().map(|r| r.4).sum();
        assert!((s - 29.9).abs() < 1e-9 && ROWS.len() == 18);
    }
    #[test]
    fn a_short_stopped_by_the_one_point_stop_and_a_long_exited_five_sessions_later() {
        let mk = |d: &str, o: f64, h: f64, l: f64, c: f64| Row { ticker: "WMT".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None };
        // 2001-01-31 is a printed short: entry close 57.0; the day after trades up to 58.2 (high >= entry + 1): stopped at 58.0, a loss of 1.0
        let mut r = vec![mk("2001-01-30", 56., 57., 55., 56.), mk("2001-01-31", 56., 57.5, 55.5, 57.)];
        for (k, d) in ["2001-02-01", "2001-02-02", "2001-02-05", "2001-02-06", "2001-02-07", "2001-02-08"].iter().enumerate() { r.push(mk(d, 57., if k == 0 { 58.2 } else { 57.5 }, 56., 57.)); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].dir < 0. && (t[0].exit_px - 58.0).abs() < 1e-9 && t[0].exit_i == 2 && (t[0].dir * (t[0].exit_px - t[0].legs[0].px) + 1.0).abs() < 1e-9);
        // R4 #929: the window's end does not lose a stopped trade, and shows a running one open
        let t = run(ID, &x, 0, 2, &Params::new()).unwrap();
        assert!(t.len() == 1 && !t[0].open && t[0].exit_i == 2);
        let mut r = r.clone();
        r[2].high = 57.5;
        let t = run(ID, &Ctx::new(&r, &r, &[]), 0, 4, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].open && t[0].exit_i == 4);
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
    }
}
