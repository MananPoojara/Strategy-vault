//! Larry Swing, "A Practical Guide to Swing Trading" (mrswing.com e-book). The SwingLab FORCESWING scans and the
//! Master Plan entry/exit rules. Every entry and every daily stop update depends on whether the stock opened 50 cents
//! or more away from the prior close; on such gap days the price levels come from the first 5 or 30 minutes of the
//! session. Lane K2 (17 Dec 2026, second held re-check, R4 #476): the long and short FORCESWING cards run on the 1-minute bars
//! of SPY (the vault has no minute bars of single stocks). The case-study card stays held. Independent check
//! authors/catalog-1214/K2w/lsgst_cmp.py. Page numbers are pdf pages. Sources: library/lsgst/.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{fill_px, session_open, Level};
use super::wsfc::sma;

const BOOK: &str = "lsgst";
const GAP: &str = "intraday bars: on any day the stock opens $0.50 or more from the prior close the Master Plan waits 30 minutes (gap with the trade) or 5 minutes (gap against it) and then sets the buy stop 6 cents beyond that day's high/low so far, and the trailing stop 6 cents beyond that day's low/high so far (pdf p.29-33); kept literally ($0.50 = 0.50 price points), so on index points or NSE rupee prices nearly every day is a gap day. Needs per-ticker series of the high and low of the first 5 and 30 minutes (e.g. OPEN5_HIGH/LOW, OPEN30_HIGH/LOW).";
pub fn live(id: &str) -> bool { id == "lsgst_forceswing_long" || id == "lsgst_forceswing_short" }
const HELD_CASE: &str = "the case-study scan (pdf p.61-63) lists only part of its conditions for three single US stocks (DFXI, PFG, PTEN in 2002) and is an illustration of the FORCESWING scan, not a separate rule; the stocks are not in the vault. The FORCESWING long and short cards carry the book's rule";
pub const NOTE: &str = "[Declared adaptation (R4 #476): the book scans US stocks with a 500,000-share 20-day volume and a $12 price floor and trades them with the Master Plan; run on SPY (daily scan; the gap-day levels from the first 5 or 30 minutes of its 1-minute bars). 4 counted unstated choices (R4 #339), one per item: (1) ADX20 is Wilder's directional index (+DI, -DI, DX smoothed over 20 days, Wilder smoothing); the book calls it a modified moving average of the DI difference; (2) the printed stop-limit order is carried out as a stop: it fills at the stop, or at the minute open when the minute opens beyond it; (3) one order or position at a time: a signal that comes while an order waits (up to 5 trading days) or a position is open is ignored; (4) the short scan's Force condition is the mirror of the long one (the printed short code repeats the long line; p.44 states the sell opportunity). At the book settings the long card has 4 and the short card 10 trades on SPY 1993-2026, too few to read. Printed and coded as printed: the 50-cent gap and the 6-cent offsets are dollar amounts on SPY, not scaled; the half sold at +7%; the stop 4% or 6 cents beyond the reference low, whichever is nearer; the stop raised, never lowered; the entry attempts for 5 days. The stop-update wait is printed the other way round to the entry wait (stop: 5 minutes for a gap in the trade's direction, 30 for a gap against it) and is coded as printed. Engine conventions (labelled, not counted): a stop beyond the open fills at the open; an entry minute is not also checked for its own exits; on a day without minute bars an open position is checked on the daily bar, stop first, and an order is not placed; a minute that reaches the stop and the limit is taken as the stop (counted in the gate row). The position still open at the last bar is closed there at the close and marked open.]";
const P0: &str = "E|No gap (open within $0.50 of the prior close): \"buy the stock the moment it trades 6 cents (1/16) above the previous day's high ... using a buy stop order\" (pdf p.30)";
const P1: &str = "E|Gap of $0.50 or more: \"buy the stock the moment it trades 6 cents above the high of the new day. This would be 30 minutes after the market opens for a gap up or 5 minutes after the market opens for a gap down.\" (pdf p.30)";
const P2: &str = "E|Not executed: \"You can repeat the process for up to 5 trading days.\" (pdf p.31)";
const P3: &str = "X|\"a sell limit order is placed at a price that is 7% above the entry price\" for half the shares (pdf p.30, chart pdf p.32)";
const P4: &str = "X|\"a sell stop ... at 4% below the entry price OR 6 cents below the low of the day that was used for the trade (whichever is higher)\" (pdf p.30)";
const P5: &str = "X|Next days: \"if 6 cents below the previous day's low is higher than yesterday's stop loss, raise the stop loss to this new price\"; on gap days use today's low after waiting 30 min (gap down) / 5 min (gap up) (pdf p.31); the second half is closed only by this trailing stop (pdf p.33)";


pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef {
        id, name, group: "Ch. 6 · The Master Plan + SwingLab scans", session: 0, dir, status: if live(id) { Status::Live } else { Status::NotTestable(HELD_CASE) },
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    vec![
        d("lsgst_forceswing_long", "FORCESWING long + Master Plan", "Long",
            LONG_RULES, NOTE),
        d("lsgst_forceswing_short", "FORCESWING short + Master Plan (mirror)", "Short", SHORT_RULES, NOTE),
        d("lsgst_casestudy_long", "Case-study long setup + Master Plan", "Long", CASE_RULES,
            "Book trades: DFXI 4/26/2002 +4.63%, PFG 4/12/2002 +2.49%, PTEN 3/26/2002 +9.37% (US stocks, not in the vault)."),
    ]
}

const LONG_RULES: &[&str] = &["F|SwingLab code: \"MAV20 >=500000 AND CLOSE>12 AND CLOSE > SMAC10 and CLOSE > SMAC20 AND HIGH < HIGH1 and HIGH1 < HIGH2 AND FORCE3<=0 AND FORCE13>=0 AND ADX20>30\" (p.56)",
    "F|Force Index = Volume(today) * (Close(today) - Close(yesterday)); FORCE3 / FORCE13 = 3- and 13-day moving averages of it (p.43; the book's only MA formula is the simple one, p.41)",
    "F|ADX20 = Wilder ADX over 20 days (p.26, p.45)",
    P0, P1, P2, P3, P4, P5];
const SHORT_RULES: &[&str] = &["F|SwingLab code: \"MAV20 >=500000 AND CLOSE>12 AND CLOSE < SMAC10 and CLOSE < SMAC20 AND LOW > LOW1 and LOW1 > LOW2 AND FORCE3<=0 AND FORCE13>=0 AND ADX20>30\" (p.57). The force line repeats the long scan; the comment beside it ('won by the bulls, but still the bears are in control') and p.44 'SELL opportunity: FI-13MA =<0, FI-3MA >= 0' give the mirror FORCE3>=0 AND FORCE13<=0",
    "E|\"A short swing is a mirror image of a long swing\" (pdf p.33): sell stop 6 cents below the previous day's low; buy stop 4% above entry or 6 cents above the trigger day's high, whichever is lower; buy limit for half at 7% below (pdf p.34-35)",
    "X|Short: buy-stop 4% above the entry or 6 cents above the high of the reference day, whichever is lower; lowered each day to 6 cents above the previous day's high (after a gap, the high of the first 5 or 30 minutes), never raised; the second half is closed only by this trailing stop (pdf p.33-35)"];
const CASE_RULES: &[&str] = &["F|\"CLOSE > SMAC50 and CLOSE > SMAC20 ... and HIGH < HIGH1 and HIGH1 < HIGH2 AND ... FORCE3<=0 AND FORCE13>=0\" (case studies p.61-63)", P0, P1, P3, P4, P5];

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "lsgst_forceswing_long" => ("lsgst_master", "Larry Swing Master Plan", "FORCESWING long"),
        "lsgst_forceswing_short" => ("lsgst_master", "Larry Swing Master Plan", "FORCESWING short"),
        "lsgst_casestudy_long" => ("lsgst_master", "Larry Swing Master Plan", "case-study long"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    live(id).then(|| vec![
        ParamDef { key: "gap", label: "Gap size, dollars (0.50)", def: 0.50, min: 0.05, max: 5., step: 0.05 },
        ParamDef { key: "off", label: "Offset beyond the level, dollars (0.06)", def: 0.06, min: 0.01, max: 1., step: 0.01 },
        ParamDef { key: "tgt", label: "Half-position profit target (0.07)", def: 0.07, min: 0.02, max: 0.2, step: 0.01 },
        ParamDef { key: "stp", label: "Maximum loss (0.04)", def: 0.04, min: 0.01, max: 0.1, step: 0.01 },
        ParamDef { key: "days", label: "Order attempts, trading days (5)", def: 5., min: 1., max: 10., step: 1. },
        ParamDef { key: "adx", label: "ADX length (20)", def: 20., min: 5., max: 40., step: 1. },
    ])
}

