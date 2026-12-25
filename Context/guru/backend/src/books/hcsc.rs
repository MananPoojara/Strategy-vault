//! 'Doctrader's Harmonic Stock Clock' (research share USB HDD 2/tRADING KNO-2/Harmonic Stock Clock (doctrader.com)/Harmonic Clock Book.pdf),
//! signal-line pages (daily 9 / 45 / 189 simple averages, pp.47, 71-72): trade the cross of the green 9-day line.
//! Book id `hcsc`. Lane K2 (catalogue 14 Dec 2026, D056724). Independent reference authors/catalog-1214/K2/hcsc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hcsc";
const ID: &str = "hcsc_green_cross";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints: daily signal lines are the simple 9 (green), 45 (yellow) and 189 (red) period averages (pdf p.47); 'the trend will be defined by 2 out of the 3 signal lines moving in the same direction'; 'Entry and exit signals are the same for daily charts or intra day charts. Exit and entry signals occur when prices cross the green signal line. There should be 2-3 trending candles movement toward the green signal line before prices cross the signal line'; 'buy long when prices are higher than the green line'; the remaining contracts stay 'until you have a closing price below the green signal line'. Not applied (advice or judgement without a rule): the Harmonic Heartbeat / time-zone count, the partial take-profit, the candle-pattern exits (shooting star, hammer, 60% retrace), the velocity and TCI indicators, one-minute and six-minute charts. Choices: (1) a line 'moves in a direction' when today's value is above (below) yesterday's; (2) the trend filter is read on the entry bar and must point the trade's way (2 of 3 lines moving up for a long, down for a short); (3) '2-3 trending candles toward the line' = the two closes before the cross bar each move toward the line (for a long: c[t-2] < c[t-1] < green[t-1], then close[t] > green[t]); (4) a bar can close one side of the line and open the other (the exit and the opposite entry on the same close). The exit itself is printed: the first close on the other side of the green line ('until you have a closing price below the green signal line', pdf p.72). Adaptation (R4 #340): the book trades index futures on intraday and daily charts; the daily rule runs on daily closes, a cross judged on the close and filled at that close, on the Norgate index futures (back-adjusted continuous contracts); the book's first-90-minutes and 1-6 minute emphasis is dropped. UNVERIFIED: the book prints no result. The same daily rule also runs on the admitted index, ETF and stock markets as a declared adaptation (R4 #893 (7)).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Green signal line (9-day average) cross with the 9/45/189 trend filter", group: "Doctrader · Harmonic Stock Clock", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Daily signal lines: simple averages of 9 (green), 45 (yellow) and 189 (red) periods (p.47); trend = 2 of the 3 lines moving the same way (p.71)",
            "E|Long when the close crosses above the green line after 2-3 candles trending toward it, with the trend up; short is the mirror (p.71)",
            "X|\"until you have a closing price below the green signal line\": the long closes on the first close below the green line (p.72); the short on the first close above it"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("hcsc_green_cross", "Green line cross", "moving average crossover")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("green", "Green line (printed 9)", 9., 2., 50., 1.), p("yellow", "Yellow line (printed 45)", 45., 10., 200., 1.), p("red", "Red line (printed 189)", 189., 50., 400., 1.)])
}

fn sma(c: &[f64], n: usize, i: usize) -> f64 { c[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }

// Ties are exact (R4 #915): a float mean can sit a hair off a flat line or off a close that is on it.
fn above(c: f64, line: f64) -> bool { c - line > 1e-9 * line.abs() }
fn below(c: f64, line: f64) -> bool { line - c > 1e-9 * line.abs() }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(2.) as usize;
    let (n1, n2, n3) = (g("green", 9.), g("yellow", 45.), g("red", 189.));
    let c = &x.c;
    let start = from.max(n1.max(n2).max(n3) + 1);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize, f64)> = None;
    let mut close = |cur: &mut Option<(f64, usize, f64)>, t: usize, out: &mut Vec<Trade>| {
        if let Some((d, e, ep)) = cur.take() { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: c[t], reason: "green line".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); }
    };
    for t in start..=to {
        let gt = sma(c, n1, t);
        if let Some((d, _, _)) = cur { if (d > 0. && below(c[t], gt)) || (d < 0. && above(c[t], gt)) { close(&mut cur, t, &mut out); } }
        if cur.is_some() { continue; }
        // an n-day average rises exactly when today's close is above the one leaving it
        let up = [n1, n2, n3].iter().filter(|&&n| c[t] > c[t - n]).count();
        let dn = [n1, n2, n3].iter().filter(|&&n| c[t] < c[t - n]).count();
        let (g1, g2) = (sma(c, n1, t - 1), sma(c, n1, t - 2));
        let long = above(c[t], gt) && below(c[t - 1], g1) && c[t - 2] < c[t - 1] && below(c[t - 2], g2) && up >= 2;
        let short = below(c[t], gt) && above(c[t - 1], g1) && c[t - 2] > c[t - 1] && above(c[t - 2], g2) && dn >= 2;
        if long { cur = Some((1., t, c[t])); } else if short { cur = Some((-1., t, c[t])); }
    }
    if let Some((d, e, ep)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sma_is_mean() {
        assert!((sma(&[1., 2., 3., 4.], 3, 3) - 3.).abs() < 1e-12);
    }
    #[test]
    fn close_on_a_flat_line_is_not_beyond_it() {
        let c = [0.1; 12];
        let m = sma(&c, 9, 11); // 0.09999999999999999
        assert!(m != 0.1 && !above(0.1, m) && !below(0.1, m));
    }
    #[test]
    fn hcsc_trades_are_ordered() {
        let r = super::super::sctraub::tests::bars(800);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        for tr in &t { assert!(tr.exit_i >= tr.legs[0].i); }
    }
}
