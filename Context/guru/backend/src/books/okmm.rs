//! Ryan O'Keefe, "Making Money in Forex: Trade Like a Pro without Giving Up Your Day Job" (Wiley 2010), chapter 8 the Sitcom System (printed pp.129-137):
//! 13-period smoothed moving average bias, bargain day, entry at the bargain day's low or high, 10-15 pip stop beyond it, limit at the trend high or low,
//! 1:3 reward-to-risk filter; catalogue book D043502, audit report authors/catalog-1214/audit-reads/reports/D043502.md. Book id `okmm`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/okmm_ref.py. Daily FX rule run on the Norgate Euro FX continuous contract (back-adjusted), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["okmm_sitcom"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings. Honest count after using everything the book prints (the 13-period smoothed average, a 10 to 15 pip stop, the 1:3 reward-to-risk minimum, a limit entry at the bargain day's low or high): 4 strategy choices, numbered below; plus 3 mechanical conventions that are not strategy choices but are decisions all the same, so 7 in all (R4 #339): the seed of the smoothed average (simple mean of the first 13 closes), one open trade at a time, and stop-before-target when one bar touches both.] (1) The smoothing is Wilder's, and a bargain day = a day that closed against the bias (a lower close than the day before while still above the average = bias to buy; a higher close while still below = bias to sell). (2) The limit is live for the next day only and fills at the level, or at the open if the open is already through it. (3) The stop is 15 pips (0.0015 on the euro), the top of the printed 10 to 15 range. (4) The book's 'trend high / low' target is the highest high (lowest low) of the last 20 days to the bargain day; the book gives no length. The hourly turn candle and round numbers (p.133-134) and the discretionary choice among bargain days (p.131, p.146) are not coded. The book's daily close is 5 pm New York, the futures settle at a different time (a labelled adaptation, R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "okmm_sitcom", name: "O'Keefe Sitcom System: 13-bar smoothed average bias, bargain-day entry, 15-pip stop, trend-high limit, 1:3 filter", group: "Making Money in Forex (Sitcom System, pp.129-137)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "okmm", rules: &[
            "F|\"Determine the trend using a 13-period smoothed moving average on a daily chart. When price is trading above the moving average, the bias is to buy. When price is trading below the moving average, the bias is to sell.\" (pp.136-137)",
            "E|\"Identify a bargain day. Locate a support or resistance zone on which to enter the trade\"; the bargain day is \"any day that has closed against the prevailing trend\" (p.131) and the entry zone is created by its daily high or low (p.133)",
            "X|\"Place a protective stop just beyond the support or resistance zone\" (10 to 15 pips, p.134); \"Place a limit order at the trend high or low to take a profit\"; \"If a profit target doesn't create at least a 1:3 risk-to-reward ratio, the trade should not be taken\" (pp.134-137)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "okmm_sitcom").then_some(("okmm_sitcom", "O'Keefe Sitcom System", "SMMA 13 bias, bargain day, 1:3"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("ma_n", "Smoothed average length (13)", 13., 5., 60., 1.), p("stop", "Stop beyond the level, price units (15 pips = 0.0015 on the euro)", 0.0015, 0.0005, 0.01, 0.0005),
        p("trend_n", "Trend high / low: days to the bargain day (20, not printed)", 20., 5., 100., 1.), p("rr", "Minimum reward to risk (3)", 3., 1., 6., 0.5)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (mn, stop, tn, rr) = (g("ma_n").round().max(2.) as usize, g("stop"), g("trend_n").round().max(2.) as usize, g("rr"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut ma = vec![f64::NAN; c.len()];
    if c.len() > mn { ma[mn - 1] = c[..mn].iter().sum::<f64>() / mn as f64; for i in mn..c.len() { ma[i] = (ma[i - 1] * (mn as f64 - 1.) + c[i]) / mn as f64; } }
    let first = mn.max(tn).max(1);
    let mut out = vec![];
    let mut pend: Option<(f64, f64, f64, f64, usize)> = None; // dir, entry limit, stop, target, signal bar
    let mut pos: Option<(f64, usize, f64, f64, f64, usize)> = None;
    for i in from.max(first)..=to {
        if pos.is_none() {
            if let Some((d, lvl, st, tg, sg)) = pend.take() {
                let touched = if d > 0. { l[i] <= lvl } else { h[i] >= lvl };
                if touched { let ep = if d > 0. { o[i].min(lvl) } else { o[i].max(lvl) }; pos = Some((d, i, ep, st, tg, sg)); }
            }
        }
        if let Some((d, e, ep, st, tg, sg)) = pos {
            let hit_s = if d > 0. { l[i] <= st || o[i] <= st } else { h[i] >= st || o[i] >= st };
            let hit_t = if d > 0. { h[i] >= tg } else { l[i] <= tg };
            if hit_s || hit_t {
                let (px, why) = if hit_s { (if d * (o[i] - st) <= 0. { o[i] } else { st }, "stop") } else { (if d * (o[i] - tg) >= 0. { o[i] } else { tg }, "trend high / low limit") };
                out.push(mk(d, e, ep, "limit", i, px, why, false, sg));
                pos = None;
            }
        }
        if pos.is_none() && i < to && ma[i].is_finite() {
            if c[i] > ma[i] && c[i] < c[i - 1] {
                let (lvl, st) = (l[i], l[i] - stop);
                let tg = h[i + 1 - tn..=i].iter().cloned().fold(f64::MIN, f64::max);
                if tg - lvl >= rr * (lvl - st) { pend = Some((1., lvl, st, tg, i)); }
            } else if c[i] < ma[i] && c[i] > c[i - 1] {
                let (lvl, st) = (h[i], h[i] + stop);
                let tg = l[i + 1 - tn..=i].iter().cloned().fold(f64::MAX, f64::min);
                if lvl - tg >= rr * (st - lvl) { pend = Some((-1., lvl, st, tg, i)); }
            }
        }
    }
    if let Some((d, e, ep, _, _, sg)) = pos { out.push(mk(d, e, ep, "limit", to, c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn enters_bargain_days_with_a_one_to_three_filter() {
        let r: Vec<Row> = (0..2000).map(|i| { let f = i as f64; let c = 1.1 + 0.15 * (f / 60.).sin() + 0.01 * (f / 2.7).cos();
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c - 0.0005, high: c + 0.004, low: c - 0.004, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("okmm_sitcom", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert!(z.legs[0].i > z.signal_i && z.exit_i >= z.legs[0].i); }
        assert!(run("okmm_x", &x, 0, 5, &Params::new()).is_none());
    }
}
