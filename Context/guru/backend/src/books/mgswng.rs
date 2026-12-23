//! Giuseppe Sinibaldo Migliorino, "Swing Trading" (Italian edition, research share; catalogue row D056792). Book id `mgswng`. Ch.8 (printed p.53, pdf p.23): "buy points are those where the lower band of the channel built with 20 periods touches
//! the lower band of the channel built with 50 periods; sell points are the contacts between the upper bands ... after a buy signal there must be a sell signal, so only the first signal of each side is taken, followed
//! only by the opposite signal". Bollinger bands: 20-period average +/- 2.0 standard deviations (p.5, p.7); a 50-60 period band uses a 2.5 multiplier (p.9). Ch.10 (pp.25, 31): the optional higher-cycle filter. Lane K3 (16 Dec 2026).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "mgswng";
const ID: &str = "mgswng_bb2050";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed: the 20-period Bollinger channel (2.0 standard deviations) and the 50-period channel (2.5 standard deviations, p.9); a buy point is where the lower 20-period band touches the lower 50-period band, a sell point where the upper bands touch; only the first signal of each side is taken and only the opposite signal follows; the long-only-above / short-only-below higher-cycle filter of Ch.10 (close / 50-day average against its 60-day average) is the option `tf` (default 0 = the plain Ch.8 rule). Chosen: (1) 'touch' = the day's lower 20-period band at or below the lower 50-period band (the 20-period band is the tighter channel and reaches the wide one only after a fast move), upper: at or above; (2) the signals alternate, so the first signal after a start is taken and a repeat of the same side is ignored; a day with both contacts changes nothing; (3) fills at the next day's open after the signal close; (4) a sell signal is also a short entry (the chapter says one 'entered in buying or selling', and the position is reversed at each opposite signal); with the filter on, a position is closed when the trend zone flips against it. Standard deviations are population (Bollinger's). Daily bars of an index, ETF or stock are a declared application: the book's examples are Italian stocks (Olivetti, Telecom Italia) and Yahoo (R4 #340); no costs, no stop (the book gives none). With the filter on, a signal the filter rejects still counts as the last signal taken, so a later same-side signal inside the right zone is ignored; and the result depends on the run window, because the first signal after the window start counts (state-based touch).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Bollinger 20/50 band contact stop-and-reverse (lower 20 touches lower 50 buy, upper bands touch sell)", group: "Bollinger channels", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Bands: 20-period average +/- 2.0 standard deviations and 50-period average +/- 2.5 standard deviations (pp.5, 7, 9); optional Ch.10 filter: close / 50-day average against its 60-day average (long only above, short only below)",
            "E|\"Buy points are those where the lower band of the channel built with 20 periods touches the lower band of the channel built with 50 periods; sell points are the contacts between the upper bands\"; only the first signal of each side is taken (p.53)",
            "X|\"after a buy signal there must be a sell signal\": the opposite signal closes (and reverses) the position (p.53)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mgswng", "Migliorino Bollinger 20/50", "band contact stop-and-reverse")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "tf", label: "Ch.10 higher-cycle filter: 1 = longs only while close/MA50 is above its 60-day average, shorts only below (default 0 = plain Ch.8)", def: 0., min: 0., max: 1., step: 1. }])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> { let mut o = vec![f64::NAN; v.len()]; let mut s = 0.; for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } } o }
fn bands(c: &[f64], n: usize, k: f64) -> (Vec<f64>, Vec<f64>) {
    let m = sma(c, n); let (mut u, mut l) = (vec![f64::NAN; c.len()], vec![f64::NAN; c.len()]);
    for i in n - 1..c.len() { let sd = (c[i + 1 - n..=i].iter().map(|v| (v - m[i]).powi(2)).sum::<f64>() / n as f64).sqrt(); u[i] = m[i] + k * sd; l[i] = m[i] - k * sd; }
    (u, l)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let tf = p.get("tf").copied().unwrap_or(0.) > 0.5;
    let n = to + 1;
    let (u20, l20) = bands(&x.c[..n], 20, 2.0);
    let (u50, l50) = bands(&x.c[..n], 50, 2.5);
    let ma50 = sma(&x.c[..n], 50);
    let track: Vec<f64> = (0..n).map(|i| if ma50[i].is_finite() { x.c[i] / ma50[i] } else { f64::NAN }).collect();
    let tma = sma(&track.iter().map(|v| if v.is_finite() { *v } else { 0. }).collect::<Vec<_>>(), 60); // the filter is read only where 60 finite tracks exist
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry px
    let mut side = 0.; // the last signal taken: +1 buy, -1 sell
    for i in from.max(110)..to {
        let (buy, sell) = (l20[i] <= l50[i], u20[i] >= u50[i]);
        let sig = if buy && !sell { 1. } else if sell && !buy { -1. } else { 0. };
        let ei = i + 1;
        if tf {
            // trend zone flip closes a position against it
            let up = track[i] > tma[i];
            if let Some((d, eb, ep)) = pos { if (d > 0. && !up) || (d < 0. && up) { out.push(crate::connors::Trade { signal_i: ei - 1, ..day_trade(d, eb, ep, ei, x.o[ei], "trend zone flip", "open", false) }); pos = None; } }
        }
        if sig == 0. || sig == side { continue; }
        side = sig;
        if tf { let up = track[i] > tma[i]; if (sig > 0. && !up) || (sig < 0. && up) { continue; } }
        if let Some((d, eb, ep)) = pos.take() { out.push(crate::connors::Trade { signal_i: ei - 1, ..day_trade(d, eb, ep, ei, x.o[ei], "opposite band contact", "open", false) }); }
        pos = Some((sig, ei, x.o[ei]));
    }
    if let Some((d, eb, ep)) = pos { out.push(day_trade(d, eb, ep, to, x.c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mgswng_bands_and_runs() {
        let c: Vec<f64> = (0..60).map(|i| 100. + (i as f64 * 0.3).sin() * 4.).collect();
        let (u, l) = bands(&c, 20, 2.);
        assert!(u[30] > l[30] && u[18].is_nan());
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1. || t.dir == -1.));
    }
    #[test]
    fn a_next_open_exit_signals_on_the_bar_before() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        let done: Vec<_> = t.iter().filter(|t| !t.open).collect();
        assert!(!done.is_empty() && done.iter().all(|t| t.signal_i + 1 == t.exit_i), "{done:?}");
    }
}
