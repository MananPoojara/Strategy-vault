//! William O'Neil, "How to Make Money Selling Stocks Short" (book id `oneils`, catalogue row D037876), short selling template pp.161-163, 194-195, 202, 217-223, 239-247:
//! sell short a former leader at least 5-7 months after its absolute peak when, after the first high-volume break below the 50-day average and then three to four rallies back
//! above it, the stock breaks the 50-day average again on increased volume ("the first high-volume turn to the downside is your signal to sell short", p.240). Stop a little under
//! the 8 percent long-side limit (p.194-195), cover at 20-30 percent profit (p.223). Lane K6 (16 Dec 2026), reference authors/conv-1214/K6/oneils_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "oneils";
const ID: &str = "oneils_short_50dma";
pub const MARKET: &str = "oneils_market";
/// Row 956: follow-through days of SPY (1.0, else 0.0), built once by main.rs with the market card's defaults.
pub const FTD: &str = "ONEILS_FTD";
/// Row 1529: 1.0 while the SPY market card is in cash, built the same way.
pub const BEAR: &str = "ONEILS_BEAR";

const MARKET_NOTE: &str = "UNVERIFIED (R4 #1059, D037876 pp.61-84). Printed: three, four or five distribution days (volume up on the day before, very little or no price progress) in two to four weeks: raise cash; turn bullish again on a follow-through day, the 4th to 10th day of an attempted rally, the index up 1.7 % or more on volume above the day before. Printed ranges, set as options: 4 days (3-5) in 20 sessions (10-20). Labelled choices, not in the book: (1) the index is the instrument the card runs on (one, not 'at least one of the major indexes'); (2) 'very little progress' = a close up 0.1 % or less; (3) a rally attempt starts at the first close above the day before (that day is day 1), is cancelled by a low under the lowest low since the sell signal, and lapses after day 10, the next up close starting a new one; (4) the count of distribution days starts again from zero after each signal. The test starts in the market. Long or cash, no costs, no interest on cash. No result is compared. Option edition=4 (How to Make Money in Stocks, 4th ed., pp.216-228, R4 #1166): a distribution day is volume up with a fall over 0.2 % or stalling, read as a rise under half of the rise the day before (the 'very little progress' option is then not used); follow-through from day 4, gain over 1.5 %, volume up, no last day. Option two=1 (with edition=4, p.217-218): half is sold at the distribution count, the rest at the first failing sign on rally day 3, 4 or 5 (up on lower volume; stalling; on day 5 less than half of the drop from the highest high recovered). Our choices: the size of the first part, stalling, when the half recovery is judged.";

/// (in the market after each bar, follow-through days).
pub fn market(l: &[f64], c: &[f64], v: &[f64], days: usize, window: usize, progress: f64) -> (Vec<i8>, Vec<bool>) {
    let (mut state, mut ftd) = (vec![1i8; c.len()], vec![false; c.len()]);
    let (mut out, mut low, mut day1) = (false, f64::MAX, None::<usize>);
    let mut dist: Vec<usize> = vec![];
    for i in 1..c.len() {
        let (chg, more) = (c[i] / c[i - 1] - 1., v[i] > v[i - 1]);
        if !out {
            if more && chg <= progress { dist.push(i); }
            dist.retain(|&d| i - d < window);
            if dist.len() >= days { out = true; low = l[i]; day1 = None; dist.clear(); }
        } else {
            let under = l[i] < low;
            if under { low = l[i]; day1 = None; }
            match day1 {
                Some(d) if i - d + 1 >= 4 && chg >= 0.017 && more => { out = false; ftd[i] = true; day1 = None; }
                Some(d) if i - d + 1 >= 10 => day1 = None, // lapsed
                Some(_) => {}
                None if chg > 0. => day1 = Some(i),
                None => {}
            }
        }
        state[i] = i8::from(!out);
    }
    (state, ftd)
}

