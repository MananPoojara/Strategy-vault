//! Lawrence G. McMillan, "McMillan on Options" (2nd ed., Wiley 2004), Ch.5 Trading Systems and Strategies, "Other Seasonal Tendencies":
//! the late-October buy point (Table 5.7) and the late-January buy point (Tables 5.8 and 5.9). Book id `mcmop`. Lane K1 (20 Dec 2026, ledger D016961).
//! Printed pages: late October pp.434-436 (pdf p.457-459), late January pp.436-439. The book S&P 500 cash index is the vault SPX (index rule, SPX only).
//! Independent check: authors/conv-1123/K1/mcmop/mcmop_ref.py (plain Python csv/datetime, written from the book text).
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mcmop";
const IDS: [&str; 3] = ["mcmop_oct27", "mcmop_jan_d5", "mcmop_jan_d4"];

const POSTEXP: &str = "mcmop_postexp";
const NOTE_POSTEXP: &str = "[Adapted: 1 unstated detail] Printed (pdf p.172-178, Steps 1-3): take the largest change of the Wednesday, Thursday and Friday closes of expiration week from the previous Friday's close; trade only if it is at least 1.50 OEX points; short after a rise, buy after a fall; intraday stop 3.10 points (2.20 is the second printed setting); otherwise close the following Friday (Thursday on a holiday). Entry is on the expiration Friday close (p.176 'bought OEX on Friday night'). Unstated: a gap through the stop fills at the open. The book is on the OEX; other indices are a labelled application. The point values are the printed ones from the 1980s-90s, when the OEX traded near 200-600, so at today's levels both are far smaller in percent. Printed results (133 trades; 3.10 stop: 69 profitable, +135.11 points; 2.20: 61, +139.08) have not been compared.";
const HUGHOG: &str = "mcmop_hug_hog";
const NOTE_HUGHOG: &str = "[Adapted: 3 unstated details] Printed (pdf p.412-419): buy February unleaded gasoline futures and sell February heating oil against them 23 trading days after the end of August, exit 92 trading days after the 7th day of September (day 99, mid-January), stop about 2.00 points (cents per gallon) from entry. Labelled changes: RBOB (from 2005) instead of the old unleaded contract, so the printed 1992-2003 years cannot be compared; continuous back-adjusted series instead of the February contracts. Unstated: one contract against one; the stop is tested on the close; no re-entry after a stop before the next year. The book's 3.00 stop for volatile years and its trailing stop 'perhaps 2.00 points or so' are not coded (the stop parameter can be set to 3).";
const VXG: &str = "Ch.4 Implied Volatility · Trading Volatility Directly";
const VXSEASON: &str = "mcmop_vx_season";
const VXLEVEL: &str = "mcmop_vx_level";
const NOTE_VXSEASON: &str = "[Adapted: 3 unstated details] Printed (pdf p.304): buy VIX futures in July, reverse to short in October, cover in late December. Unstated: the July day (first trading day, at the close), the October day (first trading day, at the close) and the December day (first trading day on or after the 20th, at the close). Continuous back-adjusted VIX futures from March 2004, not one chosen contract month. The book prints no results; its composite chart is of the VXO index, not of futures.";
const NOTE_VXLEVEL: &str = "[Adapted: 4 unstated details] Printed (pdf p.304): \"Another strategy would be to buy VIX when it is low (in the 10-to-15 area) and sell it when it's high (above 40)\". Choices: the cash CBOE VIX close is the signal and the continuous VIX future is traded; buy at 15 or below; 'sell' closes the long (no short); orders at the next open. The book prints no results and no stop.";
const NOTE_OCT: &str = "[Adapted: 1 unstated detail] Printed (p.434): buy the S&P at the close on October 27 and sell at the close on November 2 (Table 5.7, S&P cash index 1978-2003, average +11.95 points, 1.84%); 'if October 27 falls on a weekend, you buy the S&Ps at close of trading on the Friday before October 27. However, if November 2 falls on a weekend, you don't sell until the close of trading on the Monday after'. A Friday November 1 exit reproduces the printed 1985 (+4.01 vs +4.00) and 1991 (+7.12 exact) results, so the printed table seems to have used a Friday exit, but the text says Monday after a weekend, and the card keeps the text rule (October 27 to November 2); 2003 and 1984 (+2.20 vs +2.13) stay unexplained. A weekday exchange holiday on either date is not covered by the weekend sentence: the entry moves to the last trading day on or before October 27 and the exit to the first trading day on or after November 2 (same direction as the printed weekend rule). The optional trailing stop and partial profit at three points ('I would use a trailing stop ... you might want to take partial profits', p.435) are advice, not part of Table 5.7, and are not coded. Book: S&P cash index and futures; SPY and the India index are a labelled application of the same dates.";
const NOTE_JAN: &str = "[Adapted: 1 unstated detail] Printed (p.436): 'buy \"the market\" on the eighteenth trading day of January, and sell your position out at the close of trading, five days later'. Table 5.8 lists the SPX buy level (the 18th trading day's close, 2004: 1128.4 on January 28) and the level five days later (1126.5 on February 4, the fifth trading day after the buy), 1986-2004. Fills on the closes. Unstated: which bar counts as the 18th trading day when the data calendar differs from the book's (the vault SPX January calendar has bars on closed days 1984-01-02 and 1986-01-01 and lacks 1995-01-19/20; the card counts the bars it is given and the data is not edited). The author's later advice (p.438) to use options and exit after day 4 is the separate card mcmop_jan_d4 (Table 5.9, 1999-2004). Run on the SPX close.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "Ch.5 Trading Systems and Strategies · Other Seasonal Tendencies", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(IDS[0], "S&P late-October buy point: long the close of October 27, sell the close of November 2", &[
            "E|\"if you buy the S&P futures on the close of trading on October 27 and sell them on November 2\" (p.434); \"if October 27 falls on a weekend, you buy the S&Ps at close of trading on the Friday before October 27\" (p.434)",
            "X|\"if November 2 falls on a weekend, you don't sell until the close of trading on the Monday after that weekend\" (p.434): exit on the close"], NOTE_OCT),
        d(IDS[1], "S&P late-January buy point: long the close of the 18th trading day of January, sell five days later", &[
            "E|\"buy 'the market' on the eighteenth trading day of January\" (p.436): buy on that day's close",
            "X|\"sell your position out at the close of trading, five days later\" (p.436; Table 5.8 'Five Days Later'): exit on the close of the 5th trading day after the buy"], NOTE_JAN),
        d(IDS[2], "S&P late-January buy point, preferred version: exit at the end of day 4", &[
            "E|\"buy 'the market' on the eighteenth trading day of January\" (p.436): buy on that day's close",
            "X|\"the preferred system is now to be adjusted to exit after four days\" (p.439; Table 5.9 'Result at End of Day 4'): exit on the close of the 4th trading day after the buy"], NOTE_JAN),
        StrategyDef { dir: "Long/Short", group: "Ch.3 Index Futures and Index Option Expiration", ..d(POSTEXP, "OEX post-expiration reversal: fade the expiration-week move, hold one week", &[
            "E|\"If the absolute value of the largest change is less than 1.50 OEX points, then don't make a trade\"; \"If the largest change was positive ... short the market. If the largest change was negative ... buy the market\" (pdf p.177)",
            "X|\"Use an intraday stop of 3.10 OEX points if the market moves against you. Otherwise hold the trade until the following Friday\" (pdf p.177)"], NOTE_POSTEXP) },
        StrategyDef { dir: "Long", group: "Ch.5 Trading Systems and Strategies · Intermarket Spreads", ..d(HUGHOG, "Unleaded gasoline / heating oil seasonal spread: long RBOB, short heating oil, early October to mid-January", &[
            "E|\"we'd want to enter the spread in September, 7 trading days into the month ... the entry point in early October—23 trading days after the end of August—is nearly as good\" (pdf p.414): long unleaded, short heating oil",
            "X|\"exit it 92 trading days later, in mid-January\"; \"I usually recommend using a stop about 2.00 points from entry\" (pdf p.414)"], NOTE_HUGHOG) },
        StrategyDef { dir: "Long/Short", group: VXG, ..d(VXSEASON, "VIX futures seasonal: long in July, short in October, out in late December", &[
            "E|\"looking to buy them in July and reverse to a short position in October\" (pdf p.304); the book says speculators \"might be able to rely on\" the composite chart",
            "X|\"covering in late December\" (pdf p.304)"], NOTE_VXSEASON) },
        StrategyDef { dir: "Long", group: VXG, needs_vix: true, ..d(VXLEVEL, "VIX futures by level: buy with VIX at 15 or below, sell above 40", &[
            "E|\"buy VIX when it is low (in the 10-to-15 area)\" (pdf p.304): buy the VIX future after a VIX close of 15 or below",
            "X|\"sell it when it's high (above 40)\" (pdf p.304): close the long after a VIX close above 40"], NOTE_VXLEVEL) },
        StrategyDef { dir: "Long/Short", group: "Ch.5 Trading Systems and Strategies · TICKI", status: Status::NeedsData("intraday TICKI readings (net upticks of the 30 Dow stocks) with S&P 500 futures intraday; TICKI history is not held"),
            ..d("mcmop_ticki", "TICKI day-trading system on S&P futures: fade a +22 / -22 reading once it falls back to 12", &[
            "E|sell S&P futures when TICKI reaches +22 and falls back to +12; buy on the mirror -22 / -12 (pdf p.380-386)",
            "X|the close, a TICKI re-test, or 0.20 beyond the program extreme; no entry after 15:30, stop after two losses (pdf p.380-386)"], "Includes the reversal corollary after two losses (pdf p.387-388).") },
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "mcmop_oct27" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late October (Oct 27 - Nov 2)")),
        "mcmop_jan_d5" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late January, exit day 5")),
        "mcmop_jan_d4" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late January, exit day 4")),
        HUGHOG => Some((HUGHOG, "McMillan unleaded / heating oil spread", "seasonal, early October to mid-January")),
        VXSEASON => Some((VXSEASON, "McMillan VIX futures season", "July long, October short")),
        VXLEVEL => Some((VXLEVEL, "McMillan VIX level", "buy 15, sell 40")),
        "mcmop_ticki" => Some(("mcmop_ticki", "McMillan TICKI system", "tick-reading fade")),
        POSTEXP => Some((POSTEXP, "McMillan post-expiration reversal", "expiration-week fade")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == HUGHOG { return Some(vec![p("stop", "Stop, cents per gallon from entry (printed 2.00; 3.00 in volatile years)", 2.0, 0.5, 20.0, 0.5)]); }
    if id == VXLEVEL { return Some(vec![p("lo", "Buy after a VIX close at or below (printed area 10-15)", 15.0, 8.0, 30.0, 1.0), p("hi", "Sell after a VIX close above (printed 40)", 40.0, 20.0, 80.0, 1.0)]); }
    if id != POSTEXP { return None; }
    Some(vec![p("stop", "Stop, index points (printed 3.10; second setting 2.20)", 3.1, 0.5, 100.0, 0.1), p("move", "Smallest expiration-week move, index points (printed 1.50)", 1.5, 0.0, 100.0, 0.1)])
}

