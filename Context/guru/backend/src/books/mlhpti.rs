//! Lane K5 (29 Dec 2026, R4 #1237): Marcel Link's intraday rules on SPY 1-minute bars, book `mlhpt` (daily cards in mlhpt.rs).
//! Pages are printed pages of "High Probability Trading.pdf" (PDF page = printed + 17).
//! Independent reference: authors/code-mlhpt/ref.py.
use crate::books::mlhpt::BOOK;
use crate::books::ws5::{dmi3, stoch};
use crate::connors::{dm_gt, sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, filled, Bar1};
use crate::intraday_ep::{day_bars, BarN, Fill};

pub const CROSS: &str = "mlhpt_mtf_cross";
pub const STOCH: &str = "mlhpt_mtf_stoch";
pub const RANGE: &str = "mlhpt_range_adx";
pub const DAYHI: &str = "mlhpt_day_high";
pub const GAP: &str = "mlhpt_gap_half";

/// Sessions of minutes read before the first traded one (60-minute 35-bar average, 14-session true range, Wilder ADX).
const WARM: usize = 15;

const NOTE_CROSS: &str = "[3 counted unstated choices (#339/#400); UNVERIFIED] Printed (pp.90-92): a moving-average crossover buy on the 60-minute chart allows long trades only; on the 5-minute chart buy each upward crossover and get out on the downward one, not going short; short trades wait until the 60-minute averages turn down. Charts 5-5 and 5-6 show 10- and 35-bar averages. Read as: simple averages of closes; the 60-minute side is that of the last completed hourly bar (9:30, 10:30 ... 15:30). Choices: (1) every trade is closed at the end of the session (the book also speaks of staying in for days); (2) the page gives no fill: entry and exit at the signal bar's close; (3) the hourly bars start at the 9:30 open, the last one a half hour. No stop is printed or used. SPY 1-minute bars; no costs.";
const NOTE_STOCH: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pp.143-145): find the major trend on the daily chart; if the 60-minute stochastic is rising trade only from the long side on the 5-minute chart, and buy when the 5-minute stochastic has reached the oversold area and turned up. Read as: slow stochastic 14,3,3; rising = the last completed hourly value is above the one before; shorts mirrored. Choices: (1) major trend = prior daily close above (below) its 50-day average; (2) oversold 20 and overbought 80, turned up = back above 20; (3) the exit printed on p.143 for a 60-minute chart is applied to the 5-minute value, else at the end of the session; (4) fills at the signal bar's close. Option gate = 0 is the 5-minute rule of pp.137-138 without the 60-minute test. No stop is printed or used. SPY 1-minute bars; no costs.";
const NOTE_RANGE: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pp.157-159): when the ADX is strong (above 30) a breakout of a range or a previous high on the side of the major trend has a good chance; on the 60-minute chart the stochastic was above 50 and rising; wait when the 5-minute stochastic says the move is overextended. Read as: buy a 5-minute close above the range with 5-minute ADX above 30 and the 60-minute slow stochastic (14,3,3) above 50 and rising; shorts mirrored; ADX(14), the platform default. Overextended is printed: the 5-minute chart of this setup (Chart 8-5, p.158) draws the stochastic levels 25 and 75, so no long above 75 and no short below 25. The exit on a close back inside the range is p.159 (get out if it dips below the channel line). Choices: (1) the range is the previous 12 five-minute bars of the session; (2) the major trend is the hourly stochastic alone; (3) else out at the end of the session; (4) fills at the signal bar's close. SPY 1-minute bars; no costs.";
const NOTE_DAYHI: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (p.174): \"Buy on the close if the time is greater than the open plus 30 minutes and the current bar closes higher than the highest high of the day. Exit if the current close is the lowest low of the day.\" 45 or 60 minutes are the printed variations. Choices: (1) 5-minute bars (the page speaks of a signal after 35 minutes; p.173 draws the range on a 30-minute chart); (2) more than one trade a day; (3) flat at the end of the session; (4) shorts mirrored (p.173: take the side of whichever way the market breaks), so a close below the day's low reverses. SPY 1-minute bars; no costs.";
const NOTE_GAP: &str = "[4 counted unstated choices (#339/#400); UNVERIFIED] Printed (pp.231, 234): \"Buy whenever the market gaps lower at the open and is in the top half of its range after 30 minutes, exit on a stop if the market breaks the low of the day, exit with a profit if the market has traveled 80 percent of its average true range, or exit at the close of the day.\" Read as: at 10:00, buy at that minute's open; the stop is one tick under the first half hour's low. Choices: (1) a gap is any open below the prior close; (2) the average true range is the simple average of the last 14 sessions; (3) the 80 percent is measured up from the day's low; (4) long only, as printed (no mirrored short). A stop and the target inside one minute count as the stop. No trade when the entry is already at the target or the stop. SPY 1-minute bars; no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "Day trading", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(CROSS, "5-minute 10/35 average cross, side set by the 60-minute cross", "Long/Short", &[
            "E|\"Once he applies the moving averages crossover system to the 5-minute chart, Chart 5-6, the trader can buy every time he gets a long signal.\" p.90",
            "X|\"When the averages cross back down on the 5-minute chart, he can use the crossover as an exit point (x), not a place to go short.\" p.90"], NOTE_CROSS),
        d(STOCH, "5-minute stochastic out of oversold while the 60-minute stochastic rises", "Long/Short", &[
            "E|\"If the 60-minute stochastic for example, is rising, I trade only from the long side in the 5-minute time frame.\" p.144",
            "E|\"Waiting for the 5-minute stochastic to reach the oversold area and turn up gets you into the market at a much better level.\" p.145",
            "X|\"get out of the market when the stochastics crossed below the overbought area\" p.143 (a 60-minute chart, Chart 7-8). Our reading: applied to the 5-minute value, 80 (shorts: back above 20), else at the end of the session."], NOTE_STOCH),
        d(RANGE, "5-minute range breakout with the 60-minute trend and ADX above 30", "Long/Short", &[
            "E|\"If the ADX is strong (above 30), a breakout of a range or a previous high has a good chance of success if it is on the side of the major trend.\" p.158",
            "X|\"if it doesn't work right away and dips below the top channel line, you can get out with a small loss.\" p.159"], NOTE_RANGE),
        d(DAYHI, "Close beyond the day's high after the first 30 minutes", "Long/Short", &[
            "E|\"Buy on the close if the time is greater than the open plus 30 minutes and the current bar closes higher than the highest high of the day.\" p.174",
            "X|\"Exit if the current close is the lowest low of the day.\" p.174"], NOTE_DAYHI),
        d(GAP, "Lower open, top half of the range after 30 minutes", "Long", &[
            "E|\"Buy whenever the market gaps lower at the open and is in the top half of its range after 30 minutes\" p.234",
            "X|\"exit on a stop if the market breaks the low of the day, exit with a profit if the market has traveled 80 percent of its average true range, or exit at the close of the day.\" p.234"], NOTE_GAP),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        CROSS => ("mlhpt_mtf", "Link multiple time frames", "Average cross, 60 and 5 minutes"),
        STOCH => ("mlhpt_mtf", "Link multiple time frames", "Stochastic, 60 and 5 minutes"),
        RANGE => ("mlhpt_day", "Link day-trade breakouts", "Range breakout with ADX"),
        DAYHI => ("mlhpt_day", "Link day-trade breakouts", "Day's high after 30 minutes"),
        GAP => ("mlhpt_day", "Link day-trade breakouts", "Lower open, strong first half hour"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        CROSS | RANGE | GAP => Some(vec![]),
        STOCH => Some(vec![ParamDef { key: "gate", label: "1 = the 60-minute stochastic must be rising (falling for shorts); 0 = 5-minute stochastic only", def: 1., min: 0., max: 1., step: 1. }]),
        DAYHI => Some(vec![ParamDef { key: "minutes", label: "Minutes after the open before a trade", def: 30., min: 30., max: 60., step: 15. }]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    params(id)?;
    if from > to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let days = sessions(x, from.saturating_sub(WARM), to);
    let mut t = T { x, out: vec![] };
    match id {
        CROSS => cross(&mut t, &days, from),
        STOCH => stochs(&mut t, &days, from, g("gate", 1.) >= 0.5),
        RANGE => range(&mut t, &days, from),
        DAYHI => day_high(&mut t, &days, from, 570 + g("minutes", 30.) as u16),
        _ => gap(&mut t, &days, from),
    }
    Some(t.out)
}

struct Day { i: usize, m: Vec<Bar1>, five: Vec<BarN>, hour: Vec<BarN> }
fn sessions(x: &Ctx, from: usize, to: usize) -> Vec<Day> {
    (from..=to).filter_map(|i| {
        let (_, _, m, five) = day_bars(x, i, 5)?;
        let (_, _, _, hour) = day_bars(x, i, 60)?;
        Some(Day { i, m, five, hour })
    }).collect()
}

/// High, low and close of every 5- or 60-minute bar of the sessions, as one continuous chart.
fn chart(days: &[Day], hourly: bool) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let bars = || days.iter().flat_map(|d| if hourly { &d.hour } else { &d.five });
    (bars().map(|z| z.h).collect(), bars().map(|z| z.l).collect(), bars().map(|z| z.c).collect())
}

