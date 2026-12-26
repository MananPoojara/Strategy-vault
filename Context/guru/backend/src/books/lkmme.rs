//! Lane K4 (17 Dec 2026, D055377; lead order 05:56): Josh Lukeman, The Market Maker's Edge (McGraw-Hill 2000), the author's own day-trading method: entry above the previous day's high (below its low),
//! stops and profit-taking steps in points and percent, the 8-period moving average trend break (pdf pp.28-31, 61-62, 121-122, 125-126). Book id `lkmme`. Daily stocks with intrabar fills.
//! Independent reference authors/catalog-1214/k4/lkmme_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday_ep6::{bar_segs, ts_high_first, Seg};

pub const BOOK: &str = "lkmme";
pub const ID: &str = "lkmme_pdh_breakout";
pub const POLICY_KIND: (&str, &[&str]) = ("individual_stock", &["individual_stock"]);
pub const POLICY_BASIS: &str = "Lukeman, The Market Maker's Edge pp.28-31, 61-62, 121-126: the author's day-trading rules for NASDAQ and NYSE stocks, run on daily stock bars as a declared adaptation (R4 #340)";

const NOTE: &str = "More than half of this card's trades change if the day's high and low came in the other order, which daily bars do not show (57 to 64 % on AAPL, MSFT, IBM, KO and RELIANCE, measured 26 Dec 2026, R4 #967). [4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints: 'the sweet spot for a long entry is right above the previous day's high ... for shorts right below the previous day's low' (pp.61, 121); the initial stop 1/8 point beneath the previous day's low (above its high for shorts) (p.28); after a move of at least 1 1/2 percent (at least 1/2 point for low-priced stocks) the stop goes to break-even (pp.29-30); at 1/2 point above that zone the stop moves to 1/2 point below the 1 1/2 percent barrier (the book's example: long 50, at 51 1/4 the stop goes to 50 3/4) (pp.30-31); if neither level was reached the stop is moved to 1/8 below the current day's low (p.30); sell part of the position after a 2 1/2 percent move and keep the rest until the daily uptrend is broken (pp.125-126), i.e. the price opens and closes beneath the 8-period (exponential) moving average (p.62). The book's points are those of a $50 stock: every point amount (1/8, 1/2 and the one-tick trigger offset) is scaled by the entry price / 50 and the percentages are as printed (price-relative scaling, R4 #380/#457, counted). Counted choices: (1) the trigger is the previous high (low) plus (less) 0.02 percent, one cent on the book's $50 stock (the buffer table 11-1 is an image); (2) the timing advice (no entries in the first 5-15 minutes) and the optional filters (price above the 8-day average, positive net price, opening price signal, pp.63, 111-112, 122) are omitted: a daily bar cannot show them; (3) one entry a day: a position closed on its entry day is not re-entered that day (R4 #486b); (4) the price scaling. Not counted (R4 #404 conventions): the open-high-low-close path of the bar (the extreme nearer the open first, ties the high) orders the triggers, stops and the sell-half limit; a stop or trigger passed by a gap fills at the open; the 8-average is an exponential average of closes (alpha 2/9, seeded at the first close) and the trend-break exit is looked for from the bar after the entry bar, filled at the next open (fill = 1: at that bar's close). The sell-half is a scale-out of half the position at 2.5 percent (the other half runs). Price only, no costs; stocks split-adjusted; US and Indian stocks (the book's market: NASDAQ and NYSE stocks).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lukeman previous-day-high breakout: stop 1/8 point under the previous low, break-even at 1.5%, half off at 2.5%, rest to the 8-day trend break", group: "Lukeman · The Market Maker's Edge", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"The sweet spot for a long entry is right above the previous day's high ... for shorts right below the previous day's low\" (pp.61, 121)",
            "X|initial stop 1/8 point beyond the previous day's opposite extreme; break-even after a 1 1/2 percent move; stop 1/2 point under the 1 1/2 percent barrier at 1/2 point above it; if neither is reached, 1/8 beyond the day's extreme (pp.28-31)",
            "X|sell half after a 2 1/2 percent move; the rest until the price opens and closes beyond the 8-period moving average (pp.62, 125-126)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Lukeman previous-day-high breakout", "Lukeman")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "tgt", label: "Sell-half target in percent (printed 2.5)", def: 2.5, min: 1., max: 6., step: 0.5 }, ParamDef { key: "ema", label: "Moving average length (printed 8)", def: 8., min: 3., max: 30., step: 1. }, crate::connors::fill_param()])
}

