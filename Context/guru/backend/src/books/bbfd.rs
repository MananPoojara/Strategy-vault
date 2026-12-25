//! Thomas Busby with Patsy Busby Dow, "Trade to Win" (Wiley 2009; research share copy D012483), Chapter 6 "Fast Dance", pdf pp.101-102, review p.105: on the E-mini S&P (or mini Dow) futures, compare the 12:30 PM and 1:00 PM prices (US Central); higher: buy a break above the 12:30-1:00 range, lower: sell a break below it; 3.5 point initial stop and 3.5 point profit target; out of the position by 1:30 PM.
//! "Measure this mood by looking at the 12:30 PM prices and compare those prices to the 1:00 PM prices. Are prices higher or lower at 1:00 PM than at 12:30? If they are higher, I look to buy the mini Dow futures or the S&P futures. If they are lower, I will sell. ... the high of the range between 12:30 PM and 1:00 PM was 1390.75. I bought some positions at 1391.75 with a 3.5 point profit target. With this trade on the S&P, we use a 3.5 point initial stop." and "if prices break above or below that 30-minute range, I join the move ... I generally liquidate my positions by 1:30 PM." (pp.101, 105).
//! Book id `bbttw` (the existing Busby "Trade to Win" row). Lane K5 (16 Dec 2026): 5-minute NIFTY 50 / NIFTYBANK futures bars (helper books::k4x), a labelled R4 #340 / #476 adaptation. Independent reference authors/conv-1214/k5/bbfd/bbfd_ref.py.
use super::k4x::fut_bars;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bbttw";
pub const ID: &str = "bbttw_fast_dance";

