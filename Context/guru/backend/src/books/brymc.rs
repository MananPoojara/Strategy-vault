//! Michael R. Bryant, "Position Sizing With Monte Carlo Simulation" (Stocks & Commodities V19:2, Feb 2001, pp.18-22; research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V19/C02/015SIZE.pdf):
//! the short-term E-mini S&P 500 breakout system used as the article's example (Figure 2). Buy 0.75 x yesterday's range above yesterday's high when yesterday closed up; $1,000 money stop;
//! Larry Williams' bailout exit (first profitable open) from the day after entry. Book id `brymc`. Lane K1 (Q560, row A2761, 4 Dec 2026). Independent reference authors/conv-1123/K1/q560/brymc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "brymc";
const ID: &str = "brymc_es_breakout";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The article's example (Figure 2): 'a simple, short-term system for the E-mini S&P 500 futures market. The system buys a breakout at 0.75 times yesterday's range from yesterday's high if yesterday closed up and uses a $1,000 money management stop. If not stopped out, it exits using Larry Williams' bailout exit - that is, it exits on the first profitable open. To give the trade time to work, the bailout exit is applied starting one day after entry. The system trades only the long side.' Printed: 2 Jan 1997 - 20 Sep 2000 it won 71 % of the time with a profit factor of 1.65 including $75 slippage. Choices: (1) 'closed up' = yesterday's close above the close the day before; (2) the buy is a stop at yesterday's high + 0.75 x yesterday's range (filled at the open if it gaps past); the $1,000 stop (20 index points at $50) counts on the entry day only when that day closes at or below it (the order inside the bar is unknown), afterwards an opening beyond it fills at the open and otherwise the low reaching it fills at the stop, and no new entry is taken on a day with an intraday stop-out; (3) the bailout applies from the day after the entry day: that day's or any later open above the entry price exits at the open. Runs on the Norgate E-mini S&P 500 continuous contract, which starts 9 Sep 1997.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bryant E-mini breakout: buy 0.75 x yesterday's range above yesterday's high after an up close; $1,000 stop; exit on the first profitable open", group: "Bryant · Position sizing with Monte Carlo (S&C V19:2)", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"The system buys a breakout at 0.75 times yesterday's range from yesterday's high if yesterday closed up\"",
            "X|\"uses a $1,000 money management stop. If not stopped out, it exits using Larry Williams' bailout exit - that is, it exits on the first profitable open ... applied starting one day after entry\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("brymc_es_breakout", "Bryant E-mini breakout", "range breakout with bailout exit")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("mult", "Breakout distance as a multiple of yesterday's range (printed 0.75)", 0.75, 0.25, 1.5, 0.05), p("stop", "Money stop in dollars (printed 1000)", 1000., 250., 3000., 250.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (mult, usd) = (g("mult", 0.75), g("stop", 1000.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, stop
    for t in from.max(2)..=to {
        let mk = |e: usize, px: f64, xp: f64, why: &str, open: bool| Trade { dir: 1.0, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: t, open, exits: vec![] };
        if let Some((e, px, stop)) = pos {
            if o[t] <= stop { out.push(mk(e, px, o[t], "money stop at the open", false)); pos = None; }
            else if o[t] > px { out.push(mk(e, px, o[t], "bailout: first profitable open", false)); pos = None; }
            else if l[t] <= stop { out.push(mk(e, px, stop, "money stop", false)); pos = None; continue; }
            else { continue; }
        }
        if c[t - 1] > c[t - 2] {
            let level = h[t - 1] + mult * (h[t - 1] - l[t - 1]);
            if h[t] >= level {
                let px = o[t].max(level);
                let Some(pts) = crate::futures::usd_points(x, t, usd) else { continue };
                let stop = px - pts;
                if c[t] <= stop { out.push(mk(t, px, stop, "money stop on the entry day", false)); }
                else { pos = Some((t, px, stop)); }
            }
        }
    }
    if let Some((e, px, _)) = pos { out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: to, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brymc_needs_a_futures_dollar_value() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
