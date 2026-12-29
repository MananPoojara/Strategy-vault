//! Kedrick F. Brown, "Trend Trading: Timing Market Tides" (Wiley, 2006; book id `kbttm`; printed pages, PDF = printed
//! + 19). Reading: claude-continuation-20261020/authors/kbrown (agents/trendtrading/methods.json, admission/tt_ref.py).
//! Live: the 32-day close-only Donchian long/flat rule the book tests in Ch.7 (p.187-193) and the all-time-high breakout
//! with a 96% fixed stop and a 32-day-low exit (p.167-168). Held: Bollinger and generic stochastic rules (N not given),
//! the NASDAQ Composite pilots and filter (series not held), the stochastic-average basket (book's coal stocks gone),
//! the S&P rotation (two-instrument switch), the 8-day peak breakout and the INTC/KLAC pair (see authors/kbrown notes).
//! Book: NASDAQ Composite, XOI and UTY indices and US stocks; indices, ETFs and US/India stocks here are a declared
//! application.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
/// Admitted ids (authors/kbrown/admission/tt_ref.py (header)).
pub const REVIEWED: &[&str] = &["kbttm_donchian32", "kbttm_ath_breakout", "kbttm_rotation"];
/// +1 after a close above the highest close of the previous `n` days, -1 after a close below the lowest, 0 before the first.
pub fn donchian_state(c: &[f64], n: usize) -> Vec<i8> {
    let mut s = 0i8;
    (0..c.len()).map(|t| {
        if t >= n && c[t - n..t].iter().all(|v| v.is_finite()) {
            if c[t] > c[t - n..t].iter().cloned().fold(f64::MIN, f64::max) { s = 1 } else if c[t] < c[t - n..t].iter().cloned().fold(f64::MAX, f64::min) { s = -1 }
        }
        s
    }).collect()
}
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE_D: &str = "[Declared readings] Highest / lowest close of the previous N days, today excluded (p.80). A close above the upper band buys, a close below the lower band sells; signals while already long (or flat) are ignored (p.80). Fill on the next day's close (p.187, the tested version); the next day's open is the book's alternative (p.81) and an option. Long or flat; the bands are read from all chart history and the first trade needs a buy inside the test window. The book's test is on index closes without costs or dividends.";
const NOTE_A: &str = "[Declared readings] All-time high = the highest high of every earlier bar the vault holds (the data start limits 'all-time'). Buy on a stop at that level when today's high exceeds it, filled at the level or at the open if the day opens above it. From the next day: a fixed stop at 96% of the fill and a stop at the lowest low of the previous 32 days (today excluded); the position is sold at whichever level is broken first (the higher one), at the level or the open if gapped below. Re-entry on the next new all-time high (not on the bar of an exit: the order inside the day is unknown). The watch-list ranking (p.167) is personal and not coded; each instrument runs on its own. Position sizing by target heat is not modelled. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the all-time high is limited by the start of the vault data; (2) the buy stop fills at the level, or at the open when the day opens above it; (3) the exit is the 96% stop or the 32-day low, whichever is broken first; (4) a re-entry is not allowed on the bar of an exit; (5) the watch-list ranking is not coded. More than four unstated choices.";

const NOTE_R: &str = "[Declared readings] No unstated choice: signal and fill day are printed; before the first signal the account holds the S&P 500. Printed check, 29 Dec 1995 to 23 Dec 2005 without dividends (PDF p.207-208; the book used Yahoo data): rotation 225.58 percent, NASDAQ strategy with cash 178.45, S&P 500 only in the NASDAQ periods 76.16, buy and hold S&P 500 105.97 and NASDAQ 113.80. On the vault's Norgate closes both buy-and-hold figures match to the digit; the three strategy figures are not reproduced (241.0 / 190.4 / 75.4); moving the one September 2000 sale by five days would give 226.8 / 179.8 / 76.4. Options, all off: mix 1 = half S&P 500 held and half in the NASDAQ strategy with cash, never rebalanced (PDF p.201-202); mix 2 = QQQ at 100 percent in an uptrend and 25 percent in a downtrend (PDF p.202); sector 1 / 2 = the XOI or UTY index in place of the NASDAQ Composite (PDF p.203-204, 209-213).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "Brown trend trades", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "kbttm", rules, notes, claim: None };
    vec![
        d("kbttm_donchian32", "32-day close Donchian: buy a close above the highest close, sell a close below the lowest", &[
            "E|\"IF the NASDAQ Composite's close today exceeds the highest close of the past 32 days, THEN invest 100 percent of your capital in the NASDAQ Composite on tomorrow's close\" (p.187)",
            "X|\"IF the NASDAQ Composite's close today is below the lowest close of the past 32 days, THEN liquidate ... on tomorrow's close\" (p.187); bands exclude the current day (p.80)",
            "F|Close-only Donchian bands, \"tomorrow's close (or alternatively tomorrow's open)\" (p.81); N = 32 in the book's test (p.187-193)"], NOTE_D),
        d("kbttm_ath_breakout", "All-time-high breakout with a 96% stop and a 32-day-low exit", &[
            "E|\"Buy the number one stock on your watch list as soon as it makes a new all-time high\" (p.168)",
            "X|\"Set a fixed stop level at 96 percent of your entry price ... Liquidate the position if price breaks down through your fixed stop level. Otherwise, liquidate the position if price makes a new 32-day low\" (p.168)",
            "F|\"Reenter the stock if it makes a subsequent new all-time high\" (p.168)"], NOTE_A),
        d("kbttm_rotation", "Rotation: NASDAQ Composite while its 32-day close Donchian is long, else the S&P 500", &[
            "E|\"If the NASDAQ Composite's close today exceeds the highest close of the past 32 days, THEN liquidate any existing S&P 500 position on tomorrow's close AND invest 100 percent of your capital in the NASDAQ Composite also on tomorrow's close\" (PDF p.207)",
            "X|\"If the NASDAQ Composite's close today is below the lowest close of the past 32 days, THEN liquidate any existing NASDAQ Composite position on tomorrow's close and invest 100 percent of your capital in the S&P 500 on tomorrow's close\" (PDF p.207)",
            "F|Run on the NASDAQ Composite index calendar; the holdings are the S&P 500 index and the NASDAQ Composite themselves (price only, dividends excluded as printed)"], NOTE_R),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "kbttm_donchian32" => Some(("kbttm_donchian32", "Brown close Donchian", "32 days, next close")),
        "kbttm_ath_breakout" => Some(("kbttm_ath_breakout", "Brown all-time-high breakout", "96% stop, 32-day low")),
        "kbttm_rotation" => Some(("kbttm_rotation", "Brown NASDAQ / S&P 500 rotation", "32-day close Donchian")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "kbttm_rotation" => Some(vec![p("n", "Band days (book test 32)", 32., 2., 250., 1.), p("mix", "0 = rotation, 1 = half S&P 500 held, 2 = QQQ 100% / 25%", 0., 0., 2., 1.),
            p("sector", "Signal and holding: 0 = NASDAQ Composite, 1 = XOI, 2 = UTY", 0., 0., 2., 1.)]),
        "kbttm_donchian32" => Some(vec![p("n", "Band days (book test 32)", 32., 2., 250., 1.),
            p("fill", "Fill: 0 = next day's close (book test), 1 = next day's open (book's alternative, p.81)", 0., 0., 1., 1.)]),
        "kbttm_ath_breakout" => Some(vec![p("stop", "Fixed stop, % of entry (book 96)", 96., 50., 99.9, 0.5), p("low", "Exit on a new N-day low (book 32)", 32., 2., 250., 1.)]),
        _ => None,
    }
}

