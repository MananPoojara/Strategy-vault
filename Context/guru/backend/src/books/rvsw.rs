//! Marc Rivalland, "Marc Rivalland on Swing Trading" (modified Gann 3-bar/1-bar swing chart; pdf pp.43-59, 66, 73, 78-84, 208; catalogue row D044396). Book id `rvsw`.
//! LIVE (R4 #489b, K3 17 Dec 2026): the equity-percent daily version of Appendix 2 (stop to entry at +6 percent, profit at +11 percent). The NASDAQ 100 point rules (a-e, RSI, blackout) are not coded.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::options as opt;

pub const BOOK: &str = "rvsw";
const ID: &str = "rvsw_swing_chart";
pub const PUT: &str = "rvsw_long_tail_put";
const PUT_NOTE: &str = "[3 card-specific unstated choices (R4 #1055)] Printed (pdf pp.190-192): write a naked put at or slightly below the money, nearest expiry month, on a long tail down buy signal (p.118: a fall of about 20 boxes, then the first 3-box reversal up). Choices: (1) the box scale is Dorsey's standard table (card dopfc_long_tail_down), the book prints none; (2) strike = the highest traded strike at or below the signal day's close; (3) held to expiry, no stop. Adaptation: SPY, QQQ, IWM option chains (no single-stock options held); sold at the signal day's close.";
const NOTE: &str = "[Declared version (R4 #340/#380), 4 counted unstated readings (#339/#489b); the equity-percent version of Appendix 2 only] Printed (pp.43-59, 78-79, 208): an up day has a higher high and a higher low than the previous day, a down day a lower high and a lower low, inside days are ignored (p.43); a countertrend swing is 3 or more days (Mod 1, p.46-47: a 3-bar chart sets the trade up and a 1-bar chart activates it): after a rally of at least 3 up days in a downtrend a stop order to sell sits below the previous day's low and is moved up each day, the stop loss goes just above the assumed swing high (the rally's highest high); a third day that is an outside day with a higher high is part of the rally and the sell stop below the second day's low is hit on that day (Mod 2, p.47-48); the trend turns down when the last swing low is breached by about 0.5 percent for equities (turns up when the last swing high is) and the trade is taken on the breach (p.40-41, 56-57); with no nearby swing point the stop is 2.5 percent (p.79); Appendix 2 rules for a stock (Rio Tinto): stop and entry orders 6p (about 0.5 percent) beyond the level, stop moved to entry after the trade is 6 percent in profit, profits taken at 11 percent (p.208). Not coded: the doubling up in linear phases, the half position at 11 percent and the rest at 25 percent or an extreme RSI, the NASDAQ 100 point rules, the false-start and failed-signal pages (pp.62-73), and the author's discretion in the Rio Tinto trade list (the printed list is not matched: it kills and avoids trades by judgement). Counted readings (the complex swing is the first): (1) complex swings are not coded: a swing is 3 or more up (down) days, inside days skipped, where one single day against a run that is still under 3 days is an interruption that does not break it (Mod 3, p.49-51, coded as printed), while a swing with two or more interrupting days is not coded (in the code the first interrupting day is skipped and the second starts the opposite run at 1 instead of 2, one day short for a genuine two-day opposite move) (the book says to back off when unclear, p.55); (2) nearby swing point: the change-of-trend stop is the last opposite swing point beyond the 0.5 percent order offset when that is within 2.5 percent of the entry, else 2.5 percent from the entry; (3) when a continuation order and a change-of-trend breach both fall on one day the change of trend is taken and the continuation order is dropped; (4) the start state: there is no trend until the first breach of a confirmed swing point, swing points are confirmed from the first run of 3 or more days. Conventions: orders fill at their level or at the open when it gaps through; the stop is tested first, then the 11 percent target; the stop moves to entry once the day's high (low) has touched 6 percent in profit (App.2 says after the swing has moved 6 percent in your favour), effective from the next day; management starts the day after entry; one position at a time, a change-of-trend breach against an open position closes it at the breach level; an open trade at the end is marked at the last close. Nothing is compared with the printed NASDAQ 100 or Rio Tinto lists. No costs.";

/// The two plans for a long-term holder (p.187-189). Trades are the hedge (a short against shares held).
const HEDGE_A: &str = "rvsw_hedge_a";
const HEDGE_B: &str = "rvsw_hedge_b";

