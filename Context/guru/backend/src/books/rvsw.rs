//! Marc Rivalland, "Marc Rivalland on Swing Trading" (modified Gann 3-bar/1-bar swing chart; pdf pp.43-59, 66, 73, 78-84, 208; catalogue row D044396). Book id `rvsw`.
//! LIVE (R4 #489b, K3 17 Dec 2026): the equity-percent daily version of Appendix 2 (stop to entry at +6 percent, profit at +11 percent). The NASDAQ 100 point rules (a-e, RSI, blackout) are not coded.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use crate::options as opt;

pub const BOOK: &str = "rvsw";
const ID: &str = "rvsw_swing_chart";
pub const PUT: &str = "rvsw_long_tail_put";
const PUT_NOTE: &str = "[3 card-specific unstated choices (R4 #1055)] Printed (pdf pp.190-192): write a naked put at or slightly below the money, nearest expiry month, on a long tail down buy signal (p.118: a fall of about 20 boxes, then the first 3-box reversal up). Choices: (1) the box scale is Dorsey's standard table (card dopfc_long_tail_down), the book prints none; (2) strike = the highest traded strike at or below the signal day's close; (3) held to expiry, no stop. Adaptation: SPY, QQQ, IWM option chains (no single-stock options held); sold at the signal day's close.";
const NOTE: &str = "[Declared version (R4 #340/#380), 4 counted unstated readings (#339/#489b); the equity-percent version of Appendix 2 only] Printed (pp.43-59, 78-79, 208): an up day has a higher high and a higher low than the previous day, a down day a lower high and a lower low, inside days are ignored (p.43); a countertrend swing is 3 or more days (Mod 1, p.46-47: a 3-bar chart sets the trade up and a 1-bar chart activates it): after a rally of at least 3 up days in a downtrend a stop order to sell sits below the previous day's low and is moved up each day, the stop loss goes just above the assumed swing high (the rally's highest high); a third day that is an outside day with a higher high is part of the rally and the sell stop below the second day's low is hit on that day (Mod 2, p.47-48); the trend turns down when the last swing low is breached by about 0.5 percent for equities (turns up when the last swing high is) and the trade is taken on the breach (p.40-41, 56-57); with no nearby swing point the stop is 2.5 percent (p.79); Appendix 2 rules for a stock (Rio Tinto): stop and entry orders 6p (about 0.5 percent) beyond the level, stop moved to entry after the trade is 6 percent in profit, profits taken at 11 percent (p.208). Not coded: the doubling up in linear phases, the half position at 11 percent and the rest at 25 percent or an extreme RSI, the NASDAQ 100 point rules, the false-start and failed-signal pages (pp.62-73), and the author's discretion in the Rio Tinto trade list (the printed list is not matched: it kills and avoids trades by judgement). Counted readings (the complex swing is the first): (1) complex swings are not coded: a swing is 3 or more up (down) days, inside days skipped, where one single day against a run that is still under 3 days is an interruption that does not break it (Mod 3, p.49-51, coded as printed), while a swing with two or more interrupting days is not coded (in the code the first interrupting day is skipped and the second starts the opposite run at 1 instead of 2, one day short for a genuine two-day opposite move) (the book says to back off when unclear, p.55); (2) nearby swing point: the change-of-trend stop is the last opposite swing point beyond the 0.5 percent order offset when that is within 2.5 percent of the entry, else 2.5 percent from the entry; (3) when a continuation order and a change-of-trend breach both fall on one day the change of trend is taken and the continuation order is dropped; (4) the start state: there is no trend until the first breach of a confirmed swing point, swing points are confirmed from the first run of 3 or more days. Conventions: orders fill at their level or at the open when it gaps through; the stop is tested first, then the 11 percent target; the stop moves to entry once the day's high (low) has touched 6 percent in profit (App.2 says after the swing has moved 6 percent in your favour), effective from the next day; management starts the day after entry; one position at a time, a change-of-trend breach against an open position closes it at the breach level; an open trade at the end is marked at the last close. Nothing is compared with the printed NASDAQ 100 or Rio Tinto lists. No costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Rivalland modified Gann swing chart (3-bar set-up, 1-bar trigger), equity-percent stops and targets", group: "Swing charting", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|A countertrend swing of 3 or more days against the trend (up day = higher high and higher low, inside days ignored); the trend turns when the last swing point is breached by about 0.5 percent (pp.43-59)",
            "E|After a 3-day rally in a downtrend sell below the previous day's low (mirror in an uptrend); a breach of the last swing point is a change-of-trend entry (pp.46-48, 56-57)",
            "X|Stop just beyond the assumed swing point (2.5 percent when none is near), stop to entry after 6 percent, profit at 11 percent (pp.78-79, 208)",
        ],
        notes: NOTE, claim: claim("NASDAQ 100 Apr 2001 to Apr 2002: 13 trades", "n/a", "11 winners, 2 losers, +2624 points (book)", "days to weeks", "NASDAQ 100, 2001-2002") },
    StrategyDef { id: PUT, name: "Rivalland naked put on a long tail down buy signal", group: "Swing charting", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"By writing a naked put at or slightly below the money\" (p.190) on \"a long tail down buy signal\" (p.191); \"it is best to choose the nearest expiry month\" (p.192)",
            "X|Held to expiry: the premium is kept, or the put is exercised (pp.191-192)",
        ],
        notes: PUT_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some(("rvsw", "Rivalland swing chart", "3-bar set-up, 1-bar trigger")),
    PUT => Some(("rvsw_put", "Rivalland naked puts", "long tail down buy signal")),
    _ => None,
} }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == PUT { return Some(vec![ParamDef { key: "tail", label: "Boxes in the down column (printed about 20)", def: 20., min: 5., max: 40., step: 1. }]); }
    (id == ID).then(|| vec![
        ParamDef { key: "buf", label: "Order offset beyond a level, percent (0.5)", def: 0.5, min: 0.1, max: 2., step: 0.1 },
        ParamDef { key: "be", label: "Stop to entry after, percent (6)", def: 6., min: 2., max: 20., step: 1. },
        ParamDef { key: "tgt", label: "Profit target, percent (11)", def: 11., min: 3., max: 40., step: 1. },
        ParamDef { key: "cap", label: "Stop when no swing point is near, percent (2.5)", def: 2.5, min: 1., max: 10., step: 0.5 },
        ParamDef { key: "run", label: "Days of a countertrend swing (3)", def: 3., min: 2., max: 6., step: 1. },
    ])
}

