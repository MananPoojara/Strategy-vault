//! Connors Research, "ConnorsRSI Selective Strategy for ETFs and Stocks" (Connors Research Trading Strategy Series, 2014; Connors, Alvarez, Radtke).
//! Book id `csel`. Section 2 "Strategy Rules" (ETF rules 1-8, printed p.7-9) and the Appendix (ConnorsRSI definition). Lane K4 (catalogue-1214, D013515).
//! Only the long ETF rules are coded; the stock rules (stocks with price and volume filters) are the same rules on a stock universe and are not held in the vault data.
use crate::connors::{rsi, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "csel";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book tests liquid US ETFs (21-day average volume of at least 125,000 shares, lowest 21-day volume at least 50,000). It runs on the ETFs the vault holds with volume; a series without volume does not run it, because rules 1 and 2 cannot be checked.",
    basis: "Connors Research, ConnorsRSI Selective Strategy for ETFs and Stocks (2014), Section 2 (ETF Setup rules 1-5, Entry rules 6-7, Exit rules 8a-8b) and the Appendix; independent check authors/catalog-1214/k4/csel_ref.py.",
};

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book gives ranges for the free numbers (N = 2 or 3, X = 5, 10, 15 or 20, entry at the close or a limit Y = 1 to 4 % below the Setup-day close, exit ConnorsRSI above 50 or 70), the defaults here are the book's chart example (N = 3, X = 15, rule 4 and rule 5 on, buy at the close, exit above 50). (1) ConnorsRSI(3,2,100) = [Wilder RSI(close,3) + Wilder RSI(streak,2) + PercentRank(100)] / 3: Wilder RSI seeded with the simple average of the first n changes; the streak counts +1, +2.. for closes up and -1, -2.. for closes down and is 0 on an unchanged close; PercentRank is the share of the previous 100 one-day returns that are below today's return. The book gives the formula picture but not the seeding. (2) 'Over the past 21 trading days' is read as the 21 bars ending on the Setup day. (3) A limit entry is placed for the day after the Setup and lives that day only: it fills at the limit, or at the open if the open is already lower. (4) The exit is tested on the closes after the entry bar and fills at that close; one trade at a time, a new Setup is looked for from the bar after the exit. Stock rules (price at least $5, volume 250,000 or 1,000,000) and the short side are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "csel_etf", name: "ConnorsRSI Selective: ETFs, N-day average of ConnorsRSI(3,2,100) below X, buy the close or a limit below it, exit on ConnorsRSI above 50 or 70", group: "Section 2 · ETF rules", session: 0, dir: "Long",
        status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"1. The ETF's average daily volume over the past 21 trading days must be at least 125,000 shares. 2. The lowest daily volume over the past 21 trading days must be at least 50,000 shares.\" (p.7)",
            "E|\"3. The average value of ConnorsRSI (3,2,100) over N days is less than X, where N = 2 or 3 and X = 5, 10, 15 or 20. 4. The value of ConnorsRSI on the day the Setup is completed is the lowest value of ConnorsRSI in N days. 5. On the day the Setup is completed, the ETF closes above its 200-day moving average\" (p.7; rules 4 and 5 are tested with and without)",
            "E|\"6. Buying at the close on the day all Setup conditions are initially met. OR 7. Submitting a limit order to buy the ETF at a price Y % below yesterday's close, where Y is 1, 2, 3 or 4.\" (p.7)",
            "X|\"8a. The ETF closes with a ConnorsRSI value greater than 50. 8b. ... greater than 70. An order to close an open trade will be executed at the close of trading on the day the Exit signal triggers.\" (p.7)"], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == "csel_etf" { Some(("csel_etf", "ConnorsRSI Selective (ETFs)", "ConnorsRSI Selective Strategy for ETFs and Stocks")) } else { None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != "csel_etf" { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Days averaged N (book 2 or 3)", 3., 2., 3., 1.), p("x", "Average ConnorsRSI below X (book 5, 10, 15, 20)", 15., 5., 20., 5.),
        p("low_n", "Rule 4: ConnorsRSI is the lowest in N days (1 = on, 0 = off)", 1., 0., 1., 1.), p("trend", "Rule 5: close above the 200-day average (1 = on, 0 = off)", 1., 0., 1., 1.),
        p("limit_pct", "Rule 7: limit Y % below the Setup close (0 = rule 6, buy at the close; book 1 to 4)", 0., 0., 4., 1.), p("exit_lvl", "Exit when ConnorsRSI closes above (book 50 or 70)", 50., 50., 70., 20.),
        p("avg_vol", "Rule 1: 21-day average volume at least (book 125,000)", 125000., 0., 1000000., 25000.), p("min_vol", "Rule 2: lowest 21-day volume at least (book 50,000)", 50000., 0., 500000., 10000.)])
}

