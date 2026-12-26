//! Andrew Aziz, "How to Day Trade for a Living" (research share copy D012838), Strategy 9 "Opening Range Breakouts", pp.173-178 (summary p.177-178): the 5-minute opening range, break of it after its close, stop a close beyond VWAP, exit on a new 5-minute low (high), no overnight holding (rule 3, p.227).
//! "The opening range must be significantly smaller than the stock's Average True Range (ATR). ... After the close of the first five minutes of trading ... if I see the stock is breaking the opening range, I enter the trade according to the direction of the breakout: long for an upward breakout and short for a downward move. My stop loss is a close below VWAP for the long positions and a break above VWAP for the short positions. ... If there was no obvious technical level for the exit and profit target, I exit when a stock shows signs of weakness (if I am long) or strength (if I am short). For example, if the price makes a new 5-minute low ... If I am short and the stock makes a new 5-minute high" (p.178).
//! Book id `adtfl`. Lane K5 (16 Dec 2026): 5-minute NIFTY 50 / NIFTYBANK futures bars (helper books::k4x), a labelled R4 #340 / #476 adaptation of a US single-stock rule. Independent reference authors/conv-1214/k5/adtfl/adtfl_ref.py.
use super::k4x::fut_bars;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "adtfl";
pub const ID: &str = "adtfl_orb5";

