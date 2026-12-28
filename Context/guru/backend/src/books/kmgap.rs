//! Gap-ups of Gil Morales and Chris Kacher. Card kmitc_buyable_gap_up (book id `kmitc`), coded by lane K1 (17 Dec 2026, D012954, In the Trading Cockpit, printed pp.xxi-xxvi) and held there
//! at five readings. Lane K6 (28 Dec 2026, R4 #1059 row 1517) counted it again from Trade Like an O'Neil Disciple (D013513, pdf pp.186-191), which prints the entry, the stop and the exit.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::kmtld::MDM_STATE;

pub const BOOK: &str = "kmitc";
const ID: &str = "kmitc_buyable_gap_up";

const NOTE: &str = "[4 counted unstated choices (R4 #1059); UNVERIFIED] Printed (Trade Like an O'Neil Disciple, pdf pp.186-191; the same test in In the Trading Cockpit, p.xxii): a gap-up of at least 0.75 times the 40-day average true range on volume at least 1.5 times the 50-day average, in stocks trading at least 5 million dollars a day; buying at the end of the day is allowed (p.188; the open is named too but the volume is not known then); sell below the gap-up day's intraday low; otherwise sell on a violation of the 10-day line by a stock that tends to hold it for seven weeks or more, else of the 50-day line (a violation = a later trade under the low of the first close below the line). Choices: (1) the gap is measured from the previous close to the open; (2) the tendency = 35 sessions in a row above the 10-day line at some time in the 250 sessions before the gap day (option `look`); (3) daily dollar volume is averaged over the same 50 sessions as share volume; (4) the chart judgements are not applied: a leading stock with strong fundamentals, and no clear downtrend. The sector and market-value exceptions to the 10-day line are not held in the data (option guide = 1 uses the 50-day line). Long only, one position per stock.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Buyable gap-up (0.75 x ATR40, 1.5 x volume), sell under the gap-day low or on a 10/50-day violation", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[MDM_STATE], book: BOOK,
        rules: &[
            "E|\"The stock gaps up at least 0.75 times its average true range (ATR) over the previous 40 trading days\"; \"at least 1.5 times, or 150 percent of, the 50-day moving average of daily trading volume\" (pdf p.187)",
            "E|\"Buying a gap-up at the end of the day that closes at its high is okay\" (p.188)",
            "X|\"sell if the stock trades below the intraday low of the gap-up day\" (p.191)",
            "X|\"Sell if the stock violates its 10-day moving average\", the 50-day line for stocks that do not hold the 10-day line for seven weeks (pp.189-190)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("kmitc", "O'Neil disciple buyable gap-up", "gap-up on volume, 10/50-day violation")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let opt = |key, label| ParamDef { key, label, def: 0., min: 0., max: 1., step: 1. };
    Some(vec![
        ParamDef { key: "atr_mult", label: "Gap size, multiple of the 40-day average true range (printed 0.75)", def: 0.75, min: 0.25, max: 2., step: 0.25 },
        ParamDef { key: "vol_mult", label: "Gap-day volume, multiple of the 50-day average (printed 1.5)", def: 1.5, min: 1., max: 3., step: 0.25 },
        ParamDef { key: "dollar", label: "Least average daily dollar volume, millions (printed 5)", def: 5., min: 0., max: 50., step: 1. },
        ParamDef { key: "por", label: "Room under the gap-day low, percent (In the Trading Cockpit prints 2-3)", def: 0., min: 0., max: 5., step: 0.5 },
        ParamDef { key: "weeks", label: "Sessions above the 10-day line that make it the guide (seven weeks = 35)", def: 35., min: 10., max: 60., step: 5. },
        ParamDef { key: "look", label: "Sessions of history searched for that run (not stated)", def: 250., min: 60., max: 500., step: 10. },
        opt("guide", "1 = always the 50-day line (semiconductor, retailer, commodity or over $5 billion, p.189)"),
        opt("half", "1 = with the 10-day guide sell half on its violation, the rest on a 50-day violation (p.190)"),
        opt("base", "1 = only a base breakout closing within 5 % of the base high (pp.185-186)"),
        opt("uptrend", "1 = only above the 50-day average (p.186 'clear downtrend', read this way)"),
        opt("market", "1 = only when the market card on SPY is not on a sell (p.203; US stocks)"),
    ])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    for i in n.saturating_sub(1)..v.len() { out[i] = v[i + 1 - n..=i].iter().sum::<f64>() / n as f64; }
    out
}

