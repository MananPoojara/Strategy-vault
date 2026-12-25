//! Lane K4 (17 Dec 2026, D044673; lead order 02:16): the 21st Century Eminis course handouts that sit in the product folder of "How Investors Can Make US$500 to US$1000 a Day
//! Trading Forex and E-minis" (2009): `Power point signals.pdf` p.1 (the Power Points) and `Power Fade trades.pdf` pp.1, 7-9 (the Purple Power Fade). Book id `pfade`. HELD: five counted
//! labelled choices (R4 #339); the code and the independent reference (authors/catalog-1214/k4/pfade_ref.py) are kept, no result is published and the card is not admitted to the minute routing.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{bar_segs, ts_high_first, Seg};

pub const BOOK: &str = "pfade";
const ID: &str = "pfade_purple_power_fade";

const NOTE: &str = "[HELD: 5 counted labelled choices (R4 #339, #403) + declared adaptation (R4 #340)] The handouts print. Power Points (Power point signals.pdf p.1, ES): 'Once the market opens at 9.30am New York time the Power points start ... Once the market opens and moves 3 1/2pts from the highest or lowest candle in the opposite direction this marks the first Power point. All the next Power points are reached the same way going from the lowest or highest candle after the Power point has been hit and the market moving up or down 3 1/2pts. Once any power point is hit and price continues against the power point (all power points are reversal points) the measurement of the 3 1/2pts starts from the power point tip or if the price bounces and gives one opposite Candle ... and then goes against the power point then this is where the 3 1/2pts starts from. If the price comes within 3/4pt of the next Power point and turns around and goes back 2pts the other way, this Power point resets its self and starts at the 2pt pullback area'. Purple Power Fade (Power Fade trades.pdf pp.7-8, 1): 'The purple fade is created by the market hitting 4 or more power points in one direction (4 upper power points or 4 lower power points) without hitting an opposite power point. Once this occurs the opposite power point become the purple fade ... Use a BUY STOP for trades on the LONG side; Use a SELL STOP for trades on the SHORT side. Entry price is 2 ticks before the tip of the power point. Stop Loss = 6 ticks; Profit target = 8-12 ticks' and 'Stay out of lunch time trades (12pm till 1pm chart time)'. Counted choices: (1) the Power Point engine written as: both extremes tracked from the session open, the upper level is the lowest price since the last Power Point (its tip at first) + 3.5, the lower level the highest price since it - 3.5, a hit re-bases both trackers at the tip, the 3/4-point near miss followed by a 2-point pullback moves the tracker to the pullback; (2) the order of events inside a minute (open, the extreme nearer the open first, the other, close; levels hit one after the other along that path; a gap fills an order at the open); (3) the target taken as 10 ticks, the middle of 8-12; (4) a fill at any minute outside 12:00-13:00 (the handout's 'chart time' is read as the exchange clock of the minute file, Eastern for SPY) up to the last one, an open trade is closed at the last minute close, one entry per streak of Power Points; (5) the discretionary checklist (daily-chart trend, volume and volatility, moderators) dropped. Adaptation (R4 #340): ES points become SPY dollars at 1/10 (3.5 pts = 0.35, 1 tick = 0.25 pt = 0.025). Not coded: the Regular Power Fade (which Power Point is faded is chosen by a checklist) and the First Power Fade of the Day (taken only on days the course moderator calls).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Purple Power Fade: after 4 or more same-side 3.5-point Power Points, a stop order 2 ticks before the opposite Power Point, 6-tick stop, 10-tick target", group: "21st Century Eminis · Power Fade",
        session: 0, dir: "Both", status: Status::NotTestable("Withheld (R4 #339 / #403): five counted labelled choices (the Power Point engine reading, the minute path, the target inside 8-12 ticks, the end-of-day rule, the dropped checklist); the code and the independent reference are kept, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Power Points: 3 1/2 pts from the highest or lowest candle; after a hit the measurement starts from the tip; a miss by 3/4 pt followed by a 2 pt pullback resets from the pullback (Power point signals p.1)",
            "E|\"hitting 4 or more power points in one direction ... Once this occurs the opposite power point become the purple fade\"; BUY STOP / SELL STOP \"2 ticks before the tip of the power point\" (Power Fade trades pp.7-8)",
            "X|\"Stop Loss = 6 ticks; Profit target = 8-12 ticks\"; no trades 12pm till 1pm chart time (pp.7-8)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Purple Power Fade", "21st Century Eminis")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("pts", "Power Point distance in ES points (printed 3.5)", 3.5, 1., 10., 0.5), pd("n", "Same-side Power Points needed (printed 4)", 4., 2., 8., 1.),
        pd("stop", "Stop in ticks (printed 6)", 6., 2., 20., 1.), pd("tgt", "Target in ticks (printed 8-12)", 10., 4., 20., 1.)])
}

