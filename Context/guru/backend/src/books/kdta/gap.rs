//! Kirkpatrick and Dahlquist ch.17, the opening gap (p.383-384), on 1-minute bars (R4 #1042 pt 6).
use crate::connors::{Ctx, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{self as ep6, Ev, Seg};

#[derive(Clone)]
struct W { pos: f64, ep: f64, out: Option<(f64, &'static str)>, done: bool }

/// Entry: the first side of the range (`hh`, `ll`) reached. The side toward the fill is skipped when the range already
/// reached the previous close (no target left). Stop = other side of the range.
fn walk(s: &mut W, segs: &[Seg], gap: f64, hh: f64, ll: f64, pc: f64) -> Vec<Ev> {
    let mut ev = vec![];
    for sg in segs {
        let mut from = *sg;
        loop {
            if s.done { return ev; }
            if s.pos == 0.0 {
                let lv = if from.up() { hh } else { ll };
                // a jump may start beyond the level only if it was crossed by this segment
                if !(from.inside(lv) || from.starts_at(lv)) { break; }
                let d = if from.up() { 1.0 } else { -1.0 };
                let px = if from.starts_at(lv) { lv } else { from.fill(lv) };
                ev.push(Ev { k: 1, px: lv, up: d > 0.0 });
                let filling = d != gap;
                if filling && d * (pc - px) <= 0.0 { s.done = true; return ev; }
                s.pos = d; s.ep = px;
                from = Seg { a: from.restart(lv), b: from.b, gap: from.gap };
            } else {
                let d = s.pos;
                let stop = if d > 0.0 { ll } else { hh };
                let target = if d != gap { pc } else { f64::NAN };
                let (lv, why, k) = if (d > 0.0) == from.up() { (target, "gap filled", 2) } else { (stop, "stop", 3) };
                if !from.inside(lv) { break; }
                s.out = Some((from.fill(lv), why)); s.done = true;
                ev.push(Ev { k, px: lv, up: from.up() });
                return ev;
            }
        }
    }
    ev
}

/// One day: `range` = first 15 minutes, `rest` = the later minutes, `prev` = (high, low, close) of the previous session.
pub(super) fn one_day(i: usize, range: &[Bar1], rest: &[Bar1], prev: (f64, f64, f64)) -> Option<(Trade, bool)> {
    let (ph, pl, pc) = prev;
    let (first, last) = (range.first()?, rest.last()?);
    let gap = if first.o > ph { 1.0 } else if first.o < pl { -1.0 } else { return None };
    let hh = range.iter().map(|z| z.h).fold(f64::MIN, f64::max);
    let ll = range.iter().map(|z| z.l).fold(f64::MAX, f64::min);
    let s = W { pos: 0.0, ep: 0.0, out: None, done: false };
    let (amb, s) = ep6::walk_minutes(rest, range[range.len() - 1].c, s, &|st: &mut W, sg: &[Seg]| walk(st, sg, gap, hh, ll, pc));
    if s.pos == 0.0 { return None; }
    let (xp, why) = s.out.unwrap_or((last.c, "square-off"));
    Some((day_trade(s.pos, i, s.ep, i, xp, why, "stop", false), amb))
}

pub fn trades(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    if x.minutes.is_none() { return out; }
    let session = |i: usize| -> Option<(u16, Vec<Bar1>)> {
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let m: Vec<Bar1> = crate::intraday_w2b::day(x, i)?.into_iter().filter(|z| z.m >= open).collect();
        Some((open, m))
    };
    for i in from.max(1)..=to {
        let (Some((open, m)), Some((_, pm))) = (session(i), session(i - 1)) else { continue };
        let Some(pc) = pm.last().map(|z| z.c) else { continue };
        let ph = pm.iter().map(|z| z.h).fold(f64::MIN, f64::max);
        let pl = pm.iter().map(|z| z.l).fold(f64::MAX, f64::min);
        let cut = m.partition_point(|z| z.m < open + 15);
        let Some((mut t, amb)) = one_day(i, &m[..cut], &m[cut..], (ph, pl, pc)) else { continue };
        if amb { t.reason.push_str(crate::books::as51ts::AMB); }
        out.push(t);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(m: u16, o: f64, h: f64, l: f64, c: f64) -> Bar1 { Bar1 { m, o, h, l, c } }

    #[test]
    fn breaks_of_the_three_bar_range_after_a_gap_up() {
        // previous session: high 100, low 90, close 95; open 105 is a gap up; range 104-106
        let r = [b(570, 105.0, 106.0, 104.0, 105.0)];
        let prev = (100.0, 90.0, 95.0);
        // with the gap: bought at 106, held to the close
        let (t, _) = one_day(1, &r, &[b(585, 105.0, 107.0, 105.0, 107.0), b(586, 107.0, 109.0, 106.5, 108.0)], prev).unwrap();
        assert_eq!((t.dir, t.legs[0].px, t.exit_px, t.reason.as_str()), (1.0, 106.0, 108.0, "square-off"));
        // toward the fill: sold at 104, target = previous close
        let (t, _) = one_day(1, &r, &[b(585, 105.0, 105.0, 103.0, 103.0), b(586, 103.0, 103.0, 94.0, 96.0)], prev).unwrap();
        assert_eq!((t.dir, t.legs[0].px, t.exit_px, t.reason.as_str()), (-1.0, 104.0, 95.0, "gap filled"));
        // stop at the other side of the range
        let (t, _) = one_day(1, &r, &[b(585, 105.0, 107.0, 105.0, 106.0), b(586, 106.0, 106.0, 103.0, 103.0)], prev).unwrap();
        assert_eq!((t.exit_px, t.reason.as_str()), (104.0, "stop"));
        // no gap, no trade
        assert!(one_day(1, &r, &[b(585, 105.0, 107.0, 103.0, 105.0)], (110.0, 90.0, 95.0)).is_none());
    }
}
