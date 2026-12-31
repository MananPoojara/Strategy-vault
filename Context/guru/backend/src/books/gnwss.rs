//! W. D. Gann, "Wall Street Stock Selector" (1930; catalogue row D033616). Book id `gnwss`. Rule of Three by lane K3
//! (19 Dec 2026); the other eight rules and its reopening by lane K1 (R4 #1257, 29 Dec 2026). One "point" is 1 percent of
//! the entry price (R4 #1257 (3)); where the level is needed before an entry exists, 1 percent of the level broken.
use crate::books::atm03::{day_num, stop_dn, stop_up, weekday};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

const ROT: &str = "gnwss_rule_of_three";
const COMMON: &str = "[Declared readings] One point is 1 percent of the entry price (R4 #1257, the reading already used on gnstd_prior_year; counted as one choice). The book prints no result table, so no book figure is quoted. Stops and breakouts are resting orders: a gap through the level fills at the open; after a fill at the open the stop works the same day, after a stop-order fill only from the next day (the order of prices inside a day is not known). No costs, no pyramiding.";
fn note(own: &str) -> &'static str { Box::leak(format!("{COMMON} {own}").into_boxed_str()) }

pub const REVIEWED: &[&str] = &[ROT, "gnwss_month_low", "gnwss_high20", "gnwss_ten_point", "gnwss_react3w", "gnwss_react5", "gnwss_week7", "gnwss_first_year", "gnwss_cycle_dates"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "Wall Street Stock Selector (Gann, 1930)", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "gnwss", rules, notes, claim: None };
    vec![
        d(ROT, "Gann Rule of Three: three closes the same way reverse the trend, stop 3 points beyond the extreme", "Long/Short", &[
            "E|\"A stock which shows strong up trend will never close 3 consecutive days with losses. When it does close 3 consecutive days with losses, then it indicates that the trend has reversed\"; \"The same rule applies when a stock is declining. It will never close more than 2 days with gains ... When it does close for 3 consecutive days with a gain ... then it indicates that the trend has reversed\" (Rule of Three, pdf pp.41-42)",
            "X|the opposite run of three closes reverses the position; \"stop loss order 3 points under\" the low (pdf p.42), \"not more than 3 points above or below the extreme\" (pdf p.29), Rule 2 stop 3 points (pdf p.14)"],
          note("Open choices, 4: the fill (next open; option third close); the stop sits beyond the extreme of the run; a run acts once and a stopped card waits for a new run; points as percent. The page prints the short mirror itself and an unchanged close is neither gain nor loss. \"Apply this same rule to the weekly and monthly high and low charts\" is the option bars=week or month. Gann himself did not act on the run of 26 November to 2 December 1929.")),
        d("gnwss_month_low", "Gann monthly rule: hold while no month breaks 5 points under the previous month's low", "Long", &[
            "E|buy stop at the previous month's high (the mirror of the sell rule)",
            "X|sell stop 5 points under the previous month's low: \"never sell short a stock that will not react more than one month\"; Jewel Tea, \"5 points under the bottom of the previous month\" (pdf pp.80, 94-96)"],
          note("Open choices, 3: points as percent; the entry as mirror above the previous month's high; no short side. The page also buys every 10 points up: not coded. Option stop=3 or stop=0 (\"place a stop loss order under the previous month's low level\", p.30; with stop=0 the card equals a one-month setting of the Monthly breakout card). Option months=3: short under 3 months' bottoms (p.97), covered when the long entry triggers.")),
        d("gnwss_high20", "Gann: buy when price crosses the high of the last 20 months (weeks, days)", "Long", &[
            "E|buy when price crosses the high of the last 20 days, weeks or months; months are the strongest (pdf pp.28-29)",
            "X|sell when price breaks the low of the same 20 periods (the mirror; no exit is printed)"],
          note("Open choices, 3: the period (months by default); the exit as mirror; the fill. With bars=day the rule is the live 20-day channel breakout (rgc_cbo20), long side only. Option stop=3: stop 3 points under the old top (p.38). Option beyond=3: buy 3 points above the old top, sell 3 points under the old low (p.48).")),
        d("gnwss_ten_point", "Gann 10-point trailing stop, stop and reverse", "Long/Short", &[
            "E|\"if he got out and went short on a break of 10 points, he could have followed down\" (pdf p.54); long again on a 10-point rise from the low (mirror)",
            "X|stop 10 points from the high (pdf pp.47, 54), from the low for shorts; the stop reverses the position"],
          note("Open choices, 3: points as percent; the first entry (the first 10-point swing from the first bar); the turn back up as mirror. Unlike the closing-price filter cards the stop rests on the high and low and fills inside the day.")),
        d("gnwss_react3w", "Gann weekly time rule: in a bull trend buy a reaction of 2 to 3 weeks, in a bear market sell rallies", "Long/Short", &[
            "E|\"wait for a reaction of 2 to 3 weeks and then buy\"; in a bear market \"sell on rallies of 2 to 3 weeks\" (pdf pp.17, 30)",
            "X|the main trend turns down when price is 5 points under the previous month's low (pdf p.94), up when it crosses the previous month's high"],
          note("Open choices, 4: 2 or 3 weeks (2; option 3); points as percent; how the trend turns up; what a reaction is and the entry day (weeks in a row with a lower low, a short on weeks with a higher high; in at the next week's first open).")),
        d("gnwss_react5", "Gann: buy a 5-point reaction from the high; after a 10-point reaction sell the next rally", "Long", &[
            "E|\"bought after a reaction of 5 to 7 points from any high level\" (pdf p.38)",
            "X|after a reaction of 10 points \"you should have sold out on the next rally\" (pdf p.38)"],
          note("Gann says this of U. S. Steel in hindsight: \"if you had bought after a reaction of 5 to 7 points from any high level, you would always have made money\". Open choices, 4: points as percent; the high (highest since the last exit); the next rally (5 points from the low); a new entry after an exit.")),
        d("gnwss_week7", "Gann: a fast move culminates in the 6th week; take the daily turn against it", "Long/Short", &[
            "E|\"watch for a culmination in the 6th or 7th week, up or down; then buy or sell after watching your daily high and low chart\" (pdf pp.30, 47)",
            "X|\"place a stop loss order above or below the Resistance Level\" (pdf p.30): the extreme of the run"],
          note("Open choices, 4: a fast move is weekly extremes in a row; 6 weeks (option 7); the daily turn is a close beyond the previous day's low (high); no exit is printed, so held to the stop or the opposite signal.")),
        d("gnwss_first_year", "Gann first-year high: buy 3 points over the high of the year after the extreme low", "Long", &[
            "E|\"buying after a stock crosses 3 points over the high of the first year of the bull campaign, or the following year after a stock has made extreme low\" (pdf p.94)",
            "X|sell stop 5 points under the previous month's low (pdf p.94)"],
          note("Open choices, 3: the extreme low is the lowest of the last 5 calendar years; points as percent; the year used is the one after the low's year. One purchase per low.")),
        d("gnwss_cycle_dates", "Gann permanent cycle dates: a top or bottom around them that holds for 3 days reverses", "Long/Short", &[
            "E|\"Feb. 8th to 10th, March 21st to 23rd, May 3rd to 7th, June 20th to 24th, August 3rd to 8th, Sept. 21st to 24th, Nov. 8th to 11th, Dec. 20th to 24th\": a top or bottom around them, then \"when they hesitate for a few days and fail to make new high or low levels, you should get out and reverse position\" (pdf pp.128-129)",
            "X|stop 3 points beyond the extreme (3 to 5 points); the opposite signal reverses"],
          note("Open choices, 4: a top or bottom is the highest high or lowest low of the last 30 days, reached inside a date window; a few days is 3; the stop is 3 points (option 5); no exit is printed, so held to the stop or the opposite signal. The 1929 forecast dates are not coded.")),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        ROT => (ROT, "Gann Rule of Three", "3 closes, 3 point stop"),
        "gnwss_month_low" => (id_of(id), "Gann previous-month rule", "monthly low stop"),
        "gnwss_high20" => (id_of(id), "Gann 20-period high", "20 months, weeks or days"),
        "gnwss_ten_point" => (id_of(id), "Gann 10-point stop", "stop and reverse"),
        "gnwss_react3w" => (id_of(id), "Gann 2-3 week reaction", "buy reactions, sell rallies"),
        "gnwss_react5" => (id_of(id), "Gann 5-point reaction", "10-point danger exit"),
        "gnwss_week7" => (id_of(id), "Gann 6th-week culmination", "daily turn"),
        "gnwss_first_year" => (id_of(id), "Gann first-year high", "3 points over"),
        "gnwss_cycle_dates" => (id_of(id), "Gann cycle dates", "reverse at tops and bottoms"),
        _ => return None,
    })
}
fn id_of(id: &str) -> &'static str { REVIEWED.iter().find(|x| **x == id).copied().unwrap_or(ROT) }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let stop = |def| p("stop", "Stop, in points (1 point = 1 percent)", def, 0., 50., 0.5);
    Some(match id {
        ROT => vec![p("run", "Consecutive closes the same way (3)", 3., 2., 8., 1.), stop(3.),
            p("open", "Fills: 1 = next day's open (default), 0 = the third close", 1., 0., 1., 1.),
            p("bars", "Bars: 1 = day, 2 = week, 3 = month", 1., 1., 3., 1.)],
        "gnwss_month_low" => vec![stop(5.), p("months", "Also sell short under this many months' bottoms (0 = off)", 0., 0., 12., 1.)],
        "gnwss_high20" => vec![p("bars", "Period: 1 = day, 2 = week, 3 = month", 3., 1., 3., 1.), p("n", "Periods (20)", 20., 5., 60., 1.),
            p("stop", "Stop under the old top, points (0 = off)", 0., 0., 20., 0.5), p("beyond", "Points beyond the old top or low (0)", 0., 0., 20., 0.5)],
        "gnwss_ten_point" => vec![p("pts", "Points from the high or low (10)", 10., 2., 30., 0.5)],
        "gnwss_react3w" => vec![p("weeks", "Weeks of reaction (2)", 2., 1., 4., 1.), stop(5.)],
        "gnwss_react5" => vec![p("buy", "Reaction bought, points (5)", 5., 2., 15., 0.5), p("danger", "Danger reaction, points (10)", 10., 5., 30., 0.5), p("rally", "Rally sold, points (5)", 5., 1., 15., 0.5)],
        "gnwss_week7" => vec![p("weeks", "Weekly extremes in a row (6)", 6., 3., 8., 1.)],
        "gnwss_first_year" => vec![p("years", "Years for the extreme low (5)", 5., 2., 10., 1.), p("over", "Points over the year's high (3)", 3., 0., 10., 0.5), stop(5.)],
        "gnwss_cycle_dates" => vec![p("look", "Days for the top or bottom (30)", 30., 10., 120., 5.), p("wait", "Days without a new extreme (3)", 3., 1., 10., 1.), stop(3.)],
        _ => return None,
    })
}

