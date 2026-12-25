//! Atanas Matov, "The Ultimate Price Action Trading Guide" (research share copy D042149), Ch.4 Pin Bar, pdf pp.31-32.
//! "The shadow should be at least twice the height of the body"; "For a bullish pin bar, a bearish trend must exist, and a bullish trend is mandatory before a bearish pin bar"; "Measure the entire length of the pin bar, from the lowest to its highest point. Go short when the price breaks the lowest point. Place a stop loss order at the highest point in the bearish pin bar. Project the length of the pin bar reversal a minimum of two times below the entry point."
//! Book id `uptag`. Lane K5 (18 Dec 2026), lead audit D042149. Norgate continuous currency futures (daily), the book's chart being USDCAD daily. Independent reference authors/conv-1214/k5/uptag/uptag_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "uptag";
pub const ID: &str = "uptag_pinbar";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[HELD, NotTestable (REV-1218c): the stop is touched on the entry bar in 19.4% to 23.9% of the entries on the four currency futures (above the 5% limit, daily bars cannot show the order, no minute data, R4 #175/#494); the code stays in the repository, the card is not published] [Printed rule on currency futures stand-ins; unverified] Bearish pin bar: the upper shadow (high minus the higher of open and close) is at least param ratio (2) times the body and longer than the lower shadow, after a prior uptrend (the close of the bar before is above the close param trend (10) bars earlier). Sell stop at the pin bar's low on the next bar only (a gap through it fills at the open); stop at the pin bar's high; target param mult (2) times the pin bar's length (high minus low) below the fill. Bullish pin bar (hammer) after a downtrend is the mirror. One position at a time.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Matov pin bar: break of the pin bar's low (high) on the next bar, stop at its other end, target twice its length (daily currency futures)", group: "The Ultimate Price Action Trading Guide · Pin bar", session: 0, dir: "Long/Short", status: Status::NotTestable("the stop is touched on the entry bar in 19.4% to 23.9% of the entries on the four currency futures (above the 5% limit, daily bars cannot show the order, no minute data, R4 #175/#494); held, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"The shadow should be at least twice the height of the body\"; \"a bullish trend is mandatory before a bearish pin bar reversal signal\" (p.31)",
            "E|\"Measure the entire length of the pin bar, from the lowest to its highest point. Go short when the price breaks the lowest point\" (p.32)",
            "X|\"Place a stop loss order at the highest point in the bearish pin bar. Project the length of the pin bar reversal a minimum of two times below the entry point\" (p.32)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Matov pin bar", "Pin bar break, 2x target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("ratio", "Shadow at least this multiple of the body (printed 2)", 2., 1., 5., 0.5), p("trend", "Prior trend: close vs the close this many bars earlier (not printed)", 10., 3., 40., 1.), p("mult", "Target: this multiple of the pin bar length (printed 2, a minimum)", 2., 1., 5., 0.5)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let (ratio, tr, mult) = (g("ratio"), g("trend") as usize, g("mult"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    let mut last_exit = 0usize;
    for a in (tr + 1)..to {
        let b = a + 1;
        if b <= last_exit || b < from { continue; }
        let body = (c[a] - o[a]).abs();
        let (up, dn) = (h[a] - o[a].max(c[a]), o[a].min(c[a]) - l[a]);
        let len = h[a] - l[a];
        let d = if up > 0. && up >= ratio * body && up > dn && c[a - 1] > c[a - 1 - tr] { -1. }
            else if dn > 0. && dn >= ratio * body && dn > up && c[a - 1] < c[a - 1 - tr] { 1. } else { continue };
        let (lvl, sl) = if d < 0. { (l[a], h[a]) } else { (h[a], l[a]) };
        if !(if d > 0. { h[b] >= lvl } else { l[b] <= lvl }) { continue; }
        let fill = if d > 0. { o[b].max(lvl) } else { o[b].min(lvl) };
        let tp = fill + d * mult * len;
        let mut ex = None;
        for j in b..=to {
            let (s_hit, t_hit) = if d > 0. { (l[j] <= sl, h[j] >= tp) } else { (h[j] >= sl, l[j] <= tp) };
            if s_hit && !(j > b && d * (o[j] - tp) >= 0.) { let px = if j > b && (if d > 0. { o[j] <= sl } else { o[j] >= sl }) { o[j] } else { sl }; ex = Some((j, px, "stop", false)); break; }
            if t_hit { let px = if j > b && (if d > 0. { o[j] >= tp } else { o[j] <= tp }) { o[j] } else { tp }; ex = Some((j, px, "target", false)); break; }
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
    fn trades_both_sides_with_stop_or_target() {
        let c: Vec<f64> = (0..1500).map(|i| 1.2 + 0.08 * (i as f64 / 40.).sin() + 0.01 * (i as f64 / 3.1).cos()).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v - 0.001, high: v + 0.004 + 0.006 * ((i * 7 % 5) as f64 / 4.), low: v - 0.004 - 0.006 * ((i * 3 % 4) as f64 / 3.), close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir == 1.) && t.iter().any(|z| z.dir == -1.));
        assert!(t.iter().all(|z| z.reason == "stop" || z.reason == "target" || z.reason == "open"));
        assert!(run("uptag_x", &x, 0, 5, &Params::new()).is_none());
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![2., 10., 2.]);
    }
}
