//! DebtFreedomFx.com Team, 'Secrets of Forex DebtFreedom' v1.1 (2007; research share Trading Knowledge I/Secrets of Forex 1.1 Course/Forex master.pdf),
//! chapter 4 'RSI' (printed p.16-21). The chapter 6 WMA5/WMA20 cross is NOT coded here: it is the live dfwma_wma5_20 (K2, books/dfwma.rs, same book). Book id `dfxsec`. Lane K4 (catalogue-1214, D043158).
//! One technique is coded: the RSI14 + RSI3 overbought / oversold trade.
//! Not coded (printed but not objective): Stochastic 'touch the ground' (ch.3), Parabolic SAR '3-5 dots' (ch.5), the combined-system chapter 11 is not in this copy.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dfxsec";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == "dfxsec_rsi", // the book also carries dfwma_wma5_20 (books/dfwma.rs, run on currency futures, not on this index/ETF adaptation)
    label: "The ebook teaches these indicator rules on forex pairs ('all timeframes', best H1, H4, D1, W1, MN). No forex series is held: run on daily closes of actual indices and ETFs (US and NSE) as a declared adaptation (R4 #340); pips and lots do not enter the rules.",
    basis: "DebtFreedomFx.com Team, Secrets of Forex DebtFreedom v1.1, ch.4 and ch.6; independent check authors/catalog-1214/k4/dfxsec_ref.py.",
};

pub const NOTE_RSI: &str = "[4 card-specific unstated choices] The book prints (ch.4.2, p.19-20): 'OPEN BUY: RSI14 touch or go below line 30 (best 30-25) AND RSI3 passed line 20 and below (best 10-5)'; 'OPEN SELL: RSI14 touches or goes above line 70 and RSI3 goes above line 80'; both must be in the zone together; 'take profit when RSI3 nearing overbought' (long) / 'oversold' (short). RSI = 100 - 100/(1+RS), RS = average gain / average loss over the period, simple averages (p.16). Unstated: (1) the two conditions are read on the same bar close and filled at that close; (2) 'nearing overbought / oversold' for the exit = RSI3 at or beyond its printed overbought line 80 (long) or oversold line 20 (short); (3) the exit is tested before a new entry on the same bar, so an exit bar can open the opposite side if both RSI are then in that zone; (4) a daily bar (the book's frame list includes D1). Run on daily index / ETF closes (declared adaptation, R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Secrets of Forex DebtFreedom · indicator techniques", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d("dfxsec_rsi", "RSI14 and RSI3 together oversold (30 / 20) buy, overbought (70 / 80) sell; out when RSI3 reaches the other end", &[
            "E|\"OPEN BUY POSITION - Make sure RSI14 touch or go beyond line 30 or below ... and RSI3 must get passed line 20 and below\" (ch.4.2, p.19)",
            "E|\"OPEN SELL POSITION - Make sure RSI14 touches or goes above line 70 ... and RSI3 goes above line 80\" (p.19)",
            "X|\"I strongly recommend that you take profit when RSI3 nearing overbought\" (long) / oversold (short) (p.19-20)"], NOTE_RSI),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { "dfxsec_rsi" => Some(("dfxsec_rsi", "RSI14 + RSI3", "Secrets of Forex DebtFreedom")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "dfxsec_rsi" => Some(vec![p("p_slow", "RSI period (printed 14)", 14., 5., 30., 1.), p("p_fast", "Fast RSI period (printed 3)", 3., 2., 10., 1.),
            p("slow_lo", "RSI14 buy at or below (printed 30)", 30., 10., 40., 1.), p("slow_hi", "RSI14 sell at or above (printed 70)", 70., 60., 90., 1.),
            p("fast_lo", "RSI3 buy at or below (printed 20)", 20., 5., 30., 1.), p("fast_hi", "RSI3 sell at or above (printed 80)", 80., 70., 95., 1.)]),
        _ => None,
    }
}

/// RSI with simple averages of the last n gains and losses (the book's AG / AL, p.16).
fn rsi(c: &[f64], t: usize, n: usize) -> f64 {
    let (mut g, mut l) = (0., 0.);
    for k in 0..n { let d = c[t - k] - c[t - k - 1]; if d > 0. { g += d } else { l -= d } }
    if l == 0. { if g == 0. { 50. } else { 100. } } else { 100. - 100. / (1. + g / l) }
}

fn leg(d: f64, e: usize, c: &[f64]) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: e, exit_px: c[e], reason: String::new(), entry_kind: "close", signal_i: e, open: false, exits: vec![] }
}
fn close_at(mut q: Trade, t: usize, c: &[f64], why: &str) -> Trade { q.exit_i = t; q.signal_i = t; q.exit_px = c[t]; q.reason = why.into(); q }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "dfxsec_rsi" || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let c = &x.c;
    let mut out = Vec::new();
    let mut cur: Option<Trade> = None;
    {
        let (ps, pf) = (g("p_slow", 14.).round().max(2.) as usize, g("p_fast", 3.).round().max(2.) as usize);
        let (sl, sh, fl, fh) = (g("slow_lo", 30.), g("slow_hi", 70.), g("fast_lo", 20.), g("fast_hi", 80.));
        for t in from.max(ps.max(pf) + 1)..=to {
            let (a, b) = (rsi(c, t, ps), rsi(c, t, pf));
            if let Some(q) = cur.as_ref() {
                let out_now = if q.dir > 0. { b >= fh } else { b <= fl };
                if out_now { out.push(close_at(cur.take().unwrap(), t, c, "RSI3 reached the other end")); }
            }
            if cur.is_none() {
                if a <= sl && b <= fl { cur = Some(leg(1., t, c)); } else if a >= sh && b >= fh { cur = Some(leg(-1., t, c)); }
            }
        }
    }
    if let Some(mut q) = cur { q.exit_i = to; q.exit_px = c[to]; q.signal_i = to; q.open = true; q.reason = "open".into(); out.push(q); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(cl: &[f64]) -> Vec<Row> { cl.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: c, high: c, low: c, close: c, volume: None }).collect() }
    #[test]
    fn rsi_uses_simple_average_gain_over_loss() {
        // 3 changes: +2, -1, +1 -> AG = 3/3, AL = 1/3 -> RS 3 -> 75
        assert!((rsi(&[10., 12., 11., 12.], 3, 3) - 75.).abs() < 1e-9);
        assert_eq!(rsi(&[1., 2., 3., 4.], 3, 3), 100.);
    }
}
