//! Richard Coghlan, "Strategic Cycle Investing" (McGraw-Hill 1993; catalogue row D015912). Book id `cgscy`. Ch.10 closing rule (pdf p.316, book p.308): "stay in bonds as long as the yield curve is positive, and go short as soon as short rates rise above long bond yields"
//! (the text layer of the page is damaged; wording from the lead audit read, which also cites p.314). Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cgscy";
const ID: &str = "cgscy_yield_curve";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed (pdf p.316): stay in bonds as long as the yield curve is positive; go short as soon as short rates rise above long bond yields; the book reports the rule as effective over the postwar period (no trade count printed). Choices: (1) the rate pair is the FRED 10-year constant maturity yield (DGS10) minus the 3-month bill yield (DTB3), the pair vault-held for the book's long bond yield and short rate; (2) 'go short' is taken literally: the bond ETF is sold short while the curve is inverted (book-literal default); p.short = 0 goes flat instead (labelled option, the other reading of 'go short' as moving to short-term paper); (3) the curve is evaluated on the last trading day of each month from that day's yields and the position changes at the next open; (4) the bond is the Treasury ETF the card runs on (TLT, 20+ year, is the longest held; IEF is the 7-10 year). The curve is positive when the 10-year yield is above the 3-month yield; equal or missing yields keep the position. Bond ETF history starts 2002, so the sample is 2002-2025; the book's postwar sample is not reproduced. No costs.";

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
    let (y10, y3) = (x.series("DGS10")?, x.series("DTB3")?);
    let neg: i8 = if p.get("short").copied().unwrap_or(1.) >= 0.5 { -1 } else { 0 };
    let mut tgt = vec![0i8; to + 1];
    let mut cur = 0i8;
    for i in 0..=to {
        let last = i == to || x.r[i + 1].date[..7] != x.r[i].date[..7];
        if last && y10[i].is_finite() && y3[i].is_finite() {
            if y10[i] > y3[i] { cur = 1; } else if y3[i] > y10[i] { cur = neg; }
        }
        tgt[i] = cur;
    }
    Some(super::rbtie::target_trades(x, &tgt, from, to, true, "yield curve sign at month end"))
}
