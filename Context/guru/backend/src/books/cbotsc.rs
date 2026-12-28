//! John Carter, "Chicago Board of Trade (CBOT) Trading Lessons Workbook" (tradethemarkets.com; Word file, no printed pages; book id `cbotsc`, catalogue row D071168),
//! Section 9 "Price Scalper Momentum Plays": "After three consecutive higher closes, go long at the market, at the close of the third bar in the sequence. The trade is valid
//! until you get three consecutive lower closes, at which point you would exit the trade ... simultaneously exit a long and establish a new short position." Sells are reversed.
//! Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/cbotsc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cbotsc";
const ID: &str = "cbotsc_price_scalper";

const NOTE: &str = "[Stated rule with worked trades + 3 counted unstated choices (#339/#400)] Carter prints the rule for any time frame and four worked trades (daily mini-Dow long 10 Aug at 9916 out 7 Sep at 10278, +362 points; daily gold long 433.00 out 453.70; 30-year bond short 112 1/32 covered 111 8/32; intraday Dow reversals) from 2004 charts of single contract months; the gold and bond trades were re-run on the Norgate continuous contracts and do not match (gold: printed long 4 Nov 2004 at 433.00, out 7 Dec at 453.70; ours long 21 Oct at 425.6, out 8 Dec at 436.6; bond: printed short 1 Oct at 112 1/32, covered 4 Oct at 111 8/32; ours short 30 Sep at 112.219, exit 13 Oct at 112.719); the mini-Dow (&YM) is not a registered engine market and was not run; nothing is verified. Counted choices: (1) 'three consecutive higher closes' = three bars each closing above the close of the bar before it (four closes in a rising row; option n); (2) the exit and reversal use the mirror sequence of three consecutive lower closes (the sentence on the exit once says 'lower lows'; the rule box and the figures use closes), the position is stopped and reversed on that bar's close, as in the figures (option reverse 0 = exit only); (3) all fills at the close of the signal bar (Figure 9.1: 'I go long at the close of August 10, and I'm filled at 9916'); the strategy is flat before the first signal, no stop and no target besides the opposite signal. The intraday 4:10 p.m. exit and the 5-minute and 144-tick versions are not coded; daily bars only, run on index price series at one fixed unit (the book trades the mini-Dow, gold, silver and 30-year bond futures; gold, silver and T-bond run on the Norgate &GC, &SI and &ZB continuous contracts), no costs. Option, off by default: the same author's Mastering the Trade (3rd ed., Scalper alert, p.302) adds a stop on daily charts at the low of the first of the three bars (high for a short, p.306). It rests from the next bar, fills at the open when the market gaps past it, and after a stop-out the strategy stays flat until the opposite signal (declared).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Carter Price Scalper: three higher closes buy, three lower closes sell and reverse (CBOT workbook section 9)", group: "CBOT Trading Lessons Workbook · Section 9", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"After three consecutive higher closes, go long at the market, at the close of the third bar in the sequence.\" (Section 9, trading rules for buys; sells are reversed)",
            "X|\"The trade is valid until you get three consecutive lower closes, at which point you would exit the trade. ... you can simultaneously exit a long and establish a new short position.\" (Section 9)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("cbotsc", "Carter Price Scalper", "Three consecutive closes, stop and reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Consecutive higher (lower) closes (printed: three)", 3., 2., 6., 1.), p("reverse", "1 = the opposite signal also opens the reverse position, 0 = exit only", 1., 0., 1., 1.), p("stop", "1 = the stop Mastering the Trade prints: the low (high) of the first of the three bars", 0., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(3.).round().max(1.) as usize;
    let rev = p.get("reverse").copied().unwrap_or(1.) >= 0.5;
    let stop = p.get("stop").copied().unwrap_or(0.) >= 0.5;
    let c = &x.c;
    let mut out: Vec<Trade> = Vec::new();
    let mut cur: Option<(f64, usize)> = None; // direction, entry bar
    let close = |out: &mut Vec<Trade>, dir: f64, e: usize, i: usize, px: f64, why: &str, open: bool| out.push(Trade { dir, legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
    let mut stopped = 0.; // side just stopped out: only the other side may enter
    for i in from.max(n)..=to {
        let up = (i + 1 - n..=i).all(|k| c[k] > c[k - 1]);
        let dn = (i + 1 - n..=i).all(|k| c[k] < c[k - 1]);
        if let (true, Some((d, e))) = (stop, cur) {
            let s = if d > 0. { x.l[e + 1 - n] } else { x.h[e + 1 - n] };
            if d * ((if d > 0. { x.l[i] } else { x.h[i] }) - s) <= 0. {
                close(&mut out, d, e, i, if d * (x.o[i] - s) <= 0. { x.o[i] } else { s }, "stop", false);
                (cur, stopped) = (None, d);
            }
        }
        match cur {
            None => { if up && stopped != 1. { (cur, stopped) = (Some((1., i)), 0.); } else if dn && stopped != -1. { (cur, stopped) = (Some((-1., i)), 0.); } }
            Some((d, e)) if (d > 0. && dn) || (d < 0. && up) => {
                close(&mut out, d, e, i, c[i], if d > 0. { "three lower closes" } else { "three higher closes" }, false);
                cur = if rev { Some((-d, i)) } else { None };
            }
            _ => {}
        }
    }
    if let Some((d, e)) = cur { if e < to { close(&mut out, d, e, to, c[to], "open", true); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mastering_stop_sits_under_the_first_of_the_three_bars() {
        let r: Vec<crate::Row> = [10., 11., 12., 13., 9.].iter().enumerate().map(|(i, &c)| crate::Row { ticker: "SPY".into(), date: format!("2000-01-0{}", i + 3), open: c, high: c + 0.5, low: c - 0.5, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 4, &[("stop".to_string(), 1.)].into_iter().collect()).unwrap();
        // long at 13; stop 10.5 (low of bar 1); bar 4 opens at 9, under it
        assert_eq!((t.len(), t[0].exit_px, t[0].reason.as_str()), (1, 9., "stop"));
    }

    #[test]
    fn reverses_on_three_closes_in_a_row() {
        let r = super::super::sctraub::tests::bars(400);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for q in &t {
            let (e, xi) = (q.legs[0].i, q.exit_i);
            for k in e - 2..=e { assert_eq!((x.c[k] - x.c[k - 1]) * q.dir > 0., true); }
            if !q.open { for k in xi - 2..=xi { assert_eq!((x.c[k] - x.c[k - 1]) * q.dir < 0., true); } }
        }
        // stop and reverse: each trade enters on the bar the previous one exits
        for w in t.windows(2) { assert_eq!(w[0].exit_i, w[1].legs[0].i); assert_eq!(w[0].dir, -w[1].dir); }
    }
}
