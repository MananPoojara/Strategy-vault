//! Alan S. Farley, "The Master Swing Trader Toolkit: The Market Survival Guide" (McGraw-Hill, 2010; research share Jitin/#Manan/Book Record/unzipped/Share/Swing Trading Collection ... /The Master
//! Swing Trader Toolkit (2010).pdf, catalogue row D080804). Book id `fmstk`. Strategy "First Hour Range Breaks", Ch.6 Survivalist Trading Strategies (printed p.147-148, pdf p.168-169): the range is the high and
//! low of the first hour; buy a few cents above the range high (sell short a few cents under the low) at any time later in the session; stop 15% to 20% of the range height under the high (above the low);
//! target = the last major swing of the last two days of 15-minute bars in that direction, else a tight trailing stop and out at the close; skip the trade unless the profit is at least three times the risk;
//! skip stocks that are already trending (no swings in both directions in the first hour). Lane K3 (16 Dec 2026). Independent reference authors/conv-1123/K3/fmstk_ref.py.
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "fmstk";
const ID: &str = "fmstk_fhrb";
// R4 #1194 batch 1 (lane K2, 1 Jan 2027): daily cards, fills at the close unless the rule says otherwise. Reference authors/conv-1123/k2fm/ref.py.
const YEAR_END: &str = "fmstk_year_end";
const QUARTER: &str = "fmstk_quarter_markup";
const ROLL: &str = "fmstk_rollover";
const BOX: &str = "fmstk_ema_box";
const VIXB: &str = "fmstk_vix_break";
/// The batch 1 cards (instrument admission; fmstk_fhrb keeps its own ETF-only line).
pub const DAILY: [&str; 5] = [YEAR_END, QUARTER, ROLL, BOX, VIXB];
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| DAILY.contains(&def.id),
    label: "Farley writes about the US indices, their ETFs and futures and liquid US stocks; runs on other series, India included, are a declared application, not the author's test.",
    basis: "Farley, The Master Swing Trader Toolkit (2010), R4 #1194: the pages of each card read by the coding lane, own reference authors/conv-1123/k2fm/ref.py.",
};

