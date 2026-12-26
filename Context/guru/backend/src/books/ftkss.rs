//! Daniel Ferrera, "The Keys to Successful Speculation" (research share copy D042370), the three-consecutive-closes counter-trend set-up, pdf pp.30-32 (printed 25-26).
//! "The ideal setup for a buy would be this: (1) We have had 3-consecutive down closes in a row, (2) today trades lower than yesterday, (3) we buy long if the market comes back up to yesterday's low, (4) we place our stop 1-tick below today's low. For short term trading, the profit objective can be based on the average trading range (High - Low) for the past 3-days. All we have to do is add this average trading range to today's low [...] The maximum allowed duration of the trade is 3 bars (3 days)". The sell set-up is the stated inverse.
//! Book id `ftkss`. Lane K5 (18 Dec 2026). Norgate continuous futures, daily. Independent reference authors/conv-1214/k5/ftkss/ftkss_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "ftkss";
pub const ID: &str = "ftkss_three_close";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[HELD, NotTestable (REV-1218c): 75.3% to 95.7% of the entries assume a return to yesterday's low after the day's low and 44.2% to 55.4% take the target on the entry bar (daily bars cannot show the order, no minute data, R4 #494); the code stays in the repository, the card is not published] [Printed rule on futures; unverified] Buy set-up on day t: the closes of the 3 days before t fall each day (c[t-1] < c[t-2] < c[t-3] < c[t-4]), day t trades below the previous low, and later trades back up to the previous low: a buy stop at that low, filled there (the day's path is taken low first, then back up). Stop param tick (0) below day t's low; target day t's low plus the average high-low range of the 3 days before t; out at the close of the param hold (3) th bar counting the entry bar as the first. Sell set-up is the mirror (3 rising closes, day t above the previous high, sell at it, stop above day t's high, target day t's high minus the average range). The book's ADX trend filter is optional there and is not applied. 4 unstated choices (R4 #339): (1) the average range is the plain mean of high minus low of the 3 days before day t; (2) the path inside the set-up day is low first (then back up) for a buy and high first for a sell, so the stop is never hit on the entry bar and the target may be; (3) the printed 1-tick stop offset is the market's own tick (E-mini S&P 500 and Nasdaq-100 0.25, gold 0.1, crude oil 0.01; param tick overrides, 0 = the market tick); (4) the 3-bar limit counts the entry bar as bar 1 and exits at that bar's close, later bars test the stop first, a gap through a level fills at the open. One position at a time.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ferrera three consecutive closes counter-trend: buy back up to yesterday's low after 3 down closes, stop at today's low, target the 3-day average range, out after 3 bars (daily futures)", group: "The Keys to Successful Speculation · Three closes", session: 0, dir: "Long/Short", status: Status::NotTestable("75.3% to 95.7% of the entries assume a return to yesterday's low after the day's low and 44.2% to 55.4% take the target on the entry bar (daily bars cannot show the order, no minute data, R4 #494); held, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"(1) We have had 3-consecutive down closes in a row, (2) today trades lower than yesterday\" (p.25)",
            "E|\"(3) we buy long if the market comes back up to yesterday's low\"; the inverse for sells (pp.25-26)",
            "X|\"(4) we place our stop 1-tick below today's low\"; target = the average trading range of the past 3 days added to today's low; \"The maximum allowed duration of the trade is 3 bars (3 days)\" (pp.25-26)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Ferrera three closes", "3 closes, 3 bars")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("tick", "Stop offset beyond the set-up day's extreme, price units (0 = the market's own tick, printed 1 tick)", 0., 0., 10., 0.01), p("hold", "Maximum bars held, entry bar counted (printed 3)", 3., 1., 10., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite() && *v >= 0.).unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    // printed 1 tick: the market's own tick unless the param is set above 0
    let tick = if p.get("tick").is_some_and(|v| v.is_finite() && *v > 0.) { g("tick") } else { crate::futures::ctx_market(x).map_or(0., |m| m.tick) };
    let hold = (g("hold") as usize).max(1);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let _ = o;
    let mut out = vec![];
    let mut last_exit = 0usize;
    for t in 4..=to {
        if t <= last_exit || t < from { continue; }
        let dn3 = c[t - 1] < c[t - 2] && c[t - 2] < c[t - 3] && c[t - 3] < c[t - 4];
        let up3 = c[t - 1] > c[t - 2] && c[t - 2] > c[t - 3] && c[t - 3] > c[t - 4];
        let d = if dn3 && l[t] < l[t - 1] && h[t] >= l[t - 1] { 1. } else if up3 && h[t] > h[t - 1] && l[t] <= h[t - 1] { -1. } else { continue };
        let avg = (1..=3).map(|k| h[t - k] - l[t - k]).sum::<f64>() / 3.;
        let (fill, sl, tp) = if d > 0. { (l[t - 1], l[t] - tick, l[t] + avg) } else { (h[t - 1], h[t] + tick, h[t] - avg) };
        let last = (t + hold - 1).min(to);
        let mut ex = None;
        if if d > 0. { h[t] >= tp } else { l[t] <= tp } { ex = Some((t, if d > 0. { tp.max(fill) } else { tp.min(fill) }, "target", false)); }
        if ex.is_none() {
            for j in t + 1..=last {
                if (if d > 0. { l[j] <= sl } else { h[j] >= sl }) && !(d * (o[j] - tp) >= 0.) { let px = if if d > 0. { o[j] <= sl } else { o[j] >= sl } { o[j] } else { sl }; ex = Some((j, px, "stop", false)); break; }
                if if d > 0. { h[j] >= tp } else { l[j] <= tp } { let px = if if d > 0. { o[j] >= tp } else { o[j] <= tp } { o[j] } else { tp }; ex = Some((j, px, "target", false)); break; }
            }
        }
        let (xi, xp, why, open) = ex.unwrap_or(if t + hold - 1 > to { (to, c[to], "open", true) } else { (last, c[last], "3 bars", false) });
        out.push(mk(d, t, fill, "stop", xi, xp, why, open, t - 1));
        last_exit = xi;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn trades_both_sides() {
        let c: Vec<f64> = (0..1500).map(|i| 100. + 8. * (i as f64 / 9.).sin() + (i as f64 / 2.3).cos()).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v + 0.2, high: v + 1.0 + ((i * 7 % 5) as f64 / 4.), low: v - 1.0 - ((i * 3 % 4) as f64 / 3.), close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir == 1.) && t.iter().any(|z| z.dir == -1.));
        assert!(t.iter().all(|z| ["stop", "target", "3 bars", "open"].contains(&z.reason.as_str())));
        assert!(run("ftkss_x", &x, 0, 5, &Params::new()).is_none());
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![0., 3.]);
    }
}
