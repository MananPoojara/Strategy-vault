//! Adam Warner, "Options Volatility Trading" (McGraw-Hill 2010), Ch.15 "The TradingMarkets 5% Rule" (with the CXO Advisory thinning). Book id `awovt`.
//! Lane K1 (20 Dec 2026, ledger D080911, audit-found). Independent check authors/conv-1123/K1/awovt/awovt_ref.py (plain Python, written from the book text).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "awovt";
const ID: &str = "awovt_vix5";

const NOTE: &str = "[Adapted: 4 unstated details, R4 #400] Printed (Ch.15): \"whenever the VIX has been 5% or more above its 10 day ma\" the S&P 500 does better (0.49% mean over the next five trading days, 1,246 signals); CXO thinning \"no two signals fall within five trading days of each other ... default to the first signal after any five trading-day gap\" (0.25% mean, 492 signals). Unstated, one per item: (1) the 10-day moving average is a simple average; (2) it includes today's VIX close; (3) fill = the close of the signal day (the VIX and the index close together); (4) long only, one position (the low-VIX side is a 'do not buy' filter, not a short rule). As printed (not counted): the five-day hold exits on the close of the fifth trading day after the signal day (with the next-open fill, the fourth close after the entry day) and the next signal is accepted from the sixth trading day after the previous accepted signal. NIFTY 50 runs with India VIX in place of the VIX (R4 #340 adaptation, window from 2009-03).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "TradingMarkets 5% rule: buy the index when the VIX closes 5% or more above its 10-day SMA, hold five trading days (thinned)", group: "Ch.15 Chartin' Them Derivatives", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: true, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"whenever the VIX has been 5% or more above its 10 day ma\" (Ch.15, TradingMarkets 5% Rule): buy the index on the close",
            "X|\"the five trading-day holding intervals after 5% relative high ... VIX rule signals\": sell on the close of the fifth trading day",
            "F|CXO thinning: \"no two signals fall within five trading days of each other ... ignore any signals in the subsequent five trading days\"",
        ], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("awovt", "TradingMarkets 5% VIX rule", "5% / 10-day SMA / 5-day hold")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![
        ParamDef { key: "pct", label: "VIX % above its 10-day SMA", def: 5., min: 1., max: 15., step: 1. },
        ParamDef { key: "hold", label: "Holding days", def: 5., min: 1., max: 20., step: 1. },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from > to || to >= x.c.len() { return None; }
    let t = p.get("pct").copied().unwrap_or(5.0) / 100.0;
    let hold = p.get("hold").copied().unwrap_or(5.0).round().max(1.0) as usize;
    let mut tgt = vec![0i8; to + 1];
    let mut next_ok = 0usize; // first bar a new signal is accepted
    for i in 0..=to {
        if i >= next_ok && x.vix.has_bar(i) && x.vix.stretch_at(i) >= t {
            for k in i..(i + hold).min(to + 1) { tgt[k] = 1; }
            next_ok = i + hold + 1;
        }
    }
    Some(target_trades(x, &tgt, from, to, false, "five-day hold"))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "Warner quotes the TradingMarkets rule on the S&P 500 cash index with the VIX; it runs on SPX and SPY with the CBOE VIX, and on NIFTY 50 with India VIX in place of the VIX (labelled R4 #340 adaptation, window from the India VIX start 2009-03; same pattern as ststw_vix_stretch).",
    basis: "Adam Warner, Options Volatility Trading (2010), Ch.15 The TradingMarkets 5% Rule and CXO thinning",
};
