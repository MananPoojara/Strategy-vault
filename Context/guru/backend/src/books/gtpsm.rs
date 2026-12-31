//! Gartley, "Profits in the Stock Market" (Lambert-Gann 1981 reprint of the 1935 course; catalogue row D056717), Ch.XI Moving Averages, printed pp.259-262 (pdf pp.281-283) and Appendix III Tables 1-8:
//! the 25-day moving average of the Dow Jones Industrials plotted on the 28th day (a lead of three days above the minimum); "any penetration of the moving average by the base data ... was regarded as a buying
//! or selling signal. Long holdings were sold and a short position taken when the base data line crossed from above to below the moving average line, and short positions were covered and long holdings
//! were acquired when [it] crossed from below to above", orders at the closing price of the penetration day, one-half point per trade for costs. Book id `gtpsm`. Lane K2, 19 Dec 2026.
//! Independent reference authors/conv-1123/K2/gtpsm/gtpsm_cmp.py.
//! Lane K5 (31 Dec 2026, R4 #1296) added seven cards from pp.187-188, 206, 211, 249, 253-254, 288, 309-310, 318 (reference authors/code-k5cr/gt.py).
use crate::books::mpmm::{period_ends, run_states};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gtpsm";
const ID: &str = "gtpsm_ma_sar";

const NOTE: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (R4 #339/#400)] The book trades the Dow Jones Industrial Average as if it were a stock, always in the market, at the closing price of the day on which the close crosses the average (its own paper-trading convention, p.262; a next-open fill is mentioned but not used in its tables). Printed: the 25-day average is plotted opposite the base data of the 28th day, so the close of day t is compared with the average of the 25 closes ending on day t-3 (a lead of three days above the minimum); stop and reverse on every crossing; the average is of closes (p.259). Counted: (1) a simple (equal-weight) average, (2) a close exactly equal to the average changes nothing, (3) run on the closes of the index context (SPX, DJI) over its whole history, first position when the first average exists. The book's own 1919-1933 Dow tables (Table 5: 25-day on the 28th day, 94 + 88 trades, net 196.87 + 481.11 points after 0.5 point a trade) are not reproduced by the independent reference on the Norgate $DJI closes (see the gate row). No costs here (the printed 0.5 point is a 1919 price amount).";

/// Admitted cards (lane K5). gtpsm_ma_sar stays held, and gtpsm_dynamite (R4 #240: order inside the entry day unknown).
pub const REVIEWED: &[&str] = &["gtpsm_seventh_day", "gtpsm_moment_line", "gtpsm_weekly_three_ma", "gtpsm_gap_retest", "gtpsm_floss", "gtpsm_island"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |d: &StrategyDef| d.book == BOOK && reviewed(d.id),
    label: "Gartley works these rules on the Dow Jones averages (weekly system: New York Times 50 stocks); other indices, ETFs and US/India stocks are a declared application.",
    basis: "H. M. Gartley, Profits in the Stock Market (1935; Lambert-Gann reprint), pp.187-188, 206, 211, 249, 253-254, 288, 309-310, 318; independent check authors/code-k5cr/gt.py",
};

const CARD_NOTE: &str = "[Declared readings] All on daily bars of the instrument chosen (weekly and monthly cards build their bars from the daily ones; the last week counts only if it ends on a Friday, the last month never). The book gives these as observations or short descriptions, not tested systems: every exit, fill and threshold not quoted above is our choice and is a setting. No book statistics to compare with.";

fn card(id: &'static str, name: &'static str, dir: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group: "Gartley · Profits in the Stock Market", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: CARD_NOTE, claim: None }
}

