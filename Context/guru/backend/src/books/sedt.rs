//! Deel, "The Strategic Electronic Day Trader" (McGraw-Hill; research share copy D012581), the "open trend run" of pdf 49 (book p.87) with the book's own 7- and 17-period EMA rules of pdf 81-82 (book p.150-152).
//! "An open trend run is best described as a stock that has massive upward or downward momentum from the opening of the day ... Identifying an open trend run begins with the first five-minute bar ... (bar A). From the open, you have higher highs and higher lows. The lows stay above a 7- and a 17-period exponential moving average. You enter open trend runs early in the trend, using the low of the first opening bar as your exit point" (pdf 49); "There is simply no reason to abandon this trade unless it penetrates the seven-period exponential moving average. Use the violation of the moving average as a sell signal" (pdf 82); "If you are a day trader, by definition you must be in a cash position at the end of the day" (pdf 24).
//! Book id `sedt`. Lane K5 (16 Dec 2026): 5-minute NIFTY 50 / NIFTYBANK futures bars (helper books::k4x) as a labelled R4 #340 adaptation of single-stock intraday trading. Independent reference authors/conv-1214/k5/sedt/sedt_ref.py.
use super::k4x::fut_bars;
use super::as51ts::rsi;
use super::atm03::{day_num, weekday};
use super::lc3::{ema as ema_sma, Pos};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sedt";
pub const ID: &str = "sedt_open_trend_run";

const NOTE: &str = "[Declared adaptation, R4 #340 (single-stock intraday rule run on index futures minute bars); unverified; EMAs, ATR, prior highs and daily closes are read from the unadjusted FUT1 series across contract rolls, labelled (NIFTY contexts); SPY runs on its own 1-minute series as 5-minute bars from the 09:30 ET open, no volume used; the SPX cash-index minutes are a comparison only, R4 #476] Open trend run on 5-minute session bars. Long: the first bar of the day is bar A; a bar after it makes a higher high and a higher low than the bar before it, and every bar's low from the open stays above both the 7- and the 17-period exponential average of the 5-minute close; short is the mirror (lower lows, lower highs, highs below both averages). The stop is the low of the first opening bar (the high for a short). The book's exit is the violation of the 7-period average (pdf 82), and a day trader ends the day in cash (pdf 24). 4 unstated choices (R4 #339), each a labelled reading: (1) 'early in the trend' is the close of the third bar (15 minutes after the open, after the book's wait of at least 10 minutes, pdf 76) with the second and third bars each making a higher high and a higher low (lower, for a short); (2) the exit is a 5-minute close beyond the 7-period average (below it for a long), the support-line break of 1/8 to 1/4 point being drawn by eye; (3) the fill is the close of the signal bar and the exit the close of the exit bar, a stop that is touched fills at the stop price or at the open when the bar opens through it; (4) the averages run continuously over the bars of all sessions (alpha = 2/(n+1), seeded with the first close). At most one run a day; the book gives no result for this rule (worked Intel, Motorola, Micron and Gillette trades only).";

pub const BRK: &str = "sedt_ema12_breakout";
pub const EMA_SHORT: &str = "sedt_ema3_12_short";
pub const RSI_SHORT: &str = "sedt_rsi75_short";

