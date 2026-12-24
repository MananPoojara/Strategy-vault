//! Lane K1 (17 Dec 2026, D017470): Marcel Link, "Trading Without Gambling" (Wiley 2008), "Trading the Gap", pdf pp.183-187, 196-197, 200.
//! Book id `lgap`. "A very common day-trade is to trade against the opening gap. You would exit when it closes the gap" (pdf 183): at the open buy a gap down / sell a gap up,
//! target the prior close; stop, the author's first method (pdf 186): "let the market trade for 30 minutes and if it's lower at that point or anytime later on he exits".
//! Independent reference: authors/titles-1030/K1w/k1_lgap_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;
use crate::intraday_ep6::{self as ep6, Ev, Seg};

pub const BOOK: &str = "lgap";
pub const INTRA: &[&str] = &["lgap_gap_fade"];

const NOTE: &str = "[Declared readings] The book reports the author's use (pdf 196-197, 200: \"the opening gap trade has been working like a charm\") and a 22 Jan example, no results table; nothing is shown as reported performance. Four counted choices: (1) the smallest gap traded is 0.1% of the prior close (the book names none; it speaks of gaps of about 400 Dow points); (2) the entry is the open of the session's first minute; (3) \"lower at that point or anytime later\" is read as: from the 30th minute on, the trade is exited at the entry price (at the market if already beyond it); (4) a trade open at the last bar is closed there (a day-trade, pdf 183). Plus engine conventions (#404), not counted: the target is the prior session's close (the gap filled), touched; prior close = the last minute close of the previous session; one trade a day; both directions; SPY minutes replace the Dow mini future (labelled adaptation, R4 #472/#476).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "lgap_gap_fade", name: "Link opening-gap fade: trade against the gap at the open, exit when it closes, out if losing after 30 minutes", group: "Link Trading Without Gambling · trading the gap",
        session: 0, dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"a very common day-trade is to trade against the opening gap\" (pdf 183)",
            "E|buy a gap down, sell a gap up, at the open; \"one is on the open, another is after 30 minutes\" (pdf 183)",
            "X|\"You would exit when it closes the gap\"; \"let the market trade for 30 minutes and if it's lower at that point or anytime later on he exits\"; \"I would use the first one\" (pdf 183, 186)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "lgap_gap_fade").then_some(("lgap_gap_fade", "Link opening-gap fade", "Trading Without Gambling"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "lgap_gap_fade").then(|| vec![pd("min_gap", "Smallest gap, % of the prior close (0.1) [labelled]", 0.1, 0.02, 1., 0.02),
        pd("hold_min", "Minutes before the exit-if-losing test starts (30)", 30., 5., 120., 5.)])
}