fn dynamite_card() -> StrategyDef {
    StrategyDef { status: Status::NotTestable("HELD: on daily bars the order inside the entry day is unknown in 9% of trades (both levels traded, open between them; SPY 6%, QQQ 15%), above the 5% limit (R4 #240); no result is published"), ..card("gtpsm_dynamite", "Dynamite triangle: broad-range day, two inside days, trade the break", "Long/Short", &[
            "F|A broad-range day (range above the average of the 10 days before; our choice) then two inside days, each inside the day before (p.249, pp.253-254).",
            "E|Next session only: buy above the second inside day's high or sell below its low. No trend or strength filter (unlike the Cooper 'Boomers' card). If both sides trade that day, the side nearer the open is taken as first and stopped at the other.",
            "X|Stop at the other side. Target 3 times the broad day's range (book: 3 to 4 times the pattern), else out at the close of the 8th day (book: 2 to 8 days)."]) }
}

fn cards() -> Vec<StrategyDef> {
    vec![
        card("gtpsm_seventh_day", "Counter-move after seven closes in one direction", "Long/Short", &[
            "E|After a seventh or eighth consecutive closing day in one direction the book expects a counter movement of one to four days (p.187). The book states an expectation, not a trade. Here: in against the run at the close of the 7th such day (setting); an unchanged close ends the run.",
            "X|Out at the first close in the trade's direction, or at the 4th close (our choice, from the '1 to 4 days')."]),
        card("gtpsm_moment_line", "Moment's Dow Theory line: break-out of 12 or more closes within 5%", "Long/Short", &[
            "F|A line: 12 or more consecutive daily closes within 5%, measured from the highest (p.211).",
            "E|A break counts when the close passes the line's high or low by at least one point under 100, 1% from 100 to 150, 2% above 150 (p.206). Buy an upside break, sell a downside break, at that close.",
            "X|Stop and reverse on the next break the other way (our choice). One average only, no confirmation by a second (Moment does not require it)."]),
        card("gtpsm_weekly_three_ma", "Weekly three-average system: 3-week mean against 6-week averages of mean, high and low", "Long/Short", &[
            "F|3-week average of the weekly mid-range plotted at the 3rd week; 6-week averages of the mid-range, the highs and the lows plotted at the 8th week, i.e. two weeks later (p.288, Figure 8). 'Mean' read as (high+low)/2.",
            "E|Buy when the 3-week average rises above both the 6-week mean and 6-week high averages (p.288), at the week's last close. As the high average is never below the mean average, the high average decides.",
            "X|Sell and reverse when it falls below both the mean and low averages. The book ran this on the New York Times 50 stocks, which are not held: running it on the Dow or anything else is an adaptation."]),
        card("gtpsm_gap_retest", "Gap retest: covered gap holds, else reverse", "Long/Short", &[
            "F|An upside gap, a further rise on later days, then a fall back that covers the gap by a fraction (pp.309-310, Figure 10). Read as: the low reaches the day-before-gap high, by no more than 1% beyond it (setting); within 15 sessions (setting). Mirror for downside gaps.",
            "E|Buy at the first close that is above the previous close after the covering day (our reading of 'a tendency to rise').",
            "X|If a close breaks the low made at the test before any new high above the pre-test top: sell and go short (the book's rule). The short is covered by a close above the failed rally's top. Either trade is closed after 10 sessions (our choice; the book speaks of 5 to 15 days, p.309)."]),
        card("gtpsm_floss", "Floss barometer: turns of the 12-month moving average's per cent change", "Long/Short", &[
            "F|Oscillator: per cent change of the 12-month moving average of month-end closes (p.318, Chart 27). Setting 'weekly': instead the 3-week average of the per cent changes of the weekly mean (high+low)/2, with the same turn rules (p.318 names it but does not restate the rules).",
            "E|Buy when it has risen 1 point from a bottom, or when it went below zero but not to -1 and turns positive again.",
            "X|Sell when it has fallen 1 point from a top, or went above zero but not to +1 and turns negative. '1%' is read as 1 point of the oscillator. Fills at the month's (week's) last close; shorts off by default."]),
        card("gtpsm_island", "Island reversal through the minor low, closing near the high", "Long/Short", &[
            "F|A day that gaps down through the previous minor low (lowest of the 10 days before; setting) and closes in the top quarter of its range (p.309, Figure 9). Mirror for tops.",
            "E|If the next day opens with a gap the other way (open above that day's high), buy at the open.",
            "X|Target: half of the preceding minor move given back (from the 10-day high to the island low). Out on a close beyond the island day's extreme, or after 15 sessions (book: 5 to 15 days)."]),
    ]
}