/// Every 5-minute bar of the traded sessions: (day, bar in the day, index on the 5-minute chart, index of the last completed hourly bar).
fn walk<'a>(days: &'a [Day], from: usize, mut f: impl FnMut(&'a Day, usize, usize, Option<usize>)) {
    let (mut g, mut h0) = (0, 0);
    for d in days {
        for (j, z) in d.five.iter().enumerate() {
            if d.i >= from { f(d, j, g, (h0 + d.hour.iter().take_while(|y| y.e <= z.e).count()).checked_sub(1)); }
            g += 1;
        }
        h0 += d.hour.len();
    }
}

fn gt(a: f64, b: f64) -> bool { dm_gt(a, b, b) }
fn side(a: f64, b: f64) -> f64 { if gt(a, b) { 1. } else if gt(b, a) { -1. } else { 0. } }
/// Indicator values compared after orientation by the trade side: `v` is on the far side of `level`.
fn over(d: f64, v: f64, level: f64) -> bool { d * (v - level) > 1e-9 }

struct T<'a> { x: &'a Ctx<'a>, out: Vec<Trade> }
impl T<'_> {
    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, d: f64, i: usize, ep: f64, e: (u16, Fill), xp: f64, xat: (u16, Fill), why: &str) {
        self.out.push(filled(&self.x.r[0].ticker, day_trade(d, i, ep, i, xp, why, "market", false), e, xat));
    }
}