fn mk(ei: usize, ep: f64, kind: &'static str, xi: usize, xp: f64, why: &str, si: usize, open: bool) -> Trade {
    Trade { dir: 1., legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: si, open, exits: vec![] }
}

fn donchian(x: &Ctx, from: usize, to: usize, n: usize, next_open: bool) -> Vec<Trade> {
    let c = &x.c;
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    for t in from.max(n)..to {
        let w = &c[t - n..t];
        let (hi, lo) = (w.iter().cloned().fold(f64::MIN, f64::max), w.iter().cloned().fold(f64::MAX, f64::min));
        let px = if next_open { x.o[t + 1] } else { c[t + 1] };
        match cur {
            None if c[t] > hi => cur = Some((t + 1, px)),
            Some((ei, ep)) if c[t] < lo => { out.push(mk(ei, ep, if next_open { "open" } else { "close" }, t + 1, px, "close below the lowest close", t, false)); cur = None; }
            _ => {}
        }
    }
    if let Some((ei, ep)) = cur { out.push(mk(ei, ep, if next_open { "open" } else { "close" }, to, c[to], "open", to, true)); }
    out
}

fn ath(x: &Ctx, from: usize, to: usize, keep: f64, n: usize) -> Vec<Trade> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let mut top = f64::MIN; // highest high before bar t
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    for t in 0..=to {
        if t >= from && t > 0 {
            let mut sold = false;
            if let Some((ei, ep)) = cur {
                if t > ei && t >= n {
                    let chan = l[t - n..t].iter().cloned().fold(f64::MAX, f64::min);
                    let fixed = ep * keep;
                    let lvl = fixed.max(chan);
                    if l[t] < lvl {
                        let why = if fixed >= chan { "fixed stop" } else { "new N-day low" };
                        out.push(mk(ei, ep, "stop", t, o[t].min(lvl), why, t, false)); cur = None; sold = true;
                    }
                }
            }
            if cur.is_none() && !sold && h[t] > top {
                cur = Some((t, o[t].max(top)));
            }
        }
        top = top.max(h[t]);
    }
    if let Some((ei, ep)) = cur { out.push(mk(ei, ep, "stop", to, x.c[to], "open", to, true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let u = |k: &str| g(k).round().max(1.) as usize;
    Some(match id {
        "kbttm_donchian32" => donchian(x, from, to, u("n"), g("fill").round() >= 1.),
        "kbttm_ath_breakout" => ath(x, from, to, g("stop") / 100., u("low")),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn donchian_state_turns_on_a_close_beyond_the_previous_band() {
        assert_eq!(super::donchian_state(&[10., 11., 10.5, 12., 11., 9., 10.], 3), vec![0, 0, 0, 1, 1, -1, -1]);
    }
}

// Instrument admission: Kedrick F. Brown 2026-10-29 (lane B) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/kbrown/admission/tt_ref.py (header)); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="kbttm" && crate::books::kbttm::reviewed(def.id) && def.id != "kbttm_rotation",
    label: "Kedrick Brown tests the 32-day close Donchian rule on the NASDAQ Composite, XOI and UTY indices and writes the all-time-high breakout for US stocks; runs on other indices, ETFs and US/India stocks are a declared application, not the author's test.",
    basis: "Kedrick F. Brown, Trend Trading: Timing Market Tides (2006), Ch.4 p.78-81, Ch.6 p.167-168, Ch.7 p.184-193",
};
