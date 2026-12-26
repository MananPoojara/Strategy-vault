//! 'Smashing Forex System' (smashingforex.com; research share Trading Knowledge III/Smashing Forex System (smashingforex.com)/Smashing_Forex.pdf),
//! Smashing System 2 (daily chart), pp.21-26. Book id `smfx`. Lane K6 (catalogue 14 Dec 2026, D049196).
//! Independent reference authors/catalog-1214/K6/smfx_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "smfx";
const ID: &str = "smfx_system2";
const PIP: f64 = 0.0001;

const NOTE: &str = "The book prints (Smashing System 2, pp.21-26): 'Exponential Moving Average 60-period ... Commodity Channel Index 14-period ... This system is only used for daily timeframe.' Sell: '1. Price closes below EMA60 2. CCI value is lower than -100 ... we enter at market price with two lots - Stop Loss: ... just above EMA60 or at -200 pips, whichever less risky. - Profit Targets: When we have 200 pips in profit we exit one lot. Move stop loss to break even for the second lot. We then use a trailing stop of 200 pips for that lot. That means, when we're 400 pips in profit, we move stop loss to 200 pips.' Buy is the mirror ('price closes above EMA60, CCI ... +100'; the printed long test says 'lower than +100', an evident misprint for above +100). [4 unstated choices] (1) the market entry is taken at the close of the signal day; (2) 'whichever less risky' is the stop nearer the entry, and 'just above EMA60' is EMA60 itself; (3) no new entry while either lot is open; (4) inside a daily bar the stop is checked before the target and a stop moved after the first lot's fill applies from the next bar (the same day when the first lot fills at the open); a stop is filled at its price or at the open when the bar gaps through it, and the target at its price or a better open. Data adaptation (R4 #340): EUR/USD and GBP/USD daily are run on the Norgate back-adjusted euro and pound futures (1 pip = 0.0001).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Smashing System 2: close beyond EMA60 with CCI(14) past +-100, two lots, 200-pip target, break-even then 200-pip trail", group: "Smashing Forex", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Exponential Moving Average 60-period ... Commodity Channel Index 14-period ... This system is only used for daily timeframe.\" (p.21)",
            "E|Sell: \"1. Price closes below EMA60 2. CCI value is lower than -100 ... we enter at market price with two lots\"; Buy: price closes above EMA60 and CCI above +100 (pp.21, 25)",
            "X|Stop: \"protective stop loss either just above EMA60 or at -200 pips, whichever less risky\" (p.21)",
            "X|\"When we have 200 pips in profit we exit one lot. Move stop loss to break even for the second lot. We then use a trailing stop of 200 pips for that lot.\" (p.21)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("smfx_system2", "EMA60 and CCI(14) two-lot trend entry", "moving average and CCI")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("ema", "EMA period (printed 60)", 60., 5., 200., 1.), p("cci", "CCI period (printed 14)", 14., 3., 60., 1.),
        p("lvl", "CCI level (printed 100)", 100., 50., 250., 5.), p("pips", "Stop, target and trail in pips (printed 200; 1 pip = 0.0001)", 200., 20., 1000., 10.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1. - a) * o[i - 1] }); }
    o
}
fn cci(h: &[f64], l: &[f64], c: &[f64], n: usize) -> Vec<f64> {
    let tp: Vec<f64> = (0..c.len()).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
    let mut o = vec![0.; c.len()];
    for i in n - 1..c.len() {
        let mut s = 0.;
        for k in i + 1 - n..=i { s += tp[k]; }
        let m = s / n as f64;
        let mut d = 0.;
        for k in i + 1 - n..=i { d += (tp[k] - m).abs(); }
        d /= n as f64;
        o[i] = if d > 0. { (tp[i] - m) / (0.015 * d) } else { 0. };
    }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (ne, nc, lvl, dist) = (g("ema", 60.).round().max(2.) as usize, g("cci", 14.).round().max(2.) as usize, g("lvl", 100.), g("pips", 200.) * PIP);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let em = ema(c, ne);
    let cc = cci(h, l, c, nc);
    let warm = ne.max(nc);
    let mut out = Vec::new();
    // open position: dir, entry bar, entry price, stop, lot-1 done (bar, price), best price since entry (through the previous bar)
    let mut cur: Option<(f64, usize, f64, f64, Option<(usize, f64)>, f64)> = None;
    for t in from.max(warm)..=to {
        if let Some((d, e, ep, st, l1, best)) = cur {
            let mut closed: Option<(f64, &str)> = None; // exit price of the remaining lot(s), reason
            // R4 #910: an open at or past the target takes the half there, before the stop
            let gap = l1.is_none() && d * (o[t] - (ep + d * dist)) >= 0.;
            let l1 = if gap { Some((t, o[t])) } else { l1 };
            // R4 #910 (3): a first lot filled at the open moves the stop to break-even for the rest of that day
            let stop = if l1.is_some() { if d > 0. { ep.max(best - dist) } else { ep.min(best + dist) } } else { st };
            let mut nl1 = l1;
            let mut nbest = best;
            let hit = if d > 0. { l[t] <= stop } else { h[t] >= stop };
            if hit {
                let fill = if d > 0. { o[t].min(stop) } else { o[t].max(stop) };
                closed = Some((fill, if l1.is_some() { "trail" } else { "stop" }));
            } else if l1.is_none() {
                let tgt = ep + d * dist;
                if (d > 0. && h[t] >= tgt) || (d < 0. && l[t] <= tgt) {
                    let fill = if d > 0. { o[t].max(tgt) } else { o[t].min(tgt) };
                    nl1 = Some((t, fill));
                    nbest = if d > 0. { h[t] } else { l[t] };
                }
            } else {
                nbest = if d > 0. { best.max(h[t]) } else { best.min(l[t]) };
            }
            if let Some((px, why)) = closed {
                let (exits, exit_px) = match l1 {
                    Some((b1, p1)) => (vec![(b1, p1, 0.5), (t, px, 0.5)], 0.5 * p1 + 0.5 * px),
                    None => (Vec::new(), px),
                };
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px, reason: why.into(), entry_kind: "close", signal_i: t, open: false, exits });
                cur = None;
            } else {
                cur = Some((d, e, ep, st, nl1, nbest));
                continue;
            }
        }
        let (long, short) = (c[t] > em[t] && cc[t] > lvl, c[t] < em[t] && cc[t] < -lvl);
        if long || short {
            let d = if long { 1. } else { -1. };
            let ep = c[t];
            let st = if long { em[t].max(ep - dist) } else { em[t].min(ep + dist) };
            cur = Some((d, t, ep, st, None, ep));
        }
    }
    if let Some((d, e, ep, _, l1, _)) = cur {
        let (exits, exit_px) = match l1 {
            Some((b1, p1)) => (vec![(b1, p1, 0.5), (to, c[to], 0.5)], 0.5 * p1 + 0.5 * c[to]),
            None => (Vec::new(), c[to]),
        };
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px, reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits });
    }
    Some(out)
}

