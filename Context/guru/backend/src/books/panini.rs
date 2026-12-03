//! Radha Panini, "Trading Systems And Fractals" (Stocks & Commodities V25:3, Mar 2007), the three TradeStation strategies printed in the issue's Traders' Tips of V25:4 (pp.66-77;
//! research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V25/C04/081TIPS.pdf): 'Panini MA system', 'Panini Breakout', 'Panini RSI system'. Book id `panini`.
//! All three carry an optional fractal-dimension filter (UseFDI, default false); the cards run the printed default, the filter off. Next-bar-market orders fill at the next open.
//! Lane K1 (3 Dec 2026, Q554 tier A, row A4377). Independent reference authors/conv-1123/K1/q554/panini_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "panini";
const MA: &str = "panini_ma";
const BO: &str = "panini_breakout";
const RS: &str = "panini_rsi";

const NOTE_MA: &str = "[Declared readings; 2 card-specific unstated choices] Traders' Tips V25:4 prints the TradeStation strategy 'Panini MA system' (inputs UseFDI false, FractalLength 30, FDIThreshold 1.5, FastLength 20, SlowLength 80). Long: Close above the 20- and the 80-day average of highs, and both averages above their own value 20 / 80 days ago: Buy next bar market. Short: the mirror with the averages of lows: Sell short next bar at market. Exit long when Close is below the 80-day average of lows (Sell next bar at market); exit short when Close is above the 80-day average of highs (Buy to cover next bar). The optional fractal dimension filter is off (the printed default, UseFDI = false), so the card has no FDI input. Choices: (1) TradeStation order semantics: a long entry while short reverses at the same open, an exit order with no matching position does nothing; (2) the first signal needs both averages and their lagged values (bar 2 x SlowLength - 1), and a signal on the last bar is not traded. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";
const NOTE_BO: &str = "[Declared readings; 2 card-specific unstated choices] Traders' Tips V25:4 prints 'Panini Breakout' (UseFDI false, FractalLength 80, FDIThreshold 1.5, Length 20): if High > HighestHigh[1] (the highest high of the Length bars to yesterday) Buy next bar market; if Low < LowestLow[1] Sell short next bar at market; the opposite entry reverses (always in the market). The FDI filter is off (printed default). Choices: (1) a bar that both exceeds the prior highest high and breaks the prior lowest low sends both orders, and the later statement (the short) is the one in force; (2) the first signal is on bar Length (the prior Length bars exist) and a last-bar signal is not traded. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";
const NOTE_RS: &str = "[Declared readings; 2 card-specific unstated choices] Traders' Tips V25:4 prints 'Panini RSI system' (UseFDI false, FractalLength 80, FDIThreshold 1.5, Length 14): short only; 'if RSIValue crosses over 65 ... Sell short next bar at market'; 'if RSIValue crosses below 35 then Buy to cover next bar market'. The FDI filter is off (printed default). Choices: (1) RSI is Wilder's, seeded with the plain average of the first Length changes; (2) a cross is above (below) the level now and at or below (at or above) it the bar before; a last-bar signal is not traded. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