pub fn catalogue() -> Vec<StrategyDef> {
    let mut all = vec![StrategyDef { id: ID, name: "Gartley 25-day moving average plotted three days ahead: stop and reverse when the close crosses it", group: "Gartley · Profits in the Stock Market (Ch.XI)", session: 0,
        dir: "Long/Short", status: Status::NotTestable("HELD: the rule is coded and matches an independent reference, but the book's own Table 5 (94 and 88 trades, 677.98 points on the Dow 1919-1933) is not reproduced on the held Norgate $DJI series and the cause was not found; no result is published (R4 #484, REV-1219u)"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"the 25-day moving average being plotted opposite the base data of the 28th day\": the average of 25 closes plotted three days later (a lead of three days above the minimum) (p.261, Appendix III Table 5)",
            "E|\"Any penetration of the moving average by the base data ... was regarded as a buying or selling signal ... short positions were covered and long holdings were acquired when the base data line crossed from below to above the moving average line\" (p.261)",
            "X|\"Long holdings were sold and a short position taken when the base data line crossed from above to below the moving average line\"; \"orders were theoretically consummated at the closing price on the day on which penetration ... occurred\" (pp.261-262)",
        ],
        notes: NOTE, claim: None }];
    all.extend(cards());
    all.push(dynamite_card());
    all
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == ID { return Some(("gtpsm", "Gartley moving average", "25-day average, three-day lead, stop and reverse")); }
    let (fam, label) = match id {
        "gtpsm_seventh_day" => ("gtpsm_runs", "Gartley daily runs"),
        "gtpsm_moment_line" => ("gtpsm_line", "Gartley line break-out"),
        "gtpsm_weekly_three_ma" => ("gtpsm_weekly", "Gartley weekly averages"),
        "gtpsm_gap_retest" | "gtpsm_island" => ("gtpsm_gaps", "Gartley gaps"),
        "gtpsm_floss" => ("gtpsm_floss", "Floss barometer"),
        "gtpsm_dynamite" => ("gtpsm_triangle", "Gartley triangle"),
        _ => return None,
    };
    Some((fam, label, cards().into_iter().chain([dynamite_card()]).find(|d| d.id == id)?.name))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let short = |def| p("short", "1 = sell signals also go short, 0 = long only", def, 0., 1., 1.);
    Some(match id {
        "gtpsm_seventh_day" => vec![p("run", "Closes in one direction before the trade (book: 7th or 8th)", 7., 7., 8., 1.), p("days", "Most closes held", 4., 1., 4., 1.), short(1.)],
        "gtpsm_moment_line" => vec![p("n", "Closes that make a line", 12., 5., 60., 1.), p("width", "Widest line, % of its highest close", 5., 1., 10., 0.5), short(1.)],
        "gtpsm_weekly_three_ma" => vec![short(1.)],
        "gtpsm_gap_retest" => vec![p("over", "Most the fall back may pass the gap, %", 1., 0., 5., 0.25), p("wait", "Most sessions to the cover, and from the cover to the turn", 15., 3., 40., 1.), p("hold", "Sessions held", 10., 1., 40., 1.), short(1.)],
        "gtpsm_floss" => vec![p("weekly", "0 = 12-month average (month ends), 1 = weekly barometer", 0., 0., 1., 1.), p("turn", "Turn size, points of the oscillator", 1., 0.25, 5., 0.25), short(0.)],
        "gtpsm_island" => vec![p("look", "Days that define the minor low / high", 10., 3., 40., 1.), p("near", "Close in this top fraction: position in the range at least", 0.75, 0.5, 1., 0.05), p("hold", "Most sessions held", 15., 1., 40., 1.), short(1.)],
        _ => return None, // gtpsm_ma_sar: held, no parameters offered
    })
}