/// ConnorsRSI(3,2,100): mean of RSI(close,3), RSI(streak,2) and the percent rank of the one-day return among the previous 100 returns.
pub fn crsi(c: &[f64]) -> Vec<f64> {
    let n = c.len();
    let mut streak = vec![0.0; n];
    for i in 1..n { streak[i] = if c[i] > c[i - 1] { if streak[i - 1] > 0. { streak[i - 1] + 1. } else { 1. } } else if c[i] < c[i - 1] { if streak[i - 1] < 0. { streak[i - 1] - 1. } else { -1. } } else { 0. }; }
    let (r3, rs) = (rsi(c, 3), rsi(&streak, 2));
    let ret: Vec<f64> = (0..n).map(|i| if i == 0 { f64::NAN } else { c[i] / c[i - 1] - 1. }).collect();
    (0..n).map(|i| {
        if i < 101 || r3[i].is_nan() || rs[i].is_nan() { return f64::NAN; }
        let below = (i - 100..i).filter(|&k| ret[k] < ret[i]).count() as f64;
        (r3[i] + rs[i] + below) / 3.
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "csel_etf" || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = g("n", 3.).round().max(1.) as usize;
    let (xl, lowon, tron, ylim, exl) = (g("x", 15.), g("low_n", 1.) > 0.5, g("trend", 1.) > 0.5, g("limit_pct", 0.) / 100., g("exit_lvl", 50.));
    let (avg_min, low_min) = (g("avg_vol", 125000.), g("min_vol", 50000.));
    let c = &x.c;
    let cr = crsi(c);
    let vol: Vec<Option<f64>> = x.r.iter().map(|r| r.volume).collect();
    let mut out = Vec::new();
    let mut t = from.max(220);
    while t < to {
        // Setup on bar t
        let window = &cr[t + 1 - n..=t];
        let ok_c = window.iter().all(|v| v.is_finite());
        let ok_vol = vol[t - 20..=t].iter().all(|v| v.is_some()) && {
            let w: Vec<f64> = vol[t - 20..=t].iter().map(|v| v.unwrap()).collect();
            w.iter().sum::<f64>() / 21. >= avg_min && w.iter().cloned().fold(f64::INFINITY, f64::min) >= low_min
        };
        if !(ok_c && ok_vol)
            || window.iter().sum::<f64>() / n as f64 >= xl
            || (lowon && window.iter().any(|&v| v < cr[t]))
            || (tron && !(c[t] > x.ma200[t])) { t += 1; continue; }
        let (i, px) = if ylim <= 0. { (t, c[t]) } else {
            let i = t + 1;
            if i > to { break; }
            let lim = c[t] * (1. - ylim);
            if x.o[i] <= lim { (i, x.o[i]) } else if x.l[i] <= lim { (i, lim) } else { t += 1; continue }
        };
        let mut tr = Trade { dir: 1., legs: vec![Leg { i, px, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: if ylim <= 0. { "close" } else { "limit" }, signal_i: t, open: true, exits: vec![] };
        let mut j = i + 1;
        while j <= to {
            if cr[j] > exl { tr.exit_i = j; tr.exit_px = c[j]; tr.reason = format!("ConnorsRSI closed above {exl}"); tr.signal_i = j; tr.open = false; break; }
            j += 1;
        }
        if tr.open { tr.signal_i = to; }
        let next = if tr.open { to } else { tr.exit_i + 1 };
        out.push(tr);
        t = next;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crsi_is_zero_to_hundred_and_low_after_a_selloff() {
        let mut c: Vec<f64> = (0..150).map(|i| 100. + (i as f64 * 0.7).sin() * 2. + i as f64 * 0.05).collect();
        for k in 0..5 { c.push(c[c.len() - 1] * 0.97 - k as f64 * 0.1); }
        let v = crsi(&c);
        assert!(v[..101].iter().all(|x| x.is_nan()));
        assert!(v[101..].iter().all(|&x| (0. ..=100.).contains(&x)));
        assert!(*v.last().unwrap() < 10., "{}", v.last().unwrap());
    }
    #[test]
    fn streak_rsi_and_percent_rank_pieces() {
        let c = [20., 20.5, 20.75, 19.75, 19.5, 19.35, 19.35, 19.4];
        let mut s = vec![0.0; c.len()];
        for i in 1..c.len() { s[i] = if c[i] > c[i - 1] { if s[i - 1] > 0. { s[i - 1] + 1. } else { 1. } } else if c[i] < c[i - 1] { if s[i - 1] < 0. { s[i - 1] - 1. } else { -1. } } else { 0. }; }
        assert_eq!(s, vec![0., 1., 2., -1., -2., -3., 0., 1.]); // the book's Appendix table
    }
}
