//! Buzby, "Magical Forex Trading System" (the audit's Method 1), pdf pp.5-14: trend = 15 EMA against 40 EMA, enter when the Stochastic RSI (8, 8, 2) comes back through 20 (80) after being beyond it,
//! stop beyond the signal bar, break-even after a move equal to the stop, target twice the stop; catalogue book D049228, audit report authors/catalog-1214/audit-reads/reports/D049228.md. Book id `mfts`.
//! Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/mfts_ref.py. Daily bars of the Norgate currency futures (R4 #471), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["mfts_stochrsi"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared adaptation (R4 #340, #471) + 4 card-specific unstated choices, numbered one per item] The book's examples are 15-minute GBP/USD and it says the system works on any time frame (p.5): here the DAILY bars of the Norgate currency futures. (1) The Stochastic RSI '8, 8, 2' is a proprietary VT Trader indicator ('Don't ask me how it is worked out', p.7); the reading is RSI(8), the stochastic of that RSI over 8 bars ((RSI - lowest) / (highest - lowest) x 100), smoothed by a 2-bar average. (2) The trigger is the non-anticipated version of p.13: in an up trend (15 EMA above the 40 EMA) the oscillator was below 20 on the previous bar and closes above 20 on this one; in a down trend it was above 80 and closes below 80; the order is filled at the next bar's open. (3) 'Risk the bar': the stop is the signal bar's low (high for shorts), no spread added; if the next open is already beyond it the signal is skipped. (4) The target is twice the stop distance and the stop moves to the entry price once price has travelled the stop distance in profit (p.14). Labelled engine conventions, not counted: EMAs are seeded with the first close, RSI is Wilder's seeded with the simple mean of the first 8 changes, a flat range gives a stochastic of 50, on a bar the stop in force at its open is tested before the target and break-even is effective from the next bar, a gap fills at the open, one position at a time, no costs, the book's optional higher-time-frame filter (p.19) is not applied, and the anticipated entry (buying before the bar closes back through the level, pp.11, 13) is not coded: only the bar-close version is.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mfts_stochrsi", name: "Magical Forex Trading System: 15/40 EMA trend, enter when the Stochastic RSI (8,8,2) returns through 20 (80); stop beyond the signal bar, break-even at +1R, target 2R", group: "Magical Forex Trading System (pp.5-14)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "mfts", rules: &[
            "F|\"if our 15 EMA crosses above the 40 EMA, we say that the trend is up. If the 15 EMA goes below the 40 EMA, we say that the market is in a down trend.\" (p.9); Stochastic RSI with settings 8, 8, 2 (p.7)",
            "E|\"we then look for the oscillator value to move below 20 and then as it is rising, we enter the market\" (p.11); \"waited for the bar to close and the oscillator to go below 80\" for shorts (p.13)",
            "X|\"risk the bar (plus spreads) and then once price has gone the same distance as the stop loss, to bring the stop loss to break-even. The target that can be used, will be twice the stop loss.\" (p.14)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "mfts_stochrsi").then_some(("mfts_stochrsi", "Magical Forex Trading System Stochastic RSI pullback", "15/40 EMA, StochRSI 8,8,2, 2R target"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("fast", "Fast EMA (15)", 15., 2., 60., 1.), p("slow", "Slow EMA (40)", 40., 5., 200., 1.), p("len", "RSI and stochastic length (8)", 8., 2., 40., 1.), p("smooth", "Stochastic smoothing (2)", 2., 1., 10., 1.), p("lo", "Oversold level (20)", 20., 5., 45., 1.), p("hi", "Overbought level (80)", 80., 55., 95., 1.), p("rr", "Target as a multiple of the stop (2)", 2., 0.5, 6., 0.5)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = vec![0.; v.len()];
    for i in 0..v.len() { o[i] = if i == 0 { v[0] } else { a * v[i] + (1. - a) * o[i - 1] }; }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (fast, slow, len, sm, lo, hi, rr) = (g("fast").round() as usize, g("slow").round() as usize, g("len").round() as usize, g("smooth").round() as usize, g("lo"), g("hi"), g("rr"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let (ef, es) = (ema(c, fast), ema(c, slow));
    // Wilder RSI(len)
    let mut rsi = vec![f64::NAN; n];
    let (mut au, mut ad) = (0f64, 0f64);
    for k in 1..n {
        let d = c[k] - c[k - 1];
        let (u, dn) = (d.max(0.), (-d).max(0.));
        if k <= len { au += u; ad += dn; if k == len { au /= len as f64; ad /= len as f64; rsi[k] = if ad == 0. { 100. } else { 100. - 100. / (1. + au / ad) }; } }
        else { au = (au * (len as f64 - 1.) + u) / len as f64; ad = (ad * (len as f64 - 1.) + dn) / len as f64; rsi[k] = if ad == 0. { 100. } else { 100. - 100. / (1. + au / ad) }; }
    }
    let mut raw = vec![f64::NAN; n];
    for k in 2 * len - 1..n {
        let w = &rsi[k + 1 - len..=k];
        let (mn, mx) = (w.iter().cloned().fold(f64::MAX, f64::min), w.iter().cloned().fold(f64::MIN, f64::max));
        raw[k] = if mx > mn { (rsi[k] - mn) / (mx - mn) * 100. } else { 50. };
    }
    let mut kk = vec![f64::NAN; n];
    for k in 2 * len - 1 + sm - 1..n { kk[k] = raw[k + 1 - sm..=k].iter().sum::<f64>() / sm as f64; }
    let first = (2 * len + sm).max(slow + 5);
    let mut out = vec![];
    let mut t = from.saturating_sub(1).max(first);
    while t < to {
        let d = if ef[t] > es[t] && kk[t - 1] < lo && kk[t] > lo { 1. } else if ef[t] < es[t] && kk[t - 1] > hi && kk[t] < hi { -1. } else { t += 1; continue };
        let e = t + 1;
        let ep = o[e];
        let stop0 = if d > 0. { l[t] } else { h[t] };
        let r = d * (ep - stop0);
        if r <= 0. { t += 1; continue; }
        let (tg, be_at) = (ep + d * rr * r, ep + d * r);
        let mut stop = stop0;
        let mut res: Option<(usize, f64, &str)> = None;
        for j in e..=to {
            // R4 #934: a target the open has passed fills at the open, before the stop
            // R4 #923 / #924 (b): a level within float noise of the price counts as reached
            let at = |px: f64, lv: f64| if d > 0. { crate::intraday::px_ge(px, lv) } else { crate::intraday::px_le(px, lv) };
            if at(o[j], tg) { res = Some((j, o[j], "target")); break; }
            if (d > 0. && l[j] <= stop) || (d < 0. && h[j] >= stop) {
                let gap = (d > 0. && o[j] <= stop) || (d < 0. && o[j] >= stop);
                res = Some((j, if gap { o[j] } else { stop }, if stop == ep { "break-even stop" } else { "stop" })); break;
            }
            let best = if d > 0. { h[j] } else { l[j] };
            if at(best, tg) {
                res = Some((j, tg, "target")); break;
            }
            if at(best, be_at) { stop = ep; }
        }
        match res {
            Some((j, px, why)) => { out.push(mk(d, e, ep, "open", j, px, why, false, t)); t = j.max(t + 1); }
            None => { out.push(mk(d, e, ep, "open", to, c[to], "open", true, t)); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(f: impl Fn(usize) -> (f64, f64)) -> Vec<Row> {
        (0..600).map(|i| { let (c, w) = f(i); Row { ticker: "T".into(), date: format!("{:05}", i), open: c, high: c + w, low: c - w, close: c, volume: None } }).collect()
    }
    #[test]
    fn a_target_passed_at_the_open_fills_before_the_stop() {
        use crate::books::sdtcp::passed;
        let r = passed::rows(6000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mfts_stochrsi", &x, 0, r.len() - 1, &Params::new()).unwrap();
        passed::check(&r, &t, |z| { let s = if z.dir > 0. { r[z.signal_i].low } else { r[z.signal_i].high }; (z.legs[0].px + 2. * (z.legs[0].px - s), s) });
    }
    #[test]
    fn trades_both_ways_leave_by_target_or_stop_and_have_a_positive_risk() {
        let r = rows(|i| { let f = i as f64; (1.0 + 0.04 * (f / 40.).sin() + 0.01 * (f / 5.).sin(), 0.004) });
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mfts_stochrsi", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 3 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        assert!(t.iter().all(|z| z.exit_i >= z.legs[0].i));
        assert!(t.iter().filter(|z| !z.open).all(|z| z.reason.contains("target") || z.reason.contains("stop")));
        assert!(run("mfts_x", &x, 0, 5, &Params::new()).is_none());
    }
}
