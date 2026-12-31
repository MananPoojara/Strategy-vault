//! Connors Research, "Short Selling Stocks with ConnorsRSI" (Strategy Guidebook). Book id `crssh`. Source: research share "Short Selling Collection"
//! zip (text via booktext.py, D080777), Section 3 Strategy Rules (book p.12-14). Setup: close above $5, 21-day average volume above 500,000,
//! ConnorsRSI(3,2,100) above X (75-95), HV(100) above 40, ADX(10) above 40, today's high the highest high of the past N (7, 10 or 13) days.
//! Entry next day: a limit order to short Y% (2-10) above yesterday's close; "Variable Limits" use 1.5 x Y when the Setup close is above MA(200).
//! Exit at the close: ConnorsRSI below 20 / 30 / 40 (8a-c), close below MA(5) (8d), or a close below the previous close (8e).
//! Worked examples: Zillow (Setup 14 Feb 2013) and OSIR (Setup 21 Jun 2012: X 90, N 10, Y 6 with variable limit 9%, exit 8b, +9.6%).
use crate::books::lg3k::tr;
use crate::books::tsoma::crsi;
use crate::connors::{dmi, sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "crssh";
pub const ID: &str = "crssh_short";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "ConnorsRSI short stock strategy: short an overbought N-day high on a limit above the close", group: "Section 3 strategy rules", session: 0, dir: "Short",
        status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, claim: None,
        rules: &[
            "F|\"The stock's price closes above $5 per share. The average volume over the past 21 trading days is greater than 500,000 shares. The stock closes with a ConnorsRSI(3,2,100) value greater than X (75, 80, 85, 90 or 95). HV(100) greater than 40. ADX(10) greater than 40\" (p.12)",
            "E|\"Today's High is the highest high in the past N days (7, 10 or 13)\"; \"If the previous day was a Setup, then we Enter a trade by submitting a limit order to short the stock at a price Y % above yesterday's close, where Y is 2, 4, 6, 8, or 10\" (p.12); variable limits: 1.5 times the limit when the Setup close is above MA(200) (p.13)",
            "X|\"The stock closes with a ConnorsRSI value less than 20 / 30 / 40 (8a-8c); the closing price is less than the 5-day moving average (8d); the closing price is lower than the previous day's close, the First Down Close (8e)\", all closed at the close of the signal day (p.12-13)"],
        notes: "Book: the parameter grid is printed as portfolio-level tables for a watchlist 2000-2012, so one stock is not compared; the worked trade is OSIR (Setup 21 Jun 2012, ConnorsRSI 93.15, HV(100) 76.22, ADX(10) 51.90, limit 9% above 11.59 = 12.63, exit at 11.42 on 27 Jun, +9.6%), a ticker that is not held. Defaults are that example: X 90, N 10, Y 6, exit 8b (ConnorsRSI below 30), variable limit on. Declared choices (5): (1) the 21-day volume floor and price floor are the printed 500,000 shares and $5 on the US stock's own prices; (2) HV(100) is the sample-stdev form x sqrt(252) and ADX(10) is Wilder's, as the engine computes them; (3) one position at a time, a short limit fills at the limit or the higher open, the exit is tested from the entry day's own close and no new entry is taken on the bar of an exit; (4) ConnorsRSI is Connors' own (RSI(3), RSI(2) of the streak, percent rank of the 1-day return over 100 days); (5) rule 6 counts a tie with an earlier high as the highest high (high >= each of the past N highs)" }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("crssh_short", "ConnorsRSI short stock strategy (Connors Research)", "Overbought N-day high shorted on a limit above the close"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("x", "ConnorsRSI above (X)", 90., 75., 95., 5.), p("n", "N-day high (N)", 10., 7., 13., 3.), p("y", "Limit above the close, % (Y)", 6., 2., 10., 2.),
        p("var", "Variable limit: 1.5 x Y above MA(200) (1 = on)", 1., 0., 1., 1.), p("exit", "Exit 1=CRSI<20 2=CRSI<30 3=CRSI<40 4=close<MA5 5=first down close", 2., 1., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from > to || to >= x.c.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (xv, n, y, var, ex) = (g("x"), g("n").round().max(1.) as usize, g("y") / 100., g("var") >= 0.5, g("exit").round() as i32);
    let c = &x.c;
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let (v21, ma200, ma5) = (sma(&vol, 21), sma(c, 200), sma(c, 5));
    let cr = crsi(c);
    let adx = dmi(x.r, 10).1;
    let setup = |i: usize| -> bool {
        if i + 1 < n || !cr[i].is_finite() || !adx[i].is_finite() { return false; }
        x.printed(i, c[i]) > 5. && v21[i] > 500_000. && cr[i] > xv && x.hv100[i] > 40. && adx[i] > 40. && (i + 1 - n..=i).all(|k| x.h[i] >= x.h[k])
    };
    let hit = |i: usize| -> bool { match ex { 1 => cr[i] < 20., 2 => cr[i] < 30., 3 => cr[i] < 40., 4 => c[i] < ma5[i], _ => c[i] < c[i - 1] } };
    let mut out = vec![];
    let mut pos: Option<(usize, f64)> = None;
    for i in from..=to {
        if let Some((ei, epx)) = pos {
            if hit(i) { out.push(tr(-1., ei, epx, i, c[i], "Exit", "limit", false)); pos = None; }
            continue;
        }
        if i > from && i >= 1 && setup(i - 1) {
            let yy = if var && c[i - 1] > ma200[i - 1] { y * 1.5 } else { y };
            let lim = c[i - 1] * (1. + yy);
            if x.h[i] >= lim {
                let epx = x.o[i].max(lim);
                if hit(i) { out.push(tr(-1., i, epx, i, c[i], "Exit", "limit", false)); } else { pos = Some((i, epx)); }
            }
        }
    }
    if let Some((ei, epx)) = pos { out.push(tr(-1., ei, epx, to, c[to], "open", "limit", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_follow_the_worked_example() {
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![90., 10., 6., 1., 2.]);
    }
}
