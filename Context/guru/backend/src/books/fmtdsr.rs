//! Dan Faulkner, "Forex Marvel Trader" (research share copy D044801), Dynamic SR set-up, pdf pp.21 and 27-29.
//! "The dynamic SR level will be the Moving Average level. Preferably the 20-period Moving Average"; "Step 1: Waiting for the MA to become sloped"; "Wait for price to touch the MA, and reverse. Reversal is confirmed when price goes above the high of the previous candle (for long trades) or below the low of the previous candle (for short trades)"; "Stop Loss is placed: 5 pips below the lowest low of last 4 candles (for long trades) / 5 pips above the highest high of last 4 candles (for short trades)"; "Trade is closed when the moving average is no longer sloped = is flat."
//! Book id `fmtdsr`. Lane K5 (18 Dec 2026), lead audit D044801. Norgate continuous currency futures (daily; the book's example is an EURUSD daily chart, p.28). Independent reference authors/conv-1214/k5/fmtdsr/fmtdsr_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "fmtdsr";
pub const ID: &str = "fmtdsr_dynsr";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[HELD, NotTestable (REV-1218c): the stop is touched on the entry bar on more than 5% of the entries on each of the four currency futures (above the 5% limit, daily bars cannot show the order, no minute data, R4 #175/#494); the code stays in the repository, the card is not published] [Printed rule on currency futures stand-ins; unverified] The book trades spot forex on any time frame; daily Norgate currency futures stand in (a pip = 0.0001 of the futures price). 20-bar simple average of the close; sloped up = the average is above its value param slope (5) bars earlier by at least param thr (0.2) percent (down mirrored); flat = not sloped in the trade's direction. Long: a bar whose low is at or below the average while the average is sloped up, then a buy stop at that bar's high on the next bar only (a gap through it fills at the open); stop 5 pips below the lowest low of the 4 bars up to and including the touch bar; exit at the next open after a close on which the average is no longer sloped up. Short is the mirror. One position at a time.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Faulkner Dynamic SR: 20-bar average touch in a sloped trend, break of the touch bar's high (low), stop 5 pips beyond the last 4 bars, out when the average flattens (daily currency futures)", group: "Forex Marvel Trader · Dynamic SR", session: 0, dir: "Long/Short", status: Status::NotTestable("the stop is touched on the entry bar on more than 5% of the entries on each of the four currency futures (above the 5% limit, daily bars cannot show the order, no minute data, R4 #175/#494); held, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"Step 1: Waiting for the MA to become sloped\"; \"The dynamic SR level will be the Moving Average level. Preferably the 20-period Moving Average\" (p.27)",
            "E|\"Wait for price to touch the MA, and reverse. Reversal is confirmed when price goes above the high of the previous candle (for long trades) or below the low of the previous candle (for short trades)\" (p.27)",
            "X|\"5 pips below the lowest low of last 4 candles (for long trades)\"; \"Trade is closed when the moving average is no longer sloped = is flat\" (p.29)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Faulkner Dynamic SR", "20-bar average touch")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("slope", "Slope: average vs its value this many bars earlier (not printed)", 5., 1., 20., 1.), p("thr", "Sloped = moved at least this percent over that span (not printed)", 0.2, 0.0, 2., 0.05), p("pips", "Stop distance beyond the last 4 bars, pips of 0.0001 (printed 5)", 5., 1., 50., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite() && *v >= 0.).unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let (sp, thr, pad) = ((g("slope") as usize).max(1), g("thr") / 100., g("pips") * 0.0001);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let mut ma = vec![f64::NAN; n];
    for i in 19..n { ma[i] = c[i - 19..=i].iter().sum::<f64>() / 20.; }
    // +1 sloped up, -1 sloped down, 0 flat
    let sl = |i: usize| -> i8 { if i < 19 + sp { return 0; } let r = ma[i] / ma[i - sp] - 1.; if r >= thr && r > 0. { 1 } else if -r >= thr && r < 0. { -1 } else { 0 } };
    let mut out = vec![];
    let mut last_exit = 0usize;
    for a in (19 + sp)..to {
        let b = a + 1;
        if b <= last_exit || b < from { continue; }
        let s = sl(a);
        let d = if s > 0 && l[a] <= ma[a] { 1. } else if s < 0 && h[a] >= ma[a] { -1. } else { continue };
        let lvl = if d > 0. { h[a] } else { l[a] };
        if !(if d > 0. { h[b] >= lvl } else { l[b] <= lvl }) { continue; }
        let fill = if d > 0. { o[b].max(lvl) } else { o[b].min(lvl) };
        let stop = if d > 0. { l[a - 3..=a].iter().cloned().fold(f64::MAX, f64::min) - pad } else { h[a - 3..=a].iter().cloned().fold(f64::MIN, f64::max) + pad };
        let mut ex = None;
        for j in b..=to {
            if if d > 0. { l[j] <= stop } else { h[j] >= stop } { let px = if j > b && (if d > 0. { o[j] <= stop } else { o[j] >= stop }) { o[j] } else { stop }; ex = Some((j, px, "stop", false)); break; }
            if (d > 0. && sl(j) <= 0) || (d < 0. && sl(j) >= 0) { if j < to { ex = Some((j + 1, o[j + 1], "average flat", false)); } else { ex = Some((j, c[j], "open", true)); } break; }
        }
        let (xi, xp, why, open) = ex.unwrap_or((to, c[to], "open", true));
        out.push(mk(d, b, fill, "stop", xi, xp, why, open, a));
        last_exit = xi;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn trades_both_sides_with_stop_or_flat_exit() {
        let c: Vec<f64> = (0..1500).map(|i| 1.2 + 0.08 * (i as f64 / 40.).sin() + 0.01 * (i as f64 / 3.1).cos()).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v - 0.001, high: v + 0.004 + 0.006 * ((i * 7 % 5) as f64 / 4.), low: v - 0.004 - 0.006 * ((i * 3 % 4) as f64 / 3.), close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir == 1.) && t.iter().any(|z| z.dir == -1.));
        assert!(t.iter().all(|z| z.reason == "stop" || z.reason == "average flat" || z.reason == "open"));
        assert!(run("fmtdsr_x", &x, 0, 5, &Params::new()).is_none());
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![5., 0.2, 5.]);
    }
}
