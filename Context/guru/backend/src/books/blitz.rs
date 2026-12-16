//! David Wright, "The Blitzer! A Unique Day Trading Strategy" (2001, self-published e-book; research share
//! USB HDD 2/tRADING KNO-2/David Wright - The Blitzer Trading Method/Blitzer.pdf). Book id `blitz`. Lane K6 (catalogue 15 Dec 2026, D057530, second read that reopened the book).
//! The e-Mini S&P Blitzer (pp.12-14): the first 13-minute bar of the day against the last 2-minute bar of the day before gives
//! the trend of the day; one entry at the close of that bar, a second lot at a limit, a 5-point target, a 7-point stop. Run on the
//! real SPX 1-minute bars (SPX only, S&P points). The Bond/Note and Nasdaq versions and the Globex Bouncer need data we lack.
//! Independent reference authors/catalog-1214/K6/blitz_ref.py.
use crate::books::n1intra::{minute, Ord};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "blitz";
const ID: &str = "blitz_emini";
pub const SPX: &[&str] = &[ID];

const NOTE: &str = "The book prints (e-Mini Blitzer, pp.12-14): 'Use the same 13 minute time period ... This will give us a Bar0 of 2 minutes in length, and the full 13 minutes for Bar1' (day session only); the trend rule on p.4, 'Profit Target: 5.00 pts', 'Stop Loss: 5.00 pts - calculated from the Close of Bar1, plus/minus 2.00 pts ... 7.00 pts from the Close of Bar1', 'We will add our second position, on full gap days, at 4.00 pts better ... on days when Bar1 overlaps a portion of Bar0's range, then we'll add at 6.00 pts', 'We use 24 or 25 ticks in the bonds. For the S&P, I use 24.00 or 25.00 points to signal a No-Trade-Day', 'plan to exit the position by 11:30 a.m. ET'. The book prints no results for the e-Mini version. Declared choices (4): (1) the S&P day session is the SPX cash 1-minute series (09:30-16:00 ET): Bar1 = 09:30-09:42, Bar0 = the last two minutes 15:58-15:59 of the day before (the futures' 2-minute Bar0 at 16:13-16:15), amounts are literal S&P points (SPX only, R4 #340/#364); (2) the benchmark trade has both lots: the stop is 5 points from the two-lot average entry (C1 -/+ half the add distance: 7 on gap days, 8 on overlap days) whether or not the second lot fills, the target is 5 points from the actual average entry (C1 when only one lot is in), the lots are weighted 50/50 when both fill; (3) the 25-point no-trade rule is a Bar1 high or low 25 points or more from Bar0's close; Bar1 inside or outside Bar0 is no trade; the bond-only minimum 5-tick range is not used; (4) fills: the entry is the Bar1 close, the limit and the stop and target fill at their level or at the minute's open when it opens through, inside a minute the price runs open, nearer extreme, farther extreme, close (decision 175), a trade that is still open at the 11:30 minute is closed at that minute's open, and the book's 'trading for profit' discretion (sliding scale, break-even, early exits) is not coded. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "e-Mini Blitzer: trade the trend set by Bar0 and the first 13-minute bar", group: "The Blitzer", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Use a 13 minute bar chart ... the last bar of yesterday BarZero and the first bar of today BarOne ... For an UP-TREND, the Close of Bar1 will be higher than the Close of Bar0 ... on the days when Bar1 overlaps Bar0 we still need ... the LOW of Bar1 higher than the Low of Bar0 [down: the HIGH of Bar1 lower than the High of Bar0]\" (p.4); \"it becomes a NO TRADE day when Bar1 is an inside bar, or an outside bar\" (p.6)",
            "F|No trade when the market opens at extreme levels: \"For the S&P, I use 24.00 or 25.00 points to signal a No-Trade-Day\" (p.13)",
            "E|\"When Buying, we BUY using the CLOSE of Bar1 as our benchmark\"; second position 4.00 points better on gap days, 6.00 points on overlap days (p.12)",
            "X|\"Profit Target: 5.00 pts ... calculated from the average entry price\"; \"Stop Loss: 5.00 pts ... plus/minus 2.00 pts ... 7.00 pts from the Close of Bar1\" (p.13)",
            "X|\"If the trade seems to just drag along going nowhere, then plan to exit the position by 11:30 a.m. ET\" (p.14)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("blitz_emini", "Blitzer day-trend entry", "first 13-minute bar vs the last 2 minutes")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("tgt", "Profit target in S&P points (printed 5)", 5., 1., 30., 0.5), p("stop", "Stop in points from the average of the two-lot entry (printed 5)", 5., 1., 30., 0.5),
        p("add", "Second lot better by, gap days (printed 4)", 4., 0., 20., 0.5), p("add_ov", "Second lot better by, overlap days (printed 6)", 6., 0., 30., 0.5),
        p("cap", "No trade when Bar1 reaches this many points from Bar0's close (printed 24-25)", 25., 5., 100., 1.), p("out", "Time exit, minutes after midnight ET (printed 11:30 = 690)", 690., 600., 960., 5.)])
}

