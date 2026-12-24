//! Jason Kingdon, "Intelligent Systems and Financial Forecasting" (Springer 1997; research share USB HDD 2/tRADING KNO-2/Jason Kingdon - Intelligent Systems and Financial Forecasting/Intelligent Systems and Financial Forecasting.PDF, D056155),
//! ch.8 pp.150-152 (pdf 161-162): GA-Rule 2, the control rule on the Long Gilt Futures Contract series (LGFC): s1 = lgfc(t0) - lgfc(t1), s2 = lgfc(t0) - lgfc(t2) with t1 = 142 and t2 = 210 days, "if s1 > 0 and s2 > 0 then price forecast = rise else fall", forecast horizon 50 steps.
//! Book id `kdifs`. Lane K5 (16 Dec 2026). One card on the Norgate continuous long gilt (futures.rs CARDS_K5KD).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "kdifs";
pub const ID: &str = "kdifs_gar2";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed forecasting rule; unverified] GA-Rule 2 on the LGFC: \"s1 = lgfc(t0) - lgfc(t1); s2 = series(t0) - series(t2); if (op(s1,t3) and op(s2,t4)) then price forecast = rise else price forecast = fall\", \"the best results were achieved when t3 = t4 = 0 and op() was >, the final expression in each case being (s1 > 0 and s2 > 0)\", the LGFC control rule formed t1 = 142, t2 = 210 (in-sample 87.6%, out-of-sample 68.5%: a hit rate per day, not the result of 50-bar trades; ch.8 p.151), forecast horizon 50 time steps (p.151). The book forecasts the direction of the price 50 steps ahead and does not state a trading system; the author rejects the rules as a by-product (the NN-2 net is the book's model). 4 unstated choices (R4 #339), each a labelled reading: (1) the series is the daily close of the continuous contract (the book's LGFC is a processed series with a 34-day centred average discussed in ch.7); (2) rise = long and fall = short, entered at the close of the forecast day; (3) held for the 50-step horizon, so the position is closed at the close 50 bars later and a new forecast is taken at that same close (non-overlapping blocks, anchored at the first bar with 210 bars of history); (4) a trade fills at the close, no costs. The printed hit rates (87.6% in sample, 68.5% out of sample, of 300 and 200 data points) are the book's forecasting accuracy on its own data and are not a trade record.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "GA-Rule 2 control: long when the close is above its level 142 and 210 days ago, else short, held 50 days (long gilt)", group: "Kingdon Intelligent Systems · GA-Rule 2", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|GA-Rule 2: \"s1 = lgfc(t0) - lgfc(t1) ... s2 = series(t0) - series(t2) ... if (op(s1, t3) and op(s2, t4)) then price forecast = rise else price forecast = fall\"; \"the best results were achieved when t3 = t4 = 0 and op() was >, the final expression in each case being (s1 > 0 and s2 > 0)\" (ch.8 p.151)",
            "E|\"As a control GA-Rule 2 was also used for the LGFC ... Rule formed: t1 = 142, t2 = 210\" (p.151): the close above its close 142 and 210 days earlier forecasts a rise (long), otherwise a fall (short)",
            "X|\"the 50-step forecast horizon\" (p.151): the position is closed 50 bars after entry and a new forecast is taken"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Kingdon Intelligent Systems · GA-Rule 2", "lagged-close forecast")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "t1", label: "First lag, days (printed 142)", def: 142., min: 20., max: 250., step: 1. },
        ParamDef { key: "t2", label: "Second lag, days (printed 210)", def: 210., min: 20., max: 300., step: 1. },
        ParamDef { key: "horizon", label: "Forecast horizon and holding time, bars (printed 50)", def: 50., min: 5., max: 100., step: 1. },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (t1, t2, h) = (g("t1", 142.).round().max(1.) as usize, g("t2", 210.).round().max(1.) as usize, g("horizon", 50.).round().max(1.) as usize);
    let c = &x.c; let n = c.len();
    let first = t1.max(t2);
    let mut out = vec![];
    // blocks anchored at the first bar with enough history, over all the data (an indicator of the data, not of the window)
    let mut e = first;
    while e < n {
        let long = c[e] > c[e - t1] && c[e] > c[e - t2];
        let xi = e + h;
        if e >= from && e <= to {
            let d = if long { 1. } else { -1. };
            if xi <= to { out.push(mk(d, e, c[e], "close", xi, c[xi], "50-step horizon", false, e)); }
            else { out.push(mk(d, e, c[e], "close", to, c[to], "open", true, e)); }
        }
        if e > to { break; }
        e = xi;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn blocks_hold_the_horizon_and_follow_the_two_lags() {
        let c: Vec<f64> = (0..1200).map(|i| 100. + 20. * (i as f64 / 90.).sin() + 0.01 * i as f64).collect();
        let rows: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v, high: v + 1., low: v - 1., close: v, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for z in &t {
            let e = z.legs[0].i;
            assert_eq!(z.dir > 0., c[e] > c[e - 142] && c[e] > c[e - 210]);
            if !z.open { assert_eq!(z.exit_i, e + 50); }
        }
        assert!(t.windows(2).all(|w| w[1].legs[0].i == w[0].exit_i));
        assert!(run("kdifs_x", &x, 0, 5, &Params::new()).is_none());
    }
}
