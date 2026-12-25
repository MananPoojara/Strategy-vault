//! Angell and Haigh, "West of Wall Street", chapter 23 "The 20-Point Rule" (pdf p.96, book pp.168-169): after a Dow close 20 or more points up (down), buy (sell) the S&P futures on a lower (higher) next open,
//! double up 0.75 points beyond the open, stop 1.30 beyond the open, target just beyond the previous day's high (low); catalogue book D001224, audit report authors/catalog-1214/audit-reads/reports/D001224.md.
//! Book id `awsw`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/awsw_ref.py. SPY 1-minute bars (R4 #476), the Dow signal from the Norgate $DJI close.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{fill_px, session_open, Level};

pub const BOOK: &str = "awsw";
const ID: &str = "awsw_20pt";
pub const SERIES: &[&str] = &["DJ_INDUSTRIAL"];

const NOTE: &str = "[Declared adaptation (R4 #340, #476) + 4 card-specific unstated choices, numbered one per item] The book trades S&P 500 futures after a move of the Dow of 20 points and quotes 1986 point amounts (S&P about 245, Dow about 1,900): the card runs on the 1-minute bars of SPY and expresses every amount as a percentage of the 1986 level, the labelled reading - Dow close-to-close change of 1.05 percent (20 / 1,900), add 0.31 percent beyond the open (0.75 / 245), stop 0.53 percent beyond the open (1.30 / 245), target 0.16 percent beyond the previous day's high (low) (0.40 / 245, the middle of 0.30-0.50). The Dow close is the Norgate $DJI close (to 2020-09-04). (1) 'Lower (higher) open' = SPY's first regular-session minute opens below (above) the previous day's SPY close. (2) The target offset is the middle of the printed 0.30-0.50 range. (3) A trade that has hit neither stop nor target is closed at the day's last regular-session minute close (the book is a day-trading book, p.25-26; not in the rule). (4) Order inside a minute: the add is checked first, then the stop of the whole position (a minute that reaches both fills both), then the target; fills at the level, or at the minute's open when the minute opens through it. One unit at the open, two more at the add level (legs of 1/3 and 2/3 of the allocation; an unfilled add leaves that part of the allocation idle); the stop and target apply to the whole position. 'Previous day' = the signal day. The book's 'fast markets' rule (pp.169-170) needs its own anchor and has no exit: not coded. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "The 20-Point Rule: after a Dow close up (down) 20 points buy (sell) a lower (higher) open, double up beyond it, stop beyond the open, target beyond the previous day's high (low)", group: "West of Wall Street (ch.23)", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"If the Dow closes 20 or more points higher on the day, look to buy immediately on any lower open the following day. If the Dow closes 20 or more points lower on the day, look to sell immediately on any higher open the following day.\" (pdf p.96)",
            "A|\"If you take this initial position and the market moves against you, double up by taking twice as many positions as the original at .75 points under the opening price\" (sellers .75 higher)",
            "X|\"place a stop 1.30 points under the open if you are buying or a stop 1.30 points higher than the open if you are selling. ... A good area for the market to meet resistance is just above the previous day's high - about .30 to .50 points higher\" (sellers: below the previous day's low)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("awsw_20pt", "Angell 20-Point Rule", "Dow 20-point day, next-open entry")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("dow", "Dow close-to-close move, percent (1.05 = 20 points at 1986)", 1.05, 0.2, 5., 0.05), p("add", "Add beyond the open, percent (0.31 = 0.75 points)", 0.31, 0.05, 2., 0.01), p("stop", "Stop beyond the open, percent (0.53 = 1.30 points)", 0.53, 0.1, 3., 0.01), p("tgt", "Target beyond the previous day's high / low, percent (0.16 = 0.40 points)", 0.16, 0., 2., 0.01)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return None; } // SPY 1-minute bars only (R4 #476)
    let mm = x.minutes?;
    let dj = x.series("DJ_INDUSTRIAL")?;
    if dj.len() != x.c.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d) / 100.;
    let (dow, add, stp, tgt) = (g("dow", 1.05), g("add", 0.31), g("stop", 0.53), g("tgt", 0.16));
    let mut out = vec![];
    for i in from.max(2)..=to {
        let (a, b) = (dj[i - 2], dj[i - 1]);
        if !(a.is_finite() && b.is_finite()) { continue; }
        let ch = b / a - 1.;
        let d = if ch >= dow { 1. } else if ch <= -dow { -1. } else { continue };
        let date = &x.r[i].date;
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(&x.r[i].ticker, date);
        let bars: Vec<_> = min.into_iter().filter(|m| m.m >= open && m.m < 16 * 60).collect();
        let Some(first) = bars.first() else { continue };
        let e = first.o;
        if (d > 0. && e >= x.c[i - 1]) || (d < 0. && e <= x.c[i - 1]) { continue; }
        let (addl, stop, target) = (e * (1. - d * add), e * (1. - d * stp), if d > 0. { x.h[i - 1] * (1. + tgt) } else { x.l[i - 1] * (1. - tgt) });
        let mut legs = vec![Leg { i, px: e, w: 1. / 3. }];
        let mut res: Option<(f64, &str)> = None;
        for b in &bars {
            if b.m > first.m && d * (b.o - target) >= 0. { res = Some((b.o, "target")); break; } // R4 #910: the resting target fills at the open
            if legs.len() == 1 && ((d > 0. && b.l <= addl) || (d < 0. && b.h >= addl)) { legs.push(Leg { i, px: fill_px(b, Level { up: d < 0., px: addl }), w: 2. / 3. }); }
            if (d > 0. && b.l <= stop) || (d < 0. && b.h >= stop) { res = Some((fill_px(b, Level { up: d < 0., px: stop }), "stop")); break; }
            if (d > 0. && b.h >= target) || (d < 0. && b.l <= target) { res = Some((fill_px(b, Level { up: d > 0., px: target }), "target")); break; }
        }
        let (xp, why) = res.unwrap_or((bars.last().unwrap().c, "day end"));
        out.push(Trade { dir: d, legs, exit_i: i, exit_px: xp, reason: why.into(), entry_kind: "open", signal_i: i, open: false, exits: Vec::new() });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_other_tickers_and_ids_and_without_minutes() {
        let r: Vec<crate::Row> = (0..30).map(|i| crate::Row { ticker: "SPY".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, 20, &Params::new()).is_none()); // no minutes, no Dow series
        assert!(run("awsw_x", &x, 0, 20, &Params::new()).is_none());
        let r2: Vec<crate::Row> = r.iter().map(|z| crate::Row { ticker: "SPX".into(), ..z.clone() }).collect();
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(run(ID, &x2, 0, 20, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "The book trades S&P 500 futures after Dow moves; run on the 1-minute bars of SPY with the Norgate $DJI close as the Dow signal, amounts as percentages of the 1986 levels, a declared adaptation (R4 #340, #476); every other instrument is refused.",
    basis: "Angell and Haigh, West of Wall Street, ch.23 (pdf p.96); independent check authors/catalog-1214/K2w/awsw_ref.py",
};
