//! Connors Research, "Buy the Fear, Sell the Greed" (Connors Research, 2018; Laurence Connors). Book id `bfsg`. Lane K4 (catalogue-1214, D010790).
//! Chapter 2 RSI PowerZones (SPY), Chapter 3 CRASH (short stocks), Chapter 7 Trading New Highs, Chapter 9 Terror Gaps (ETFs). Chapters 4-6 (VXX) need the VXX
//! series, which the vault does not hold; Chapter 8 TPS is the 1-2-3-4 variant of the TPS cards already in the engine.
use crate::connors::{rsi, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "bfsg";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book tests SPY (PowerZones), every US stock that meets the price, volume and volatility rules (CRASH, New Highs) and every liquid ETF (Terror Gaps), 2006-2017. Each card runs on one instrument at a time from the vault data; the stock cards take the vault US stocks and the ETF cards the vault ETFs, a declared application of the book's universes.",
    basis: "Connors, Buy the Fear, Sell the Greed (2018), Ch.2, 3, 7 and 9 rule lists; independent check authors/catalog-1214/k4/bfsg_ref.py. The book's PowerZones counts (202 trades at 30/25, 147 at 25/20) are close to the vault SPY run but are not reproduced exactly (see the gate rows).",
};

pub const NOTE: &str = "[card-specific unstated choices per card: CRASH 2, New Highs 3, PowerZones 4, Terror Gaps 4, each listed in its gate row (R4 #339)] (1) Orders: a signal is read on a close; a stated limit order is placed for the next session, filled at the limit if the session trades through it, at the open if the open is already beyond it (a buy limit below the close or a short limit above it); an entry the session does not reach is skipped. PowerZones buys and adds on the close of the signal day; the engine caps exposure at one full unit, so a full PowerZones position (two book units) is shown as two halves of the allocation, the average price and every return per unit unchanged. (2) PowerZones: the second unit is added on a later close than the entry close while RSI(4) is below 25 (one addition only), and the exit is read on a later close than the entry close too; the 200-day filter is read on the entry close only. (3) CRASH, New Highs, Terror Gaps: the ConnorsRSI exit is first read on the close after the entry session. (4) Terror Gaps: 'gap lower' is an open below the previous close; the intraday sell-off is a buy limit X percent (book 1 or 2.5) below that open, filled at the limit; the ETF volume rule (20-day average over 250,000) is applied only where the vault series holds volume. The 52-week high of New Highs is the day's high above the highest high of the previous 252 sessions, any day in the last 20 sessions including the signal day.";

