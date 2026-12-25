//! Van K. Tharp Institute, 'VTI Swing Trading Course' notes (research share #Process/VAN THARP/Swing Trading System/Notes): the Channeling setup (1.11 p.3; 1.03 p.15) and the Overreaction setup (1.13 p.3-4; 1.03 p.18).
//! Book id `vtiss`. Lane K1 (catalogue-1214, D000860). Independent reference authors/conv-1123/K1/cat1214/vtiss_ref.py.
use crate::connors::{atr, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vtiss";
const CH: &str = "vtiss_channeling";
const OR: &str = "vtiss_overreaction";

const NOTE_CH: &str = "[Declared adaptation (R4 #340) + 4 card-specific unstated choices] The notes print (1.11 p.3) Channeling: '1 Close > 200 day MA; 2 Williams%R(10) < -80; Add a 2d position if Williams%R(10) < -80 while in the trade', 'Buy at the close (or tomorrow's opening)' (1.03 p.15) and 'Exit tomorrow at the open, when today's close generates a Williams%R(10) > -30' (both positions). At most 2 positions per index; the optional 3% (US) / 5% (other) trailing stop and the 8th-day time exit are not applied. The notes trade ten index ETFs; run on the actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation. Unstated: (1) the 200-day MA is a simple average (1.03); (2) entries and the add are filled at the signal close (the first of the two fills the notes name); (3) each of the two positions is half of the allocation (the notes size each position at 10% of the account; the engine caps a trade at one unit), and the exit is the next open; (4) the second position also needs the close above the 200-day MA (the page lists the add as its own line and does not say whether the trend condition applies to it).";
const NOTE_OR: &str = "[Declared adaptation (R4 #340) + 3 card-specific unstated choices] The notes print (1.13 p.3-4) Overreaction: 'Close > 200 day MA; Daily High < 10 day MA; Close < Long trigger' with the trigger 'daily close 1% or 1x ATR% away from the 10 day MA', entry 'at the close today or tomorrow's opening', a second position if the conditions repeat, and 'Exit tomorrow at the open, when today's close is greater than the 10 day moving average' (1.03 p.18: 'Close 1x ATR% < 10d SMA', ATR% = ATR(14) / price). At most 2 positions per index; the optional stop and 8th-day time exit are not applied; long side only (the short side is only hinted). Run on actual indices as a declared adaptation. Unstated: (1) the trigger is 1x ATR% (the ATR(14) / close, the definition in 1.03) rather than the 1% alternative (parameter); (2) fills at the signal close, each of the two positions is half of the allocation, exit at the next open; (3) the 200- and 10-day averages are simple.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Van Tharp Institute · VTI Swing Trading Course", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(CH, "VTI Channeling: close above the 200-day MA and Williams %R(10) below -80, exit at the next open once %R(10) is above -30",
          &["E|\"1 Close > 200 day MA; 2 Williams%R(10) < -80; Add a 2d position if Williams%R(10) < -80 while in the trade\" (1.11 p.3)", "X|\"Exit tomorrow at the open, when today's close generates a Williams%R(10) > -30\" (1.11 p.3)"], NOTE_CH),
        d(OR, "VTI Overreaction: close above the 200-day MA, high below the 10-day MA and close 1x ATR% under it, exit at the next open once the close is above the 10-day MA",
          &["E|\"Close > 200 day MA; Daily High < 10 day MA; Close < Long trigger\" (1.13 p.3-4); trigger \"1x ATR% away from the 10 day MA\"", "X|\"Exit tomorrow at the open, when today's close is greater than the 10 day moving average\" (1.13)"], NOTE_OR),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { CH => Some((CH, "VTI Channeling", "Williams %R pullback in an uptrend")), OR => Some((OR, "VTI Overreaction", "ATR overreaction below the 10-day MA")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        CH => Some(vec![p("lo", "Entry: %R below (printed -80)", -80., -95., -50., 1.), p("hi", "Exit: %R above (printed -30)", -30., -50., -5., 1.)]),
        OR => Some(vec![p("atr", "Trigger distance in ATR% units (printed 1)", 1., 0.25, 3., 0.25), p("pct", "Fixed % trigger instead of ATR% (0 = ATR%; printed alternative 1)", 0., 0., 5., 0.25)]),
        _ => None,
    }
}

pub fn willr(h: &[f64], l: &[f64], c: &[f64], n: usize) -> Vec<f64> {
    (0..c.len()).map(|i| {
        if i + 1 < n { return f64::NAN; }
        let hh = h[i + 1 - n..=i].iter().cloned().fold(f64::MIN, f64::max);
        let ll = l[i + 1 - n..=i].iter().cloned().fold(f64::MAX, f64::min);
        if hh > ll { (hh - c[i]) / (hh - ll) * -100. } else { f64::NAN }
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !matches!(id, CH | OR) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let ma200 = sma(&x.c, 200);
    let (wr, ma10, a) = (willr(&x.h, &x.l, &x.c, 10), sma(&x.c, 10), atr(&x.r, 14));
    let (lo, hi, atrm, pct) = (g("lo", -80.), g("hi", -30.), g("atr", 1.), g("pct", 0.) / 100.);
    let enter = |i: usize| -> bool {
        if !(x.c[i] > ma200[i]) { return false; }
        if id == CH { wr[i] < lo } else {
            let trig = if pct > 0. { pct } else { atrm * a[i] / x.c[i] };
            x.h[i] < ma10[i] && x.c[i] < ma10[i] * (1. - trig)
        }
    };
    let leave = |i: usize| -> bool { if id == CH { wr[i] > hi } else { x.c[i] > ma10[i] } };
    let mut out = Vec::new();
    let mut cur: Option<(usize, Vec<Leg>)> = None;
    for i in from..=to {
        if let Some((ei, legs)) = cur.as_mut() {
            if leave(i) && i < to {
                let (ei, legs) = (*ei, std::mem::take(legs));
                out.push(Trade { dir: 1.0, legs, exit_i: i + 1, exit_px: x.o[i + 1], reason: if id == CH { "%R(10) above the exit level".into() } else { "close above the 10-day MA".into() }, entry_kind: "close", signal_i: ei, open: false, exits: vec![] });
                cur = None;
                // the exit fills at the next open; a new signal is taken from the next bar
                continue;
            }
            if legs.len() < 2 && enter(i) && !(i == *ei) { legs.push(Leg { i, px: x.c[i], w: 0.5 }); }
            continue;
        }
        if i >= 200 && enter(i) && !out.last().map_or(false, |t| t.exit_i > i) { cur = Some((i, vec![Leg { i, px: x.c[i], w: 0.5 }])); }
    }
    if let Some((ei, legs)) = cur { out.push(Trade { dir: 1.0, legs, exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "close", signal_i: ei, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runs_and_exits_after_entry() {
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        for id in [CH, OR] { let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap(); assert!(t.iter().all(|q| q.legs[0].i <= q.exit_i && q.legs.len() <= 2)); }
    }
}
