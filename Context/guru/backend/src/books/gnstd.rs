//! W. D. Gann, "New Stock Trend Detector" (1936; catalogue row D067566), Ch.V p.23 and Ch.VII "A Practical Trading Method" pp.47-49 (audit read D067566.md): after a stock crosses the top of a previous year by 3 points
//! buy, with a stop loss order 3 points under the old top; after it breaks the bottom of a previous year by 3 points sell short, stop 3 points over the old bottom; follow up with a stop under each week's bottom (over each
//! week's top for shorts); when the stop is caught, reverse (Rule 6). Book id `gnstd`. Reference authors/conv-1123/K2/gnstd_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gnstd";
pub const ID: &str = "gnstd_prior_year";

const NOTE: &str = "[HELD twice: by R4 #175 (the entry bar reaches the stop in more than 5 percent of the trades on the Dow, the S&P 500 and the Nifty 50, authors/conv-1123/K2/gnstd_diff.txt, over the 5 percent limit) and because it needs 5 unstated readings (more than 4, R4 #339/#400); the card publishes no figures] [Counted unstated choices, 5 (R4 #339/#373/#400)] (1) \"Top (bottom) of a previous year\" is the high (low) of the previous calendar year, known from the first bar of the new year; a first data year that starts after 10 January is partial and is not a previous year. (2) The book's points are 1930s price units (stocks at 20 to 100 dollars): one point is carried as 1 percent of the old top (old bottom for the short side): the reference price is the previous year's high (low) itself, not the price at entry, so 3 points is 3 percent of that level (R4 #166/#380, one stated rule, applied to the index series we hold since the book's own market is the Dow-Jones averages). (3) The entry is the book's Rule 3 and 4 (p.48): a stop order 3 points through the old top or bottom, the initial stop 3 points on the other side of the old top or bottom, a gap fills at the open; the 1 to 3 point reaction entry of p.23 is not run. (4) The follow-up stop is 3 points under the low (over the high) of each completed Monday to Sunday week and only moves in the trade's favour; (5) when the stop is caught the position reverses at the stop price (Rule 6) with the stop 3 points beyond the old top (bottom) when that level lies on the right side of the fill within 5 points of it (Rule 2 never more than 5 points), otherwise 3 points from the fill (a price far above the old top would put the printed stop on the wrong side), up to two fills in one bar. No pyramid (Rule 5) and no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Prior-year top/bottom breakout by 3 points, 3-point stop, weekly trailing stop, stop and reverse", group: "Gann · New Stock Trend Detector", session: 0,
        dir: "Long/Short", status: Status::NotTestable("held by R4 #175: on the Dow, the S&P 500 and the Nifty 50 the position is stopped inside its entry bar in more than 5 percent of the trades (limit 5%), so the order of the stop entry and the stop inside a daily bar decides those trades and daily bars cannot settle it"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"buy when stock crosses an old top by 3 points\"; \"sell short after it breaks an old bottom by 3 points\" (Rules 3 and 4, p.48); the top or bottom of a previous year (p.23)",
            "X|\"stop loss order 3 points under the old top\"; follow up with \"a stop under each week's bottom\" (over each week's top for shorts), \"1, 2, 3 or 5 points\" away (Rule 2, p.47)",
            "X|Rule 6 (p.49): when the stop is caught reverse the position, stop 3 points above the old top (below the old bottom)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("gnstd", "Gann prior-year breakout", "3 points through the old top or bottom, stop and reverse"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "pts", label: "Points through the old top or bottom and for the stops (book 3)", def: 3., min: 1., max: 5., step: 1. },
        ParamDef { key: "pct", label: "One point as percent of the old top or bottom (declared scale, 1)", def: 1., min: 0.25, max: 5., step: 0.25 },
    ])
}

