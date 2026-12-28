//! Sylvain Vervoort, "Trading Trendline Breaks" (Stocks & Commodities V25:9, Sep 2007), the TradeStation strategy 'ZigZag Percent' printed in the issue's Traders' Tips (pp.76-84;
//! research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/). Book id `zzpct`.
//! Percent-reversal zigzag as a system: a close RetracePct (5) % above the lowest close since the last reversal buys on that close, a close 5 % below the highest close sells short on that
//! close (always in the market). Lane K1 (3 Dec 2026, Q554 tier A, row A4478). Independent reference authors/conv-1123/K1/q554/zzpct_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "zzpct";
const ID: &str = "zzpct_reversal";

const NOTE: &str = "[Declared readings; 1 card-specific unstated choice] The trading rule is the vendor's Traders' Tips code. The article trades hand-drawn trendlines; its MetaStock test code uses Zig, which looks into the future. The Traders' Tips page (V25:9) prints the TradeStation strategy 'ZigZag Percent' (inputs Price = Close, RetracePct 5; the page says it finds the zigzag peaks and troughs in the present without looking at future data, for Vervoort's trendline-break articles; TradeStation does not endorse it as a strategy): on the first bar LowPrice = HighPrice = Price; afterwards LowPrice = min(LowPrice, Price), HighPrice = max(HighPrice, Price); 'if MarketPosition < 1 and Price >= LowPrice * (1 + 0.01 * RetracePct) then Buy this bar on Close (HighPrice = Price) else if MarketPosition > -1 and Price <= HighPrice * (1 - 0.01 * RetracePct) then Sell Short this bar on Close (LowPrice = Price)'. The code is followed literally: the run starts flat on the first bar and the first 5 % move from the first close's running extremes opens the first position. Choice: (1) the system starts at the first bar of the run window (a window starting later changes the running extremes). No other unstated detail. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Percent zigzag reversal (Vervoort, TradeStation ZigZag Percent): buy 5 % off the low, sell short 5 % off the high, on the close", group: "Vervoort · Trading trendline breaks (S&C V25:9)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|RetraceFctrUp = 1 + 0.01 * RetracePct; RetraceFctrDn = 1 - 0.01 * RetracePct; LowPrice / HighPrice = running lowest / highest Price since the last reversal; RetracePct 5, Price = Close",
            "E|\"if MarketPosition < 1 and Price >= LowPrice * RetraceFctrUp then Buy this bar on Close; else if MarketPosition > -1 and Price <= HighPrice * RetraceFctrDn then Sell Short this bar on Close\"",
            "X|No separate exit: the opposite reversal reverses the position on that close"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("zzpct_reversal", "Percent zigzag reversal", "percent retracement from the extreme")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "pct", label: "RetracePct: reversal size in percent (printed 5)", def: 5., min: 1., max: 20., step: 0.5 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let pct = p.get("pct").copied().unwrap_or(5.);
    let (up, dn) = (1.0 + 0.01 * pct, 1.0 - 0.01 * pct);
    let c = &x.c;
    let (mut lo, mut hi) = (c[from], c[from]);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    for t in from + 1..=to {
        let px = c[t];
        if px < lo { lo = px; }
        if px > hi { hi = px; }
        let long_ok = cur.map_or(true, |(d, _)| d < 0.0);
        let short_ok = cur.map_or(true, |(d, _)| d > 0.0);
        let d = if long_ok && px >= lo * up { hi = px; 1.0 } else if short_ok && px <= hi * dn { lo = px; -1.0 } else { continue };
        if let Some((cd, e)) = cur { out.push(Trade { dir: cd, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: px, reason: "Reversal".into(), entry_kind: "close", signal_i: t, open: false, exits: vec![] }); }
        cur = Some((d, t));
    }
    if let Some((d, e)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zzpct_alternates() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].dir == -w[0].dir && w[1].legs[0].i == w[0].exit_i); }
    }
}
