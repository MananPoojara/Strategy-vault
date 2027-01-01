//! Kedrick F. Brown, "Trend Trading: Timing Market Tides" (Wiley, 2006; book id `kbttm`; printed pages, PDF = printed
//! + 19). Reading: claude-continuation-20261020/authors/kbrown (agents/trendtrading/methods.json, admission/tt_ref.py).
//! Live: the 32-day close-only Donchian rule (p.187-193), the all-time-high breakout (p.167-168) and, from R4 #1259,
//! the stochastic trend, 8-day peak, NASDAQ pilot and stochastic-average cards (lane K4). The two rotations
//! (`kbttm_rotation`, `kbttm_tlt_shy`) run in books/rotation.rs.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
/// Admitted ids (authors/kbrown/admission/tt_ref.py (header)).
pub const REVIEWED: &[&str] = &["kbttm_donchian32", "kbttm_ath_breakout", "kbttm_rotation",
    "kbttm_stoch_trend", "kbttm_peak8", "kbttm_pilot", "kbttm_pilot24", "kbttm_stoch_avg", "kbttm_tlt_shy"];
/// The index series and the Intel close the pilot and stochastic-average cards read.
const COMP: &[&str] = &["NASDAQ_COMP"];
const BASKET: &[&str] = &["XOI_INDEX", "SPX_INDEX"];
pub const INTC: &str = "KBTTM_INTC";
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
        needs_volume: false, needs_vix: false, needs_series: match id { "kbttm_pilot" | "kbttm_pilot24" => COMP, "kbttm_stoch_avg" => BASKET, _ => &[] }, book: "kbttm", rules, notes, claim: None };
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
        d("kbttm_stoch_trend", "Stochastic trend following: buy %K over 80, sell %K below 20", &[
            "E|Buy when %K closes over 80, coming from 20; fill on the next day's close (PDF p.102-104)",
            "X|Sell when %K closes below 20, coming from 80; next day's close (PDF p.102-104)",
            "F|%K = 100 x (close - lowest low) / (highest high - lowest low) of the past N days (PDF p.101)"],
            "[1 counted unstated choices] (1) N = 32 days, printed by the book for its stochastic pilot signal (PDF p.122), not on these pages; 40 is the other value the book uses."),
        d("kbttm_peak8", "8-day peak breakout, sold on a new low of as many days as peak to entry", &[
            "E|\"Buy when price breaks out above an 8-day peak\" (PDF p.110): a high not exceeded by the 8 days before or the 8 days after",
            "X|\"Sell your position if price makes a new 14-day low\", 14 being the days from the peak day to the entry day (PDF p.110)",
            "F|A peak may be equalled; it is known only after 8 full days (PDF p.108-109)"],
            "[4 counted unstated choices] (1) of several peaks only the latest one not yet broken is watched; (2) the days are counted from the bar after the peak through the entry bar; (3) buy and sell are resting stops at the level, or the open when it gaps past; (4) no new entry on the bar of an exit. Option exit = 1 is the book's second exit (PDF p.111): a fixed stop at the low of that period, raised under each 4-day trough formed from the entry day on. Entry-day exits are not taken."),
        d("kbttm_pilot", "NASDAQ pilot signal: hold the stock while the NASDAQ Composite is in a 32-day Donchian uptrend", &[
            "E|Buy the stock when the NASDAQ Composite makes its first new 32-day high (PDF p.116-121)",
            "X|Sell when the NASDAQ Composite makes its first new 32-day low (PDF p.116-121)",
            "F|US stocks only: the signal is a New York index close"],
            "[1 counted unstated choices] (1) closing prices and the next day's close as fill, as in the book's own test (PDF p.206); these pages print no fill. Options, all off: signal 1 = the NASDAQ Composite's 32-day stochastic, 80 / 20 (PDF p.122); signal 2 = Dow Industrials and Transports both in a 63-day uptrend, else the last joint state holds (PDF p.119); signal 4 = the pair the author calls \"purely hypothetical\" (PDF p.147): on KLAC only, buy on Intel's new 32-day high, out below 90 percent of the entry or on Intel's new 32-day low."),
        d("kbttm_pilot24", "Stock 24-day breakout while the NASDAQ Composite is in a 32-day uptrend", &[
            "E|\"Go long ABCD if it makes a new 24-day high while the NASDAQ Composite is in a 32-day Donchian uptrend\" (PDF p.124)",
            "X|\"Set a fixed stop in ABCD at its 24-day low at your instant of entry\"; also out when the NASDAQ Composite turns down (PDF p.124)",
            "F|After a stop, in again only on a new 24-day high"],
            "[3 counted unstated choices] (1) new highs and lows are read on closes, not on daily highs and lows; (2) every signal fills on the next day's close; (3) the 24-day low is the lowest of the 24 closes before the entry day. US stocks only."),
        d("kbttm_stoch_avg", "Stochastic average: trade Chevron on the 40-day %K of Chevron, XOI and twice the S&P 500", &[
            "E|Buy the day after the 40-day stochastic average rises above 80, having last been above 20 (PDF p.128-130)",
            "X|Sell the day after it falls below 20, having last been below 80 (PDF p.129-130)",
            "F|\"the stochastic of ... CVX, the AMEX Oil and Gas Index (XOI), and the S&P 500 index, but weight the S&P 500 index twice as much\" (PDF p.129)"],
            "[2 counted unstated choices] (1) the traded stock and basket are the page's weighting example, used with its 40-day buy and sell rule; (2) the day after = that day's close. Chevron only."),
        d("kbttm_tlt_shy", "TLT / SHY rotation: hold TLT in TLT uptrends, SHY in downtrends", &[
            "E|Hold TLT while TLT is in an uptrend (PDF p.201)",
            "X|Hold SHY while TLT is in a downtrend (PDF p.201)",
            "F|An idea of the book; no result is printed"],
            "[2 counted unstated choices] (1) uptrend and downtrend = the book's 32-day close Donchian; (2) filled on the next day's close. Before the first TLT signal nothing is held."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "kbttm_donchian32" => Some(("kbttm_donchian32", "Brown close Donchian", "32 days, next close")),
        "kbttm_ath_breakout" => Some(("kbttm_ath_breakout", "Brown all-time-high breakout", "96% stop, 32-day low")),
        "kbttm_rotation" => Some(("kbttm_rotation", "Brown NASDAQ / S&P 500 rotation", "32-day close Donchian")),
        "kbttm_stoch_trend" => Some(("kbttm_stoch_trend", "Brown stochastic trend", "80 / 20")),
        "kbttm_peak8" => Some(("kbttm_peak8", "Brown 8-day peak breakout", "peak-to-entry low exit")),
        "kbttm_pilot" => Some(("kbttm_pilot", "Brown NASDAQ pilot signal", "32-day Donchian")),
        "kbttm_pilot24" => Some(("kbttm_pilot24", "Brown pilot with stock breakout", "24-day high and stop")),
        "kbttm_stoch_avg" => Some(("kbttm_stoch_avg", "Brown stochastic average", "Chevron basket, 80 / 20")),
        "kbttm_tlt_shy" => Some(("kbttm_tlt_shy", "Brown TLT / SHY rotation", "32-day close Donchian")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "kbttm_rotation" => Some(vec![p("n", "Band days (book test 32)", 32., 2., 250., 1.), p("mix", "0 = rotation, 1 = half S&P 500 held, 2 = QQQ 100% / 25%", 0., 0., 2., 1.),
            p("sector", "Signal and holding: 0 = NASDAQ Composite, 1 = XOI, 2 = UTY", 0., 0., 2., 1.)]),
        "kbttm_donchian32" => Some(vec![p("n", "Band days (book test 32)", 32., 2., 250., 1.),
            p("fill", "Fill: 0 = next day's close (book test), 1 = next day's open (book's alternative, p.81)", 0., 0., 1., 1.),
            p("price", "Bands on: 0 = closes, 1 = highs/lows with intraday stops, 2 = opens (PDF p.97-102)", 0., 0., 2., 1.),
            p("weekly", "1 = 8-week Donchian on weekly highs and lows, intraday stops (PDF p.200)", 0., 0., 1., 1.)]),
        "kbttm_ath_breakout" => Some(vec![p("stop", "Fixed stop, % of entry (book 96)", 96., 50., 99.9, 0.5), p("low", "Exit on a new N-day low (book 32)", 32., 2., 250., 1.),
            p("ratchet", "1 = raise the stop one step behind each gain of R = the fixed stop distance (PDF p.148-150)", 0., 0., 1., 1.)]),
        "kbttm_stoch_trend" => Some(vec![p("n", "Stochastic days (32; 40)", 32., 2., 250., 1.), p("hi", "Buy above (80)", 80., 50., 99., 1.), p("lo", "Sell below (20)", 20., 1., 50., 1.)]),
        "kbttm_stoch_avg" => Some(vec![p("n", "Stochastic days (40)", 40., 2., 250., 1.), p("hi", "Buy above (80; 75, 70, 90)", 80., 50., 99., 1.), p("lo", "Sell below (20; 25, 30, 10)", 20., 1., 50., 1.)]),
        "kbttm_peak8" => Some(vec![p("n", "Peak days on each side (book 8)", 8., 2., 60., 1.), p("exit", "0 = new low of peak-to-entry days, 1 = fixed low then 4-day troughs (PDF p.111)", 0., 0., 1., 1.)]),
        "kbttm_pilot" => Some(vec![p("signal", "0 = NASDAQ 32-day Donchian, 1 = NASDAQ stochastic, 2 = Dow 63-day double filter, 4 = Intel leads KLAC (\"purely hypothetical\")", 0., 0., 4., 1.)]),
        "kbttm_pilot24" => Some(vec![p("n", "Stock breakout and stop days (book 24)", 24., 2., 250., 1.), p("m", "NASDAQ Donchian days (book 32)", 32., 2., 250., 1.)]),
        _ => None,
    }
}

