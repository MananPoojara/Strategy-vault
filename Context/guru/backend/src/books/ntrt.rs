//! Steve Burns and Holly Burns, "New Trader, Rich Trader" (2011), the chapter where New Trader builds his trend system (extracted text pp.25-26).
//! His six technical rules: buy a stock as it trends up through its 10-day moving average or bounces off it as support; stop 2% below the purchase price;
//! once the stock is 2% above the 10-day average the stop becomes the 10-day average, moved every day, and is the signal to sell; $2,500 of a $10,000 account per trade;
//! trade the system only when the S&P 500 10-day average is above its 20-day and the index is above its 20-day.
//! Book id `ntrt`. Catalogue D080676, audit report authors/catalog-1214 ledger row. Lane K4 (22 Dec 2026). Daily bars of stocks; the index filter needs BENCH.C.
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ntrt";
const ID: &str = "ntrt_ma10_trend";
pub fn reviewed(id: &str) -> bool { id == ID }
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book builds the system for hand-picked US growth stocks in established uptrends and shows no chart or result; here the printed rules run on daily bars of actual stocks, ETFs and indices (US and NSE) with the S&P 500 (NIFTY 50 for NSE) as the index filter (R4 #340).",
    basis: "Steve and Holly Burns, New Trader, Rich Trader (2011), New Trader's system, rules 1-6; independent check authors/code-1123/k4ntrt/ntrt_ref.py.",
};

const NOTE: &str = "[4 counted unstated readings, one per item] (1) the 10-day and 20-day averages are simple averages of the closes including today, and the book's hand-picked watch list is the instrument you run (not coded); (2) 'trends up through' = a close above the 10-day average after a close at or below it, 'bounces off it as support' = a day whose low reaches the average and whose close ends above it after a close above it, either buys at that close; (3) the 2% stop is checked on the low from the next bar and fills at the stop price (the open if it gaps below); the trailing stop is armed on the close of a bar whose high is 2% above that day's 10-day average, and the position is sold at the close of the first later bar that closes below the 10-day average ('breached and not recovered before the close'); (4) the index filter (index 10-day above 20-day and index close above its 20-day) is read on the signal bar's close, entry only, no sizing change (the book's $2,500 of $10,000 is position size, not a rule on percent returns). Guards listed apart: no new signal is read on the close of a day on which the 2% stop was hit; one position at a time, no entry while the index averages are not defined, and an S&P 500 date without a bar shows the last close for at most 5 bars (the engine's second-series rule).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "10-day average trend: buy the trend up through / bounce off the 10-day, 2% stop, 10-day trailing stop, S&P 500 uptrend filter", group: "New Trader, Rich Trader · New Trader's system",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["BENCH.C"], book: BOOK, rules: &[
            "E|\"New trader would buy stocks on his watch list as they trended up through the 10-day moving average or bounced off it as support\" (rule 1)",
            "X|\"set a stop loss 2% below his purchase price\" (rule 2)",
            "X|\"Once ... his stock ... reached 2% above the 10-day moving average he would then set the stop at the current 10-day moving average, moving it up or down based on the newly figured 10 moving average each day ... his signal to sell because the trend had reversed\" (rule 3)",
            "F|\"He would only trade this system when the S&P 500 chart had the 10-day moving average above the 20-day moving average and the price of the S&P 500 was above the 20-day moving average\" (rule 6)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some((ID, "New Trader's 10-day average trend system", "10-day average, 2% stop, S&P filter"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![
        p("ma", "Trend average days (printed 10)", 10., 3., 50., 1.),
        p("stop", "Initial stop % below the purchase price (printed 2)", 2., 0.5, 10., 0.5),
        p("arm", "Trailing stop starts when the high is this % above the average (printed 2)", 2., 0.5, 10., 0.5),
        p("fast", "Index fast average days (printed 10)", 10., 3., 50., 1.),
        p("slow", "Index slow average days (printed 20)", 20., 5., 100., 1.),
        crate::connors::fill_param(),
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, stop, arm) = (g("ma", 10.).round().max(1.) as usize, g("stop", 2.) / 100., g("arm", 2.) / 100.);
    let (nf, ns) = (g("fast", 10.).round().max(1.) as usize, g("slow", 20.).round().max(2.) as usize);
    let Some(bc) = x.series("BENCH.C") else { return Some(vec![]) };
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let (m, bf, bs) = (sma(c, n), sma(bc, nf), sma(bc, ns));
    let mkt = |i: usize| bf[i].is_finite() && bs[i].is_finite() && bc[i].is_finite() && bf[i] > bs[i] && bc[i] > bs[i];
    let mut out = Vec::new();
    let mut cur: Option<(usize, f64, bool, usize)> = None; // entry bar, entry price, trailing stop armed
    let close_fill = crate::connors::at_close(p);
    let kind = if close_fill { "close" } else { "open" };
    let done = |s: usize, e: usize, px: f64, i: usize, xp: f64, why: &str| Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1. }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: s, open: false, exits: vec![] };
    for i in from.max(1)..=to {
        if let Some((e, px, armed, s)) = cur {
            if i < e { continue; } // filler bars before the fill
            let sl = px * (1. - stop);
            if !armed && l[i] <= sl { out.push(done(s, e, px, i, sl.min(x.o[i]), "2% stop")); cur = None; continue; }
            if armed && m[i].is_finite() && c[i] < m[i] {
                let fill = if close_fill { Some((i, c[i])) } else { crate::connors::next_real(x, i, to).map(|j| (j, x.o[j])) };
                if let Some((j, xp)) = fill { out.push(done(i, e, px, j, xp, "closed below the 10-day average")); cur = None; }
                continue;
            }
            if !armed && m[i].is_finite() && h[i] >= m[i] * (1. + arm) { cur = Some((e, px, true, s)); }
            continue;
        }
        if !m[i].is_finite() || !m[i - 1].is_finite() || !mkt(i) { continue; }
        let through = c[i] > m[i] && c[i - 1] <= m[i - 1];
        let bounce = l[i] <= m[i] && c[i] > m[i] && c[i - 1] > m[i - 1];
        if through || bounce {
            cur = if close_fill { Some((i, c[i], false, i)) } else { crate::connors::next_real(x, i, to).map(|j| (j, x.o[j], false, i)) };
        }
    }
    if let Some((e, px, _, s)) = cur { let mut t = done(s, e, px, to, c[to], "open"); t.open = true; out.push(t); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_only_trend_trades_end_before_the_next_entry_and_need_the_index() {
        let r = super::super::sctraub::tests::bars(1500);
        let mut x = Ctx::new(&r, &r, &[]);
        assert_eq!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().len(), 0, "no index series -> no trades");
        x.extra.insert("BENCH.C".into(), x.c.clone());
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        assert!(t.iter().all(|t| t.dir > 0. && t.exit_i >= t.legs[0].i));
        assert!(run("ntrt_x", &x, 0, 5, &Params::new()).is_none());
    }
}