/// Target position per bar: +1 when the close is above the average of the n closes ending `lead` bars earlier, -1 below, unchanged on a tie, 0 before the first average.
#[allow(dead_code)]
pub fn targets(c: &[f64], n: usize, lead: usize) -> Vec<i8> {
    let mut out = vec![0i8; c.len()];
    let mut st = 0i8;
    for t in 0..c.len() {
        if t + 1 >= n + lead {
            let ma = c[t - lead + 1 - n..=t - lead].iter().sum::<f64>() / n as f64;
            if c[t] > ma { st = 1; } else if c[t] < ma { st = -1; }
        }
        out[t] = st;
    }
    out
}

fn trade(dir: f64, i: usize, px: f64, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] }
}
fn shut(mut t: Trade, i: usize, px: f64, why: &str, out: &mut Vec<Trade>) {
    t.exit_i = i; t.signal_i = i; t.exit_px = px; t.reason = why.into(); out.push(t);
}

/// gtpsm_ma_sar is held (REV-1219u) and never runs; `targets` stays for its reference check and test.
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let u = |k: &str| g(k).round().max(1.) as usize;
    let long_only = g("short") < 0.5;
    Some(match id {
        "gtpsm_seventh_day" => seventh(x, from, to, u("run"), u("days"), long_only),
        "gtpsm_moment_line" => run_states(x, from, to, &line_breaks(&x.c, u("n"), g("width") / 100.), long_only, ["upside break of the line", "downside break of the line"]),
        "gtpsm_weekly_three_ma" => run_states(x, from, to, &weekly_three(x), long_only, ["3-week average above the 6-week high average", "3-week average below the 6-week low average"]),
        "gtpsm_floss" => run_states(x, from, to, &floss(x, g("weekly") >= 0.5, g("turn")), long_only, ["barometer turned up", "barometer turned down"]),
        "gtpsm_gap_retest" => gap_retest(x, from, to, g("over") / 100., u("wait"), u("hold"), !long_only),
        "gtpsm_dynamite" => dynamite(x, from, to, g("mult"), u("days"), g("broad"), !long_only),
        "gtpsm_island" => island(x, from, to, u("look"), g("near"), u("hold"), !long_only),
        _ => return None,
    })
}

fn seventh(x: &Ctx, from: usize, to: usize, run: usize, days: usize, long_only: bool) -> Vec<Trade> {
    let c = &x.c;
    let (mut out, mut cur, mut streak) = (vec![], None::<Trade>, 0i64);
    for i in 1..=to {
        streak = if c[i] > c[i - 1] { streak.max(0) + 1 } else if c[i] < c[i - 1] { streak.min(0) - 1 } else { 0 };
        if let Some(t) = cur.take() {
            if t.dir * (c[i] - c[i - 1]) > 0. { shut(t, i, c[i], "first counter close", &mut out); }
            else if i - t.legs[0].i >= days { shut(t, i, c[i], "time", &mut out); }
            else { cur = Some(t); }
        }
        let dir = if streak > 0 { -1. } else { 1. };
        if cur.is_none() && i >= from && i < to && streak.unsigned_abs() as usize == run && (dir > 0. || !long_only) { cur = Some(trade(dir, i, c[i], "close")); }
    }
    if let Some(mut t) = cur { t.open = true; shut(t, to, c[to], "open", &mut out); }
    out
}

/// +1 / -1 on a bar whose close breaks decisively out of the line ending the day before.
fn line_breaks(c: &[f64], n: usize, width: f64) -> Vec<Option<i8>> {
    let margin = |level: f64| if level < 100. { 1. } else if level <= 150. { 0.01 * level } else { 0.02 * level };
    let mut out = vec![None; c.len()];
    for t in 1..c.len() {
        let (mut hi, mut lo, mut len) = (c[t - 1], c[t - 1], 0);
        for &v in c[..t].iter().rev() {
            let (h, l) = (hi.max(v), lo.min(v));
            if h - l > width * h + 1e-9 { break; }
            (hi, lo, len) = (h, l, len + 1);
        }
        if len >= n {
            if c[t] >= hi + margin(hi) - 1e-9 { out[t] = Some(1); } else if c[t] <= lo - margin(lo) + 1e-9 { out[t] = Some(-1); }
        }
    }
    out
}

