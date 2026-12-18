//! Lane K1 (17 Dec 2026, D042498): Martin Cole, "Trading for a Bright Future", BF Scenario One "fixed system method", pdf pp.97-101, 111-112, 115.
//! Book id `mcole`. Set-up day = an inside day (all of its price action inside the previous day's range); the next day is the Bright Futures day: buy and sell lines 15 DAX points
//! either side of the set-up bar's mid price (a 30-point range), buy or sell as the market passes through either boundary, stop at the other boundary, hold to 90 points.
//! The DAX points are scaled to SPY by price (points x open / 4500). Independent reference: authors/titles-1030/K1w/k1_bf_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "mcole";
pub const INTRA: &[&str] = &["mcole_bf_inside"];

const NOTE: &str = "[Declared readings] The book prints six student e-mails (90, 77.5, 74, 69, 55, 52 DAX points, pp.117-119), no trade table; nothing is shown as reported performance. Five counted choices (over the limit of four, so the card is HELD, R4 #404): (1) the book's DAX points (buy and sell lines 15 either side of the mid, stop at the other line, target 90) are scaled to SPY by price, points x (the day's open / 4500), 4500 being a DAX level of the book's period (R4 #380 / #457); (2) \"opens close to or within the 30-point range\" is read as: the Bright Futures day's first minute opens inside the two lines; (3) no trend filter (\"it is vital to trade with the trend\" is not defined), a labelled omission; (4) no trailing stop (the swing-top rule on a 10-minute chart is not stated closely enough), a labelled omission; (5) a trade still open at the last bar is closed there (the book gives no time exit). Plus engine conventions (#404), not counted: an inside day is a session whose high is not above and low not below the previous session's, judged on the sessions' minute highs and lows; the mid price is (high + low) / 2 of the set-up session; one trade a day, the first line to trade; a minute opening through a line fills at its open; SPY minutes replace the DAX future (labelled adaptation, R4 #472/#476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mcole_bf_inside", name: "Cole Bright Futures day: inside-day set-up, buy or sell the break of mid +/- 15 points, 30-point stop, 90-point target", group: "Cole Trading for a Bright Future · scenario one",
        session: 0, dir: "Both", status: Status::NotTestable("held (R4 #404, REV-1217d): five counted choices, over the limit of four (the DAX-point scaling, the open-inside reading, no trend filter, no trailing stop, the close of a trade still open); no result is published; the card keeps the rule and the reference check"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"a day when all the price action falls within the price range of the previous day\"; the next day is the Bright Futures day (p.97)",
            "E|buy and sell lines a minimum of 15 points either side of the set-up bar's mid price; \"buy or sell the market as it passes through either boundary\" when the market opens close to or within the range (pp.99, 111)",
            "X|\"a stop of some thirty points ... at the other boundary price\"; \"held until a profit target of 90 or more points has been reached\" (p.111)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "mcole_bf_inside").then_some(("mcole_bf_inside", "Cole Bright Futures inside-day break", "Trading for a Bright Future"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "mcole_bf_inside").then(|| vec![pd("half", "Lines either side of the mid, DAX points (15)", 15., 5., 40., 1.),
        pd("target", "Profit target, DAX points (90)", 90., 30., 200., 10.),
        pd("ref", "DAX level the points refer to (4500) [labelled]", 4500., 1000., 10000., 100.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, tgt: f64, amb: bool }
#[derive(Clone)]
struct W { buy: f64, sell: f64, span: f64, done: bool, pos: Option<Pos>, out: Vec<(Pos, f64, &'static str, bool)> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        loop {
            if let Some(q) = s.pos {
                if let Some(px) = reach(&g, q.stop, q.d < 0.0) { s.out.push((q, px, "stop", false)); s.pos = None; s.done = true; ev.push(Ev { k: 1, px, up: q.d < 0.0 }); }
                else if let Some(px) = reach(&g, q.tgt, q.d > 0.0) { s.out.push((q, px, "target", false)); s.pos = None; s.done = true; ev.push(Ev { k: 2, px, up: q.d > 0.0 }); }
                break;
            }
            if s.done { break; }
            let (d, px) = match (reach(&g, s.buy, true), reach(&g, s.sell, false)) { (Some(p), _) => (1.0, p), (None, Some(p)) => (-1.0, p), _ => break };
            s.pos = Some(Pos { d, ep: px, stop: if d > 0.0 { s.sell } else { s.buy }, tgt: px + d * s.span, amb: false });
            ev.push(Ev { k: 0, px, up: d < 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

fn trade(q: Pos, i: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(q.d, i, q.ep, i, px, why, "stop", false);
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "mcole_bf_inside" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (half, tg, rf) = (g("half"), g("target"), g("ref"));
    let hl = |j: usize| crate::intraday_w2b::day(x, j).filter(|m| !m.is_empty()).map(|m| (m.iter().map(|b| b.h).fold(f64::MIN, f64::max), m.iter().map(|b| b.l).fold(f64::MAX, f64::min)));
    let mut out = vec![];
    for i in from.max(2)..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        let (Some((sh, sl)), Some((ph, pl))) = (hl(i - 1), hl(i - 2)) else { continue };
        if !(sh <= ph && sl >= pl) { continue; }
        let k = m[0].o / rf;
        let mid = (sh + sl) / 2.0;
        let (buy, sell) = (mid + half * k, mid - half * k);
        if !(m[0].o >= sell && m[0].o <= buy) { continue; }
        let mut s = W { buy, sell, span: tg * k, done: false, pos: None, out: vec![] };
        let mut prev = m[0].o;
        for (j, b) in v.iter().enumerate() {
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } for o in s.out[n0..].iter_mut() { o.3 = true; } }
            prev = b.c;
            if j + 1 == v.len() { if let Some(q) = s.pos.take() { s.out.push((q, b.c, "close", amb)); } }
        }
        for (q, px, why, a) in s.out { out.push(trade(q, i, px, why, a || q.amb)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w() -> W { W { buy: 101.0, sell: 99.0, span: 6.0, done: false, pos: None, out: vec![] } }
    #[test]
    fn buy_through_the_upper_line_stop_at_the_lower() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 100.0, b: 101.5, gap: false }]);
        let q = s.pos.unwrap();
        assert!(q.d > 0.0 && (q.ep - 101.0).abs() < 1e-9 && (q.stop - 99.0).abs() < 1e-9 && (q.tgt - 107.0).abs() < 1e-9);
        walk(&mut s, &[Seg { a: 101.5, b: 98.0, gap: false }]);
        assert!(s.pos.is_none() && s.done && s.out[0].2 == "stop" && (s.out[0].1 - 99.0).abs() < 1e-9);
    }
    #[test]
    fn sell_through_the_lower_line_and_hit_the_target() {
        let mut s = w();
        walk(&mut s, &[Seg { a: 100.0, b: 98.5, gap: false }, Seg { a: 98.5, b: 92.0, gap: false }]);
        assert!(s.pos.is_none() && s.out[0].2 == "target" && (s.out[0].1 - 93.0).abs() < 1e-9);
    }
    /// K1_BF_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_bf_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_bf_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_bf_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_BF_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("mcole_bf_inside", ""), ("mcole_bf_inside", "half=10"), ("mcole_bf_inside", "target=60")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