fn mk(ei: usize, ep: f64, kind: &'static str, xi: usize, xp: f64, why: &str, si: usize, open: bool) -> Trade {
    Trade { dir: 1., legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: si, open, exits: vec![] }
}

/// Lowest low / highest high of the `n` rows ending at t; NaN until n rows exist or when the range is empty.
pub fn percent_k(h: &[f64], l: &[f64], c: &[f64], n: usize) -> Vec<f64> {
    (0..c.len()).map(|t| {
        if t + 1 < n { return f64::NAN; }
        let top = h[t + 1 - n..=t].iter().cloned().fold(f64::MIN, f64::max);
        let bot = l[t + 1 - n..=t].iter().cloned().fold(f64::MAX, f64::min);
        if top > bot { 100. * (c[t] - bot) / (top - bot) } else { f64::NAN }
    }).collect()
}
/// -1 once below `lo`; +1 once above `hi` coming from -1; 0 before the first reading below `lo`.
fn band_state(k: &[f64], hi: f64, lo: f64) -> Vec<i8> {
    let mut s = 0i8;
    k.iter().map(|&v| { if v < lo { s = -1 } else if v > hi && s == -1 { s = 1 } s }).collect()
}
/// Long only: buy when the state turns to +1, sell when it turns from +1 to -1; filled on the next day's close.
/// `stop` (fraction of the fill) sells on a close below it.
fn follow(x: &Ctx, from: usize, to: usize, st: &[i8], why: &str, stop: f64) -> Vec<Trade> {
    let c = &x.c;
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    for t in from.max(1)..to {
        match cur {
            None if st[t] == 1 && st[t - 1] != 1 => cur = Some((t + 1, c[t + 1])),
            Some((ei, ep)) if t >= ei && ((st[t] == -1 && st[t - 1] != -1) || c[t] < ep * stop) => {
                out.push(mk(ei, ep, "close", t + 1, c[t + 1], if c[t] < ep * stop { "below the fixed stop" } else { why }, t, false)); cur = None;
            }
            _ => {}
        }
    }
    if let Some((ei, ep)) = cur { out.push(mk(ei, ep, "close", to, c[to], "open", to, true)); }
    out
}
/// The named series with their own history in front; `f` gets it, its result is cut back to the bars.
fn on_history(x: &Ctx, names: &[&str], f: impl FnOnce(&[Vec<f64>]) -> Vec<i8>) -> Option<Vec<i8>> {
    let (past, cols) = super::history(x, names)?;
    Some(f(&cols).split_off(past))
}
fn comp_state(x: &Ctx, n: usize) -> Option<Vec<i8>> {
    on_history(x, COMP, |c| super::own_rows(&[&c[0]], 0, |v| donchian_state(&v[0], n)))
}