/// (last bar, high, low) of each completed week.
fn weeks(x: &Ctx) -> Vec<(usize, f64, f64)> {
    let ends = period_ends(x, false);
    let (mut out, mut hi, mut lo) = (vec![], f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..x.r.len() {
        (hi, lo) = (hi.max(x.h[i]), lo.min(x.l[i]));
        if ends[i] { out.push((i, hi, lo)); (hi, lo) = (f64::NEG_INFINITY, f64::INFINITY); }
    }
    out
}

fn weekly_three(x: &Ctx) -> Vec<Option<i8>> {
    let w = weeks(x);
    let mut out = vec![None; x.r.len()];
    let avg = |a: usize, b: usize, f: fn(&(usize, f64, f64)) -> f64| w[a..=b].iter().map(f).sum::<f64>() / (b + 1 - a) as f64;
    let mid: fn(&(usize, f64, f64)) -> f64 = |k| (k.1 + k.2) / 2.;
    for k in 7..w.len() {
        let m3 = avg(k - 2, k, mid);
        let (m6, h6, l6) = (avg(k - 7, k - 2, mid), avg(k - 7, k - 2, |k| k.1), avg(k - 7, k - 2, |k| k.2));
        // an exact tie is not a cross: the tolerance keeps rounding noise from deciding it
        out[w[k].0] = if m3 > m6 + 1e-9 && m3 > h6 + 1e-9 { Some(1) } else if m3 < m6 - 1e-9 && m3 < l6 - 1e-9 { Some(-1) } else { None };
    }
    out
}

/// Floss's buy (+1) / sell (-1) signals on the month-end (or week-end) bars.
fn floss(x: &Ctx, weekly: bool, turn: f64) -> Vec<Option<i8>> {
    let pct = |v: &[f64]| -> Vec<f64> { (0..v.len()).map(|i| if i == 0 { f64::NAN } else { 100. * (v[i] / v[i - 1] - 1.) }).collect() };
    let mean = |v: &[f64], n: usize| -> Vec<f64> { (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }).collect() };
    let (at, d) = if weekly {
        let w = weeks(x);
        let mid: Vec<f64> = w.iter().map(|k| (k.1 + k.2) / 2.).collect();
        (w.iter().map(|k| k.0).collect::<Vec<_>>(), mean(&pct(&mid), 3))
    } else {
        let ends = period_ends(x, true);
        let at: Vec<usize> = (0..x.r.len()).filter(|&i| ends[i]).collect();
        let c: Vec<f64> = at.iter().map(|&i| x.c[i]).collect();
        (at, pct(&mean(&c, 12)))
    };
    let mut out = vec![None; x.r.len()];
    // side, bottom since the last sell, top since the last buy, deepest point below zero, highest point above zero
    let (mut side, mut bottom, mut top, mut below, mut above) = (0i8, f64::INFINITY, f64::NEG_INFINITY, 0f64, 0f64);
    for (k, &v) in d.iter().enumerate() {
        if !v.is_finite() { continue; }
        let v = if v.abs() < 1e-9 { 0. } else { v }; // an unchanged average is exactly zero
        (bottom, top) = (bottom.min(v), top.max(v));
        let mut buy = v - bottom >= turn - 1e-9;
        let mut sell = top - v >= turn - 1e-9;
        if v > 0. { buy |= below < 0. && below > -turn; below = 0.; above = above.max(v); }
        else if v < 0. { sell |= above > 0. && above < turn; above = 0.; below = below.min(v); }
        if buy && side != 1 { side = 1; top = v; out[at[k]] = Some(1); }
        else if sell && side != -1 { side = -1; bottom = v; out[at[k]] = Some(-1); }
    }
    out
}

struct Gap { d: f64, g: usize, edge: f64, top: f64, rallied: bool, cover: usize, test: f64 }