const NOTE: &str = "[HELD: honest count 6, see the status text (#339/#400/#468 a). Original 4:] The book prints the range (first hour), the entry (a few cents beyond it, any time later), the stop (15% to 20% of the range height behind the range edge: 20% is run, the printed 15% is reachable with sf), the target (the last major swing of the last two days of 15-minute bars in the trade direction), the 3:1 reward/risk test and the 'already trending' exclusion; it prints no test results. (1) 'A few cents' is 3 cents beyond the range edge (buf). (2) 'Last major swing' = the most recent 15-minute bar of the two previous sessions whose high (low) is above (below) the highs (lows) of the two bars on each side; it is the target only if it lies beyond the entry, and the 3:1 test then applies; with no such swing the trade is taken with the tight trailing stop. (3) 'Tight trailing stop' = half the initial risk (entry minus stop) behind the best price since entry (tr), checked from the minute after entry, otherwise out at the last minute's close. (4) 'Already trending' = the first hour (09:30-10:30, twelve 5-minute bars) has no 5-minute swing high or no 5-minute swing low (a bar whose high/low is beyond both neighbours); such days are skipped. One trade a day, a buy-stop or sell-stop at range edge + 3 cents filled at the level or the minute's open when it opened through; the first side touched is taken, both in one minute = no trade; a stop and a target in one minute = the stop. US ETF minute bars (SPY) only, a declared ETF application of the book's liquid stocks and ETFs (R4 #340); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, needs_vix, notes, rules| StrategyDef { id, name, group, session: 0, dir, status: Status::Live, needs_volume: false, needs_vix, needs_series: &[], book: BOOK, notes, claim: None, rules };
    let mut v = vec![
        d(YEAR_END, "Year-end rally: November option expiration to December triple witching", "Cycles, Shocks, and Seasonality", "Long", false,
          "[2 counted unstated choices (#339/#400)] Entry at the close of the November expiration day; exit at the close of the December expiration day. No stop is printed and none is added. When the third Friday is a holiday, the session before it is used.",
          &["F|The year-end rally runs from coming out of November option expiration into December triple witching; funds then take profits (p.80)", "E|Buy at the close of the November option expiration day (p.80; fill: our choice)", "X|Sell at the close of the December triple witching day (p.80; fill: our choice)"]),
        d(QUARTER, "Quarter-end window dressing: the last four sessions plus the first of the new quarter", "Cycles, Shocks, and Seasonality", "Long", false,
          "[2 counted unstated choices (#339/#400)] The buy is at the close before the fourth-last session, so that session is held (Figure 4.6: the rally starts on the fourth trading day before quarter end); the sale is at the close of the first session of the new quarter. The book says averages and trendlines do not stop the markup, so there is no filter or stop. The session count uses the exchange calendar, known in advance.",
          &["F|Markup runs from the fourth trading day before quarter end through the first session of the new quarter; momentum, averages and trendlines are ignored (p.112-113)", "E|Buy at the close before the fourth-last session of March, June, September and December (p.112-113; fill: our choice)", "X|Sell at the close of the first session of the new quarter, before sentiment turns on the second (p.113; fill: our choice)"]),
        d(ROLL, "Triple-witching rollover: trade with the trend the day before the futures roll", "Cycles, Shocks, and Seasonality", "Long/Short", false,
          "[3 counted unstated choices (#339/#400)] The trend test (close against the 50-day EMA), the fill at the close (the book says the contract pulls into a low that day, which cannot be bought in advance) and the exit on expiration Friday are ours. Single contract months are not held; runs use the index, ETF or the continuous contract.",
          &["F|The index futures roll to the new month on the Thursday before expiration week; in an uptrend they often pull into a low the day before (p.86)", "E|On the Wednesday before that Thursday buy if the close is above the 50-day EMA, sell short if below; fill at the close (p.86; trend test and fill: our choices)", "X|Out at the close of the triple witching Friday (our choice: no exit is printed)"]),
        d(BOX, "Rock and a hard place: three sessions between the 50-day and 200-day EMA", "Market Entry", "Long", false,
          "[3 counted unstated choices (#339/#400)] 'Sideways' is three closes between the 200-day EMA below and the 50-day EMA above; the exit (first close under the 200-day EMA, else after 10 sessions) is ours. The buy stop is over the higher high of the two sessions before the order day and lives one session. Only the long side is printed.",
          &["F|Price sells off through the 50-day EMA, comes to rest at the 200-day EMA and grinds sideways for three sessions (p.167, Figure 7.1; PDF p.188)", "E|Buy stop above the two-day high; a gap above it fills at the open (p.167, Figure 7.1)", "X|Out at the first close below the 200-day EMA or at the close 10 sessions after entry (our choice: no exit is printed)"]),
        d(VIXB, "VIX breakdown from its 200-day EMA: buy the index", "Cycles, Shocks, and Seasonality", "Long", true,
          "[4 counted unstated choices (#339/#400)] 'Holds' is two sessions with the VIX low within 2% of its 200-day EMA and the close not below it; the breakdown must follow within 5 sessions; the fill is at the close; the sale is 5 sessions later. The average is computed on the VIX closes of the instrument's sessions (India VIX for Indian series).",
          &["F|VIX holds 200-day EMA support for two sessions (p.73-74, Figure 3.5 on bars; PDF p.94-95)", "E|Buy stocks at the close of the VIX breakdown below that average (p.73-74; fill: our choice)", "X|Out at the close 5 sessions later (our choice: no exit is printed)"]),
    ];
    v.push(StrategyDef { id: ID, name: "First Hour Range Breaks: stop-entry beyond the first-hour range, stop 20% of range height, swing target (3:1 test)", group: "Survivalist Trading Strategies", session: 0,
        dir: "Long/Short", status: Status::NotTestable("Held (REV-1216b, R4 #339/#468 a): the card is coded and checked, but the printed rule leaves at least 6 details unstated and each needs an invented value: (1) 'a few cents' = 3 cents; (2) 'the last major swing' = a 2-bar fractal on 15-minute bars; (3) 'a tight trailing stop' = 0.5 x the initial risk; (4) 'already trending / not swinging back and forth' = no 5-minute swing high or no 5-minute swing low in the first hour; (5) 'the last two days' = the two previous sessions (a same-day swing would be a different rule); (6) the swing-target trades are also flat at the close, which the book states only for the trailing case. Also chosen: 20% inside the printed 15-20%, one trade a day, first side touched. Code kept in books/fmstk.rs for release review; page 147-148."), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Calculate the height of the first hour range\"; the range is the high and low of the first hour (09:30-10:30); stocks already trending at the end of the first hour and not swinging back and forth should not be traded (p.147-148)",
            "E|\"Buy when price rallies above the high of the first hour range, or sell short when it falls under the range low. Add a few cents to the upper and lower end of the range\" (p.147)",
            "X|Stop \"15% to 20% under the high for a breakout, or above the low for a breakdown\" of the range height; target = \"the last major swing in that direction\" of the last two days of 15-minute bars, else \"a tight trailing stop and get out at the close\"; take the trade only if the profit is at least three times the risk (p.147-148)",
        ],
        notes: NOTE, claim: None });
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        ID => ("fmstk", "Farley First Hour Range Breaks", "first-hour range break, swing target"),
        YEAR_END => ("fmstk_season", "Farley calendar cycles", "year-end rally"),
        QUARTER => ("fmstk_season", "Farley calendar cycles", "quarter-end markup"),
        ROLL => ("fmstk_season", "Farley calendar cycles", "triple-witching rollover"),
        BOX => (BOX, "Rock and a hard place (Farley)", "between the 50 and 200 EMA"),
        VIXB => (VIXB, "VIX breakdown (Farley)", "VIX loses its 200 EMA"),
        _ => return None,
    })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        YEAR_END => return Some(vec![]),
        QUARTER => return Some(vec![p("before", "Sessions of the old quarter held (printed 4)", 4., 1., 8., 1.)]),
        ROLL => return Some(vec![p("trend", "Trend EMA, days (our choice)", 50., 10., 200., 10.)]),
        BOX => return Some(vec![p("box", "Sessions between the averages (printed 3)", 3., 2., 6., 1.), p("hold", "Sessions held after entry (our choice)", 10., 1., 40., 1.)]),
        VIXB => return Some(vec![p("near", "VIX low within this % of its 200 EMA counts as support (our choice)", 2., 0., 5., 0.5), p("within", "Sessions from support to breakdown (our choice)", 5., 1., 20., 1.), p("hold", "Sessions held (our choice)", 5., 1., 40., 1.)]),
        ID => {}
        _ => return None,
    }
    Some(vec![p("buf", "Entry buffer beyond the range, dollars (a few cents: 0.03)", 0.03, 0.01, 0.10, 0.01), p("sf", "Stop as a fraction of the range height (printed 0.15 to 0.20)", 0.20, 0.15, 0.20, 0.025),
              p("rr", "Minimum reward/risk (printed 3)", 3., 1., 5., 0.5), p("tr", "Tight trailing stop as a fraction of the initial risk", 0.5, 0.25, 1., 0.25)])
}

