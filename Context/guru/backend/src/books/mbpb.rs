//! G. R. Harrison, "Trading the Market Balance Points: The M.B.P. Approach" (2002), pdf pp.6-33 (steps 1-5 pp.8-15, the grand pivot pp.17-23, the review p.27, day trading with a 5-point target pp.28-30). Catalogue book D056909, text D056909.txt; book id `mbpb`. Lane K2 (catalogue 1214, 17 Dec 2026).
//! Rule: count the bars of a movement (a run of closes in one direction, closes "work best"); the balance number is half the count rounded up to a whole number; the lowest close (highest for a down move) within that many bars either side of the pivot (the pivot in both counts) is the line; the first bar after those bars that closes beyond it signals the change of trend (p.23, p.27); day trading: the count carries over from the day before (p.28), target 5 S&P points, stop at the extreme of the move, one play a day (pp.25, 29).
//! SPY 1-minute bars aggregated to 5-minute session bars (R4 #476). Independent check authors/catalog-1214/K2w/mbpb_cmp.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{fill_px, session_open, Level};
use crate::intraday_ep::nbars;

pub const BOOK: &str = "mbpb";
pub const ID: &str = "mbpb_balance";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[Declared adaptation (R4 #340, #476): the book trades 5-minute S&P 500 futures with a 5-point target; run on the 1-minute bars of SPY aggregated to session-aligned 5-minute bars, the 5 points carried as 5/1170 of the entry price (the S&P level of the book's January 2002 charts)] Book rule: count the bars of the latest price movement from its low (high) to its high (low), \"closes work best\"; the balance number is half the count rounded up to a whole number; the two Balance Bars are that count down from the pivot backwards and forwards (the pivot is in both counts); the line is the LOWEST CLOSE (highest for a down move) of the bars between them; \"any bar that has a lower Close than this extended horizontal line will indicate an upcoming change in TREND\" (p.27): short on the first such close, long after a down move (mirror); the count carries over from the day before (p.28); target 5 points, stop at the extreme of the movement (p.29), one play a day (p.25). Five counted unstated choices (R4 #339, #380, #457): (1) a movement is a maximal run of strictly higher (or lower) closes, ending at the first close that is not beyond the previous one, and a movement of fewer than 5 bars (the smallest count the book works through, p.10) is ignored; (2) the entry is the close of the signal bar; (3) the stop is the highest high (lowest low) of the movement's bars, and a trade is skipped when that stop is more than 5 points (5/1170 of the price) away (a departure from the book's printed wait-for-a-retracement entry, p.33, which is not coded and changes the trade set); (4) a trade still open at the session's last minute closes there (no time exit printed); (5) the 5 points of target and stop cap are carried as 5/1170 of the entry price (the S&P level of the book's charts), a price-relative scaling of a printed point amount. Labelled conventions, not counted: the most recent completed movement is the only one in force, signals start after the second Balance Bar, a minute that touches both stop and target takes the stop. Declared omissions (not coded, uncounted): the aggressive entry line, the bracket line, the trailing balance stop, the daily and weekly use, and the discretionary filters of the supplement check list (p.49).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Harrison Market Balance Points: first close beyond the balance line of the last movement, 5-point target, stop at the movement's extreme", group: "Harrison · Market Balance Points",
        session: 0, dir: "Long/Short", status: Status::NotTestable("coded on the 1-minute bars of SPY aggregated to 5-minute bars (R4 #476) and checked against an independent reference (0 mismatches over 5,797 trades), but five unstated choices are counted (the run of closes and its 5-bar minimum, the signal-bar close entry, the movement-extreme stop with the skip, the close at the last minute, the 5 points carried as 5/1170 of the price), over the four allowed, so the card is held (R4 #380, #457)"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"Just count the number of bars or candlesticks from a Low to a High or from a High to a Low (Closing prices work best)\"; \"Find the half-way or balance point of that number ... a Whole Number\"",
            "E|\"find either the LOWEST CLOSE for an uptrend or HIGHEST CLOSE for a downtrend\" within the balance number of bars on both sides of the pivot; \"Any bar or candlestick that has a lower Close than this extended horizontal line will indicate an upcoming change in TREND\"",
            "X|\"your objectives should be no more than 5 points\"; \"using the extreme high as the Stop for our Short trade\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("mbpb", "Harrison market balance points", "balance-number line, 5-point target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "minn", label: "Smallest movement counted, bars (5)", def: 5., min: 2., max: 25., step: 1. }, ParamDef { key: "pts", label: "Target and stop cap, S&P points at the 1170 level (5)", def: 5., min: 1., max: 20., step: 0.5 }])
}

