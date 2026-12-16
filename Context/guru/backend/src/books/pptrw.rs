//! Piper, "The Way to Trade" (catalogue row D001010; research share VIKAS/Study Material). Book id `pptrw`. Ch.10 "Putting it all together", the TTT weekly system (printed pp.73-74, pdf pp.96-97, Fig 10.1):
//! "We are going to use the weekly chart to determine trend. The rule will be that we must see two-weekly highs or lows taken out ... we must also see acceptance above that second high. The stop is the last major high or low.
//! ... The stop will be moved to breakeven once we are 50 points in profit and will stay there. Otherwise we will only exit when we see a signal the other way." Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "pptrw";
const ID: &str = "pptrw_ttt_weekly";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed: weekly chart; an uptrend needs two weekly highs penetrated with acceptance above the second high (shorts symmetrical); the stop is the last major high or low; once 50 points in profit the stop moves to breakeven and stays; otherwise the position is held until a signal the other way (stop and reverse); the author says 'some of the rules above would need to be more closely defined' (p.97) and the 'major failed re-tests' extra signal is left out. Chosen: (1) 'two weekly highs (lows) taken out' = the highest high (lowest low) of the two previous completed weeks; (2) 'acceptance' on a weekly chart (the book defines it only intraday: price staying beyond the level more than an hour) = the weekly CLOSE beyond that level, so the signal is known at the week's close and the fill is the next week's first open; when flat any weekly close beyond the level is a signal, when long a long signal is ignored and a short signal reverses; (3) 'the last major low (high)' = the most recent confirmed weekly swing low (high), a week whose low (high) is below (above) the 2 weeks on each side, found among the weeks up to the signal week less two; with none or none beyond the entry the signal is skipped; (4) '50 points' is the FTSE 100's level in 1997 (about 1% of 4,990) and is scaled to 1% of the entry price (option `be`); the breakeven applies from the day after the 1% profit is reached on a daily high (low), and the stop is checked on daily bars (at its level, or the open when the bar opened through it). Declared application of the FTSE weekly rule to daily-derived weekly bars of an index, ETF or stock (R4 #340); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "TTT weekly system: weekly close beyond the two previous weekly highs/lows, stop at the last major swing, breakeven at +1%, stop and reverse", group: "Weekly trend system", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"We are going to use the weekly chart to determine trend. The rule will be that we must see two-weekly highs or lows taken out ... we must also see acceptance above that second high\" (Ch.10, printed pp.73-74)",
            "E|\"Entry can either be simply when the signal comes in\": long when the two previous weekly highs are taken out and accepted, short on two weekly lows (pp.73-74)",
            "X|\"The stop is the last major high or low ... moved to breakeven once we are 50 points in profit and will stay there. Otherwise we will only exit when we see a signal the other way\" (pp.73-74)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("pptrw", "Piper TTT weekly", "weekly breakout stop and reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "be", label: "Profit that moves the stop to breakeven, share of the entry price (book 50 FTSE points of about 4,990 = 1%)", def: 0.01, min: 0.005, max: 0.05, step: 0.005 }])
}

fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400); let yoe = yy - era * 400; let doy = (153 * mm + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let be = p.get("be").copied().unwrap_or(0.01);
    let n = to + 1;
    let wk: Vec<i64> = (0..n).map(|i| (days(&x.r[i].date) + 3).div_euclid(7)).collect();
    // weeks: (first daily bar, last daily bar, high, low, close)
    let mut w: Vec<(usize, usize, f64, f64, f64)> = Vec::new();
    for i in 0..n { if i == 0 || wk[i] != wk[i - 1] { w.push((i, i, x.h[i], x.l[i], x.c[i])); } else { let b = w.last_mut().unwrap(); b.1 = i; b.2 = b.2.max(x.h[i]); b.3 = b.3.min(x.l[i]); b.4 = x.c[i]; } }
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64, bool)> = None; // dir, entry bar, entry px, stop, breakeven done
    let mut day = 0usize; // next daily bar to manage
    for q in 2..w.len() {
        let (_, last, _, _, c) = w[q];
        let ei = last + 1; // the next week's first open
        if ei > to { break; }
        // manage the open position through this week's daily bars
        if let Some((d, eb, ep, mut st, mut done)) = pos {
            let mut ended: Option<(usize, f64)> = None;
            for j in day.max(eb)..=last {
                let hit = if d > 0. { x.l[j] <= st } else { x.h[j] >= st };
                if hit { ended = Some((j, if d > 0. { x.o[j].min(st) } else { x.o[j].max(st) })); break; }
                if !done && ((d > 0. && x.h[j] >= ep * (1. + be)) || (d < 0. && x.l[j] <= ep * (1. - be))) { st = ep; done = true; }
            }
            match ended { Some((j, xp)) => { out.push(day_trade(d, eb, ep, j, xp, "stop", "open", false)); pos = None; } None => pos = Some((d, eb, ep, st, done)) }
        }
        day = last + 1;
        let (h2, l2) = (w[q - 1].2.max(w[q - 2].2), w[q - 1].3.min(w[q - 2].3));
        let sig = if c > h2 { 1. } else if c < l2 { -1. } else { 0. };
        if sig == 0. { continue; }
        if let Some((d, _, _, _, _)) = pos { if d == sig { continue; } }
        if last < from { continue; }
        // the last confirmed weekly swing among weeks 2..=q-2
        let mut stop: Option<f64> = None;
        if q >= 4 { for s in (2..=q - 2).rev() {
            let isw = if sig > 0. { (1..=2).all(|k| w[s].3 < w[s - k].3 && w[s].3 < w[s + k].3) } else { (1..=2).all(|k| w[s].2 > w[s - k].2 && w[s].2 > w[s + k].2) };
            if isw { stop = Some(if sig > 0. { w[s].3 } else { w[s].2 }); break; }
        } }
        let ep = x.o[ei];
        let Some(st) = stop.filter(|s| (ep - s) * sig > 0.) else { continue };
        if let Some((d, eb, ep0, _, _)) = pos.take() { out.push(day_trade(d, eb, ep0, ei, x.o[ei], "opposite weekly signal", "open", false)); }
        pos = Some((sig, ei, ep, st, false));
        day = ei;
    }
    // finish the last open position through the end of the data
    if let Some((d, eb, ep, mut st, mut done)) = pos {
        let mut ended: Option<(usize, f64)> = None;
        for j in day.max(eb)..=to {
            let hit = if d > 0. { x.l[j] <= st } else { x.h[j] >= st };
            if hit { ended = Some((j, if d > 0. { x.o[j].min(st) } else { x.o[j].max(st) })); break; }
            if !done && ((d > 0. && x.h[j] >= ep * (1. + be)) || (d < 0. && x.l[j] <= ep * (1. - be))) { st = ep; done = true; }
        }
        match ended { Some((j, xp)) => out.push(day_trade(d, eb, ep, j, xp, "stop", "open", false)), None => out.push(day_trade(d, eb, ep, to, x.c[to], "open", "open", true)) }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pptrw_days_and_runs() {
        assert_eq!(days("1970-01-01"), 0);
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