struct Pos { d: f64, e: usize, ep: f64, stop: f64, tgt: f64, be: f64, arm: bool, cot: bool }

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
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (b, bep, tp, cap, nrun) = (g("buf") / 100., g("be") / 100., g("tgt") / 100., g("cap") / 100., g("run").round() as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = vec![];
    let (mut pi, mut t) = (from, 0.0f64);
    let (mut up, mut uh, mut dn, mut dl) = (0usize, f64::NAN, 0usize, f64::NAN);
    let (mut sh, mut sl) = (f64::NAN, f64::NAN);
    let (mut iu, mut id) = (false, false); // Mod 3: one opposite day inside a run that is still under 3 days does not break it
    let mut pos: Option<Pos> = None;
    let mut pend: Option<(f64, f64, f64)> = None; // (dir, order level, assumed swing point)
    for i in from + 1..=to {
        let mut closed_today = false;
        // 1. manage the open position (from the day after its entry)
        if let Some(q) = pos.as_mut() {
            if i > q.e {
                let long = q.d > 0.;
                let (os, ot) = if long { (o[i] <= q.stop, o[i] >= q.tgt) } else { (o[i] >= q.stop, o[i] <= q.tgt) };
                let (hs, ht) = if long { (l[i] <= q.stop, h[i] >= q.tgt) } else { (h[i] >= q.stop, l[i] <= q.tgt) };
                let ex = if os { Some((o[i], "stop")) } else if ot { Some((o[i], "profit target 11 percent")) } else if hs { Some((q.stop, if q.arm { "stop at entry" } else { "stop" })) } else if ht { Some((q.tgt, "profit target 11 percent")) } else { None };
                if let Some((xp, why)) = ex { out.push(mk(q.d, q.e, q.ep, "stop", i, xp, why, false, i)); pos = None; closed_today = true; }
                else if (long && h[i] >= q.be) || (!long && l[i] <= q.be) { q.arm = true; q.stop = q.ep; }
            }
        }
        let _ = closed_today;
        // 2. classify the day against the last non-inside day, update the runs
        let (ph, pl) = (h[pi], l[pi]);
        let cls = if h[i] > ph && l[i] > pl { 1 } else if h[i] < ph && l[i] < pl { -1 } else if h[i] > ph && l[i] < pl { 2 } else { 0 };
        let third_out = cls == 2 && (up + 1 == nrun || dn + 1 == nrun);
        let prev_low = l[i - 1];
        let prev_high = h[i - 1];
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
        let mut flip: Option<(f64, f64)> = None;
        if sh.is_finite() && t <= 0. && h[i] >= sh * (1. + b) { let lv = sh * (1. + b); flip = Some((1., if o[i] >= lv { o[i] } else { lv })); }
        else if sl.is_finite() && t >= 0. && l[i] <= sl * (1. - b) { let lv = sl * (1. - b); flip = Some((-1., if o[i] <= lv { o[i] } else { lv })); }
        // 4. entries
        if let Some((d, ep)) = flip {
            t = d;
            if let Some(q) = pos.take() { if q.d != d { out.push(mk(q.d, q.e, q.ep, "stop", i, ep, "change of trend", false, i)); } else { pos = Some(q); } }
            if pos.is_none() {
                let sp = if d > 0. { sl } else { sh };
                let near = if sp.is_finite() { if d > 0. { sp * (1. - b) } else { sp * (1. + b) } } else { f64::NAN };
                let stop = if near.is_finite() && (ep - near).abs() / ep <= cap { near } else { ep * (1. - d * cap) };
                pos = Some(Pos { d, e: i, ep, stop, tgt: ep * (1. + d * tp), be: ep * (1. + d * bep), arm: false, cot: true });
            }
            pend = None;
        } else if pos.is_none() {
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
                pos = Some(Pos { d, e: i, ep, stop, tgt: ep * (1. + d * tp), be: ep * (1. + d * bep), arm: false, cot: false });
                if d < 0. { up = 0; uh = f64::NAN; } else { dn = 0; dl = f64::NAN; }
            }
        }
        let _ = (prev_low, prev_high);
        // 5. the order for the next day: a countertrend swing of 3 or more days is under way
        pend = None;
        if pos.is_none() {
            if t < 0. && up >= nrun { pend = Some((-1., l[i] * (1. - b), uh)); }
            else if t > 0. && dn >= nrun { pend = Some((1., h[i] * (1. + b), dl)); }
        }
        trend.push(t);
    }
    if let Some(q) = pos { out.push(mk(q.d, q.e, q.ep, "stop", to, c[to], "open", true, to)); }
    let _ = (|q: &Pos| q.cot);
    Some(out)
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