const LEVEL: f64 = 1170.;

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return None; }
    let mm = x.minutes?;
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (minn, pts) = (g("minn").round() as usize, g("pts"));
    let mut out = vec![];
    // 5-minute bars of every day, one running sequence (the count carries over the close); per day the minute bars for the exit walk
    struct B { c: f64, h: f64, l: f64, day: usize, b: usize }
    let mut bars: Vec<B> = vec![];
    let mut mins: std::collections::HashMap<usize, Vec<crate::intraday::Bar1>> = Default::default();
    let first = from.saturating_sub(1);
    for i in first..=to {
        let date = &x.r[i].date;
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(&x.r[i].ticker, date);
        let m: Vec<_> = min.into_iter().filter(|m| m.m >= open && m.m < 16 * 60).collect();
        if m.is_empty() { continue; }
        for b in nbars(&m, open, 5, 16 * 60) { bars.push(B { c: b.c, h: b.h, l: b.l, day: i, b: b.b }); }
        mins.insert(i, m);
    }
    let n = bars.len();
    // movements: a run of closes in one direction over changes a..=b spans bars a-1..=b (pivot b); it is complete at bar b+1
    let mut setups: Vec<Option<(usize, usize, usize, f64)>> = vec![None; n]; // per bar: (pivot, balance number, first bar, direction) of the latest movement of at least `minn` bars
    let mut cur: Option<(usize, usize, usize, f64)> = None;
    let (mut a, mut dir) = (1usize, 0i32);
    for j in 1..n {
        let d = if bars[j].c > bars[j - 1].c { 1 } else if bars[j].c < bars[j - 1].c { -1 } else { 0 };
        if d != dir {
            if dir != 0 {
                let (pv, cnt) = (j - 1, j - a + 1);
                if cnt >= minn { cur = Some((pv, (cnt + 1) / 2, a - 1, dir as f64)); }
            }
            dir = d; a = j;
        }
        setups[j] = cur;
    }
    let mut done_day = usize::MAX;
    for j in 1..n {
        let day = bars[j].day;
        if day < from.max(1) || day == done_day { continue; }
        let Some((pv, bn, st, d)) = setups[j] else { continue };
        if j < pv + bn || pv + bn - 1 >= n { continue; }
        let seg = &bars[pv + 1 - bn..=pv + bn - 1];
        let line = if d > 0. { seg.iter().map(|z| z.c).fold(f64::MAX, f64::min) } else { seg.iter().map(|z| z.c).fold(f64::MIN, f64::max) };
        let beyond = if d > 0. { bars[j].c < line } else { bars[j].c > line };
        if !beyond { continue; }
        // signal at the close of bar j; the trade is the opposite of the movement
        let td = -d;
        let run = &bars[st..=pv];
        let stop = if d > 0. { run.iter().map(|z| z.h).fold(f64::MIN, f64::max) } else { run.iter().map(|z| z.l).fold(f64::MAX, f64::min) };
        let ep = bars[j].c;
        let cap = ep * pts / LEVEL;
        if (stop - ep).abs() > cap || (td > 0. && stop >= ep) || (td < 0. && stop <= ep) { continue; }
        let tgt = ep + td * cap;
        let Some(m) = mins.get(&day) else { continue };
        let k0 = bars[j].b;
        if k0 >= m.len() { continue; }
        let (mut xp, mut why) = (m[m.len() - 1].c, "end of day");
        for b in &m[k0..] {
            let hs = (td > 0. && b.l <= stop) || (td < 0. && b.h >= stop);
                let hs = hs && !(td * (b.o - tgt) >= 0.); // R4 #910
            if hs { xp = fill_px(b, Level { up: td < 0., px: stop }); why = "stop"; break; }
            let ht = (td > 0. && b.h >= tgt) || (td < 0. && b.l <= tgt);
            if ht { xp = fill_px(b, Level { up: td > 0., px: tgt }); why = "target"; break; }
        }
        out.push(Trade { dir: td, legs: vec![Leg { i: day, px: ep, w: 1. }], exit_i: day, exit_px: xp, reason: format!("balance line broken, exit at {}", why), entry_kind: "close", signal_i: day, open: false, exits: vec![] });
        done_day = day;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("mbpb_x", &x, 0, 30, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "The book trades 5-minute S&P 500 futures; run on the 1-minute bars of SPY aggregated to 5-minute bars, the 5-point target and stop cap as 5/1170 of the price (declared adaptation, R4 #340, #476)",
    basis: "Harrison, Trading the Market Balance Points, pp.6-33; independent check authors/catalog-1214/K2w/mbpb_cmp.py",
};
