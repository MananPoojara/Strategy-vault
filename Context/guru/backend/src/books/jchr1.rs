//! Jeff Cooper, "Hit and Run Trading: The Short-Term Stock Traders' Bible" (1996; updated edition,
//! Marketplace Books 2004). Book id "jchr1". Source: Books/Jeff Cooper/Hit and Run Trading Updated Version.pdf
//! (scan, read page by page; page refs = printed pages). The author: "Even though most of my entries are
//! predetermined by mechanical setups, my exits are pretty much discretionary" (Appendix p.158). The Lizards exit is printed
//! on p.114; the other setups use the appendix overnight rule, pp.155-157 (R4 #1072). Notes: library/jchr1/.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jchr1";

const LIZ_LONG: &[&str] = &[
    "E|\"Today's (day one) open and close must be in the top 25 percent of its daily range.\" (p.113): (open - low) and (close - low) >= 75% of (high - low)",
    "E|\"Today's low must be a 10-trading-day low.\" (p.114): low <= the lowest low of the 10 trading days ending today (ties count)",
    "E|\"Tomorrow buy 1/8 above the day-one high.\" (p.114): buy stop, a gap above it fills at the open (Example 14.2 short fills on the open gap)",
    "X|\"Maximum risk is 1 point and if you are not stopped out, sell the position on the close.\" (p.114): stop = fill - 1 point; stopped if the day's low reaches it [daily bars cannot order fill and stop: conservative], else exit on the close",
    "A|[lane K53, decision 229 (1)] Day two runs on real SPY 1-minute bars (p.path=1, default): the entry stop fills on the first minute that reaches it (at the level, or the minute's open when it opened through it), then the 1-point stop works in minute order; not stopped -> out on the day's close. p.path=0 = the old daily reading [Not from the book].",
    crate::books::n1intra2::MIN,
];
const LIZ_SHORT: &[&str] = &[
    "E|\"Today's (day one) open and close must be in the bottom 25 percent of its daily range.\" (p.114)",
    "E|\"Today's high must be a 10-trading-day high.\" (p.114)",
    "E|\"Tomorrow sell short 1/8 below the day-one low.\" (p.114): sell stop; a gap below fills at the open (Example 14.2 Amgen)",
    "X|\"Maximum risk is 1 point and if you are not stopped out, cover the short position on the close.\" (p.114)",
    "A|[lane K53, decision 229 (1)] Day two runs on real SPY 1-minute bars (p.path=1, default): the entry stop fills on the first minute that reaches it (at the level, or the minute's open when it opened through it), then the 1-point stop works in minute order; not stopped -> out on the day's close. p.path=0 = the old daily reading [Not from the book].",
    crate::books::n1intra2::MIN,
];
const LIZ_NOTES: &str = "\"I use this strategy strictly for day trading\" (p.113). No statistics in the book (examples: Computer Associates, Amgen, Atmel, United Airlines 1995-96). \
Book traded US stocks priced about $30-$170 (1995-96). The 1-point risk and the 1/8 offset are literal dollars, so the rule runs on SPY only, an ETF that has never split (decision 229 (1)): a labelled application, not the author's test; the vault's US stock files are split-adjusted, where a fixed dollar amount is not the book's (decision 166). \
p.risk_pct is a labelled non-default alternative [Not from the book]. The 2004 postscript (p.17) says to use 10 cents instead of 1/8 for decimal-priced stocks: set p.tick = 0.10. Short-sale uptick rule not modelled. No costs in the vault's run. [Unstated choices, honest count 4 (R4 #400/#408)] (1) the open and the close must both lie in the top 25% (buys) or bottom 25% (short sales) of the day's range, inclusive; (2) ties with the 10-day low (buys) or high (short sales) count; (3) the real SPY minute path is the default; (4) the in-minute order and ambiguity convention.";

/// The stop-entry setups that hold by the appendix overnight rule (R4 #1072). Order = the order jchr1_confluence reads them.
pub const SETUPS: &[&str] = &["jchr1_expansion_breakout", "jchr1_expansion_pivot", "jchr1_180", "jchr1_gilligan", "jchr1_boomers", "jchr1_slingshots", "jchr1_whoops", "jchr1_confluence"];

