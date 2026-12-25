//! Futures Truth Magazine Issue #1-2011, George's Corner 'Does Our Turbo Charged Russell Day-trader Need a Tune-Up?' (George Pruitt), the
//! printed EasyLanguage listing (p.38; research share USB HDD 1/.../Futures Truth Magazine ...). Book id `ftrut`. A 5-minute day-session
//! breakout of 20 percent of the 10-day ATR off the open on small-range days, two contracts, a trailing exit for the first, break-even for the second
//! and a 10-point stop; run here on real 1-minute bars aggregated to 5 minutes. Lane K4 (27 Nov 2026, Q424, row T4880).
//! Independent reference: authors/code-1123/ref/ftrut_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::Bar1;

pub const BOOK: &str = "ftrut";
const ID: &str = "ftrut_atr_open";

const NOTE: &str = "[Declared readings] George Pruitt's Russell day-trading system (EasyLanguage listing read in full; inputs atrLen 10, stopAmtPoints 10, offSetAmt 0.2, profitObj1 5, endTradeTime 1530; 'Plot on 5 minute day session'). ATR = mean of the last 10 days' true range max(close[day-1], high) - min(close[day-1], low); smallRange = yesterday's true range < ATR; canBuy when yesterday's close >= the close before and smallRange, canSell when it is lower and smallRange (one side a day). Buy stop at open + 0.2 ATR, sell-short stop at open - 0.2 ATR, placed at a bar's close for the next bar while time < endTradeTime, 2 contracts, one entry per side per day (buysToday / sellsToday). Once the day's high exceeds the entry by profitObj1 one contract is sold at a stop of the day's high - 5 (shorts mirrored); a stop of entry - 10 (entry + 10 short) guards the position; with one contract left a break-even stop at the entry price; everything closes at the session end (setExitOnClose). Orders are set at a candle's close and live from the next candle, so the entry candle cannot be exited before its close. Three numbered unstated choices (R4 #400): (1) the daily open, high, low and close are the session's first minute open, highest high, lowest low and last minute close, and the 'previous days' are the previous 11 sessions that have minute data; (2) a stop order whose price is already beyond a minute's open fills at that open; when a minute touches the trailing stop and the guard stop the higher (long) / lower (short) one is hit first; (3) the two contracts are two equal halves of one position (each exit carries 50 percent). Declared adaptation (#340, not counted): the 10, 5 and 5 Russell 2000 points become percentages of the entry price at an 800 reference (1.25, 0.625, 0.625 percent; the article's March 2011 level), time < 1530 (45 minutes before the 16:15 close) becomes 14:45 IST (45 minutes before the NSE close), and the 5-minute candles start at the NSE session open (09:55 until 2009, 09:00 to 15 October 2010, then 09:15) (NIFTY 50 and NIFTYBANK).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pruitt Russell day-trader: 20% of 10-day ATR off the open, 2-contract scale-out", group: "Futures Truth · Russell Day-trader (George Pruitt)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"smallRange = yesTrueRange < atrAmt ... if(closeD(1)>=closeD(2) and smallRange) then canBuy = true; if(closeD(1)<closeD(2) and smallRange) then canSell = true\"  (atrAmt = 10-day average of maxList(closeD(j+1),highD(j)) - minList(closeD(j+1),lowD(j)))",
            "E|\"stb = openD(0) + offSetAmt * atrAmt; sts = openD(0) - offSetAmt * atrAmt; if(canBuy and buysToday = 0 and time < endTradeTime) then buy(\\\"SFOBuy\\\") 2 contracts next bar stb stop\"",
            "X|\"if currentContracts = 2 and marketPosition = 1 and highD(0) > entryPrice + profitObj1 then sell(\\\"LongProf1\\\") 1 contract next bar at highD(0) - 5 stop; if currentContracts = 1 then sell(\\\"L-BreakEven\\\") next bar at entryPrice stop; if marketPosition = 1 then sell(\\\"MM-L-Out\\\") next bar at entryPrice - stopAmtPoints stop; setExitOnClose;\""],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("atr", "ATR length in days (printed atrLen = 10)", 10., 3., 20., 1.),
              p("off", "Entry offset, fraction of the ATR (printed offSetAmt = 0.2)", 0.2, 0.05, 0.6, 0.05),
              p("stp", "Stop, % of the entry (printed stopAmtPoints 10 points = 1.25% at the 800 reference)", 1.25, 0.2, 4., 0.05),
              p("obj", "Profit objective and trail distance, % of the entry (printed profitObj1 = 5 points = 0.625%)", 0.625, 0.1, 3., 0.025)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("ftrut_atr_open", "Pruitt Russell day-trader", "20% of 10-day ATR off the open on small-range days, 2-contract scale-out"))
}