/// Wilder ADX(n) of the daily bars (+DM, -DM, TR smoothed with Wilder smoothing, DX smoothed again).
fn adx(h: &[f64], l: &[f64], c: &[f64], n: usize) -> Vec<f64> {
    let k = c.len();
    let (mut tr, mut pdm, mut mdm) = (vec![f64::NAN; k], vec![f64::NAN; k], vec![f64::NAN; k]);
    for i in 1..k {
        tr[i] = (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs());
        let (u, d) = (h[i] - h[i - 1], l[i - 1] - l[i]);
        pdm[i] = if crate::connors::dm_gt(u, d, h[i]) && u > 0. { u } else { 0. };
        mdm[i] = if crate::connors::dm_gt(d, u, h[i]) && d > 0. { d } else { 0. };
    }
    let (st, sp, sm) = (crate::connors::wilder(&tr, n), crate::connors::wilder(&pdm, n), crate::connors::wilder(&mdm, n));
    let dx: Vec<f64> = (0..k).map(|i| { if st[i].is_nan() || st[i] <= 0. { return f64::NAN; } let (p, m) = (100. * sp[i] / st[i], 100. * sm[i] / st[i]); if p + m > 0. { 100. * (p - m).abs() / (p + m) } else { 0. } }).collect();
    crate::connors::wilder(&dx, n)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !live(id) || from >= to || to >= x.r.len() { return None; }
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return None; }
    let mm = x.minutes?;
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (gap, off, tgt, stp, days, na) = (g("gap"), g("off"), g("tgt"), g("stp"), g("days").round() as usize, g("adx").round() as usize);
    let d: f64 = if id == "lsgst_forceswing_long" { 1. } else { -1. };
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    if vol.iter().all(|v| v.is_nan()) { return None; }
    let force: Vec<f64> = (0..n).map(|i| if i == 0 { f64::NAN } else { vol[i] * (c[i] - c[i - 1]) }).collect();
    let (f3, f13, mav20, s10, s20) = (sma(&force, 3), sma(&force, 13), sma(&vol, 20), sma(c, 10), sma(c, 20));
    let ax = adx(h, l, c, na);
    let signal = |i: usize| -> bool {
        if i < 2 || [f3[i], f13[i], mav20[i], s10[i], s20[i], ax[i]].iter().any(|v| v.is_nan()) { return false; }
        let base = mav20[i] >= 500_000. && x.printed(i, c[i]) > 12. && ax[i] > 30.;
        if d > 0. { base && c[i] > s10[i] && c[i] > s20[i] && h[i] < h[i - 1] && h[i - 1] < h[i - 2] && f3[i] <= 0. && f13[i] >= 0. }
        else { base && c[i] < s10[i] && c[i] < s20[i] && l[i] > l[i - 1] && l[i - 1] > l[i - 2] && f3[i] >= 0. && f13[i] <= 0. }
    };
    let day_bars = |i: usize| -> Option<Vec<crate::intraday::Bar1>> {
        let date = &x.r[i].date;
        let open = session_open(&x.r[i].ticker, date);
        let b: Vec<_> = mm.day(date)?.into_iter().filter(|m| m.m >= open && m.m < 16 * 60).collect();
        if b.is_empty() { None } else { Some(b) }
    };
    let open_m = 9 * 60 + 30;
    let mut out = vec![];
    let mut i = from.max(40);
    let last = to.min(n - 1);
    while i < last {
        if !signal(i) { i += 1; continue; }
        // the order works on the trading days after the signal, up to `days` of them
        let mut pos: Option<(usize, f64, f64, f64, bool)> = None; // (entry day, entry px, stop, limit, half already sold)
        let mut exits: Vec<(usize, f64, f64)> = vec![];
        let mut j = i + 1;
        let mut entry_i = 0usize;
        let mut ep = 0.;
        let mut closed_at = None;
        while j <= last {
            if pos.is_none() && j > i + days { break; }
            let gp = d * (o[j] - c[j - 1]);
            let bars = day_bars(j);
            if pos.is_none() {
                let Some(bars) = bars else { j += 1; continue };
                // entry wait: 30 minutes for a gap in the trade's direction, 5 for a gap against it
                let w = if gp >= gap { 30 } else if gp <= -gap { 5 } else { 0 };
                let (lvl, lowref) = if w == 0 { if d > 0. { (h[j - 1] + off, l[j - 1]) } else { (l[j - 1] - off, h[j - 1]) } } else {
                    let r: Vec<_> = bars.iter().filter(|b| b.m < open_m + w).collect();
                    if r.is_empty() { j += 1; continue; }
                    if d > 0. { (r.iter().map(|b| b.h).fold(f64::MIN, f64::max) + off, r.iter().map(|b| b.l).fold(f64::MAX, f64::min)) }
                    else { (r.iter().map(|b| b.l).fold(f64::MAX, f64::min) - off, r.iter().map(|b| b.h).fold(f64::MIN, f64::max)) }
                };
                let Some(k0) = bars.iter().position(|b| b.m >= open_m + w && ((d > 0. && b.h >= lvl) || (d < 0. && b.l <= lvl))) else { j += 1; continue };
                ep = fill_px(&bars[k0], Level { up: d > 0., px: lvl });
                entry_i = j;
                let st = if d > 0. { (ep * (1. - stp)).max(lowref - off) } else { (ep * (1. + stp)).min(lowref + off) };
                pos = Some((j, ep, st, ep * (1. + d * tgt), false));
                // manage the rest of the entry day
                let (_, _, stop, lim, mut half) = pos.unwrap();
                let mut done = false;
                for b in &bars[k0 + 1..] {
                    let hit_stop = if d > 0. { b.l <= stop } else { b.h >= stop };
                    if hit_stop { let px = fill_px(b, Level { up: d < 0., px: stop }); exits.push((j, px, if half { 0.5 } else { 1. })); done = true; break; }
                    let hit_lim = !half && if d > 0. { b.h >= lim } else { b.l <= lim };
                    if hit_lim { exits.push((j, fill_px(b, Level { up: d > 0., px: lim }), 0.5)); half = true; }
                }
                pos = Some((entry_i, ep, stop, lim, half));
                if done { closed_at = Some(j); break; }
                j += 1;
                continue;
            }
            // a later day of the open position
            let (ei, epx, mut stop, lim, mut half) = pos.unwrap();
            match bars {
                None => {
                    // no minute bars: the daily bar, stop first
                    let hit_stop = if d > 0. { l[j] <= stop } else { h[j] >= stop };
                    if hit_stop { let px = if d > 0. { o[j].min(stop) } else { o[j].max(stop) }; exits.push((j, px, if half { 0.5 } else { 1. })); closed_at = Some(j); break; }
                    if !half && (if d > 0. { h[j] >= lim } else { l[j] <= lim }) { exits.push((j, if d > 0. { o[j].max(lim) } else { o[j].min(lim) }, 0.5)); half = true; }
                    pos = Some((ei, epx, stop, lim, half));
                }
                Some(bars) => {
                    // stop update: 5 minutes after a gap in the trade's direction, 30 after a gap against it, none without a gap
                    let w = if gp >= gap { 5 } else if gp <= -gap { 30 } else { 0 };
                    let new_stop = if w == 0 { if d > 0. { l[j - 1] - off } else { h[j - 1] + off } } else {
                        let r: Vec<_> = bars.iter().filter(|b| b.m < open_m + w).collect();
                        if r.is_empty() { stop } else if d > 0. { r.iter().map(|b| b.l).fold(f64::MAX, f64::min) - off } else { r.iter().map(|b| b.h).fold(f64::MIN, f64::max) + off }
                    };
                    let mut finished = false;
                    for b in bars.iter() {
                        if b.m >= open_m + w && ((d > 0. && new_stop > stop) || (d < 0. && new_stop < stop)) { stop = new_stop; }
                        let hit_stop = if d > 0. { b.l <= stop } else { b.h >= stop };
                        if hit_stop { exits.push((j, fill_px(b, Level { up: d < 0., px: stop }), if half { 0.5 } else { 1. })); finished = true; break; }
                        if !half && (if d > 0. { b.h >= lim } else { b.l <= lim }) { exits.push((j, fill_px(b, Level { up: d > 0., px: lim }), 0.5)); half = true; }
                    }
                    pos = Some((ei, epx, stop, lim, half));
                    if finished { closed_at = Some(j); break; }
                }
            }
            j += 1;
        }
        let Some((ei, epx, _, _, half)) = pos else { i += days.max(1); continue };
        let (exit_i, open_flag) = match closed_at { Some(k) => (k, false), None => {
            // still open at the last bar: the remainder is closed there at the close
            exits.push((last, c[last], if half { 0.5 } else { 1. })); (last, true) } };
        let xp = exits.iter().map(|e| e.1 * e.2).sum::<f64>() / exits.iter().map(|e| e.2).sum::<f64>();
        out.push(Trade { dir: d, legs: vec![Leg { i: ei, px: epx, w: 1. }], exit_i, exit_px: xp, reason: format!("FORCESWING {} entry, half at +{}%, trailing stop", if d > 0. { "long" } else { "short" }, (tgt * 100.).round()), entry_kind: "stop", signal_i: i, open: open_flag, exits });
        i = exit_i.max(i + 1);
        if open_flag { break; }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_case_study_is_held() {
        assert!(super::catalogue().iter().all(|d| super::live(d.id) == matches!(d.status, crate::connors::Status::Live)));
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && live(def.id),
    label: "The book scans and trades US stocks (500,000 shares a day, price above $12); run on the daily bars and 1-minute bars of SPY, the only series with minute bars (R4 #340, #476)",
    basis: "Larry Swing, A Practical Guide to Swing Trading, ch.6 and the SwingLab scans (pdf p.26-35, p.55-57); independent check authors/catalog-1214/K2w/lsgst_cmp.py",
};
