//! Joe Ross, "Andy's E-mini Bar: Day Trading on the Mini S&P 40 Minutes" (Trading Educators, 2005; research share Trading Courses,
//! Seminars,Videos/Joe Ross - Andy's EMini Bar - 40 Min System/jross40min.pdf, 'Trading Rules' and the worked examples). Book id `jross40`.
//! Two 40-minute 'trigger bars' at the start of the day; limit orders at the bar's low (buy) and high (sell) for the next 40 minutes;
//! target 8 ticks inside the opposite extreme, stop 20 ticks from the entry, time stop. Real 1-minute bars. Lane K4 (24 Nov 2026, R4 #397).
//! Independent pandas reference: authors/code-1123/ref/jross40_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{fill_px, touched, Bar1, Level};

pub const BOOK: &str = "jross40";
const REF: f64 = 1460.0; // 1 S&P point = 1/1460 of the trigger bar's close (the one scaling rule, as utz)
const BAR: u16 = 40;
const TIME_STOP: u16 = 220; // minutes after the session open (12:10 pm CT after the 8:30 am CT open)

const NOTE: &str = "[Declared readings] Joe Ross, Andy's E-mini Bar 40 Minutes (2005), Trading Rules and Examples. Trigger Bar #1 = the first 40 minutes of the session, Trigger Bar #2 = the next 40 minutes. After a bar closes, if its high - low is at least 10 ticks (2.5 S&P points), a buy limit at its low and a sell limit at its high are live for the next 40 minutes (bar 1: until the end of bar 2; bar 2: until 80 minutes later); the first filled cancels the other. Exit: long = sell limit 8 ticks below the trigger bar's high, stop 20 ticks below the entry (short = buy limit 8 ticks above its low, stop 20 ticks above); the target and stop cancel each other; no position is carried past the time stop. No pyramiding: a same-direction fill from bar 2 while in the trade is ignored; an opposite fill from bar 2 reverses, also after an ignored same-direction touch (an ignored touch is not a fill and cancels nothing; the book does not say whether the ignored side may fill later once the first trade has ended: here it stays used up for the day) (checked on the printed example: bar 1 low 1217.25 / high 1220.00 -> short 1220.00, target 1217.25 + 8 ticks = 1219.25, stop 1225.00). Five labelled readings (the fifth: the ignored side stays used up, above): (1) the bars are measured from the session open (the book's 8:10 bar start is 20 minutes before the 8:30 CT cash open; the NSE and US files have no pre-open minutes); (2) the time stop is 220 minutes after the session open (12:10 pm CT) and exits at that minute's open; (3) one scaling rule, 1 S&P point = 1/1460 of the trigger bar's close (10 ticks, 8 ticks and 20 ticks are 2.5, 2.0 and 5.0 points); (4) a minute that touches two live levels uses the level nearer its open, and exits are tested from the minute after the entry minute (from the entry minute itself when the order filled at its open, a gap: that same-minute target or stop is our reading, not the book's printed procedure).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "jross40_bars", name: "Andy's E-mini Bar: two 40-minute trigger bars, limit entries at the bar extreme, 8-tick target, 20-tick stop", group: "Joe Ross · Andy's E-mini Bar 40 Minutes", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"We use a 40-minute chart ... Trigger Bar #1 is the bar from 8:10 am till 8:50 am ... Trigger Bar #2 is the bar from 8:50 am till 9:30 am\"; the bar's high - low \"has to be at least 10 ticks\" (Trading Rules)",
            "E|\"Long Signal: Buy at the low of the Trigger Bar using a Limit Order - wait until the Trigger Bar is finished ... Short Signal: Sell at the high ... If your buy order gets filled cancel your sell order\"; no entries after the next bar (9:30 am for bar 1, 10:10 am for bar 2)",
            "X|Long: \"Place a sell limit order 8 ticks below the high of the Trigger Bar ... a sell stop market order 20 ticks below your entry\" (short mirrored); \"Time Stop ... If not filled by 12:10 pm U.S. Central Time, exit the trade via a market order\"",
            "A|\"NO PYRAMIDING! As long as you are long on Trigger Bar #1 you don't go long on Trigger Bar #2 ... Allow entries on Trigger Bar #2 to reverse your open position!\""],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != "jross40_bars" { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("minrange", "Minimum trigger bar range in S&P points at the 1460 reference (printed: 10 ticks = 2.5)", 2.5, 0.5, 6., 0.25),
              p("target", "Target distance inside the opposite extreme, S&P points (printed: 8 ticks = 2)", 2., 0.5, 6., 0.25),
              p("stop", "Stop distance from the entry, S&P points (printed: 20 ticks = 5)", 5., 1., 12., 0.25)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "jross40_bars").then_some(("jross40_bars", "Andy's E-mini Bar 40 Minutes", "two 40-minute trigger bars, 8-tick target, 20-tick stop"))
}