/// One position at a time, filled at 5-minute closes and closed with the session.
#[derive(Default)]
struct Pos { p: Option<(f64, f64, u16, f64)> }
impl Pos {
    fn exit(&mut self, t: &mut T, d: &Day, j: usize, why: &str) {
        if let Some((dir, ep, em, _)) = self.p.take() {
            let z = &d.five[j];
            t.push(dir, d.i, ep, (em, Fill::Close), z.c, (d.m[z.b - 1].m, Fill::Close), why);
        }
    }
    /// Never on the session's last bar. `level` is kept for the caller's exit.
    fn enter(&mut self, d: &Day, j: usize, dir: f64, level: f64) {
        let z = &d.five[j];
        if self.p.is_none() && j + 1 < d.five.len() { self.p = Some((dir, z.c, d.m[z.b - 1].m, level)); }
    }
}

fn cross(t: &mut T, days: &[Day], from: usize) {
    let (c5, c60) = (chart(days, false).2, chart(days, true).2);
    let (f, s, hf, hs) = (sma(&c5, 10), sma(&c5, 35), sma(&c60, 10), sma(&c60, 35));
    let mut pos = Pos::default();
    walk(days, from, |d, j, g, h| {
        let up = |d: f64| g > 0 && side(f[g], s[g]) == d && side(f[g - 1], s[g - 1]) != d;
        if let Some((dir, ..)) = pos.p { if up(-dir) { pos.exit(t, d, j, "5-minute crossover back"); } }
        if let Some(h) = h {
            let allow = side(hf[h], hs[h]);
            if allow != 0. && up(allow) { pos.enter(d, j, allow, 0.); }
        }
        if j + 1 == d.five.len() { pos.exit(t, d, j, "end of day"); }
    });
}