#[derive(Clone, Copy, Debug)]
struct Pos { d: f64, ep: f64, tgt: f64, amb: bool }
#[derive(Clone)]
struct W { pos: Option<Pos>, check: bool, out: Vec<(Pos, f64, &'static str, bool, (u16, crate::intraday_ep::Fill))> }

fn reach(g: &Seg, lv: f64, up: bool) -> Option<f64> {
    if !lv.is_finite() { return None; }
    if if up { g.a >= lv } else { g.a <= lv } { return Some(if g.gap { g.b } else { g.a }); }
    (if up { g.b >= lv } else { g.b <= lv }).then(|| if g.gap { g.b } else { lv })
}

fn walk(s: &mut W, segs: &[Seg]) -> Vec<Ev> {
    let mut ev = vec![];
    for g in segs {
        if let Some(q) = s.pos {
            if let Some(px) = reach(g, q.tgt, q.d > 0.0) { s.out.push((q, px, "gap filled", false, ep6::at(px))); s.pos = None; ev.push(Ev { k: 2, px, up: q.d > 0.0 }); continue; }
            if s.check { if let Some(px) = reach(g, q.ep, q.d < 0.0) { s.out.push((q, px, "losing", false, ep6::at(px))); s.pos = None; ev.push(Ev { k: 1, px, up: q.d < 0.0 }); } }
        }
    }
    ev
}

fn trade(q: Pos, i: usize, px: f64, why: &str, amb: bool) -> Trade {
    let mut z = day_trade(q.d, i, q.ep, i, px, why, "open", false);
    if amb { z.reason.push_str(super::as51ts::AMB); }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "lgap_gap_fade" || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (mg, hm) = (g("min_gap"), g("hold_min").round() as u16);
    let mut out = vec![];
    for i in from.max(1)..=to {
        let Some((open, _close, m, v)) = crate::intraday_ep::day_bars(x, i, 1) else { continue };
        let Some(pm) = crate::intraday_w2b::day(x, i - 1).filter(|m| !m.is_empty()) else { continue };
        let pc = pm.last().unwrap().c;
        let o = m[0].o;
        let gap = (o - pc) / pc * 100.0;
        if gap.abs() < mg { continue; }
        let d = if gap < 0.0 { 1.0 } else { -1.0 };
        let mut s = W { pos: Some(Pos { d, ep: o, tgt: pc, amb: false }), check: false, out: vec![] };
        let mut prev = o;
        for (j, b) in v.iter().enumerate() {
            s.check = b.s >= open + hm;
            let n0 = s.out.len();
            let (amb, w) = ep6::walk_minutes(&m[b.a..b.b], prev, s.clone(), &|st: &mut W, sg: &[Seg]| walk(st, sg));
            s = w;
            if amb { if let Some(q) = s.pos.as_mut() { q.amb = true; } for o in s.out[n0..].iter_mut() { o.3 = true; } }
            prev = b.c;
            if j + 1 == v.len() { if let Some(q) = s.pos.take() { s.out.push((q, b.c, "close", amb, (m[b.b - 1].m, crate::intraday_ep::Fill::Close))); } }
        }
        for (q, px, why, a, x_at) in s.out { out.push(crate::intraday::filled(&x.r[i].ticker, trade(q, i, px, why, a || q.amb), (m[0].m, crate::intraday_ep::Fill::Open), x_at)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gap_down_fills_at_the_prior_close() {
        let mut s = W { pos: Some(Pos { d: 1.0, ep: 99.0, tgt: 100.0, amb: false }), check: false, out: vec![] };
        walk(&mut s, &[Seg { a: 99.0, b: 100.5, gap: false }]);
        assert!(s.pos.is_none() && s.out[0].2 == "gap filled" && (s.out[0].1 - 100.0).abs() < 1e-9);
    }
    #[test]
    fn after_the_wait_a_return_to_the_entry_exits() {
        let mut s = W { pos: Some(Pos { d: 1.0, ep: 99.0, tgt: 100.0, amb: false }), check: true, out: vec![] };
        walk(&mut s, &[Seg { a: 98.6, b: 98.7, gap: false }]);
        assert!(s.out[0].2 == "losing" && (s.out[0].1 - 98.6).abs() < 1e-9); // already below: out at the market
        let mut t = W { pos: Some(Pos { d: -1.0, ep: 101.0, tgt: 100.0, amb: false }), check: true, out: vec![] };
        walk(&mut t, &[Seg { a: 100.5, b: 101.5, gap: false }]);
        assert!(t.out[0].2 == "losing" && (t.out[0].1 - 101.0).abs() < 1e-9);
    }
    /// K1_LK_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k1_lgap_dump -- --ignored; then
    /// authors/titles-1030/K1w/cmp_ref.py k1_lgap_ref. Every trade of the rule (default and two labelled options) on the minute tickers.
    #[test]
    #[ignore]
    fn k1_lgap_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_LK_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [("lgap_gap_fade", ""), ("lgap_gap_fade", "min_gap=0.3"), ("lgap_gap_fade", "hold_min=60")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