fn hedge_def(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Swing charting", session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    let mut v = vec![
        hedge_def(HEDGE_A, "Rivalland Plan A: hedge a long holding on a swing-chart change of trend down", &[
            "E|Sell (or hedge) when the swing chart signals a change of trend to the downside (p.187)",
            "X|2 percent stop, lowered to entry once the market has moved 2 percent in favour; back long on the stop or on a change of trend up (p.187)",
            "F|Ignore signals after 7 December (p.187)",
        ], "R4 #1055 (rows 876), NOT COMPILED. Rivalland p.187-189, written for the FTSE. The trades shown are the hedge only; the gain from holding is not included. The book prints the 1995 and 1998 FTSE sales; not yet compared."),
        hedge_def(HEDGE_B, "Rivalland Plan B: hedge a long holding on a downward linear-phase signal", &[
            "E|Sell only when the swing chart signals a downward linear phase (p.187)",
            "X|2 percent stop; back long on the stop, a change of trend up, or after a 15 percent fall (p.187)",
            "F|Ignore signals after 7 December (p.187)",
        ], "R4 #1055 (row 877), NOT COMPILED. Rivalland p.187-189, written for the FTSE; the author calls the 15 percent an arbitrary choice. The trades shown are the hedge only. Every downward continuation signal of the chart is taken while no hedge is open."),
    ];
    v.insert(0, StrategyDef { id: ID, name: "Rivalland modified Gann swing chart (3-bar set-up, 1-bar trigger), equity-percent stops and targets", group: "Swing charting", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|A countertrend swing of 3 or more days against the trend (up day = higher high and higher low, inside days ignored); the trend turns when the last swing point is breached by about 0.5 percent (pp.43-59)",
            "E|After a 3-day rally in a downtrend sell below the previous day's low (mirror in an uptrend); a breach of the last swing point is a change-of-trend entry (pp.46-48, 56-57)",
            "X|Stop just beyond the assumed swing point (2.5 percent when none is near), stop to entry after 6 percent, profit at 11 percent (pp.78-79, 208)",
        ],
        notes: NOTE, claim: claim("NASDAQ 100 Apr 2001 to Apr 2002: 13 trades", "n/a", "11 winners, 2 losers, +2624 points (book)", "days to weeks", "NASDAQ 100, 2001-2002") });
    v.push(StrategyDef { id: PUT, name: "Rivalland naked put on a long tail down buy signal", group: "Swing charting", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"By writing a naked put at or slightly below the money\" (p.190) on \"a long tail down buy signal\" (p.191); \"it is best to choose the nearest expiry month\" (p.192)",
            "X|Held to expiry: the premium is kept, or the put is exercised (pp.191-192)",
        ],
        notes: PUT_NOTE, claim: None });
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { PUT => Some(("rvsw_put", "Rivalland naked puts", "long tail down buy signal")), ID => Some(("rvsw", "Rivalland swing chart", "3-bar set-up, 1-bar trigger")), HEDGE_A => Some(("rvsw", "Rivalland swing chart", "Plan A hedge")), HEDGE_B => Some(("rvsw", "Rivalland swing chart", "Plan B hedge")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == PUT { return Some(vec![ParamDef { key: "tail", label: "Boxes in the down column (printed about 20)", def: 20., min: 5., max: 40., step: 1. }]); }
    if id == HEDGE_A || id == HEDGE_B {
        let mut v = vec![
            ParamDef { key: "buf", label: "Order offset beyond a level, percent (0.5)", def: 0.5, min: 0.1, max: 2., step: 0.1 },
            ParamDef { key: "run", label: "Days of a countertrend swing (3)", def: 3., min: 2., max: 6., step: 1. },
            ParamDef { key: "stop", label: "Stop, percent (2)", def: 2., min: 0.5, max: 10., step: 0.5 },
        ];
        v.push(if id == HEDGE_A { ParamDef { key: "be", label: "Stop to entry after a move in favour of, percent (2)", def: 2., min: 0.5, max: 10., step: 0.5 } }
            else { ParamDef { key: "fall", label: "Back long after a fall of, percent (15)", def: 15., min: 5., max: 40., step: 1. } });
        return Some(v);
    }
    (id == ID).then(|| vec![
        ParamDef { key: "buf", label: "Order offset beyond a level, percent (0.5)", def: 0.5, min: 0.1, max: 2., step: 0.1 },
        ParamDef { key: "be", label: "Stop to entry after, percent (6)", def: 6., min: 2., max: 20., step: 1. },
        ParamDef { key: "tgt", label: "Profit target, percent (11)", def: 11., min: 3., max: 40., step: 1. },
        ParamDef { key: "cap", label: "Stop when no swing point is near, percent (2.5)", def: 2.5, min: 1., max: 10., step: 0.5 },
        ParamDef { key: "run", label: "Days of a countertrend swing (3)", def: 3., min: 2., max: 6., step: 1. },
        ParamDef { key: "trig", label: "Trigger bars (1; 2 for slow shares, author unsure)", def: 1., min: 1., max: 2., step: 1. },
        ParamDef { key: "sar", label: "1 = plain swing chart, stop and reverse on change of trend only", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "pts", label: "Point rules: 0 off, 1 FTSE, 2 Dow, 3 NASDAQ 100 (1999-2002 levels)", def: 0., min: 0., max: 3., step: 1. },
        ParamDef { key: "add", label: "1 = double up in linear phases", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "bb", label: "1 = close the added unit on the third 21-day Bollinger band cross", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "filt", label: "1 = no entries after 7 December or against an extreme 5-week RSI", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "rsix", label: "1 = take profits on extreme 5-day RSI", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "half", label: "1 = half off at the target, rest at 25 percent or extreme RSI", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "pfx", label: "Exit on point-and-figure signal, box size in points (0 off)", def: 0., min: 0., max: 25., step: 5. },
        ParamDef { key: "rev", label: "False breakout: 0 hold, 1 exit, 2 reverse", def: 0., min: 0., max: 2., step: 1. },
    ])
}

struct Pos { d: f64, e: usize, ep: f64, stop: f64, tgt: f64, tgt2: f64, be: f64, arm: bool, cot: bool, add: bool, level: f64, left: f64, exits: Vec<(usize, f64, f64)>, crosses: usize }

fn close_out(q: &Pos, i: usize, px: f64, why: &str, open: bool) -> Trade {
    let mut exits = q.exits.clone();
    let mut exit_px = px;
    if !exits.is_empty() { exits.push((i, px, q.left)); exit_px = exits.iter().map(|e| e.1 * e.2).sum(); }
    Trade { dir: q.d, legs: vec![Leg { i: q.e, px: q.ep, w: 1. }], exit_i: i, exit_px, reason: why.into(), entry_kind: "stop", signal_i: i, open, exits }
}

/// Wilder RSI of a close series.
fn rsi(c: &[f64], n: usize) -> Vec<f64> {
    let (mut u, mut d) = (0.0, 0.0);
    let mut out = vec![f64::NAN; c.len()];
    for i in 1..c.len() {
        let k = i.min(n) as f64;
        u += ((c[i] - c[i - 1]).max(0.) - u) / k;
        d += ((c[i - 1] - c[i]).max(0.) - d) / k;
        if i >= n { out[i] = if u + d > 0. { 100. * u / (u + d) } else { 50. }; }
    }
    out
}

/// 5-week RSI known at each daily close: finished weeks plus the week in progress.
fn weekly_rsi(x: &Ctx) -> Vec<f64> {
    let mut weeks: Vec<f64> = vec![];
    let mut last = i64::MIN;
    (0..x.r.len()).map(|i| {
        let w = (crate::day_number(&x.r[i].date) + 3).div_euclid(7); // day 0 = Thursday 1970-01-01
        if w != last { weeks.push(x.c[i]); last = w; } else { *weeks.last_mut().unwrap() = x.c[i]; }
        rsi(&weeks[weeks.len().saturating_sub(60)..], 5).last().copied().unwrap_or(f64::NAN)
    }).collect()
}

/// +1 / -1 on the day a 3-box point-and-figure chart of highs and lows (box in points) makes a double top buy / double bottom sell.
fn pnf_signals(h: &[f64], l: &[f64], boxp: f64) -> Vec<i8> {
    let mut cols: Vec<(bool, i64, i64)> = vec![]; // up, low box, high box
    let mut last = 0i8;
    h.iter().zip(l).map(|(&h, &l)| {
        let (hb, lb) = ((h / boxp).floor() as i64, (l / boxp).ceil() as i64);
        let Some(cur) = cols.last_mut() else { cols.push((true, lb, hb)); return 0 };
        if cur.0 { if hb > cur.2 { cur.2 = hb; } else if lb <= cur.2 - 3 { let c = (false, lb, cur.2 - 1); cols.push(c); } }
        else if lb < cur.1 { cur.1 = lb; } else if hb >= cur.1 + 3 { let c = (true, cur.1 + 1, hb); cols.push(c); }
        let n = cols.len();
        if n < 3 { return 0; }
        let (now, prev) = (cols[n - 1], cols[n - 3]);
        let s = if now.0 && now.2 > prev.2 { 1 } else if !now.0 && now.1 < prev.1 { -1 } else { 0 };
        if s != 0 && s != last { last = s; s } else { 0 }
    }).collect()
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<opt::Pos>, String>> {
    if id != PUT { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let tail = p.get("tail").copied().unwrap_or(20.).round().max(1.) as i64;
    let mut w = opt::Window::new(chain, x, 8);
    let (mut out, mut resume) = (Vec::new(), from);
    for i in super::dopfc::tail_buys(x, from, to, 3, tail) {
        if i < resume || i >= to { continue; }
        let day = w.at(i);
        let today = opt::ymd(&x.r[i].date);
        let Some(e) = opt::expiries(day).into_iter().find(|&e| opt::ltd(x, e) > today) else { continue };
        let Some(k) = opt::strikes(day, e, true).into_iter().rev().find(|&k| k <= x.c[i]) else { continue };
        let c = opt::Contract { expiry: e, put: true, strike: k };
        let Some(px0) = w.quote(i, c).and_then(|q| q.fill_close()) else { continue };
        let (j, pnl, why, open, marks) = opt::follow(&mut w, x, c, -1.0, i, px0, to, &mut |_| None);
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, traded: opt::traded(&[(px0, -1.0, &pnl)]), pnl, open,
            reason: format!("{why} · sold {k} put exp {e} at {px0:.2} on {} · {}", x.r[i].date, marks.text()) });
        if open { break; }
        resume = j + 1;
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == PUT { return option_positions(id, x, from, to, p).map(|r| opt::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    walk(id, x, from, to, p, &mut Vec::new())
}

/// The swing chart's trend at the close of bar from + 1 + k: -1 after a sell signal, +1 after a buy signal, 0 before the first.
pub(crate) fn trend(x: &Ctx, from: usize, to: usize) -> Vec<f64> {
    let mut t = vec![0.0]; // bar `from`
    walk(ID, x, from, to, &Params::new(), &mut t);
    t
}

fn walk(id: &str, x: &Ctx, from: usize, to: usize, p: &Params, trend: &mut Vec<f64>) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id == HEDGE_A || id == HEDGE_B { return Some(hedge(id, x, from, to, p)); }
    if id != ID { return None; }
    Some(engine(x, from, to, p, &mut vec![], trend))
}

/// The plain swing chart from the first bar: trend after each bar (+1, -1, 0 unknown) and its continuation signals (bar, price, direction, first since the change of trend).
pub(crate) fn chart(x: &Ctx, to: usize) -> (Vec<f64>, Vec<(usize, f64, f64, bool)>) {
    let mut sp = Params::new();
    sp.insert("sar".into(), 1.);
    let mut phases = vec![];
    let mut trend = vec![0.0; to + 1];
    if to > 0 { for t in engine(x, 0, to, &sp, &mut phases, &mut vec![]) { trend[t.legs[0].i..].fill(t.dir); } }
    (trend, phases)
}

fn hedge(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str| super::jb624::getp(id, p, k);
    let stop_f = g("stop") / 100.;
    let be_f = if id == HEDGE_A { g("be") / 100. } else { f64::INFINITY };
    let floor = if id == HEDGE_B { 1. - g("fall") / 100. } else { 0. };
    let mut sp = Params::new();
    sp.insert("sar".into(), 1.);
    for k in ["buf", "run"] { sp.insert(k.into(), g(k)); }
    let mut phases = vec![];
    let chart = engine(x, from, to, &sp, &mut phases, &mut vec![]);
    let late = |i: usize| { let md = &x.r[i].date[5..10]; &md[..2] == "12" && md > "12-07" };
    let ups: Vec<(usize, f64)> = chart.iter().filter(|t| t.dir > 0. && !late(t.legs[0].i)).map(|t| (t.legs[0].i, t.legs[0].px)).collect();
    let signals: Vec<(usize, f64)> = if id == HEDGE_A { chart.iter().filter(|t| t.dir < 0.).map(|t| (t.legs[0].i, t.legs[0].px)).collect() } else { phases.iter().filter(|s| s.2 < 0.).map(|s| (s.0, s.1)).collect() };
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = vec![];
    let mut free = 0usize; // bar of the last exit
    for (e, ep) in signals {
        if e < free || late(e) { continue; }
        let up = ups.iter().find(|u| u.0 > e).copied();
        let (mut stop, goal) = (ep * (1. + stop_f), ep * floor);
        let mut done: Option<(usize, f64, &str)> = None;
        for i in e + 1..=to {
            if o[i] >= stop { done = Some((i, o[i], "stop")); }
            else if o[i] <= goal { done = Some((i, o[i], "market down by the set fall")); }
            else if h[i] >= stop { done = Some((i, stop, if stop == ep { "stop at entry" } else { "stop" })); }
            else if l[i] <= goal { done = Some((i, goal, "market down by the set fall")); }
            else if let Some(u) = up.filter(|u| u.0 == i) { done = Some((i, u.1, "change of trend up")); }
            if done.is_some() { break; }
            if l[i] <= ep * (1. - be_f) { stop = ep; }
        }
        let (xi, xp, why, open) = match done { Some(d) => (d.0, d.1, d.2, false), None => (to, c[to], "open", true) };
        free = xi;
        out.push(Trade { dir: -1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] });
        if open { break; }
    }
    out
}

/// The swing chart. In stop-and-reverse mode (`sar`) no continuation positions are opened; continuation (linear-phase) signals are listed in `phases` instead.
fn engine(x: &Ctx, from: usize, to: usize, p: &Params, phases: &mut Vec<(usize, f64, f64, bool)>, trend: &mut Vec<f64>) -> Vec<Trade> {
    let id = ID;
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (b, bep, tp, cap, nrun) = (g("buf") / 100., g("be") / 100., g("tgt") / 100., g("cap") / 100., g("run").round() as usize);
    let on = |k: &str| g(k).round() >= 1.;
    let (sar, add, bbx, filt, rsix, half) = (on("sar"), on("add"), on("bb"), on("filt"), on("rsix"), on("half"));
    let (pts, rev, trig, pfx) = (g("pts").round() as i64, g("rev").round() as i64, g("trig").round() as usize, g("pfx"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let r5 = rsi(c, 5);
    let w5 = if filt || pts == 3 { weekly_rsi(x) } else { vec![] };
    let pnf = if pfx > 0. { pnf_signals(h, l, pfx) } else { vec![] };
    let sma = |i: usize, n: usize| c[i + 1 - n..=i].iter().sum::<f64>() / n as f64;
    // 21-day linearly weighted mean plus / minus 2 standard deviations
    let band = |i: usize, d: f64| { let w = &c[i - 20..=i]; let m = w.iter().enumerate().map(|(k, v)| (k + 1) as f64 * v).sum::<f64>() / 231.; let sd = (w.iter().map(|v| (v - m).powi(2)).sum::<f64>() / 21.).sqrt(); m + d * 2. * sd };
    let allowed = |i: usize, d: f64| {
        let md = &x.r[i].date[5..10];
        if filt && &md[..2] == "12" && md > "12-07" { return false; }
        if (filt || pts == 3) && i > 0 && ((d > 0. && w5[i - 1] > 82.) || (d < 0. && w5[i - 1] < 18.)) { return false; }
        true
    };
    // a new unit: stop given, targets and the breakeven level from the percent rules or the printed points
    let unit = |d: f64, i: usize, ep: f64, stop: f64, cot: bool| {
        let (be, t1, t2) = match pts { 1 => (100., 150., 300.), 2 => (180., tp * ep, 0.25 * ep), 3 => (100., 100., 140.), _ => (bep * ep, tp * ep, 0.25 * ep) };
        Pos { d, e: i, ep, stop, tgt: ep + d * t1, tgt2: ep + d * t2, be: ep + d * be, arm: false, cot, add: false, level: f64::NAN, left: 1., exits: vec![], crosses: 0 }
    };
    let capd = |ep: f64| if pts == 3 { 80. } else { cap * ep };
    let mut out: Vec<Trade> = vec![];
    let (mut pi, mut t) = (from, 0.0f64);
    let (mut up, mut uh, mut dn, mut dl) = (0usize, f64::NAN, 0usize, f64::NAN);
    let (mut sh, mut sl) = (f64::NAN, f64::NAN);
    let (mut iu, mut id) = (false, false); // Mod 3: one opposite day inside a run that is still under 3 days does not break it
    let mut pos: Option<Pos> = None;
    let mut extra: Option<Pos> = None; // linear-phase unit
    let mut pend: Option<(f64, f64, f64)> = None; // (dir, order level, assumed swing point)
    let (mut flip_px, mut first_cont) = (f64::NAN, false); // change-of-trend price; first countertrend swing since it still unused
    for i in from + 1..=to {
        // 1. manage the open units (from the day after their entry)
        for slot in [&mut pos, &mut extra] {
            let Some(q) = slot.as_mut() else { continue };
            if i <= q.e || sar { continue; }
            let long = q.d > 0.;
            let beyond = |px: f64, lv: f64| if long { px >= lv } else { px <= lv };
            let against = |px: f64, lv: f64| if long { px <= lv } else { px >= lv };
            let adverse = if long { l[i] } else { h[i] };
            let favour = if long { h[i] } else { l[i] };
            let tname = if q.left < 1. { "second target" } else if pts > 0 { "profit target" } else { "profit target 11 percent" };
            let goal = if q.left < 1. { q.tgt2 } else { q.tgt };
            // the added unit has one 200-point target in point mode, none when the Bollinger rule runs it
            let has_target = !(q.add && (bbx || pts == 0));
            let ex = if against(o[i], q.stop) { Some((o[i], "stop")) }
                else if has_target && !half && pts != 1 && pts != 3 && beyond(o[i], goal) { Some((o[i], tname)) }
                else if against(adverse, q.stop) { Some((q.stop, if q.arm { "stop at entry" } else { "stop" })) }
                else { None };
            if let Some((xp, why)) = ex { out.push(close_out(q, i, xp, why, false)); *slot = None; continue; }
            if has_target && beyond(favour, goal) {
                let px = if beyond(o[i], goal) { o[i] } else { goal };
                if q.left == 1. && (half || pts == 1 || pts == 3) && !q.add { q.exits.push((i, px, 0.5)); q.left = 0.5; }
                else { out.push(close_out(q, i, px, tname, false)); *slot = None; continue; }
            }
            // breakeven: none on the added unit; point mode waits 3 clear days on a change of trend, 4 days on the NASDAQ
            let wait = match pts { 1 | 2 if q.cot => 4, 3 => 4, _ => 0 };
            if !q.add && i > q.e + wait && beyond(favour, q.be) { q.arm = true; q.stop = q.ep; }
            // 5-day RSI: above 88 all out, 84.1-88 half (mirror)
            if (rsix || half) && i >= q.e + 3 {
                let v = if long { r5[i] } else { 100. - r5[i] };
                if v > 88. && (rsix || q.left < 1.) { out.push(close_out(q, i, c[i], "5-day RSI", false)); *slot = None; continue; }
                if rsix && v > 84. && q.left == 1. { q.exits.push((i, c[i], 0.5)); q.left = 0.5; }
            }
            if q.add && bbx && i >= 21 {
                let gain = q.d * (favour - q.ep);
                let far = if pts == 1 { 200. } else { bep * q.ep };
                if gain >= far { q.arm = true; }
                if q.arm && q.d * (c[i] - band(i, q.d)) > 0. && q.d * (c[i - 1] - band(i - 1, q.d)) <= 0. { q.crosses += 1; }
                if q.crosses >= 3 { out.push(close_out(q, i, c[i], "third Bollinger band cross", false)); *slot = None; continue; }
            }
        }
        // 1b. exits decided at the close
        if pfx > 0. && pnf[i] != 0 {
            for slot in [&mut pos, &mut extra] {
                if let Some(q) = slot.as_ref() { if q.e < i && q.d != pnf[i] as f64 { out.push(close_out(q, i, c[i], "point-and-figure signal", false)); *slot = None; } }
            }
        }
        if rev > 0 {
            let failed = pos.as_ref().filter(|q| q.cot && i <= q.e + 1 && q.level.is_finite() && q.d * (c[i] - q.level) < 0.).map(|q| q.d);
            if let Some(d) = failed {
                if let Some(q) = pos.take() { out.push(close_out(&q, i, c[i], "false breakout", false)); }
                extra = None;
                if rev == 2 { t = -d; pos = Some(unit(-d, i, c[i], c[i] + d * capd(c[i]), false)); }
            }
        }
        // 2. classify the day against the last non-inside day, update the runs
        let (ph, pl) = (h[pi], l[pi]);
        let cls = if h[i] > ph && l[i] > pl { 1 } else if h[i] < ph && l[i] < pl { -1 } else if h[i] > ph && l[i] < pl { 2 } else { 0 };
        let third_out = cls == 2 && (up + 1 == nrun || dn + 1 == nrun);
        let mut cont_entry: Option<(f64, f64, f64)> = None; // outside third day: (dir, level, swing)
        let one_day_break = (cls == -1 && up >= 1 && up < nrun && !iu) || (cls == 1 && dn >= 1 && dn < nrun && !id);
        if one_day_break { if cls == -1 { iu = true; } else { id = true; } } else if cls != 0 { iu = false; id = false; }
        if one_day_break { /* the interrupting day is not counted and does not reset the run */ }
        else if cls == 1 || (third_out && up + 1 == nrun) {
            if dn >= nrun { sl = dl; }
            dn = 0; dl = f64::NAN;
            up += 1; uh = if uh.is_finite() { uh.max(h[i]) } else { h[i] };
            if cls == 2 && t < 0. { cont_entry = Some((-1., l[pi] * (1. - b), uh)); }
        } else if cls == -1 || (third_out && dn + 1 == nrun) {
            if up >= nrun { sh = uh; }
            up = 0; uh = f64::NAN;
            dn += 1; dl = if dl.is_finite() { dl.min(l[i]) } else { l[i] };
            if cls == 2 && t > 0. { cont_entry = Some((1., h[pi] * (1. + b), dl)); }
        } else if cls == 2 { /* an outside day that is not the third day: ignored */ }
        if cls != 0 { pi = i; }
        // 3. change of trend on a breach of the last swing point
        let mut flip: Option<(f64, f64, f64)> = None; // (dir, price, breached level)
        if sh.is_finite() && t <= 0. && h[i] >= sh * (1. + b) { let lv = sh * (1. + b); flip = Some((1., if o[i] >= lv { o[i] } else { lv }, sh)); }
        else if sl.is_finite() && t >= 0. && l[i] <= sl * (1. - b) { let lv = sl * (1. - b); flip = Some((-1., if o[i] <= lv { o[i] } else { lv }, sl)); }
        // 4. entries
        if let Some((d, ep, level)) = flip {
            t = d; flip_px = ep; first_cont = true;
            for slot in [&mut pos, &mut extra] {
                if let Some(q) = slot.as_ref() { if q.d != d { out.push(close_out(q, i, ep, "change of trend", false)); *slot = None; } }
            }
            if pos.is_none() && allowed(i, d) {
                let sp = if d > 0. { sl } else { sh };
                let near = if sp.is_finite() { if d > 0. { sp * (1. - b) } else { sp * (1. + b) } } else { f64::NAN };
                let stop = if near.is_finite() && (ep - near).abs() <= capd(ep) { near } else { ep - d * capd(ep) };
                let mut q = unit(d, i, ep, stop, true);
                q.level = level;
                // rev: the breach day itself closing back through the level
                if rev > 0 && d * (c[i] - level) < 0. {
                    out.push(close_out(&q, i, c[i], "false breakout", false));
                    if rev == 2 { t = -d; pos = Some(unit(-d, i, c[i], c[i] + d * capd(c[i]), false)); }
                } else { pos = Some(q); }
            }
            pend = None;
        } else if sar || pos.is_none() || (add && extra.is_none()) {
            let mut fill: Option<(f64, f64, f64)> = None; // (dir, price, swing)
            if let Some((d, lv, sw)) = pend {
                if (d < 0. && t < 0.) || (d > 0. && t > 0.) {
                    let hit = if d < 0. { l[i] <= lv } else { h[i] >= lv };
                    if hit { let gap = if d < 0. { o[i] <= lv } else { o[i] >= lv }; fill = Some((d, if gap { o[i] } else { lv }, sw)); }
                }
            }
            // #562: the outside third day fills only if it reached the level (at the open when already beyond it)
            if fill.is_none() { fill = cont_entry.filter(|&(d, lv, _)| if d < 0. { l[i] <= lv } else { h[i] >= lv }).map(|(d, lv, sw)| (d, if d < 0. { o[i].min(lv) } else { o[i].max(lv) }, sw)); }
            if let Some((d, ep, sw)) = fill {
                let stop = if d < 0. { sw * (1. + b) } else { sw * (1. - b) };
                let first = std::mem::take(&mut first_cont);
                if sar {
                    phases.push((i, ep, d, first));
                } else if let Some(q) = pos.as_ref() {
                    // linear phase: first countertrend swing, 14-day average (to yesterday) still with the trend,
                    // not 8-31 December, not more than 3 percent worse than the change-of-trend price
                    let md = &x.r[i].date[5..10];
                    let ok = first && q.d == d && i >= 15 && d * (sma(i - 1, 14) - sma(i - 2, 14)) > 0. && !(&md[..2] == "12" && md > "12-07")
                        && d * (ep - flip_px) <= 0.03 * flip_px && (!half || q.arm) && allowed(i, d);
                    if ok {
                        let mut u = unit(d, i, ep, stop, false);
                        u.add = true;
                        if pts == 1 { u.tgt = ep + d * 200.; }
                        extra = Some(u);
                    }
                } else if allowed(i, d) {
                    pos = Some(unit(d, i, ep, stop, false));
                }
                if d < 0. { up = 0; uh = f64::NAN; } else { dn = 0; dl = f64::NAN; }
            }
        }
        // 5. the order for the next day: a countertrend swing of 3 or more days is under way
        pend = None;
        if sar || pos.is_none() || (add && extra.is_none()) {
            let lo = if trig == 2 { l[i].min(l[i - 1]) } else { l[i] };
            let hi = if trig == 2 { h[i].max(h[i - 1]) } else { h[i] };
            if t < 0. && up >= nrun { pend = Some((-1., lo * (1. - b), uh)); }
            else if t > 0. && dn >= nrun { pend = Some((1., hi * (1. + b), dl)); }
        }
        trend.push(t);
    }
    for q in [pos, extra].into_iter().flatten() { out.push(close_out(&q, to, c[to], "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runs_and_is_consistent() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|t| t.exit_i >= t.legs[0].i));
    }
    #[test]
    fn every_option_runs_with_pieces_summing_to_one() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for (k, v) in [("sar", 1.), ("pts", 1.), ("pts", 2.), ("pts", 3.), ("add", 1.), ("bb", 1.), ("filt", 1.), ("rsix", 1.), ("half", 1.), ("pfx", 10.), ("rev", 1.), ("rev", 2.), ("trig", 2.)] {
            let mut p = Params::new();
            p.insert(k.into(), v);
            p.insert("add".into(), 1.);
            let t = run(ID, &x, 0, r.len() - 1, &p).unwrap();
            assert!(t.iter().all(|t| t.exit_i >= t.legs[0].i && (t.exits.is_empty() || (t.exits.iter().map(|e| e.2).sum::<f64>() - 1.).abs() < 1e-9)), "{k}={v}");
        }
    }
    #[test]
    fn hedges_are_short_one_at_a_time() {
        let mut r = super::super::sctraub::tests::bars(3000);
        // the smooth test bars give no downward linear-phase signal (Plan B), so add a fast wave
        for (f, b) in r.iter_mut().enumerate() { let k = 2. * (f as f64 * 0.9).sin(); b.open += k; b.high += k; b.low += k; b.close += k; }
        let x = Ctx::new(&r, &r, &[]);
        for id in [HEDGE_A, HEDGE_B] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty() && t.iter().all(|t| t.dir < 0. && t.exit_i >= t.legs[0].i), "{id}");
            assert!(t.windows(2).all(|w| w[1].legs[0].i >= w[0].exit_i), "{id}");
        }
    }
    #[test]
    fn every_entry_is_a_price_the_day_traded() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for t in run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap() {
            let (i, px) = (t.legs[0].i, t.legs[0].px);
            assert!(px >= x.l[i] && px <= x.h[i], "entry {px} outside the day {i}: {}..{}", x.l[i], x.h[i]);
        }
    }
    #[test]
    fn an_outside_third_day_short_of_the_level_does_not_fill() {
        // three up days, a down day, the change of trend to long (stopped out next day, the second down day), then an outside third day whose high stops short of 104 + 0.5%
        let hl = [(100., 99.), (101., 100.), (102., 101.), (103., 102.), (102.5, 101.5), (110., 103.), (104., 100.), (104.3, 97.)];
        let mut r = super::super::sctraub::tests::bars(hl.len());
        for (b, (h, l)) in r.iter_mut().zip(hl) { (b.open, b.high, b.low, b.close) = ((h + l) / 2., h, l, (h + l) / 2.); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| t.legs[0].i).collect::<Vec<_>>(), [5], "{t:?}");
    }
    #[test]
    fn catalogue_is_live_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("rvsw_") && s.book == super::BOOK && matches!(s.status, crate::connors::Status::Live));
            assert!(super::family_of(s.id).is_some() && super::params(s.id).is_some());
        }
    }
}
