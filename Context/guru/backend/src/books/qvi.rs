//! JB Marwood, "Quantitative Value Investing: 10 Rules For Buying Stocks & Shares" (2016), the simple test of a new 20-day high / new
//! 20-day low run on each S&P 100 stock 2000-2015 (printed pp.98-99, "Don't let confirmation bias ruin your trading"); research share
//! JOE MARWOOD Research/Value Investing Rules The Marwood Value Model; catalogue book D011957, audit report
//! authors/catalog-1214/audit-reads/reports/D011957.md. Book id `qvi`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/qvi_ref.py. The Marwood Value Model itself needs point-in-time fundamentals and is not coded.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["qvi_hl20"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) A new 20-day high = the bar's high above the highest high of the previous 20 bars (a new 20-day low = the low under the lowest low of the previous 20 bars), traded as a stop at that level; the current bar is not in the window. (2) A bar that opens through the level fills at the open; the exit is looked for from the bar after the entry bar, and a stock that exits on a bar does not re-enter on it. (3) Long only (the book buys the high and closes on the low), one unit per stock, no costs, a position open at the end marked at the close. (4) The book runs it on every S&P 100 stock 2000-2015; here it runs on the held stocks and indices, current members only, so survivorship is a labelled adaptation. The book reports that over 80 percent of the stocks compounded under 5 percent a year (p.99), a figure that is a count over stocks, not a single result, so no number is compared (R4 #368).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "qvi_hl20", name: "Marwood simple test: buy a new 20-day high, close the trade on a new 20-day low (long only)", group: "Quantitative Value Investing (confirmation-bias test, pp.98-99)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "qvi", rules: &[
            "E|\"I took a simple strategy where you buy on a new 20-day high\" (p.98)",
            "X|\"and you sell (close the trade) on a new 20-day low. I applied this simple approach individually to every stock in the S&P 100 universe between 2000 and 2015.\" (p.98)",
            "F|\"Over 80% of stocks in the universe produced a compounded annual return of less than 5% using this strategy, over the 15 years.\" (p.99)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "qvi_hl20").then_some(("qvi_hl20", "Marwood 20-day high and low test", "buy 20-day high, sell 20-day low"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("n_in", "Entry: days in the high (20)", 20., 5., 100., 1.), p("n_out", "Exit: days in the low (20)", 20., 5., 100., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (ni, no) = (g("n_in").round().max(2.) as usize, g("n_out").round().max(2.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let first = ni.max(no);
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    for t in from.max(first)..=to {
        if let Some((e, ep)) = cur {
            if t > e {
                let ll = l[t - no..t].iter().cloned().fold(f64::MAX, f64::min);
                if l[t] < ll || o[t] < ll {
                    let px = if o[t] <= ll { o[t] } else { ll };
                    out.push(mk(1., e, ep, "stop", t, px, "new low", false, t));
                    cur = None;
                }
            }
            continue;
        }
        let hh = h[t - ni..t].iter().cloned().fold(f64::MIN, f64::max);
        if h[t] > hh { let ep = if o[t] >= hh { o[t] } else { hh }; cur = Some((t, ep)); }
    }
    if let Some((e, ep)) = cur { out.push(mk(1., e, ep, "stop", to, c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_new_highs_and_closes_on_new_lows() {
        let r: Vec<Row> = (0..800).map(|i| { let f = i as f64; let c = 100. + 12. * (f / 30.).sin() + 3. * (f / 5.).cos() + 0.03 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("qvi_hl20", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().all(|z| z.dir > 0.));
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        assert!(run("qvi_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "qvi" && reviewed(def.id),
    label: "Marwood tests the 20-day rule on each S&P 100 stock; it runs on stocks, indices and ETFs, US and India (current members only, survivorship labelled).",
    basis: "JB Marwood, Quantitative Value Investing, pp.98-99; independent check authors/catalog-1214/K2w/qvi_ref.py",
};
