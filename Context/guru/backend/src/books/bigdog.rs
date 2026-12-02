//! %Big Dog (traderassist.com; research share USB HDD 1/TradeStation Systems & Indicators/Big Dog for TS/Open Code.rar -> Open Code.txt, 4,554-byte .ELA). Book id `bigdog`.
//! A TradeStation system on the S&P 500 (Data1) and the T-bond (Data2): buy next bar at market when the S&P closes under its SPLength average while the bond closes over its
//! BondsLen average, "Sell next bar at market" on the mirror (a long exit only: long-only system) plus five exit stops (profit-lock lowest low, break-even, 3 ATR, 3 ATR trail, 2 ATR volatility).
//! Index-only (SPX with the Norgate T-bond back-adjusted close). Lane K1 (2 Dec 2026, Q548 rows J1:2203 / J1:436, two copies of the same code).
//! Independent reference authors/conv-1123/K1/q548/bigdog_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bigdog";
const ID: &str = "bigdog_spbonds";
const BONDS: &str = crate::futures::TBOND_SERIES;

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices] The code (Open Code.txt) is complete and prints no text: SPAvg = Average(Close of Data1, 16), BondsAvg = Average(Close of Data2, 26); Buy next bar at market if Data1 < SPAvg and Data2 > BondsAvg; 'Sell next bar at market' on the mirror: in TradeStation 'Sell' only closes a long (a short needs 'Sell Short'), so the system is long-only. While long, five next-bar sell stops are live (all use the current AvgTrueRange(10), recomputed each bar, not frozen at entry): (a) once the highest close since entry is above EntryPrice + 7 ATR, Sell at Lowest(Low, 3) stop; (b) once it is above EntryPrice + 4 ATR, Sell at EntryPrice stop (break-even); (c) EntryPrice - 3 ATR stop; (d) PosHigh - 3 ATR trail (PosHigh = highest high since the entry bar); (e) EntryPrice - 2 ATR stop. A sixth order 'Sell next bar at High - 3 ATR stop' is live while NOT long: it protects a position that the next bar's market order opens (TradeStation keeps the pending exit order). Fills: a sell stop fills at its level, or at the open when the bar opens through it; the highest live stop level is the one that fills first. Choices: (1) Data2 is the CBOT T-bond continuous future, Norgate back-adjusted close (R4 #293 (2): the 26-bar average is taken on the back-adjusted series; the code does not name the bond series), Data1 the SPX cash index; (2) TradeStation's AvgTrueRange is the simple average of the true range of the last 10 bars; (3) an order generated at one close fills at the next open (market) or inside the next bar (stops), a stop is tested after a same-bar market entry; (4) the first bar of a run starts flat and the signals of the bars before it are not used. Defaults are the code's inputs: SPLength 16, BondsLen 26, ProfATRs 7, ATRLen 10, ExitBars 3, BEATRs 4, PATRs 3, TrailATR 3, VolATRs 2. Index-only: SPX only (the bond series is a US one).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "%Big Dog: buy the S&P 500 under its 16-day average while bonds are over their 26-day average, leave on the mirror signal or one of five ATR stops (long only)", group: "Big Dog · S&P vs Bonds", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[BONDS], book: BOOK,
        rules: &[
            "F|SPAvg = Average(Close of Data1, SPLength); BondsAvg = Average(Close of Data2, BondsLen)",
            "E|If Close of Data1 < SPAvg AND Close of Data2 > BondsAvg Then Buy next bar at market; If Close of Data1 > SPAvg AND Close of Data2 < BondsAvg Then Sell next bar at market (closes a long)",
            "X|Long exits: Sell next bar at Lowest(Low, ExitBars) Stop once the close has been over EntryPrice + ProfATRs ATR; Sell at EntryPrice Stop after BEATRs ATR; EntryPrice - PATRs ATR; PosHigh - TrailATR ATR; EntryPrice - VolATRs ATR (AvgTrueRange(ATRLen))"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bigdog_spbonds", "Big Dog S&P vs bonds", "average divergence with ATR stops")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("splen", "SPLength: S&P average length (16)", 16., 5., 60., 1.), p("bondlen", "BondsLen: bond average length (26)", 26., 5., 80., 1.), p("profatr", "ProfATRs: ATRs of profit that arm the lowest-low exit (7)", 7., 2., 15., 1.), p("exitbars", "ExitBars: bars of the lowest-low exit (3)", 3., 1., 10., 1.), p("beatr", "BEATRs: ATRs of profit that arm the break-even stop (4)", 4., 1., 10., 1.), p("patr", "PATRs: ATR stop below the entry (3)", 3., 1., 6., 1.), p("trailatr", "TrailATR: ATR trail below the high since entry (3)", 3., 1., 6., 1.), p("volatr", "VolATRs: ATR volatility stop below the entry (2)", 2., 1., 5., 1.)])
}