/// 4th edition (row 2098): 2 = invested, 1 = half (only with `two`, row 2111), 0 = cash, after each bar.
pub fn market4(h: &[f64], l: &[f64], c: &[f64], v: &[f64], days: usize, window: usize, two: bool) -> Vec<u8> {
    let mut state = vec![2u8; c.len()];
    let (mut now, mut low, mut top, mut day1) = (2u8, f64::MAX, f64::MIN, None::<usize>);
    let mut dist: Vec<usize> = vec![];
    for i in 1..c.len() {
        let (chg, more) = (c[i] / c[i - 1] - 1., v[i] > v[i - 1]);
        let prev = if i > 1 { c[i - 1] / c[i - 2] - 1. } else { 0. };
        let stall = prev > 0. && chg < prev / 2.;
        if now == 2 {
            top = top.max(h[i]).max(h[i - 1]);
            if more && (chg < -0.002 || (chg >= 0. && stall)) { dist.push(i); }
            dist.retain(|&d| i - d < window);
            if dist.len() >= days { now = if two { 1 } else { 0 }; low = l[i]; day1 = None; dist.clear(); }
        } else {
            if l[i] < low { low = l[i]; day1 = None; }
            if day1.is_none() && chg > 0. { day1 = Some(i); }
            if let Some(n) = day1.map(|d| i - d + 1) {
                if n >= 4 && chg > 0.015 && more {
                    now = 2; top = h[i]; day1 = None;
                } else if now == 1 && (3..=5).contains(&n) && ((chg > 0. && v[i] < v[i - 1]) || stall || (n == 5 && c[i] < (low + top) / 2.)) {
                    now = 0;
                }
            }
        }
        state[i] = now;
    }
    state
}

/// Trades of a 2 / 1 / 0 state: half out on 2 -> 1; a buy-back from half is a new full trade at the same price.
/// A window that starts in the half state waits for the next full signal.
fn stepped(x: &Ctx, state: &[u8], from: usize, to: usize, next_open: bool) -> Vec<Trade> {
    let (mut out, mut cur) = (vec![], None::<Trade>);
    let kind = if next_open { "open" } else { "close" };
    // a trade with a half sold needs the other half in the ledger too, and exit_px is the average of both
    let end = |mut t: Trade, k: usize, px: f64, why: &str| {
        let px = match t.exits.first() {
            Some(&(_, h, _)) => { t.exits.push((k, px, 0.5)); (h + px) / 2. }
            None => px,
        };
        t.exit_i = k; t.exit_px = px; t.reason = why.into(); t
    };
    let mut was = 0u8;
    for i in from..=to {
        let want = state[i];
        if want == was { continue; }
        let (k, px) = if !next_open { (i, x.c[i]) } else if i < to { (i + 1, x.o[i + 1]) } else { break };
        if want == 1 { if let Some(t) = cur.as_mut() { t.exits.push((k, px, 0.5)); } }
        else {
            if let Some(t) = cur.take() { out.push(end(t, k, px, if want == 0 { "market signal" } else { "follow-through: bought back" })); }
            if want == 2 { cur = Some(Trade { dir: 1., legs: vec![Leg { i: k, px, w: 1. }], exit_i: k, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] }); }
        }
        was = want;
    }
    if let Some(t) = cur { let mut t = end(t, to, x.c[to], "open"); t.open = true; out.push(t); }
    out
}

