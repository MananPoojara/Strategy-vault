//! Richard Coghlan, "Strategic Cycle Investing" (McGraw-Hill 1993; catalogue row D015912). Book id `cgscy`. Ch.10 closing rule (pdf p.316, book p.308): "stay in bonds as long as the yield curve is positive, and go short as soon as short rates rise above long bond yields"
//! (the text layer of the page is damaged; wording from the lead audit read, which also cites p.314). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cgscy";
const ID: &str = "cgscy_yield_curve";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (pdf p.316): stay in bonds as long as the yield curve is positive; go short as soon as short rates rise above long bond yields; the book reports the rule as effective over the postwar period (no trade count printed). Choices: (1) the rate pair is the FRED 10-year constant maturity yield (DGS10) minus the 3-month bill yield (DTB3), the pair vault-held for the book's long bond yield and short rate; (2) 'go short' is taken literally: the bond ETF is sold short while the curve is inverted (book-literal default); p.short = 0 goes flat instead (labelled option, the other reading of 'go short' as moving to short-term paper); (3) the curve is evaluated on the last trading day of each month from the newest yield prints dated before that day (FRED posts a day's value on the next business day, R4 #861) and the position changes at the next open; (4) the bond is the Treasury ETF the card runs on (TLT, 20+ year, is the longest held; IEF is the 7-10 year). The curve is positive when the 10-year yield is above the 3-month yield; equal or missing yields keep the position. Bond ETF history starts 2002, so the sample is 2002-2025; the book's postwar sample is not reproduced. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Yield curve rule: in bonds while the curve is positive, out when short rates exceed the long yield", group: "Yield-curve bond timing", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DGS10", "DTB3"], book: BOOK,
        rules: &[
            "F|Yield curve = long bond yield minus short rate (10-year DGS10 minus 3-month DTB3 here); positive when the long yield is higher (pdf p.316)",
            "E|\"stay in bonds as long as the yield curve is positive\" (pdf p.316)",
            "X|\"go short as soon as short rates rise above long bond yields\" (pdf p.316): sell the bond short (p.short=0 goes flat instead)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("cgscy", "Coghlan yield-curve bond timing", "monthly curve sign")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "short", label: "Sell the bond short while the curve is inverted (1, as printed; 0 = go flat)", def: 1., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (y10, y3) = (x.series("DGS10_PREV")?, x.series("DTB3_PREV")?);
    let neg: i8 = if p.get("short").copied().unwrap_or(1.) >= 0.5 { -1 } else { 0 };
    let mut tgt = vec![0i8; to + 1];
    // R4 #933: the curve's own month ends before the first bar (same rule: the newest print dated before that day)
    let mut cur = 0i8;
    if let (Some(m10), Some(m3), Some(first)) = (super::full_series("DGS10"), super::full_series("DTB3"), x.r.first()) {
        let old: Vec<&String> = m10.range(..first.date.clone()).map(|d| d.0).collect();
        for (k, d) in old.iter().enumerate() {
            if d[..7] == old.get(k + 1).map_or(&first.date, |n| *n)[..7] { continue; }
            let day = || std::iter::once(d.as_str());
            let (a, b) = (crate::release::prior(day(), m10)[0], crate::release::prior(day(), m3)[0]);
            if a > b { cur = 1; } else if b > a { cur = neg; }
        }
    }
    let before = cur;
    for i in 0..=to {
        let last = i == to || x.r[i + 1].date[..7] != x.r[i].date[..7];
        // R4 #861/#880: a yield dated t is published on the next business day, so the columns hold the print dated before the bar
        if last && y10[i].is_finite() && y3[i].is_finite() {
            if y10[i] > y3[i] { cur = 1; } else if y3[i] > y10[i] { cur = neg; }
        }
        tgt[i] = cur;
    }
    if before != 0 && tgt[0] == before { super::rbtie::drop_first_state(&mut tgt, 0); } // R4 #926
    Some(super::rbtie::target_trades(x, &tgt, from, to, true, "yield curve sign at month end"))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// R4 #861: a yield dated on the month-end bar is not known at that close; the first bar may use the print before it.
    #[test]
    fn month_end_reads_the_yield_of_the_bar_before() {
        let d = ["2000-01-31", "2000-02-01", "2000-02-29", "2000-03-01", "2000-03-02", "2000-03-03"];
        let r: Vec<crate::Row> = d.iter().map(|d| crate::Row { ticker: "T".into(), date: d.to_string(), open: 100., high: 100., low: 100., close: 100., volume: Some(1000.) }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let mut m: std::collections::BTreeMap<String, f64> = d.iter().map(|d| (d.to_string(), 4.)).collect();
        m.insert("2000-01-28".into(), 4.);
        m.insert("2000-02-29".into(), 6.); // inverted only on the February month-end bar
        x.extra.insert("DGS10_PREV".into(), vec![5.; 6]);
        x.extra.insert("DTB3_PREV".into(), crate::release::prior(d.into_iter(), &m));
        let t = run(ID, &x, 0, 5, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i), (1, 1., 1));
    }
}
