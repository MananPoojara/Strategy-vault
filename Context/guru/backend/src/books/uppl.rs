//! Floyd Upperman, 'Commitments of Traders: Strategies for Tracking the Market and Trading Profitably' (Wiley 2006; research share copy), ch.6 'Plunger Patterns',
//! printed pp.82-85 (pdf p.103-105) and the 18-day moving average two-day rule (pdf p.66, p.111-112). Book id `uppl`.
//! Lane K4 (catalogue-1214, D057227; lead audit 16 Dec 2026 found the rule). The COT-based IMPA system is not coded. Independent reference authors/catalog-1214/k4/uppl_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "uppl";
const ID: &str = "uppl_plunger";
const MA18: &str = "uppl_ma18";
const PULL: &str = "uppl_pullback";
const WDAY: &str = "uppl_weekday";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book shows plunger patterns on daily futures charts (S&P, wheat, copper, 10-year notes, hogs); here the price-only pattern runs on daily bars of actual stocks, ETFs and indices (US and NSE); the book's COT-based IMPA method is not coded (R4 #340). uppl_ma18, uppl_pullback and uppl_weekday are the same book's 18-day rule and weekday bias (R4 #1057), on the same bars.",
    basis: "Floyd Upperman, Commitments of Traders ch.6 printed pp.82-85 and the 18-day two-day rule; independent check authors/catalog-1214/k4/uppl_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints (pdf p.103-105): a forward plunger = the market meets or exceeds its 10-day low and closes in the upper 30 percent of the day's range, the day's range at least one-third of an average day's range; a reverse plunger is the mirror at a 10-day high; the market must exceed the plunger-day high (low) within three days or the plunger expires; the opposite plunger extreme must not be exceeded on a closing basis in those three days, or the plunger has failed; a secondary plunger within three days replaces the levels; the stop is the plunger-day low (high), best as a stop on the close only; 'I avoid buying or selling gap-opens'. The 18-day moving average two-day rule (p.66, 111-112) is the trend exit. Unstated: (1) the average day's range is the mean high-low range of the 20 days before the plunger day, and the 10-day window excludes the plunger day; (2) the entry is a stop order at the plunger-day high (low) on days 1 to 3 after it, a gap open beyond the entry level cancels the plunger, and a trade is entered only when flat; (3) the exit is the first close beyond the plunger-day extreme (stop on the close, filled at the next open), or two consecutive closes the other side of the 18-day average counted from the entry, filled at the next open (book p.111-112: 'the closing price must close over/under the 18-day moving average for two consecutive days'; the optional 'second close beyond the first' is not coded); (4) the two-day rule is applied to the whole position (the book uses it for the remaining 50 percent, which is not coded) ; the optional reading that it counts only once the 10-day average is above the 18-day average with both rising (simple averages of closes; shorts mirror) is not the default and is exposed as the parameter `armed` (1); no profit target. Daily stock, ETF and index bars are the data adaptation (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Plunger pattern: 10-day extreme reversal day, entry on the 1-3 day follow-through, close stop and 18-day two-day trailing exit", group: "Upperman · Commitments of Traders", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"A forward plunger occurs when the market meets or exceeds its 10-day low and then reverses intraday and closes in the upper 30 percent of the day's range\"; the range must be at least one-third of an average day's range (pdf p.103)",
            "E|\"the market must exceed the plunger day high within three days following the plunger; otherwise, the plunger expires\"; \"I avoid buying or selling gap-opens\" (pdf p.103, 105); reverse plunger is the mirror",
            "X|\"Stop placement on a forward plunger should be at the low of the plunger\", on the close only (pdf p.104-105); 18-day moving average two-day rule (pdf p.66, 111-112)"],
        notes: NOTE, claim: None },
        more(MA18, "18-day average two-day rule: two closes across the 18-day average, 10-day logical stop", &[
            "E|\"the closing price must close over/under the 18-day moving average for two consecutive days to confirm the breakout\" (pdf p.62)",
            "X|The same two-day rule the other way, or a close beyond the logical stop (\"contract high/lows, or an 'X' day high/low\", pdf p.111)"],
            "[3 unstated choices, R4 #1057] (1) the logical stop is the lowest low (highest high) of the 10 days before the signal, checked on closes; (2) orders decided at a close fill at the next open; (3) only the first pair of closes of a run is a signal. Simple average of closes (p.88). Options: strict (second close with a higher high / lower low, p.62); p.mode 1 = enter when the 10-day average crosses the 18-day with price beyond both and both sloping that way (p.75, 90-91); p.mode 2 = the signal close must also break the prior 10-day high / low (p.88); reentry = after an exit no opposite trade while the 10-day has not crossed, and the re-entry stop is the correction low / high (p.112). Stop orders through the money rule are not coded."),
        more(PULL, "Pullback to the 18-day (or 10-day) average after a two-day breakout", &[
            "E|\"We simply wait for the market to regress back to the same key area of support, such as the 18-day moving average or even the 10-day moving average, and enter there\" (pdf p.91)",
            "X|Two closes back across the 18-day average, or a close beyond the recent correction low / high (pdf p.111-112)"],
            "[3 unstated choices, R4 #1057] (1) a limit order at the average known at the prior close (a gap beyond it fills at the open; an order whose fill would be at or beyond the correction stop is not filled and stays); (2) the correction low / high is the 10-day extreme before the fill, checked on closes, exit at the next open; (3) one entry per trend, the order stays until the two-day rule turns the trend."),
        more(WDAY, "Day-of-week bias: weekday strong (weak) in both the last 161 days and 5 years", &[
            "F|\"tracking the percentage of up closes over a short-term 161-day period and over a longer-term five-year period. Anytime a bias is identified and confirmed in both periods, it can be a useful tool for short-term swing trading\" (pdf p.71-72)",
            "E|with a confirmed bias, trade that side at the day's open (pdf p.71-72)", "X|out at the same day's close (not printed)."],
            "[4 unstated choices, R4 #1057] (1) bias = at least 55 % up closes of that weekday in both windows (five years = 1260 sessions); (2) enter at that day's open; (3) exit at its close; (4) 45 % or less is the mirrored short. Only closes before the day are counted."),
    ]
}
fn more(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Upperman · Commitments of Traders", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some(("uppl_plunger", "Plunger pattern", "reversal day follow-through")),
        MA18 => Some(("uppl_ma18", "Upperman 18-day average", "two-day rule")),
        PULL => Some(("uppl_ma18", "Upperman 18-day average", "pullback entry")),
        WDAY => Some(("uppl_weekday", "Day-of-week bias", "open to close")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        MA18 => return Some(vec![p("strict", "Second close also needs a higher high / lower low (1 = yes)", 0., 0., 1., 1.), p("mode", "Confirmation: 0 none, 1 = 10/18 cross, 2 = 10-day channel break", 0., 0., 2., 1.), p("reentry", "No opposite trade while the 10-day has not crossed (1 = yes)", 0., 0., 1., 1.), p("stop_n", "Logical stop window (unstated; 10)", 10., 5., 60., 1.)]),
        PULL => return Some(vec![p("ma", "Pullback average (printed 18, or 10)", 18., 10., 18., 8.), p("stop_n", "Correction extreme window (unstated; 10)", 10., 3., 60., 1.)]),
        WDAY => return Some(vec![p("share", "Up-close share that makes a bias, % (unstated; 55)", 55., 50., 70., 1.)]),
        ID => {}
        _ => return None,
    }
    Some(vec![p("reverse_fail", "A plunger that fails within its three days is traded the other way (1 = yes)", 0., 0., 1., 1.), p("weekly", "Weekly plungers (1 = yes)", 0., 0., 1., 1.), p("slope", "161-day slope filter: 0 none, 1 = with the slope, 2 = against it beyond sd standard deviations", 0., 0., 2., 1.), p("sd", "Deviation from the 161-day line for slope 2 (3 = the printed extreme)", 3., 1., 4., 0.5), p("max_risk", "Skip if the stop is further than this % from the entry (0 = off; book 10 % of capital)", 0., 0., 20., 1.), p("armed", "Two-day rule counts only after the 10-day average is above the 18-day average, both rising (1 = yes; a reading, not printed; default 0 = count from the entry)", 0., 0., 1., 1.), p("lookback", "Extreme lookback in days (printed 10)", 10., 3., 60., 1.), p("avg_range", "Average-range days (unstated; 20)", 20., 5., 100., 1.)])
}

