//! Lane K1 (17 Dec 2026, D057643): Daniel J. O'Brien, "The Secrets of Floor Traders, Part 2", the Smallest Day in 8 Days, pdf pp.33-34.
//! Book id `obnr8`. When a full day's range is the smallest of the last 8 full days, the next day: a buy stop at that day's high and a sell stop at its low placed before the open, the first filled wins and the
//! unfilled opposite order is its protective stop; a gap open beyond a level skips the day. Held to the close. Independent reference: authors/titles-1030/K1w/k1_nr_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "obnr8";

const NOTE: &str = "[Declared readings] The book prints the rule and shows a chart with two marked occurrences (p.34), no statistics; nothing is shown as reported performance. Three counted unstated readings (R4 #404): (1) there is no printed profit or time exit, so the position is closed at the session's last bar; (2) a day whose open is beyond the prior day's high or low is skipped (the book waits and \"uses the other techniques\" on a gap); (3) a stop-out ends the day (the opposite order is the protective stop, never a reversal). Conventions (#404), not counted: the setup day's range is the daily high less low and must be strictly smaller than each of the other seven of the last eight full days (a full day has a minute in the last five before the close; holiday-shortened days are not counted, p.33); both orders sit at the exact levels, the first to trade fills (a minute opening through a level fills at its open); SPY minutes replace the S&P futures (labelled adaptation, R4 #476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "obrien_nr8", name: "O'Brien smallest day in 8 days: buy stop at the high and sell stop at the low of the narrowest day, the other order as the stop", group: "O'Brien Secrets of Floor Traders 2 · smallest day in 8",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"if today's range is the smallest day in the last 8 days, tomorrow's day may be explosive\"; holiday-shortened days are never counted (p.33)",
            "E|\"place orders to buy and sell the breakout of the last days' range before the open\" (p.33)",
            "X|\"Whichever order is not filled will act as your protective stop\" (p.33)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "obrien_nr8").then_some(("obrien_nr8", "O'Brien smallest day in 8", "The Secrets of Floor Traders, Part 2"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "obrien_nr8").then(|| vec![pd("n", "Smallest of the last n full days (8)", 8., 4., 20., 1.)])
}

#[derive(Clone, Debug)]
struct Pos { d: f64, ep: f64, stop: f64 }
#[derive(Clone)]
struct W { bl: f64, sl: f64, pos: Option<Pos>, out: Vec<(Pos, f64, bool)> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        for _ in 0..2 {
            if let Some(q) = s.pos.clone() {
                if let Some(px) = reach(&g, q.stop, q.d < 0.0) {
                    s.out.push((q.clone(), px, false));
                    s.pos = None;
                    ev.push(Ev { k: 1, px, up: q.d < 0.0 });
                }
                break;
            }
            if s.bl.is_nan() { break; }
            let (u, d) = (reach(&g, s.bl, true), reach(&g, s.sl, false));
            let (dir, px) = match (u, d) { (Some(p), _) => (1.0, p), (None, Some(p)) => (-1.0, p), _ => break };
            s.pos = Some(Pos { d: dir, ep: px, stop: if dir > 0.0 { s.sl } else { s.bl } });
            s.bl = f64::NAN;
            ev.push(Ev { k: 0, px, up: dir > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "obrien_nr8" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let n = super::jb624::getp(id, p, "n").round() as usize;
    let close = crate::intraday_ep::session_close(&x.r[0].ticker);
    let full = |j: usize| crate::intraday_w2b::day(x, j).is_some_and(|m| m.last().is_some_and(|b| b.m + 5 >= close));
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        // the last n full days ending at i-1, the day i-1 itself full
        if !full(i - 1) { continue; }
        let mut days = vec![i - 1];
        let mut j = i - 1;
        while days.len() < n && j > 0 { j -= 1; if full(j) { days.push(j); } }
        if days.len() < n { continue; }
        let rng = |j: usize| x.h[j] - x.l[j];
        if !days[1..].iter().all(|&j| rng(i - 1) < rng(j)) { continue; }
        let (hi, lo) = (x.h[i - 1], x.l[i - 1]);
        if m[0].o >= hi || m[0].o <= lo { continue; }
        let mut s = W { bl: hi, sl: lo, pos: None, out: vec![] };
        let mut prev = m[0].o;
        for b in v.iter() {
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            for o in s.out[n0..].iter_mut() { o.2 = amb; }
            prev = b.c;
        }
        for (q, px, a) in std::mem::take(&mut s.out) { let mut z = day_trade(q.d, i, q.ep, i, px, "protective stop", "stop", false); if a { z.reason.push_str(super::as51ts::AMB); } out.push(z); }
        if let Some(q) = s.pos.take() { out.push(day_trade(q.d, i, q.ep, i, m.last().unwrap().c, "close", "stop", false)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w() -> W { W { bl: 101.0, sl: 99.0, pos: None, out: vec![] } }
    #[test]
    fn buy_stop_fills_and_the_opposite_order_is_the_protective_stop() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 100.0, b: 101.5, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d > 0.0 && (q.ep - 101.0).abs() < 1e-9 && (q.stop - 99.0).abs() < 1e-9, "{q:?}");
        walk(&mut s, &[Seg { a: 101.5, b: 98.0, gap: false }]);
        assert!(s.pos.is_none() && (s.out[0].1 - 99.0).abs() < 1e-9 && s.out.len() == 1);
    }
    #[test]
    fn sell_stop_fills_first_when_price_falls() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 100.0, b: 98.0, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d < 0.0 && (q.ep - 99.0).abs() < 1e-9 && (q.stop - 101.0).abs() < 1e-9, "{q:?}");
    }
    /// K1_NR_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_nr_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_nr_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_nr_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_NR_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("obrien_nr8", ""), ("obrien_nr8", "n=6"), ("obrien_nr8", "n=10")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
