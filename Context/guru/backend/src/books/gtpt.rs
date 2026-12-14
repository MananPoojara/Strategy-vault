//! Wayne Grennan, "Investing: More Success, Less Stress with TrendPoint!" (2002; book id `gtpt`; catalogue row D050828; research share copy, OCR). The TrendPoint! rule (printed p.11-19, 27 and 72 and
//! the chapters on BP/SP% selection): sell at the next open after a close below (1 - SP%) times the highest close since the purchase; buy back at the next open after a close above
//! (1 + BP%) times the lowest close since the sale; the author sets BP% = SP% and takes the value from the last twelve months of prices (10-20% for ordinary stocks, 25% for Nortel, 6% for the
//! DJIA). Lane K3 (14 Dec 2026). Reference authors/conv-1123/K3/gtpt_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gtpt";
const ID: &str = "gtpt_trendpoint";

const NOTE: &str = "[4 counted unstated choices (R4 #339/#400)] The book prints worked examples on Nortel (25%) and the DJIA (6%) but no table of results for a fixed percentage, and says the percentage is chosen by the user per stock from the previous twelve months; the default here is 10% (the low end of its 10-20% range for ordinary stocks), shown as a parameter, with BP% = SP% as the author does. (1) Start: the book's first purchase also needs a fundamentals judgement and a 'last turning point' check; here the run starts out of the stock and the reference low is the lowest close from the start of the window, so the first buy is the first close above (1 + BP%) times that low; after a sale the reference low restarts at the close of the day the sale is filled. (2) The peak for the sell level includes the close of the day the position was filled. (3) The signal is read at the close and the fill is the next day's open 'regardless of opening price' (p.19, the worked Nortel example), with no costs; the book (p.27) says its own tests used daily closes for the decision but intraday values for the transactions ('I would sell as soon as the price fell to X% below that, rather than when it closed'): the close-then-next-open reading of p.19 is the one taken here, the printed alternative is not run, and it adds no fifth choice. The 10% default is the book's 'less volatile' value (p.11), consistent with its remark that a slightly lower value suits closing prices (p.35). (4) The fundamentals filter ('TrendPoint! does not compel buying') is not applied, so every buy point is bought; a position held at the last bar is marked at that close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "TrendPoint!: sell after a close SP% below the peak since purchase, buy back after a close BP% above the low since the sale", group: "Grennan · TrendPoint!",
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "E|\"when the price rises the BP% amount from its lowest point since you sold, you buy the stock back\" (p.72); \"we buy at the open the next day\" after the close above (1 + BP%) x the low (p.19)",
            "X|\"Our SP would be 0.75 x 104.175 ... The stock's closing price first fell below this ... TrendPoint! dictates that we sell the following day, regardless of opening price\" (p.18-19)",
            "F|\"My own approach is to give BP% and SP% the same value\"; \"a more volatile stock might be given an SP% of 20%, a less volatile one a value of 10%\" (p.11)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("gtpt", "TrendPoint! percentage filter", "BP/SP percent trailing filter")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("sp", "Sell percent SP% (book range 10-20)", 10., 2., 30., 1.), p("bp", "Buy percent BP% (book: same as SP%)", 10., 2., 30., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (sp, bp) = (g("sp", 10.) / 100., g("bp", 10.) / 100.);
    let (o, c) = (&x.o, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<usize> = None;
    let mut peak = 0.0f64;
    let mut low = c[from];
    for t in from..to {
        match pos {
            None => {
                low = low.min(c[t]);
                if c[t] > low * (1. + bp) { pos = Some(t + 1); peak = 0.; }
            }
            Some(e) => {
                peak = peak.max(c[t]);
                if c[t] < peak * (1. - sp) {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: o[e], w: 1.0 }], exit_i: t + 1, exit_px: o[t + 1], reason: "close below the peak less SP%".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] });
                    pos = None; low = f64::INFINITY;
                }
            }
        }
    }
    if let Some(e) = pos { if e <= to { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: o[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gtpt_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
}