/// Intraday stops on a band: buy above `top[t]`, sell below `bot[t]` (both known before bar t).
fn breakout(x: &Ctx, from: usize, to: usize, top: &[f64], bot: &[f64]) -> Vec<Trade> {
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    for t in from..=to {
        match cur {
            Some((ei, ep)) => if x.l[t] < bot[t] { out.push(mk(ei, ep, "stop", t, x.o[t].min(bot[t]), "below the lower band", t, false)); cur = None; }
            None => if x.h[t] > top[t] { cur = Some((t, x.o[t].max(top[t]))); }
        }
    }
    if let Some((ei, ep)) = cur { out.push(mk(ei, ep, "stop", to, x.c[to], "open", to, true)); }
    out
}
/// Highest high / lowest low of the previous `n` days, or of the previous `n` completed weeks.
fn bands(x: &Ctx, n: usize, weekly: bool) -> (Vec<f64>, Vec<f64>) {
    let len = x.r.len();
    let (mut top, mut bot) = (vec![f64::NAN; len], vec![f64::NAN; len]);
    let mut weeks: Vec<(f64, f64)> = vec![];
    let mut last = i64::MIN;
    for t in 0..len {
        let w = if weekly { (crate::day_number(&x.r[t].date) + 3).div_euclid(7) } else { t as i64 };
        if w != last {
            if weeks.len() >= n {
                top[t] = weeks[weeks.len() - n..].iter().fold(f64::MIN, |a, v| a.max(v.0));
                bot[t] = weeks[weeks.len() - n..].iter().fold(f64::MAX, |a, v| a.min(v.1));
            }
            weeks.push((x.h[t], x.l[t])); last = w;
        } else {
            let e = weeks.last_mut().unwrap(); e.0 = e.0.max(x.h[t]); e.1 = e.1.min(x.l[t]);
            top[t] = top[t - 1]; bot[t] = bot[t - 1];
        }
    }
    (top, bot)
}

