//! The Market Technicians Association, 'CMT Level II: Theory and Analysis' (2016), Ch.10 'Trading Systems', p.333 (PDF p.333): Woodshedder's long-term indicator, the 'ROC method'.
//! Buy when the 5-day ROC is below the 252-day ROC for two consecutive days; exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days.
//! Book id `cmtl2`. Lane K1 (catalogue-1214, D041908). Independent reference authors/conv-1123/K1/cat1214/cmtl2_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cmtl2";
const ID: &str = "cmtl2_roc_woodshedder";

const NOTE: &str = "[3 card-specific unstated choices] The text prints (p.333): 'Another classic method for trading the major index is Woodshedder's long-term indicator. The rules are: Buy when the 5-day ROC (rate-of-change) is below the 252-day ROC for two consecutive days. Exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days. When there is no position, the system earns one-half of the cash 3-month T-bill rate.' Figure 10.4 compares it with the Golden Cross on SPY from 15 April 1994 to September 2011 (no costs) and the text prints an annualized volatility of 14.1% (Golden Cross 10.5%); no trade list or return figure is printed in the text. Unstated: (1) ROC is the ratio close / close n days ago - 1 (the ordering of the two ROCs is the same for the percent form); (2) the second consecutive day is read on its close and the trade fills at that close; (3) the interest on the cash while out (one-half of the T-bill rate) is not applied, trade returns are price returns. Long only, as printed. Run on US index / ETF closes as printed (SPY, SPX); NSE indices are a declared adaptation (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Woodshedder long-term indicator (CMT Level II): long while the 5-day ROC sits below the 252-day ROC", group: "CMT · Level II Trading Systems", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Buy when the 5-day ROC (rate-of-change) is below the 252-day ROC for two consecutive days.\" (p.333)",
            "X|\"Exit the long when the 5-day ROC is above the 252-day ROC for two consecutive days.\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("cmtl2_roc_woodshedder", "Woodshedder ROC method", "short ROC against long ROC")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Short ROC days (printed 5)", 5., 2., 30., 1.), p("slow", "Long ROC days (printed 252)", 252., 60., 400., 1.), p("days", "Consecutive days (printed 2)", 2., 1., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.0) as usize;
    let (nf, ns, k) = (g("fast", 5.), g("slow", 252.), g("days", 2.));
    let c = &x.c;
    let roc = |t: usize, n: usize| c[t] / c[t - n] - 1.0;
    let (mut below, mut above) = (0usize, 0usize);
    let mut out = Vec::new();
    let mut cur: Option<usize> = None;
    for t in ns.max(nf)..=to {
        let (a, b) = (roc(t, nf), roc(t, ns));
        below = if a < b { below + 1 } else { 0 };
        above = if a > b { above + 1 } else { 0 };
        if t < from { continue; }
        match cur {
            None if below >= k => cur = Some(t),
            Some(e) if above >= k => {
                out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: format!("{nf}-day ROC above the {ns}-day ROC for {k} days"), entry_kind: "close", signal_i: e, open: false, exits: vec![] });
                cur = None;
            }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cmtl2_is_long_only_and_alternates() {
        let r = super::super::sctraub::tests::bars(700);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|q| q.dir > 0.0));
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
    }
}