/// One day, Monday-to-Sunday week or calendar month of bars.
#[derive(Clone, Copy)]
struct Per { first: usize, last: usize, h: f64, l: f64, c: f64 }

fn periods(x: &Ctx, unit: u8) -> (Vec<Per>, Vec<usize>) {
    let (mut out, mut of, mut key) = (Vec::<Per>::new(), Vec::with_capacity(x.r.len()), i64::MIN);
    for (i, r) in x.r.iter().enumerate() {
        let y: i64 = r.date[0..4].parse().unwrap();
        let k = match unit {
            1 => i as i64,
            2 => { let d = day_num(&r.date); d - (weekday(d) + 6) % 7 }
            3 => y * 12 + r.date[5..7].parse::<i64>().unwrap(),
            _ => y,
        };
        match out.last_mut() {
            Some(p) if k == key => { p.last = i; p.h = p.h.max(x.h[i]); p.l = p.l.min(x.l[i]); p.c = x.c[i]; }
            _ => { out.push(Per { first: i, last: i, h: x.h[i], l: x.l[i], c: x.c[i] }); key = k; }
        }
        of.push(out.len() - 1);
    }
    (out, of)
}
/// Highest high / lowest low of the `n` completed periods before period `k` (NaN while there are fewer).
fn top(per: &[Per], k: usize, n: usize) -> f64 { if n == 0 || k < n { f64::NAN } else { per[k - n..k].iter().fold(f64::MIN, |a, p| a.max(p.h)) } }
fn bot(per: &[Per], k: usize, n: usize) -> f64 { if n == 0 || k < n { f64::NAN } else { per[k - n..k].iter().fold(f64::MAX, |a, p| a.min(p.l)) } }

