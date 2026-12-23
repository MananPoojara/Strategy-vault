//! Victor Niederhoffer and Laurel Kenner, "Practical Speculation" (Wiley, 2003). Book id `pspec`. Lane K1 (catalogue-1214, D050929).
//! Ch.15 (p.296-297): buy IBM at the close of a day it falls 3 (or 5) percent, hold two days. Lane K2 (R4 #614): Ch.3 (p.121-122) VIX swing
//! system.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "pspec";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book tests IBM only; the card runs on one stock or ETF at a time from the vault data (US and India), so other symbols are a declared application of the same rule.",
    basis: "Niederhoffer and Kenner, Practical Speculation (2003), Ch.15 p.296-297, Table 15.1; independent check authors/catalog-1214/k1/pspec_ref.py.",
};

pub const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] (1) A 'drop' is a close at least the stated percent below the previous close (the book gives no definition); (2) 'hold two days' = sold at the close two trading days after the entry close. The sample ('over the past decade', undated) and costs are not stated; no costs here. Printed (p.296-297, Table 15.1, Niederhoffer Investments): IBM after a 3 percent drop +0.6 percent in two days (about once a month), after a 5 percent drop +1.6 percent (about once a quarter), losing about a third of the time. (3) One position at a time: a drop while a trade is open is skipped, and a new trade can start only on a bar after the previous exit bar (the engine does not allow overlapping or same-bar re-entry trades).";

pub const VIX_NOTE: &str = "[3 card-specific unstated choices (R4 #339)] (1) 'The first time the VIX closed above 30' = a close above 30 while flat (30 and 25 exactly give no signal); (2) the signal is filled at the next session's open, because the volatility close is published after the stock close (p.fill = 1 is the book's own same-close booking, a labelled option); (3) the VIX is the index of the time, today's VXO: the printed table's 39.96 on 27 Oct 1997 is the VXO, not today's VIX (p.src = 1 is a labelled option). Printed (p.121-122, Figure 3.5): S&P 500, since October 1997, 12 trades, 10 wins, 3.4 percent average, 44.5 days; the 12th of September 2001 to November 2001 is the last closed one. The same book section says the futures; the printed prices are the cash index. Long only. Runs where the VXO exists (1986 to 2021-09-23).";

const IDS: [&str; 3] = ["pspec_drop3", "pspec_drop5", "pspec_vix_swing"];

fn card2(id: &'static str, name: &'static str, group: &'static str, needs_series: &'static [&'static str], rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series, book: BOOK, rules, notes, claim: None }
}
fn card(id: &'static str, name: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Ch 15 · The Fine Art of Bargaining for an Edge", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
}
pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        card("pspec_drop3", "Buy the close after a 3 percent drop, hold two days", &["E|\"What happens when you buy at the close of a day in which IBM declines 3 percent and hold two days?\" (p.296)", "X|Sold at the close two trading days later (\"percent change after 2 days\", Table 15.1, p.297)"]),
        card("pspec_drop5", "Buy the close after a 5 percent drop, hold two days", &["E|\"The results show that you make 0.6 percent after a 3 percent drop, and 1.6 percent after a 5 percent drop.\" (p.296): the same trade with a 5 percent filter", "X|Sold at the close two trading days later (Table 15.1, p.297)"]),
        card2("pspec_vix_swing", "VIX swing: buy above 30, sell below 25", "Ch 3 · Testing the VIX indicator", &["VXO_OHLC.Close"], &["E|\"buying S&P 500 futures the first time the VIX closed above 30\" (p.120)", "X|\"selling them the first time the VIX closed below 25\" (p.120)"], VIX_NOTE),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { Some(match id {
    "pspec_drop3" | "pspec_drop5" => ("pspec_drop", "Niederhoffer: buy after a big daily drop", "Practical Speculation"),
    "pspec_vix_swing" => ("pspec_vix", "Niederhoffer: VIX swing 30 / 25", "Practical Speculation"),
    _ => return None,
}) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "pspec_drop3" | "pspec_drop5" => Some(vec![p("drop_pct", "One-day close-to-close fall of at least (%)", if id == "pspec_drop5" { 5. } else { 3. }, 1., 10., 0.5), p("hold", "Trading days held", 2., 1., 10., 1.)]),
        "pspec_vix_swing" => Some(vec![p("buy", "Buy when the VXO closes above (book: 30)", 30., 10., 80., 1.), p("sell", "Sell when it closes below (book: 25)", 25., 5., 60., 1.), p("src", "0 = VXO, the index of the book's time (default); 1 = today's CBOE VIX (India VIX on NSE)", 0., 0., 1., 1.), p("fill", "0 = next open (default); 1 = the signal close, as the book books it", 0., 0., 1., 1.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
    if id == "pspec_vix_swing" { return Some(vix_swing(x, from, to, &g)); }
    let (d, n) = (g("drop_pct") / 100., g("hold").round().max(1.) as usize);
    let c = &x.c;
    let mut out = Vec::new();
    let mut free = 0usize; // first bar a new entry may use
    for t in from.max(1)..=to {
        if t + n > to { break; }
        if t >= free && c[t] / c[t - 1] - 1. <= -d {
            free = t + n + 1;
            out.push(Trade { dir: 1., legs: vec![Leg { i: t, px: c[t], w: 1. }], exit_i: t + n, exit_px: c[t + n], reason: "close two days later".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] });
        }
    }
    Some(out)
}

fn trade(i: usize, px: f64, exit_i: usize, exit_px: f64, reason: &str, kind: &'static str, sig: usize, open: bool) -> Trade {
    Trade { dir: 1., legs: vec![Leg { i, px, w: 1. }], exit_i, exit_px, reason: reason.into(), entry_kind: kind, signal_i: sig, open, exits: vec![] }
}
fn vix_swing(x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let Some(v) = x.series(if g("src") >= 0.5 || super::tselhs::india(x) { "VIX.Close" } else { "VXO_OHLC.Close" }) else { return vec![] };
    let (buy, sell, same) = (g("buy"), g("sell"), g("fill") >= 0.5);
    let (mut out, mut cur): (Vec<Trade>, Option<(usize, f64, usize)>) = (Vec::new(), None);
    for t in from..=to {
        if !same && t == to { break; }
        let (i, px, kind) = if same { (t, x.c[t], "close") } else { (t + 1, x.o[t + 1], "open") };
        match cur {
            None if v[t] > buy => cur = Some((i, px, t)),
            Some((ei, ep, sig)) if v[t] < sell => { out.push(trade(ei, ep, i, px, "volatility index closed below the sell level", kind, sig, false)); cur = None; }
            _ => {}
        }
    }
    if let Some((ei, ep, sig)) = cur { out.push(trade(ei, ep, to, x.c[to], "open", if same { "close" } else { "open" }, sig, true)); }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cards_and_params() {
        assert_eq!(catalogue().len(), 3);
        for c in catalogue() { assert!(params(c.id).is_some(), "{}", c.id); assert!(family_of(c.id).is_some()); }
        assert_eq!(params("pspec_drop5").unwrap()[0].def, 5.);
    }
}
