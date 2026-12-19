//! Lane K4 (19 Dec 2026, D056086; lead assignment 08:03): Jay Lakhani, "The Way to Trade Forex" (2007), the 5, 20 and 60 period EMA system with the MACD phase filter (pdf pp.43-49):
//! "Confirmation to buy: when the 5 EMA crosses the 60 EMA moving upward", "Confirmation to sell short: EMA5 crosses the EMA60 moving downwards", the MACD (12, 26) "in phase 1" for a buy and "phase 3" for a sell short,
//! and the EMA5/60 recross to close (p.49 "Get ready to close"). Book id `wtfx`. Daily bars on the Norgate currency futures (&6E, &6B, &6J, &6S, R4 #381/#476; the book's worked trades are GBP, JPY and CHF
//! spot charts). Independent reference authors/catalog-1214/k4/wtfx_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "wtfx";
pub const ID: &str = "wtfx_ema_5_20_60";
pub const FUTURES_BASIS: &str = "Jay Lakhani, The Way to Trade Forex (2007) pp.43-49 (the 5, 20, 60 EMA system with the MACD phase filter; worked trades are GBP, JPY and CHF spot charts, not reproduced): run on the Norgate continuous euro, pound, yen and Swiss franc futures, daily bars, UNVERIFIED";

const NOTE: &str = "[HELD, no figures published (lead ruling REV-1219o, R4 #484): illustrated rule with worked trades that are not reproduced; 6 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340/#381)] The book prints (pdf pp.43-49): use a 5, 20 and 60 period EMA; warning to buy when the 5 EMA crosses the 20 EMA upward; confirmation to buy when the 5 EMA crosses the 60 EMA upward with the MACD (12, 26) in phase 1; get ready to close when the 5 EMA crosses the 60 EMA downward with the MACD in phase 3; the short side is the mirror. The four MACD cycle stages are printed (p.46: 1 crosses zero upward, 2 keeps rising to its maximum, 3 falls until it passes zero, 4 keeps falling to its minimum) with no numeric definition. Counted choices (6, more than 4, so the card is held, R4 #339/#484): (1) the MACD phase is read as the direction of the line on the crossing bar (the four cycle stages have no numeric definition, p.46); (2) an opposite 5/60 crossing closes the trade whether or not the MACD is in phase 3 (the recap of p.48 item 3 names the crossing alone, the recap of p.49 item 3 adds the phase 3 test); (3) the 5/20 warning is not required (p.48 item 1 is a warning); (4) a crossing that fails the MACD test is not retried on a later bar; (5) the fill is the open after the crossing close (the book suggests waiting 2 or 3 bars for a retrace on some trades and a market order after aggressive price action, pp.43, 45); (6) no stop (a trailing or protective stop is named without a distance, pp.46, 49). Not counted: the exit is the 5/60 recross and the reversal needs the MACD test (both printed, recap pp.48-49); EMAs seeded with the first close (the 60 EMA still carries about 13 percent of the seed at the first possible signal); price only. Declared adaptation (R4 #340/#381): the worked trades are spot GBPUSD, USDJPY and USDCHF charts (1.8935 on 14 Apr 2005, 1.2601 on 4 Oct 2004), the vault runs the daily Norgate back-adjusted currency futures for the euro, pound, yen and franc, whose prices are the inverse of USDCHF and USDJPY quotes, so the printed prices and pips cannot be compared directly.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lakhani EMA 5/20/60: the 5 EMA crossing the 60 EMA with the MACD in phase, close on the recross", group: "Lakhani · The Way to Trade Forex",
        session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (R4 #339 / #484): six counted unstated choices (the MACD phase reading, the exit with or without the phase, no 5/20 warning, no retry of a failed crossing, the fill, no stop); the worked trades are spot charts and are not reproduced, so no figures are published"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|MACD (12, 26): phase 1 (rising from the zero line) confirms a buy, phase 3 (falling to the zero line) confirms a sell short (pp.46-47)",
            "E|buy when the 5 EMA crosses the 60 EMA upward with the MACD rising; sell short when it crosses downward with the MACD falling (pp.43, 48)",
            "X|close when the 5 EMA crosses the 60 EMA the other way (p.49)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Lakhani EMA 5/20/60", "Lakhani")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "fast", label: "Fast EMA (printed 5)", def: 5., min: 2., max: 20., step: 1. }, ParamDef { key: "slow", label: "Slow EMA (printed 60)", def: 60., min: 20., max: 120., step: 5. }, ParamDef { key: "phase", label: "MACD direction test on the crossing bar: 1 on, 0 off", def: 1., min: 0., max: 1., step: 1. }])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2.0 / (n as f64 + 1.0); let mut o = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1.0 - a) * o[i - 1] }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (f, s, ph) = (g("fast").round().max(1.) as usize, g("slow").round().max(2.) as usize, g("phase") >= 0.5);
    let (a, b) = (ema(&x.c, f), ema(&x.c, s));
    let macd: Vec<f64> = ema(&x.c, 12).iter().zip(ema(&x.c, 26)).map(|(p, q)| p - q).collect();
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, price
    for k in from.max(s)..to {
        let up = a[k - 1] <= b[k - 1] && a[k] > b[k];
        let dn = a[k - 1] >= b[k - 1] && a[k] < b[k];
        if !up && !dn { continue; }
        let d = if up { 1.0 } else { -1.0 };
        let o = x.o[k + 1];
        if let Some((pd, ei, ep)) = pos { if pd != d { out.push(day_trade(pd, ei, ep, k + 1, o, "the 5 and 60 EMAs crossed back", "open", false)); pos = None; } }
        let ok = !ph || (d > 0. && macd[k] > macd[k - 1]) || (d < 0. && macd[k] < macd[k - 1]);
        if pos.is_none() && ok { pos = Some((d, k + 1, o)); }
    }
    if let Some((d, ei, ep)) = pos { out.push(day_trade(d, ei, ep, to, x.c[to], "open at the end of the data", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_crossing_with_a_rising_macd_buys_and_the_recross_closes() {
        // 80 flat bars, a rise of 40, a fall of 60
        let c: Vec<f64> = (0..80).map(|_| 100.).chain((1..=40).map(|i| 100. + i as f64)).chain((1..=60).map(|i| 140. - i as f64)).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &p)| Row { ticker: "T".into(), date: format!("{}-{:02}-{:02}", 2000 + i / 336, i % 336 / 28 + 1, i % 28 + 1), open: p, high: p, low: p, close: p, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 1, "{t:?}");
        assert!(t[0].dir > 0. && t[0].legs[0].i > 80 && t[0].legs[0].i < 90, "{t:?}");
        assert!(!t[0].open && t[0].exit_i > 120, "{t:?}");
    }
    /// K4_FUT=<_CCB csv, quoted Date,Symbol,Name,Open,High,Low,Close,Volume> or K4_CSV/K4_T (us_data) and K4_DUMP=<out>: trades, for authors/catalog-1214/k4/wtfx_ref.py.
    #[test]
    fn dump_real() {
        let Ok(out) = std::env::var("K4_DUMP") else { return };
        let mut r: Vec<Row> = Vec::new();
        if let Ok(fut) = std::env::var("K4_FUT") {
            for l in std::fs::read_to_string(fut).unwrap().lines().skip(1) {
                let c: Vec<String> = l.split(',').map(|v| v.trim_matches('"').to_string()).collect();
                r.push(Row { ticker: "F".into(), date: c[0].clone(), open: c[3].parse().unwrap(), high: c[4].parse().unwrap(), low: c[5].parse().unwrap(), close: c[6].parse().unwrap(), volume: None });
            }
        } else { return }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|phase=0", "phase=0"), ("|fast=8", "fast=8")] {
            let mut p = Params::new();
            if let Some((k, vv)) = kv.split_once('=') { p.insert(k.into(), vv.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
