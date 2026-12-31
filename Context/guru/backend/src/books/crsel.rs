//! Connors Research, "The ConnorsRSI Selective Strategy for ETFs and Stocks" (Strategy Guidebook, 2014). Book id `crsel`. Source: research share
//! "Connors Research - Introduction to AmiBroker Programming/BOO-CRES-D.pdf" (text via booktext.py, D013515), Section 2 Strategy Rules (book p.8-13).
//! Setup: liquidity (ETF: 21-day average volume at least 125,000 and lowest 21-day volume at least 50,000; stock: 21-day average volume at least
//! 250,000 or 1,000,000 and close at least $5), average ConnorsRSI(3,2,100) over N days below X, (rule 4) today's ConnorsRSI the lowest of the N
//! days, (rule 5) close above MA(200). Entry: buy at the close of the Setup day (rule 6) or a limit Y% below the Setup close next day (rule 7).
//! Exit at the close when ConnorsRSI is above 50 (8a) or 70 (8b). Worked examples: ETF MLPN (N=3, X=15, buy at the close, exit above 50),
//! stock MTW (N=2, X=15, no rule 4, rule 5 yes, limit 6% below, exit above 70).
use crate::books::lg3k::tr;
use crate::books::tsoma::crsi;
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "crsel";
pub const ETF: &str = "crsel_etf";
pub const STOCK: &str = "crsel_stock";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Section 2 strategy rules", session: 0, dir: "Long", status: Status::Live, needs_volume: true,
        needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(ETF, "ConnorsRSI Selective for ETFs: oversold average ConnorsRSI in an uptrend", &[
            "F|\"The ETF's average daily volume over the past 21 trading days must be at least 125,000 shares. The lowest daily volume over the past 21 trading days must be at least 50,000 shares\" (p.8)",
            "E|\"The average value of ConnorsRSI (3,2,100) over N days is less than X ... the value of ConnorsRSI on the day the Setup is completed is the lowest value of ConnorsRSI in N days ... the ETF closes above its 200-day moving average\"; \"Buying at the close on the day all Setup conditions are initially met\" (p.8)",
            "X|\"The ETF closes with a ConnorsRSI value greater than 50\" (8a) or greater than 70 (8b), closed at the close of the signal day (p.8)"],
            "Book: parameter grids on ETFs 2005-2013 are printed as portfolio tables, so one ETF is not compared; the worked example is MLPN, Setup 24 Jun 2013 (ConnorsRSI 5.06, close 27.97, exit above 50 at 28.64, +2.7%), a ticker that is not held. Defaults are that example: N 3, X 15, rules 4 and 5 on, buy at the close, exit above 50. Declared choices (3): (1) ConnorsRSI is Connors' own (RSI(3) of the close, RSI(2) of the up/down streak, percent rank of the 1-day return over the previous 100 days), Wilder RSI; (2) the average ConnorsRSI over N days includes the Setup day; (3) one position at a time: a close entry is exited from the next day, a limit entry is tested for the exit on its own entry day, and no new entry is taken on the bar of an exit"),
        d(STOCK, "ConnorsRSI Selective for stocks: oversold average ConnorsRSI in an uptrend", &[
            "F|\"The stock's average daily volume over the past 21 trading days must be at least 250,000 shares or 1,000,000 shares ... The closing price of the stock must be at least $5 per share\" (p.11)",
            "E|\"The average value of ConnorsRSI (3,2,100) over N days is less than X ... lowest value in N days (optional) ... closes above its 200-day moving average (optional)\"; entry at the close of the Setup day (rule 6) or \"a limit order to buy at a price Y% below yesterday's close\" (rule 7, p.11)",
            "X|\"closes with a ConnorsRSI value greater than 50\" or \"greater than 70\", closed at the close of the day the signal triggers (p.11-12)"],
            "Book: parameter grids on stocks 2005-2013 are printed as portfolio tables, so one stock is not compared; the worked example is MTW, Setup 4 Apr 2013 (N 2, X 15, no rule 4, rule 5 yes, limit 6% below the close, exit above 70, +9.2%). Defaults are that example. Declared choices (4): (1) the 21-day volume floor is the 250,000-share version (the 1,000,000 version is a parameter); (2) ConnorsRSI is Connors' own, Wilder RSI; (3) the average ConnorsRSI over N days includes the Setup day; (4) one position at a time, a limit fill is at the limit or the lower open, the exit is tested from the entry day's own close and no new entry is taken on the bar of an exit"),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    matches!(id, ETF | STOCK).then_some(("crsel_selective", "ConnorsRSI Selective (Connors Research)", "Average ConnorsRSI oversold in an uptrend"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        ETF => Some(vec![p("n", "Days averaged (N)", 3., 2., 3., 1.), p("x", "Average ConnorsRSI below (X)", 15., 5., 20., 5.), p("r4", "Rule 4: lowest of N days (1 = on)", 1., 0., 1., 1.),
            p("r5", "Rule 5: close above MA(200) (1 = on)", 1., 0., 1., 1.), p("y", "Limit below the close, % (Y; 0 = buy at the close)", 0., 0., 4., 1.), p("exit", "Exit ConnorsRSI above", 50., 50., 70., 20.)]),
        STOCK => Some(vec![p("n", "Days averaged (N)", 2., 2., 3., 1.), p("x", "Average ConnorsRSI below (X)", 15., 5., 20., 5.), p("r4", "Rule 4: lowest of N days (1 = on)", 0., 0., 1., 1.),
            p("r5", "Rule 5: close above MA(200) (1 = on)", 1., 0., 1., 1.), p("y", "Limit below the close, % (Y; 0 = buy at the close)", 6., 0., 6., 1.), p("exit", "Exit ConnorsRSI above", 70., 50., 70., 20.),
            p("vmin", "21-day average volume at least", 250000., 250000., 1000000., 750000.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !matches!(id, ETF | STOCK) || from > to || to >= x.c.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).map(|d| d.def).unwrap_or(0.));
    let (n, xv, r4, r5, y, ex) = (g("n").round().max(1.) as usize, g("x"), g("r4") >= 0.5, g("r5") >= 0.5, g("y") / 100., g("exit"));
    let c = &x.c;
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let v21 = sma(&vol, 21);
    let vmin21: Vec<f64> = (0..c.len()).map(|i| if i < 20 { f64::NAN } else { vol[i - 20..=i].iter().cloned().fold(f64::INFINITY, f64::min) }).collect();
    let ma200 = sma(c, 200);
    let cr = crsi(c);
    let setup = |i: usize| -> bool {
        if i + 1 < n || !cr[i].is_finite() { return false; }
        let liq = if id == ETF { v21[i] >= 125_000. && vmin21[i] >= 50_000. } else { v21[i] >= g("vmin") && x.printed(i, c[i]) >= 5. };
        let w = &cr[i + 1 - n..=i];
        if !w.iter().all(|v| v.is_finite()) { return false; }
        let avg = w.iter().sum::<f64>() / n as f64;
        liq && avg < xv && (!r4 || w.iter().all(|&v| cr[i] <= v)) && (!r5 || c[i] > ma200[i])
    };
    let mut out = vec![];
    let mut pos: Option<(usize, f64)> = None;
    for i in from..=to {
        if let Some((ei, epx)) = pos {
            if cr[i] > ex { out.push(tr(1., ei, epx, i, c[i], "ConnorsRSI exit", if y > 0. { "limit" } else { "close" }, false)); pos = None; if y > 0. { continue; } } else { continue; }
        }
        if y <= 0. {
            if setup(i) { pos = Some((i, c[i])); }
        } else if i > from && setup(i - 1) {
            let lim = c[i - 1] * (1. - y);
            if x.l[i] <= lim {
                pos = Some((i, x.o[i].min(lim)));
                if cr[i] > ex { out.push(tr(1., i, x.o[i].min(lim), i, c[i], "ConnorsRSI exit", "limit", false)); pos = None; }
            }
        }
    }
    if let Some((ei, epx)) = pos { out.push(tr(1., ei, epx, to, c[to], "open", if y > 0. { "limit" } else { "close" }, true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults_follow_the_worked_examples() {
        assert_eq!(params(ETF).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![3., 15., 1., 1., 0., 50.]);
        assert_eq!(params(STOCK).unwrap().iter().map(|p| p.def).take(6).collect::<Vec<_>>(), vec![2., 15., 0., 1., 6., 70.]);
    }
}