fn daily(id: &'static str, name: &'static str, dir: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "The Strategic Electronic Day Trader · daily microtrend", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![daily(BRK, "Microtrend breakout: close above the 12-day EMA near the day's high, out on day 4 if weak, else day 5", "Long",
            &["E|\"A breakout above a 12-day exponential moving average with the close toward the high of the day is usually enough to drive the stock for three days or more\" (pdf 50)",
              "X|\"The fourth day is critical ... If the fourth day looks like it will close lower, then you will sell ... If day 5 is a Friday, you should probably sell or place a stop at the low of day 4\" (pdf 50)"],
            "[4 unstated choices; unverified] 'Toward the high' = the top third of the day's range; bought at that close (day 1); day 4 'looks lower' = its close under day 3's, out at that close; otherwise out at day 5's close (on a Friday the day-4 low also rests as a stop). The book trades US stocks."),
        daily(EMA_SHORT, "Short below the 3-day and 12-day EMAs, cover on the 12/3 cross or a close above the 12", "Short",
            &["E|\"At the end of July 27, a top forms, and the next day price closes below the intersection of the 3- and 12-day EMAs\" (pdf 70, worked example)",
              "X|\"First, cover your short position when the 12-day EMA crosses under the 3-day EMA. Second, cover your position when the close is above the 12-day EMA\" (pdf 69-70)"],
            "[3 unstated choices; unverified] The entry is taken from the worked example: the first close below both averages. The book shorts a 'topping' stock and does not define it, so no top is required here. Fills at the close. The book trades US stocks."),
        daily(RSI_SHORT, "Overbought short: 14-day RSI reaches 75, cover at the 12-day EMA", "Short",
            &["E|\"when an RSI (14-day) has a reading of 75, the stock has a high probability of trending downward to the 12- or 50-day exponential moving average\" (pdf 65)",
              "X|\"it will fall to the 12-day EMA or the first support level ... it is at this point that you might want to cover your short position\" (pdf 66-67)"],
            "[2 unstated choices; unverified] Sold at the close of the first day the RSI reaches 75 (the book reads the level per stock, pdf 68); covered at the first close at or under the EMA. No stop is printed, so a loss is not limited. Parabolic run and MACD point are read by eye and left out. The book trades US stocks."),
        StrategyDef { id: ID, name: "Open trend run: higher highs and higher lows from the open above the 7 and 17 EMA, stop at the first bar's low, out on a 7 EMA violation (5-minute NIFTY / BANKNIFTY futures)", group: "The Strategic Electronic Day Trader · open trend run", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|\"Identifying an open trend run begins with the first five-minute bar ... (bar A). From the open, you have higher highs and higher lows. The lows stay above a 7- and a 17-period exponential moving average. You enter open trend runs early in the trend\" (pdf 49)",
            "X|\"using the low of the first opening bar as your exit point\" (pdf 49); \"There is simply no reason to abandon this trade unless it penetrates the seven-period exponential moving average. Use the violation of the moving average as a sell signal\" (pdf 82); cash at the end of the day (pdf 24)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ID => Some((ID, "Deel open trend run", "5-minute NIFTY / BANKNIFTY futures")), BRK => Some((BRK, "Deel microtrend", "12-day EMA breakout")),
        EMA_SHORT => Some((EMA_SHORT, "Deel microtrend", "3 and 12 EMA short")), RSI_SHORT => Some((RSI_SHORT, "Deel microtrend", "RSI 75 short")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id { BRK => return Some(vec![]), EMA_SHORT => return Some(vec![]),
        RSI_SHORT => return Some(vec![p("level", "RSI level (printed 75)", 75., 60., 90., 1.), p("ema", "Cover EMA (printed 12 or 50)", 12., 3., 100., 1.)]), _ => {} }
    (id == ID).then(|| vec![p("bars", "Bars from the open to the signal close (3 = 15 minutes)", 3., 3., 8., 1.), p("fast", "Fast EMA period (printed 7)", 7., 3., 30., 1.), p("slow", "Slow EMA period (printed 17)", 17., 5., 60., 1.)])
}
fn ema(c: &[f64], n: f64) -> Vec<f64> {
    let a = 2.0 / (n + 1.0);
    let mut o = Vec::with_capacity(c.len());
    for (i, &v) in c.iter().enumerate() { o.push(if i == 0 { v } else { a * v + (1.0 - a) * o[i - 1] }); }
    o
}
fn run_daily(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    use crate::connors::{dm_ge, dm_gt};
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let g = |k: &str| *p.get(k).unwrap_or(&params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let mut pos = Pos::new();
    if id == BRK {
        let e = ema_sma(c, 12);
        for i in from.max(1)..=to {
            if let Some(e1) = pos.entry_bar() {
                let day = i - e1 + 1;
                if day == 4 && dm_gt(c[i - 1], c[i], c[i]) { pos.exit(i, c[i], "day 4 closed lower"); }
                else if day == 5 {
                    let stop = l[i - 1];
                    if weekday(day_num(&x.r[i].date)) == 5 && dm_ge(stop, l[i], l[i]) { pos.exit(i, o[i].min(stop), "Friday stop at the day-4 low"); }
                    else { pos.exit(i, c[i], "day 5 close"); }
                }
                continue;
            }
            if dm_gt(c[i], e[i], c[i]) && e[i - 1].is_finite() && !dm_gt(c[i - 1], e[i - 1], c[i]) && h[i] > l[i] && dm_ge(c[i], h[i] - (h[i] - l[i]) / 3., c[i]) { pos.enter(1., i, c[i], "close"); }
        }
    } else if id == EMA_SHORT {
        let (a, b) = (ema_sma(c, 3), ema_sma(c, 12));
        let under = |i: usize| dm_gt(a[i], c[i], c[i]) && dm_gt(b[i], c[i], c[i]);
        for i in from.max(12)..=to {
            if pos.side() != 0. {
                if dm_gt(c[i], b[i], c[i]) { pos.exit(i, c[i], "close above the 12-day EMA"); }
                else if dm_gt(a[i], b[i], c[i]) && !dm_gt(a[i - 1], b[i - 1], c[i]) { pos.exit(i, c[i], "12-day EMA crossed under the 3-day"); }
                continue;
            }
            if under(i) && !under(i - 1) { pos.enter(-1., i, c[i], "close"); }
        }
    } else {
        let (r, e, level) = (rsi(c, 14), ema_sma(c, g("ema").round().max(1.) as usize), g("level"));
        for i in from.max(15)..=to {
            if pos.side() != 0. {
                if dm_ge(e[i], c[i], c[i]) { pos.exit(i, c[i], "close at the cover EMA"); }
                continue;
            }
            if r[i] >= level && r[i - 1] < level && e[i].is_finite() { pos.enter(-1., i, c[i], "close"); }
        }
    }
    pos.done(to, c[to])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if to >= x.c.len() || from > to { return None; }
    if id == BRK || id == EMA_SHORT || id == RSI_SHORT { return Some(run_daily(id, x, from, to, p)); }
    if id != ID { return None; }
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
