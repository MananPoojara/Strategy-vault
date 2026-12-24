//! Deel, "The Strategic Electronic Day Trader" (McGraw-Hill; research share copy D012581), the "open trend run" of pdf 49 (book p.87) with the book's own 7- and 17-period EMA rules of pdf 81-82 (book p.150-152).
//! "An open trend run is best described as a stock that has massive upward or downward momentum from the opening of the day ... Identifying an open trend run begins with the first five-minute bar ... (bar A). From the open, you have higher highs and higher lows. The lows stay above a 7- and a 17-period exponential moving average. You enter open trend runs early in the trend, using the low of the first opening bar as your exit point" (pdf 49); "There is simply no reason to abandon this trade unless it penetrates the seven-period exponential moving average. Use the violation of the moving average as a sell signal" (pdf 82); "If you are a day trader, by definition you must be in a cash position at the end of the day" (pdf 24).
//! Book id `sedt`. Lane K5 (16 Dec 2026): 5-minute NIFTY 50 / NIFTYBANK futures bars (helper books::k4x) as a labelled R4 #340 adaptation of single-stock intraday trading. Independent reference authors/conv-1214/k5/sedt/sedt_ref.py.
use super::k4x::fut_bars;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sedt";
pub const ID: &str = "sedt_open_trend_run";

const NOTE: &str = "[Declared adaptation, R4 #340 (single-stock intraday rule run on index futures minute bars); unverified; EMAs, ATR, prior highs and daily closes are read from the unadjusted FUT1 series across contract rolls, labelled (NIFTY contexts); SPY runs on its own 1-minute series as 5-minute bars from the 09:30 ET open, no volume used; the SPX cash-index minutes are a comparison only, R4 #476] Open trend run on 5-minute session bars. Long: the first bar of the day is bar A; a bar after it makes a higher high and a higher low than the bar before it, and every bar's low from the open stays above both the 7- and the 17-period exponential average of the 5-minute close; short is the mirror (lower lows, lower highs, highs below both averages). The stop is the low of the first opening bar (the high for a short). The book's exit is the violation of the 7-period average (pdf 82), and a day trader ends the day in cash (pdf 24). 4 unstated choices (R4 #339), each a labelled reading: (1) 'early in the trend' is the close of the third bar (15 minutes after the open, after the book's wait of at least 10 minutes, pdf 76) with the second and third bars each making a higher high and a higher low (lower, for a short); (2) the exit is a 5-minute close beyond the 7-period average (below it for a long), the support-line break of 1/8 to 1/4 point being drawn by eye; (3) the fill is the close of the signal bar and the exit the close of the exit bar, a stop that is touched fills at the stop price or at the open when the bar opens through it; (4) the averages run continuously over the bars of all sessions (alpha = 2/(n+1), seeded with the first close). At most one run a day; the book gives no result for this rule (worked Intel, Motorola, Micron and Gillette trades only).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Open trend run: higher highs and higher lows from the open above the 7 and 17 EMA, stop at the first bar's low, out on a 7 EMA violation (5-minute NIFTY / BANKNIFTY futures)", group: "The Strategic Electronic Day Trader · open trend run", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|\"Identifying an open trend run begins with the first five-minute bar ... (bar A). From the open, you have higher highs and higher lows. The lows stay above a 7- and a 17-period exponential moving average. You enter open trend runs early in the trend\" (pdf 49)",
            "X|\"using the low of the first opening bar as your exit point\" (pdf 49); \"There is simply no reason to abandon this trade unless it penetrates the seven-period exponential moving average. Use the violation of the moving average as a sell signal\" (pdf 82); cash at the end of the day (pdf 24)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Deel open trend run", "5-minute NIFTY / BANKNIFTY futures")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("bars", "Bars from the open to the signal close (3 = 15 minutes)", 3., 3., 8., 1.), p("fast", "Fast EMA period (printed 7)", 7., 3., 30., 1.), p("slow", "Slow EMA period (printed 17)", 17., 5., 60., 1.)])
}
fn ema(c: &[f64], n: f64) -> Vec<f64> {
    let a = 2.0 / (n + 1.0);
    let mut o = Vec::with_capacity(c.len());
    for (i, &v) in c.iter().enumerate() { o.push(if i == 0 { v } else { a * v + (1.0 - a) * o[i - 1] }); }
    o
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| *p.get(k).unwrap_or(&params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let (nb, nf, ns) = (g("bars").round() as usize, g("fast"), g("slow"));
    let Some(fb) = fut_bars(x, from, to, 5) else { return Some(vec![]) };
    let (ef, es) = (ema(&fb.c, nf), ema(&fb.c, ns));
    let n = fb.c.len();
    let mut out = vec![];
    let mut s = 0;
    while s < n {
        let mut e = s;
        while e + 1 < n && fb.day[e + 1] == fb.day[s] { e += 1; }
        let sig = s + nb - 1;
        if sig < e {
            let up = (s + 1..=sig).all(|j| fb.h[j] > fb.h[j - 1] && fb.l[j] > fb.l[j - 1]) && (s..=sig).all(|j| fb.l[j] > ef[j] && fb.l[j] > es[j]);
            let dn = (s + 1..=sig).all(|j| fb.h[j] < fb.h[j - 1] && fb.l[j] < fb.l[j - 1]) && (s..=sig).all(|j| fb.h[j] < ef[j] && fb.h[j] < es[j]);
            if up || dn {
                let d = if up { 1.0 } else { -1.0 };
                let (entry, stop) = (fb.c[sig], if up { fb.l[s] } else { fb.h[s] });
                let (mut xj, mut xp, mut why) = (e, fb.c[e], "end of day");
                for j in sig + 1..=e {
                    let hit = if up { fb.l[j] <= stop } else { fb.h[j] >= stop };
                    if hit { xj = j; xp = if up { fb.o[j].min(stop) } else { fb.o[j].max(stop) }; why = "stop at the first bar"; break; }
                    if (up && fb.c[j] < ef[j]) || (!up && fb.c[j] > ef[j]) { xj = j; xp = fb.c[j]; why = "7-period average violated"; break; }
                }
                out.push(fb.emit(crate::intraday::day_trade(d, fb.day[s], entry, fb.day[s], xp, why, "close", false), sig, true, xj, why != "stop at the first bar"));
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
    fn params_and_ema() {
        let d: Vec<f64> = params(ID).unwrap().iter().map(|p| p.def).collect();
        assert_eq!(d, vec![3., 7., 17.]);
        assert!(params("x").is_none());
        let e = ema(&[10., 12., 11.], 3.);
        assert!((e[1] - 11.0).abs() < 1e-12 && (e[2] - 11.0).abs() < 1e-12);
    }
}