struct Pos { dir: f64, entry: f64, target: f64, stop: f64, from: usize, at: crate::intraday::At }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "jross40_bars" { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (mr, tg, sp) = (g("minrange", 2.5), g("target", 2.), g("stop", 5.));
    use crate::intraday_ep::Fill;
    let mut out = Vec::new();
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        if b.is_empty() { continue; }
        let m0 = crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date); // grid and time stop from the session open (R4 #662)
        let bar = |k: u16| -> Vec<Bar1> { b.iter().copied().filter(|z| z.m >= m0 + k * BAR && z.m < m0 + (k + 1) * BAR).collect() };
        // per trigger bar: (live from, live until, long level, short level, target for long, target for short, scale)
        let mut orders: Vec<(u16, u16, f64, f64, f64, f64, f64)> = vec![];
        for k in 0..2u16 {
            let z = bar(k);
            if z.is_empty() || b.last().map_or(0, |l| l.m) + 1 < m0 + (k + 1) * BAR { continue; }
            let hi = z.iter().map(|q| q.h).fold(f64::MIN, f64::max);
            let lo = z.iter().map(|q| q.l).fold(f64::MAX, f64::min);
            let sc = z[z.len() - 1].c / REF;
            if hi - lo < mr * sc { continue; }
            orders.push((m0 + (k + 1) * BAR, m0 + (k + 2) * BAR, lo, hi, hi - tg * sc, lo + tg * sc, sc));
        }
        let mut pos: Option<Pos> = None;
        let mut done = vec![[false; 2]; orders.len()]; // per side; a fill cancels both
        let push = |out: &mut Vec<Trade>, q: &Pos, px: f64, why: &str, xat: crate::intraday::At| out.push(crate::intraday::filled(&x.r[j].ticker, Trade { dir: q.dir, legs: vec![Leg { i: j, px: q.entry, w: 1.0 }], exit_i: j, exit_px: px, reason: why.into(), entry_kind: "limit", signal_i: j, open: false, exits: vec![] }, q.at, xat)); // R4 #725
        for (ix, m) in b.iter().enumerate() {
            if m.m < m0 + BAR { continue; }
            if m.m >= m0 + TIME_STOP { if let Some(q) = pos.take() { push(&mut out, &q, m.o, "time stop", (m.m, Fill::Open)); } break; }
            // candidate levels this minute: (kind 0 entry long, 1 entry short, 2 target, 3 stop, level, up, order index)
            let mut cand: Vec<(u8, f64, bool, usize)> = vec![];
            for (oi, o) in orders.iter().enumerate() {
                if m.m >= o.0 && m.m < o.1 {
                    if !done[oi][0] { cand.push((0, o.2, false, oi)); }
                    if !done[oi][1] { cand.push((1, o.3, true, oi)); }
                }
            }
            if let Some(q) = &pos {
                if q.from < ix { cand.push((2, q.target, q.dir > 0., 0)); cand.push((3, q.stop, q.dir < 0., 0)); }
            }
            let mut hit: Vec<&(u8, f64, bool, usize)> = cand.iter().filter(|c| touched(m, Level { up: c.2, px: c.1 })).collect();
            if hit.is_empty() { continue; }
            hit.sort_by(|a, c| (a.1 - m.o).abs().total_cmp(&(c.1 - m.o).abs()));
            // R4 #897/#902: a same-direction order uses up its own side only and the next nearest level of the same minute is still tested
            for &c in hit {
            if c.0 < 2 && done[c.3][c.0 as usize] { continue; }
            let fp = fill_px(m, Level { up: c.2, px: c.1 });
            match c.0 {
                2 | 3 => { if let Some(q) = pos.take() { push(&mut out, &q, fp, if c.0 == 2 { "target" } else { "stop" }, (m.m, Fill::level(m, fp))); } }
                _ => {
                    let dir = if c.0 == 0 { 1.0 } else { -1.0 };
                    if pos.as_ref().is_some_and(|q| q.dir == dir) { done[c.3][c.0 as usize] = true; continue; } // no pyramiding; an ignored touch is not a fill, the opposite order stays
                    if let Some(q) = pos.take() { push(&mut out, &q, fp, "reversed", (m.m, Fill::level(m, fp))); }
                    done[c.3] = [true; 2];
                    let o = orders[c.3];
                    let (target, stop) = if dir > 0. { (o.4, fp - sp * o.6) } else { (o.5, fp + sp * o.6) };
                    pos = Some(Pos { dir, entry: fp, target, stop, from: ix, at: (m.m, Fill::level(m, fp)) });
                    // R4 #914: filled at the minute's open (a gap): target and stop are live in this minute, the level nearer the open first
                    if fp == m.o {
                        let out_at = [(target, dir > 0., "target"), (stop, dir < 0., "stop")].into_iter()
                            .filter(|e| touched(m, Level { up: e.1, px: e.0 })).min_by(|a, b| (a.0 - m.o).abs().total_cmp(&(b.0 - m.o).abs()));
                        if let Some((lv, up, why)) = out_at { let xp = fill_px(m, Level { up, px: lv }); if let Some(q) = pos.take() { push(&mut out, &q, xp, why, (m.m, Fill::level(m, xp))); } }
                    }
                }
            }
            break; // one order event a minute
            }
        }
        if let Some(q) = pos.take() { let lc = b[b.len() - 1].c; push(&mut out, &q, lc, "day end", (b[b.len() - 1].m, Fill::Close)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use crate::books::jbcdt::k55_tests::{line, minutes, row};
    use crate::connors::{Ctx, Params};

    /// R4 #914: the buy limit 1460 fills at the 10:10 open 1453 (a gap), so the stop 1448 is live in that minute.
    #[test]
    fn gap_entry_stops_in_its_own_minute() {
        let r = vec![row("2020-01-02", 1460., 1470., 1440., 1445.)];
        let mut x = Ctx::new(&r, &r, &[]);
        let d: Vec<String> = vec![line(570, 1460., 1470., 1460., 1460.), line(610, 1453., 1454., 1440., 1445.)];
        x.minutes = Some(minutes("jr40c", &[("2020-01-02", d)]));
        let t = super::run("jross40_bars", &x, 0, 0, &Params::new()).unwrap();
        let v: Vec<(f64, f64, f64, &str)> = t.iter().map(|z| (z.dir, z.legs[0].px, z.exit_px, z.reason.as_str())).collect();
        assert_eq!(v, vec![(1.0, 1453.0, 1448.0, "stop")]);
    }

    /// R4 #897: at 10:50 the second bar's buy level (1456) is nearer the open than the stop (1455): it is used up and the stop still fills.
    #[test]
    fn ignored_order_does_not_skip_the_stop() {
        let r = vec![row("2020-01-02", 1460., 1470., 1454., 1454.)];
        let mut x = Ctx::new(&r, &r, &[]);
        let mut d: Vec<String> = vec![line(570, 1460., 1470., 1460., 1460.)]; // bar 1: 1460-1470
        d.push(line(610, 1462., 1462., 1460., 1461.)); // long at 1460, target 1468, stop 1455
        d.push(line(615, 1461., 1464., 1456., 1460.)); // bar 2: 1456-1464
        d.push(line(650, 1457., 1457., 1454., 1454.));
        x.minutes = Some(minutes("jr40", &[("2020-01-02", d)]));
        let t = super::run("jross40_bars", &x, 0, 0, &Params::new()).unwrap();
        let v: Vec<(f64, f64, f64, &str)> = t.iter().map(|z| (z.dir, z.legs[0].px, z.exit_px, z.reason.as_str())).collect();
        assert_eq!(v, vec![(1.0, 1460.0, 1455.0, "stop")]);
    }

    /// R4 #902 (the shape of K6's SPY 2000-02-15): the ignored bar-2 buy does not cancel the bar-2 sell, which reverses; the ignored buy stays used up.
    #[test]
    fn ignored_order_keeps_the_opposite_one() {
        let r = vec![row("2020-01-02", 1460., 1470., 1454., 1461.)];
        let mut x = Ctx::new(&r, &r, &[]);
        let mut d: Vec<String> = vec![line(570, 1460., 1470., 1460., 1460.)];
        d.push(line(610, 1462., 1462., 1460., 1461.)); // long at 1460, target 1468, stop 1455
        d.push(line(615, 1461., 1464., 1456., 1460.)); // bar 2: 1456-1464
        d.push(line(650, 1457., 1457., 1456., 1457.)); // same-direction touch: ignored
        d.push(line(655, 1458., 1464., 1458., 1463.)); // bar-2 sell: reverses at 1464
        d.push(line(660, 1457., 1457., 1456., 1456.)); // 1456 again: the ignored buy does not come back
        x.minutes = Some(minutes("jr40b", &[("2020-01-02", d)]));
        let t = super::run("jross40_bars", &x, 0, 0, &Params::new()).unwrap();
        let v: Vec<(f64, f64, &str)> = t.iter().map(|z| (z.dir, z.legs[0].px, z.reason.as_str())).collect();
        assert_eq!(v[0], (1.0, 1460.0, "reversed"));
        assert_eq!((v.len(), v[1].0, v[1].1), (2, -1.0, 1464.0));
    }
}