pub fn is_spread(id: &str) -> bool { id == HUGHOG }
/// (entry, exit, stopped) joint positions: in on the 23rd bar from 1 September, out on the 99th or at the stop on a close.
/// `d` = first leg minus second leg, one value per joint bar.
fn hughog_trades(months: &[u32], d: &[f64], stop: f64) -> Vec<(usize, Option<usize>, bool)> {
    let (mut out, mut n, mut open) = (Vec::new(), 0usize, None);
    for k in 1..d.len() {
        if months[k] == 9 && months[k - 1] == 8 { n = 0; }
        else if n == 0 { continue; }
        n += 1;
        if let Some(e) = open {
            let stopped = d[k] - d[e] <= -stop;
            if stopped || n >= 99 { out.push((e, Some(k), stopped)); open = None; }
        } else if n == 23 { open = Some(k); }
    }
    if let Some(e) = open { out.push((e, None, false)); }
    out
}

/// Spread positions on the two-leg account (None = not this rule; Err = wrong context or data missing).
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    is_spread(id).then(|| hughog(x, from, to, p.get("stop").copied().filter(|v| *v > 0.).unwrap_or(2.0) / 100.))
}
fn hughog(x: &Ctx, from: usize, to: usize, stop: f64) -> Result<Vec<crate::options::Pos>, String> {
    let ma = crate::futures::ctx_market(x).filter(|m| m.sym == "&RB")
        .ok_or_else(|| "not_testable: this spread runs only in the Norgate &RB context, with &HO as the second leg".to_string())?;
    let mb = crate::futures::MARKETS.iter().find(|m| m.sym == "&HO").ok_or_else(|| "needs_data: the &HO contract is not defined".to_string())?;
    let miss = || "needs_data: the &HO leg (back-adjusted and unadjusted close) is not loaded".to_string();
    let c1 = &x.c[..];
    let raw1 = x.series("RAW.Close").ok_or_else(miss)?;
    let (c2, raw2) = (x.series("&HO.Close").ok_or_else(miss)?, x.series("&HO.RAW.Close").ok_or_else(miss)?);
    let j: Vec<usize> = crate::spread::joint(&[c1, raw1, c2, raw2]).into_iter().filter(|&i| i <= to).collect();
    let months: Vec<u32> = j.iter().map(|&i| md(&x.r[i].date).0).collect();
    let d: Vec<f64> = j.iter().map(|&i| c1[i] - c2[i]).collect();
    let mut out = Vec::new();
    for (e, exit, stopped) in hughog_trades(&months, &d, stop) {
        let (e, open, exit) = (j[e], exit.is_none(), j[exit.unwrap_or(j.len() - 1)]);
        if e < from { continue; }
        let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(ma, &x.r[e].date), crate::futures::usd_per_point(mb, &x.r[e].date)) else {
            return Err(format!("needs_data: no contract multiplier on {}", x.r[e].date)) };
        let legs = [crate::spread::Leg { qty: 1., px: c1, base: raw1, mult: ua }, crate::spread::Leg { qty: -1., px: c2, base: raw2, mult: ub }];
        let why = if open { "still open at the last bar" } else if stopped { "stop" } else { "exit on day 99 from 1 September" };
        out.push(crate::spread::position(&legs, 1., e, exit, format!("long &RB, short &HO at the {} close; {why}", x.r[e].date), open)
            .ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[e].date))?);
    }
    Ok(out)
}

