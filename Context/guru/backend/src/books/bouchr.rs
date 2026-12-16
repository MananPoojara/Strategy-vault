//! Mark Boucher, "Low-Risk Opportunistic Long/Short Stock Trading + Portfolio Strategy Letter" in the TradingMarkets 2001 Strategies Workbook (book id `bouchr`,
//! catalogue row D042289), printed p.106-109 (pdf p.106-109): "Buy S&P 500 when S&P 500 > S&P 500 40-week moving average (M.A.) and either 3-month T-Bill Yield is <
//! 3-month T-Bill Yield 40-week M.A. or T-Bond Yield < T-Bond Yield 40-week M.A. Exit S&P 500 when the above criteria is not met and hold 3-month T-Bills."
//! Weekly closes of the three series; trade list 1944-1997 printed. Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/bouchr_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bouchr";
const ID: &str = "bouchr_40wk_switch";

const NOTE: &str = "[Stated rule with a printed trade list + 4 counted unstated choices (#339/#400)] Boucher prints the rule and a trade list 1/1944-12/1997 (p.106-109, 89 percent of years profitable, maximum drawdown 9.70 percent, CAR 10.24 percent against 8.50 percent for the S&P 500). The vault holds the S&P 500 from 1983, the 3-month bill yield (FRED DTB3) from 1954 and the 10-year yield (FRED DGS10) from 1962, so the list is compared only from 1983 to 1997 and the 1944-1982 trades are not reproduced. Counted choices: (1) the weekly close is the last trading day of the calendar week and each 40-week average includes the current week; (2) the T-bond yield is the 10-year constant-maturity yield (DGS10), the book's long bond is not held; (3) the position is bought or sold at the weekly close of the signal week, the book's own convention, and the publication delay of the FRED yields is not applied (R4 #372: a one-business-day lag would move the signal by at most one week); (4) the bills leg is not credited: out of the S&P 500 the strategy is flat cash, while the book credits 3-month bills, so the equity curve here is below the book's. No costs. Run on the S&P 500 and SPY as a declared application.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Boucher S&P 500 40-week switch: long above its 40-week average while the bill or bond yield is below its own 40-week average, else bills", group: "TradingMarkets 2001 Strategies Workbook · Boucher", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &["DGS10", "DTB3"], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Buy S&P 500 when S&P 500 > S&P 500 40-week moving average (M.A.) and either 3-month T-Bill Yield is < 3-month T-Bill Yield 40-week M.A. or T-Bond Yield < T-Bond Yield 40-week M.A.\" (p.106); data: weekly close of the three series",
            "X|\"Exit S&P 500 when the above criteria is not met and hold 3-month T-Bills.\" (p.106)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("bouchr", "Boucher 40-week switch", "S&P 500 / bills on weekly closes")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "weeks", label: "Moving-average length in weeks (printed 40)", def: 40., min: 10., max: 80., step: 1. }])
}

fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1), d[8..10].parse().unwrap_or(1));
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400); let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (y10, y3) = (x.series("DGS10")?, x.series("DTB3")?);
    let w = p.get("weeks").copied().unwrap_or(40.).round().max(2.) as usize;
    // weekly closes: the last bar of each Monday-based week; yields are the last published value up to that bar
    let wk = |i: usize| (days(&x.r[i].date) + 3).div_euclid(7); // 1970-01-01 was a Thursday
    let mut ends: Vec<usize> = Vec::new();
    for i in 0..=to { if i == to || wk(i + 1) != wk(i) { ends.push(i); } }
    let last = |s: &[f64], upto: usize| -> f64 { (0..=upto).rev().map(|k| s[k]).find(|v| v.is_finite()).unwrap_or(f64::NAN) };
    let px: Vec<f64> = ends.iter().map(|&i| x.c[i]).collect();
    let b: Vec<f64> = ends.iter().map(|&i| last(y3, i)).collect();
    let n: Vec<f64> = ends.iter().map(|&i| last(y10, i)).collect();
    let avg = |v: &[f64], k: usize| -> f64 { if k + 1 < w { return f64::NAN; } let s = &v[k + 1 - w..=k]; if s.iter().any(|a| !a.is_finite()) { f64::NAN } else { s.iter().sum::<f64>() / w as f64 } };
    let mut out = Vec::new();
    let mut open: Option<usize> = None; // bar index of the entry
    for k in 0..ends.len() {
        let (ma, ba, na) = (avg(&px, k), avg(&b, k), avg(&n, k));
        let on = ma.is_finite() && px[k] > ma && ((ba.is_finite() && b[k] < ba) || (na.is_finite() && n[k] < na));
        let i = ends[k];
        match (open, on) {
            (None, true) if i >= from => open = Some(i),
            (Some(e), false) => {
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: i, exit_px: x.c[i], reason: "criteria not met".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
                open = None;
            }
            _ => {}
        }
    }
    if let Some(e) = open { if e < to { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] }); } }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "Boucher's S&P 500 / 3-month bill / T-bond 40-week switch (TradingMarkets 2001 Strategies Workbook, p.106-109) runs on the S&P 500 and SPY as a declared application with the FRED 3-month bill and 10-year yields (the book's long bond is the 10-year proxy); the printed 1944-1997 trade list is compared from 1983 only",
    basis: "Boucher, TradingMarkets 2001 Strategies Workbook, printed p.106-109; FRED DTB3 and DGS10 (extra_data/us); UNVERIFIED against the printed list before 1983",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weeks_group_by_calendar_week() {
        assert_eq!(days("1970-01-01"), 0);
        assert_eq!((days("1970-01-05") + 3).div_euclid(7), (days("1970-01-09") + 3).div_euclid(7)); // Monday and Friday
        assert_ne!((days("1970-01-09") + 3).div_euclid(7), (days("1970-01-12") + 3).div_euclid(7));
    }
}