fn gap_retest(x: &Ctx, from: usize, to: usize, over: f64, wait: usize, hold: usize, shorts: bool) -> Vec<Trade> {
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let toward = |d: f64, i: usize| if d > 0. { h[i] } else { l[i] };
    let against = |d: f64, i: usize| if d > 0. { l[i] } else { h[i] };
    let (mut out, mut set) = (vec![], None::<Gap>);
    // (trade, the level whose break ends it, the top to beat, beaten, is the reversal leg)
    let mut pos: Option<(Trade, f64, f64, bool, bool)> = None;
    for i in 1..=to {
        if let Some((t, stop, top, beaten, rev)) = pos.take() {
            let d = t.dir;
            let now = beaten || d * (toward(d, i) - top) > 0.;
            if d * (c[i] - stop) < 0. {
                let e = t.legs[0].i;
                let far = (e..=i).map(|j| toward(d, j)).fold(toward(d, e), |a, v| if d * (v - a) > 0. { v } else { a });
                shut(t, i, c[i], "test level broken", &mut out);
                if !now && !rev && i < to && (d < 0. || shorts) { pos = Some((trade(-d, i, c[i], "close"), far, f64::NAN, false, true)); }
            } else if i - t.legs[0].i >= hold { shut(t, i, c[i], "time", &mut out); }
            else { pos = Some((t, stop, top, now, rev)); }
        }
        if let Some(s) = set.as_mut() {
            let d = s.d;
            let mut dead = false;
            if s.cover == 0 {
                if d * (against(d, i) - s.edge) <= 0. {
                    s.cover = i; s.test = against(d, i);
                    dead = !s.rallied;
                } else {
                    s.rallied |= d * (toward(d, i) - toward(d, s.g)) > 0.;
                    if d * (toward(d, i) - s.top) > 0. { s.top = toward(d, i); }
                    dead = i - s.g >= wait;
                }
                dead |= s.cover == i && d * (s.edge - s.test) > over * s.edge + 1e-9;
            } else {
                if d * (against(d, i) - s.test) < 0. { s.test = against(d, i); }
                if d * (s.edge - s.test) > over * s.edge + 1e-9 { dead = true; }
                else if d * (c[i] - c[i - 1]) > 0. {
                    if pos.is_none() && i >= from && i < to && (d > 0. || shorts) { pos = Some((trade(d, i, c[i], "close"), s.test, s.top, false, false)); }
                    dead = true;
                } else { dead = i - s.cover >= wait; }
            }
            if dead { set = None; }
        }
        let up = l[i] > h[i - 1];
        if up || h[i] < l[i - 1] {
            let d = if up { 1. } else { -1. };
            set = Some(Gap { d, g: i, edge: toward(d, i - 1), top: toward(d, i), rallied: false, cover: 0, test: 0. });
        }
    }
    if let Some((mut t, ..)) = pos { t.open = true; shut(t, to, c[to], "open", &mut out); }
    out
}

fn dynamite(x: &Ctx, from: usize, to: usize, mult: f64, days: usize, broad: f64, shorts: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let inside = |i: usize| h[i] <= h[i - 1] && l[i] >= l[i - 1];
    let range = |i: usize| h[i] - l[i];
    let (mut out, mut pos) = (vec![], None::<(Trade, f64, f64)>);
    for t in 13.max(from)..=to {
        if let Some((tr, stop, target)) = pos.take() {
            let d = tr.dir;
            let (worst, best) = if d > 0. { (l[t], h[t]) } else { (h[t], l[t]) };
            if d * (o[t] - stop) <= 0. { shut(tr, t, o[t], "stop", &mut out); }
            else if d * (worst - stop) <= 0. { shut(tr, t, stop, "stop", &mut out); }
            else if d * (best - target) >= 0. { let px = if d * (o[t] - target) >= 0. { o[t] } else { target }; shut(tr, t, px, "target", &mut out); }
            else if t - tr.legs[0].i + 1 >= days { shut(tr, t, c[t], "time", &mut out); }
            else { pos = Some((tr, stop, target)); }
            continue;
        }
        let s = t - 1;
        if !(inside(s) && inside(s - 1) && range(s - 2) > broad * (s - 12..s - 2).map(range).sum::<f64>() / 10. + 1e-9) { continue; }
        let (up, dn) = (h[t] > h[s], l[t] < l[s]);
        if !(up || dn) { continue; }
        let d = if o[t] > h[s] { 1. } else if o[t] < l[s] { -1. } else if up && dn { if h[s] - o[t] <= o[t] - l[s] { 1. } else { -1. } } else if up { 1. } else { -1. };
        if d < 0. && !shorts { continue; }
        let (level, stop) = if d > 0. { (h[s], l[s]) } else { (l[s], h[s]) };
        let gap = d * (o[t] - level) > 0.;
        let fill = if gap { o[t] } else { level };
        let tr = trade(d, t, fill, if gap { "open" } else { "stop" });
        if up && dn { shut(tr, t, stop, "stop", &mut out); } else { pos = Some((tr, stop, fill + d * mult * range(s - 2))); }
    }
    if let Some((mut tr, ..)) = pos { tr.open = true; shut(tr, to, c[to], "open", &mut out); }
    out
}

