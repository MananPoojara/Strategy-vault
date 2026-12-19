//! Larry Williams, "Trade Stocks and Commodities with the Insiders: Secrets of the COT Report" (Wiley 2005), Ch.7 the British pound price and volume test (printed pp.88-91, audit report D012804.md):
//! "a 60-day moving average of price was compared to a 60-day moving average of volume", each "greater than two days ago", exit "20 days after a volume/price pattern", no stop. The book's own book id is `lwcot`.
//! Reference authors/conv-1123/K2/lwpound_ref.py (written from the page). Run on the Norgate British Pound continuous contract (&6B); the volume is that file's volume column.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lwcot";
pub const IDS: &[&str] = &["lwcot_gbp_pu_vu", "lwcot_gbp_pu_vd", "lwcot_gbp_pd_vd", "lwcot_gbp_pd_vu"];
pub fn is(id: &str) -> bool { IDS.contains(&id) }

const NOTE: &str = "[Counted unstated choices, 4 (R4 #339/#373/#400)] (1) The test is run on the Norgate British Pound continuous contract (&6B, back-adjusted) with the file's own volume column (continuous-contract volume as Norgate publishes it; whether it is total or front-month volume is not stated by the source file), a declared adaptation of the book's pound futures data (R4 #340, #471). (2) Both averages are 60-day simple averages; \"greater than two days ago\" compares the average on the signal day with the average two bars earlier, and an exact tie (flat closes) is neither up nor down; the signal is read at the close and the entry is the next open. (3) One position at a time: after the 20-day exit the next signal, if the condition still holds, enters at the next open (the book does not say). (4) \"Exiting 20 days after\" is read as the open of the 20th bar after the entry bar. No stop (printed: \"no stop was used\"). Dollars use the pound contract of 62,500 pounds per quote unit.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rule: &'static [&'static str], c| StrategyDef { id, name, group: "Ch 7 · Price and volume (British pound)", session: 0, dir: "Long", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules: rule, notes: NOTE, claim: c };
    vec![
        d("lwcot_gbp_pu_vu", "British pound: 60-day average of price up, of volume up; exit after 20 days",
            &["F|\"the moving average of each was greater than two days ago\" (p.88): a 60-day moving average of price and a 60-day moving average of volume, both above their value two days earlier", "E|Buy at the next open after the condition holds at the close (read; the book says only that the pattern is tested), one position at a time", "X|\"exiting 20 days after a volume/price pattern. To test these patterns no stop was used\" (p.88)"],
            claim("127", "", "$157 (total $20,123)", "20 days", "British pound futures, Ch.7")),
        d("lwcot_gbp_pu_vd", "British pound: 60-day average of price up, of volume down; exit after 20 days",
            &["F|The 60-day average of price above its value two days ago and the 60-day average of volume below it (p.89)", "E|Buy at the next open after the condition holds at the close (read), one position at a time", "X|20 days after, no stop (p.88)"],
            claim("133", "", "total $9,028", "20 days", "British pound futures, Ch.7")),
        d("lwcot_gbp_pd_vd", "British pound: 60-day average of price down, of volume down; exit after 20 days",
            &["F|The 60-day average of price below its value two days ago and the 60-day average of volume below it (p.90)", "E|Buy at the next open after the condition holds at the close (read), one position at a time", "X|20 days after, no stop (p.88)"],
            claim("99", "", "total $6,983", "20 days", "British pound futures, Ch.7")),
        d("lwcot_gbp_pd_vu", "British pound: 60-day average of price down, of volume up; exit after 20 days",
            &["F|\"price down and volume up\" (p.91): the 60-day average of price below its value two days ago and the 60-day average of volume above it", "E|Buy at the next open after the condition holds at the close (read), one position at a time", "X|20 days after, no stop (p.88)"],
            claim("102", "61%", "$487 (total $42,673)", "20 days", "British pound futures, Ch.7")),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let l = match id { "lwcot_gbp_pu_vu" => "price up, volume up", "lwcot_gbp_pu_vd" => "price up, volume down", "lwcot_gbp_pd_vd" => "price down, volume down", "lwcot_gbp_pd_vu" => "price down, volume up", _ => return None };
    Some(("lwcot_gbp", "British pound price and volume test", l))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !is(id) { return None; }
    Some(vec![
        ParamDef { key: "ma_n", label: "Moving average days (book example 60)", def: 60., min: 5., max: 200., step: 5. },
        ParamDef { key: "hold", label: "Exit after N bars (book 20)", def: 20., min: 1., max: 100., step: 1. },
        ParamDef { key: "pt_usd", label: "Dollars per quote unit (pound contract 62,500)", def: 62500., min: 1000., max: 200000., step: 2500. },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !is(id) || from >= to || to >= x.r.len() { return None; }
    let (pd, vd) = match id { "lwcot_gbp_pu_vu" => (1., 1.), "lwcot_gbp_pu_vd" => (1., -1.), "lwcot_gbp_pd_vd" => (-1., -1.), _ => (-1., 1.) };
    let n = p.get("ma_n").copied().unwrap_or(60.).max(2.) as usize;
    let hold = p.get("hold").copied().unwrap_or(20.).max(1.) as usize;
    let (o, c) = (&x.o, &x.c);
    let len = c.len();
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let ma = |s: &[f64], k: usize| -> f64 { if k + 1 < n { f64::NAN } else { s[k + 1 - n..=k].iter().sum::<f64>() / n as f64 } };
    // condition at the close of bar k
    let cond = |k: usize| -> bool {
        if k < 2 { return false; }
        let (a, b, v1, v0) = (ma(c, k), ma(c, k - 2), ma(&vol, k), ma(&vol, k - 2));
        a.is_finite() && b.is_finite() && v1.is_finite() && v0.is_finite() && pd * (a - b) > 1e-9 * a.abs() && vd * (v1 - v0) > 1e-9 * v1.abs()
    };
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    for t in 1..=to {
        if let Some((e, px)) = pos {
            if t == e + hold {
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: o[t], reason: "20 days after the pattern".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] });
                pos = None;
            }
        }
        if pos.is_none() && t > from && t < len && cond(t - 1) { pos = Some((t, o[t])); }
    }
    if let Some((e, px)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn price_down_volume_up_enters_next_open_and_exits_after_hold() {
        let rows: Vec<crate::Row> = (0..12).map(|i| { let v = 12. - i as f64 * 0.5; crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: v, high: v + 0.2, low: v - 0.2, close: v, volume: Some(100. + 10. * i as f64) } }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let mut p = Params::new(); p.insert("ma_n".into(), 3.); p.insert("hold".into(), 4.);
        let t = run("lwcot_gbp_pd_vu", &x, 0, rows.len() - 1, &p).unwrap();
        // the 3-day averages first exist at bar 2, two bars earlier at bar 4: signal at the close of bar 4, entry at the bar 5 open
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (5, 9.5, 9, 7.5));
        // a rising price never gives the price-down condition
        let up: Vec<crate::Row> = (0..12).map(|i| { let v = 10. + i as f64; crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: v, high: v, low: v, close: v, volume: Some(100. + 10. * i as f64) } }).collect();
        let x = Ctx::new(&up, &up, &[]);
        assert!(run("lwcot_gbp_pd_vu", &x, 0, up.len() - 1, &p).unwrap().is_empty());
        assert!(!run("lwcot_gbp_pu_vu", &x, 0, up.len() - 1, &p).unwrap().is_empty());
    }
}
