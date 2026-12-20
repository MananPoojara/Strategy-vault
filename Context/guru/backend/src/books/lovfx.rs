//! J.L. Lord, "Option Greeks for Profit" (research share, D001173), ch. on the VIX, "VIX FIX" (VF) pp.192-197 (printed pages; pdf = printed + 2).
//! VF = VIX close / the 200-day average of the VIX closes (p.192: 14.01 / 17.59 = 0.797). "Extreme" High = 1.70, Low = 0.80 (p.196-197); book table p.197: after 1.70 the market was 5% higher 10 trading days later, 7% higher 20 days later; after 0.80, 5% lower (10) and 9% lower (20).
//! Book id `lovfx`. Lane K5 (20 Dec 2026, lead assignment 15:28, audit report D001173). One card, `hold` = 10 (default) or 20 trading days.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "lovfx";
pub const ID: &str = "lovfx_vf";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Held: 7 unstated readings, listed singly, more than the 4 allowed (R4 #339); no results published] Lord defines VF = VIX close / 200-day average of the VIX closes (p.192) and calls VF >= 1.70 the high extreme (go long the market) and VF <= 0.80 the low extreme (get short), then prints what the market did after those levels: 10 and 20 trading days later 5% / 7% higher after 1.70, 5% / 9% lower after 0.80 (p.197). Book market: the Dow. The book does not state: (1) which index is traded (DJI/DIA book example; SPX, SPY, NIFTY with India VIX would be adaptations); (2) a signal is the first close in the zone, not every close; (3) one position at a time; (4) a signal on the bar that ends a trade is ignored; (5) the hold is counted from the signal close (10 or 20 days) and filled at the next open; (6) the 200-day average includes today's close; (7) the average runs over the VIX closes of the instrument's own trading days; and trading the underlying instead of the book's option structures (BWB, ratio spreads) is a further card-specific change. Engine conventions, not counted: next-open fill after a close signal, no costs, one unit, end-of-data close. The printed table gives averages over the author's own history with no dates; nothing is compared and no result of this card is published.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lord VIX FIX: long the Dow when VIX / its 200-day average >= 1.70, short when <= 0.80, hold 10 (or 20) trading days", group: "Lord · Option Greeks for Profit (VIX FIX)", session: 0, dir: "Long/Short",
        status: Status::NotTestable("held: 7 unstated readings listed singly (index, first close in the zone, one position at a time, signal on the exit bar, hold counted from the signal close, 200-day average includes today, average over the instrument's own VIX days) plus the option structures replaced by the underlying; more than the 4 allowed"), needs_volume: false, needs_vix: true, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"VIX / VIX 200dma = VIX FIX\" (p.197: 14.01 / 17.59 = 0.797 = .80)",
            "E|\"High Extreme = 1.70\": go long the market (p.195-197: \"Most instances, this is where you will want to start taking a position on the long side\"; the table on p.197 follows the market 10 and 20 trading days after 1.70)",
            "E|\"Low Extreme = .80\": get short (p.195 \"Get short NOW!\"; p.197 table 10 and 20 trading days after 0.80)",
            "X|\"Once a buy or sell signal is initiated by the VF, the move usually takes 10-20 trading days to work through\" (p.198): exit after 10 (default) or 20 trading days",
        ], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Lord VIX FIX", "VF 1.70 / 0.80, 10 / 20 days")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "hold", label: "Hold (trading days)", def: 10., min: 5., max: 40., step: 5. }])
}

/// VF per bar: VIX close / mean of the last 200 VIX closes on this instrument's own bars (NaN until 200 exist, and on bars with no VIX bar).
fn vf(x: &Ctx, to: usize) -> Vec<f64> {
    let (mut out, mut win) = (vec![f64::NAN; to + 1], std::collections::VecDeque::<f64>::new());
    let mut sum = 0.;
    for i in 0..=to {
        if !x.vix.has_bar(i) { continue; }
        let v = x.vix.close[i];
        win.push_back(v); sum += v;
        if win.len() > 200 { sum -= win.pop_front().unwrap(); }
        if win.len() == 200 { out[i] = v / (sum / 200.); }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.c.len() { return None; }
    let hold = p.get("hold").copied().unwrap_or(10.0).round().max(1.0) as usize;
    let f = vf(x, to);
    let zone = |v: f64| if v >= 1.70 { 1i8 } else if v <= 0.80 { -1 } else { 0 };
    let (mut tgt, mut left, mut dir, mut prev) = (vec![0i8; to + 1], 0usize, 0i8, 0i8);
    for i in 0..=to {
        if left > 0 { tgt[i] = dir; left -= 1; }
        if f[i].is_nan() { continue; }
        let z = zone(f[i]);
        // first close in the zone, flat (the position is flat from the bar after `hold` bars of holding)
        if z != 0 && z != prev && tgt[i] == 0 && i > 0 && tgt[i - 1] == 0 { dir = z; left = hold; tgt[i] = dir; left -= 1; }
        prev = z;
    }
    Some(target_trades(x, &tgt, from, to, true, "VF hold elapsed"))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && reviewed(def.id),
    label: "Lord's VIX FIX trades the Dow in his example (options structures not modelled); it runs on DJI and DIA with the VIX (the book's market), and on SPX, SPY (VIX) and NIFTY 50, NIFTY BANK (India VIX) as declared adaptations (R4 #376/#476).",
    basis: "J.L. Lord, Option Greeks for Profit, VIX chapter pp.192-198 (VIX FIX = VIX / its 200-day average; extremes 1.70 and 0.80)",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(d: usize, c: f64) -> Row { Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + d / 360, d % 360 / 30 + 1, d % 30 + 1), open: c, high: c, low: c, close: c, volume: None } }
    #[test]
    fn long_after_a_vf_spike_short_after_a_vf_collapse_held_hold_days_one_at_a_time() {
        let n = 700;
        let px: Vec<Row> = (0..n).map(|i| row(i, 100. + i as f64)).collect();
        // VIX 20 flat, x2 on day 300 (VF = 2/(1+1/200) ~ 1.99 >= 1.70), then 20 again; 0.5x on day 500 (VF < 0.80)
        let vix: Vec<Row> = (0..n).map(|i| row(i, if i == 300 || i == 301 { 40. } else if i == 500 { 8. } else { 20. })).collect();
        let x = Ctx::new(&px, &px, &vix);
        let t = run(ID, &x, 0, n - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2, "{:?}", t.iter().map(|z| (z.dir, z.legs[0].i, z.exit_i)).collect::<Vec<_>>());
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1.0, 301, 311), "signal close 300, next open, 10 bars");
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].exit_i), (-1.0, 501, 511));
        let mut p = Params::new(); p.insert("hold".into(), 20.);
        let t20 = run(ID, &x, 0, n - 1, &p).unwrap();
        assert_eq!(t20[0].exit_i, 321);
        assert!(run("lovfx_x", &x, 0, 5, &Params::new()).is_none());
    }
}
