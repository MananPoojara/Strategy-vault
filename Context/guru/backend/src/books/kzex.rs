//! Jeffrey Owen Katz & Donna McCormick, "Testing Exit Strategies" (Stocks & Commodities V16:3, March 1998, pp.135-141; research share
//! Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V16/C03/021EXIT.pdf) and "Using Trailing Stops In Exit Strategies" (V16:4,
//! pp.198-203, V16/C04/032USE.pdf): the standard countertrend entry of the study with the four-day exit and no stops. Book id `kzex`.
//! Lane K1 (2 Dec 2026, queue row AUDA2352); independent reference authors/conv-1123/K1/q9a2352/kzex_ref.py. Orders run in `rrsim`.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rrsim::{g, o, pd, run_ts, sdef, A, P};

pub const REVIEWED: &[&str] = &["kzex_countertrend"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 3 unstated choices] The printed C++ (V16:3 sidebar EXITS.CPP): Signal = +1 when more than five bars have passed since the previous signal and the close is below each of the three previous closes in a row (C[t] < C[t-1] < C[t-2] < C[t-3]); -1 for three rising closes; a signal buys (sells) one contract at the next bar's open; any position held 'bse > 3' bars is closed. The study then adds fixed dollar stops, profit targets and trailing stops on a grid; the printed untouched system ('with all stops turned off') is the card. (1) The exit: the code calls exitlongclose / exitshortclose when bars since the entry bar exceed three, the text says 'exit at the next open'; the code is the rule: exit at the close of the fourth bar after the entry bar. (2) 'Bars since the previous signal' is counted from the previous signal bar whether or not it was traded, as in the code; the code's bar 1 is the first bar of the chosen window and its trading loop starts at bar 50 (49 bars after the window start). (3) One contract, no slippage or commission (as printed). Printed: S&P 500 continuous contract 3 Jan 1983 - 30 Jul 1997: net $159,050, drawdown $62,425 with stops off; compared in the gate row. Futures: Norgate &SP (S&P 500, $500 per point to 1997-11-02). Other instruments: instrument swap.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![sdef("kzex", "kzex_countertrend", "Katz study countertrend system: buy after three lower closes (sell after three higher), at most one signal in six bars, out after four days, no stops", "Katz & McCormick · Exit strategies", "Long/Short", Status::Live, &[
        "F|\"If five bars had passed since the previous entry and the market closed down the last three days, go long; if there had been no entry for the last five days and the market had closed up for the last three days, go short.\" (V16:3 p.136); code: bse > 5 && C[cb] < C[cb-1] && C[cb-1] < C[cb-2] && C[cb-2] < C[cb-3]",
        "E|\"If we see a +1, we buy at the open of the next bar; if we see a -1, we sell at the open of the next bar.\" (V16:3, V16:4)",
        "X|\"If we have been in a trade more than four days, we exit at the next open.\" Code: if position and bse > 3, exit on the close. Stops and profit targets are the study's variable; 'with all stops turned off' is the untouched system (net $159,050, drawdown $62,425, S&P 500 1983-1997)."],
        NOTE)]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    reviewed(id).then_some(("kzex_countertrend", "Katz exit-study countertrend system", "three closes, four-day exit"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![pd("hold", "Close the position when bars since the entry bar exceed (printed 3)", 3., 1., 10., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let hold = g(p, "hold", 3.) as usize;
    let c = &x.c;
    let mut eb = from; // bar of the previous signal; bar 1 of the code = the first bar of the chosen window (the code starts at its data start)
    Some(run_ts(x, from, to, |i, st, now, next| {
        let mut sig = 0i8;
        if i >= from + 3 && i - eb > 5 {
            if c[i] < c[i - 1] && c[i - 1] < c[i - 2] && c[i - 2] < c[i - 3] { sig = 1; }
            else if c[i] > c[i - 1] && c[i - 1] > c[i - 2] && c[i - 2] > c[i - 3] { sig = -1; }
        }
        if sig != 0 { eb = i; }
        if i >= from + 49 && sig == 1 { next.push(o(A::Buy, P::Mkt, "LE")); }
        if i >= from + 49 && sig == -1 { next.push(o(A::Sell, P::Mkt, "SE")); }
        if st.pos > 0 && i > st.entry_i && i - st.entry_i > hold { now.push(o(A::Xl, P::Mkt, "LX")); }
        if st.pos < 0 && i > st.entry_i && i - st.entry_i > hold { now.push(o(A::Xs, P::Mkt, "SX")); }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn countertrend_runs() { super::super::nijat::tests::sane(run, REVIEWED); }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "kzex" && reviewed(def.id),
    label: "Printed study on S&P 500 futures; runs on daily indices, ETFs and stocks, US and India, are a declared application, and on the Norgate S&P 500 continuous contract the printed contract.",
    basis: "Katz & McCormick, Stocks & Commodities V16:3 pp.135-141 and V16:4 pp.198-203; independent check authors/conv-1123/K1/q9a2352/kzex_ref.py",
};