const NOTE: &str = "[Declared adaptation, R4 #340 and #476 (a US E-mini rule run on the NSE index futures minute bars); unverified; also run on the SPY 1-minute series as 5-minute bars, where the mapping is exact: 12:30 CT = 13:30 ET; SPX is a comparison only, R4 #476] The clock is mapped by minutes after the session open, the 12:30 / 1:00 / 1:30 PM Central marks of a 8:30 AM Central open being 240 / 270 / 300 minutes in (NSE 13:15 / 13:45 / 14:15 from the 9:15 open). The price at a mark is the open of the 5-minute bar that starts at it. If the 'at 1:00' price is above the 'at 12:30' price the day is long only, if below short only, if equal no trade. The range is the high and low of the six 5-minute bars from the 12:30 mark up to the 1:00 mark. From the 1:00 mark the rule buys a break one tick above the range high (short: below the range low), filled at the level or at the open when a bar opens through it, on a bar that starts before the 1:30 mark. The 3.5 point stop and 3.5 point target (the S&P at 1390.75) are scaled to NIFTY as the same share of the price: 3.5 / 1390.75 = 0.2517% of the fill for both, and the one-point offset of the printed example 1 / 1390.75 = 0.0719% of the range edge (params off, stop, tgt in percent). 3 unstated choices (R4 #339), each a labelled reading: (1) the entry offset, the printed example being 1 point beyond the range high; (2) the 'indicator and market support' confirmation (S&P, Nasdaq, Dax and Dow agreeing) is not coded, only the price test is; (3) one trade a day, the position is closed at the open of the bar that starts at the 1:30 mark when neither the stop nor the target was hit, and a break after 1:30 is ignored. Exits are checked from the bar after the entry bar (stop first when one bar reaches both, a bar that opens through a level fills at its open). Days with a missing bar at a mark are skipped. The book prints one worked trade (S&P, 25 Apr 2008, long 1391.75, target hit) and no statistics, so no result is reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Busby Fast Dance: trade the break of the 12:30-1:00 PM range in the direction of the 12:30 to 1:00 price change, 3.5 point stop and target, out by 1:30 PM (5-minute NIFTY / BANKNIFTY futures)", group: "Trade to Win", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|\"Measure this mood by looking at the 12:30 PM prices and compare those prices to the 1:00 PM prices. Are prices higher or lower at 1:00 PM than at 12:30? If they are higher, I look to buy ... If they are lower, I will sell\" (p.101)",
            "E|\"if prices break above or below that 30-minute range, I join the move and buy or sell as indicated\" (p.105); \"the high of the range between 12:30 PM and 1:00 PM was 1390.75. I bought some positions at 1391.75\" (p.101)",
            "X|\"a 3.5 point profit target ... we use a 3.5 point initial stop\" (p.101); \"I generally liquidate my positions by 1:30 PM\" (p.105)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Busby Fast Dance", "5-minute NIFTY / BANKNIFTY futures")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("off", "Entry offset beyond the range, % (printed 1 point of 1390.75)", 0.0719, 0., 0.5, 0.01), p("stop", "Initial stop, % of the fill (printed 3.5 points of 1390.75)", 0.2517, 0.05, 2., 0.01), p("tgt", "Profit target, % of the fill (printed 3.5 points of 1390.75)", 0.2517, 0.05, 2., 0.01)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| *p.get(k).unwrap_or(&params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let (off, stp, tgt) = (g("off") / 100.0, g("stop") / 100.0, g("tgt") / 100.0);
    let Some(fb) = fut_bars(x, from, to, 5) else { return Some(vec![]) };
    let n = fb.c.len();
    let mut out = vec![];
    let mut s = 0;
    while s < n {
        let mut e = s; while e + 1 < n && fb.day[e + 1] == fb.day[s] { e += 1; }
        let d = fb.day[s];
        let op = crate::intraday::session_open(&x.r[d].ticker, &x.r[d].date) as i64;
        // bar starting at minute-of-day `m`: its stamp is the end of the bar
        let at = |m: i64| (s..=e).find(|&k| fb.stamp[k] as i64 == m + 5);
        if let (Some(a0), Some(a1), Some(a2)) = (at(op + 240), at(op + 270), at(op + 300)) {
            let dir = if fb.o[a1] > fb.o[a0] { 1.0 } else if fb.o[a1] < fb.o[a0] { -1.0 } else { 0.0 };
            if dir != 0.0 {
                let rng = &(a0..a1);
                let hi = rng.clone().map(|k| fb.h[k]).fold(f64::MIN, f64::max);
                let lo = rng.clone().map(|k| fb.l[k]).fold(f64::MAX, f64::min);
                let level = if dir > 0.0 { hi * (1.0 + off) } else { lo * (1.0 - off) };
                if let Some(j) = (a1..a2).find(|&k| if dir > 0.0 { fb.h[k] >= level } else { fb.l[k] <= level }) {
                    let fill = if dir > 0.0 { fb.o[j].max(level) } else { fb.o[j].min(level) };
                    let (sl, tp) = (fill * (1.0 - dir * stp), fill * (1.0 + dir * tgt));
                    let (mut xp, mut why) = (fb.o[a2], "1:30 PM");
                    let mut xk = a2;
                    for k in j + 1..a2 {
                        if dir > 0.0 {
                            if fb.l[k] <= sl && !(fb.o[k] >= tp) { xp = fb.o[k].min(sl); why = "stop"; xk = k; break; }
                            if fb.h[k] >= tp { xp = fb.o[k].max(tp); why = "target"; xk = k; break; }
                        } else {
                            if fb.h[k] >= sl && !(fb.o[k] <= tp) { xp = fb.o[k].max(sl); why = "stop"; xk = k; break; }
                            if fb.l[k] <= tp { xp = fb.o[k].min(tp); why = "target"; xk = k; break; }
                        }
                    }
                    out.push(fb.emit(crate::intraday::day_trade(dir, d, fill, d, xp, why, "close", false), j, false, xk, false));
                }
            }
        }
        s = e + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        let d: Vec<f64> = params(ID).unwrap().iter().map(|p| p.def).collect();
        assert_eq!(d, vec![0.0719, 0.2517, 0.2517]);
        assert!(params("x").is_none());
    }
}