fn year(d: &str) -> &str { d.get(0..4).unwrap_or("") }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let pts = p.get("pts").copied().unwrap_or(3.);
    let pct = p.get("pct").copied().unwrap_or(1.) / 100.;
    let pts_max = 5.; // the book's largest first-trade stop (Rule 2)
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let wk = |i: usize| (crate::books::sctraub::days(&x.r[i].date) + 3).div_euclid(7);
    let mut out: Vec<Trade> = Vec::new();
    // previous calendar year extremes; the running extremes of the current year
    let (mut py_hi, mut py_lo): (Option<f64>, Option<f64>) = (None, None);
    let (mut cy_hi, mut cy_lo) = (f64::MIN, f64::MAX);
    // open position: dir, entry bar, entry px, stop; week running extremes
    let mut pos: Option<(f64, usize, f64, f64)> = None;
    let (mut wh, mut wl) = (f64::MIN, f64::MAX);
    let push = |out: &mut Vec<Trade>, d: f64, e: usize, px: f64, t: usize, f: f64| out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: f, reason: "stop caught, reverse".into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
    for t in 0..=to {
        if t > 0 && year(&x.r[t].date) != year(&x.r[t - 1].date) {
            // a partial first data year (the series starts after 10 January) is not a previous year
            let partial = year(&x.r[t - 1].date) == year(&x.r[0].date) && x.r[0].date.get(5..10).map_or(false, |md| md > "01-10");
            if partial { py_hi = None; py_lo = None; } else { py_hi = Some(cy_hi); py_lo = Some(cy_lo); }
            cy_hi = f64::MIN; cy_lo = f64::MAX;
        }
        if t > 0 && wk(t) != wk(t - 1) {
            // the week just completed moves the follow-up stop
            if let Some((d, e, px, s)) = pos { if let (Some(top), Some(bot)) = (py_hi, py_lo) {
                let ns = if d > 0. { s.max(wl - pts * pct * top) } else { s.min(wh + pts * pct * bot) };
                pos = Some((d, e, px, ns));
            } }
            wh = f64::MIN; wl = f64::MAX;
        }
        if t >= from { if let (Some(top), Some(bot)) = (py_hi, py_lo) {
            for _ in 0..2 {
                let (ut, ub) = (pts * pct * top, pts * pct * bot);
                match pos {
                    Some((d, e, px, s)) => {
                        let hit = if d > 0. { l[t] <= s } else { h[t] >= s };
                        if !hit { break; }
                        let fill = if d > 0. { o[t].min(s) } else { o[t].max(s) };
                        push(&mut out, d, e, px, t, fill);
                        // Rule 6: reverse at the stop price, the new stop 3 points beyond the old top (bottom)
                        // (the old top (bottom) level only when it is on the right side of the fill and within 5 points of it, else 3 points from the fill)
                        let lvl = if d > 0. { top + ut } else { bot - ub };
                        let near = if d > 0. { lvl > fill && lvl - fill <= pts_max * pct * top } else { lvl < fill && fill - lvl <= pts_max * pct * bot };
                        let ns = if near { lvl } else if d > 0. { fill + ut } else { fill - ub };
                        pos = Some((-d, t, fill, ns));
                    }
                    None => {
                        let (buy, sell) = (top + ut, bot - ub);
                        let (hb, hs) = (h[t] >= buy, l[t] <= sell);
                        if !hb && !hs { break; }
                        let take_buy = if hb && hs { (buy - o[t]).abs() <= (o[t] - sell).abs() } else { hb };
                        if take_buy { pos = Some((1., t, o[t].max(buy), top - ut)); } else { pos = Some((-1., t, o[t].min(sell), bot + ub)); }
                    }
                }
            }
        } }
        cy_hi = cy_hi.max(h[t]); cy_lo = cy_lo.min(l[t]); wh = wh.max(h[t]); wl = wl.min(l[t]);
    }
    if let Some((d, e, px, _)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    out.retain(|q| q.legs[0].i >= from);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(b: &[(&str, f64, f64, f64, f64)]) -> Vec<crate::Row> { b.iter().map(|&(d, o, h, l, c)| crate::Row { ticker: "T".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: Some(1e6) }).collect() }
    #[test]
    fn buys_through_the_prior_year_top_and_reverses_on_the_stop() {
        // 2000: high 100 low 90. 2001-01-02 trades to 103.5 (> 100 + 3): buy at 103; stop 97. The first week's low 98.5 gives a follow-up stop of 95.5, below the initial 97 (stops only rise), so the stop stays 97; Jan 12 trades to 96.5, the stop is caught at 97 and the position reverses short there.
        let r = rows(&[("2000-01-03", 95., 100., 90., 95.), ("2000-12-29", 95., 99., 94., 96.),
            ("2001-01-02", 99., 103.5, 98.5, 103.), ("2001-01-03", 103., 104., 102., 103.), ("2001-01-04", 103., 104., 101., 102.), ("2001-01-05", 102., 103., 101.5, 102.),
            ("2001-01-08", 102., 103., 101.2, 102.), ("2001-01-09", 102., 103., 101., 102.), ("2001-01-10", 102., 103., 101.5, 102.), ("2001-01-11", 102., 102.5, 101.5, 102.), ("2001-01-12", 101.5, 102., 96.5, 97.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1., 2, 103.));
        assert_eq!((t[0].exit_i, t[0].exit_px), (10, 97.));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px), (-1., 10, 97.));
    }
}