struct Pos { d: f64, ep: f64, ei: usize, stop: f64, state: u8, half: Option<(usize, f64)>, u: f64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (tgt, n) = (g("tgt") / 100.0, g("ema").round() as usize);
    let alpha = 2.0 / (n as f64 + 1.0);
    let mut ema = vec![0.0; x.c.len()];
    for i in 0..x.c.len() { ema[i] = if i == 0 { x.c[0] } else { ema[i - 1] + (x.c[i] - ema[i - 1]) * alpha }; }
    let mut out: Vec<Trade> = vec![];
    let mut pos: Option<Pos> = None;
    let close = |out: &mut Vec<Trade>, ps: Pos, xi: usize, xp: f64, why: &str| {
        let exits = match ps.half { Some((hi, hp)) => vec![(hi, hp, 0.5), (xi, xp, 0.5)], None => vec![] };
        let avg = if ps.half.is_some() { 0.5 * ps.half.unwrap().1 + 0.5 * xp } else { xp };
        let (li, _) = (xi, 0);
        let mut t = crate::intraday::day_trade(ps.d, ps.ei, ps.ep, li, avg, why, "stop", false);
        t.exits = exits;
        out.push(t);
    };
    for k in from.max(n + 1)..=to {
        let (pdh, pdl) = (x.h[k - 1], x.l[k - 1]);
        let mut traded = false;
        let hf = ts_high_first(x.o[k], x.h[k], x.l[k]);
        let mut segs = vec![];
        if x.o[k] != x.c[k - 1] { segs.push(Seg { a: x.c[k - 1], b: x.o[k], gap: true }); }
        segs.extend(bar_segs(x.o[k], x.h[k], x.l[k], x.c[k], hf));
        let entered_bar = |ps: &Option<Pos>| ps.as_ref().map_or(false, |q| q.ei == k);
        for sg in segs {
            let mut a = sg.a;
            let b = sg.b;
            loop {
                if a == b { break; }
                let seg = Seg { a, b, gap: sg.gap };
                let up = b > a;
                // kinds: 0 long trigger, 1 short trigger, 2 stop, 3 break-even zone, 4 profit zone, 5 half target
                let mut cand: Vec<(f64, u8)> = vec![];
                match &pos {
                    None if !traded => { if up { cand.push((pdh * 1.0002, 0)); } else { cand.push((pdl * 0.9998, 1)); } }
                    Some(q) => {
                        let up_is_with = q.d > 0.0;
                        if up != up_is_with { cand.push((q.stop, 2)); }
                        else {
                            if q.state == 0 { cand.push((q.ep + q.d * (0.015 * q.ep).max(0.5 * q.u), 3)); }
                            if q.state < 2 { cand.push((q.ep * (1.0 + q.d * 0.015) + q.d * 0.5 * q.u, 4)); }
                            if q.half.is_none() { cand.push((q.ep * (1.0 + q.d * tgt), 5)); }
                        }
                    }
                    _ => {}
                }
                let mut best: Option<(f64, u8)> = None;
                for &(lv, kd) in &cand {
                    if !seg.inside(lv) { continue; }
                    if best.map_or(true, |(bl, bk)| (lv - a).abs() < (bl - a).abs() || ((lv - a).abs() == (bl - a).abs() && kd < bk)) { best = Some((lv, kd)); }
                }
                let Some((lv, kd)) = best else { break };
                let px = if sg.gap && (kd <= 2 || kd == 5) { b } else { lv };
                match kd {
                    0 | 1 => {
                        let d = if kd == 0 { 1.0 } else { -1.0 };
                        let u = px / 50.0;
                        let stop = if d > 0.0 { pdl - 0.125 * u } else { pdh + 0.125 * u };
                        pos = Some(Pos { d, ep: px, ei: k, stop, state: 0, half: None, u });
                        traded = true;
                    }
                    2 => { let q = pos.take().unwrap(); close(&mut out, q, k, px, "stop"); }
                    3 => { let q = pos.as_mut().unwrap(); q.state = 1; q.stop = if q.d > 0.0 { q.stop.max(q.ep) } else { q.stop.min(q.ep) }; }
                    4 => { let q = pos.as_mut().unwrap(); q.state = 2; let nb = q.ep * (1.0 + q.d * 0.015); q.stop = if q.d > 0.0 { q.stop.max(nb) } else { q.stop.min(nb) }; }
                    _ => { let q = pos.as_mut().unwrap(); q.half = Some((k, px)); }
                }
                // R4 #893 (1): the sale's level can equal the level just passed (the lock sits on 2 1/2 percent); `inside` excludes a start point
                if matches!(kd, 3 | 4) { if let Some(q) = pos.as_mut() { if q.half.is_none() && (q.ep * (1.0 + q.d * tgt) - lv).abs() <= 1e-9 * q.ep { q.half = Some((k, if sg.gap { b } else { lv })); } } }
                // R4 #896 (1): a gap that passes the stop also passes the opposite trigger's level if it lies on the way: look again from the gap's start
                a = if kd == 2 && sg.gap { sg.a } else { seg.restart(lv) };
            }
        }
        // end of the bar
        if let Some(q) = pos.as_mut() {
            if q.state == 0 { q.stop = if q.d > 0.0 { q.stop.max(x.l[k] - 0.125 * q.u) } else { q.stop.min(x.h[k] + 0.125 * q.u) }; }
        }
        if !entered_bar(&pos) {
            if let Some(q) = pos.as_ref() {
                let broke = if q.d > 0.0 { x.o[k] < ema[k] && x.c[k] < ema[k] } else { x.o[k] > ema[k] && x.c[k] > ema[k] };
                let fill = if !broke { None } else if crate::connors::at_close(p) { Some((k, x.c[k])) } else { crate::connors::next_real(x, k, to).map(|j| (j, x.o[j])) };
                if let Some((j, px)) = fill { let q = pos.take().unwrap(); close(&mut out, q, j, px, "daily trend break"); }
            }
        }
    }
    if let Some(q) = pos.take() {
        let exits = match q.half { Some((hi, hp)) => vec![(hi, hp, 0.5), (to, x.c[to], 0.5)], None => vec![] };
        let avg = if q.half.is_some() { 0.5 * q.half.unwrap().1 + 0.5 * x.c[to] } else { x.c[to] };
        let mut t = crate::intraday::day_trade(q.d, q.ei, q.ep, to, avg, "open at the end of the data", "stop", true);
        t.exits = exits;
        out.push(t);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    /// R4 #967 addendum (2): the four other cards over 5 % say their own share first.
    #[test]
    fn four_more_notes_start_with_the_order_share() {
        for (cards, id, start) in [(crate::books::lzlvr::catalogue(), "lzlvr_resume_trend", "56 in 100"), (crate::books::bdarv::catalogue(), "bdarv_box", "44 in 100"),
            (crate::books::stgdg::catalogue(), "stgdg_swing", "10 in 100"), (crate::books::singst::catalogue(), "singst_stopentry", "7 in 100")] {
            let d = cards.iter().find(|d| d.id == id).unwrap();
            assert!(d.notes.starts_with(start) && d.notes.contains("R4 #967"), "{id}: {}", d.notes);
        }
    }
    /// R4 #967 (1): the card says first that its trades depend on the unknown order of high and low.
    #[test]
    fn the_note_starts_with_the_order_warning() {
        assert!(super::catalogue()[0].notes.starts_with("More than half of this card's trades change if the day's high and low came in the other order"));
    }
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 360, (i / 28) % 12 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn the_break_of_the_previous_high_enters_and_the_gap_below_the_stop_exits_at_the_open() {
        let mut b: Vec<(f64, f64, f64, f64)> = (0..12).map(|_| (100.0, 101.0, 99.0, 100.0)).collect();
        b.push((100.5, 103.0, 100.0, 102.5));
        b.push((95.0, 96.0, 94.0, 95.0));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, b.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2, "{t:?}"); // the gap below the stop also passes the short trigger: a short at the open
        // entry 101 * 1.0002; break-even zone reached (stop = entry), the gap down fills at the open 95
        assert!(t[0].dir == 1.0 && (t[0].legs[0].px - 101.0202).abs() < 1e-9 && (t[0].exit_px - 95.0).abs() < 1e-9 && t[0].reason == "stop", "{t:?}");
    }
    /// R4 #893 (1): the profit-lock level and the 2 1/2 percent sale are the same price; the lock must not cancel the sale.
    /// R4 #896 (1): a gap through the stop and the opposite trigger stops and reverses at the open, whichever level lies first.
    #[test]
    fn a_gap_through_stop_and_opposite_trigger_reverses_at_the_open() {
        let mut b: Vec<(f64, f64, f64, f64)> = (0..12).map(|_| (100.0, 101.0, 99.0, 100.0)).collect();
        b.push((100.5, 101.5, 100.0, 101.2)); // long at 101.0202, stop moved to 99.75; the short trigger 99.98 lies before it
        b.push((99.0, 99.5, 98.5, 99.0));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, b.len() - 1, &Params::new()).unwrap();
        assert!(t.len() == 2 && t[0].exit_px == 99.0 && t[1].dir < 0.0 && t[1].legs[0].i == b.len() - 1 && t[1].legs[0].px == 99.0, "{t:?}");
    }
    #[test]
    fn the_half_is_sold_on_the_move_that_locks_the_profit() {
        let mut b: Vec<(f64, f64, f64, f64)> = (0..12).map(|_| (100.0, 101.0, 99.0, 100.0)).collect();
        b.push((100.5, 104.0, 100.0, 103.8));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, b.len() - 1, &Params::new()).unwrap();
        assert!(t[0].exits.len() == 2 && (t[0].exits[0].1 - 101.0202 * 1.025).abs() < 1e-9, "{t:?}");
        // through both levels on the opening gap: the sale fills at the open
        let mut b: Vec<(f64, f64, f64, f64)> = (0..12).map(|_| (100.0, 101.0, 99.0, 100.0)).collect();
        b.push((100.5, 101.5, 100.0, 101.2));
        b.push((105.0, 106.0, 104.5, 105.5));
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, b.len() - 1, &Params::new()).unwrap();
        assert!(t[0].exits.len() == 2 && (t[0].exits[0].1 - 105.0).abs() < 1e-9, "{t:?}");
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/lkmme_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for tr in run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap() { s += &format!("{ID}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