#[cfg(test)]
mod be_tests {
    use super::*;
    use crate::Row;
    fn walk(n: usize) -> Vec<Row> {
        let mut st = 11u64;
        (0..n).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64;
            let c = 1.10 + 0.08 * (i as f64 / 40.).sin() + 0.004 * (u - 0.5); let w = 0.0015 + 0.003 * u;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + (0.5 - u) * 0.002, high: c + w, low: c - w, close: c, volume: None } }).collect()
    }
    /// R4 #910 (3): the day after entry opens past the first target and trades back through entry: half at the open, the rest at break-even.
    #[test]
    fn half_at_the_open_moves_the_stop_that_day() {
        let mut r = walk(3000);
        let run1 = |r: &[Row]| { let x = Ctx::new(r, &[], &[]); run("smfx_system2", &x, 0, r.len() - 1, &Params::new()).unwrap() };
        let z = run1(&r).into_iter().find(|t| t.dir > 0. && t.legs[0].i + 1 < r.len() && t.exit_i > t.legs[0].i && t.exits.iter().all(|v| v.0 > t.legs[0].i)).unwrap();
        let (i, e) = (z.legs[0].i, z.legs[0].px);
        let o = e + 0.05;
        r[i + 1] = Row { open: o, high: o, low: e - 0.05, close: e - 0.04, ..r[i + 1].clone() };
        let t = run1(&r).into_iter().find(|t| t.legs[0].i == i).unwrap();
        assert_eq!(t.exits.iter().map(|v| (v.0, v.1, v.2)).collect::<Vec<_>>(), vec![(i + 1, o, 0.5), (i + 1, e, 0.5)]);
    }
}