fn stochs(t: &mut T, days: &[Day], from: usize, gate: bool) {
    let (h5, l5, c5) = chart(days, false);
    let (h6, l6, c6) = chart(days, true);
    let (k, k60) = (stoch(&h5, &l5, &c5, 14, 3, 3).0, stoch(&h6, &l6, &c6, 14, 3, 3).0);
    let trend50 = sma(&t.x.c, 50);
    let mut pos = Pos::default();
    walk(days, from, |d, j, g, h| {
        let was = if g > 0 { k[g - 1] } else { f64::NAN };
        // out of the far area: long leaves overbought (80) downward, short leaves oversold (20) upward
        if let Some((dir, ..)) = pos.p {
            let far = 50. + dir * 30.;
            if !over(-dir, was, far) && over(-dir, k[g], far) { pos.exit(t, d, j, "stochastic back from the far area"); }
        }
        let tr = if d.i == 0 { 0. } else { side(t.x.c[d.i - 1], trend50[d.i - 1]) };
        if tr != 0. {
            let near = 50. - tr * 30.;
            let turned = !was.is_nan() && !over(tr, was, near) && over(tr, k[g], near);
            let gated = !gate || h.is_some_and(|h| h > 0 && over(tr, k60[h], k60[h - 1]));
            if turned && gated { pos.enter(d, j, tr, 0.); }
        }
        if j + 1 == d.five.len() { pos.exit(t, d, j, "end of day"); }
    });
}

fn range(t: &mut T, days: &[Day], from: usize) {
    let (h5, l5, c5) = chart(days, false);
    let (h6, l6, c6) = chart(days, true);
    let (k, k60, adx) = (stoch(&h5, &l5, &c5, 14, 3, 3).0, stoch(&h6, &l6, &c6, 14, 3, 3).0, dmi3(&h5, &l5, &c5, 14).2);
    let mut pos = Pos::default();
    walk(days, from, |d, j, g, h| {
        let z = &d.five[j];
        if let Some((dir, _, _, level)) = pos.p { if side(level, z.c) == dir { pos.exit(t, d, j, "back inside the range"); } }
        if j >= 12 && over(1., adx[g], 30.) {
            if let Some(h) = h.filter(|&h| h > 0) {
                let dir = if over(1., k60[h], 50.) && over(1., k60[h], k60[h - 1]) { 1. }
                    else if over(-1., k60[h], 50.) && over(-1., k60[h], k60[h - 1]) { -1. } else { 0. };
                let w = &d.five[j - 12..j];
                let level = if dir > 0. { w.iter().fold(f64::MIN, |a, y| a.max(y.h)) } else { w.iter().fold(f64::MAX, |a, y| a.min(y.l)) };
                if dir != 0. && side(z.c, level) == dir && !over(dir, k[g], 50. + dir * 25.) { pos.enter(d, j, dir, level); }
            }
        }
        if j + 1 == d.five.len() { pos.exit(t, d, j, "end of day"); }
    });
}

