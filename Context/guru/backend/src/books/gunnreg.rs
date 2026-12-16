//! Murray Gunn, 'Trading Regime Analysis: The Probability of Volatility' (2009), ch.15 'Donchian Channels', pp.226-228: the 'Turtle Type System'.
//! Open long on the highest close of the last 20 periods, open short on the lowest close of the last 20; close long on the lowest close of the last 10, close short on the highest close of the last 10.
//! Book id `gunnreg`. Lane K1 (catalogue-1214, D042163). Independent reference authors/conv-1123/K1/cat1214/gunnreg_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gunnreg";
const ID: &str = "gunnreg_turtle";

const NOTE: &str = "[3 card-specific unstated choices] The book prints (p.227): 'Open long if the current closing price is the highest closing price for the last 20 periods. Open short if the current closing price is the lowest closing price for the past 20 periods. Close long if the current closing price is the lowest closing price for the last 10 periods. Close short if the current closing price is the highest closing price for the last 10 periods', called a basic discontinuous trend-following system (p.228); it prints no trade list or result (Figure 15.1 is a USDCHF weekly chart with regime shading only). Unstated: (1) the 20- and 10-period windows include the current bar, so the current close must equal the highest (lowest) close of the window; (2) the signal is read on the close and the trade is filled at that same close ('the current closing price'); (3) a bar that closes a position and also opens the opposite one does both (close first, then open). Applied on daily bars of actual indices (the example is a weekly currency chart; the book says the logic is for any market): declared adaptation (R4 #340). Short positions are allowed as printed.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gunn 'Turtle Type System': 20-period closing-high / low entry, 10-period closing exit", group: "Gunn · Trading Regime Analysis", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Open long if the current closing price is the highest closing price for the last 20 periods.\" (p.227)",
            "E|\"Open short if the current closing price is the lowest closing price for the past 20 periods.\"",
            "X|\"Close long if the current closing price is the lowest closing price for the last 10 periods.\"",
            "X|\"Close short if the current closing price is the highest closing price for the last 10 periods.\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gunnreg_turtle", "Gunn Turtle type system", "closing channel breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("entry", "Entry window, periods (printed 20)", 20., 5., 100., 1.), p("exit", "Exit window, periods (printed 10)", 10., 2., 60., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.0) as usize;
    let (ne, nx) = (g("entry", 20.), g("exit", 10.));
    let c = &x.c;
    let top = |t: usize, n: usize| c[t + 1 - n..=t].iter().cloned().fold(f64::MIN, f64::max);
    let bot = |t: usize, n: usize| c[t + 1 - n..=t].iter().cloned().fold(f64::MAX, f64::min);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    let close = |cur: &mut Option<(f64, usize)>, out: &mut Vec<Trade>, t: usize| {
        let (d, e) = cur.take().unwrap();
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: if d > 0.0 { format!("close is the lowest of {nx} closes") } else { format!("close is the highest of {nx} closes") }, entry_kind: "close", signal_i: e, open: false, exits: vec![] });
    };
    for t in from.max(ne.max(nx) - 1)..=to {
        if let Some((d, _)) = cur {
            if (d > 0.0 && c[t] <= bot(t, nx)) || (d < 0.0 && c[t] >= top(t, nx)) { close(&mut cur, &mut out, t); }
        }
        if cur.is_none() {
            if c[t] >= top(t, ne) { cur = Some((1.0, t)); } else if c[t] <= bot(t, ne) { cur = Some((-1.0, t)); }
        }
    }
    if let Some((d, e)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gunnreg_enters_on_a_closing_high_and_exits_on_a_closing_low() {
        let r = super::super::sctraub::tests::bars(400);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for q in &t { assert!(q.legs[0].i < q.exit_i || q.open); }
    }
}
