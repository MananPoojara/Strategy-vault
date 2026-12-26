//! Karl Dittmann: Forex Never Lose Trade (`kdfnlt`), Forex Unknown Secret (`kdfus`) and The Simplest Forex Pips System (`kdsfp`).
//! Reading: claude-continuation-20261020/authors/dittmann/agents/. Catalogue only (intraday forex, pip-sized stops and targets).
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.id == "kdsfp_inside",
    label: "The Simplest Forex Pips System is taught on forex charts (15 minute to daily) and says it works on stocks 'in the same way and with the same rules' (p.14). No forex series is held: it runs on daily bars of actual stocks, indices and ETFs as a declared adaptation (R4 #340): 1 pip = 0.05% of price (the 1 pip offsets and the 20 pip target scale with it), settable.",
    basis: "Karl Dittmann, The Simplest Forex Pips System (2010), pp.8-14; independent check authors/catalog-1214/k4/kdsfp_ref.py.",
};

const NOTE_INSIDE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints: 'Determine a current trend (200SMA or 200EMA) ... Wait for the last candle to close. If the last candle closes inside the previous candle ... 1 start candle, 2 signal candle ... The 2nd signal candle must close inside the 1st start candle. LONG: We BUY at the breakout of the high of the signal candle + 1 pip if the current trend is up and the signal candle is going up ... Stop 1 pip below the 2nd signal candle ... Take profit (Exit) Option I: your profit target is 10-30 pips. Use a trailing stop order to maximize your profit.' Choices: (1) the trend is the signal bar's close against its 200-day simple average (the book gives the 200 SMA or EMA as an example); (2) 'closes inside' = the signal close lies strictly between the start candle's low and high, and 'going up' = close above open; (3) the target is 20 pips, the middle of the printed 10-30, with no trailing stop (no trailing rule is printed); (4) the breakout is waited for on the next bar only (a gap through the level fills at the open), and when one bar reaches both the stop and the target the stop is taken first. Not applied: 'do not trade when the 3rd (entry) candle closes inside the signal candle' (known only after the entry bar closes) and the first-strong-resistance exit (chart judgement). Declared adaptation (R4 #340): daily stock / index bars; 1 pip = 0.05% of price. UNVERIFIED: the book prints only chart examples.";

pub fn catalogue() -> Vec<StrategyDef> {
    let nt = |id, name, group, book, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::NotTestable(why),
        needs_volume: false, needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-24 reading (authors/dittmann/agents).", claim: None };
    vec![
        nt("kdfnlt_range79", "7-9 am range breakout", "Forex Never Lose Trade", "kdfnlt",
           "intraday GBP/USD session rule (15-minute bars, 7:00-9:00 am New York range) with a 15-pip stop and a 20-50 pip target or 15-pip trailing stop; the vault has no forex bars and a pip has no index equivalent",
           &["E|buy stop at the high and sell stop at the low of the 7:00-9:00 am bars (p.4)", "X|stop 15 pips; target 20-50 pips or a 15-pip trailing stop (p.4)"]),
        nt("kdfus_startbar", "Start-bar breakout reversal", "Forex Unknown Secret", "kdfus",
           "30-minute forex bars, a 15-pip minimum start-bar range and 1-pip entry/stop offsets; the trend and risk-reward filters are judgement",
           &["E|after the next bar breaks the start bar's low and crosses back over its close, buy 1 pip above (p.4)", "X|stop 1 pip below the entry bar's low; exit at the entry bar's close (p.4)"]),
        StrategyDef { id: "kdsfp_inside", name: "Simplest Forex Pips: inside-close signal candle with 200 SMA trend, breakout entry, 20 pip target", group: "The Simplest Forex Pips System", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "kdsfp",
            rules: &["F|\"The 2nd - signal candle must close 'inside' the 1st - start candle\" (p.8)", "E|\"We BUY at the breakout of the high of the 2nd (signal) candle + 1 pip if the current trend is up and the signal candle is going up\" (p.10); the opposite for a sell", "X|\"place a stop 1 pip below the 2nd (signal) candle\" (p.13); \"Your profit target is 10-30 pips\" (p.12): the card uses 20"],
            notes: NOTE_INSIDE, claim: None },
    ]
}

fn mine(id: &str) -> bool { id.starts_with("kdfnlt_") || id.starts_with("kdfus_") || id.starts_with("kdsfp_") }

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == "kdsfp_inside" { return Some(("kdsfp_inside", "Inside-close signal candle", "The Simplest Forex Pips System")); }
    if mine(id) { Some(("kdittmann_nt", "Dittmann forex pips (held)", "-")) } else { None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == "kdsfp_inside" {
        let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
        return Some(vec![p("trend_n", "Trend average, bars (printed 200)", 200., 50., 300., 10.), p("target_pips", "Profit target, pips (printed 10-30)", 20., 10., 30., 1.), p("pip_pct", "1 pip as % of price (declared adaptation)", 0.05, 0.01, 0.2, 0.01)]);
    }
    if mine(id) { Some(vec![]) } else { None }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "kdsfp_inside" { return None; }
    if from >= to || to >= x.r.len() { return Some(vec![]); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = g("trend_n", 200.).round().max(2.) as usize;
    let pip = g("pip_pct", 0.05) / 100.;
    let tgt_f = g("target_pips", 20.) * pip;
    let ma = sma(&x.c, n);
    let mut out = Vec::new();
    let mut t = from.max(n);
    while t < to {
        let inside = x.c[t] > x.l[t - 1] && x.c[t] < x.h[t - 1];
        let dir = if !inside || ma[t].is_nan() { 0. } else if x.c[t] > ma[t] && x.c[t] > x.o[t] { 1. } else if x.c[t] < ma[t] && x.c[t] < x.o[t] { -1. } else { 0. };
        if dir == 0. { t += 1; continue; }
        let i = t + 1;
        let lvl = if dir > 0. { x.h[t] * (1. + pip) } else { x.l[t] * (1. - pip) };
        let broke = if dir > 0. { x.h[i] >= lvl } else { x.l[i] <= lvl };
        if !broke { t += 1; continue; }
        let ep = if dir > 0. { x.o[i].max(lvl) } else { x.o[i].min(lvl) };
        let stop = if dir > 0. { x.l[t] * (1. - pip) } else { x.h[t] * (1. + pip) };
        let tgt = ep * (1. + dir * tgt_f);
        let (mut xi, mut xp, mut why, mut open) = (to, x.c[to], "open".to_string(), true);
        for j in i..=to {
            let hit_stop = if dir > 0. { x.l[j] <= stop } else { x.h[j] >= stop };
            let hit_tgt = if dir > 0. { x.h[j] >= tgt } else { x.l[j] <= tgt };
            if hit_stop && !(j > i && dir * (x.o[j] - tgt) >= 0.) { xi = j; xp = if j == i { stop } else if dir > 0. { stop.min(x.o[j]) } else { stop.max(x.o[j]) }; why = "stop 1 pip beyond the signal candle".into(); open = false; break; }
            if hit_tgt { xi = j; xp = if j == i { tgt } else if dir > 0. { tgt.max(x.o[j]) } else { tgt.min(x.o[j]) }; why = "profit target".into(); open = false; break; }
        }
        out.push(Trade { dir, legs: vec![Leg { i, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why, entry_kind: "stop", signal_i: if open { to } else { xi }, open, exits: vec![] });
        t = if open { to } else { xi.max(t + 1) };
    }
    Some(out)
}