fn peak8(x: &Ctx, from: usize, to: usize, n: usize, trail: bool) -> Vec<Trade> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let low = |a: usize, b: usize| l[a..b].iter().cloned().fold(f64::MAX, f64::min);
    let (mut out, mut armed) = (vec![], None::<usize>);
    let mut cur = None::<(usize, f64, usize, f64)>; // entry bar, fill, days, fixed stop
    for t in 0..=to {
        if t >= 2 * n + 1 {
            let q = t - 1 - n;
            if h[q - n..t].iter().all(|&v| v <= h[q]) { armed = Some(q); }
        }
        let mut sold = false;
        if let Some((ei, ep, days, ref mut stop)) = cur {
            if trail && t >= 9 {
                let q = t - 5;
                if q >= ei + 4 && l[q] <= low(q - 4, t) { *stop = stop.max(l[q]); }
            }
            let lvl = if trail { *stop } else { low(t.saturating_sub(days), t) };
            if t > ei && l[t] < lvl {
                out.push(mk(ei, ep, "stop", t, o[t].min(lvl), if trail { "stop" } else { "new low" }, t, false)); cur = None; sold = true;
            }
        }
        if let Some(q) = armed {
            if h[t] > h[q] {
                if cur.is_none() && !sold && t >= from { let days = t - q; cur = Some((t, o[t].max(h[q]), days, low(t.saturating_sub(days), t))); }
                armed = None;
            }
        }
    }
    if let Some((ei, ep, ..)) = cur { out.push(mk(ei, ep, "stop", to, x.c[to], "open", to, true)); }
    out
}

