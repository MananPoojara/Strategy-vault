//! Lane K1 (17 Dec 2026, D001182): Howard Abell, "Digital Day Trading" (Dearborn 1999), ch.9 The Digital Day Trading Method, the inside day and the constricted-range day (printed pp.116, 127-131).
//! Book id `haddt`. After an inside day (a range below the high and above the low of the day before) or a constricted-range day (the smallest range of the past several days) the next day is traded
//! by "buying the breakout above the previous day's high and selling a breakout below the previous day's low"; when the move fails the trader may "turn around on the trade", the narrow range keeping
//! the loss small. SPY and NIFTY minute bars order the two stops. Independent reference: authors/titles-1030/K1w/k1_ad_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "haddt";
const ID_INSIDE: &str = "haddt_inside_day";
const ID_CRD: &str = "haddt_constricted_day";

const NOTE: &str = "[Declared readings] The book prints the two rules and shows chart examples (Figures 9.15-9.17) without statistics; nothing is shown as reported performance, and the book trades intraday stocks, replaced here by index minutes (SPY, NIFTY; labelled adaptation, R4 #476, not counted). Counted unstated readings (R4 #404, #493): (1) the book gives no exit, so a position still open at the last bar of the session is closed there (a day trade); (2) \"turn around on the trade\" is read as one reversal at the opposite level of the same day, with its stop at the first entry price, and a second stop-out ends the day; (3) \"the smallest range of the past several days\" is read as the smallest of the last five full days (the constricted-range card only; labelled option n). India run not done: the NIFTY FUT1 minutes (allowed by #476) were not run for these cards. Conventions (#404), not counted: both stop orders are live from the open and the first to trade fills (a minute opening through a level fills at its open); an inside day is a strictly lower high and strictly higher low than the day before; only full sessions count.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules| StrategyDef { id, name, group: "Abell Digital Day Trading · ch.9 breakout days", session: 0, dir: "Both", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None };
    vec![
        d(ID_INSIDE, "Abell inside day: buy the break above the inside day's high, sell the break below its low, turn around once on failure",
            &["F|an inside day: \"the day's range is below the high and above the low of the previous day's range\" (p.116)",
              "E|\"should be traded by buying the breakout above the previous day's high and selling a breakout below the previous day's low\" (pp.116, 127)",
              "X|\"if there is a failure of the move, gives the trader the opportunity to turn around on the trade with a reasonable risk parameter\" (p.130)"]),
        d(ID_CRD, "Abell constricted-range day: the same breakouts after the smallest range of the past several days",
            &["F|\"a constricted-range day is one in which the range contracts to the smallest range of the past several days\" (p.116)",
              "E|\"the same methodology for breakout trades used above for the inside day can be used for constricted-range days\" (p.131)",
              "X|\"turning on the trade and going the opposite way is a sound tactic\" (p.131)"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID_INSIDE || id == ID_CRD).then_some(("haddt_breakout", "Abell inside and constricted-range day breakouts", "Digital Day Trading"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        ID_INSIDE => Some(vec![pd("turns", "Reversals after a stop-out, per day (1) [labelled]", 1., 0., 3., 1.)]),
        ID_CRD => Some(vec![pd("n", "Smallest of the last n full days (5) [labelled]", 5., 3., 10., 1.), pd("turns", "Reversals after a stop-out, per day (1) [labelled]", 1., 0., 3., 1.)]),
        _ => None,
    }
}

#[derive(Clone, Debug)]
struct Pos { d: f64, ep: f64, stop: f64, t: u32, at: (u16, crate::intraday_ep::Fill) }
#[derive(Clone)]
struct W { bl: f64, sl: f64, turns: u32, pos: Option<Pos>, out: Vec<(Pos, f64, bool, (u16, crate::intraday_ep::Fill))> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        let mut g = *g;
        for _ in 0..6 {
            if let Some(q) = s.pos.clone() {
                if let Some(px) = reach(&g, q.stop, q.d < 0.0) {
                    s.out.push((q.clone(), px, false, ep6::at(px)));
                    s.pos = None;
                    ev.push(Ev { k: 1, px, up: q.d < 0.0 });
                    if q.t < s.turns {
                        s.pos = Some(Pos { d: -q.d, ep: px, stop: q.ep, t: q.t + 1, at: ep6::at(px) });
                        ev.push(Ev { k: 0, px, up: q.d < 0.0 });
                        g = Seg { a: px, b: g.b, gap: false };
                        continue;
                    }
                }
                break;
            }
            if s.bl.is_nan() { break; }
            let (u, d) = (reach(&g, s.bl, true), reach(&g, s.sl, false));
            let (dir, px) = match (u, d) { (Some(p), _) => (1.0, p), (None, Some(p)) => (-1.0, p), _ => break };
            s.pos = Some(Pos { d: dir, ep: px, stop: if dir > 0.0 { s.sl } else { s.bl }, t: 0, at: ep6::at(px) });
            s.bl = f64::NAN;
            ev.push(Ev { k: 0, px, up: dir > 0.0 });
            g = Seg { a: px, b: g.b, gap: false };
        }
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID_INSIDE && id != ID_CRD) || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let crd = id == ID_CRD;
    let n = if crd { super::jb624::getp(id, p, "n").round() as usize } else { 2 };
    let turns = super::jb624::getp(id, p, "turns").round().max(0.) as u32;
    let close = crate::intraday_ep::session_close(&x.r[0].ticker);
    let full = |j: usize| crate::intraday_w2b::day(x, j).is_some_and(|m| m.last().is_some_and(|b| b.m + 5 >= close));
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some((_, _, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        if !full(i - 1) { continue; }
        let (hi, lo) = (x.h[i - 1], x.l[i - 1]);
        if crd {
            let mut days = vec![i - 1];
            let mut j = i - 1;
            while days.len() < n && j > 0 { j -= 1; if full(j) { days.push(j); } }
            if days.len() < n { continue; }
            let rng = |j: usize| x.h[j] - x.l[j];
            if !days[1..].iter().all(|&j| rng(i - 1) < rng(j)) { continue; }
        } else {
            if i < 2 || !full(i - 2) || !(x.h[i - 1] < x.h[i - 2] && x.l[i - 1] > x.l[i - 2]) { continue; }
        }
        let mut s = W { bl: hi, sl: lo, turns, pos: None, out: vec![] };
        let mut prev = m[0].o;
        for b in v.iter() {
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            for o in s.out[n0..].iter_mut() { o.2 = amb; }
            prev = b.c;
        }
        for (q, px, a, x_at) in std::mem::take(&mut s.out) { let mut z = day_trade(q.d, i, q.ep, i, px, "stop", "stop", false); if a { z.reason.push_str(super::as51ts::AMB); } out.push(crate::intraday::filled(&x.r[i].ticker, z, q.at, x_at)); }
        if let Some(q) = s.pos.take() { let z = m.last().unwrap(); out.push(crate::intraday::filled(&x.r[i].ticker, day_trade(q.d, i, q.ep, i, z.c, "close", "stop", false), q.at, (z.m, crate::intraday_ep::Fill::Close))); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn w(turns: u32) -> W { W { bl: 101.0, sl: 99.0, turns, pos: None, out: vec![] } }
    #[test]
    fn buy_stop_fills_then_stop_out_turns_once() {
        let mut s = w(1);
        walk(&mut s, &[Seg { a: 100.0, b: 101.5, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d > 0.0 && (q.ep - 101.0).abs() < 1e-9 && (q.stop - 99.0).abs() < 1e-9 && q.t == 0, "{q:?}");
        walk(&mut s, &[Seg { a: 101.5, b: 98.0, gap: false }]);
        let q = s.pos.clone().unwrap();
        assert!(q.d < 0.0 && (q.ep - 99.0).abs() < 1e-9 && (q.stop - 101.0).abs() < 1e-9 && q.t == 1 && s.out.len() == 1 && (s.out[0].1 - 99.0).abs() < 1e-9, "{q:?}");
        walk(&mut s, &[Seg { a: 98.0, b: 102.0, gap: false }]);
        assert!(s.pos.is_none() && s.out.len() == 2 && (s.out[1].1 - 101.0).abs() < 1e-9);
    }
    #[test]
    fn no_turn_when_turns_is_zero_and_a_gap_open_fills_at_the_open() {
        let mut s = w(0);
        walk(&mut s, &[Seg { a: 102.0, b: 103.0, gap: false }]);
        assert!((s.pos.clone().unwrap().ep - 102.0).abs() < 1e-9);
        walk(&mut s, &[Seg { a: 103.0, b: 98.0, gap: false }]);
        assert!(s.pos.is_none() && s.out.len() == 1);
    }
    /// K1_AD_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_ad_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_ad_ref. Every trade of both rules (default and labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_ad_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_AD_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [(ID_INSIDE, ""), (ID_INSIDE, "turns=0"), (ID_INSIDE, "turns=2"), (ID_CRD, ""), (ID_CRD, "n=3"), (ID_CRD, "turns=0")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
