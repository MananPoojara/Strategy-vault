//! Lane K1 (16 Dec 2026, D055202): Pesavento & MacKay, "The Opening Price Principle" (Traders Press 2000), the .618 retracement from the open, PDF pp.84-87, 101-103.
//! Book id `opprice`. A day trade on 5-minute bars built from the vault's 1-minute files: after the first swing away from the open, a limit at the .618 retracement,
//! stop just beyond the open, half off at one risk unit with the stop of the rest at the entry, the rest out at the close.
//! Independent reference: authors/titles-1030/K1w/k1_opprice_ref.py (written from the pages, not from this file).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "opprice";
pub const INTRA: &[&str] = &["opprice_618"];

const NOTE: &str = "[Declared readings] The book prints worked examples (AMZN p.84, YHOO p.102) and no results table; nothing is shown as reported performance. Four counted choices: (1) bar interval: 5 minutes (the book uses 2, 4 and 5 minute bars); (2) the first swing: the first 5-minute bar whose high (low, for a down swing) is lower (higher) than the previous bar's, with no bar after the first trading through the open and a swing at least 0.1% of the open (the book gives no minimum), the swing extreme being the highest high (lowest low) so far; (3) the stop sits 10% of the swing beyond the open (the book: \"a reasonable amount, relative to the volatility\"); (4) one trade a day. Plus engine conventions (#404), not counted: the .618 limit works from the bar after the swing is confirmed and is void if price trades at the open first, or from the last 30 minutes of the session (p.77); the exit is the authors' option 3 (p.101-103): half off at profit equal to the risk, the stop on the rest at the entry, the rest closed at the session's last bar; SPY / NIFTY FUT1 minutes replace the stocks and the S&P future (labelled adaptation, R4 #472/#476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "opprice_618", name: "Opening Price Principle: buy (sell) the .618 retracement of the first swing away from the open, stop beyond the open, half off at 1R", group: "Pesavento & MacKay The Opening Price Principle · .618 retracement",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|the first swing away from the day's opening price (AMZN opened 62 1/4 and strengthened to 64 3/4, PDF p.84); the pattern fails if price trades back through the open",
            "E|\"Going long at the (.618) retracement\" of the move from the open to the swing extreme (short: the mirror); no new day trade in the last half hour (p.77)",
            "X|stop just beyond the opening price; \"as soon as a position makes profits equal to the amount of risk we originally took, we sell one-half of our position\", stop on the rest to break even, exit on the close (pp.101-103)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "opprice_618").then_some(("opprice_618", "Opening Price Principle .618 retracement", "The Opening Price Principle"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "opprice_618").then(|| vec![pd("min_swing", "Smallest first swing, % of the open (0.1) [labelled]", 0.1, 0.02, 1., 0.02),
        pd("stop_buf", "Stop beyond the open, % of the swing (10) [labelled]", 10., 0., 50., 5.),
        pd("bar_min", "Bar length, minutes (5)", 5., 2., 15., 1.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ei: usize, ep: f64, stop: f64, tgt: f64, half: bool, off: f64, amb: bool, why: &'static str }
#[derive(Clone)]
struct W { lv: f64, d: f64, o: f64, stop: f64, pos: Option<Pos>, ex: Vec<(f64, f64)>, res: Option<Pos> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg], i: usize) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(mut q) = s.pos {
                let d = q.d;
                if let Some(px) = reach(&g, q.stop, d < 0.0) {
                    s.ex.push((px, 1.0 - q.off));
                    q.why = if q.half { "1R+stop" } else { "stop" };
                    s.res = Some(q);
                    s.pos = None;
                    ev.push(Ev { k: 1, px, up: d < 0.0 });
                    g = Seg { a: px, b: g.b, gap: false };
                    continue;
                }
                if !q.half {
                    if let Some(px) = reach(&g, q.tgt, d > 0.0) {
                        s.ex.push((px, 0.5));
                        q.half = true; q.off = 0.5; q.stop = q.ep;
                        s.pos = Some(q);
                        ev.push(Ev { k: 2, px, up: d > 0.0 });
                        g = Seg { a: px, b: g.b, gap: false };
                        continue;
                    }
                }
                break;
            }
            if !s.lv.is_finite() { break; }
            let d = s.d;
            let pc = reach(&g, s.o, d < 0.0);
            let fill = reach(&g, s.lv, d < 0.0);
            let Some(px) = fill.filter(|_| !(g.gap && pc.is_some())) else {
                if let Some(pc) = pc { s.lv = f64::NAN; ev.push(Ev { k: 3, px: pc, up: d < 0.0 }); }
                break;
            };
            let tgt = if d > 0.0 { px + (px - s.stop) } else { px - (s.stop - px) };
            s.pos = Some(Pos { d, ei: i, ep: px, stop: s.stop, tgt, half: false, off: 0.0, amb: false, why: "" });
            s.lv = f64::NAN;
            ev.push(Ev { k: 0, px, up: d < 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

fn trade(q: Pos, i: usize, ex: &[(f64, f64)], why: &str, amb: bool) -> Trade {
    let w: f64 = ex.iter().map(|e| e.1).sum();
    let px = ex.iter().map(|e| e.0 * e.1).sum::<f64>() / w;
    let mut z = day_trade(q.d, q.ei, q.ep, i, px, why, "limit", false);
    if ex.len() > 1 { z.exits = ex.iter().map(|e| (i, e.0, e.1)).collect(); }
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "opprice_618" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (min_swing, stop_buf, n) = (g("min_swing"), g("stop_buf"), g("bar_min").round() as u16);
    let mut out = vec![];
    for i in from..=to {
        let Some((_, close, m, v)) = crate::intraday_ep::day_bars(x, i, n) else { continue };
        let o = m[0].o;
        let mut s = W { lv: f64::NAN, d: 0.0, o, stop: f64::NAN, pos: None, ex: vec![], res: None };
        let (mut prev, mut done, mut side) = (o, false, 0i8);
        let (mut hh, mut ll, mut lo1, mut hi1) = (f64::MIN, f64::MAX, f64::MAX, f64::MIN);
        for (k, b) in v.iter().enumerate() {
            if s.lv.is_finite() && b.s + 30 >= close { s.lv = f64::NAN; }
            let empty = W { lv: f64::NAN, d: 0.0, o, stop: f64::NAN, pos: None, ex: vec![], res: None };
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, std::mem::replace(&mut s, empty), &|st: &mut W, sg: &[Seg]| walk(st, sg, i));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } }
            if s.pos.is_none() { if let Some(q) = s.res.take() { let ex = std::mem::take(&mut s.ex); out.push(trade(q, i, &ex, q.why, amb || q.amb)); done = true; } }
            prev = b.c;
            if k > 0 && side == 0 && !done && !s.lv.is_finite() && s.pos.is_none() {
                let (ph, pl) = (hh, ll);
                if lo1 > o && b.l > o && ph - o >= min_swing / 100.0 * o && b.h < v[k - 1].h {
                    side = 1; s.d = 1.0; s.lv = ph - 0.618 * (ph - o); s.stop = o - stop_buf / 100.0 * (ph - o);
                } else if hi1 < o && b.h < o && o - pl >= min_swing / 100.0 * o && b.l > v[k - 1].l {
                    side = -1; s.d = -1.0; s.lv = pl + 0.618 * (o - pl); s.stop = o + stop_buf / 100.0 * (o - pl);
                }
            }
            hh = hh.max(b.h); ll = ll.min(b.l);
            if k >= 1 { lo1 = lo1.min(b.l); hi1 = hi1.max(b.h); }
            if side != 0 && !s.lv.is_finite() && s.pos.is_none() && !done { done = true; }
            if k + 1 == v.len() { if let Some(q) = s.pos.take() { s.ex.push((b.c, 1.0 - q.off)); let ex = std::mem::take(&mut s.ex); out.push(trade(q, i, &ex, if q.half { "1R+close" } else { "square-off" }, q.amb)); } }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    type B = (f64, f64, f64, f64);

    /// One SPY day (2020-01-08) plus a prior row, whose minutes are the given bars, one per minute from 09:30.
    fn ctx(bars: &[B]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str| Row { ticker: "SPY".into(), date: d.into(), open: 100.0, high: 101.0, low: 99.0, close: 100.0, volume: None };
        let day = "2020-01-08";
        let rows: &'static [Row] = Box::leak(vec![mk("2020-01-07"), mk(day)].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("brooks{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let mut body = String::from(head);
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{},{}\n", head.len(), body.len() - head.len())).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    /// Bar k of five identical-shaped minutes: `bar(o, h, l, c)` = one minute (o,h,l,c) then four flat minutes at c.
    fn bar(o: f64, h: f64, l: f64, c: f64) -> Vec<B> { let mut v = vec![(o, h, l, c)]; v.extend((0..4).map(|_| (c, c, c, c))); v }
    fn day(bars: &[Vec<B>]) -> Vec<B> { bars.iter().flatten().copied().collect() }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }
    fn go(v: &[B], kv: &[(&str, f64)]) -> Vec<Trade> { let (x, _r) = ctx(v); let p: Params = kv.iter().map(|&(k, v)| (k.to_string(), v)).collect(); run("opprice_618", &x, 1, 1, &p).unwrap() }

    /// O = 100. Bar 0 reaches 102 (B); bar 1 makes a lower high (101.5) and stays above O: the swing is confirmed at its close.
    /// Limit = 102 - 0.618 x 2 = 100.764, stop = 100 - 0.1 x 2 = 99.8, R = 0.964, half off at 101.728; the next bar fills, runs to 101.8, then the close ends the rest.
    #[test]
    fn long_retracement_half_off_and_close() {
        let v = day(&[bar(100.0, 102.0, 100.0, 101.8), bar(101.8, 101.5, 101.4, 101.4), bar(101.4, 101.4, 100.7, 101.0), bar(101.0, 101.8, 101.0, 101.7), bar(101.7, 101.7, 101.7, 101.7)]);
        let t = go(&v, &[]);
        assert_eq!(t.len(), 1, "{t:?}");
        let z = &t[0];
        assert!((z.legs[0].px - 100.764).abs() < 1e-9 && z.reason == "1R+close", "{z:?}");
        assert_eq!(z.exits.len(), 2);
        assert!((z.exits[0].1 - 101.728).abs() < 1e-9 && (z.exits[1].1 - 101.7).abs() < 1e-9, "{z:?}");
    }
    /// The fill, then a fall to the stop (99.8): the whole position is stopped, one trade.
    #[test]
    fn stop_beyond_the_open() {
        let v = day(&[bar(100.0, 102.0, 100.0, 101.8), bar(101.8, 101.5, 101.4, 101.4), bar(101.4, 101.4, 99.5, 100.0)]);
        let t = go(&v, &[]);
        assert_eq!(t.len(), 1, "{t:?}");
        is(&t[0], 1.0, 100.764, 99.8, "stop");
    }
    /// A bar that trades below the open voids the long (the pattern fails): no trade.
    #[test]
    fn trade_below_the_open_voids_the_pattern() {
        let v = day(&[bar(100.0, 102.0, 100.0, 101.8), bar(101.8, 101.5, 99.5, 100.0), bar(100.0, 100.5, 100.0, 100.2)]);
        assert!(go(&v, &[]).is_empty());
    }

    /// K1_OP_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_opprice_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_opprice_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_opprice_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_OP_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("opprice_618", ""), ("opprice_618", "min_swing=0.3"), ("opprice_618", "stop_buf=25")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