/// (first minute index, last minute index) of the n-minute bars of the session, counted from the open
fn slots(mins: &[Bar1], open: u16, n: u16) -> Vec<(usize, usize)> {
    let mut bars: Vec<(usize, usize)> = Vec::new();
    let mut slot = u16::MAX;
    for (j, b) in mins.iter().enumerate() {
        let s = (b.m - open) / n;
        if s != slot { slot = s; bars.push((j, j)); } else { bars.last_mut().unwrap().1 = j; }
    }
    bars
}
fn hl(mins: &[Bar1], (a, z): (usize, usize)) -> (f64, f64) {
    (mins[a..=z].iter().map(|b| b.h).fold(f64::MIN, f64::max), mins[a..=z].iter().map(|b| b.l).fold(f64::MAX, f64::min))
}

/// EMA seeded with the simple mean of the first n values; NaN inputs are skipped (the average carries over).
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let (mut sum, mut k, mut e) = (0., 0usize, f64::NAN);
    v.iter().map(|&q| {
        if q.is_finite() {
            if k < n { sum += q; k += 1; if k == n { e = sum / n as f64; } } else { e += (q - e) * 2. / (n as f64 + 1.); }
        }
        e
    }).collect()
}
fn ymd(d: &str) -> (u32, u32) { (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }
fn third_friday(d: &str) -> u32 { 1 + (4 - super::sctraub::weekday(&format!("{}-01", &d[..7]))).rem_euclid(7) as u32 + 14 }
/// Bar i is the session of calendar day `day` of its month, or the last one before it (holiday).
fn is_day(x: &Ctx, i: usize, day: u32) -> bool {
    let d = ymd(&x.r[i].date).1;
    d == day || (d < day && d + 4 > day && x.r.get(i + 1).is_some_and(|n| n.date[..7] != x.r[i].date[..7] || ymd(&n.date).1 > day))
}
fn last_of_quarter(x: &Ctx, i: usize) -> bool {
    ymd(&x.r[i].date).0 % 3 == 0 && x.r.get(i + 1).is_some_and(|n| n.date[..7] != x.r[i].date[..7])
}

fn daily(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (o, h, c) = (&x.o, &x.h, &x.c);
    let ma = match id { ROLL => ema(c, g("trend", 50.).round().max(2.) as usize), BOX => ema(c, 200), VIXB => ema(&x.vix.close, 200), _ => vec![] };
    let e50 = if id == BOX { ema(c, 50) } else { vec![] };
    let n = |k: &str, d: f64| g(k, d).round().max(1.) as usize;
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for i in from.max(8)..=to {
        let (m, _) = ymd(&x.r[i].date);
        if let Some(t) = cur.take() {
            let e = t.legs[0].i;
            let why = match id {
                YEAR_END => (m == 12 && is_day(x, i, third_friday(&x.r[i].date))).then_some("December triple witching (close)"),
                QUARTER => last_of_quarter(x, i - 1).then_some("first session of the new quarter (close)"),
                ROLL => is_day(x, i, third_friday(&x.r[i].date)).then_some("triple witching Friday (close)"),
                BOX if c[i] < ma[i] => Some("close below the 200 EMA"),
                _ => (i >= e + n("hold", if id == BOX { 10. } else { 5. })).then_some("holding period (close)"),
            };
            match why { Some(w) => out.push(finish(t, i, c[i], i, w)), None => cur = Some(t) }
            continue;
        }
        let at_close = |dir: f64| Some(new_trade(dir, i, c[i], "close", i));
        cur = match id {
            YEAR_END if i < to && m == 11 && is_day(x, i, third_friday(&x.r[i].date)) => at_close(1.),
            QUARTER => {
                // the calendar (where the quarter ends) is known in advance; no price after bar i is read
                let k = n("before", 4.);
                if i < to && i + k < x.r.len() && last_of_quarter(x, i + k) { at_close(1.) } else { None }
            }
            ROLL if i < to && m % 3 == 0 && is_day(x, i, third_friday(&x.r[i].date) - 9) => {
                if c[i] > ma[i] { at_close(1.) } else if c[i] < ma[i] { at_close(-1.) } else { None }
            }
            BOX => {
                let k = n("box", 3.);
                let buy = h[i - 1].max(h[i - 2]);
                if i > k && (i - k..i).all(|j| c[j] > ma[j] && c[j] < e50[j]) && h[i] >= buy {
                    let (px, kind) = if o[i] > buy { (o[i], "open") } else { (buy, "stop") };
                    let t = new_trade(1., i, px, kind, i - 1);
                    if c[i] < ma[i] { out.push(finish(t, i, c[i], i, "close below the 200 EMA")); None } else { Some(t) }
                } else { None }
            }
            VIXB if i < to => {
                let (v, low, near) = (&x.vix.close, &x.vix.low, 1. + g("near", 2.) / 100.);
                let holds = |j: usize| low[j] <= ma[j] * near && v[j] >= ma[j];
                let mut found = false;
                if v[i] < ma[i] {
                    for j in (i.saturating_sub(n("within", 5.)).max(1)..i).rev() {
                        if holds(j) && holds(j - 1) { found = true; break; }
                        if v[j] < ma[j] { break; }
                    }
                }
                if found { at_close(1.) } else { None }
            }
            _ => None,
        };
    }
    mark_open(&mut out, cur, x, to);
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if DAILY.contains(&id) { return Some(daily(id, x, from, to, p)); }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (buf, sf, rr, tr) = (g("buf", 0.03), g("sf", 0.20), g("rr", 3.), g("tr", 0.5));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from.max(2)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let open = session_open(ticker, date);
        let day = |d: &str| -> Option<Vec<Bar1>> { let v: Vec<Bar1> = mm.day(d)?.into_iter().filter(|b| b.m >= open).collect(); if v.is_empty() { None } else { Some(v) } };
        let Some(mins) = day(date) else { continue };
        let first: Vec<usize> = (0..mins.len()).filter(|&j| mins[j].m < open + 60).collect();
        let Some(&fe) = first.last() else { continue };
        if mins[fe].m < open + 55 { continue; } // the first hour must be complete
        let (hi, lo) = hl(&mins, (0, fe));
        let h = hi - lo;
        if h <= 0. { continue; }
        // trending filter: 5-minute swing high and swing low inside the first hour
        let b5 = slots(&mins[..=fe], open, 5);
        let (mut sh, mut sl) = (false, false);
        for k in 1..b5.len().saturating_sub(1) {
            let (hk, lk) = hl(&mins, b5[k]); let (hp, lp) = hl(&mins, b5[k - 1]); let (hn, ln) = hl(&mins, b5[k + 1]);
            if hk > hp && hk > hn { sh = true; }
            if lk < lp && lk < ln { sl = true; }
        }
        if !(sh && sl) { continue; }
        // 15-minute swing highs/lows of the two previous sessions, oldest first (2-bar fractal inside each session)
        let mut swh: Vec<f64> = Vec::new(); let mut swl: Vec<f64> = Vec::new();
        let mut ok = true;
        for back in [2usize, 1] {
            let Some(pm) = day(&x.r[i - back].date) else { ok = false; break };
            let b15 = slots(&pm, open, 15);
            for k in 2..b15.len().saturating_sub(2) {
                let (hk, lk) = hl(&pm, b15[k]);
                let nb: Vec<(f64, f64)> = [k - 2, k - 1, k + 1, k + 2].iter().map(|&q| hl(&pm, b15[q])).collect();
                if nb.iter().all(|&(a, _)| hk > a) { swh.push(hk); }
                if nb.iter().all(|&(_, b)| lk < b) { swl.push(lk); }
            }
        }
        if !ok { continue; }
        let (up, dn) = (hi + buf, lo - buf);
        // first touch after the first hour
        let mut entry: Option<(usize, f64, f64)> = None; // (minute, dir, fill)
        for j in fe + 1..mins.len() {
            let (bu, bd) = (mins[j].h >= up, mins[j].l <= dn);
            if bu && bd { break; }
            if bu { entry = Some((j, 1., mins[j].o.max(up))); break; }
            if bd { entry = Some((j, -1., mins[j].o.min(dn))); break; }
        }
        let Some((f, dir, ep)) = entry else { continue };
        let stop = if dir > 0. { hi - sf * h } else { lo + sf * h };
        let risk = (ep - stop) * dir;
        if risk <= 0. { continue; }
        let swing = if dir > 0. { swh.last().copied().filter(|&s| s > ep) } else { swl.last().copied().filter(|&s| s < ep) };
        if let Some(t) = swing { if (t - ep) * dir < rr * risk { continue; } }
        let mut best = ep;
        let mut st = stop;
        let mut done: Option<(f64, &str)> = None;
        // the entry minute is tested too (REV-1216b): adverse level first, then the target; inside the entry minute the stop fills at its level
        for (q, b) in mins[f..].iter().enumerate() {
            let em = q == 0;
            let (hs, ht) = if dir > 0. { (b.l <= st, swing.map_or(false, |t| b.h >= t)) } else { (b.h >= st, swing.map_or(false, |t| b.l <= t)) };
            if hs { done = Some((if em { st } else if dir > 0. { b.o.min(st) } else { b.o.max(st) }, "stop")); break; }
            if ht { let t = swing.unwrap(); done = Some((if em { t } else if dir > 0. { b.o.max(t) } else { b.o.min(t) }, "target")); break; }
            if swing.is_none() {
                best = if dir > 0. { best.max(b.h) } else { best.min(b.l) };
                let trail = best - dir * tr * risk;
                if (trail - st) * dir > 0. { st = trail; }
            }
        }
        let (xp, why) = match done { Some((px, w)) => (px, w), None => (mins[mins.len() - 1].c, "day end") };
        out.push(day_trade(dir, i, ep, i, xp, why, "stop", false));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn fmstk_daily_calendar_cards() {
        let r = super::super::sctraub::tests::bars(800);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(YEAR_END, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2 && &t[0].legs[0].px == &x.c[t[0].legs[0].i] && r[t[0].legs[0].i].date == "2001-11-16" && r[t[0].exit_i].date == "2001-12-21", "{t:?}");
        let q = run(QUARTER, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(r[q[0].legs[0].i].date == "2001-03-26" && r[q[0].exit_i].date == "2001-04-02", "{q:?}");
        let w = run(ROLL, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(w.iter().all(|t| r[t.legs[0].i].date[8..] < *"14" && t.exit_i > t.legs[0].i), "{w:?}");
    }
    use super::*;
    #[test]
    fn fmstk_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
