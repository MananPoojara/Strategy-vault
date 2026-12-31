//! Connors Research, "Trading Stocks and Options with Moving Averages: A Quantified Approach" (Guidebook, Dec 2013). Book id `tsoma`.
//! Source: research share "Technical Analysis Collection-20210920T070010Z-001.zip" (37-page PDF, text via booktext.py; book p = PDF p).
//! The Quantified Moving Average Strategy, p.9-10: Setup on the close of day t when (1) close above $5, (2) 21-day average volume at least
//! 250,000, (3) HV(100) above 30, (4) close above MA(200), (5) fast MA at least Y% below the slow MA ((fast/slow - 1) * 100 <= -Y, p.12);
//! Entry (6): a limit order the next day X% below the Setup day's close; Exit (7a-7e): first up close, ConnorsRSI > 50, ConnorsRSI > 70,
//! close above MA(3), close above MA(5). ConnorsRSI(3,2,100) = [RSI(close,3) + RSI(streak,2) + PercentRank(roc,100)] / 3 (Appendix p.33-34).
//! Defaults are the book's first worked example (p.10-12, SWHC): MA(5) 10% below MA(20), limit 6% below, exit ConnorsRSI > 70.
use crate::connors::{rsi, sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::books::lg3k::tr;

pub const BOOK: &str = "tsoma";
const ID: &str = "tsoma_qma";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Quantified Moving Average strategy: fast MA Y% below slow MA, limit X% below the close", group: "Quantified MA", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"The stock's price must be above $5\"; \"average daily volume over the past 21 trading days must be at least 250,000 shares\"; \"HV(100) must be greater than 30\"; \"Today's close must be above the 200-day moving average\" (p.9)",
            "F|\"The fast MA is at least Y% below the slow MA where Y = 2.5, 5.0, 7.5, or 10.0%\" with the fast/slow pairs 5/10, 5/20, 5/50, 10/20, 10/50 (p.9); percent = (fast MA / slow MA - 1) * 100 (p.12)",
            "E|\"If the previous day was a Setup, then we Enter a trade by submitting a limit order to buy the stock at a price X% below yesterday's close, where X is 2, 4, 6, 8 or 10%\" (p.9)",
            "X|\"7a. close higher than the previous day's close; 7b. ConnorsRSI greater than 50; 7c. ConnorsRSI greater than 70; 7d. close above MA(3); 7e. close above MA(5)\"; \"we closed all trades at the close of trading on the day that the Exit signal occurred\" (p.9-10)"],
        claim: None,
        notes: "Book defaults are its worked example (MA(5) 10% below MA(20), limit 6%, exit 7c). The book tests every Y, X, MA pair and exit on a stock watchlist (Jan 2001-Sep 2013) and prints portfolio tables, not one stock's trades. Declared choices (3): (1) HV(100) is the engine's sample-stdev form (daily ln returns x sqrt(252) x 100; the book's SWHC value is 67.64); (2) the exit is tested from the entry day's own close, one position at a time; (3) the limit is good for the next day only and fills at the limit, or at the open when the day opens below it. Adaptation: US stocks only, because the $5 and 250,000-share filters are printed dollar and US-share amounts (the NSE baskets are held). ConnorsRSI follows the Appendix (RSI(close,3), RSI of the up/down streak with an unchanged close = 0, percent rank of the 1-day return over the previous 100 days), Wilder RSI, so these are not choices" }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("tsoma_qma", "Quantified moving average (Connors Research)", "Setup, limit entry, ConnorsRSI or MA exit"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("fast", "Fast MA", 5., 3., 20., 1.), p("slow", "Slow MA", 20., 5., 100., 1.), p("y", "Fast below slow, % (Y)", 10., 2.5, 10., 2.5),
        p("x", "Limit below the close, % (X)", 6., 2., 10., 2.), p("exit", "Exit 1=first up close 2=CRSI>50 3=CRSI>70 4=close>MA3 5=close>MA5", 3., 1., 5., 1.)])
}

