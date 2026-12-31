//! Charles D. Kirkpatrick II, "Time the Markets: Using Technical Analysis to Interpret Economic Data" (FT Press, revised ed. 2012; research share copy D016334), chapter 9, "The Technical System" and Table 9.2 (image table), chapter 4 (execution) and Appendix C (EasyLanguage).
//! Book id `ckttm`. Lane K5 (19 Dec 2026), lead assignment D016334. Two filtered moving-average crossover systems on the S&P 500 monthly closes run at the same time, one for buys and one for sells: Table 9.2 buy FLEN 1, SLEN 7, filter 2%; sell FLEN 8, SLEN 18, filter 2%; protective stop long 6%, short 23%; ATR trailing stop long 27 x 4.4, short 5 x 13.5.
//! Daily bars of SPY and SPX (aggregated to months here). Independent reference authors/conv-1214/k5/ckttm/ckttm_ref.py.
use super::scdtac::month_groups;
use super::tselhs::Book;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ckttm";
pub const ID: &str = "ckttm_dual_ma";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Declared adaptation, unverified] Printed record (Table 9.2): 19 trades, net profit USD 8,807 on a USD 100 trade (ROA 8,807%), CAGR 12.0%, maximum drawdown 16.4%, 91.7% of the time in the market over 39.5 years, on S&P 500 data of the 1960s to 2011 that is not held here (the cash index opens are real only from 2014 and SPY starts in 1993), so the figures are not compared (R4 #368). Rules: month-end closes; buy signal when the 1-month average (the close) crosses above 1.02 x the 7-month simple average; sell (short) signal when the 8-month average crosses below 0.98 x the 18-month average (a cross = the previous month on or beyond, this month strictly past; when both fire in one month the sell wins, as in the Appendix C code order); signals are recorded at the month end and executed at the next month's open (chapter 4; the Appendix C code has a delay input of 1 that books at the close of the following bar, a TradeStation detail, the text of chapter 4 is followed); a signal against the open position reverses it. Stops may signal intra-month (chapter 4): protective stop 6% below a long entry and 23% above a short entry; ATR trailing stop at the position's high since entry minus 27 x 4.4 (short: the low plus 5 x 13.5) average true ranges of monthly bars. 4 unstated choices (R4 #339): (1) monthly bars are the calendar-month aggregates of the daily bars (open of the first day, extreme highs and lows, last close); (2) the average true range is the simple average of the last n completed months' true ranges (TradeStation AvgTrueRange), fixed for the month, and the position's high or low runs on daily bars; (3) stops are tested on daily bars from the entry day, a stop level that the open has already passed fills at that open, otherwise at the level; after a stop the system stays flat until the next signal; (4) the system starts flat and a repeat signal in the direction already held changes nothing. Stops touched on the entry day cannot be ordered against the entry open from daily bars, the gate row measures that share (R4 #175).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Kirkpatrick dual filtered moving-average crossover on monthly closes (buy 1/7 + 2%, sell 8/18 - 2%, stops 6% / 23% and ATR trailing), S&P 500 timing", group: "Time the Markets · Ch.9 technical system", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Table 9.2: buy signals FLEN 1, SLEN 7, filter 2%; sell signals FLEN 8, SLEN 18, filter 2%; \"two separate filtered, moving average crossover systems, one for tops and another for bottoms, both running concurrently\" (ch.9)",
            "E|Appendix C: \"If FMA crosses above SMA*(1+Filter) ... Buy\"; \"If FMA crosses below SMA*(1-Filter) ... Sellshort\"; \"All entry signals are recorded at the close of the month and hypothetically executed at the opening price of the following month\" (ch.4)",
            "X|Table 9.2: protective stop long 6%, short 23%; ATR trailing stop long 27 x 4.4, short 5 x 13.5; \"Protective and trailing stops, however, may signal intra-month\"; the opposite signal reverses"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Kirkpatrick dual MA", "monthly 1/7 and 8/18, 2% filters")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("bf", "Buy fast length (printed 1)", 1., 1., 24., 1.), p("bs", "Buy slow length (printed 7)", 7., 2., 60., 1.), p("sf", "Sell fast length (printed 8)", 8., 1., 24., 1.), p("ss", "Sell slow length (printed 18)", 18., 2., 60., 1.), p("filt", "Filter, percent (printed 2)", 2., 0., 10., 0.5), p("lstop", "Protective stop long, percent (printed 6)", 6., 0., 50., 1.), p("sstop", "Protective stop short, percent (printed 23)", 23., 0., 50., 1.)])
}
fn sma(v: &[f64], n: usize, k: usize) -> f64 { if k + 1 < n { f64::NAN } else { v[k + 1 - n..=k].iter().sum::<f64>() / n as f64 } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let sch = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| sch.iter().find(|d| d.key == k).unwrap().def);
    let (bf, bs, sf, ss) = (g("bf") as usize, g("bs") as usize, g("sf") as usize, g("ss") as usize);
    let (flt, lst, sst) = (g("filt") / 100., g("lstop") / 100., g("sstop") / 100.);
    let groups: Vec<(usize, usize)> = month_groups(x).into_iter().filter(|m| m.1 >= from && m.0 <= to).collect();
    let nm = groups.len();
    if nm < 30 { return Some(vec![]); }
    let mc: Vec<f64> = groups.iter().map(|m| x.c[m.1]).collect();
    let mh: Vec<f64> = groups.iter().map(|m| (m.0..=m.1).map(|i| x.h[i]).fold(f64::MIN, f64::max)).collect();
    let ml: Vec<f64> = groups.iter().map(|m| (m.0..=m.1).map(|i| x.l[i]).fold(f64::MAX, f64::min)).collect();
    let tr: Vec<f64> = (0..nm).map(|k| if k == 0 { mh[k] - ml[k] } else { (mh[k].max(mc[k - 1])) - (ml[k].min(mc[k - 1])) }).collect();
    let mut bk = Book::new();
    let mut want = 0i8; // pending direction recorded at the last month end
    let (mut hi_run, mut lo_run) = (f64::MIN, f64::MAX);
    for k in 0..nm {
        let (s, e) = groups[k];
        // execute the signal recorded at the previous month end at this month's open
        if want != 0 && k > 0 {
            let d = want as f64;
            if bk.side() != d {
                if bk.side() != 0. { bk.exit_next(s, x.o[s], "opposite signal"); }
                bk.enter(d, s, x.o[s], "open");
                hi_run = f64::MIN; lo_run = f64::MAX;
            }
            want = 0;
        }
        // stops, tested on daily bars (an ATR is that of the last completed months)
        if bk.side() != 0. {
            let long = bk.side() > 0.;
            let (atr_n, mult) = if long { (27usize, 4.4) } else { (5usize, 13.5) };
            let atr = if k >= atr_n { sma(&tr, atr_n, k - 1) } else { f64::NAN };
            for i in s.max(from)..=e.min(to) {
                if bk.side() == 0. { break; }
                if bk.entry_bar().map_or(false, |b| b > i) { continue; }
                hi_run = hi_run.max(x.h[i]); lo_run = lo_run.min(x.l[i]);
                let ep = bk.entry_px();
                let (pst, ast) = if long { (ep * (1. - lst), if atr.is_finite() { hi_run - atr * mult } else { f64::NEG_INFINITY }) } else { (ep * (1. + sst), if atr.is_finite() { lo_run + atr * mult } else { f64::INFINITY }) };
                if long {
                    let lvl = pst.max(ast);
                    if lst > 0. || atr.is_finite() { if x.l[i] <= lvl { let px = if bk.entry_bar() != Some(i) && x.o[i] < lvl { x.o[i] } else { lvl }; bk.exit(i, px, if lvl == pst { "protective stop" } else { "ATR trailing stop" }); } }
                } else {
                    let lvl = pst.min(ast);
                    if sst > 0. || atr.is_finite() { if x.h[i] >= lvl { let px = if bk.entry_bar() != Some(i) && x.o[i] > lvl { x.o[i] } else { lvl }; bk.exit(i, px, if lvl == pst { "protective stop" } else { "ATR trailing stop" }); } }
                }
            }
        }
        // month-end signals
        if k >= bs.max(ss) {
            let buy = |j: usize| sma(&mc, bf, j) - sma(&mc, bs, j) * (1. + flt);
            let sell = |j: usize| sma(&mc, sf, j) - sma(&mc, ss, j) * (1. - flt);
            let (cb, cs) = (buy(k - 1) <= 0. && buy(k) > 0., sell(k - 1) >= 0. && sell(k) < 0.);
            want = if cs { -1 } else if cb { 1 } else { 0 };
        }
    }
    Some(bk.done(to.min(groups[nm - 1].1), x.c[to.min(groups[nm - 1].1)]))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "ckttm" && reviewed(def.id),
    label: "The book trades the S&P 500 index (monthly closes, 1960s to 2011); it is run here as a declared application of the same rule on SPY, QQQ, IWM, the SPX, NDX and DJI cash indices and individual stocks, with real next-month opens from the ETF start dates and from 2014 (SPX), 2001 (NDX), 2016 (DJI).",
    basis: "Charles D. Kirkpatrick II, Time the Markets (2012), chapter 9 and Table 9.2, chapter 4 and Appendix C: the dual filtered moving-average crossover system on the S&P 500.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn params_and_trades() {
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![1., 7., 8., 18., 2., 6., 23.]);
        assert!(params("x").is_none() && !reviewed("x"));
        // 15 years of daily bars: long up-waves and sharp drops, 21 days a month
        let r: Vec<Row> = (0..3780).map(|i| { let m = i / 21; let v = 100. + 30. * (m as f64 / 14.).sin() + 0.3 * (i % 21) as f64; Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + m / 12, 1 + m % 12, 1 + i % 21), open: v, high: v + 1., low: v - 1., close: v, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2, "trades {}", t.len());
        assert!(t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.), "{} trades", t.len());
    }
}