const SCALE: f64 = 0.1; // ES points -> SPY dollars (R4 #340)
const TICK: f64 = 0.25 * SCALE;

struct St { hi: f64, lo: f64, last: i8, cnt: u32, near_up: Option<f64>, near_dn: Option<f64>, armed: bool, pos: Option<(f64, f64, f64, f64)> }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (w, need, stop, tgt) = (g("pts") * SCALE, g("n").round() as u32, g("stop") * TICK, g("tgt") * TICK);
    let (near, pull, off) = (0.75 * SCALE, 2.0 * SCALE, 2.0 * TICK);
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let day: Vec<Bar1> = m.iter().filter(|z| z.m >= open).copied().collect();
        if day.is_empty() { continue; }
        let mut s = St { hi: day[0].o, lo: day[0].o, last: 0, cnt: 0, near_up: None, near_dn: None, armed: false, pos: None };
        let mut prev = day[0].o;
        let mut entered: Option<usize> = None;
        for z in &day {
            let lunch = (720..780).contains(&z.m);
            let hf = ts_high_first(z.o, z.h, z.l);
            let mut segs = vec![];
            if z.o != prev { segs.push(Seg { a: prev, b: z.o, gap: true }); }
            segs.extend(bar_segs(z.o, z.h, z.l, z.c, hf));
            for sg in segs {
                let mut a = sg.a;
                let b = sg.b;
                loop {
                    let seg = Seg { a, b, gap: sg.gap };
                    if a == b { break; }
                    let up = b > a;
                    let (up_pp, dn_pp) = (s.lo + w, s.hi - w);
                    // candidate events: (level, kind); kinds 0 stop, 1 target, 2 entry, 3 power point, 4 near, 5 pullback reset
                    let mut cand: Vec<(f64, u8)> = vec![];
                    if let Some((d, _, st, tg)) = s.pos { if d < 0.0 && up { cand.push((st, 0)); } if d > 0.0 && !up { cand.push((st, 0)); } if d < 0.0 && !up { cand.push((tg, 1)); } if d > 0.0 && up { cand.push((tg, 1)); } }
                    let live = s.pos.is_none() && s.armed && s.cnt >= need && !lunch;
                    if live && s.last == 1 && !up { cand.push((dn_pp + off, 2)); }
                    if live && s.last == -1 && up { cand.push((up_pp - off, 2)); }
                    cand.push((if up { up_pp } else { dn_pp }, 3));
                    if up && s.near_up.is_none() { cand.push((up_pp - near, 4)); }
                    if !up && s.near_dn.is_none() { cand.push((dn_pp + near, 4)); }
                    if !up { if let Some(pk) = s.near_up { cand.push((pk - pull, 5)); } }
                    if up { if let Some(tr) = s.near_dn { cand.push((tr + pull, 5)); } }
                    let mut best: Option<(f64, u8)> = None;
                    for &(lv, k) in &cand {
                        if !seg.inside(lv) { continue; }
                        if best.map_or(true, |(bl, _)| (lv - a).abs() < (bl - a).abs()) { best = Some((lv, k)); }
                    }
                    let Some((lv, k)) = best else { break };
                    let px = if sg.gap && k <= 2 { b } else { lv };
                    s.hi = s.hi.max(lv); s.lo = s.lo.min(lv);
                    match k {
                        0 | 1 => { let (d, ep, _, _) = s.pos.take().unwrap(); out.push(day_trade(d, entered.unwrap(), ep, i, px, if k == 0 { "stop" } else { "target" }, "close", false)); }
                        2 => { let d = if up { 1.0 } else { -1.0 }; s.pos = Some((d, px, px - d * stop, px + d * tgt)); s.armed = false; entered = Some(i); }
                        3 => {
                            let dir: i8 = if up { 1 } else { -1 };
                            s.cnt = if s.last == dir { s.cnt + 1 } else { 1 };
                            s.last = dir; s.hi = lv; s.lo = lv; s.near_up = None; s.near_dn = None; s.armed = s.cnt >= need;
                        }
                        4 => { if up { s.near_up = Some(lv); } else { s.near_dn = Some(lv); } }
                        _ => { if up { s.hi = lv; s.near_dn = None; } else { s.lo = lv; s.near_up = None; } }
                    }
                    a = sg.restart(lv);
                }
                s.hi = s.hi.max(b); s.lo = s.lo.min(b);
                if let Some(pk) = s.near_up { s.near_up = Some(pk.max(b)); }
                if let Some(tr) = s.near_dn { s.near_dn = Some(tr.min(b)); }
            }
            prev = z.c;
        }
        if let Some((d, ep, _, _)) = s.pos.take() { out.push(day_trade(d, i, ep, i, day[day.len() - 1].c, "square-off", "close", false)); }
    }
    Some(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;

    /// One SPY day (2020-01-08) whose minutes are given (open, high, low, close), one per minute from 09:30, plus one earlier row.
    fn ctx(bars: &[(f64, f64, f64, f64)]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str, h: f64, l: f64| Row { ticker: "SPY".into(), date: d.into(), open: l, high: h, low: l, close: l, volume: None };
        let day = "2020-01-08";
        let rows: &'static [Row] = Box::leak(vec![mk("2020-01-07", 104.0, 102.0),
            mk(day, bars.iter().map(|b| b.1).fold(f64::MIN, f64::max), bars.iter().map(|b| b.2).fold(f64::MAX, f64::min))].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("pfade{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        let start = "Date,Time,Open,High,Low,Close\n".len();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{start},{}\n", body.len() - start)).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }
    type B = (f64, f64, f64, f64);
    fn climb(closes: &[f64]) -> Vec<B> { let mut v = vec![(100.0, 100.0, 100.0, 100.0)]; let mut p: f64 = 100.0; for &c in closes { v.push((p, p.max(c), p.min(c), c)); p = c; } v }
    #[test]
    fn the_card_is_held_and_runs_only_by_its_own_id() {
        assert!(matches!(catalogue()[0].status, Status::NotTestable(_)));
        let (x, _r) = ctx(&climb(&[100.1]));
        assert!(run("other", &x, 0, 1, &Params::new()).is_none());
    }
    /// Four upper Power Points (100.35, 100.70, 101.05, 101.40), the high 101.6, then the sell stop at 101.6 - 0.35 + 0.05 = 101.30 fills on the way down; the lower Power Point 101.25 is passed; target 10 ticks = 0.25 below.
    #[test]
    fn four_upper_power_points_then_the_opposite_one_is_faded_with_a_sell_stop() {
        let mut c: Vec<f64> = (1..=16).map(|k| 100.0 + 0.1 * k as f64).collect(); c.push(101.0);
        let (x, _r) = ctx(&climb(&c));
        let t = run(ID, &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], -1.0, 101.30, 101.05, "target");
    }
    #[test]
    fn three_power_points_are_not_a_purple_fade() {
        let mut c: Vec<f64> = (1..=11).map(|k| 100.0 + 0.1 * k as f64).collect(); c.push(100.5);
        let (x, _r) = ctx(&climb(&c));
        assert!(run(ID, &x, 0, 1, &Params::new()).unwrap().is_empty());
    }
    /// K4_PFADE_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k4_pfade_dump -- --ignored; then authors/catalog-1214/k4/cmp_pfade.py.
    #[test]
    #[ignore]
    fn k4_pfade_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_PFADE_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [(ID, ""), (ID, "tgt=8"), (ID, "n=3")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
