//! Vladimir Daragan, 'How to Win the Stock Market Game: Developing Short-Term Stock Trading Strategies' (2004; research share #Trash/Heet/Trading Books 1/Vladimir Daragan - How to Win the Stock Market Game.../),
//! chapter 'Stop strategies' (printed pp.40-47): the 16-day deviation (D) and trend (T) parameters pick oversold and overbought stocks; hold 3-5 days.
//! Book id `dwsmg`. Lane K1 (catalogue-1214, D012409). Independent reference authors/conv-1123/K1/cat1214/dwsmg_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "dwsmg";
const ID: &str = "dwsmg_dev16";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339)] The book prints (pp.40-45): fit a line A + B*i through the last N = 16 daily closes (i = 1..N); T = B / (A + B*N) * 100 (the trend, percent per day); sigma^2 = <(Pi - A - B*i)^2>; D = (P_N - A - B*N) / sigma; oversold stocks are T < -0.5581 and D < -1.185 and overbought stocks T > 0.5581 and D > 1.185 (the standard deviations of the 16-day T and D distributions in the author's sample); 'If a trader buys oversold stocks or sells short overbought stocks he should not hold these stocks for a long time. It is better to close position in three to five days'; the average returns are measured from the close on the day of the analysis CLO to the close N days later, and 'the best returns are obtained when a trader uses stops located very far away or trades stocks without any stops'. Choices: (1) hold 4 days (the book's four-day holding figure inside its 3-5 day range), exit at the close of the fourth day after the entry; (2) no stop (the book: any stop lowers the average return); (3) one position at a time: a signal on a day inside the position or on its exit day is skipped, the next one is taken from the day after the exit. Entry at the close of the analysis day is printed (return measured from CLO). Not applied: the book's other ideas (portfolio and diversification maths, stop strategies for inexperienced traders, position sizing). Thresholds are the book's sample values for the 16-day window and are not re-estimated. UNVERIFIED: the book prints average-return curves only, no trade list.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Oversold / overbought by the 16-day deviation (D) and trend (T) parameters, hold four days", group: "Daragan · How to Win the Stock Market Game", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|16-day linear fit of the closes: T = B/(A+B*N)*100, D = (P_N - A - B*N)/sigma (pp.40-43)",
            "E|Buy the stock at the close when T < -0.5581 and D < -1.185 (oversold); sell short at the close when T > 0.5581 and D > 1.185 (overbought) (p.43)",
            "X|\"close position in three to five days\" (p.44): the close of the fourth day, no stop (pp.45-46)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dwsmg_dev16", "Daragan D/T oversold", "regression deviation and trend")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Fit window, days (printed 16)", 16., 5., 60., 1.), p("t", "Trend threshold, % per day (printed 0.5581)", 0.5581, 0.1, 2., 0.05), p("d", "Deviation threshold, sigma (printed 1.185)", 1.185, 0.5, 3., 0.05), p("hold", "Holding days (printed 3-5; 4)", 4., 1., 10., 1.)])
}

/// (T, D) of the last n closes ending at t.
fn td(c: &[f64], t: usize, n: usize) -> Option<(f64, f64)> {
    let w = &c[t + 1 - n..=t];
    let nf = n as f64;
    let (sx, sy) = ((1..=n).map(|i| i as f64).sum::<f64>(), w.iter().sum::<f64>());
    let sxx = (1..=n).map(|i| (i * i) as f64).sum::<f64>();
    let sxy = w.iter().enumerate().map(|(k, &y)| (k + 1) as f64 * y).sum::<f64>();
    let b = (nf * sxy - sx * sy) / (nf * sxx - sx * sx);
    let a = (sy - b * sx) / nf;
    let fit = a + b * nf;
    let var = w.iter().enumerate().map(|(k, &y)| (y - a - b * (k + 1) as f64).powi(2)).sum::<f64>() / nf;
    if !(var > 0.) || !(fit > 0.) { return None; }
    Some((b / fit * 100., (c[t] - fit) / var.sqrt()))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, tt, dd, hold) = (g("n", 16.).round() as usize, g("t", 0.5581), g("d", 1.185), g("hold", 4.).round() as usize);
    if n < 3 || hold < 1 { return None; }
    let c = &x.c;
    let mut out = Vec::new();
    let mut t = from.max(n - 1);
    while t <= to {
        if let Some((tr, d)) = td(c, t, n) {
            let dir = if tr < -tt && d < -dd { 1. } else if tr > tt && d > dd { -1. } else { 0. };
            if dir != 0. {
                if t + hold <= to { out.push(mk(dir, t, c[t], "close", t + hold, c[t + hold], "held days", false, t)); t += hold + 1; continue; }
                out.push(mk(dir, t, c[t], "close", to, c[to], "open", true, t)); break;
            }
        }
        t += 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_falling_line_with_a_last_day_drop_is_oversold() {
        let mut c: Vec<f64> = (0..16).map(|i| 100. - i as f64 * 0.8 + if i % 2 == 0 { 0.3 } else { -0.3 }).collect();
        c[15] -= 3.;
        let (t, d) = td(&c, 15, 16).unwrap();
        assert!(t < -0.5581 && d < -1.185, "{t} {d}");
    }
}
