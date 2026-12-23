//! Joe Marwood, "Trading with Candlesticks" (jbmarwood.com, 1st ed., 169 pp). Book id `jmtwc`, catalogue row D011969.
//! One Live card: the Inverted Hammer (pdf p.38), the pattern the book ranks first (p.159). Formula and the downtrend
//! definition also in the companion AFL (42 - Candlestick-Exploration-AFL.txt, lines 26 and 36).
//! Reference authors/conv-1123/invham/ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jmtwc";
const ID: &str = "jmtwc_inverted_hammer";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Inverted Hammer in a 10-day downtrend", group: "Candlestick patterns", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"(((H-L)>2*(O-C)) AND ((H-C)/(H-L)>0.66) AND ((H-O)/(H-L)>0.66)) AND Downtrend\" (p.38); downtrend = a new 10-day low (p.19), in the AFL \"L < Ref(LLV(L,10),-1)\"",
            "E|\"go long on the close of the inverted hammer\" (p.38)",
            "X|\"hold the trade for 1, 3, 5 or 10 days\" (p.38), sold at that day's close; default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book, 10 days, no costs: 21 futures/forex markets 2000-2016 average +0.44%, win 53.76%; S&P 100 stocks +1.21%, win 59.89% (1456 trades) (p.39-41). Forex pairs are not held. No stop.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((BOOK, "Trading with Candlesticks (Marwood)", "Inverted Hammer"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "hold", label: "Days held (book prints 1, 3, 5, 10)", def: 10., min: 1., max: 20., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let hold = p.get("hold").copied().unwrap_or(10.).round().max(1.) as usize;
    let mut out: Vec<Trade> = Vec::new();
    let mut free = from.max(10);
    for i in from.max(10)..=to {
        let (o, h, l, c) = (x.o[i], x.h[i], x.l[i], x.c[i]);
        let r = h - l;
        if i < free || !(r > 2. * (o - c) && (h - c) / r > 0.66 && (h - o) / r > 0.66 && x.l[i - 10..i].iter().all(|&v| l < v)) { continue; }
        let exit_i = (i + hold).min(to);
        let open = i + hold > to;
        out.push(Trade { dir: 1., legs: vec![Leg { i, px: c, w: 1. }], exit_i, exit_px: x.c[exit_i], reason: if open { "open" } else { "held days" }.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
        free = exit_i + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn hammer_on_a_new_low_is_bought_at_the_close_and_held() {
        let rows: Vec<Row> = (0..30).map(|i| {
            let (o, h, l, c) = if i == 12 || i == 13 { (91., 100. - i as f64 + 12., 90. - i as f64 + 12., 91.) } else { (100., 101., 99., 100.) };
            let (o, h, l, c) = if i == 13 { (90., 99., 89., 90.) } else { (o, h, l, c) };
            Row { ticker: "T".into(), date: format!("2024-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }
        }).collect();
        let t = run(ID, &Ctx::new(&rows, &rows, &[]), 0, 29, &Params::new()).unwrap();
        // bar 13 is a hammer too but falls inside the open position
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].open), (12, 91., 22, false));
    }
}
