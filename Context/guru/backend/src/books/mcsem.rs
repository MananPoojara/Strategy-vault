//! Lawrence G. McMillan seminar notes 'Practical Options Trading' (research share Trading Courses/.../Practical Options Trading.pdf, slide 'INDEX DAY
//! TRADING SYSTEMS - PREVIOUS DAILY RANGE SYSTEM', PDF p.16; read by OCR). Book id `mcsem`. Previous-day range triggers: average = (H+L+C)/3,
//! high/low trigger = average +/- (H-L)/2 +/- 1.15, short 1.70 below the high trigger / buy 1.70 above the low trigger, 1.80 trailing stop; run here on real
//! 1-minute bars. Lane K4 (27 Nov 2026, Q424, row T1446). Independent reference: authors/code-1123/ref/mcsem_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mcsem";
const ID: &str = "mcsem_pdr";

const NOTE: &str = "[Declared readings] McMillan 'Previous Daily Range System' (one slide, read by OCR; the slide's modification 'buy whenever the market rallies 1.75 from the low' is a different rule and is not coded). Average = (previous high + low + close)/3; high trigger = average + (high - low)/2 + 1.15; low trigger = average - (high - low)/2 - 1.15 (printed example: high 648, low 642, close 643: triggers 648.45 and 640.20). 'If the S&P hits the high trigger, then short at trigger - 1.70; if it hits the low trigger, buy at trigger + 1.70; use a trailing stop of 1.80 points'. Four numbered unstated choices (R4 #400): (1) after a trigger has been touched the entry is a stop order at trigger - 1.70 (short) / trigger + 1.70 (buy), looked at from the minute after the touch (the price retraced by 1.70 from the trigger); (2) the 1.80-point trailing stop follows the best price since the fill (initial stop 1.80 from the fill) and is live from the minute after the fill (from the fill minute itself when the entry filled at that minute's open, a gap); (3) one trade a day, closed at the session's last minute close (a day-trading system; the slide names no exit time); (4) the previous day is the previous session with minute data and a day with both triggers touched trades the one touched first. Declared adaptation (#340, not counted): S&P points become percentages of the previous close at the slide's 644 reference (1.15 = 0.1786%, 1.70 = 0.2640%, 1.80 = 0.2795%); NIFTY 50 and NIFTYBANK 1-minute bars.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "McMillan previous-daily-range system: trigger +/- half range, 1.70 pullback entry, 1.80 trail", group: "McMillan · Practical Options Trading (index day trading systems)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Compute average of previous day's high, low, & close. High trigger = average + (high - low)/2 + 1.15. Low trigger = average - (high - low)/2 - 1.15\"",
            "E|\"If S&P's hit high trigger, then short at trigger - 1.70. If S&P's hit low trigger, then buy at trigger + 1.70\"",
            "X|\"Use trailing stop of 1.80 points\""],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("k", "Trigger distance beyond half the range, % of the previous close (printed 1.15 points at the 644 reference = 0.1786%)", 0.1786, 0.02, 1., 0.005),
              p("off", "Entry pullback from the trigger, % of the previous close (printed 1.70 = 0.2640%)", 0.2640, 0.02, 1., 0.005),
              p("trail", "Trailing stop, % of the previous close (printed 1.80 = 0.2795%)", 0.2795, 0.05, 1.5, 0.005)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("mcsem_pdr", "McMillan previous daily range", "trigger beyond the previous range, pullback entry, trailing stop"))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (kk, off, tr) = (g("k", 0.1786) / 100., g("off", 0.2640) / 100., g("trail", 0.2795) / 100.);
    let mut out = Vec::new();
    let mut prev: Option<(f64, f64, f64)> = None; // previous session (high, low, close)
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(last) = b.last() else { continue };
        let today = (b.iter().fold(f64::MIN, |a, z| a.max(z.h)), b.iter().fold(f64::MAX, |a, z| a.min(z.l)), last.c);
        let pv = prev.replace(today);
        let Some((ph, pl, pc)) = pv else { continue };
        let avg = (ph + pl + pc) / 3.;
        let (hi_t, lo_t) = (avg + (ph - pl) / 2. + kk * pc, avg - (ph - pl) / 2. - kk * pc);
        let (offp, trp) = (off * pc, tr * pc);
        let mut armed: Option<f64> = None; // +1 high trigger touched, -1 low trigger touched
        let mut pos: Option<(f64, f64, f64, usize)> = None; // (dir, entry, stop, fill minute)
        let mut best: f64 = 0.;
        for (ix, z) in b.iter().enumerate() {
            if let Some((d, en, sp, ei)) = pos {
                if ix > ei {
                    let hit = if d > 0. { z.l <= sp } else { z.h >= sp };
                    if hit { let f = if d > 0. { z.o.min(sp) } else { z.o.max(sp) }; out.push(Trade { dir: d, legs: vec![Leg { i: j, px: en, w: 1.0 }], exit_i: j, exit_px: f, reason: "trailing stop".into(), entry_kind: "stop", signal_i: j, open: false, exits: vec![] }); pos = None; break; }
                    best = if d > 0. { best.max(z.h) } else { best.min(z.l) };
                    let ns = if d > 0. { best - trp } else { best + trp };
                    pos = Some((d, en, if d > 0. { sp.max(ns) } else { sp.min(ns) }, ei));
                }
                continue;
            }
            if let Some(a) = armed {
                let lvl = if a > 0. { hi_t - offp } else { lo_t + offp };
                let hit = if a > 0. { z.l <= lvl } else { z.h >= lvl };
                if hit {
                    let f = if a > 0. { z.o.min(lvl) } else { z.o.max(lvl) };
                    let d = -a;
                    let sp = if d > 0. { f - trp } else { f + trp };
                    // R4 #914: filled at the minute's open (a gap): the stop is live in this minute
                    if f == z.o && if d > 0. { z.l <= sp } else { z.h >= sp } { out.push(Trade { dir: d, legs: vec![Leg { i: j, px: f, w: 1.0 }], exit_i: j, exit_px: sp, reason: "trailing stop".into(), entry_kind: "stop", signal_i: j, open: false, exits: vec![] }); break; }
                    pos = Some((d, f, sp, ix)); best = f;
                }
                continue;
            }
            if z.h >= hi_t { armed = Some(1.); } else if z.l <= lo_t { armed = Some(-1.); }
        }
        if let Some((d, en, _, _)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: j, px: en, w: 1.0 }], exit_i: j, exit_px: b[b.len() - 1].c, reason: "close".into(), entry_kind: "stop", signal_i: j, open: false, exits: vec![] }); }
    }
    Some(out)
}