struct Pos { dir: f64, e: usize, px: f64, ext: f64, armed: bool, below: u8, sig: usize }
#[derive(Clone, Copy)]
struct Setup { ph: f64, pl: f64, s: usize }

fn sma(c: &[f64], t: usize, n: usize) -> f64 { c[t + 1 - n..=t].iter().sum::<f64>() / n as f64 }
fn finish(p: &Pos, k: usize, px: f64, why: &str, open: bool) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: k, open, exits: vec![] }
}

/// Slope of the least-squares line of the closes over `n` days ending at `t`, the last residual and the residuals' standard deviation.
fn line(c: &[f64], t: usize, n: usize) -> (f64, f64, f64) {
    let w = &c[t + 1 - n..=t];
    let (mx, my) = ((n as f64 - 1.) / 2., w.iter().sum::<f64>() / n as f64);
    let (mut xy, mut xx) = (0., 0.);
    for (i, v) in w.iter().enumerate() { let d = i as f64 - mx; xy += d * (v - my); xx += d * d; }
    let b = xy / xx;
    let res = |i: usize| w[i] - my - b * (i as f64 - mx);
    (b, res(n - 1), ((0..n).map(|i| res(i) * res(i)).sum::<f64>() / n as f64).sqrt())
}

/// uppl_ma18 and its options (pdf p.62, 75, 88, 90-91, 111-112).
fn ma18(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let get = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (strict, mode, reentry, n) = (get("strict", 0.) >= 0.5, get("mode", 0.).round() as u8, get("reentry", 0.) >= 0.5, get("stop_n", 10.).round().max(2.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let avg = |t: usize, k: usize| sma(c, t, k);
    let two = |t: usize, d: f64| d * (c[t] - avg(t, 18)) > 0. && d * (c[t - 1] - avg(t - 1, 18)) > 0.;
    let trend = |t: usize, d: f64| { let (f, s) = (avg(t, 10), avg(t, 18)); d * (f - s) > 0. && d * (c[t] - f) > 0. && d * (c[t] - s) > 0. && d * (f - avg(t - 1, 10)) > 0. && d * (s - avg(t - 1, 18)) > 0. };
    let mut out = Vec::new();
    let mut pos: Option<(Pos, f64)> = None; // position, logical stop
    let mut order: Option<(&'static str, f64, f64)> = None; // exit reason, new direction (0 = none), stop
    let mut last: (f64, usize) = (0., 0); // direction and day of the last exit
    for t in from.max(n.max(20) + 1)..=to {
        if let Some((why, dir, stop)) = order.take() {
            if let Some((q, _)) = pos.take() { last = (q.dir, t); out.push(Trade { signal_i: t - 1, ..finish(&q, t, o[t], why, false) }); }
            if dir != 0. { pos = Some((Pos { dir, e: t, px: o[t], ext: stop, armed: false, below: 0, sig: t - 1 }, stop)); }
        }
        if t == to { break; }
        let exit = pos.as_ref().and_then(|(q, stop)| if two(t, -q.dir) { Some("18-day two-day rule") } else if q.dir * (c[t] - stop) < 0. { Some("logical stop") } else { None });
        let held = pos.as_ref().map_or(0., |(q, _)| q.dir);
        let was = if held != 0. { held } else { last.0 };
        let mut entry = None;
        for d in [1., -1.] {
            let signal = match mode {
                1 => trend(t, d) && !trend(t - 1, d),
                _ => two(t, d) && d * (c[t - 2] - avg(t - 2, 18)) <= 0.,
            };
            if !signal || d == held && exit.is_none() { continue; }
            if strict && !(if d > 0. { h[t] > h[t - 1] } else { l[t] < l[t - 1] }) { continue; }
            if mode == 2 && !(t - n..t).all(|i| d * (c[t] - if d > 0. { h[i] } else { l[i] }) > 0.) { continue; }
            if reentry && d == -was && (avg(t, 10) - avg(t, 18)) * was >= 0. { continue; }
            let (a, b) = if reentry && held == 0. && d == last.0 { (last.1.min(t), t + 1) } else { (t - n, t) }; // the correction, or the printed X days
            let stop = (a..b).map(|i| if d > 0. { l[i] } else { h[i] }).fold(d * f64::MAX, |a, v| if d > 0. { a.min(v) } else { a.max(v) });
            entry = Some((d, stop));
        }
        if exit.is_some() || entry.is_some() && entry.map_or(0., |e| e.0) != held {
            let (d, stop) = entry.unwrap_or((0., 0.));
            order = Some((exit.unwrap_or("opposite signal"), d, stop));
        }
    }
    if let Some((q, _)) = pos { out.push(finish(&q, to, c[to], "open", true)); }
    out
}

/// uppl_pullback (pdf p.91, 111-112).
fn pullback(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let ma = p.get("ma").copied().unwrap_or(18.).round().max(2.) as usize;
    let n = p.get("stop_n").copied().unwrap_or(10.).round().max(2.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let two = |t: usize, d: f64| d * (c[t] - sma(c, t, 18)) > 0. && d * (c[t - 1] - sma(c, t - 1, 18)) > 0.;
    let mut out = Vec::new();
    let mut pos: Option<Pos> = None;
    let mut exit: Option<&'static str> = None;
    let (mut trend, mut armed) = (0., false);
    for t in from.max(n.max(ma).max(19) + 1)..=to {
        if let Some(why) = exit.take() { if let Some(q) = pos.take() { out.push(Trade { signal_i: t - 1, ..finish(&q, t, o[t], why, false) }); } }
        if pos.is_none() && armed {
            let level = sma(c, t - 1, ma);
            let stop = (t - n..t).map(|i| if trend > 0. { l[i] } else { h[i] }).fold(trend * f64::MAX, |a, v| if trend > 0. { a.min(v) } else { a.max(v) });
            let touched = if trend > 0. { l[t] <= level } else { h[t] >= level };
            let px = if trend > 0. { o[t].min(level) } else { o[t].max(level) };
            if touched && trend * (px - stop) > 0. { armed = false; pos = Some(Pos { dir: trend, e: t, px, ext: stop, armed: false, below: 0, sig: t - 1 }); }
        }
        if t == to { break; }
        if let Some(q) = &pos { if two(t, -q.dir) { exit = Some("18-day two-day rule"); } else if q.dir * (c[t] - q.ext) < 0. { exit = Some("correction stop"); } }
        for d in [1., -1.] { if d != trend && two(t, d) { trend = d; armed = true; } }
    }
    if let Some(q) = pos { out.push(finish(&q, to, c[to], "open", true)); }
    out.into_iter().map(|mut t| { t.entry_kind = "limit"; t }).collect()
}

/// uppl_weekday (pdf p.71-72).
fn weekday_bias(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    use crate::books::atm03::{day_num, weekday};
    let share = p.get("share").copied().unwrap_or(55.) / 100.;
    let wd: Vec<i64> = x.r[..=to].iter().map(|r| weekday(day_num(&r.date))).collect();
    let up = |t: usize, n: usize| { let v: Vec<bool> = (t - n..t).filter(|&i| wd[i] == wd[t]).map(|i| x.c[i] > x.c[i - 1]).collect(); v.iter().filter(|&&u| u).count() as f64 / v.len() as f64 }; // no session of that weekday: NaN, no bias
    let mut out = Vec::new();
    for t in from.max(1261)..=to {
        let (a, b) = (up(t, 161), up(t, 1260));
        let dir = if a >= share && b >= share { 1. } else if a <= 1. - share && b <= 1. - share { -1. } else { continue };
        out.push(Trade { dir, legs: vec![Leg { i: t, px: x.o[t], w: 1. }], exit_i: t, exit_px: x.c[t], reason: "day close".into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] });
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ![ID, MA18, PULL, WDAY].contains(&id) { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    match id { MA18 => return Some(ma18(x, from, to, p)), PULL => return Some(pullback(x, from, to, p)), WDAY => return Some(weekday_bias(x, from, to, p)), _ => {} }
    let get = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (reverse_fail, weekly, slope, sd, max_risk) = (get("reverse_fail", 0.) >= 0.5, get("weekly", 0.) >= 0.5, get("slope", 0.).round() as u8, get("sd", 3.), get("max_risk", 0.));
    let life = if weekly { 15 } else { 3 }; // three bars of the signal's size
    let lb = p.get("lookback").copied().unwrap_or(10.).round().max(2.) as usize;
    let armed_req = p.get("armed").copied().unwrap_or(0.) >= 0.5;
    let ar = p.get("avg_range").copied().unwrap_or(20.).round().max(2.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let warm = lb.max(ar).max(19);
    let mut out = Vec::new();
    let (mut lg, mut sh): (Option<Setup>, Option<Setup>) = (None, None);
    let mut pos: Option<Pos> = None;
    let mut exit_next: Option<&'static str> = None;
    let start = from.max(warm + 1);
    let week = |i: usize| crate::books::aanwr::week(&x.r[i].date);
    let mut weeks: Vec<(f64, f64, f64)> = Vec::new(); // completed weeks: high, low, close
    let mut cur = (h[0], l[0], c[0]);
    let mut flip: Option<(f64, Setup)> = None; // failed plunger waiting for the next open
    // may this plunger be taken under the slope filter?
    let allowed = |t: usize, dir: f64| slope == 0 || t >= 160 && { let (b, res, dev) = line(c, t, 161); if slope == 1 { dir * b > 0. } else { dir * b < 0. && -dir * res > sd * dev } };
    for t in 1..=to {
        let mut week_done = false;
        if week(t) != week(t - 1) { weeks.push(cur); cur = (h[t], l[t], c[t]); week_done = true; } else { cur = (cur.0.max(h[t]), cur.1.min(l[t]), c[t]); }
        if weekly && week_done && weeks.len() > lb.max(ar) {
            let k = weeks.len() - 1;
            let (hi, lo, cl) = weeks[k];
            let rng = hi - lo;
            let avg = (1..=ar).map(|j| weeks[k - j].0 - weeks[k - j].1).sum::<f64>() / ar as f64;
            if rng > 0. && rng >= avg / 3. {
                if lo <= (1..=lb).map(|j| weeks[k - j].1).fold(f64::MAX, f64::min) && (cl - lo) / rng >= 0.7 && allowed(t - 1, 1.) { lg = Some(Setup { ph: hi, pl: lo, s: t - 1 }); }
                if hi >= (1..=lb).map(|j| weeks[k - j].0).fold(f64::MIN, f64::max) && (cl - lo) / rng <= 0.3 && allowed(t - 1, -1.) { sh = Some(Setup { ph: hi, pl: lo, s: t - 1 }); }
            }
        }
        if t < start { continue; }
        if ![o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite()) { continue; }
        if let Some(why) = exit_next.take() { if let Some(q) = pos.take() { out.push(Trade { signal_i: t - 1, ..finish(&q, t, o[t], why, false) }); } }
        if let Some((dir, s)) = flip.take() {
            let ext = if dir > 0. { s.pl } else { s.ph };
            if pos.is_none() && dir * (o[t] - ext) > 0. && !(max_risk > 0. && (o[t] - ext).abs() / o[t] * 100. > max_risk) { pos = Some(Pos { dir, e: t, px: o[t], ext, armed: false, below: 0, sig: t - 1 }); }
        }
        if pos.is_none() {
            for dir in [1., -1.] {
                let s = if dir > 0. { lg } else { sh };
                let Some(s) = s else { continue };
                if t > s.s + life { if dir > 0. { lg = None } else { sh = None } continue; }
                let lvl = if dir > 0. { s.ph } else { s.pl };
                if (dir > 0. && o[t] > lvl) || (dir < 0. && o[t] < lvl) { if dir > 0. { lg = None } else { sh = None } continue; }
                if (dir > 0. && h[t] > lvl) || (dir < 0. && l[t] < lvl) {
                    if dir > 0. { lg = None } else { sh = None }
                    let stop = if dir > 0. { s.pl } else { s.ph };
                    if max_risk > 0. && (lvl - stop).abs() / lvl * 100. > max_risk { continue; }
                    pos = Some(Pos { dir, e: t, px: lvl, ext: if dir > 0. { s.pl } else { s.ph }, armed: false, below: 0, sig: s.s });
                    break;
                }
            }
        }
        // closing-basis failure of a pending plunger
        if pos.is_none() {
            if let Some(s) = lg { if t <= s.s + life && c[t] < s.pl { lg = None; if reverse_fail { flip = Some((-1., s)); } } }
            if let Some(s) = sh { if t <= s.s + life && c[t] > s.ph { sh = None; if reverse_fail { flip = Some((1., s)); } } }
        }
        // exits decided at this close
        if let Some(q) = pos.as_mut() {
            if (q.dir > 0. && c[t] < q.ext) || (q.dir < 0. && c[t] > q.ext) { exit_next = Some("close stop"); }
            else {
                let (f, s, f1, s1) = (sma(c, t, 10), sma(c, t, 18), sma(c, t - 1, 10), sma(c, t - 1, 18));
                let trend = if q.dir > 0. { f > s && f > f1 && s > s1 } else { f < s && f < f1 && s < s1 };
                if trend || !armed_req { q.armed = true; }
                let beyond = if q.dir > 0. { c[t] < s } else { c[t] > s };
                if q.armed { if beyond { q.below += 1 } else { q.below = 0 } if q.below >= 2 { exit_next = Some("18-day two-day rule"); } }
            }
        }
        // new plunger at this close
        let rng = h[t] - l[t];
        if !weekly && rng > 0. {
            let avg = (1..=ar).map(|k| h[t - k] - l[t - k]).sum::<f64>() / ar as f64;
            let lo10 = (1..=lb).map(|k| l[t - k]).fold(f64::MAX, f64::min);
            let hi10 = (1..=lb).map(|k| h[t - k]).fold(f64::MIN, f64::max);
            let pos_in = (c[t] - l[t]) / rng;
            if rng >= avg / 3. {
                if l[t] <= lo10 && !crate::connors::dm_gt(0.7, pos_in, 0.7) { if allowed(t, 1.) { lg = Some(Setup { ph: h[t], pl: l[t], s: t }); } }
                if h[t] >= hi10 && !crate::connors::dm_gt(pos_in, 0.3, 0.3) { if allowed(t, -1.) { sh = Some(Setup { ph: h[t], pl: l[t], s: t }); } }
            }
        }
    }
    if let Some(q) = pos { out.push(finish(&q, to, c[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn weekday_without_history_has_no_bias() {
        let mut r: Vec<crate::Row> = (0..1262).map(|_| crate::Row { ticker: "T".into(), date: "2020-01-06".into(), open: 1., high: 1., low: 1., close: 1., volume: None }).collect();
        r[1261].date = "2020-01-11".into(); // the only Saturday
        assert!(weekday_bias(&Ctx::new(&r, &r, &[]), 1261, 1261, &BTreeMap::new()).is_empty());
    }
    fn run_bars(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    #[test]
    fn forward_plunger_enters_above_its_high_and_leaves_on_a_close_below_its_low() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..25).map(|_| (100., 102., 98., 100.)).collect();
        v.push((99., 99.5, 90., 98.)); // 10-day low undercut, close in the upper 30% (range 9.5, close at 84%), range >= 1/3 avg
        v.push((98., 100., 97., 99.)); // high 100 > plunger high 99.5: entry at 99.5
        v.push((99., 99., 85., 88.)); // close 88 < plunger low 90 -> exit at the next open
        v.push((87., 88., 86., 87.));
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1., 26, 28));
        assert!((t[0].legs[0].px - 99.5).abs() < 1e-9 && (t[0].exit_px - 87.).abs() < 1e-9);
    }
    #[test]
    fn a_gap_open_above_the_plunger_high_cancels_the_plunger() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..25).map(|_| (100., 102., 98., 100.)).collect();
        v.push((99., 99.5, 90., 98.));
        v.push((101., 103., 100., 102.)); // opens above 99.5
        v.push((102., 104., 101., 103.));
        assert!(run_bars(&v).is_empty());
    }
    #[test]
    fn two_closes_over_the_18_day_average_buy_the_next_open_and_two_under_it_reverse() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..25).map(|_| (100., 101., 99., 100.)).collect();
        for c in [103., 104., 105., 90., 89.] { v.push((c, c + 1., c - 1., c)); }
        v.push((88., 89., 87., 88.));
        v.push((87., 88., 86., 87.));
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let t = run(MA18, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &BTreeMap::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1., 27, 29)); // the logical stop leaves first
        assert_eq!((t[1].dir, t[1].legs[0].i), (-1., 30));
    }
    /// Dumps the card's trades on one ticker of us_data.csv (UPPL_CSV, UPPL_T, UPPL_DUMP) for authors/catalog-1214/k4/uppl_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("UPPL_CSV"), std::env::var("UPPL_T"), std::env::var("UPPL_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}