struct Held { e: usize, stop: f64, ten: bool, trig10: f64, trig50: f64, exits: Vec<(usize, f64, f64)>, left: f64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let on = |k: &str| g(k, 0.) >= 0.5;
    let (am, vm, por, hold, look) = (g("atr_mult", 0.75), g("vol_mult", 1.5), g("por", 0.) / 100., g("weeks", 35.).max(1.) as usize, g("look", 250.).max(1.) as usize);
    let (dollar, always50, half) = (g("dollar", 5.) * 1e6, on("guide"), on("half"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let (a10, a50) = (sma(c, 10), sma(c, 50));
    let tr: Vec<f64> = (0..n).map(|i| if i == 0 { h[0] - l[0] } else { (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs()) }).collect();
    let atr = sma(&tr, 40);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let av = sma(&vol, 50);
    let money = sma(&vol.iter().zip(c.iter()).map(|(v, c)| v * c).collect::<Vec<_>>(), 50);
    // closes in a row above the 10-day line, up to each bar
    let runs: Vec<usize> = (0..n).scan(0, |k, i| { *k = if c[i] > a10[i] { *k + 1 } else { 0 }; Some(*k) }).collect();
    let weekly = on("base").then(|| super::btp::weekly(x.r));
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<Held> = None;
    for t in 1..=to {
        if let Some(q) = pos.as_mut() {
            // the stop and the violation triggers can all fill on one bar: the higher level is reached first when falling
            let mut levels = [(q.stop, "stop under the gap-up day low", 2), (if q.ten { q.trig10 } else { q.trig50 }, "violation of the guide average", if q.ten && half && q.left == 1. { 1 } else { 2 }),
                (if q.ten && half && q.left < 1. { q.trig50 } else { f64::NAN }, "violation of the 50-day average", 2)];
            // after the half sale only the 50-day violation and the stop remain
            if q.ten && half && q.left < 1. { levels[1].0 = f64::NAN; }
            levels.sort_by(|a, b| b.0.total_cmp(&a.0));
            for &(lv, why, kind) in levels.iter().filter(|x| x.0.is_finite()) {
                if l[t] > lv { continue; }
                let fill = o[t].min(lv);
                if kind == 1 { if q.left == 1. { q.exits.push((t, fill, 0.5)); q.left = 0.5; } continue; }
                q.exits.push((t, fill, q.left));
                let px = q.exits.iter().map(|e| e.1 * e.2).sum();
                let exits = if q.exits.len() > 1 { std::mem::take(&mut q.exits) } else { vec![] };
                out.push(Trade { dir: 1., legs: vec![Leg { i: q.e, px: c[q.e], w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: t, open: false, exits });
                pos = None;
                break;
            }
        }
        if let Some(q) = pos.as_mut() {
            for (trig, a) in [(&mut q.trig10, a10[t]), (&mut q.trig50, a50[t])] {
                if !(c[t] < a) { *trig = f64::NAN; } else if trig.is_nan() { *trig = l[t]; }
            }
        } else if t >= from && t >= 51 && t < to && atr[t - 1].is_finite() && av[t - 1].is_finite() && vol[t].is_finite()
            && o[t] - c[t - 1] >= am * atr[t - 1] && vol[t] >= vm * av[t - 1] && money[t - 1] >= dollar {
            if on("uptrend") && !(c[t - 1] > a50[t - 1]) { continue; }
            if on("market") && !x.series(MDM_STATE).and_then(|v| v.get(t)).is_some_and(|&v| v > -0.5) { continue; }
            if let Some((w, last)) = &weekly {
                let k = last.partition_point(|&k| k < t);
                if !super::kmtld::base(&w[..k], c[t - 1], c[t], 6).is_some_and(|(pivot, ..)| c[t] <= pivot * 1.05) { continue; }
            }
            let ten = !always50 && runs[t.saturating_sub(look)..t].iter().any(|&k| k >= hold);
            pos = Some(Held { e: t, stop: l[t] * (1. - por), ten, trig10: f64::NAN, trig50: f64::NAN, exits: vec![], left: 1. });
        }
    }
    if let Some(mut q) = pos {
        if !q.exits.is_empty() { q.exits.push((to, c[to], q.left)); }
        let px = if q.exits.is_empty() { c[to] } else { q.exits.iter().map(|e| e.1 * e.2).sum() };
        out.push(Trade { dir: 1., legs: vec![Leg { i: q.e, px: c[q.e], w: 1.0 }], exit_i: to, exit_px: px, reason: "open".into(), entry_kind: "close", signal_i: q.e, open: true, exits: q.exits });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Invented bars: 60 quiet bars at 100, then a gap to 110 on three times the volume, bought at that close and sold under the day's low.
    #[test]
    fn a_gap_up_is_bought_at_the_close_and_stopped_under_its_low() {
        let mut b = vec![(100., 101., 99., 100., 100_000.); 60];
        b.extend([(110., 113., 109., 112., 300_000.), (112., 112.5, 108., 110., 100_000.), (110., 111., 109., 110., 100_000.)]);
        let rows: Vec<crate::Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| crate::Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: Some(v) }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 60, 112., 61, 109.));
    }
}
