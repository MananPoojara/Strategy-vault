//! Michael S. Johnson (Taleon Enterprises), "The Strike of the Vulture!" (2003; book id `vulture`, catalogue row D070915), manual lines L177-241, L309-331, L345-370: a Gann-style
//! one-day swing chart; the swing tops and bottoms are "auto points"; "we enter the market when these auto points have been passed by 1 point on either a sell or a buy basis";
//! the exit is one-cancels-other, "50 up 20 down". Lane K6 (16 Dec 2026), reference authors/conv-1214/K6/vulture_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vulture";
const ID: &str = "vulture_swing_50_20";

const NOTE: &str = "[HELD by R4 #175 (lane K2, 19 Dec 2026): the entry bar reaches the scaled 20 point stop in about 76 percent of the reference trades on the S&P 500 and the Dow (measurement authors/conv-1123/K2/vulture_entrybar.txt), so daily bars cannot settle the order of the stop entry and the stop; the card publishes no figures] [Stated rule, audit read D070915 rules_found; 4 counted unstated details (#339/#400, audit verdict wins #474)] (1) trend filter: none, both the buy stop above the previous swing top and the sell stop below the previous swing bottom are live every day (the book prefers entries with the trend judged from drawn lines and allows against-trend auto points as higher risk); (2) the 1-point margin and the 50-point target / 20-point stop are the book's SPI points at an index level of 6000 (its own order example) and are scaled to the entry price (price x points / 6000), so on the S&P 500 at 1500 the target is 12.5 points; (3) when one bar touches both the target and the stop the stop is taken, a gap through a level fills at the open, and when one bar crosses both the buy and the sell stop the one nearer the open is taken; (4) the previous top (bottom) is the most recent confirmed swing top (bottom) of the swing chart. Labelled, not counted: an up day has a higher high and a higher low than the last drawn day, a down day lower both, an inside day (and any tie) draws nothing, an outside day extends the extreme of the running direction and the next drawn day is compared with it (L180-203); orders are one-day stops placed after the close (L338); the exit applies from the entry bar on, entry before exit within a bar; the optional 10-point anticipation entry and the trailing stop variant (L281-287) are not coded. The author's own claims (16 successful of 18 trades on one weekly chart, L230; about two-thirds winners, L65-66) are statements without dates, not a reported result series, and the 5800 in its order example is read as 5980 (a 20-point stop).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Vulture swing chart: stop entry 1 point beyond the previous swing top/bottom, +50 / -20 point exit", group: "Johnson · The Strike of the Vulture", session: 0, dir: "Long/Short", status: Status::NotTestable("held by R4 #175: on the S&P 500 and the Dow daily bars the entry bar reaches the 20 point stop (scaled, 0.33 percent of the price) in about 76 percent of the trades (limit 5%), so the order of the stop entry and the stop or target inside a daily bar decides those trades and daily bars cannot settle it"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|\"We enter the market when these auto points have been passed by 1 point on either a sell or a buy basis\" (L330): buy stop 1 point above the previous swing top, sell stop 1 point below the previous swing bottom; the swing chart draws up days (higher top and bottom) and down days, inside days draw nothing (L180-203).",
            "X|\"50 up 20 down. Sell or Buy figure plus or minus 50 and 20 points\", one cancels the other (L349, L362-370).",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("vulture", "Vulture swing chart", "auto-point stop entry, 50/20 exit")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("target", "Profit objective in index points at the reference level (printed 50)", 50., 10., 100., 5.),
        p("stop", "Loss limit in index points at the reference level (printed 20)", 20., 5., 50., 5.),
        p("margin", "Points the auto point must be passed by (printed 1)", 1., 0., 5., 1.),
        p("level", "Reference index level the points are quoted at (the book's SPI example 6000)", 6000., 1000., 20000., 500.),
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (tg, sp, mg, lv) = (g("target", 50.), g("stop", 20.), g("margin", 1.), g("level", 6000.));
    let (mut dir, mut top, mut bot) = (0i8, f64::NAN, f64::NAN);
    let (mut run_h, mut run_l) = (f64::NAN, f64::NAN);
    let (mut ph, mut pl) = (x.h[0], x.l[0]);
    let mut out = Vec::new();
    let mut i = 0usize; // bar whose close has just been processed
    while i < to {
        if i > 0 {
            let (h, l) = (x.h[i], x.l[i]);
            if h > ph && l > pl { if dir != 1 { if dir == -1 { bot = run_l; } dir = 1; run_h = h; } else { run_h = run_h.max(h); } ph = h; pl = l; }
            else if h < ph && l < pl { if dir != -1 { if dir == 1 { top = run_h; } dir = -1; run_l = l; } else { run_l = run_l.min(l); } ph = h; pl = l; }
            else if h > ph && l < pl { if dir == 1 { run_h = run_h.max(h); } if dir == -1 { run_l = run_l.min(l); } ph = h; pl = l; }
        }
        // orders for the next bar
        let j = i + 1;
        let (bo, so) = (top, bot); // previous confirmed swing top / bottom
        let f = |px: f64| px / lv;
        if i >= from.max(1) && (bo.is_finite() || so.is_finite()) {
            let mut fill: Option<(f64, f64)> = None; // (direction, price)
            let b = if bo.is_finite() { Some(bo + mg * f(bo)) } else { None };
            let s = if so.is_finite() { Some(so - mg * f(so)) } else { None };
            let bh = b.filter(|&v| x.h[j] >= v); let sh = s.filter(|&v| x.l[j] <= v);
            match (bh, sh) {
                (Some(bv), None) => fill = Some((1., x.o[j].max(bv))),
                (None, Some(sv)) => fill = Some((-1., x.o[j].min(sv))),
                (Some(bv), Some(sv)) => { let (fb, fs) = (x.o[j].max(bv), x.o[j].min(sv)); if (fb - x.o[j]).abs() <= (x.o[j] - fs).abs() { fill = Some((1., fb)); } else { fill = Some((-1., fs)); } }
                _ => {}
            }
            if let Some((d, e)) = fill {
                let (t, st) = (tg * e / lv, sp * e / lv);
                let (tpx, spx) = (e + d * t, e - d * st);
                let mut ex: Option<(usize, f64, &str)> = None;
                for k in j..=to {
                    // gap beyond a level on a later bar fills at the open; on the entry bar the level itself
                    let (stop_hit, tgt_hit) = if d > 0. { (x.l[k] <= spx, x.h[k] >= tpx) } else { (x.h[k] >= spx, x.l[k] <= tpx) };
                    if stop_hit { let px = if k > j && ((d > 0. && x.o[k] <= spx) || (d < 0. && x.o[k] >= spx)) { x.o[k] } else { spx }; ex = Some((k, px, "stop")); break; }
                    if tgt_hit { let px = if k > j && ((d > 0. && x.o[k] >= tpx) || (d < 0. && x.o[k] <= tpx)) { x.o[k] } else { tpx }; ex = Some((k, px, "target")); break; }
                }
                let (xi, xp, why, open) = match ex { Some((k, q, w)) => (k, q, w, false), None => (to, x.c[to], "open", true) };
                out.push(Trade { dir: d, legs: vec![Leg { i: j, px: e, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: i, open, exits: vec![] });
                // resume the swing chart from the bar after the exit (bars up to the exit are processed below)
                while i < xi {
                    i += 1; if i > to { break; }
                    let (h, l) = (x.h[i], x.l[i]);
                    if h > ph && l > pl { if dir != 1 { if dir == -1 { bot = run_l; } dir = 1; run_h = h; } else { run_h = run_h.max(h); } ph = h; pl = l; }
                    else if h < ph && l < pl { if dir != -1 { if dir == 1 { top = run_h; } dir = -1; run_l = l; } else { run_l = run_l.min(l); } ph = h; pl = l; }
                    else if h > ph && l < pl { if dir == 1 { run_h = run_h.max(h); } if dir == -1 { run_l = run_l.min(l); } ph = h; pl = l; }
                }
                i = xi; continue;
            }
        }
        i += 1;
    }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "The Vulture swing-chart method (Johnson, The Strike of the Vulture, 2003) is stated for SPI, FTSE, Dow and S&P index futures in index points; it runs on the Dow and S&P 500 index and ETF daily bars (SPX, SPY, DJI, DIA) as a declared application with the 1, 50 and 20 points scaled by price over the book's SPI level of 6000",
    basis: "Johnson, The Strike of the Vulture, manual L177-241, L309-331, L345-370; UNVERIFIED (the book prints no dated trades)",
};
