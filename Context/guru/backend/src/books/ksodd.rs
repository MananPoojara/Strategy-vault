//! Cynthia A. Kase, "Trading With the Odds" (Irwin 1996; catalogue row D049742). Book id `ksodd`. Ch.4 trend-filter screen (pdf pp.65-68, the book's own moving-average sidebar p.13): "screening a moving average crossover in the shorter-term with a moving average crossover in a longer-term. 1. If, in the longer
//! time-frame, the fast (shorter) moving average is above the slow moving average, only long trades are permissioned in the shorter time-frame. 2. ... below ... only short trades"; "Both subgraphs show 10-period and 21-period simple moving averages"; a buy signal is the fast average crossing above the slow. Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "ksodd";
const ID: &str = "ksodd_ma_screen";

const NOTE: &str = "[3 counted unstated choices (#339/#400)] Printed (Ch.4, pdf pp.65-68, p.13): a 10-period against 21-period simple moving average crossover is the signal on the shorter time frame (daily); it is permitted only in the direction of the same 10/21 average relation on the longer time frame (weekly): fast above slow permits longs only, fast below slow permits shorts only; a buy signal is the fast average crossing from below to above the slow, a sell signal the reverse. Chosen: (1) the book's pages give only the permission rules, so the exit is the opposite crossover of its own moving-average definition (p.13): when it is permitted the position reverses, when it is not the position goes flat (the p.80 close-based exit is not used); (2) fills: the book says to take signals just before the close, the card fills at the next open after the signal day's close (the project default); (3) the weekly 10/21 averages use completed calendar weeks only (the week of the signal day is not yet complete, so no look-ahead). Simple averages of closes. Options, both off by default (R4 #1213): screen = 1, the permission comes from the weekly nine-period Slow Stochastic instead of the weekly averages, %K above %D permits longs and below permits shorts (pdf p.68, figure 4-4; the three-bar smoothing is the appendix's usual value and simple averages are chosen), completed weeks only; exit = 1, out at the next open after one close against the slow average or two closes in a row against the fast average, counted from the entry day (pdf p.80); the book applies it to a position scaled up over three time frames, here it is applied to the one daily position, and a permitted opposite crossover still reverses. Declared application of the book's futures examples to index, ETF or stock daily bars (R4 #340); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Weekly-screened moving-average crossover: daily 10/21 SMA cross taken only in the direction of the weekly 10/21 SMA relation", group: "Permission screens", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"If, in the longer time-frame, the fast moving average is above the slow moving average, only long trades are permissioned in the shorter time-frame. If ... below, only short trades\" (pdf p.65)",
            "E|\"A buy signal is generated when the fast moving average crosses from below to above the slow moving average\" (pdf p.13); both time frames use 10- and 21-period simple averages (pdf pp.65-66)",
            "X|The opposite crossover (pdf p.13); a new signal against the screen leaves the position flat",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ksodd", "Kase permission screen", "daily MA crossover screened by the weekly MA relation")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "Fast SMA period (book 10)", 10., 5., 30., 1.), p("slow", "Slow SMA period (book 21)", 21., 10., 60., 1.),
        p("screen", "Weekly screen: 0 = 10/21 average relation, 1 = nine-period Slow Stochastic %K against %D (p.68)", 0., 0., 1., 1.), p("exit", "Exit: 0 = opposite crossover, 1 = one close against the slow or two against the fast average (p.80)", 0., 0., 1., 1.)])
}

fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400); let yoe = yy - era * 400; let doy = (153 * mm + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn sma(v: &[f64], n: usize) -> Vec<f64> { let mut o = vec![f64::NAN; v.len()]; let mut s = 0.; for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } } o }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (fa, sl) = (p.get("fast").copied().unwrap_or(10.).round() as usize, p.get("slow").copied().unwrap_or(21.).round() as usize);
    let (stoch, scaled) = (p.get("screen").copied() == Some(1.), p.get("exit").copied() == Some(1.));
    let n = to + 1;
    let (f, s) = (sma(&x.c[..n], fa), sma(&x.c[..n], sl));
    // completed weekly closes; permission[i] = weekly fast vs slow over the weeks completed before day i's week
    let wk: Vec<i64> = (0..n).map(|i| (days(&x.r[i].date) + 3).div_euclid(7)).collect();
    let mut wc: Vec<f64> = Vec::new(); let mut perm = vec![0i8; n];
    let mut wf: Vec<f64> = vec![]; let mut ws: Vec<f64> = vec![];
    let (mut hi, mut lo) = (f64::MIN, f64::MAX); // the week in progress
    let (mut wh, mut wl, mut raw, mut k): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = Default::default();
    for i in 0..n {
        if i > 0 && wk[i] != wk[i - 1] {
            wc.push(x.c[i - 1]);
            wh.push(hi); wl.push(lo); (hi, lo) = (f64::MIN, f64::MAX);
            if !stoch { wf = sma(&wc, fa); ws = sma(&wc, sl); }
            else if wc.len() >= 9 {
                let (top, bot) = (wh[wh.len() - 9..].iter().copied().fold(f64::MIN, f64::max), wl[wl.len() - 9..].iter().copied().fold(f64::MAX, f64::min));
                raw.push(if top > bot { 100. * (x.c[i - 1] - bot) / (top - bot) } else { 50. });
                if raw.len() >= 3 { k.push(raw[raw.len() - 3..].iter().sum::<f64>() / 3.); }
                if k.len() >= 3 { wf = vec![k[k.len() - 1]]; ws = vec![k[k.len() - 3..].iter().sum::<f64>() / 3.]; }
            }
        }
        (hi, lo) = (hi.max(x.h[i]), lo.min(x.l[i]));
        if let (Some(a), Some(b)) = (wf.last(), ws.last()) { if a.is_finite() && b.is_finite() { perm[i] = if a > b { 1 } else if a < b { -1 } else { 0 }; } }
    }
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None;
    for t in from.max(sl + 1)..to {
        if let Some((d, ei, ep)) = pos {
            let against = |j: usize, a: &[f64]| (x.c[j] - a[j]) * d < 0.;
            if scaled && t >= ei && (against(t, &s) || (t > ei && against(t, &f) && against(t - 1, &f))) {
                out.push(day_trade(d, ei, ep, t + 1, x.o[t + 1], "closes against the averages", "open", false)); pos = None;
            }
        }
        let up = f[t] > s[t] && f[t - 1] <= s[t - 1];
        let dn = f[t] < s[t] && f[t - 1] >= s[t - 1];
        if !(up || dn) { continue; }
        let dir = if up { 1. } else { -1. };
        let e = t + 1;
        if let Some((d, ei, ep)) = pos { if d != dir && (!scaled || perm[t] == dir as i8) { out.push(day_trade(d, ei, ep, e, x.o[e], "opposite crossover", "open", false)); pos = None; } else { continue; } }
        if pos.is_none() && perm[t] == dir as i8 { pos = Some((dir, e, x.o[e])); }
    }
    if let Some((d, ei, ep)) = pos { out.push(day_trade(d, ei, ep, to, x.c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ksodd_runs() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
}