const NOTE: &str = "[Stated rule, audit read D037876 rules_found; 4 counted unstated details (#339/#400, audit verdict wins #474)] (1) 'high volume / increased volume' break = volume above its own 50-day average; (2) a rally = a close above the 50-day average after a close below it, and the count restarts only when the stock makes a new absolute high: after a covered short the next high-volume break is shorted again, as the book says to keep watching a stock that stopped one out (pp.267-268); (3) 'former leader' = a rise of at least 100 percent from the lowest close in the 252 days before the peak to the peak close (the screen is a reading, the peak date itself is objective); (4) the general-market bear-trend filter is NOT applied (the book gives distribution days and follow-through days but no single on/off rule), so every qualifying break is shorted. Labelled, not counted: absolute peak = highest close so far; 5 months = 105 sessions; stop 7 percent (inside 'a little less than 8 percent') and target 20 percent (inside 20-30 percent) checked on the high and low of each later bar, a gap through a level fills at the open, stop first when one bar touches both; entry at the close of the breaking bar. The panic cover on the VIX (pp.198-200) is an option, off by default; the follow-through-day cover (p.83, 196-197) is an option too, off by default, read on SPY with the definition of the oneils_market card. The book prints hindsight model cases only, no backtest table.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "O'Neil short sale: former leader breaks the 50-day average on volume after 3-4 rallies above it", group: "O'Neil · How to Make Money Selling Stocks Short", session: 0, dir: "Short", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[FTD, BEAR], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|\"After the stock rallies two to four times back above its 50-day moving average, the proper time and price point to execute the short sale will present itself ... the first high-volume turn to the downside is your signal to sell short.\" (p.239-240); at least 5-7 months after the absolute peak (p.163, 222); \"stick to those short sale candidates that have put in three to four rallies or more\" (p.246-247).",
            "X|Loss limit \"a little less than the normal eight percent\" (p.194-195, read as 7 percent); \"Set 20-30% profit objectives\" (p.223, read as 20 percent).",
        ] },
    StrategyDef { id: MARKET, name: "O'Neil market rule: cash after 3-5 distribution days, back in on a follow-through day", group: "O'Neil · market direction", session: 0, dir: "Long", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, notes: MARKET_NOTE, claim: None, rules: &[
            "X|\"when three, four or five of these begin to show up in a two- to four-week period, it's time to start raising cash\" (p.61)",
            "E|\"anytime from the fourth to the tenth day of the attempted rally when at least one of the major indexes is up 1.7% or more on increasing volume from the prior day\" (p.83)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("oneils", "O'Neil short selling", "50-day break after 3-4 rallies")), MARKET => Some((MARKET, "O'Neil market direction", "distribution days and follow-through day")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == MARKET { return Some(vec![
        p("days", "Distribution days that move to cash (printed 3-5)", 4., 3., 5., 1.),
        p("window", "Sessions the distribution days are counted in (printed 2-4 weeks)", 20., 10., 20., 5.),
        p("progress", "'Very little progress': largest rise of a distribution day, percent (our choice)", 0.1, 0., 0.5, 0.1),
        p("edition", "0 = short-selling book (default); 4 = How to Make Money in Stocks, 4th ed.", 0., 0., 4., 4.),
        p("two", "4th edition only: 1 = sell half at the count, the rest at the first failing rally", 0., 0., 1., 1.),
        crate::connors::fill_param()]); }
    if id != ID { return None; }
    Some(vec![
        p("rallies", "Rallies back above the 50-day average before the short (printed 3-4)", 3., 2., 5., 1.),
        p("stop", "Stop, percent above entry (printed a little under 8)", 7., 3., 8., 1.),
        p("target", "Profit objective, percent (printed 20-30)", 20., 15., 30., 1.),
        p("months", "Minimum sessions after the peak (printed 5-7 months, 21 per month)", 105., 40., 147., 1.),
        p("leader", "Former leader: minimum rise to the peak, percent", 100., 50., 300., 10.),
        p("undercut", "Cover as price reaches the lowest low of this many sessions before the break (pp.264-266; the look-back is our choice; 0 = off)", 0., 0., 120., 5.),
        p("vix", "Cover when the VIX closes above this level (printed 40 for the CBOE VIX, pp.198-200; 0 = off)", 0., 0., 60., 5.),
        p("ftd", "1 = cover all shorts on a follow-through day of SPY (p.83, 196-197; US stocks only; rally start and index are our choices)", 0., 0., 1., 1.),
        p("late", "Latest short, sessions after the peak (row 1529: 8-12 weeks = 60; 0 = off)", 0., 0., 250., 5.),
        p("bear", "1 = short only while the SPY market card is in cash (row 1529; US stocks)", 0., 0., 1., 1.),
        p("minvol", "Minimum 50-day average volume, million shares (row 1530: printed 1-2; 0 = off)", 0., 0., 5., 0.5),
        p("thirds", "1 = cover thirds 3, 5 and 7 percent above entry instead of the one stop (row 1531)", 0., 0., 1., 1.),
        p("pivot", "1 = cover on an upside pocket pivot (row 1532)", 0., 0., 1., 1.),
        p("trail", "1 = trail with the nearest average overhead of 20, 50, 200 (row 1534)", 0., 0., 1., 1.),
        p("rally", "1 = short a light-volume rally into the 20- or 50-day average after a heavy-volume break, no rally count (row 1539)", 0., 0., 1., 1.),
        crate::connors::fill_param(),
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != MARKET) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    if id == MARKET {
        if g("edition", 0.) > 2. {
            let state = market4(&x.h, &x.l, &x.c, &vol, g("days", 4.) as usize, g("window", 20.) as usize, g("two", 0.) > 0.5);
            return Some(stepped(x, &state, from, to, !crate::connors::at_close(p)));
        }
        let (state, _) = market(&x.l, &x.c, &vol, g("days", 4.) as usize, g("window", 20.) as usize, g("progress", 0.1) / 100.);
        return Some(crate::books::rbtie::target_trades(x, &state, from, to, !crate::connors::at_close(p), "distribution days / follow-through day"));
    }
    let ftd = x.extra.get(FTD).filter(|_| g("ftd", 0.) > 0.5 && x.native_market != Some(crate::baskets::Market::India));
    let (need, stop, tgt, minb, lead) = (g("rallies", 3.).round() as usize, g("stop", 7.) / 100., g("target", 20.) / 100., g("months", 105.).round() as usize, g("leader", 100.) / 100.);
    let (back, panic) = (g("undercut", 0.).round() as usize, g("vix", 0.));
    let on = |k: &str| g(k, 0.) > 0.5;
    let (late, minvol, rally, thirds) = (g("late", 0.).round() as usize, g("minvol", 0.) * 1e6, on("rally"), on("thirds"));
    let bear = on("bear").then(|| x.extra.get(BEAR));
    let n = to + 1;
    let sma = |v: &[f64], k: usize, w: usize| -> f64 { if k + 1 < w { return f64::NAN; } let s = &v[k + 1 - w..=k]; if s.iter().any(|a| !a.is_finite()) { f64::NAN } else { s.iter().sum::<f64>() / w as f64 } };
    let mut out = Vec::new();
    let (mut peak, mut peak_i) = (f64::MIN, 0usize);
    let mut rallies = 0usize; let mut broke = false; let mut armed = false;
    let mut i = 1;
    while i < n {
        if x.c[i] > peak { peak = x.c[i]; peak_i = i; rallies = 0; broke = false; armed = false; }
        let (m, m0) = (sma(&x.c, i, 50), sma(&x.c, i - 1, 50));
        if m.is_finite() && m0.is_finite() && peak_i < i {
            let up = x.c[i] > m && x.c[i - 1] <= m0; // close crosses above the 50-day average
            let dn = x.c[i] < m && x.c[i - 1] >= m0; // close crosses below it
            if up && broke { rallies += 1; }
            let vavg = sma(&vol, i, 50);
            let hv = vavg.is_finite() && vol[i] > vavg;
            if dn && hv { armed = true; }
            let signal = if rally {
                armed && x.c[i] > x.c[i - 1] && vol[i] < vavg && [sma(&x.c, i, 20), m].iter().any(|&a| x.h[i] >= a && x.c[i] < a)
            } else {
                dn && broke && rallies >= need && hv
            };
            let allowed = (late == 0 || i - peak_i <= late) && (minvol == 0. || vavg >= minvol)
                && bear.is_none_or(|s| s.is_some_and(|s| s[i] == 1.));
            if signal && allowed && i - peak_i >= minb && i >= from {
                    let lo = (peak_i.saturating_sub(252)..=peak_i).map(|k| x.c[k]).fold(f64::MAX, f64::min);
                    if peak / lo - 1. >= lead {
                        let (ei, e) = if crate::connors::at_close(p) { (i, x.c[i]) } else { match crate::connors::next_real(x, i, to) { Some(j) => (j, x.o[j]), None => break } };
                        let stops: Vec<f64> = if thirds { vec![e * 1.03, e * 1.05, e * 1.07] } else { vec![e * (1. + stop)] };
                        let tp = e * (1. - tgt);
                        let part = 1. / stops.len() as f64;
                        let (mut done, mut exits) = (0usize, Vec::new());
                        // the average trailed: the lowest of 20 / 50 / 200 above the signal close, else the 20-day
                        let len = [20, 50, 200].into_iter().map(|w| (sma(&x.c, i, w), w)).filter(|a| a.0 > x.c[i]).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(20, |a| a.1);
                        let mut trig = f64::NAN;
                        // prior low: a second cover level, only when it still lies below the entry
                        let low = if back > 0 { (i.saturating_sub(back)..i).map(|k| x.l[k]).fold(f64::MAX, f64::min) } else { f64::MAX };
                        let (cover, what) = if low < e && low > tp { (low, "prior low") } else { (tp, "target") };
                        let mut ex: Option<(usize, f64, &str)> = None;
                        for j in (if ei == i { i + 1 } else { ei })..n {
                            // stops first, at the open and then inside the bar; each takes one part, the last one ends the trade
                            let mut hit = |px_of: &dyn Fn(f64) -> Option<f64>, done: &mut usize| {
                                while *done < stops.len() {
                                    let Some(px) = px_of(stops[*done]) else { break };
                                    *done += 1;
                                    if *done == stops.len() { return Some(px); }
                                    exits.push((j, px, part));
                                }
                                None
                            };
                            if let Some(q) = hit(&|s| (x.o[j] >= s).then_some(x.o[j]), &mut done) { ex = Some((j, q, "stop")); break; }
                            if x.o[j] <= cover { ex = Some((j, x.o[j], what)); break; }
                            if let Some(q) = hit(&|s| (x.h[j] >= s).then_some(s), &mut done) { ex = Some((j, q, "stop")); break; }
                            if x.o[j] > trig { ex = Some((j, x.o[j], "average trail")); break; }
                            if x.h[j] > trig { ex = Some((j, trig, "average trail")); break; }
                            if x.l[j] <= cover { ex = Some((j, cover, what)); break; }
                            if on("trail") {
                                let a = sma(&x.c, j, len);
                                if x.c[j] > a { if trig.is_nan() { trig = x.h[j]; } } else { trig = f64::NAN; }
                            }
                            let pocket = on("pivot") && j >= 10 && x.c[j] > x.c[j - 1] && vol[j] >= (j - 10..j).filter(|&k| k > 0 && x.c[k] < x.c[k - 1]).map(|k| vol[k]).fold(0., f64::max);
                            let why = if panic > 0. && x.vix.close.get(j).is_some_and(|v| *v > panic) { Some("VIX panic") } else if ftd.is_some_and(|f| f[j] == 1.) { Some("follow-through day") } else if pocket { Some("pocket pivot") } else { None };
                            if let Some(why) = why {
                                // R4 #838: read on the close, filled at the next open unless the at-close fill is chosen; no next bar = stays open
                                if crate::connors::at_close(p) { ex = Some((j, x.c[j], why)); } else if let Some(k) = crate::connors::next_real(x, j, to) { ex = Some((k, x.o[k], why)); }
                                break;
                            }
                        }
                        let (xi, mut xp, why, open) = match ex { Some((j, q, w)) => (j, q, w, false), None => (to, x.c[to], "open", true) };
                        if !exits.is_empty() {
                            exits.push((xi, xp, 1. - part * exits.len() as f64));
                            xp = exits.iter().map(|q| q.1 * q.2).sum();
                        }
                        if xi > i { out.push(Trade { dir: -1., legs: vec![Leg { i: ei, px: e, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: if ei == i { "close" } else { "open" }, signal_i: i, open, exits }); }
                        i = xi + 1; continue; // R4 #893 (2), pp.267-268: the stock stays a candidate, the count starts again only at a new high
                    }
            }
            if dn { broke = true; } // the first (or a later) break below the 50-day average
        }
        i += 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// R4 #893 (2), D037876 pp.267-268: after a trade the next high-volume break is shorted again; the rallies are not counted anew.
    #[test]
    fn a_second_short_needs_no_new_count() {
        let c: Vec<f64> = (0..700).map(|i| if i <= 260 { 100. + i as f64 } else { let t = (i - 260) as f64; (360. - 0.35 * t) * (1. + 0.06 * (t * std::f64::consts::TAU / 40.).sin()) }).map(|v: f64| v.min(360.)).collect();
        let r: Vec<crate::Row> = c.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 336, (i / 28) % 12 + 1, i % 28 + 1), open: c, high: c * 1.001, low: c * 0.999, close: c, volume: Some(1000. + i as f64) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2 && t[1].signal_i - t[0].exit_i <= 40, "{:?}", t.iter().map(|t| (t.signal_i, t.exit_i)).collect::<Vec<_>>());
    }
    /// Invented bars: four down days on rising volume sell; day 4 of the rally, up 2 % on more volume, buys back.
    #[test]
    fn distribution_sells_and_a_fourth_day_follow_through_buys() {
        let c = [100., 99., 98., 97., 96., 96.5, 96.6, 96.7, 98.8, 99.];
        let v = [10., 11., 12., 13., 14., 5., 5., 5., 9., 9.];
        let (state, ftd) = market(&c, &c, &v, 4, 20, 0.001);
        assert_eq!(state, vec![1, 1, 1, 1, 0, 0, 0, 0, 1, 1]);
        assert_eq!(ftd.iter().position(|&f| f), Some(8));
    }
    /// Invented bars: four falls on rising volume sell half, a low-volume rally day 3 sells the rest, a +2 % day 4+ buys back.
    #[test]
    fn fourth_edition_sells_in_two_steps() {
        let c = [100., 99., 98., 97., 96., 96.5, 97., 97.5, 99.5];
        let v = [10., 11., 12., 13., 14., 15., 16., 9., 20.];
        assert_eq!(market4(&c, &c, &c, &v, 4, 20, true), vec![2, 2, 2, 2, 1, 1, 1, 0, 2]);
        assert_eq!(market4(&c, &c, &c, &v, 4, 20, false), vec![2, 2, 2, 2, 0, 0, 0, 0, 2]);
        // every two-step trade, closed, bought back or still open, has a complete scale-out ledger
        let r: Vec<crate::Row> = c.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open: c, high: c, low: c, close: c, volume: Some(v[i]) }).collect();
        let x = Ctx::new(&r, &r, &r);
        for state in [[2, 2, 1, 1, 0, 2, 2, 2, 2], [2, 2, 1, 1, 2, 2, 1, 1, 1]] {
            crate::trade_validation::check_structure(&stepped(&x, &state, 0, 8, true), 0, 8).unwrap();
        }
    }
    #[test]
    fn panic_and_prior_low_covers_end_the_trade_earlier() {
        let c: Vec<f64> = (0..700).map(|i| if i <= 260 { 100. + i as f64 } else { let t = (i - 260) as f64; (360. - 0.35 * t) * (1. + 0.06 * (t * std::f64::consts::TAU / 40.).sin()) }).map(|v: f64| v.min(360.)).collect();
        let r: Vec<crate::Row> = c.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 336, (i / 28) % 12 + 1, i % 28 + 1), open: c, high: c * 1.001, low: c * 0.999, close: c, volume: Some(1000. + i as f64) }).collect();
        let vix: Vec<crate::Row> = r.iter().map(|b| crate::Row { close: 41., ..b.clone() }).collect();
        let x = Ctx::new(&r, &r, &vix);
        let base = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for k in ["vix", "undercut"] {
            let t = run(ID, &x, 0, r.len() - 1, &Params::from([(k.into(), 40.)])).unwrap();
            assert!(t[0].exit_i <= base[0].exit_i && (k != "vix" || t[0].exit_i == base[0].signal_i + 2), "{k}");
        }
    }
    /// Row 1531: the thirds are covered in three pieces whose fractions add to one; the other options run.
    #[test]
    fn short_variants_run_and_thirds_add_to_one() {
        let c: Vec<f64> = (0..700).map(|i| if i <= 260 { 100. + i as f64 } else { let t = (i - 260) as f64; (360. - 0.35 * t) * (1. + 0.06 * (t * std::f64::consts::TAU / 40.).sin()) }).map(|v: f64| v.min(360.)).collect();
        let r: Vec<crate::Row> = c.iter().enumerate().map(|(i, &c)| crate::Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 336, (i / 28) % 12 + 1, i % 28 + 1), open: c, high: c * 1.04, low: c * 0.999, close: c, volume: Some(if i % 40 > 20 { 2000. } else { 500. } + (i % 7) as f64) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let go = |k: &str| run(ID, &x, 0, r.len() - 1, &Params::from([(k.to_string(), 1.)])).unwrap();
        let third = go("thirds");
        assert!(third.iter().any(|t| !t.exits.is_empty()));
        assert!(third.iter().filter(|t| !t.exits.is_empty()).all(|t| (t.exits.iter().map(|e| e.2).sum::<f64>() - 1.).abs() < 1e-9));
        assert!(!go("rally").is_empty());
        for k in ["pivot", "trail"] { go(k); }
    }
    /// REV-1216l: the former-leader rule is admitted on actual stocks only, never on an index or ETF.
    #[test]
    fn admitted_on_native_stocks_only() {
        let d = catalogue().remove(0);
        assert!(crate::instrument_policy::check(&d, "SPX", false).is_some());
        assert!(crate::instrument_policy::check(&d, "SPY", false).is_some());
        assert!(crate::instrument_policy::check(&d, "basket:us_sp500:CSCO", true).is_none());
    }
}