fn card(id: &'static str, name: &'static str, group: &'static str, dir: &'static str, vol: bool, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir, status: Status::Live, needs_volume: vol, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
}
const IDS: [&str; 4] = ["bfsg_powerzones", "bfsg_crash", "bfsg_newhighs", "bfsg_terror"];
pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        card("bfsg_powerzones", "RSI PowerZones: above the 200-day average, buy when RSI(4) closes under 30, double under 25, sell above 55", "Ch.2 · RSI PowerZones", "Long", false, &[
            "F|\"1. SPY is trading above its 200-day simple moving average.\"", "E|\"2. The 4-period RSI of SPY closes under 30 ... Buy SPY on the close. 3. Buy a second unit if the 4-period RSI closes below 25 at any time while the position is open.\"", "X|\"4. Sell when the 4-period RSI closes above 55.\""]),
        card("bfsg_crash", "CRASH: short a stock with ConnorsRSI of 90 or more and HV(100) of 100 or more, limit 3% higher, cover under ConnorsRSI 30", "Ch.3 · CRASH", "Short", true, &[
            "F|\"1. The stocks closing price must be greater than $5/share. 2. The stocks average day volume over the past 21 trading days must be at least 1,000,000 shares a day. 3. The stocks 100-day Historical Volatility must be at least 100%.\"", "E|\"4. The stock has a closing ConnorsRSI (CRSI) reading of 90 or greater. 5. Short the stock the next day on a limit order higher. We tested 3% higher and 5% higher.\"", "X|\"6. The exit is when the stock closes with a CRSI reading closing under 30 (also included are test results with closing CRSI readings under 20).\""]),
        card("bfsg_newhighs", "Trading New Highs: a 52-week high in the last 20 days, ConnorsRSI under 15, buy on a limit 7% below the close, sell above ConnorsRSI 70", "Ch.7 · Trading New Highs", "Long", true, &[
            "F|\"1. The stock should close above $5. 2. The 21-day volume moving average should be above 1 million shares a day. 3. The stock makes a 52-week high within the past 20 trading days. This is the high price of the day not the closing price.\"", "E|\"4. The ConnorsRSI reading is less than 15. 5. If all setup conditions are met, buy on a limit the next day at X% below todays close. We tested X being 7% and we also tested 10%.\"", "X|\"6. Exit the position on the close if the stocks ConnorsRSI reading closes above 70.\""]),
        card("bfsg_terror", "Terror Gaps: ETF closes with ConnorsRSI under 5, gaps lower and sells off 1% more intraday, buy there, sell above ConnorsRSI 70", "Ch.9 · Terror Gaps", "Long", true, &[
            "E|\"Rule 1. The ETF closes with a ConnorsRSI reading of less than 5. Rule 2. The ETF must gap lower. Rule 3. Were now looking for a further sell-off.\" (tested: a 1% pullback, and a sell-off of at least 2.5% below the lower gap)", "X|\"Rule 4. Exit when ConnorsRSI closes greater than 70.\""]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { IDS.contains(&id).then_some(("bfsg", "Connors: Buy the Fear, Sell the Greed", "Buy the Fear, Sell the Greed")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "bfsg_powerzones" => vec![p("buy", "Buy when RSI(4) closes under (book 30, tested 25)", 30., 10., 40., 5.), p("add", "Second unit when RSI(4) closes under (book 25, tested 20)", 25., 5., 35., 5.), p("exit", "Sell when RSI(4) closes above (book 55)", 55., 40., 80., 5.)],
        "bfsg_crash" => vec![p("limit", "Short on a limit X % above the close (book 3 or 5)", 3., 1., 10., 1.), p("exit", "Cover when ConnorsRSI closes under (book 30, tested 20)", 30., 10., 50., 5.), p("hv", "HV(100) at least (book 100, tested 80 and 60)", 100., 40., 150., 10.), p("crsi", "ConnorsRSI at least (book 90)", 90., 70., 99., 1.), p("min_price", "Close above $ (book 5)", 5., 0., 50., 1.), p("min_vol", "21-day average volume at least (book 1,000,000)", 1000000., 0., 5000000., 100000.)],
        "bfsg_newhighs" => vec![p("limit", "Buy on a limit X % below the close (book 7 or 10)", 7., 1., 15., 1.), p("crsi", "ConnorsRSI under (book 15)", 15., 5., 40., 5.), p("exit", "Sell when ConnorsRSI closes above (book 70)", 70., 50., 90., 5.), p("min_price", "Close above $ (book 5)", 5., 0., 50., 1.), p("min_vol", "21-day average volume above (book 1,000,000)", 1000000., 0., 5000000., 100000.), p("days", "52-week high within the last N days (book 20)", 20., 5., 60., 5.)],
        "bfsg_terror" => vec![p("pullback", "Intraday sell-off % below the gap open (book 1, tested 2.5)", 1., 0.5, 5., 0.5), p("crsi", "ConnorsRSI under (book 5)", 5., 1., 20., 1.), p("exit", "Sell when ConnorsRSI closes above (book 70)", 70., 50., 90., 5.), p("min_vol", "20-day average volume at least (book 250,000)", 250000., 0., 2000000., 50000.)],
        _ => return None,
    })
}

fn avg_vol(vol: &[Option<f64>], t: usize, n: usize) -> Option<f64> {
    if t + 1 < n { return None; }
    let w = &vol[t + 1 - n..=t];
    if w.iter().all(|v| v.is_some()) { Some(w.iter().map(|v| v.unwrap()).sum::<f64>() / n as f64) } else { None }
}
fn leg(i: usize, px: f64) -> Leg { Leg { i, px, w: 1. } }
fn half(i: usize, px: f64) -> Leg { Leg { i, px, w: 0.5 } }