const XIT: &str = "X|Overnight rule, appendix (pp.155-157): at each close hold when the close is in the favourable quarter of the day's range, else exit at that close; the protective stop stays. p.exit=1: flat every evening. His intraday trailing stops (pdf p.168, \"an art, not a science\") are not coded.";
const RUNS: &str = "A|Day-trade levels run on real 1-minute bars (p.path=1; days without minutes make no trade). 1/8 and point amounts are literal on SPY (decision 229); elsewhere x prior close / the chapter's example price (R4 #380). p.path=0 = daily bars, stop assumed hit when the order is unknown [Not from the book].";
macro_rules! concat_notes { ($x:literal) => { concat!("No statistics in the book. Cooper took profits by judgement; this result is the printed entry, stop and overnight rule, not his record. No costs; uptick rule not modelled. [Unstated choices] ", $x) } }

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    vec![
        d("jchr1_lizard_long", "Lizards · buys (day trade)", "Ch 14 · Lizards", "Long", Live, LIZ_LONG, LIZ_NOTES),
        d("jchr1_lizard_short", "Lizards · short sales (day trade)", "Ch 14 · Lizards", "Short", Live, LIZ_SHORT, LIZ_NOTES),
        d("jchr1_expansion_breakout", "Expansion Breakouts / Breakdowns", "Ch 5 · Expansion Breakouts", "Long/Short", Live,
          &["E|\"Today (day one) must be a two-month calendar high.\" \"Today's range (high minus low) must be equal to or larger than the largest daily range of the previous nine trading days.\" (p.20)",
            "E|\"Tomorrow only, buy 1/8 point above today's high.\" (p.20); shorts reversed",
            "X|\"Initial maximum risk (stop) is 1 point under yesterday's close.\" (p.20)", XIT, RUNS],
          concat_notes!("Count 3: two months = 42 trading days; 'strong close' = quarter of the range; the price scale off SPY.")),
        d("jchr1_123_pullback", "1-2-3-Pullbacks", "Ch 6 · 1-2-3-Pullbacks", "Long/Short", NotTestable("same rules as ats_1234 (Connors, developed with Cooper): see that card"),
          &["F|14-day ADX greater than 30 (or RS >= 95); +DI > -DI for buys (p.32)",
            "E|1-2-3 correction: three consecutive lower lows or two lower lows and an inside day; day four only, buy 1/8 above the day-three high (p.32)",
            "X|Initial stop \"near the day-three low\"; \"As the position moves in your favor, you should trail your stops\" (p.32)"],
          "Same rules as ats_1234 (Connors, Advanced Trading Strategies, developed with Cooper) - already in the vault there (with a vault time exit)."),
        d("jchr1_stepping_size", "Stepping in Front of Size", "Ch 7 · Stepping in Front of Size", "Long",
          NotTestable("needs Level II bid/size data; profit taking \"is very subjective\" (p.49)"),
          &["F|ADX > 30 and +DI > -DI or RS >= 95; average volume under 200,000 shares (500,000 in the 2004 postscript); stock up on the day (p.48)",
            "E|Two consecutive higher bids with size (5,000+ shares); pay the offer (p.48-49)", "X|Stop 1/8 under the original 5,000-share bid (p.49)"], ""),
        d("jchr1_expansion_pivot", "Expansion Pivots", "Ch 8 · Expansion Pivots", "Long/Short", Live,
          &["E|\"Today's range is greater than the daily range of the past nine trading sessions.\" \"Either yesterday or today, the stock is trading at or below the 50-day moving average and explodes higher.\" (p.60)",
            "E|\"Tomorrow, buy 1/8 above the explosion-day high.\" (p.60)",
            "X|\"Our initial protective stop is 1 point below the explosion day's close.\" (p.60)", XIT, RUNS],
          concat_notes!("Count 3: 'explodes' = closes beyond the 50-day average; 'strong close'; the price scale off SPY. p.ms=1 = the Guppy MetaStock wording: range above ATR(9), a close crossing of the average today or yesterday, entry beyond the 2-day extreme.")),
        d("jchr1_180", "180's", "Ch 9 · 180's", "Long/Short", Live,
          &["E|Day one closes in the bottom 25% of its range, day two in the top 25% (p.70)",
            "F|Day two close greater than both its 10-day and 50-day moving averages (p.70)",
            "E|\"Day three only, buy 1/8 point above the day-two high.\" (p.70)",
            "X|\"Our initial protective stop is 1 point under our entry.\" (p.70)", XIT, RUNS],
          concat_notes!("Count 2: 'strong close'; the price scale off SPY. p.carry60=1: hold the first night when the setup day is also a 60-day new high/low (p.91). p.ms=1 = MetaStock wording: day one also closes on the other side of both averages, entry beyond the 2-day extreme, stop 1 point from that trigger.")),
        d("jchr1_gilligan", "Gilligan's Island", "Ch 10 · Gilligan's Island", "Long/Short", Live,
          &["E|Buys: gap open to a new two-month low; close at or in the top 50% of the range and at or above the open; next day only buy 1/8 above today's high (p.82)",
            "X|\"Risk 1 point.\" \"Carry the position overnight if it closes strongly.\" (p.82)", XIT, RUNS],
          concat_notes!("Count 3: two months = 42 trading days; 'strong close'; the price scale off SPY. p.ms=1 = MetaStock wording: 40 days, stop 1 point from the trigger.")),
        d("jchr1_boomers", "Boomers", "Ch 11 · Boomers", "Long/Short", Live,
          &["F|ADX > 30 and +DI > -DI or RS >= 95 (shorts: -DI > +DI \"or the stock must be downtrending strongly\") (p.89)",
            "E|Two consecutive inside days (day two inside day one, day three inside day two); day four only buy 1/8 above the day-three high (p.90)",
            "X|\"Our stop will be 1/8 below the day-three low.\" (p.90)", XIT, RUNS],
          concat_notes!("Count 3: ADX and DI only (the 'or RS >= 95' and 'downtrending strongly' routes need a market-wide ranking); 'strong close'; the price scale off SPY. p.ms=1 = MetaStock wording: entry and stop beyond the 3-day extremes.")),
        d("jchr1_slingshots", "Slingshots", "Ch 12 · Slingshots", "Long/Short", Live,
          &["E|Day one new two-month high; day two takes out the day-one low by at least 1/8; day two or three only buy 1/8 above the day-one high (p.98)",
            "X|\"Risk two points.\" (p.98)", XIT, RUNS],
          concat_notes!("Count 3: two months = 42 trading days; 'strong close'; the price scale off SPY. p.ms=1 = our reading of the MetaStock wording: 40 days, and only when day three opens through the trigger.")),
        d("jchr1_whoops", "Whoops", "Ch 13 · Whoops", "Short", Live,
          &["F|Trading under its 10- and 50-day moving averages; previous close below its open (p.105)",
            "E|Today's open at least 1/4 point above yesterday's close; sell short 1/8 below yesterday's close (p.105)",
            "X|Maximum initial risk 1 point; if stopped out re-enter at the entry point (today only); if it moves strongly in your favor move the stop to 1/8 below entry (p.105)", XIT, RUNS],
          concat_notes!("Count 4: 'moves strongly' = 1 point; re-entry once; 'strong close'; the price scale off SPY. p.ms=1 = MetaStock wording: no red-prior-day rule, no re-entry, no stop move. Re-entry and the stop move need the minute path.")),
        d("jchr1_confluence", "Multiple same-day setups", "Ch 16 · Putting the Pieces Together", "Long/Short", Live,
          &["E|Trade only when at least two of Expansion Breakout, Expansion Pivot, 180, Gilligan, Boomer and Lizard point the same way on the same day and none points the other way (pdf p.138, 147)",
            "X|Entry and stop of the first of those in that order", XIT, RUNS],
          concat_notes!("Count 3: which setup gives entry and stop; 'strong close'; the price scale off SPY (and the setups' own choices). His larger size on these days is not modelled; 1-2-3 pullbacks and Slingshots are not counted.")),
        d("jchr1_secondaries", "Secondaries", "Ch 15 · Secondaries", "Long",
          NeedsData("secondary-offering calendar with offering prices (Barron's) - not in the vault"),
          &["F|Close above the 20-day moving average the night the offering is priced (p.120)",
            "E|Buy if the offering opens 1/4 point or more above the offering price (p.120)",
            "X|Stop 1/8 under the offering price; a loser is sold on the close; a winner may be sold on the close or held (p.120)"],
          "Even with the data the winner exit is a choice (\"you have the choice\")."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jchr1_lizard_long" => ("jchr1_lizard", "Lizards", "Buys · day trade"),
        "jchr1_lizard_short" => ("jchr1_lizard", "Lizards", "Short sales · day trade"),
        s if SETUPS.contains(&s) => ("jchr1_setups", "Hit and Run Trading · setups", "Stop entry, overnight on a strong close"),
        s if s.starts_with("jchr1_") => ("jchr1_other", "Hit and Run Trading · other setups", "Not testable"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if SETUPS.contains(&id) || crate::books::jchr2::SETUPS.contains(&id) {
        let mut v = vec![p("tick", "Entry offset in price units (book 1/8; 2004 postscript 0.10)", 0.125, 0.01, 0.25, 0.005),
            p("exit", "0 = overnight on a strong close (appendix), 1 = flat every evening", 0., 0., 1., 1.),
            p("path", "1 = real 1-minute bars (days without minutes make no trade), 0 = [Not from the book] daily bars", 1., 0., 1., 1.),
            p("ladder", "SPY minutes only: 1 = Cooper II ladder (break-even at +3/4, stop +11/16 at +1 3/8)", 0., 0., 1., 1.),
            p("reenter", "SPY minutes only: 1 = re-enter once the same day at the same trigger after a stop", 0., 0., 1., 1.)];
        if id == "jchr2_boomerangs" { v.push(p("ledge", "Ledge length in days (book 5 to 20; breakout against the whole ledge)", 5., 5., 20., 1.)); }
        if id == "jchr1_180" { v.push(p("carry60", "1 = hold the first night when the setup day is a 60-day new high/low (p.91)", 0., 0., 1., 1.)); }
        if id.starts_with("jchr1_") && !matches!(id, "jchr1_expansion_breakout" | "jchr1_confluence") { v.push(p("ms", "1 = the Guppy MetaStock formula wording", 0., 0., 1., 1.)); }
        if id == "jchr1_slingshots" { v.push(p("openstop", "1 = stop 2 points from the open of the day before the entry (MetaStock wording, D050225 p.621-622)", 0., 0., 1., 1.)); }
        return Some(v);
    }
    matches!(id, "jchr1_lizard_long" | "jchr1_lizard_short").then(|| vec![
        p("pct", "Open and close within this % of the range end (book 25)", 25., 10., 40., 5.),
        p("n", "N-trading-day low/high (book 10)", 10., 5., 20., 1.),
        p("tick", "Entry offset in price units (book 1/8; 2004 postscript 0.10)", 0.125, 0.01, 0.25, 0.005),
        p("risk_pts", "Maximum risk in price points (book 1)", 1., 0.25, 5., 0.25),
        p("risk_pct", "[Not from the book] risk as % of entry instead (0 = off, use points)", 0., 0., 3., 0.25),
        p("prior", "1 = the day-one low/high strictly beyond that of the n days BEFORE it (MetaStock wording, D050225 p.621)", 0., 0., 1., 1.),
        p("path", "1 = real 1-minute bars of day two (lane K53; days without minutes make no trade), 0 = [Not from the book] daily bars", 1., 0., 1., 1.), // lane K53
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if SETUPS.contains(&id) { return Some(setups(id, x, from, to, p)); }
    let dir = match id { "jchr1_lizard_long" => 1., "jchr1_lizard_short" => -1., _ => return None };
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (q, n, tick, risk_pts, risk_pct) = (g("pct") / 100., g("n").max(1.) as usize, g("tick"), g("risk_pts"), g("risk_pct"));
    let prior = g("prior") >= 0.5;
    let mut out = vec![];
    if to >= x.r.len() { return Some(out); }
    for t in from.max(n) + 1..=to {
        let s = t - 1; // day one
        let rng = x.h[s] - x.l[s];
        if !(rng > 0.) { continue; }
        let (po, pc) = ((x.o[s] - x.l[s]) / rng, (x.c[s] - x.l[s]) / rng);
        let setup = if dir > 0. {
            po >= 1. - q && pc >= 1. - q && if prior { x.l[s] < x.l[s - n..s].iter().copied().fold(f64::INFINITY, f64::min) }
                else { x.l[s] <= x.l[s + 1 - n..=s].iter().copied().fold(f64::INFINITY, f64::min) }
        } else {
            po <= q && pc <= q && if prior { x.h[s] > x.h[s - n..s].iter().copied().fold(f64::NEG_INFINITY, f64::max) }
                else { x.h[s] >= x.h[s + 1 - n..=s].iter().copied().fold(f64::NEG_INFINITY, f64::max) }
        };
        if !setup { continue; }
        let level = if dir > 0. { x.h[s] + tick } else { x.l[s] - tick };
        if g("path") >= 0.5 { if let Some(z) = lizard_minutes(x, t, dir, level, risk_pts, risk_pct) { out.push(z); } continue; } // lane K53
        if (dir > 0. && x.h[t] < level) || (dir < 0. && x.l[t] > level) { continue; }
        let px = if dir > 0. { x.o[t].max(level) } else { x.o[t].min(level) };
        let risk = if risk_pct > 0. { px * risk_pct / 100. } else { risk_pts };
        let stop = px - dir * risk;
        let hit = if dir > 0. { x.l[t] <= stop } else { x.h[t] >= stop };
        let trade = Trade { dir, legs: vec![Leg { i: t, px, w: 1. }], exit_i: t, exit_px: if hit { stop } else { x.c[t] },
            reason: if hit { "Maximum risk stop".into() } else { "Exit on the close".into() },
            entry_kind: "stop", signal_i: s, open: false, exits: vec![] };
        out.push(if hit { trade } else { crate::intraday::at_close(&x.r[t].ticker, trade) });
    }
    Some(out)
}


// ---- lane K4 block (28 Dec 2026, R4 #1070/#1072): the stop-entry setups
/// Protective stop: a fixed price, or a distance from the fill.
#[derive(Clone, Copy)]
enum Stop { At(f64), Off(f64) }
impl Stop { fn px(self, dir: f64, fill: f64) -> f64 { match self { Stop::At(v) => v, Stop::Off(d) => fill - dir * d } } }

/// An order of setup day `s`, resting on day s+1 (Slingshots: armed on s+1, resting s+1 and s+2).
#[derive(Clone, Copy)]
pub(crate) struct Plan { dir: f64, level: f64, stop: Stop, arm: Option<f64>, cancel: Option<f64>, gap_only: bool, again: bool,
    trail: Option<[(f64, f64); 2]>, // steps: (favourable move from the fill, new stop as fill + dir x offset)
    days: usize, max_hold: usize, loser_out: bool }

pub(crate) struct Ind { s10: Vec<f64>, s50: Vec<f64>, atr: Vec<f64>, pdi: Vec<f64>, mdi: Vec<f64>, adx: Vec<f64>, ledge: usize }

/// The plan of one setup and direction on day s, if its rules hold there.
fn plan(id: &str, x: &Ctx, ind: &Ind, s: usize, dir: f64, k: f64, tick: f64, ms: bool) -> Option<Plan> {
    let (o, h, l, c, up) = (&x.o, &x.h, &x.l, &x.c, dir > 0.);
    let t = tick * k;
    let n = if ms { 40 } else { 42 };
    let hi = |a: usize, b: usize| h[a..=b].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let lo = |a: usize, b: usize| l[a..=b].iter().copied().fold(f64::INFINITY, f64::min);
    let rng = |i: usize| h[i] - l[i];
    let at = |i: usize| (c[i] - l[i]) / (h[i] - l[i]); // close within the range, 0 = low
    let beyond = |a: f64, b: f64| if up { a > b } else { a < b };
    let ext = |a: usize, b: usize| if up { hi(a, b) } else { lo(a, b) };
    let far = |a: usize, b: usize| if up { lo(a, b) } else { hi(a, b) };
    let new_extreme = |fresh: bool| if up == fresh { h[s] > hi(s - n, s - 1) } else { l[s] < lo(s - n, s - 1) };
    let base = Plan { dir, level: ext(s, s) + dir * t, stop: Stop::Off(k), arm: None, cancel: None, gap_only: false, again: false, trail: None, days: 1, max_hold: usize::MAX, loser_out: false };
    match id {
        "jchr1_expansion_breakout" => (new_extreme(true) && (s - 9..s).all(|i| rng(s) >= rng(i))).then(|| Plan { stop: Stop::At(c[s] - dir * k), ..base }),
        "jchr1_expansion_pivot" => {
            let m = &ind.s50;
            if ms {
                let crossed = |a: usize| if up { c[a - 1] <= m[s] && c[a] > m[s] } else { c[a - 1] >= m[s] && c[a] < m[s] };
                let day = if crossed(s - 1) { Some(s - 1) } else if crossed(s) { Some(s) } else { None }?;
                (rng(s) > ind.atr[s]).then(|| Plan { level: ext(s - 1, s) + dir * t, stop: Stop::At(c[day] - dir * k), ..base })
            } else {
                let touched = |i: usize| if up { l[i] <= m[i] } else { h[i] >= m[i] };
                ((s - 9..s).all(|i| rng(s) > rng(i)) && (touched(s) || touched(s - 1)) && beyond(c[s], m[s])).then(|| Plan { stop: Stop::At(c[s] - dir * k), ..base })
            }
        }
        "jchr1_180" => {
            let (first, second) = if up { (at(s - 1) <= 0.25, at(s) >= 0.75) } else { (at(s - 1) >= 0.75, at(s) <= 0.25) };
            let side = beyond(c[s], ind.s10[s]) && beyond(c[s], ind.s50[s]);
            if !(first && second && side) { return None; }
            if !ms { return Some(base); }
            let level = ext(s - 1, s) + dir * t;
            (beyond(ind.s10[s], c[s - 1]) && beyond(ind.s50[s], c[s - 1])).then(|| Plan { level, stop: Stop::At(level - dir * k), ..base })
        }
        "jchr1_gilligan" => {
            let gap = if up { o[s] < lo(s - n, s - 1) } else { o[s] > hi(s - n, s - 1) };
            let close = if up { at(s) >= 0.5 && c[s] >= o[s] } else { at(s) <= 0.5 && c[s] <= o[s] };
            (gap && close).then(|| if ms { Plan { stop: Stop::At(base.level - dir * k), ..base } } else { base })
        }
        "jchr1_boomers" => {
            let trend = ind.adx[s] > 30. && beyond(ind.pdi[s], ind.mdi[s]);
            let inside = |i: usize| h[i] <= h[i - 1] && l[i] >= l[i - 1];
            if !(trend && inside(s - 1) && inside(s)) { return None; }
            let (a, b) = if ms { (s - 2, s) } else { (s, s) };
            Some(Plan { level: ext(a, b) + dir * t, stop: Stop::At(far(a, b) - dir * t), ..base })
        }
        "jchr1_slingshots" => new_extreme(true).then(|| Plan { stop: Stop::Off(2. * k), arm: Some(far(s, s) - dir * t), gap_only: ms, days: 2, ..base }),
        "jchr1_whoops" => (!up && c[s] < ind.s10[s] && c[s] < ind.s50[s] && (ms || c[s] < o[s]) && o.get(s + 1).is_some_and(|&v| v >= c[s] + 0.25 * k))
            .then(|| Plan { level: c[s] - t, again: !ms, trail: (!ms).then_some([(k, t), (f64::INFINITY, 0.)]), ..base }),
        "jchr1_lizard" => { // the printed Lizard setup, for the confluence count
            let (po, pc) = ((o[s] - l[s]) / rng(s), at(s));
            let ok = if up { po >= 0.75 && pc >= 0.75 && l[s] <= lo(s - 9, s) } else { po <= 0.25 && pc <= 0.25 && h[s] >= hi(s - 9, s) };
            ok.then_some(base)
        }
        _ => plan2(id, x, ind, s, dir, k, t, base),
    }
}

/// Cooper II setups (R4 #1073). `base` = stop entry beyond day s, 1 point risk.
fn plan2(id: &str, x: &Ctx, ind: &Ind, s: usize, dir: f64, k: f64, t: f64, base: Plan) -> Option<Plan> {
    let (o, h, l, c, up) = (&x.o, &x.h, &x.l, &x.c, dir > 0.);
    let hi = |a: usize, b: usize| h[a..=b].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let lo = |a: usize, b: usize| l[a..=b].iter().copied().fold(f64::INFINITY, f64::min);
    let rng = |i: usize| h[i] - l[i];
    let beyond = |a: f64, b: f64| if up { a > b } else { a < b };
    let ext = |a: usize, b: usize| if up { hi(a, b) } else { lo(a, b) };
    let far = |a: usize, b: usize| if up { lo(a, b) } else { hi(a, b) };
    let new_n = |i: usize, n: usize, high: bool| i >= n && if high { h[i] > hi(i - n, i - 1) } else { l[i] < lo(i - n, i - 1) };
    let inside = |i: usize, of: usize| h[i] <= h[of] && l[i] >= l[of];
    let widest = |i: usize, n: usize| (i + 1 - n..i).all(|j| rng(i) >= rng(j));
    let third = |i: usize| (i - 9..i).filter(|&j| rng(j) > rng(i)).count() <= 2;
    let width = |a: usize, b: usize| (hi(a, b) - lo(a, b)) / c[b];
    let base = Plan { loser_out: true, ..base };
    match id {
        // sideways = the 10 days before the breakout stay within 10% of price (both our choice)
        "jchr2_flat_top_xbo" => (new_n(s, 42, up) && widest(s, 10) && width(s - 10, s - 1) <= 0.10).then(|| Plan { stop: Stop::At(c[s] - dir * k), ..base }),
        "jchr2_reversal_new_highs" => (l[s] < l[s - 1] && h[s] > h[s - 1] && widest(s, 5) && new_n(s, 60, up)).then_some(base),
        "jchr2_elb" => {
            // s = the second inside day after day one (s - 2); the order rests until day one's high or low trades
            let d = s - 2;
            (new_n(d, 60, up) && inside(s - 1, d) && inside(s, d))
                .then(|| Plan { level: ext(d, d) + dir * t, cancel: Some(far(d, d)), days: usize::MAX, ..base })
        }
        "jchr2_jack_in_the_box" => (new_n(s - 1, 60, up) && widest(s - 1, 10) && inside(s, s - 1)).then(|| Plan { level: ext(s - 1, s - 1) + dir * t, ..base }),
        "jchr2_v_thrust" => {
            // the 60-day high 5 to 7 sessions ago leaves 3 to 5 sell-off days before yesterday (= s), the most that fits "within the past seven sessions"; "sharp" = 5% off the high
            if !up || h[s] <= h[s - 1] { return None; }
            (s - 6..=s - 4).any(|d| new_n(d, 60, true) && (lo(d + 1, s - 1) <= h[d] * 0.95) && hi(d + 1, s) < h[d]).then_some(base)
        }
        "jchr2_erds" => (!up && new_n(s - 1, 60, true) && third(s - 1) && c[s] < o[s] && third(s)).then_some(base),
        "jchr2_boomerangs" => {
            // dir is the trade: fade a breakout against it. b = breakout day, entry days b+1..b+3
            let b = s;
            let trend = ind.adx[b] > 30. && if up { c[b] < ind.s50[b] } else { c[b] > ind.s50[b] };
            let n = ind.ledge;
            let ledge = width(b - n, b - 1) <= 0.10;
            let broke = if up { l[b] < lo(b - n, b - 1) } else { h[b] > hi(b - n, b - 1) };
            (trend && ledge && broke).then(|| Plan { days: 3, ..base })
        }
        "jchr2_turtle_soup_expansion" => {
            // short: s makes or follows a new 20-day high whose predecessor is 4+ days old, and closes back under it with a wide range
            let fails = |d: usize| {
                if !new_n(d, 20, !up) { return false; }
                let prior = (d - 20..d).max_by(|&a, &b| if up { l[b].total_cmp(&l[a]) } else { h[a].total_cmp(&h[b]) }).unwrap_or(d);
                let level = if up { l[prior] } else { h[prior] };
                d - prior >= 4 && beyond(c[s], level) && (s - 4..s).all(|j| rng(s) > rng(j))
            };
            (fails(s) || fails(s - 1)).then_some(base)
        }
        _ => None, // jchr2_iguanas: weekly, in `iguana`
    }
    .or_else(|| (id == "jchr2_iguanas" && !up).then(|| iguana(x, s, k, t, base)).flatten())
}

/// Weekly reversal at a four-week high; s = the week's last day. Short under the week's low Monday or Tuesday.
fn iguana(x: &Ctx, s: usize, k: f64, t: f64, base: Plan) -> Option<Plan> {
    let week = |i: usize| crate::books::atm00::week_of(&x.r[i].date);
    let w = week(s);
    if x.r.get(s + 1).is_none_or(|r| crate::books::atm00::week_of(&r.date) == w) { return None; }
    let a = (0..=s).rev().take_while(|&i| week(i) == w).last()?;
    let (h, l, o) = (x.h[a..=s].iter().copied().fold(f64::NEG_INFINITY, f64::max), x.l[a..=s].iter().copied().fold(f64::INFINITY, f64::min), x.o[a]);
    let top = x.h[a - 20..a].iter().copied().fold(f64::NEG_INFINITY, f64::max); // the four weeks before
    let quarter = h > top && o <= l + 0.25 * (h - l) && x.c[s] <= l + 0.25 * (h - l);
    let gap = o > top && x.c[s] < o;
    let days = (s + 1..x.r.len().min(s + 3)).take_while(|&i| week(i) == week(s + 1)).count();
    (quarter || gap).then(|| Plan { level: l - t, stop: Stop::Off(k), days, max_hold: 5, ..base })
}

/// The setups jchr1_confluence counts; entry and stop come from the first that fires.
const AGREE: [&str; 6] = ["jchr1_expansion_breakout", "jchr1_expansion_pivot", "jchr1_180", "jchr1_gilligan", "jchr1_boomers", "jchr1_lizard"];

/// The order of day s for a card. Opposite signals on the same day = stay out.
fn signal(id: &str, x: &Ctx, ind: &Ind, s: usize, k: f64, tick: f64, ms: bool) -> Option<Plan> {
    let side = |dir: f64| -> (usize, Option<Plan>) {
        if id != "jchr1_confluence" { let q = plan(id, x, ind, s, dir, k, tick, ms); return (q.iter().count(), q); }
        let v: Vec<Plan> = AGREE.iter().filter_map(|i| plan(i, x, ind, s, dir, k, tick, false)).collect();
        (v.len(), v.first().copied())
    };
    let need = if id == "jchr1_confluence" { 2 } else { 1 };
    match (side(1.), side(-1.)) { ((n, q), (0, _)) | ((0, _), (n, q)) if n >= need => q, _ => None }
}

#[derive(Clone)]
struct D { dead: bool, armed: bool, pos: Option<(f64, f64)>, done: Vec<(f64, f64)> } // pos = (fill, stop); done = (fill, exit)

/// One entry day. Returns the armed state, the stopped-out trades and the position still open at the close.
fn entry_day(x: &Ctx, i: usize, q: &Plan, armed: bool, path: bool) -> Option<D> {
    let (dir, up) = (q.dir, q.dir > 0.);
    let mut s = D { dead: false, armed: armed || q.arm.is_none(), pos: None, done: vec![] };
    if !path {
        // daily bars: arm and entry in one bar count only when the open is already beyond the arm; the stop is assumed hit
        if !s.armed { let a = q.arm?; s.armed = if up { x.l[i] <= a } else { x.h[i] >= a }; if !s.armed || !(if up { x.o[i] <= a } else { x.o[i] >= a }) { return Some(s); } }
        if if up { x.h[i] >= q.level } else { x.l[i] <= q.level } {
            let fill = if up { x.o[i].max(q.level) } else { x.o[i].min(q.level) };
            let st = q.stop.px(dir, fill);
            if if up { x.l[i] <= st } else { x.h[i] >= st } { s.done.push((fill, st)); } else { s.pos = Some((fill, st)); }
        } else if let Some(c) = q.cancel { s.dead = if up { x.l[i] < c } else { x.h[i] > c }; }
        return Some(s);
    }
    let m = crate::intraday_w2b::day(x, i)?;
    walk_day(&m, q, &mut s);
    Some(s)
}

/// Runs one day's minutes over the plan's resting orders.
fn walk_day(m: &[crate::intraday::Bar1], q: &Plan, s: &mut D) {
    use crate::books::n1intra::{minute, Ord};
    let (dir, up) = (q.dir, q.dir > 0.);
    let max = if q.again { 2 } else { 1 };
    let next = |fill: f64, st: f64| q.trail.and_then(|v| v.into_iter().find(|&(_, off)| dir * (st - (fill + dir * off)) < -1e-9));
    let orders = |s: &D| -> Vec<Ord> {
        if s.dead { return vec![]; }
        if !s.armed { return vec![Ord { up: !up, lv: q.arm.unwrap_or(f64::NAN), tag: 0 }]; }
        match s.pos {
            None if s.done.len() < max => {
                let mut v = vec![Ord { up, lv: q.level, tag: 1 }];
                if let Some(c) = q.cancel { if s.done.is_empty() { v.push(Ord { up: !up, lv: c, tag: 4 }); } }
                v
            }
            None => vec![],
            Some((fill, st)) => {
                let mut v = vec![Ord { up: !up, lv: st, tag: 2 }];
                if let Some((go, _)) = next(fill, st) { if go.is_finite() { v.push(Ord { up, lv: fill + dir * go, tag: 3 }); } }
                v
            }
        }
    };
    let fill = |s: &mut D, tag: u8, px: f64| match tag {
        0 => s.armed = true,
        1 => s.pos = Some((px, q.stop.px(dir, px))),
        2 => if let Some((e, _)) = s.pos.take() { s.done.push((e, px)) },
        4 => s.dead = true,
        _ => if let Some((e, st)) = s.pos { if let Some((_, off)) = next(e, st) { s.pos = Some((e, e + dir * off)) } },
    };
    for b in m { let adv = s.pos.is_some() && !up; minute(b, s, &orders, &fill, adv); }
}

pub(crate) fn setups(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let schema = params(id).unwrap_or_default();
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let (tick, flat, path, ms, carry) = (g("tick"), g("exit") >= 0.5, g("path") >= 0.5, g("ms") >= 0.5, g("carry60") >= 0.5);
    let open_stop = g("openstop") >= 0.5;
    let mut out = vec![];
    if to >= x.r.len() { return out; }
    let cl: Vec<f64> = x.r.iter().map(|r| r.close).collect();
    let (ladder, again) = (path && g("ladder") >= 0.5, path && g("reenter") >= 0.5);
    let (pdi, mdi, adx) = crate::books::ats::dmi3(x.r, 14);
    let ind = Ind { s10: crate::connors::sma(&cl, 10), s50: crate::connors::sma(&cl, 50), atr: crate::connors::atr(x.r, 9), pdi, mdi, adx, ledge: (g("ledge") as usize).clamp(5, 20) };
    // the chapter's example price (median of the printed entries), for the scale off SPY (R4 #380)
    let reference = match id { "jchr1_expansion_breakout" => 60.06, "jchr1_expansion_pivot" => 68.75, "jchr1_180" => 60., "jchr1_gilligan" => 43.625,
        "jchr1_boomers" => 53.56, "jchr1_slingshots" => 43.75, "jchr1_whoops" => 47.625,
        "jchr2_flat_top_xbo" => 43.6875, "jchr2_reversal_new_highs" => 63.25, "jchr2_elb" => 54.5625, "jchr2_jack_in_the_box" => 45.9375, "jchr2_v_thrust" => 89.875,
        "jchr2_erds" => 54.28125, "jchr2_boomerangs" => 66.75, "jchr2_turtle_soup_expansion" => 43.375, "jchr2_iguanas" => 51.6875, _ => 60. };
    let mut free = from; // first day a new entry may happen: one position at a time
    for s in 60..to {
        if s + 1 < free { continue; }
        let k = if x.r[s].ticker == "SPY" { 1. } else { x.c[s] / reference };
        let Some(mut q) = signal(id, x, &ind, s, k, tick, ms) else { continue };
        if x.r[s].ticker == "SPY" { // R4 #1073 options, SPY minutes only
            if ladder { q.trail = Some([(0.75 * k, 0.), (1.375 * k, 0.6875 * k)]); }
            q.again |= again;
        }
        let mut armed = false;
        for i in s + 1..=s.saturating_add(q.days).min(to) {
            if i < free.max(from) { break; }
            if open_stop { q.stop = Stop::At(x.o[i - 1] - q.dir * 2. * k); }
            if q.gap_only && i == s + 2 && !(if q.dir > 0. { x.o[i] >= q.level } else { x.o[i] <= q.level }) { break; }
            let day = if q.gap_only && i == s + 1 { entry_day(x, i, &Plan { level: q.dir * f64::INFINITY, ..q }, armed, path) } else { entry_day(x, i, &q, armed, path) };
            let Some(day) = day else { break };
            armed = day.armed;
            if !armed || (day.dead && day.done.is_empty() && day.pos.is_none()) { break; }
            if day.done.is_empty() && day.pos.is_none() { continue; }
            for &(e, xp) in &day.done {
                out.push(Trade { dir: q.dir, legs: vec![Leg { i, px: e, w: 1. }], exit_i: i, exit_px: xp, reason: "Protective stop".into(), entry_kind: "stop", signal_i: s, open: false, exits: vec![] });
                free = i + 1;
            }
            if let Some((e, st)) = day.pos {
                let keep = carry && if q.dir > 0. { x.h[s] > x.h[s - 60..s].iter().copied().fold(f64::NEG_INFINITY, f64::max) } else { x.l[s] < x.l[s - 60..s].iter().copied().fold(f64::INFINITY, f64::min) };
                let z = hold(x, to, i, &q, e, st, flat, keep, path);
                free = z.0 + 1;
                let trade = Trade { dir: q.dir, legs: vec![Leg { i, px: e, w: 1. }], exit_i: z.0, exit_px: z.1, reason: z.2.into(), entry_kind: "stop", signal_i: s, open: z.3, exits: vec![] };
                out.push(if z.2 == "Exit on the close" { crate::intraday::at_close(&x.r[i].ticker, trade) } else { trade });
            }
            break;
        }
    }
    out
}

/// From the entry day's close: hold on a close in the favourable quarter, else out at the close; the stop stays (R4 #1072).
/// Cooper II also never holds a loser (R4 #1073).
fn hold(x: &Ctx, to: usize, entry: usize, q: &Plan, fill: f64, mut stop: f64, flat: bool, keep_first: bool, path: bool) -> (usize, f64, &'static str, bool) {
    let dir = q.dir;
    let mut i = entry;
    loop {
        let r = x.h[i] - x.l[i];
        let strong = r > 0. && if dir > 0. { (x.c[i] - x.l[i]) / r >= 0.75 } else { (x.h[i] - x.c[i]) / r >= 0.75 };
        let loser = q.loser_out && dir * (x.c[i] - fill) <= 0.;
        let last = i + 1 - entry >= q.max_hold;
        if flat || last || loser || !(strong || (keep_first && i == entry)) { return (i, x.c[i], "Exit on the close", false); }
        if i == to { return (i, x.c[i], "open", true); }
        i += 1;
        if let (Some(_), true, Some(m)) = (q.trail, path, crate::intraday_w2b::day(x, i)) {
            let mut s = D { dead: false, armed: true, pos: Some((fill, stop)), done: vec![] };
            walk_day(&m, &Plan { again: false, ..*q }, &mut s);
            if let Some(&(_, px)) = s.done.first() { return (i, px, "Protective stop", false); }
            stop = s.pos.map_or(stop, |p| p.1);
            continue;
        }
        if dir * (x.o[i] - stop) <= 0. { return (i, x.o[i], "Protective stop", false); }
        if if dir > 0. { x.l[i] <= stop } else { x.h[i] >= stop } { return (i, stop, "Protective stop", false); }
    }
}
// ---- end lane K4 block

// ---- lane K53 block (5 Nov 2026, decision #229 (1); authors/titles-1030/K53.tsv)
/// Day two on real 1-minute bars: the entry stop fills on the first minute that reaches it (at the level, or the minute's
/// open when it opened through it); the 1-point stop works from the fill on, in minute order (books::n1intra::minute,
/// the K46 walker: open, nearer extreme, farther extreme, close); not stopped -> out on the day's close.
fn lizard_minutes(x: &Ctx, t: usize, dir: f64, level: f64, risk_pts: f64, risk_pct: f64) -> Option<Trade> {
    use crate::books::n1intra::{minute, Ord};
    #[derive(Clone)]
    struct S { pos: Option<(f64, f64)>, out: Option<f64> } // (fill, stop), stop exit
    let m = crate::intraday_w2b::day(x, t)?;
    let orders = |s: &S| -> Vec<Ord> { match s.pos { None => vec![Ord { up: dir > 0., lv: level, tag: 1 }], Some(_) if s.out.is_some() => vec![], Some((_, st)) => vec![Ord { up: dir < 0., lv: st, tag: 2 }] } };
    let fill = |s: &mut S, tag: u8, px: f64| if tag == 1 { s.pos = Some((px, px - dir * if risk_pct > 0. { px * risk_pct / 100. } else { risk_pts })) } else { s.out = Some(px) };
    let mut s = S { pos: None, out: None };
    for q in &m { let adv = s.pos.is_some() && dir < 0.; minute(q, &mut s, &orders, &fill, adv); if s.out.is_some() { break; } }
    let (px, _) = s.pos?;
    let (xp, why) = match s.out { Some(v) => (v, "Maximum risk stop"), None => (x.c[t], "Exit on the close") };
    let trade = Trade { dir, legs: vec![Leg { i: t, px, w: 1. }], exit_i: t, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: t - 1, open: false, exits: vec![] };
    Some(if s.out.is_some() { trade } else { crate::intraday::at_close(&x.r[t].ticker, trade) })
}
// ---- end lane K53 block

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn hand_checked_setups() {
        let mut r: Vec<Row> = (0..80).map(|i| Row { ticker: "SPY".into(), date: format!("2000-{:03}", i),
            open: 50., high: 51., low: 49., close: 50., volume: None }).collect();
        r[69] = Row { open: 50.5, high: 51., low: 49.5, close: 49.6, ..r[69].clone() }; // day one: bottom 25%
        r[70] = Row { open: 49.8, high: 52., low: 49.7, close: 51.9, ..r[70].clone() }; // day two: top 25%, above both averages
        r[71] = Row { open: 52., high: 54., low: 51.5, close: 53.8, ..r[71].clone() }; // buy 52.125, stop 51.125, strong close: hold
        r[72] = Row { open: 54., high: 55., low: 53., close: 53.2, ..r[72].clone() }; // weak close: out
        let daily = Params::from([("path".to_string(), 0.0)]);
        let t = run("jchr1_180", &Ctx::new(&r, &r, &[]), 0, 79, &daily).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 71, 52.125, 72, 53.2));
        let flat = Params::from([("path".to_string(), 0.0), ("exit".to_string(), 1.0)]);
        let t = run("jchr1_180", &Ctx::new(&r, &r, &[]), 0, 79, &flat).unwrap();
        assert_eq!((t[0].exit_i, t[0].exit_px), (71, 53.8));
        r[72] = Row { open: 50., high: 50.5, low: 49.5, close: 50.2, ..r[72].clone() }; // gap under the stop
        let t = run("jchr1_180", &Ctx::new(&r, &r, &[]), 0, 79, &daily).unwrap();
        assert_eq!((t[0].exit_i, t[0].exit_px), (72, 50.));
    }
    #[test]
    fn hand_checked_cooper2_jack_in_the_box() {
        let mut r: Vec<Row> = (0..80).map(|i| Row { ticker: "SPY".into(), date: format!("2000-{:03}", i),
            open: 50., high: 51., low: 49., close: 50., volume: None }).collect();
        r[69] = Row { open: 51., high: 55., low: 50., close: 54., ..r[69].clone() }; // 60-day high, widest range
        r[70] = Row { open: 53., high: 54., low: 51., close: 53., ..r[70].clone() }; // inside day
        r[71] = Row { open: 54.6, high: 57., low: 54.5, close: 56.9, ..r[71].clone() }; // buy 55.0625, winner and strong: hold
        r[72] = Row { open: 57., high: 57.5, low: 55.5, close: 56., ..r[72].clone() }; // weak close: out
        let daily = Params::from([("path".to_string(), 0.0)]);
        let t = crate::books::jchr2::run("jchr2_jack_in_the_box", &Ctx::new(&r, &r, &[]), 0, 79, &daily).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (71, 55.0625, 72, 56.));
        r[71] = Row { high: 55.1, close: 55., ..r[71].clone() }; // strong close but a loser: never held overnight
        let t = crate::books::jchr2::run("jchr2_jack_in_the_box", &Ctx::new(&r, &r, &[]), 0, 79, &daily).unwrap();
        assert_eq!((t[0].exit_i, t[0].exit_px), (71, 55.));
    }
    #[test]
    fn boomerang_ledge_is_the_printed_range_and_defaults_to_five() {
        let d = crate::books::jchr2::params("jchr2_boomerangs").unwrap().into_iter().find(|d| d.key == "ledge").unwrap();
        assert_eq!((d.def, d.min, d.max), (5., 5., 20.));
        assert!(!crate::books::jchr2::params("jchr2_erds").unwrap().iter().any(|d| d.key == "ledge"));
    }
    #[test]
    fn hand_checked_lizard_long_and_short() {
        let mut r: Vec<Row> = (0..20).map(|i| Row { ticker: "T".into(), date: format!("2000-{:03}", i),
            open: 50., high: 51., low: 49., close: 50., volume: None }).collect();
        r[15] = Row { open: 50.8, high: 51., low: 47., close: 50.9, ..r[15].clone() }; // tail: 10-day low, O and C in top 25%
        r[16] = Row { open: 50.5, high: 52.5, low: 50.4, close: 52., ..r[16].clone() }; // buy 51.125, stop 50.125 not hit
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jchr1_lizard_long", &x, 0, 19, &Params::from([("path".to_string(), 0.0)])).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_px), (16, 51.125, 52.));
        assert!(run("jchr1_secondaries", &x, 0, 19, &Params::new()).is_none());
        r[16].low = 50.; // now the 1-point stop at 50.125 is hit
        let t = run("jchr1_lizard_long", &Ctx::new(&r, &r, &[]), 0, 19, &Params::from([("path".to_string(), 0.0)])).unwrap();
        assert_eq!(t[0].exit_px, 50.125);
        // short: 10-day high with open and close in the bottom 25%, gap below the entry fills at the open
        let mut r: Vec<Row> = (0..20).map(|i| Row { ticker: "T".into(), date: format!("2000-{:03}", i),
            open: 50., high: 51., low: 49., close: 50., volume: None }).collect();
        r[15] = Row { open: 49.2, high: 53., low: 49., close: 49.1, ..r[15].clone() };
        r[16] = Row { open: 48.5, high: 49., low: 47., close: 47.5, ..r[16].clone() };
        let t = run("jchr1_lizard_short", &Ctx::new(&r, &r, &[]), 0, 19, &Params::from([("path".to_string(), 0.0)])).unwrap();
        assert_eq!((t.len(), t[0].legs[0].px, t[0].exit_px), (1, 48.5, 47.5));
    }
}