fn pilot24(x: &Ctx, from: usize, to: usize, st: &[i8], n: usize) -> Vec<Trade> {
    let c = &x.c;
    let (mut out, mut cur) = (vec![], None::<(usize, f64, f64)>);
    for t in from.max(n)..to {
        match cur {
            None if st[t] == 1 && c[t] > c[t - n..t].iter().cloned().fold(f64::MIN, f64::max) => {
                cur = Some((t + 1, c[t + 1], c[t + 1 - n..=t].iter().cloned().fold(f64::MAX, f64::min)));
            }
            Some((ei, ep, stop)) if t >= ei && (st[t] == -1 || c[t] < stop) => {
                out.push(mk(ei, ep, "close", t + 1, c[t + 1], if st[t] == -1 { "NASDAQ downtrend" } else { "fixed stop" }, t, false)); cur = None;
            }
            _ => {}
        }
    }
    if let Some((ei, ep, _)) = cur { out.push(mk(ei, ep, "close", to, c[to], "open", to, true)); }
    out
}

fn donchian(x: &Ctx, from: usize, to: usize, n: usize, next_open: bool, on_opens: bool) -> Vec<Trade> {
    let c = &x.c;
    let s: &[f64] = if on_opens { &x.o } else { c };
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    for t in from.max(n)..to {
        let w = &s[t - n..t];
        let (hi, lo) = (w.iter().cloned().fold(f64::MIN, f64::max), w.iter().cloned().fold(f64::MAX, f64::min));
        let px = if next_open { x.o[t + 1] } else { c[t + 1] };
        match cur {
            None if s[t] > hi => cur = Some((t + 1, px)),
            Some((ei, ep)) if s[t] < lo => { out.push(mk(ei, ep, if next_open { "open" } else { "close" }, t + 1, px, "close below the lowest close", t, false)); cur = None; }
            _ => {}
        }
    }
    if let Some((ei, ep)) = cur { out.push(mk(ei, ep, if next_open { "open" } else { "close" }, to, c[to], "open", to, true)); }
    out
}