fn day_high(t: &mut T, days: &[Day], from: usize, after: u16) {
    let mut pos = Pos::default();
    walk(days, from, |d, j, _, _| {
        let z = &d.five[j];
        if j > 0 && z.e > after {
            let w = &d.five[..j];
            let dir = if gt(z.c, w.iter().fold(f64::MIN, |a, y| a.max(y.h))) { 1. }
                else if gt(w.iter().fold(f64::MAX, |a, y| a.min(y.l)), z.c) { -1. } else { 0. };
            if dir != 0. {
                if pos.p.is_some_and(|p| p.0 != dir) { pos.exit(t, d, j, "close beyond the day's other extreme"); }
                pos.enter(d, j, dir, 0.);
            }
        }
        if j + 1 == d.five.len() { pos.exit(t, d, j, "end of day"); }
    });
}

fn gap(t: &mut T, days: &[Day], from: usize) {
    let tick = t.x.market_tick();
    let mut ranges: Vec<f64> = vec![];
    let mut prev: Option<f64> = None;
    for d in days {
        let m = &d.m;
        let (hi, lo) = m.iter().fold((f64::MIN, f64::MAX), |a, q| (a.0.max(q.h), a.1.min(q.l)));
        if let (true, Some(pc), Some(k)) = (d.i >= from && ranges.len() >= 14, prev, m.iter().position(|q| q.m >= 600).filter(|&k| k > 0)) {
            let atr = ranges[ranges.len() - 14..].iter().sum::<f64>() / 14.;
            gap_day(t, d.i, m, k, pc, atr, tick);
        }
        ranges.push(prev.map_or(hi - lo, |pc| (hi - lo).max((hi - pc).abs()).max((lo - pc).abs())));
        prev = Some(m[m.len() - 1].c);
    }
}

fn gap_day(t: &mut T, i: usize, m: &[Bar1], k: usize, pc: f64, atr: f64, tick: f64) {
    let (hi, lo) = m[..k].iter().fold((f64::MIN, f64::MAX), |a, q| (a.0.max(q.h), a.1.min(q.l)));
    if !gt(pc, m[0].o) || !gt(m[k - 1].c, (hi + lo) / 2.) { return; }
    let (ep, e, stop, target) = (m[k].o, (m[k].m, Fill::Open), lo - tick, lo + 0.8 * atr);
    if !gt(ep, stop) || !gt(target, ep) { return; }
    for q in &m[k..] {
        if !gt(q.l, stop) { let px = q.o.min(stop); return t.push(1., i, ep, e, px, (q.m, Fill::level(q, px)), "stop (low of the day broken)"); }
        if !gt(target, q.h) { let px = q.o.max(target); return t.push(1., i, ep, e, px, (q.m, Fill::level(q, px)), "80 percent of the average true range"); }
    }
    let q = &m[m.len() - 1];
    t.push(1., i, ep, e, q.c, (q.m, Fill::Close), "end of day");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gap_day_stops_under_the_first_half_hour_low_and_takes_the_range_target() {
        let row = |d: &str| crate::Row { date: d.into(), ticker: "SPY".into(), open: 99., high: 101., low: 98., close: 100., volume: None };
        let r = vec![row("2024-01-02")];
        let x = Ctx::new(&r, &r, &[]);
        let q = |m, o: f64, h: f64, l: f64, c: f64| Bar1 { m, o, h, l, c };
        let mut m = vec![q(570, 99., 100., 98., 99.5), q(600, 99.5, 99.6, 99.4, 99.5), q(601, 99.5, 99.6, 97.9, 98.)];
        let run = |m: &[Bar1]| { let mut t = T { x: &x, out: vec![] }; gap_day(&mut t, 0, m, 1, 100., 5., 0.01); t.out };
        assert!((run(&m)[0].exit_px - 97.99).abs() < 1e-9);
        m[2] = q(601, 99.5, 102.5, 99.4, 102.);
        assert!((run(&m)[0].exit_px - 102.).abs() < 1e-9);
    }
}
