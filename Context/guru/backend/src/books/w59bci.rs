//! Earik Bean, "Trading with Wave59: Technicals" (research share copy D043065), Bonus Chapter "Balanced Centerline Indicator" (BCI), printed pp.117-119 (pdf pp.60-61).
//! "BCI = Square Root (High * Low)" of today's bar; "If tomorrow's opening price is above today's BCI calculation, then sell at the market. If tomorrow's opening price is below today's BCI calculation, then buy at the market. We won't use any stops, and will constantly be in the market either long or short."
//! Book id `w59tw`, card `w59tw_bci`. Lane K5 (19 Dec 2026), D043065. Norgate daily back-adjusted continuous futures S&P 500 (&SP), US T-bond (&ZB), soybeans (&ZS). Independent reference authors/conv-1214/k5/w59bci/w59bci_ref.py.
use super::rbtie::mk;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "w59tw";
pub const ID: &str = "w59tw_bci";
pub const IBM: &str = "IBM";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed rule on the printed markets; unverified] BCI = square root of (high x low) of the day; at the next open: open above the BCI -> sell short, open below -> buy, both at the market, no stops, always in the market (the position changes only when the side of the open against the BCI changes; an open exactly on the BCI keeps the position). The printed table (S&P 500 1982-2000 net USD 364,007 with 63.42% correct trades; US T-bonds 1984-2000 USD 138,375, 64.76%; soybeans 1968-2000 USD 250,237, 66.18%; IBM one share 1970-1998 USD 32.96, 59.93%) states no trade counts, no costs and no contract size; the gate row compares what can be compared. 4 unstated choices (R4 #339): (1) the continuous series is the Norgate back-adjusted one the engine serves (the book's data vendor and contract handling are not stated), so the high x low root is on adjusted prices; (2) an open exactly on the BCI keeps the position; (3) dollar profit is points x the contract value (S&P 500 USD 500 per point to 1997-11-02 and USD 250 after, T-bond USD 1,000, soybeans USD 50 per cent), no cost; (4) the first signal is the first bar with a prior day. IBM, the fourth printed market, runs on the split-adjusted Norgate share (the book's price basis is not stated), one share, no cost: 1970-1998 gives 3,721 closed trades, USD 66.58 and 60.25% correct against USD 32.96 and 59.93% printed; why the profit is about double is not established. The default IBM run is the whole file, not the printed 1970-1998.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bean Balanced Centerline Indicator: always in the market, short when the open is above the prior day's square root of high x low, long when below (daily futures and IBM)", group: "Trading with Wave59 · BCI", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"BCI = Square Root ( High * Low )\" (p.118)",
            "E|\"If tomorrow's opening price is above today's BCI calculation, then sell at the market. If tomorrow's opening price is below today's BCI calculation, then buy at the market.\" (p.118)",
            "X|\"We won't use any stops, and will constantly be in the market either long or short\" (p.118): the opposite signal is the exit"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Balanced Centerline Indicator", "sqrt(high x low), open against it")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { reviewed(id).then(Vec::new) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = vec![];
    let mut cur: Option<(f64, usize, f64, usize)> = None;
    for t in from.max(1)..=to {
        let (hh, ll) = (h[t - 1], l[t - 1]);
        if !(hh > 0. && ll > 0.) { continue; }
        let bci = (hh * ll).sqrt();
        let d = if o[t] > bci { -1. } else if o[t] < bci { 1. } else { continue };
        if cur.map_or(false, |k| k.0 == d) { continue; }
        if let Some((cd, ei, ef, sg)) = cur.take() { out.push(mk(cd, ei, ef, "open", t, o[t], "opposite BCI side", false, sg)); }
        cur = Some((d, t, o[t], t - 1));
    }
    if let Some((cd, ei, ef, sg)) = cur { out.push(mk(cd, ei, ef, "open", to, c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn flips_with_the_open_against_the_bci() {
        let mk_row = |d: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: format!("2000-01-{:02}", d), open: o, high: h, low: l, close: c, volume: None };
        // bci of day 1 = sqrt(110 * 90) = 99.5: open 101 above -> short; day 2 bci = sqrt(104*96) = 99.9: open 98 below -> long
        let r = vec![mk_row(1, 100., 110., 90., 100.), mk_row(2, 101., 104., 96., 100.), mk_row(3, 98., 103., 97., 100.), mk_row(4, 99., 101., 99., 100.), mk_row(5, 99.9, 101., 99., 100.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 4, &Params::new()).unwrap();
        assert_eq!(t.len(), 2, "{} trades", t.len());
        assert!(t[0].dir < 0. && !t[0].open && t[1].dir > 0. && t[1].open);
        assert!(params(ID).unwrap().is_empty() && run("x", &x, 0, 4, &Params::new()).is_none());
    }
}
