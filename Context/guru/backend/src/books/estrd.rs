//! EliteSwingTrader.com, "Elite Swing Trader: Minimum Effort, Maximum Effect Trading!", pdf pp.9, 13, 17, 20-21: fade a touch of a round level (two zeroes: multiples of 0.0100), SMA(20) slope not against the bounce,
//! entry when a candle exceeds the previous candle's high (low), stop = lowest low of the last 3 candles - ATR(5) (highest high + ATR), exit at the next round level unless the following candle breaks it;
//! catalogue book D016295, audit report authors/catalog-1214/audit-reads/reports/D016295.md. Book id `estrd`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/estrd_ref.py.
//! Daily bars of the Norgate currency futures (R4 #471), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::wsfc::sma;

pub const REVIEWED: &[&str] = &["estrd_round_level"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared adaptation (R4 #340, #471) + 5 card-specific unstated choices, numbered one per item] The book endorses 4-hour and daily charts (p.3, p.20) and shows H4 / H1 spot FX: here the DAILY bars of the Norgate currency futures (4); round levels (two zeroes, p.9) are the multiples of 0.0100 of the future's quote (a pip is 0.0001; on the Swiss franc and yen futures these levels are therefore not the book's price levels of USD/CHF and USD/JPY, a declared reading; the Swiss franc and yen futures are the INVERSE quotes of USD/CHF and USD/JPY, the rule runs unchanged on the future's own quote). A setup is a bar whose range reaches the round level above the previous close (a short setup, fade a touch from below) or at / below the round level under it (a long setup); a bar that reaches both is no setup. The exit level is the next round level in the trade direction beyond the entry price. (1) 'Flat' SMA(20) slope (p.13) = the day's change of the 20-day average within a tenth of ATR(5) either way; a short needs a slope at or below that flat band, a long at or above its negative. (2) The setup stays valid for 3 bars after the touch bar (the book gives no number): the trigger is the first of them whose high exceeds the previous bar's high (low below the previous bar's low for shorts), filled at that price, or at the open on a gap (p.17). (3) 'Break' of the next round level (p.21) = a close beyond it on the single waiting candle that follows the bar that touched it; a break moves the stop to that level and aims for the following round level (the waiting candle's own range is not used further), no break = exit at the waiting candle's close. Stop (p.20): lowest low of the last 3 candles before the trigger bar minus ATR(5) (highest high plus ATR(5) for shorts). (5) A new setup that appears while one is still valid is skipped, also after the first one runs out; the next one is read from the close of its last bar (R4 #973). Labelled engine conventions, not counted: ATR(5) is the simple 5-day mean of the true range; the stop is tested on the trigger bar and on every later bar before the level (pessimistic: the low may have come before the fill), a gap fills at the open, the first target is tested from the bar after the trigger, one position at a time, no costs. The book's optional double sizing at a prior reversal zone (p.26) is not coded. Futures (R4 #878): a round level is a number in the quote of the contract held (unadjusted prices); fills and profit stay on the back-adjusted series; after a contract change the next target is that number in the new contract, a stop already placed moves with the roll spread.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "estrd_round_level", name: "Elite Swing Trader: fade a touch of a round (xx00) level with the SMA(20) slope not against it; enter above the previous candle's high, stop lowest low of 3 - ATR(5), exit at the next round level", group: "Elite Swing Trader (pp.9-21)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "estrd", rules: &[
            "F|\"find a round level that price is close to. We will only consider levels with two 'zeroes' at the end to be round (1.3550 is NOT round)\" (p.9); \"We would require that the slope of the Moving Average would be in the direction of the bounce OR to be flat\" (20-period SMA, p.13)",
            "E|\"For Long Trades: wait for candle to exceed the high of the previous candle. For Short trades: wait for a candle to exceed the low of the previous candlestick.\" (p.17)",
            "X|\"Stop Loss (long trade): Lowest Low of last 3 candles - ATR(5)\" (short: Highest High of last 3 candles + ATR(5)); exit at the next round level: \"we will wait for 1 candle. If through this one candle price did not manage to break the level, we will exit the trade\"; if it breaks, continue to the following level and move the stop to the broken level (pp.20-21)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "estrd_round_level").then_some(("estrd_round_level", "Elite Swing Trader round-level fade", "round level, SMA(20) slope, previous-candle trigger"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("step", "Round level spacing, quote units (0.0100)", 0.01, 0.001, 0.1, 0.001), p("valid", "Bars the setup stays valid (3)", 3., 1., 10., 1.), p("flat", "Flat slope band, fraction of ATR(5) (0.1)", 0.1, 0., 1., 0.05)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (s, valid, flat) = (g("step"), g("valid").round() as usize, g("flat"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    // R4 #878: round levels are numbers in the quote of the contract held (RAW.* on futures); fills and P&L stay on x.
    let raw = |k: &str, v: &'_ Vec<f64>| x.series(k).unwrap_or(v).to_vec();
    let (rh, rl, rc) = (raw("RAW.High", h), raw("RAW.Low", l), raw("RAW.Close", c));
    let m20 = sma(c, 20);
    let tr: Vec<f64> = (0..n).map(|i| if i == 0 { h[0] - l[0] } else { (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs()) }).collect();
    let atr = sma(&tr, 5);
    let lv_up = |cl: f64| ((cl / s + 1e-9).floor() + 1.) * s;
    let lv_dn = |cl: f64| (cl / s + 1e-9).floor() * s;
    const E: f64 = 1e-9; // levels and rolled stops carry float noise; an exact touch must count
    let mut out = vec![];
    let mut t = from.max(21);
    while t < to {
        let prev = rc[t] - (c[t] - c[t - 1]); // yesterday's close in the quote of today's contract
        let (up, dn) = (lv_up(prev), lv_dn(prev));
        let slope = m20[t] - m20[t - 1];
        let shorts = rh[t] >= up - E;
        let longs = rl[t] <= dn + E && prev > dn + E;
        let tie = E * c[t].abs(); // R4 #924/#937: a slope exactly on the limit is not against the trade
        let short = shorts && slope <= flat * atr[t] + tie;
        let long = longs && slope >= -flat * atr[t] - tie;
        if shorts && longs { t += 1; continue; }
        let d = if short { -1. } else if long { 1. } else { t += 1; continue };
        // trigger within `valid` bars after the touch bar
        let mut trig: Option<(usize, f64)> = None;
        for j in t + 1..=(t + valid).min(to) {
            if d > 0. && h[j] > h[j - 1] { trig = Some((j, o[j].max(h[j - 1]))); break; }
            if d < 0. && l[j] < l[j - 1] { trig = Some((j, o[j].min(l[j - 1]))); break; }
        }
        // R4 #973: the older setup holds for its bars; the next one is read from the close of its last bar
        let Some((j, ep)) = trig else { t += valid.max(1); continue };
        let stop0 = if d > 0. { l[j - 3..j].iter().cloned().fold(f64::MAX, f64::min) - atr[j - 1] } else { h[j - 3..j].iter().cloned().fold(f64::MIN, f64::max) + atr[j - 1] };
        let mut stop = stop0;
        // the next round level in the trade direction beyond the entry price
        let rep = ep + (rc[j] - c[j]);
        let mut tgt = if d > 0. { ((rep / s + 1e-9).floor() + 1.) * s } else { ((rep / s - 1e-9).ceil() - 1.) * s };
        let mut waiting = false;
        let mut res: Option<(usize, f64, &str)> = None;
        for k in j..=to {
            if (d > 0. && l[k] <= stop + E) || (d < 0. && h[k] >= stop - E) {
                let gap = (d > 0. && o[k] <= stop + E) || (d < 0. && o[k] >= stop - E);
                res = Some((k, if gap { o[k] } else { stop }, "stop")); break;
            }
            if k == j { continue; }
            if waiting {
                if (d > 0. && rc[k] > tgt + E) || (d < 0. && rc[k] < tgt - E) { stop = tgt - (rc[k] - c[k]); tgt += d * s; waiting = false; }
                else { res = Some((k, c[k], "level held")); break; }
            } else if (d > 0. && rh[k] >= tgt - E) || (d < 0. && rl[k] <= tgt + E) { waiting = true; }
        }
        match res {
            Some((k, px, why)) => { out.push(mk(d, j, ep, "open", k, px, why, false, t)); t = k.max(t + 1); }
            None => { out.push(mk(d, j, ep, "open", to, c[to], "open", true, t)); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_slope_exactly_on_the_limit_still_trades() {
        // SMA(20) slope (2.0435 - 2.0263) / 20 = 0.00086 = 0.1 x ATR(5); bar 30 touches 2.05, bar 31 triggers
        let e: Vec<Row> = (0..40).map(|i| { let (h, l, c) = match i { 10 => (2.0303, 2.0223, 2.0263), 30 => (2.0522, 2.0412, 2.0435), 31 => (2.046, 2.0402, 2.045), _ => (2.049, 2.041, 2.045) };
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c, high: h, low: l, close: c, volume: None } }).collect();
        let t = run("estrd_round_level", &Ctx::new(&e, &e, &[]), 0, 39, &Params::new()).unwrap();
        assert!(t.iter().any(|z| z.signal_i == 30), "{:?}", t.iter().map(|z| z.signal_i).collect::<Vec<_>>());
    }
    #[test]
    fn a_setup_that_appears_while_one_is_valid_is_not_traded_later() {
        // bars 30 and 31 both touch 2.05; 30 never triggers, so 31 must not trade at bar 34
        let e: Vec<Row> = (0..40).map(|i| { let (h, l) = match i { 30 => (2.0505, 2.044), 31 => (2.0506, 2.0441), 32 => (2.046, 2.0442), 33 => (2.046, 2.0443), 34 => (2.046, 2.0439), _ => (2.046, 2.044) };
            Row { ticker: "T".into(), date: format!("{:05}", i), open: 2.045, high: h, low: l, close: 2.045, volume: None } }).collect();
        let t = run("estrd_round_level", &Ctx::new(&e, &e, &[]), 0, 39, &Params::new()).unwrap();
        assert!(t.iter().all(|z| z.signal_i != 31), "{:?}", t.iter().map(|z| z.signal_i).collect::<Vec<_>>());
    }
    #[test]
    fn fades_round_level_touches_both_ways_and_refuses_unknown_ids() {
        let mut st = 13u64;
        let r: Vec<Row> = (0..4000).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64;
            let f = i as f64; let c = 1.10 + 0.06 * (f / 35.).sin() + 0.012 * (u - 0.5); let w = 0.002 + 0.004 * u;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.006 * (0.5 - u), high: c + w, low: c - w, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("estrd_round_level", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.), "{}", t.len());
        assert!(t.iter().all(|z| z.exit_i >= z.legs[0].i));
        assert!(run("estrd_x", &x, 0, 5, &Params::new()).is_none());
        // a high exactly on a level counts even where the level computes to 2.0500000000000003
        let e: Vec<Row> = (0..40).map(|i| { let (h, l) = match i { 30 => (2.05, 2.044), 31 => (2.046, 2.043), _ => (2.046, 2.044) };
            Row { ticker: "T".into(), date: format!("{:05}", i), open: 2.045, high: h, low: l, close: 2.045, volume: None } }).collect();
        let z = run("estrd_round_level", &Ctx::new(&e, &e, &[]), 0, 39, &Params::new()).unwrap();
        assert!(z.iter().any(|t| t.signal_i == 30 && t.dir < 0.), "{}", z.len());
        // R4 #878: same raw prices, back-adjusted series shifted by a contract change at bar 2000; round levels must not move
        let off = |i: usize| if i < 2000 { 0.0137 } else { 0. };
        let adj: Vec<Row> = r.iter().enumerate().map(|(i, b)| Row { open: b.open - off(i), high: b.high - off(i), low: b.low - off(i), close: b.close - off(i), ..b.clone() }).collect();
        let mut y = Ctx::new(&adj, &adj, &[]);
        for (k, f) in [("RAW.High", 0usize), ("RAW.Low", 1), ("RAW.Close", 2)] {
            y.extra.insert(k.to_string(), r.iter().map(|b| [b.high, b.low, b.close][f]).collect());
        }
        let u = run("estrd_round_level", &y, 0, r.len() - 1, &Params::new()).unwrap();
        // before the roll: same trades as on the raw series, fills shifted by the offset
        let early = |v: &[Trade]| v.iter().filter(|z| z.exit_i < 1990).map(|z| (z.signal_i, z.exit_i)).collect::<Vec<_>>();
        assert!(early(&t).len() > 3 && early(&t) == early(&u));
        for (a, b) in t.iter().zip(&u).filter(|(a, _)| a.exit_i < 1990) { assert!((a.exit_px - b.exit_px - 0.0137).abs() < 1e-9 && (a.legs[0].px - b.legs[0].px - 0.0137).abs() < 1e-9); }
    }
}