fn island(x: &Ctx, from: usize, to: usize, look: usize, near: f64, hold: usize, shorts: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let hi = |a: usize, b: usize| h[a..b].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let lo = |a: usize, b: usize| l[a..b].iter().copied().fold(f64::INFINITY, f64::min);
    let (mut out, mut pos) = (vec![], None::<(Trade, f64, f64)>);
    for i in (look + 2).max(from)..=to {
        if pos.is_none() {
            let s = i - 1;
            let at = if h[s] > l[s] { (c[s] - l[s]) / (h[s] - l[s]) } else { f64::NAN };
            let buy = h[s] < l[s - 1] && l[s] < lo(s - look, s) && at >= near - 1e-9 && o[i] > h[s];
            let sell = l[s] > h[s - 1] && h[s] > hi(s - look, s) && at <= 1. - near + 1e-9 && o[i] < l[s];
            if buy || (sell && shorts) {
                let d = if buy { 1. } else { -1. };
                let (stop, from_px) = if buy { (l[s], hi(s - look, s)) } else { (h[s], lo(s - look, s)) };
                let target = stop + 0.5 * (from_px - stop);
                if d * (target - o[i]) > 0. { pos = Some((trade(d, i, o[i], "open"), stop, target)); }
            }
        }
        if let Some((t, stop, target)) = pos.take() {
            let d = t.dir;
            let best = if d > 0. { h[i] } else { l[i] };
            if d * (best - target) >= 0. { let px = if i > t.legs[0].i && d * (o[i] - target) >= 0. { o[i] } else { target }; shut(t, i, px, "half the prior move", &mut out); }
            else if d * (c[i] - stop) < 0. { shut(t, i, c[i], "island extreme broken", &mut out); }
            else if i - t.legs[0].i >= hold { shut(t, i, c[i], "time", &mut out); }
            else { pos = Some((t, stop, target)); }
        }
    }
    if let Some((mut t, ..)) = pos { t.open = true; shut(t, to, c[to], "open", &mut out); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_break_needs_the_margin() {
        let mut c = vec![200.; 12];
        c.push(203.9); // under 2% above the line
        assert_eq!(line_breaks(&c, 12, 0.05)[12], None);
        c[12] = 204.;
        assert_eq!(line_breaks(&c, 12, 0.05)[12], Some(1));
        assert_eq!(cards().len(), REVIEWED.len());
        assert!(REVIEWED.iter().all(|i| params(i).is_some() && family_of(i).is_some()) && !reviewed(ID) && !reviewed("gtpsm_dynamite") && params("gtpsm_dynamite").is_none());
    }
    #[test]
    fn close_above_the_lagged_average_is_long_below_is_short() {
        // n = 2, lead = 1: at t=3 the average is of c[1], c[2]
        let c = [10., 10., 10., 12., 5.];
        let t = targets(&c, 2, 1);
        assert_eq!(t, vec![0, 0, 0, 1, -1]);
    }
}
