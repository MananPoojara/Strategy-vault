//! Edgar E. Peters, "Chaos and Order in the Capital Markets" (Wiley 1991; book id `peters`, catalogue row D001283), Chapter 14 "Two New Approaches", Vaga's Implementation
//! (printed p.198-199, PDF p.106): Vaga's sentiment signals from NYSE advancing/declining issue ratio extremes: "a buy signal as two or more 1:9 downside extremes followed by a 9:1
//! upside reversal. ... A sell signal would be three or more 1:9 downside extremes. ... Each signal lasts for six months unless a contrary signal arrives sooner." Lane K6 (16 Dec 2026).
//! Reference authors/conv-1214/K6/peters_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "peters";
const ID: &str = "peters_vaga_breadth";
pub const SERIES: &[&str] = &["NYSE_ADV", "NYSE_DECL"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] Peters reports Vaga's rule and its event result (the S&P 500 averaged +23.6 percent in the six months after a buy signal and -21.87 percent after a sell signal, January 1962 to December 1983; Vaga's switching scheme 17.67 percent a year against buy and hold 16.0 percent, April 1983 to October 1989, which also uses a Fed-policy parameter h that is not held), so nothing is reproduced (R4 #368). Run on the US indices (SPX, DJI) with the NYSE advancing and declining issues held from 1965 to February 2020. A downside extreme is a day with advancing issues at most 1/9 of declining issues, an upside reversal a day with advancing at least 9 times declining. (1) The book names two ratios (up/down volume and advancing/declining issues); NYSE volume is not held, so only the issues ratio is used. (2) The extremes that count are those within the previous 63 sessions of the signal day (the window and 'followed by' are not printed); a buy needs two or more of them before a 9:1 day and clears them, a sell fires on the day the third extreme falls inside the window. (3) The signal is read on the day's breadth, published after the close, so the position changes at the close of the NEXT bar (R4 #374). (4) A signal holds for six calendar months from its day and ends at the first close on or after that date, or at once on a contrary signal; a repeat signal restarts the six months; a sell signal means cash (the book's stock/cash scheme), short = 1 is the labelled option that sells short for the six months.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Vaga NYSE breadth signals (Peters): buy after two 1:9 downside extremes and a 9:1 reversal, cash after three 1:9 extremes, each signal six months", group: "Chaos and Order in the Capital Markets · Chapter 14", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|\"Vaga uses sentiment signals based on up/down volume and advancing/declining issue ratio extremes for the New York Stock Exchange\" (p.198); the issues ratio only is used (NYSE volume not held)",
            "E|\"He defines a buy signal as two or more 1:9 downside extremes followed by a 9:1 upside reversal\" (p.198)",
            "X|\"A sell signal would be three or more 1:9 downside extremes ... Each signal lasts for six months unless a contrary signal arrives sooner\" (p.199)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("peters_vaga", "Vaga breadth extremes", "1:9 downside extremes, 9:1 reversal, six months")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("window", "Sessions in which the downside extremes count (not printed)", 63., 10., 252., 1.), p("months", "Calendar months a signal lasts (printed 6)", 6., 1., 12., 1.), p("short", "0 = sell signal means cash; 1 = sell short for the signal period", 0., 0., 1., 1.)])
}

fn add_months(date: &str, m: u32) -> String {
    let (y, mo, d) = (date[0..4].parse::<u32>().unwrap_or(1900), date[5..7].parse::<u32>().unwrap_or(1), &date[8..10]);
    let t = mo - 1 + m;
    format!("{:04}-{:02}-{}", y + t / 12, t % 12 + 1, d)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (Some(adv), Some(dec)) = (x.series("NYSE_ADV"), x.series("NYSE_DECL")) else { return Some(vec![]) };
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (win, months, short) = (g("window", 63.).round().max(2.) as usize, g("months", 6.).round().max(1.) as u32, g("short", 0.) >= 0.5);
    let n = x.r.len();
    let mut tgt = vec![0i8; n];
    let mut cur: i8 = 0;
    let mut expiry: Option<String> = None;
    let mut pending: Option<(i8, String)> = None; // a signal read on the previous bar, acted on at this bar's close
    let mut ext: Vec<usize> = Vec::new();
    for t in 0..=to {
        if let Some((pos, e)) = pending.take() { cur = pos; expiry = Some(e); }
        if cur != 0 && expiry.as_ref().is_some_and(|e| x.r[t].date.as_str() >= e.as_str()) { cur = 0; expiry = None; }
        tgt[t] = cur;
        let (a, d) = (adv[t], dec[t]);
        if !(a.is_finite() && d.is_finite() && a > 0. && d > 0.) { continue; }
        if a * 9. <= d {
            ext.push(t);
            if ext.iter().filter(|&&e| e + win > t).count() >= 3 { pending = Some((if short { -1 } else { 0 }, add_months(&x.r[t].date, months))); }
        } else if a >= 9. * d && ext.iter().filter(|&&e| e + win > t).count() >= 2 {
            pending = Some((1, add_months(&x.r[t].date, months)));
            ext.clear();
        }
    }
    Some(target_trades(x, &tgt, from, to, false, "signal ended"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_extremes_then_a_reversal_buys_for_six_months() {
        let r = super::super::sctraub::tests::bars(400);
        let mut x = Ctx::new(&r, &r, &[]);
        let n = r.len();
        let (mut adv, mut dec) = (vec![1000.; n], vec![1000.; n]);
        for &i in &[100usize, 103] { adv[i] = 100.; dec[i] = 1900.; } // two 1:9 downside extremes (adv x 9 <= dec)
        adv[110] = 1900.; dec[110] = 100.; // 9:1 upside reversal
        x.extra.insert("NYSE_ADV".into(), adv); x.extra.insert("NYSE_DECL".into(), dec);
        let t = run(ID, &x, 0, n - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert_eq!(t[0].legs[0].i, 111); // the close after the signal day
        let (sig, ex) = (&r[110].date, &r[t[0].exit_i].date);
        assert!(*ex >= add_months(sig, 6) && r[t[0].exit_i - 1].date < add_months(sig, 6), "{sig} {ex}");
    }
}