fn ath(x: &Ctx, from: usize, to: usize, keep: f64, n: usize, ratchet: bool) -> Vec<Trade> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let mut top = f64::MIN; // highest high before bar t
    let (mut out, mut cur) = (vec![], None::<(usize, f64)>);
    for t in 0..=to {
        if t >= from && t > 0 {
            let mut sold = false;
            if let Some((ei, ep)) = cur {
                if t > ei && t >= n {
                    let chan = l[t - n..t].iter().cloned().fold(f64::MAX, f64::min);
                    let mut fixed = ep * keep;
                    let r = ep * (1. - keep);
                    if ratchet && r > 0. {
                        let steps = ((h[ei + 1..t].iter().cloned().fold(ep, f64::max) - ep) / r).floor();
                        if steps >= 1. { fixed = fixed.max(ep + (steps - 1.) * r); }
                    }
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
    if crate::books::rotation::is_rotation(id) { return None; } // books/rotation.rs runs these
    params(id)?;
    Some(trades(id, x, from, to, p).unwrap_or_default()) // a series missing on this run: no trades (needs_series says why)
}
fn trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let u = |k: &str| g(k).round().max(1.) as usize;
    Some(match id {
        "kbttm_donchian32" if g("weekly") >= 0.5 => { let (top, bot) = bands(x, 8, true); breakout(x, from, to, &top, &bot) }
        "kbttm_donchian32" if g("price").round() == 1. => { let (top, bot) = bands(x, u("n"), false); breakout(x, from, to, &top, &bot) }
        "kbttm_donchian32" => donchian(x, from, to, u("n"), g("fill").round() >= 1., g("price").round() == 2.),
        "kbttm_ath_breakout" => ath(x, from, to, g("stop") / 100., u("low"), g("ratchet") >= 0.5),
        "kbttm_stoch_trend" => follow(x, from, to, &band_state(&percent_k(&x.h, &x.l, &x.c, u("n")), g("hi"), g("lo")), "%K below the sell level", 0.),
        "kbttm_peak8" => peak8(x, from, to, u("n"), g("exit") >= 0.5),
        "kbttm_pilot" => match g("signal").round() as i64 {
            1 => follow(x, from, to, &on_history(x, &["NASDAQ_COMP", "NASDAQ_COMP_HIGH", "NASDAQ_COMP_LOW"], |c| super::own_rows(&[&c[0], &c[1], &c[2]], 0, |v| band_state(&percent_k(&v[1], &v[2], &v[0], 32), 80., 20.)))?, "NASDAQ stochastic below 20", 0.),
            2 => follow(x, from, to, &on_history(x, &["DJ_INDUSTRIAL", "DJ_TRANSPORT"], |c| super::own_rows(&[&c[0], &c[1]], 0, |v| {
                let mut s = 0i8;
                donchian_state(&v[0], 63).into_iter().zip(donchian_state(&v[1], 63)).map(|(a, b)| { if a == b && a != 0 { s = a } s }).collect()
            }))?, "both Dow averages in a downtrend", 0.),
            4 => {
                if !x.r.first().map_or(false, |r| r.ticker.rsplit(':').next() == Some("KLAC")) { return Some(vec![]); }
                follow(x, from, to, &on_history(x, &[INTC], |c| super::own_rows(&[&c[0]], 0, |v| donchian_state(&v[0], 32)))?, "Intel new 32-day low", 0.9)
            }
            _ => follow(x, from, to, &comp_state(x, 32)?, "NASDAQ new 32-day low", 0.),
        },
        "kbttm_pilot24" => pilot24(x, from, to, &comp_state(x, u("m"))?, u("n")),
        "kbttm_stoch_avg" => {
            // Chevron 1, XOI 1, S&P 500 2 (PDF p.129); each %K on the series' own days, no value where one is missing
            let n = u("n");
            let own = percent_k(&x.h, &x.l, &x.c, n);
            let index = |name: &str| -> Option<Vec<f64>> {
                let (hi, lo) = (format!("{name}_HIGH"), format!("{name}_LOW"));
                let (past, c) = super::history(x, &[name, &hi, &lo])?;
                Some(super::own_rows(&[&c[0], &c[1], &c[2]], f64::NAN, |v| percent_k(&v[1], &v[2], &v[0], n)).split_off(past))
            };
            let (xoi, spx) = (index("XOI_INDEX")?, index("SPX_INDEX")?);
            let avg: Vec<f64> = (0..own.len()).map(|t| (own[t] + xoi[t] + 2. * spx[t]) / 4.).collect();
            follow(x, from, to, &band_state(&avg, g("hi"), g("lo")), "stochastic average below the sell level", 0.)
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn stochastic_buys_only_after_being_below_the_low_band() {
        let k = [90., 10., 50., 85., 30., 15., 90.];
        assert_eq!(super::band_state(&k, 80., 20.), vec![0, -1, -1, 1, 1, -1, 1]);
        assert_eq!(super::percent_k(&[12., 14.], &[10., 11.], &[11., 13.], 2)[1], 75.);
    }
    #[test]
    fn donchian_state_turns_on_a_close_beyond_the_previous_band() {
        assert_eq!(super::donchian_state(&[10., 11., 10.5, 12., 11., 9., 10.], 3), vec![0, 0, 0, 1, 1, -1, -1]);
    }
}

// Instrument admission: Kedrick F. Brown 2026-10-29 (lane B) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/kbrown/admission/tt_ref.py (header)); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="kbttm" && crate::books::kbttm::reviewed(def.id) && !crate::books::rotation::is_rotation(def.id) && !matches!(def.id, "kbttm_pilot" | "kbttm_pilot24" | "kbttm_stoch_avg"), // US stocks only, own policy
    label: "Kedrick Brown tests the 32-day close Donchian rule on the NASDAQ Composite, XOI and UTY indices and writes the all-time-high breakout for US stocks; runs on other indices, ETFs and US/India stocks are a declared application, not the author's test.",
    basis: "Kedrick F. Brown, Trend Trading: Timing Market Tides (2006), Ch.4 p.78-81, Ch.6 p.167-168, Ch.7 p.184-193",
};