#[derive(Clone, Copy)]
struct Pos { d: f64, e: usize, px: f64, kind: &'static str, st: f64 }
/// `sig`: the bar on whose close or level the exit fired (the bar before `i` for a next-open exit).
fn shut(out: &mut Vec<Trade>, t: Pos, sig: usize, i: usize, px: f64, why: &str) { out.push(mk(t.d, t.e, t.px, t.kind, i, px, why, false, sig)); }
/// The position's resting stop hit on bar `i`; on the entry bar only after a fill at the open (else the order in the day is unknown).
fn stopped(x: &Ctx, t: &Pos, i: usize, level: f64) -> Option<f64> {
    if i < t.e || (i == t.e && t.kind != "open") { None } else if t.d > 0. { stop_dn(x, i, level) } else { stop_up(x, i, level) }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("stop 3 points beyond", "stop {stop} points beyond")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(0.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (mut out, mut cur) = (Vec::<Trade>::new(), None::<Pos>);
    match id {
        ROT => {
            let (n, stop, nxt) = (u("run"), g("stop") / 100., g("open") > 0.5);
            let (per, of) = periods(x, u("bars") as u8);
            let kind = if nxt { "open" } else { "close" };
            let (mut up, mut dn) = (0usize, 0usize);
            for i in 1..=to {
                let k = of[i];
                let done = per[k].last == i && k > 0;
                if done {
                    let (a, b) = (per[k].c, per[k - 1].c);
                    up = if a > b { up + 1 } else { 0 };
                    dn = if a < b { dn + 1 } else { 0 };
                }
                if i < from { continue; }
                if let Some(t) = cur {
                    // the entry at the open comes first within its own bar
                    if t.st.is_finite() && i >= if nxt { t.e } else { t.e + 1 } {
                        let hit = if t.d > 0. { stop_dn(x, i, t.st) } else { stop_up(x, i, t.st) };
                        if let Some(px) = hit { shut(&mut out, t, i, i, px, "stop 3 points beyond the run's extreme"); cur = None; }
                    }
                }
                if !done { continue; }
                let want = if up == n { 1. } else if dn == n { -1. } else { continue };
                if i >= to || k < n { continue; }
                if cur.is_some_and(|t| t.d == want) { continue; }
                let (ei, ep) = if nxt { (i + 1, o[i + 1]) } else { (i, c[i]) };
                if let Some(t) = cur.take() { shut(&mut out, t, i, ei, ep, "opposite run of three closes"); }
                let ext = if want > 0. { bot(&per, k + 1, n + 1) } else { top(&per, k + 1, n + 1) };
                let st = if stop > 0. { ext - want * stop * ep } else { f64::NAN };
                if st.is_finite() && want * (ep - st) <= 0. { continue; } // the open is already through the stop: no entry
                cur = Some(Pos { d: want, e: ei, px: ep, kind, st });
            }
        }
        "gnwss_month_low" => {
            let (stop, m) = (g("stop") / 100., u("months"));
            let (per, of) = periods(x, 3);
            for i in from..=to {
                let k = of[i];
                // a short is closed only by the long entry below
                if let Some(t) = cur.filter(|t| t.d > 0.) {
                    if let Some(px) = stopped(x, &t, i, bot(&per, k, 1) - stop * t.px) {
                        shut(&mut out, t, i, i, px, "under the previous month's low");
                        cur = None;
                        continue;
                    }
                }
                let short = bot(&per, k, m);
                if cur.is_none_or(|t| t.d < 0.) {
                    if let Some(px) = stop_up(x, i, top(&per, k, 1)) {
                        if let Some(t) = cur.take() { shut(&mut out, t, i, i, px, "over the previous month's high"); }
                        cur = Some(Pos { d: 1., e: i, px, kind: "stop", st: f64::NAN });
                        continue;
                    }
                }
                if m > 0 && cur.is_none_or(|t| t.d > 0.) {
                    if let Some(px) = stop_dn(x, i, short) {
                        if let Some(t) = cur.take() { shut(&mut out, t, i, i, px, "under the months' bottoms"); }
                        cur = Some(Pos { d: -1., e: i, px, kind: "stop", st: f64::NAN });
                    }
                }
            }
        }
        "gnwss_high20" => {
            let (n, stop, beyond) = (u("n"), g("stop") / 100., g("beyond") / 100.);
            let (per, of) = periods(x, u("bars") as u8);
            for i in from..=to {
                let k = of[i];
                let low = bot(&per, k, n) * (1. - beyond);
                match cur {
                    Some(t) => {
                        let under = t.st; // NaN unless the stop option is on
                        let level = if under > low { under } else { low };
                        if let Some(px) = stopped(x, &t, i, level) { shut(&mut out, t, i, i, px, if under > low { "stop under the old top" } else { "under the old low" }); cur = None; }
                    }
                    None => {
                        let old = top(&per, k, n);
                        if let Some(px) = stop_up(x, i, old * (1. + beyond)) {
                            let st = if stop > 0. { old - stop * px } else { f64::NAN };
                            cur = Some(Pos { d: 1., e: i, px, kind: "stop", st });
                        }
                    }
                }
            }
        }
        "gnwss_ten_point" => {
            let pts = g("pts") / 100.;
            // extreme since the last turn, through the previous bar
            let (mut hi, mut lo) = (h[from], l[from]);
            for i in from + 1..=to {
                let d = cur.map_or(0., |t| t.d);
                let (buy, sell) = (lo * (1. + pts), hi * (1. - pts));
                let turn = if d >= 0. && (d > 0. || l[i] <= sell) { stop_dn(x, i, sell).map(|px| (-1., px)) } else { None }
                    .or_else(|| if d <= 0. { stop_up(x, i, buy).map(|px| (1., px)) } else { None });
                if let Some((nd, px)) = turn.filter(|_| cur.is_none_or(|t| i > t.e)) {
                    if let Some(t) = cur.take() { shut(&mut out, t, i, i, px, "10-point stop, reversed"); }
                    cur = Some(Pos { d: nd, e: i, px, kind: "stop", st: f64::NAN });
                    (hi, lo) = (h[i], l[i]);
                } else {
                    hi = hi.max(h[i]);
                    lo = lo.min(l[i]);
                }
            }
        }
        "gnwss_react3w" => {
            let (need, stop) = (u("weeks"), g("stop") / 100.);
            let (mon, mof) = periods(x, 3);
            let (wk, wof) = periods(x, 2);
            let (mut trend, mut lows, mut highs) = (0i8, 0usize, 0usize);
            for i in 1..=to {
                let (m, w) = (mof[i], wof[i]);
                let new_week = wk[w].first == i && w >= 2;
                if new_week {
                    lows = if wk[w - 1].l < wk[w - 2].l { lows + 1 } else { 0 };
                    highs = if wk[w - 1].h > wk[w - 2].h { highs + 1 } else { 0 };
                }
                let (down, up) = (bot(&mon, m, 1), top(&mon, m, 1));
                let broke = down.is_finite() && l[i] <= down * (1. - stop);
                let crossed = up.is_finite() && h[i] >= up;
                if i >= from {
                    if new_week && ((trend > 0 && lows == need) || (trend < 0 && highs == need)) && cur.is_none() {
                        cur = Some(Pos { d: trend as f64, e: i, px: o[i], kind: "open", st: f64::NAN });
                    }
                    if let Some(t) = cur {
                        let level = if t.d > 0. { down - stop * t.px } else { up };
                        let hit = if t.d > 0. { stop_dn(x, i, level) } else { stop_up(x, i, level) };
                        if let Some(px) = hit.filter(|_| i >= t.e) { shut(&mut out, t, i, i, px, "main trend turned"); cur = None; }
                    }
                }
                if broke && !crossed { trend = -1; } else if crossed && !broke { trend = 1; }
            }
        }
        "gnwss_react5" => {
            let (buy, danger, rally) = (g("buy") / 100., g("danger") / 100., g("rally") / 100.);
            let (mut high, mut low) = (h[from], f64::NAN);
            for i in from + 1..=to {
                match cur {
                    None => {
                        let lim = high * (1. - buy);
                        if l[i] <= lim {
                            cur = Some(Pos { d: 1., e: i, px: o[i].min(lim), kind: "limit", st: f64::NAN });
                            low = f64::NAN;
                        }
                    }
                    Some(t) => {
                        if low.is_finite() {
                            if let Some(px) = stop_up(x, i, low * (1. + rally)) {
                                shut(&mut out, t, i, i, px, "sold on the next rally after a 10-point reaction");
                                (cur, high, low) = (None, h[i], f64::NAN);
                                continue;
                            }
                        }
                        if l[i] <= high * (1. - danger) { low = if low.is_finite() { low.min(l[i]) } else { l[i] }; }
                    }
                }
                if h[i] > high { high = h[i]; if cur.is_some() { low = f64::NAN; } }
            }
        }
        "gnwss_week7" => {
            let n = u("weeks");
            let (wk, of) = periods(x, 2);
            // armed: direction of the run and its extreme, live in the week after the run
            let (mut ups, mut dns) = (0usize, 0usize);
            let mut armed: Option<(f64, f64)> = None;
            for i in 1..=to {
                let w = of[i];
                if wk[w].first == i && w >= 2 {
                    ups = if wk[w - 1].h > wk[w - 2].h { ups + 1 } else { 0 };
                    dns = if wk[w - 1].l < wk[w - 2].l { dns + 1 } else { 0 };
                    armed = if ups + 1 >= n && ups > dns { Some((-1., wk[w - 1].h)) } else if dns + 1 >= n && dns > ups { Some((1., wk[w - 1].l)) } else { None };
                }
                if i < from { continue; }
                if let Some(t) = cur {
                    if let Some(px) = stopped(x, &t, i, t.st) { shut(&mut out, t, i, i, px, "stop beyond the run's extreme"); cur = None; }
                }
                if let Some((d, ext)) = armed.as_mut() {
                    let d = *d;
                    *ext = if d < 0. { ext.max(h[i]) } else { ext.min(l[i]) };
                    let turned = if d < 0. { c[i] < l[i - 1] } else { c[i] > h[i - 1] };
                    if turned && i < to && cur.is_none_or(|t| t.d != d) {
                        let px = o[i + 1];
                        if d * (px - *ext) > 0. {
                            if let Some(t) = cur.take() { shut(&mut out, t, i, i + 1, px, "opposite culmination"); }
                            cur = Some(Pos { d, e: i + 1, px, kind: "open", st: *ext });
                        }
                        armed = None;
                    }
                }
            }
        }
        "gnwss_first_year" => {
            let (n, over, stop) = (u("years"), g("over") / 100., g("stop") / 100.);
            let (yr, yof) = periods(x, 4);
            let (mon, mof) = periods(x, 3);
            let mut used = usize::MAX;
            for i in from..=to {
                let (y, m) = (yof[i], mof[i]);
                if let Some(t) = cur {
                    if let Some(px) = stopped(x, &t, i, bot(&mon, m, 1) - stop * t.px) { shut(&mut out, t, i, i, px, "under the previous month's low"); cur = None; }
                    continue;
                }
                // latest completed year followed by another completed year, whose own low was the lowest of `n` years
                if y < n + 1 { continue; }
                let Some(low_year) = (n - 1..y - 1).rev().find(|&k| yr[k].l <= bot(&yr, k + 1, n)) else { continue };
                if low_year == used || yr[low_year + 1..y].iter().any(|p| p.l < yr[low_year].l) { continue; }
                if let Some(px) = stop_up(x, i, yr[low_year + 1].h * (1. + over)) {
                    used = low_year;
                    cur = Some(Pos { d: 1., e: i, px, kind: "stop", st: f64::NAN });
                }
            }
        }
        "gnwss_cycle_dates" => {
            let (look, wait, stop) = (u("look"), u("wait"), g("stop") / 100.);
            let in_window = |date: &str| {
                let md = &date[5..];
                [("02-08", "02-10"), ("03-21", "03-23"), ("05-03", "05-07"), ("06-20", "06-24"), ("08-03", "08-08"), ("09-21", "09-24"), ("11-08", "11-11"), ("12-20", "12-24")]
                    .iter().any(|(a, b)| md >= *a && md <= *b)
            };
            let (mut peak, mut floor): (Option<usize>, Option<usize>) = (None, None);
            for i in look..=to {
                if peak.is_some_and(|k| h[i] > h[k]) { peak = None; }
                if floor.is_some_and(|k| l[i] < l[k]) { floor = None; }
                if in_window(&x.r[i].date) {
                    if h[i] >= h[i - look..i].iter().fold(f64::MIN, |a, &v| a.max(v)) { peak = Some(i); }
                    if l[i] <= l[i - look..i].iter().fold(f64::MAX, |a, &v| a.min(v)) { floor = Some(i); }
                }
                if i < from { continue; }
                if let Some(t) = cur {
                    if let Some(px) = stopped(x, &t, i, t.st).filter(|_| t.st.is_finite()) { shut(&mut out, t, i, i, px, "stop beyond the extreme"); cur = None; }
                }
                let sig = if peak.is_some_and(|k| i == k + wait) { peak.take().map(|k| (-1., h[k])) }
                    else if floor.is_some_and(|k| i == k + wait) { floor.take().map(|k| (1., l[k])) } else { None };
                let Some((d, ext)) = sig else { continue };
                if i >= to || cur.is_some_and(|t| t.d == d) { continue; }
                let px = o[i + 1];
                if let Some(t) = cur.take() { shut(&mut out, t, i, i + 1, px, "opposite top or bottom"); }
                let st = if stop > 0. { ext - d * stop * px } else { f64::NAN };
                if st.is_finite() && d * (px - st) <= 0. { continue; }
                cur = Some(Pos { d, e: i + 1, px, kind: "open", st });
            }
        }
        _ => return None,
    }
    if let Some(t) = cur { out.push(mk(t.d, t.e, t.px, t.kind, to, c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(k, &c)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", k + 1), open: c - 0.5, high: c + 1., low: c - 1., close: c, volume: None }).collect()
    }
    #[test]
    fn three_gains_buy_three_losses_reverse_and_the_stop_sits_three_points_beyond() {
        // closes: 10 11 12 13 (3 gains: long at the next open) then 12 11 10 (3 losses: reverse to short)
        let r = rows(&[10., 10., 11., 12., 13., 12., 11., 10., 10.]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("gnwss_rule_of_three", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert!(t[0].dir > 0. && t[0].legs[0].i == 5 && t[0].legs[0].px == x.o[5] && t[0].exit_i == 8 && t[0].exit_px == x.o[8]);
        assert!(t[1].dir < 0. && t[1].legs[0].i == 8 && t[1].open);
        assert_eq!((t[0].signal_i, t[1].signal_i), (7, 8)); // next-open exit: the close before; open row: the last bar
        // the stop: lowest low of the run's four bars (bar 1 low 9) minus 3 percent of the 12.5 entry; a later bar trading to 5 stops the long there
        let mut r2 = rows(&[10., 10., 11., 12., 13., 13.5, 13.6]);
        r2[6].low = 5.;
        let x2 = Ctx::new(&r2, &r2, &[]);
        let s = run("gnwss_rule_of_three", &x2, 0, r2.len() - 1, &Params::new()).unwrap();
        assert!(s[0].dir > 0. && s[0].exit_i == 6 && (s[0].exit_px - (9. - 0.03 * x2.o[5])).abs() < 1e-9 && !s[0].open && s[0].signal_i == 6);
        // an unchanged close ends the run
        let flat = rows(&[10., 11., 12., 12., 13., 14.]);
        let xf = Ctx::new(&flat, &flat, &[]);
        assert!(run("gnwss_rule_of_three", &xf, 0, 5, &Params::new()).unwrap().is_empty());
        assert!(run("gnwss_x", &x, 0, 5, &Params::new()).is_none());
    }
    fn bars(v: &[(&str, f64, f64)]) -> Vec<Row> {
        v.iter().map(|&(d, lo, hi)| Row { ticker: "T".into(), date: d.into(), open: (lo + hi) / 2., high: hi, low: lo, close: (lo + hi) / 2., volume: None }).collect()
    }
    #[test]
    fn ten_point_is_refused_on_india_stocks_only() {
        use crate::baskets::NativeEvidence;
        let all = crate::books::catalogue();
        let d = all.iter().find(|d| d.id == "gnwss_ten_point").unwrap();
        assert!(crate::instrument_policy::check_native(d, "RELIANCE", &NativeEvidence::india_test_fixture()).is_some());
        assert!(crate::instrument_policy::check_native(d, "AAPL", &NativeEvidence::us_test_fixture()).is_none());
    }
    #[test]
    fn month_low_buys_over_last_months_high_and_sells_five_percent_under_its_low() {
        let r = bars(&[("2000-01-03", 90., 100.), ("2000-02-01", 95., 102.), ("2000-02-02", 93., 99.), ("2000-03-01", 80., 96.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("gnwss_month_low", &x, 0, 3, &Params::new()).unwrap();
        // bought at 100 on 1 Feb; March's level is February's low 93 less 5
        assert!(t.len() == 1 && t[0].legs[0].px == 100. && t[0].exit_i == 3 && t[0].exit_px == 88.);
    }
    #[test]
    fn ten_point_reverses_at_ten_percent_from_the_extreme() {
        let r = bars(&[("2000-01-03", 99., 100.), ("2000-01-04", 100., 110.), ("2000-01-05", 115., 120.), ("2000-01-06", 100., 118.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("gnwss_ten_point", &x, 0, 3, &Params::new()).unwrap();
        assert!(t.len() == 2 && t[0].dir > 0. && (t[0].legs[0].px - 108.9).abs() < 1e-9 && (t[0].exit_px - 108.).abs() < 1e-9 && t[1].dir < 0.);
    }
}

// Instrument admission: W. D. Gann, Wall Street Stock Selector (1930), Rule of Three (lane K3, 19 Dec 2026).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "gnwss" && reviewed(def.id),
    label: "Gann shows these rules on active, high-priced US stocks of 1900-1929. A point is carried as 1 percent of price; runs on indices, ETFs and other stocks, US and India, are a declared application.",
    basis: "W. D. Gann, Wall Street Stock Selector (1930), pdf pp.17, 28-30, 38, 41-42, 47, 54, 94-97, 128-129 (catalogue row D033616, R4 #1257)",
};
