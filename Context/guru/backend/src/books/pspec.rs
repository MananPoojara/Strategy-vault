//! Victor Niederhoffer and Laurel Kenner, "Practical Speculation" (Wiley, 2003). Book id `pspec`. Lane K1 (catalogue-1214, D050929).
//! Only rule in the book that is complete and mechanical: Ch.15 (p.296-297), buy IBM at the close of a day it falls 3 (or 5) percent, hold two days.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "pspec";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book tests IBM only; the card runs on one stock or ETF at a time from the vault data (US and India), so other symbols are a declared application of the same rule.",
    basis: "Niederhoffer and Kenner, Practical Speculation (2003), Ch.15 p.296-297, Table 15.1; independent check authors/catalog-1214/k1/pspec_ref.py.",
};

pub const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] (1) A 'drop' is a close at least the stated percent below the previous close (the book gives no definition); (2) 'hold two days' = sold at the close two trading days after the entry close. The sample ('over the past decade', undated) and costs are not stated; no costs here. Printed (p.296-297, Table 15.1, Niederhoffer Investments): IBM after a 3 percent drop +0.6 percent in two days (about once a month), after a 5 percent drop +1.6 percent (about once a quarter), losing about a third of the time. (3) One position at a time: a drop while a trade is open is skipped, and a new trade can start only on a bar after the previous exit bar (the engine does not allow overlapping or same-bar re-entry trades).";

const IDS: [&str; 2] = ["pspec_drop3", "pspec_drop5"];

fn card(id: &'static str, name: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Ch 15 · The Fine Art of Bargaining for an Edge", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
}
pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        card("pspec_drop3", "Buy the close after a 3 percent drop, hold two days", &["E|\"What happens when you buy at the close of a day in which IBM declines 3 percent and hold two days?\" (p.296)", "X|Sold at the close two trading days later (\"percent change after 2 days\", Table 15.1, p.297)"]),
        card("pspec_drop5", "Buy the close after a 5 percent drop, hold two days", &["E|\"The results show that you make 0.6 percent after a 3 percent drop, and 1.6 percent after a 5 percent drop.\" (p.296): the same trade with a 5 percent filter", "X|Sold at the close two trading days later (Table 15.1, p.297)"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { IDS.contains(&id).then_some(("pspec_drop", "Niederhoffer: buy after a big daily drop", "Practical Speculation")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "pspec_drop3" | "pspec_drop5" => Some(vec![p("drop_pct", "One-day close-to-close fall of at least (%)", if id == "pspec_drop5" { 5. } else { 3. }, 1., 10., 0.5), p("hold", "Trading days held", 2., 1., 10., 1.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_cards_and_params() {
        assert_eq!(catalogue().len(), 2);
        for c in catalogue() { assert!(params(c.id).is_some(), "{}", c.id); assert!(family_of(c.id).is_some()); }
        assert_eq!(params("pspec_drop5").unwrap()[0].def, 5.);
    }
}
