//! Stafford Trading Company Newsletter, Issue No 1 (Winter 2005), 'Opening Range Breakout System' (research share, newsletter pdf; source
//! page 'One method: Buy the S&P market at the open of the day plus 6 points. And sell at open minus 6 points ... A three point stop loss is
//! used on all trades'). Book id `stafn`. Run here on real 1-minute bars. Lane K4 (27 Nov 2026, Q424, row T7510).
//! Independent reference: authors/code-1123/ref/stafn_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::Bar1;
use crate::intraday_ep::Fill;

pub const BOOK: &str = "stafn";
const ID: &str = "stafn_orb6";

const NOTE: &str = "[Declared readings] Stafford 6-point opening range breakout (read in full: the 50 percent of yesterday's range and price-trend variants of the same page are other systems and are not coded). Buy stop at the day's open + 6 points and sell-short stop at the open - 6 points, placed at the open; a 3-point stop loss from the fill; positions ride to the close (printed: 'You could have ridden this trade ALL day and come out on the close'). Three numbered unstated choices (R4 #400): (1) one entry per side per day: after a stop-out that side does not re-enter, the opposite side's entry stays live; (2) the 3-point stop is live from the minute after the fill minute (from the fill minute itself when the entry filled at that minute's open, a gap), and the opposite side's entry is looked at from the minute after a stop-out (never in the stop-out minute: the order of the two in one minute is unknown); (3) when one minute reaches both entry levels without opening through one, the level nearer the minute's open fills first (the engine's minute convention). Declared adaptation (#340, not counted): 6 and 3 S&P points become 0.5477 and 0.2739 percent of the day's open (the page's example open 1,095.50) on NIFTY 50 and NIFTYBANK 1-minute bars; the session is the NSE session, the day's open the first minute's open, the close exit the last minute's close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Stafford 6-point opening range breakout with a 3-point stop", group: "Stafford · Opening Range Breakout System", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Buy the S&P market at the open of the day plus 6 points. And sell at open minus 6 points.\"",
            "E|\"Buying at the open plus 6 points got you in at 1101.5\"",
            "X|\"A three point stop loss is used on all trades ... You could have ridden this trade ALL day and come out on the close\""],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("brk", "Breakout distance, % of the open (printed 6 points at the 1,095.50 open = 0.5477%)", 0.5477, 0.1, 2., 0.01),
              p("stp", "Stop distance, % of the open (printed 3 points = 0.2739%)", 0.2739, 0.05, 1., 0.01)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("stafn_orb6", "Stafford opening range breakout", "6-point open breakout with a 3-point stop"))
}

/// Entry fill for a minute: Some((dir, fill)) when a live entry level is reached. Both reached and the minute does not open through one:
/// the level nearer the minute's open first.
fn entry(z: &Bar1, up: Option<f64>, dn: Option<f64>) -> Option<(f64, f64)> {
    let bu = up.filter(|&l| z.h >= l); let sd = dn.filter(|&l| z.l <= l);
    match (bu, sd) {
        (Some(u), None) => Some((1., z.o.max(u))),
        (None, Some(d)) => Some((-1., z.o.min(d))),
        (Some(u), Some(d)) => if z.o >= u { Some((1., z.o)) } else if z.o <= d { Some((-1., z.o)) } else if (u - z.o).abs() <= (z.o - d).abs() { Some((1., u)) } else { Some((-1., d)) },
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (brk, stp) = (g("brk", 0.5477) / 100., g("stp", 0.2739) / 100.);
    let mut out = Vec::new();
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        let o = first.o;
        let (lu, ld) = (o * (1. + brk), o * (1. - brk));
        let (mut up_live, mut dn_live) = (true, true);
        let mut pos: Option<(f64, f64, f64, usize, (u16, Fill))> = None; // (dir, entry, stop, entry minute index, entry fill minute)
        let push = |out: &mut Vec<Trade>, dir: f64, en: f64, xp: f64, why: &str, e: (u16, Fill), xa: (u16, Fill)| out.push(crate::intraday::filled(&x.r[j].ticker, Trade { dir, legs: vec![Leg { i: j, px: en, w: 1.0 }], exit_i: j, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: j, open: false, exits: vec![] }, e, xa));
        for (ix, z) in b.iter().enumerate() {
            let mut stopped = false;
            if let Some((d, en, sp, ei, ea)) = pos {
                if ix > ei {
                    let hit = if d > 0. { z.l <= sp } else { z.h >= sp };
                    if hit { let fill = if d > 0. { z.o.min(sp) } else { z.o.max(sp) }; push(&mut out, d, en, fill, "3-point stop", ea, (z.m, Fill::level(z, fill))); pos = None; stopped = true; }
                }
            }
            if pos.is_none() && !stopped {
                if let Some((d, fill)) = entry(z, up_live.then_some(lu), dn_live.then_some(ld)) {
                    if d > 0. { up_live = false; } else { dn_live = false; }
                    let (sp, ea) = (if d > 0. { fill - stp * o } else { fill + stp * o }, (z.m, Fill::level(z, fill)));
                    // R4 #914: filled at the minute's open (a gap): the stop is live in this minute
                    if fill == z.o && if d > 0. { z.l <= sp } else { z.h >= sp } { push(&mut out, d, fill, sp, "3-point stop", ea, (z.m, Fill::level(z, sp))); }
                    else { pos = Some((d, fill, sp, ix, ea)); }
                }
            }
        }
        if let Some((d, en, _, _, ea)) = pos { let z = &b[b.len() - 1]; push(&mut out, d, en, z.c, "close", ea, (z.m, Fill::Close)); }
    }
    Some(out)
}