/// Day-of-month of the third Friday of a date's month.
fn third_friday(date: &str) -> u32 {
    let first = super::sctraub::weekday(&format!("{}-01", &date[..7])); // 0 = Monday
    1 + (4 - first).rem_euclid(7) as u32 + 14
}

fn postexp(x: &Ctx, from: usize, to: usize, stop_pts: f64, min_move: f64) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for i in from..=to {
        let date = &x.r[i].date;
        let day = md(date).1;
        let f = third_friday(date);
        // day-of-month of the next bar if it is in the same month, else past the month end
        let next = x.r.get(i + 1).map(|n| if n.date[..7] == date[..7] { md(&n.date).1 } else { 99 });
        if let Some(t) = cur.take() {
            let stop = t.legs[0].px - t.dir * stop_pts;
            let adverse = if t.dir > 0.0 { x.l[i] } else { x.h[i] };
            if t.dir * (adverse - stop) <= 0.0 {
                let px = if t.dir * (x.o[i] - stop) <= 0.0 { x.o[i] } else { stop };
                out.push(finish(t, i, px, i, "Stop"));
            } else if day == f + 7 || next.is_some_and(|n| n > f + 7) {
                out.push(finish(t, i, x.c[i], i, "Following Friday (close)"));
            } else { cur = Some(t); }
            continue;
        }
        // last bar of expiration week
        if i == to || day > f || day + 1 < f || !next.is_some_and(|n| n > f) { continue; }
        let mut k = i;
        while k > 0 && x.r[k].date[..7] == date[..7] && md(&x.r[k].date).1 + 4 >= f { k -= 1; }
        let base = x.c[k];
        let mut change = 0.0_f64;
        for j in k + 1..=i {
            if md(&x.r[j].date).1 + 2 >= f && (x.c[j] - base).abs() > change.abs() { change = x.c[j] - base; }
        }
        if change.abs() >= min_move && change != 0.0 { cur = Some(new_trade(-change.signum(), i, x.c[i], "close", i)); }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Long from the first July bar, short from the first October bar, flat on the first bar from 20 December; all at closes.
fn vx_season(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for i in from.max(1)..=to {
        let ((m, d), (pm, pd)) = (md(&x.r[i].date), md(&x.r[i - 1].date));
        let new_year = x.r[i].date[..4] != x.r[i - 1].date[..4];
        let cover = (m == 12 && d >= 20 && !(pm == 12 && pd >= 20)) || new_year;
        let (july, october) = (m == 7 && pm != 7, m == 10 && pm != 10);
        if cover || october {
            if let Some(t) = cur.take() { out.push(finish(t, i, x.c[i], i, if october { "Reverse in October (close)" } else { "Cover in late December (close)" })); }
        }
        if i < to && (july || october) { cur = Some(new_trade(if july { 1.0 } else { -1.0 }, i, x.c[i], "close", i)); }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Long after a VIX close at or below `lo`, out after one above `hi`; orders at the next open.
fn vx_level(x: &Ctx, vix: &[f64], from: usize, to: usize, lo: f64, hi: f64) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for t in from..to {
        let v = vix.get(t).copied().unwrap_or(f64::NAN);
        match cur.take() {
            Some(c) if v > hi => out.push(finish(c, t + 1, x.o[t + 1], t, "VIX above the sell level (next open)")),
            Some(c) => cur = Some(c),
            None => if v > 0.0 && v <= lo { cur = Some(new_trade(1.0, t + 1, x.o[t + 1], "open", t)); }
        }
    }
    mark_open(&mut out, cur, x, to);
    out
}

fn md(d: &str) -> (u32, u32) { (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == POSTEXP {
        if from > to || to >= x.c.len() { return None; }
        let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return Some(postexp(x, from, to, g("stop", 3.1), g("move", 1.5)));
    }
    if id == VXSEASON || id == VXLEVEL {
        if from > to || to >= x.c.len() { return None; }
        if id == VXSEASON { return Some(vx_season(x, from, to)); }
        return Some(vx_level(x, &x.vix.close, from, to, p.get("lo").copied().unwrap_or(15.0), p.get("hi").copied().unwrap_or(40.0)));
    }
    if !IDS.contains(&id) || from > to || to >= x.c.len() { return None; }
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, usize)>) = (vec![], None);
    for i in from.max(1)..=to {
        let (m, dd) = md(&x.r[i].date);
        let year = &x.r[i].date[0..4];
        // trading-day number inside January, counted back from this bar so it does not depend on `from`
        let jan_n = if m == 1 { let mut k = i; while k > 0 && x.r[k - 1].date[0..7] == x.r[i].date[0..7] { k -= 1; } i - k + 1 } else { 0 };
        if let Some((_, e)) = cur.as_ref() {
            let done = match id {
                "mcmop_oct27" => (m, dd) >= (11, 2) || x.r[*e].date[0..4] != *year,
                "mcmop_jan_d5" => i >= e + 5,
                _ => i >= e + 4,
            };
            if done { let (t, _) = cur.take().unwrap(); out.push(finish(t, i, x.c[i], i, "Exit (close)")); }
            continue;
        }
        let enter = match id {
            "mcmop_oct27" => (m, dd) <= (10, 27) && m == 10 && x.r.get(i + 1).map_or(false, |n| n.date[0..4] == *year && md(&n.date) > (10, 27)),
            _ => jan_n == 18,
        };
        if enter && i < to { cur = Some((new_trade(1.0, i, x.c[i], "close", i), i)); }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, c: f64) -> Row { Row { ticker: "T".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None } }
    #[test]
    fn hug_hog_enters_day_23_and_leaves_on_day_99_or_the_stop() {
        let months: Vec<u32> = std::iter::once(8).chain(std::iter::repeat(9).take(21)).chain(std::iter::repeat(10).take(100)).collect();
        let mut d = vec![0.0; months.len()];
        assert_eq!(hughog_trades(&months, &d, 0.02), vec![(23, Some(99), false)]);
        d[40] = -0.02;
        assert_eq!(hughog_trades(&months, &d, 0.02), vec![(23, Some(40), true)]);
    }
    #[test]
    fn postexpiration_shorts_the_printed_example_and_stops() {
        // p.176 example 1 (third Friday 17 Sep 2004): 530, then 528.35, 533.25, 529.50 -> +3.25 -> short at 529.50
        let v = [("2004-09-10", 530.), ("2004-09-15", 528.35), ("2004-09-16", 533.25), ("2004-09-17", 529.5), ("2004-09-20", 531.), ("2004-09-21", 533.), ("2004-09-22", 528.)];
        let r: Vec<Row> = v.iter().map(|z| bar(z.0, z.1)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = postexp(&x, 0, 6, 3.1, 1.5);
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, -1.0, 3, 5, 533.));
        assert!(postexp(&x, 0, 6, 3.1, 4.0).is_empty());
    }
    #[test]
    fn vx_season_and_level_orders() {
        let d = ["2005-06-30", "2005-07-01", "2005-09-30", "2005-10-03", "2005-12-19", "2005-12-20", "2005-12-21"];
        let r: Vec<Row> = d.iter().enumerate().map(|(k, d)| bar(d, 10. + k as f64)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = vx_season(&x, 0, 6);
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i, t[1].dir, t[1].legs[0].i, t[1].exit_i), (2, 1.0, 1, 3, -1.0, 3, 5));
        let v = [20., 14., 30., 41., 20., 12., 12.];
        let t = vx_level(&x, &v, 0, 6, 15., 40.);
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[1].legs[0].i), (2, 2, 4, 6));
    }
    #[test]
    fn october_weekend_rolls_back_for_entry_and_forward_for_exit() {
        // 1986: Oct 27 is a Monday (trade that day); 1980: Oct 27 Monday too. 2002: Oct 27 Sunday -> buy Friday Oct 25; Nov 2 Saturday -> sell Monday Nov 4.
        let r = vec![bar("2002-10-24", 10.), bar("2002-10-25", 11.), bar("2002-10-28", 12.), bar("2002-10-31", 12.5), bar("2002-11-01", 13.), bar("2002-11-04", 14.), bar("2002-11-05", 15.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mcmop_oct27", &x, 0, 6, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 5, 14.));
    }
    #[test]
    fn january_buys_the_eighteenth_trading_day_and_exits_four_or_five_days_later() {
        // 20 weekday-only January bars (Jan 1 holiday style: start Jan 2)
        let days: Vec<String> = (2..=31).filter(|d| { let w = (d + 2) % 7; w != 0 && w != 6 }).map(|d| format!("2004-01-{:02}", d)).collect();
        let mut r: Vec<Row> = days.iter().enumerate().map(|(k, d)| bar(d, 100. + k as f64)).collect();
        r.push(bar("2004-02-02", 200.));
        let x = Ctx::new(&r, &r, &[]);
        let t5 = run("mcmop_jan_d5", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let t4 = run("mcmop_jan_d4", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t5[0].legs[0].i, 17);
        assert_eq!(t5[0].exit_i, 22.min(r.len() - 1));
        assert_eq!(t4[0].exit_i, 21);
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && ![POSTEXP, HUGHOG, VXSEASON, VXLEVEL, "mcmop_ticki"].contains(&def.id), // K2 review pending
    label: "McMillan prints these dates on the S&P 500 cash index and futures. SPY and the other US and India indices, ETFs and stocks are a declared application of the same calendar dates, not the author's test.",
    basis: "McMillan on Options (2nd ed., 2004), Ch.5 Other Seasonal Tendencies, Tables 5.7-5.9, reviewed in authors/rev/REV-1220i.md with an independent plain-Python reference (K1/mcmop/mcmop_ref.py)",
};
