//! Ruggiero and Toghraie, "Traders' Secrets: Psychological & Technical Analysis" (On Target Press 1999; research share copy D038279),
//! ch.4 Sheldon Knight, Ruggiero's modelling study "Volatility Adjusted Channel Breakout", pdf pp.132-135 (printed pp.116-118).
//! "Buy at Highest(High,N)+VolX*Average(TrueRange,3) + 1 point stop; Sell at Lowest(Low,N)-VolX*Average(TrueRange,3) - 1 point stop"; "His system was a stop and reversal system that was always in the market either long or short." Coffee 1/1/80 to 9/14/98, N = 5, VolX = 0.50: net $357,360, 298 trades, 42% winners, profit factor 2.48 (VolX = 0: $290,995, 513 trades, 43%, 1.74), no slippage or commission.
//! Book id `rgtsec` (catalogue book of Traders Secrets; card id trsec_volchan). Lane K5 (19 Dec 2026), lead assignment D038279. Norgate continuous coffee (&KC), daily. Independent reference authors/conv-1214/k5/trsec/trsec_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "rgtsec";
pub const ID: &str = "trsec_volchan";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed rule on the printed market; unverified] Stop and reverse, always in the market once the first order fills. Buy stop at the highest high of the last param n (5) bars plus param volx (0.50) times the average true range of the last 3 bars plus 1 point; sell stop at the lowest low of the last n bars minus the same amount minus 1 point. 4 unstated choices (R4 #339): (1) the channel and the 3-bar average true range use the bars before the order day (not the current bar); (2) 1 point is 0.01 of the coffee quote, a value fitted to reproduce the book's printed 513 trades at VolX 0 over its window (0.01 gives 517, 1.00 gives 341; the book does not define the point); (3) a stop that the open gaps through fills at the open; (4) at most one position change a bar: with both stops inside one bar the one nearer the open is taken, and a reversal is not reversed again the same bar. The first position starts at the first fill after the 5-bar warm-up; no costs (the book deducts none). The book's coffee figures use the quoted period and the contract the author does not name.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ruggiero / Knight volatility adjusted channel breakout: stop and reverse at the 5-day high (low) plus (minus) half the 3-day average true range plus 1 point (daily coffee futures)", group: "Traders' Secrets · Sheldon Knight", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"Sheldon believes that any breakout system can be improved by adding a volatility term\"; channel Highest(High,N) / Lowest(Low,N), N = 5, VolX = 0.50 \"a good value to select based upon our optimizations\" (p.118)",
            "E|\"Buy at Highest(High,N)+VolX*Average(TrueRange,3) + 1 point stop; Sell at Lowest(Low,N)-VolX*Average(TrueRange,3) - 1 point stop\" (p.117)",
            "X|\"a stop and reversal system that was always in the market either long or short\" (p.117): the opposite stop is the exit and the next entry"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Volatility channel breakout", "5-day channel + 0.5 ATR3")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("n", "Channel length N (printed 5)", 5., 2., 60., 1.), p("volx", "VolX, share of the 3-bar average true range (printed 0.50)", 0.5, 0., 2., 0.05), p("pt", "One point in quote units (0.01, the reading that reproduces the printed trade count)", 0.01, 0., 5., 0.01)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite() && *v >= 0.).unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let (n, volx, pt) = ((g("n") as usize).max(2), g("volx"), g("pt"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let tr = |i: usize| h[i].max(c[i - 1]) - l[i].min(c[i - 1]);
    let mut out: Vec<Trade> = vec![];
    // current position: (dir, entry bar, fill, signal bar)
    let mut cur: Option<(f64, usize, f64, usize)> = None;
    let start = from.max(n + 3);
    for t in start..=to {
        let atr = (tr(t - 1) + tr(t - 2) + tr(t - 3)) / 3.;
        let hh = h[t - n..t].iter().cloned().fold(f64::MIN, f64::max);
        let ll = l[t - n..t].iter().cloned().fold(f64::MAX, f64::min);
        let (up, dn) = (hh + volx * atr + pt, ll - volx * atr - pt);
        let buy = h[t] >= up;
        let sell = l[t] <= dn;
        let dir = match cur { Some((d, ..)) => if d > 0. { if sell { -1. } else { continue } } else if buy { 1. } else { continue }, None => {
            if buy && sell { if (o[t] - up).abs() <= (o[t] - dn).abs() { 1. } else { -1. } } else if buy { 1. } else if sell { -1. } else { continue } } };
        let fill = if dir > 0. { o[t].max(up) } else { o[t].min(dn) };
        if let Some((d, ei, ef, sg)) = cur.take() { out.push(mk(d, ei, ef, "stop", t, fill, "reverse", false, sg)); }
        cur = Some((dir, t, fill, t - 1));
    }
    if let Some((d, ei, ef, sg)) = cur { out.push(mk(d, ei, ef, "stop", to, c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_between_both_sides() {
        let c: Vec<f64> = (0..800).map(|i| 100. + 12. * (i as f64 / 17.).sin() + 2. * (i as f64 / 3.3).cos()).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v + 0.3, high: v + 1.5 + ((i * 7 % 5) as f64 / 4.), low: v - 1.5 - ((i * 3 % 4) as f64 / 3.), close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let mut pr = Params::new(); pr.insert("pt".into(), 0.1); pr.insert("volx".into(), 0.1);
        let t = run(ID, &x, 0, r.len() - 1, &pr).unwrap();
        assert!(t.len() > 10 && t.iter().any(|z| z.dir == 1.) && t.iter().any(|z| z.dir == -1.));
        assert!(t.windows(2).all(|w| w[0].dir == -w[1].dir && w[0].exit_i == w[1].legs[0].i));
        assert!(run("trsec_x", &x, 0, 5, &Params::new()).is_none());
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![5., 0.5, 0.01]);
    }
}