const NOTE: &str = "[Declared adaptation, R4 #340 and #476 (a US 'Stocks in Play' rule run on the NIFTY 50 and NIFTYBANK futures 5-minute bars); unverified; EMAs, ATR, prior highs and daily closes are read from the unadjusted FUT1 series across contract rolls, labelled] Opening range = the first 5-minute bar of the session. Filter: its high-low range is below param atr (1.0) times the daily ATR. After its close the first later 5-minute bar that trades one tick (0.05, param tick) above its high enters long, or one tick below its low enters short, filled at that level or at the open when the bar opens through it. Stop: a 5-minute close below the session VWAP (long) or above it (short). Exit: a new 5-minute low (long) or high (short), that is a bar trading through the low or high of the bar before it, filled at that level or at the open when it opens through it, else the close of the session's last bar. 4 unstated choices (R4 #339), each a labelled reading: (1) 'significantly smaller than the ATR' is the opening-range size below the daily ATR(14), the plain mean of the true ranges of the 14 sessions before the day (true range with the prior session close, from the futures bars); (2) the stop wording differs on p.174 and p.178 (a close beyond VWAP, a break beyond VWAP): both sides use a 5-minute close, and VWAP is the session's running sum of typical price (high + low + close)/3 times volume over volume on the 5-minute bars; (3) the profit target 'the next important technical level' (p.178 step 5: important intraday daily levels identified pre-market, moving averages on a daily chart with no length given, and/or the previous day's close) is not coded, none of the three, only the book's own fallback exit of step 6, the new 5-minute extreme; (4) one trade a day, the first break, one tick beyond the range; a bar that breaks both sides is skipped, and the exit and stop are watched from the bar after the entry bar (the new-extreme test first, then the VWAP close test). The 15- and 30-minute variants (p.178) are not coded. The book shows worked single-stock trades only (ELF 9 Mar 2017, PG 15 Feb 2017, TSN), no statistics, so no result is reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Aziz 5-minute opening range breakout: break of the first 5-minute bar on a small-range day, stop a close beyond VWAP, out on a new 5-minute extreme (5-minute NIFTY / BANKNIFTY futures)", group: "How to Day Trade for a Living", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|\"The opening range must be significantly smaller than the stock's Average True Range (ATR)\" (p.177-178)",
            "E|\"After the close of the first five minutes of trading ... if I see the stock is breaking the opening range, I enter the trade according to the direction of the breakout: long for an upward breakout and short for a downward move\" (p.178)",
            "X|\"My stop loss is a close below VWAP for the long positions and a break above VWAP for the short positions\"; \"if the price makes a new 5-minute low ... If I am short and the stock makes a new 5-minute high\" (p.178); no overnight holding (p.227)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Aziz 5-minute ORB", "5-minute NIFTY / BANKNIFTY futures")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("atr", "Opening range must be below this multiple of the daily ATR(14)", 1.0, 0.1, 2., 0.1), p("tick", "Tick beyond the opening range (NIFTY futures 0.05)", 0.05, 0.01, 1., 0.01)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| *p.get(k).unwrap_or(&params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let (atrf, tick) = (g("atr"), g("tick"));
    let Some(fb) = fut_bars(x, from, to, 5) else { return Some(vec![]) };
    let n = fb.c.len();
    let mut ss: Vec<(usize, usize)> = vec![];
    let mut s = 0;
    while s < n { let mut e = s; while e + 1 < n && fb.day[e + 1] == fb.day[s] { e += 1; } ss.push((s, e)); s = e + 1; }
    let hi: Vec<f64> = ss.iter().map(|&(a, e)| fb.h[a..=e].iter().cloned().fold(f64::MIN, f64::max)).collect();
    let lo: Vec<f64> = ss.iter().map(|&(a, e)| fb.l[a..=e].iter().cloned().fold(f64::MAX, f64::min)).collect();
    let cl: Vec<f64> = ss.iter().map(|&(_, e)| fb.c[e]).collect();
    let tr = |i: usize| (hi[i] - lo[i]).max((hi[i] - cl[i - 1]).abs()).max((lo[i] - cl[i - 1]).abs());
    let mut out = vec![];
    for (i, &(a, e)) in ss.iter().enumerate() {
        if i < 15 || e < a + 2 { continue; }
        let atr = (i - 14..i).map(tr).sum::<f64>() / 14.0;
        let (orh, orl) = (fb.h[a], fb.l[a]);
        if !(orh - orl < atrf * atr) { continue; }
        let (up, dn) = (orh + tick, orl - tick);
        let Some(j) = (a + 1..=e).find(|&k| fb.h[k] >= up || fb.l[k] <= dn) else { continue };
        if fb.h[j] >= up && fb.l[j] <= dn { continue; }
        let dir = if fb.h[j] >= up { 1.0 } else { -1.0 };
        let fill = if dir > 0.0 { fb.o[j].max(up) } else { fb.o[j].min(dn) };
        // running VWAP over the session's 5-minute bars
        let (mut pv, mut vv) = (0.0, 0.0);
        let mut vw = vec![0.0; e - a + 1];
        for k in a..=e { pv += (fb.h[k] + fb.l[k] + fb.c[k]) / 3.0 * fb.v[k]; vv += fb.v[k]; vw[k - a] = if vv > 0.0 { pv / vv } else { f64::NAN }; }
        let (mut xp, mut why, mut xk, mut xc) = (fb.c[e], "end of day", e, true);
        for k in j + 1..=e {
            if dir > 0.0 {
                if fb.l[k] < fb.l[k - 1] { xp = fb.o[k].min(fb.l[k - 1]); why = "new 5-minute low"; (xk, xc) = (k, false); break; }
                if fb.c[k] < vw[k - a] { xp = fb.c[k]; why = "close below VWAP"; (xk, xc) = (k, true); break; }
            } else {
                if fb.h[k] > fb.h[k - 1] { xp = fb.o[k].max(fb.h[k - 1]); why = "new 5-minute high"; (xk, xc) = (k, false); break; }
                if fb.c[k] > vw[k - a] { xp = fb.c[k]; why = "close above VWAP"; (xk, xc) = (k, true); break; }
            }
        }
        out.push(fb.emit(crate::intraday::day_trade(dir, fb.day[a], fill, fb.day[a], xp, why, "close", false), j, false, xk, xc));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        let d: Vec<f64> = params(ID).unwrap().iter().map(|p| p.def).collect();
        assert_eq!(d, vec![1.0, 0.05]);
        assert!(params("x").is_none());
    }
}