const BAR: u16 = 5;
const LAST_ENTRY: u16 = 14 * 60 + 45; // clock time (R4 #662): candles ending from 14:45 IST place no entry order

/// The 5-minute candle `q` of a grid starting at `m0` places an order only if it ENDS before the printed time.
fn places_entry(m0: u16, q: u16) -> bool { m0 + BAR * (q + 1) < LAST_ENTRY }

/// MAE/MFE count the minutes after this one; a fill at the minute's open held the whole minute.
fn entry_minute(m: u16, at_open: bool) -> u16 { m.saturating_sub(u16::from(at_open)) }

fn daily(x: &Ctx, j: usize) -> Option<(f64, f64, f64)> {
    let b: Vec<Bar1> = crate::intraday_w2b::day(x, j)?;
    let last = b.last()?;
    Some((b.iter().fold(f64::MIN, |a, z| a.max(z.h)), b.iter().fold(f64::MAX, |a, z| a.min(z.l)), last.c))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (na, off, stp, obj) = (g("atr", 10.) as usize, g("off", 0.2), g("stp", 1.25) / 100., g("obj", 0.625) / 100.);
    let mut out = Vec::new();
    // Q519 (PERF, byte-identical): each session's (high, low, close) was rebuilt from its minute bars for every one of the next ~11 days; computed once per session now
    let mut dcache: Vec<Option<Option<(f64, f64, f64)>>> = vec![None; x.r.len()];
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        // previous na + 1 sessions that have minute data, most recent first
        let mut prev: Vec<(f64, f64, f64)> = vec![];
        let mut k = j;
        while prev.len() < na + 1 && k > 0 && j - k < 60 { k -= 1; if let Some(d) = *dcache[k].get_or_insert_with(|| daily(x, k)) { prev.push(d); } }
        if prev.len() < na + 1 { continue; }
        let tr = |i: usize| prev[i].0.max(prev[i + 1].2) - prev[i].1.min(prev[i + 1].2);
        let atr = (0..na).map(|i| tr(i)).sum::<f64>() / na as f64;
        let small = tr(0) < atr;
        let (can_buy, can_sell) = (prev[0].2 >= prev[1].2 && small, prev[0].2 < prev[1].2 && small);
        if !(can_buy || can_sell) { continue; }
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        let (m0, o) = (crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date), first.o); // grid from the session open (R4 #662)
        let dir = if can_buy { 1. } else { -1. };
        let lv = if can_buy { o + off * atr } else { o - off * atr };
        let mut cs: Vec<(usize, usize)> = vec![]; let mut kk: Vec<u16> = vec![];
        for (ix, z) in b.iter().enumerate() { let q = z.m.saturating_sub(m0) / BAR; if kk.last() == Some(&q) { cs.last_mut().unwrap().1 = ix; } else { kk.push(q); cs.push((ix, ix)); } }
        let n = cs.len();
        let (mut pos, mut entry_ci, mut entry_px): (Option<(f64, u8)>, usize, f64) = (None, 0, 0.);
        let mut exits: Vec<(f64, f64)> = vec![]; // (price, fraction)
        let (mut em, mut xm, mut xc) = (0u16, 0u16, false); // fill minutes for MAE/MFE (R4 #662 (4), #600 helper)
        let mut done = false;
        let mut hd = if can_buy { f64::MIN } else { f64::MAX };
        let mut place_entry = false;
        let (mut t_lvl, mut be): (Option<f64>, Option<f64>) = (None, None);
        for (ci, &(s, e)) in cs.iter().enumerate() {
            for ix in s..=e {
                let z = &b[ix];
                if let Some((en, c)) = pos {
                    if ci > entry_ci {
                        if c == 2 { if let Some(t) = t_lvl { let hit = if dir > 0. { z.l <= t } else { z.h >= t }; if hit { let f = if dir > 0. { z.o.min(t) } else { z.o.max(t) }; exits.push((f, 0.5)); xm = z.m; pos = Some((en, 1)); t_lvl = None; } } }
                        if let Some((en, c2)) = pos {
                            let guard = if dir > 0. { en - stp * en } else { en + stp * en };
                            let sp = match be { Some(v) if c2 == 1 => if dir > 0. { guard.max(v) } else { guard.min(v) }, _ => guard };
                            let hit = if dir > 0. { z.l <= sp } else { z.h >= sp };
                            if hit { let f = if dir > 0. { z.o.min(sp) } else { z.o.max(sp) }; exits.push((f, 0.5 * c2 as f64)); xm = z.m; pos = None; done = true; }
                        }
                    }
                } else if place_entry && !done {
                    if (dir > 0. && z.h >= lv) || (dir < 0. && z.l <= lv) {
                        let f = if dir > 0. { z.o.max(lv) } else { z.o.min(lv) };
                        pos = Some((f, 2)); em = entry_minute(z.m, f == z.o);
                        entry_ci = ci; entry_px = f; place_entry = false; t_lvl = None; be = None;
                    }
                }
            }
            for ix in s..=e { hd = if dir > 0. { hd.max(b[ix].h) } else { hd.min(b[ix].l) }; }
            if ci == n - 1 { break; }
            if let Some((en, c)) = pos {
                t_lvl = if c == 2 && ((dir > 0. && hd > en + obj * en) || (dir < 0. && hd < en - obj * en)) { Some(if dir > 0. { hd - obj * en } else { hd + obj * en }) } else { None };
                be = if c == 1 { Some(en) } else { None };
            } else if !done {
                place_entry = places_entry(m0, kk[ci]);
            }
        }
        if let Some((_, c)) = pos { exits.push((b[b.len() - 1].c, 0.5 * c as f64)); (xm, xc) = (b[b.len() - 1].m, true); }
        if exits.is_empty() { continue; }
        let xp = exits.iter().map(|(px, f)| px * f).sum::<f64>();
        let t = Trade { dir, legs: vec![Leg { i: j, px: entry_px, w: 1.0 }], exit_i: j, exit_px: xp, reason: if exits.len() > 1 { "scale-out".into() } else { "single exit".into() },
            entry_kind: "stop", signal_i: j, open: false, exits: exits.iter().map(|&(px, f)| (j, px, f)).collect() };
        crate::intraday::note_fill(&x.r[j].ticker, &t, (em, xm, xc));
        out.push(t);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{entry_minute, places_entry};
    #[test]
    fn a_fill_at_the_minutes_open_keeps_that_minute() {
        assert_eq!((entry_minute(600, true), entry_minute(600, false), entry_minute(0, true)), (599, 600, 0));
    }
    #[test]
    fn last_order_candle_is_judged_on_the_clock() {
        // last candle that may order ends 14:40 on 09:55 (2009), 09:00 (2010) and 09:15 grids; a late 09:19 grid ends 14:44
        for (m0, q) in [(595, 56), (540, 67), (555, 64), (559, 64)] {
            assert!(places_entry(m0, q) && !places_entry(m0, q + 1), "{m0}");
        }
    }
}