fn def(id: &'static str, name: &'static str, dir: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Panini · Trading systems and fractals (S&C V25:3 / V25:4 Traders' Tips)", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }
}
pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        def(MA, "Panini MA system: close beyond the 20- and 80-day averages of highs / lows with both rising / falling, exit at the 80-day average", "Long/Short", &[
            "E|\"if Close > FastHighAverage and Close > SlowHighAverage and FastHighAverage > FastHighAverage[FastLength] and SlowHighAverage > SlowHighAverage[SlowLength] ... then Buy next bar market\"; the short mirrors with the averages of lows",
            "X|\"Exit long trade if the close is below the SlowLength day MA of lows\"; \"Exit short trade if the close is above the SlowLength day MA of highs\""], NOTE_MA),
        def(BO, "Panini Breakout: new 20-day high buys, new 20-day low sells short, stop and reverse", "Long/Short", &[
            "E|\"if High > HighestHigh[1] ... Buy next bar market\"; \"if Low < LowestLow[1] ... Sellshort next bar at market\" (Length 20)",
            "X|No separate exit: the opposite breakout reverses the position"], NOTE_BO),
        def(RS, "Panini RSI system: short when RSI(14) crosses over 65, cover when it crosses below 35", "Short", &[
            "E|\"if RSIValue crosses over 65 ... then Sellshort next bar at market\"",
            "X|\"Exit the short position if the Length day RSI of close prices crosses below 35\""], NOTE_RS),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { MA => Some((MA, "Panini MA system", "average of highs / lows")), BO => Some((BO, "Panini Breakout", "N-day breakout reversal")), RS => Some((RS, "Panini RSI system", "RSI 65 / 35 short")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        MA => Some(vec![p("fast", "FastLength (printed 20)", 20., 5., 60., 1.), p("slow", "SlowLength (printed 80)", 80., 30., 200., 1.)]),
        BO => Some(vec![p("length", "Length of the breakout window (printed 20)", 20., 5., 100., 1.)]),
        RS => Some(vec![p("length", "RSI length (printed 14)", 14., 2., 50., 1.), p("hi", "Short when RSI crosses over (printed 65)", 65., 50., 90., 1.), p("lo", "Cover when RSI crosses below (printed 35)", 35., 10., 50., 1.)]),
        _ => None,
    }
}

fn avg(v: &[f64], n: usize) -> Vec<f64> { let mut o = vec![f64::NAN; v.len()]; for t in n - 1..v.len() { o[t] = v[t + 1 - n..=t].iter().sum::<f64>() / n as f64; } o }

/// Walks the bars from `start`: act(t, pos) gives the position wanted from the next open (None = keep it).
fn walk(x: &Ctx, start: usize, to: usize, mut act: impl FnMut(usize, f64) -> Option<f64>) -> Vec<Trade> {
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for t in start..to {
        let pos = cur.map_or(0.0, |c| c.0);
        let Some(w) = act(t, pos) else { continue };
        if w == pos { continue; }
        let f = t + 1;
        if let Some((d, e)) = cur.take() { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: f, exit_px: x.o[f], reason: "Exit / reversal".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] }); }
        if w != 0.0 { cur = Some((w, f)); }
    }
    if let Some((d, e)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !matches!(id, MA | BO | RS) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (c, h, l) = (&x.c, &x.h, &x.l);
    Some(match id {
        MA => {
            let (f, s) = (g("fast", 20.).round() as usize, g("slow", 80.).round() as usize);
            let (fh, sh, fl, sl) = (avg(h, f), avg(h, s), avg(l, f), avg(l, s));
            walk(x, from.max(2 * s.max(f) - 1), to, |t, pos| {
                let long = c[t] > fh[t] && c[t] > sh[t] && fh[t] > fh[t - f] && sh[t] > sh[t - s];
                let short = c[t] < fl[t] && c[t] < sl[t] && fl[t] < fl[t - f] && sl[t] < sl[t - s];
                let mut w = pos;
                if long && w <= 0.0 { w = 1.0; }
                if short && w >= 0.0 { w = -1.0; }
                if w > 0.0 && c[t] < sl[t] { w = 0.0; }
                if w < 0.0 && c[t] > sh[t] { w = 0.0; }
                Some(w)
            })
        }
        BO => {
            let n = g("length", 20.).round() as usize;
            walk(x, from.max(n), to, |t, pos| {
                let hh = h[t - n..t].iter().cloned().fold(f64::MIN, f64::max);
                let ll = l[t - n..t].iter().cloned().fold(f64::MAX, f64::min);
                let mut w = pos;
                if h[t] > hh { w = 1.0; }
                if l[t] < ll { w = -1.0; }
                Some(w)
            })
        }
        _ => {
            let (n, hi, lo) = (g("length", 14.).round() as usize, g("hi", 65.), g("lo", 35.));
            let r = super::sarsi::rsi(c, n);
            walk(x, from.max(n + 1), to, |t, pos| {
                let mut w = pos;
                if r[t] > hi && r[t - 1] <= hi && w == 0.0 { w = -1.0; }
                if r[t] < lo && r[t - 1] >= lo && w < 0.0 { w = 0.0; }
                Some(w)
            })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panini_runs() {
        let r = super::super::sctraub::tests::bars(2500);
        let x = Ctx::new(&r, &r, &[]);
        for id in [MA, BO, RS] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.len() > 2, "{id}");
            for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        }
    }
}