/// ConnorsRSI(3,2,100): mean of RSI(close,3), RSI(streak,2) and the percent rank of the one-day return among the previous 100 returns (own copy; the csel module was withdrawn as a duplicate of K5's crsel set).
fn crsi(c: &[f64]) -> Vec<f64> {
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
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let (c, h, l, o) = (&x.c, &x.h, &x.l, &x.o);
    let vol: Vec<Option<f64>> = x.r.iter().map(|r| r.volume).collect();
    let mut out = Vec::new();
    if id == "bfsg_powerzones" {
        let (buy, add, ex) = (g("buy"), g("add"), g("exit"));
        let mut cur: Option<Trade> = None;
        for i in from.max(200)..=to {
            let r = x.rsi4[i];
            if r.is_nan() { continue; }
            match cur.as_mut() {
                None => if c[i] > x.ma200[i] && r < buy {
                    cur = Some(Trade { dir: 1., legs: vec![half(i, c[i])], exit_i: i, exit_px: c[i], reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
                },
                Some(t) => {
                    if r > ex { let mut t = cur.take().unwrap(); t.exit_i = i; t.exit_px = c[i]; t.reason = "RSI(4) closed above the exit level".into(); t.signal_i = i; out.push(t); }
                    else if r < add && t.legs.len() < 2 { t.legs.push(half(i, c[i])); }
                }
            }
        }
        if let Some(mut t) = cur.take() { t.exit_i = to; t.exit_px = c[to]; t.reason = "open".into(); t.signal_i = to; t.open = true; out.push(t); }
        return Some(out);
    }
    let cr = crsi(c);
    let start = from.max(280);
    let short = id == "bfsg_crash";
    let mut t = start;
    while t + 1 <= to {
        let ok = match id {
            "bfsg_crash" => crate::baskets::stored_price(&x.r[t], c[t]) > g("min_price") && avg_vol(&vol, t, 21).map_or(false, |v| v >= g("min_vol")) && x.hv100[t] >= g("hv") && cr[t] >= g("crsi"),
            "bfsg_newhighs" => {
                let mut hit = false;
                for k in t + 1 - g("days").round() as usize..=t { if h[k] > h[k - 252..k].iter().cloned().fold(f64::MIN, f64::max) { hit = true; break; } }
                crate::baskets::stored_price(&x.r[t], c[t]) > g("min_price") && avg_vol(&vol, t, 21).map_or(false, |v| v > g("min_vol")) && hit && cr[t] < g("crsi")
            }
            _ => cr[t] < g("crsi") && o[t + 1] < c[t] && avg_vol(&vol, t, 20).map_or(true, |v| v >= g("min_vol")),
        };
        if !ok { t += 1; continue; }
        let i = t + 1;
        let px = match id {
            "bfsg_crash" => { let lim = c[t] * (1. + g("limit") / 100.); if h[i] < lim { t += 1; continue; } o[i].max(lim) }
            "bfsg_newhighs" => { let lim = c[t] * (1. - g("limit") / 100.); if l[i] > lim { t += 1; continue; } o[i].min(lim) }
            _ => { let lim = o[i] * (1. - g("pullback") / 100.); if l[i] > lim { t += 1; continue; } lim }
        };
        let mut tr = Trade { dir: if short { -1. } else { 1. }, legs: vec![leg(i, px)], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "limit", signal_i: t, open: true, exits: vec![] };
        let mut j = i + 1;
        while j <= to {
            let hit = if short { cr[j] < g("exit") } else { cr[j] > g("exit") };
            if hit { tr.exit_i = j; tr.exit_px = c[j]; tr.reason = "ConnorsRSI exit on the close".into(); tr.signal_i = j; tr.open = false; break; }
            j += 1;
        }
        if tr.open { tr.signal_i = to; }
        let next = if tr.open { to + 1 } else { tr.exit_i + 1 };
        out.push(tr);
        t = next;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn four_cards_with_book_defaults() {
        assert_eq!(super::catalogue().len(), 4);
        assert_eq!(super::params("bfsg_powerzones").unwrap()[0].def, 30.);
        assert_eq!(super::params("bfsg_terror").unwrap()[0].def, 1.);
        assert!(super::params("bfsg_x").is_none());
    }
}