#[derive(Clone)]
struct S { lot2: Option<f64>, x: Option<(f64, &'static str)> }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (tgt, stp, add, add_ov, cap, out_m) = (g("tgt"), g("stop"), g("add"), g("add_ov"), g("cap"), g("out") as u16);
    let mut out = vec![];
    for i in from.max(1)..=to {
        let (Some(m), Some(pm)) = (crate::intraday_w2b::day(x, i), crate::intraday_w2b::day(x, i - 1)) else { continue };
        let b0: Vec<_> = pm.iter().filter(|q| q.m >= 958 && q.m < 960).collect();
        let b1: Vec<_> = m.iter().filter(|q| q.m >= 570 && q.m < 583).collect();
        if b0.len() != 2 || b1.len() != 13 { continue; }
        let (h0, l0, c0) = (b0.iter().map(|q| q.h).fold(f64::MIN, f64::max), b0.iter().map(|q| q.l).fold(f64::MAX, f64::min), b0[1].c);
        let (h1, l1, c1) = (b1.iter().map(|q| q.h).fold(f64::MIN, f64::max), b1.iter().map(|q| q.l).fold(f64::MAX, f64::min), b1[12].c);
        let overlap = l1 <= h0 && h1 >= l0;
        if (h1 > h0 && l1 < l0) || (h1 < h0 && l1 > l0) { continue; }                 // outside bar, inside bar
        if h1 - c0 >= cap || c0 - l1 >= cap { continue; }                                 // opening at an extreme level
        let d = if c1 > c0 && (!overlap || l1 > l0) { 1.0 } else if c1 < c0 && (!overlap || h1 < h0) { -1.0 } else { continue };
        let ad = if overlap { add_ov } else { add };
        let (lim, stop) = (c1 - d * ad, c1 - d * (ad / 2.0 + stp));
        let target = |s: &S| s.lot2.map_or(c1, |p2| (c1 + p2) / 2.0) + d * tgt;
        let orders = |s: &S| -> Vec<Ord> {
            if s.x.is_some() { return vec![]; }
            let mut v = vec![Ord { up: d < 0.0, lv: stop, tag: 1 }, Ord { up: d > 0.0, lv: target(s), tag: 2 }];
            if s.lot2.is_none() { v.push(Ord { up: d < 0.0, lv: lim, tag: 3 }); }
            v
        };
        let fill = |s: &mut S, t: u8, px: f64| match t { 3 => s.lot2 = Some(px), 1 => s.x = Some((px, "stop")), _ => s.x = Some((px, "target")) };
        let mut st = S { lot2: None, x: None };
        for q in m.iter().filter(|q| q.m >= 583) {
            if q.m >= out_m { st.x = Some((q.o, "time exit (11:30 ET)")); break; }
            minute(q, &mut st, &orders, &fill, d < 0.0);
            if st.x.is_some() { break; }
        }
        let (xp, why) = st.x.unwrap_or((m[m.len() - 1].c, "end of day"));
        let legs = match st.lot2 { Some(p2) => vec![Leg { i, px: c1, w: 0.5 }, Leg { i, px: p2, w: 0.5 }], None => vec![Leg { i, px: c1, w: 1.0 }] };
        out.push(Trade { dir: d, legs, exit_i: i, exit_px: xp, reason: why.into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
    }
    Some(out)
}