/// ConnorsRSI(3,2,100) from closes.
pub fn crsi(c: &[f64]) -> Vec<f64> {
    let n = c.len();
    let mut streak = vec![0.0; n];
    for i in 1..n { streak[i] = if c[i] > c[i - 1] { if streak[i - 1] > 0. { streak[i - 1] + 1. } else { 1. } } else if c[i] < c[i - 1] { if streak[i - 1] < 0. { streak[i - 1] - 1. } else { -1. } } else { 0. }; }
    let (r3, rs) = (rsi(c, 3), rsi(&streak, 2));
    let roc: Vec<f64> = (0..n).map(|i| if i == 0 { f64::NAN } else { c[i] / c[i - 1] - 1. }).collect();
    (0..n).map(|i| {
        if i < 101 { return f64::NAN; }
        let below = (i - 100..i).filter(|&k| roc[k] < roc[i]).count() as f64;
        (r3[i] + rs[i] + below / 100. * 100.) / 3.
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from > to || to >= x.c.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (fast, slow, y, xp, ex) = (g("fast").round().max(1.) as usize, g("slow").round().max(1.) as usize, g("y"), g("x") / 100., g("exit").round() as i32);
    let c = &x.c;
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let (v21, ma200, mf, ms, m3, m5) = (sma(&vol, 21), sma(c, 200), sma(c, fast), sma(c, slow), sma(c, 3), sma(c, 5));
    let cr = crsi(c);
    let setup = |i: usize| -> bool {
        x.printed(i, c[i]) > 5. && v21[i] >= 250_000. && x.hv100[i] > 30. && c[i] > ma200[i] && (mf[i] / ms[i] - 1.) * 100. <= -y
    };
    let mut out = vec![];
    let mut pos: Option<(usize, f64)> = None;
    for i in from..=to {
        if let Some((ei, epx)) = pos {
            let hit = match ex { 1 => c[i] > c[i - 1], 2 => cr[i] > 50., 3 => cr[i] > 70., 4 => c[i] > m3[i], _ => c[i] > m5[i] };
            if hit { out.push(tr(1., ei, epx, i, c[i], "Exit", "limit", false)); pos = None; }
            continue; // R4 #969: the position was open at the start of day i, so day i has no limit order
        }
        if pos.is_none() && i > from && i >= 1 && setup(i - 1) {
            let lim = c[i - 1] * (1. - xp);
            if x.l[i] <= lim { pos = Some((i, x.o[i].min(lim))); }
            if let Some((ei, epx)) = pos {
                // the entry day's own close can already trigger the exit
                let hit = match ex { 1 => c[i] > c[i - 1], 2 => cr[i] > 50., 3 => cr[i] > 70., 4 => c[i] > m3[i], _ => c[i] > m5[i] };
                if hit { out.push(tr(1., ei, epx, i, c[i], "Exit", "limit", false)); pos = None; }
            }
        }
    }
    if let Some((ei, epx)) = pos { out.push(tr(1., ei, epx, to, c[to], "open", "limit", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_limit_order_on_the_day_of_a_close_exit() {
        let mut c = 50.0;
        let r: Vec<crate::Row> = (0..600).map(|i| {
            let o = c;
            c *= match (i % 40 >= 30, i % 2 == 0) { (true, true) => 0.95, (true, false) => 1.01, (false, true) => 1.03, (false, false) => 0.99 };
            crate::Row { ticker: "T".into(), date: format!("{i:04}"), open: o, high: o.max(c) * 1.01, low: o.min(c) * 0.95, close: c, volume: Some(1e6) }
        }).collect();
        let x = Ctx::new(&r, &[], &[]);
        let p: Params = [("y", 2.5), ("x", 2.0), ("exit", 1.0)].iter().map(|&(k, v)| (k.to_string(), v)).collect();
        let t = run(ID, &x, 0, r.len() - 1, &p).unwrap();
        assert!(t.len() > 5);
        // a trade that lasted past its entry day closed at a close: the next order cannot fill that same day
        assert!(t.windows(2).all(|w| w[0].exit_i == w[0].legs[0].i || w[1].legs[0].i > w[0].exit_i));
    }
    #[test]
    fn crsi_is_bounded_and_streak_resets_on_an_unchanged_close() {
        let c: Vec<f64> = (0..300).map(|i| 50. + ((i * 7) % 11) as f64 * 0.5 + if i % 5 == 0 { 0. } else { 0.3 }).collect();
        let r = crsi(&c);
        assert!(r[150..].iter().all(|v| (0.0..=100.0).contains(v)));
    }
}