fn avg_tr(h: &[f64], l: &[f64], c: &[f64], i: usize, n: usize) -> f64 {
    if i < n { return f64::NAN; }
    (i + 1 - n..=i).map(|k| (h[k] - l[k]).max((h[k] - c[k - 1]).abs()).max((l[k] - c[k - 1]).abs())).sum::<f64>() / n as f64
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (splen, bondlen, exitbars) = (g("splen", 16.).round() as usize, g("bondlen", 26.).round() as usize, g("exitbars", 3.).round() as usize);
    let (profatr, beatr, patr, trailatr, volatr) = (g("profatr", 7.), g("beatr", 4.), g("patr", 3.), g("trailatr", 3.), g("volatr", 2.));
    let Some(bd) = x.series(BONDS) else { return Some(vec![]) };
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let atrn = 10usize;
    let sma = |v: &[f64], i: usize, len: usize| -> f64 { if i + 1 < len { return f64::NAN; } let w = &v[i + 1 - len..=i]; if w.iter().any(|a| !a.is_finite()) { f64::NAN } else { w.iter().sum::<f64>() / len as f64 } };
    let warm = splen.max(bondlen).max(atrn + 1).max(exitbars) + 2;
    let t0 = from.max(warm);
    let mut out: Vec<Trade> = Vec::new();
    // state
    let mut pos = 0.0f64; let mut entry_i = 0usize; let mut entry_px = 0.0;
    let (mut bpphl, mut bephl, mut poshigh) = (f64::NAN, f64::NAN, f64::NAN);
    let (mut p_buy, mut p_sell) = (false, false);
    let mut stop_lvl = f64::NAN; // the live long-exit stop level for the next bar (from the last close)
    let close_trade = |out: &mut Vec<Trade>, d: f64, ei: usize, epx: f64, xi: usize, xpx: f64, why: &str| {
        out.push(Trade { dir: d, legs: vec![Leg { i: ei, px: epx, w: 1.0 }], exit_i: xi, exit_px: xpx, reason: why.into(), entry_kind: "open", signal_i: ei - 1, open: false, exits: vec![] });
    };
    for t in t0..=to {
        // 1. market orders from the previous close fill at this open ('Sell' only closes a long)
        if t > t0 {
            if p_buy && pos == 0.0 { pos = 1.0; entry_i = t; entry_px = o[t]; }
            else if p_sell && pos > 0.0 { close_trade(&mut out, 1.0, entry_i, entry_px, t, o[t], "Sell signal"); pos = 0.0; }
        }
        // 2. the long-exit stop (level fixed at the previous close) is tested in this bar, also on the bar a market buy opened
        if pos > 0.0 && stop_lvl.is_finite() && l[t] <= stop_lvl {
            close_trade(&mut out, 1.0, entry_i, entry_px, t, o[t].min(stop_lvl), "Stop");
            pos = 0.0;
        }
        // 3. close of bar t: update the position state, then next-bar orders
        let atr = avg_tr(h, l, c, t, atrn);
        if pos > 0.0 {
            if t == entry_i { bpphl = c[t]; bephl = c[t]; poshigh = h[t]; } else { bpphl = bpphl.max(c[t]); bephl = bephl.max(c[t]); poshigh = poshigh.max(h[t]); }
            let mut lv = (entry_px - volatr * atr).max(entry_px - patr * atr).max(poshigh - trailatr * avg_tr(h, l, c, t, 10));
            if bpphl > entry_px + profatr * atr { lv = lv.max(l[t + 1 - exitbars..=t].iter().cloned().fold(f64::MAX, f64::min)); }
            if bephl > entry_px + beatr * atr { lv = lv.max(entry_px); }
            stop_lvl = lv;
        } else {
            // flat: 'Sell next bar at High - TrailATR stop' protects a long that the next open may create
            stop_lvl = h[t] - trailatr * avg_tr(h, l, c, t, 10);
        }
        let (sa, ba) = (sma(c, t, splen), sma(bd, t, bondlen));
        let (d1, d2) = (c[t], bd[t]);
        p_buy = sa.is_finite() && ba.is_finite() && d1 < sa && d2 > ba;
        p_sell = sa.is_finite() && ba.is_finite() && d1 > sa && d2 < ba;
        if t == to { break; }
    }
    if pos != 0.0 {
        out.push(Trade { dir: pos, legs: vec![Leg { i: entry_i, px: entry_px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: entry_i - 1, open: true, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bigdog_orders_are_sane() {
        let r = super::super::sctraub::tests::bars(3000);
        let mut x = Ctx::new(&r, &r, &[]);
        let b: Vec<f64> = (0..r.len()).map(|i| 100. + 8. * ((i as f64) / 23.).cos() + 0.002 * i as f64).collect();
        x.extra.insert(BONDS.to_string(), b);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for z in &t { assert!(z.exit_i >= z.legs[0].i); }
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
