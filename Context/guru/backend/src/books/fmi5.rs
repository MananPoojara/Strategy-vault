//! Braden Glett, "The Five Minute Investor" (Investopedia University; book id `fmi5`, catalogue row D049308), Ch.7 The Reverse Scale Strategy with Ch.9 Implementing it (printed pp.53-55, 67-72): stocks
//! making new 52-week highs are bought in equal dollars, with an equal-dollar add at every decision point 50 percent above the previous one, and the whole position is sold when the price falls back to
//! the previous decision point (the first stop is entry / 1.5); after a sell-out no new purchase until the S&P 500 makes a new 52-week high. Lane K6 (17 Dec 2026), lead 04:58 order (audit D049308.md,
//! rules_found). The same chapter-7 sizing and exit is coded for a first-bar start as fmirs_reverse_scale (K2, sister edition D056587); this card adds the printed new-high entry and the S&P re-entry gate.
//! Reference authors/conv-1214/K6/fmi5_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fmi5";
const ID: &str = "fmi5_reverse_scale_highs";

const NOTE: &str = "[HELD, 6 counted readings, more than four (R4 #339/#468(a), REV-1217f): withheld, the code and the independent reference are kept, no result is published; the book prints a worked example with a profit figure (printed pp.53-55) but no performance table, so there is no printed-vs-ours comparison (R4 #368)] Printed (pp.67-72, Ch.9 steps; pp.53-55 Ch.7): restrict picking to the 52-week highs list; weed out defensive issues and stocks under $15; buy an initial equal-dollar position at the market open after the signal; decision points are the entry price times 1.5 successively; Rule 1 add the initial dollar amount whenever a decision point not previously reached is touched; Rule 2 when the stock declines to touch the previous decision point sell the entire position (before any decision point the stop is the entry divided by 1.5: 20 to 13 1/4); Rule 4 after being sold out do not reinvest until the S&P 500 makes a new 52-week high. Counted (six): (1) a new 52-week high = a close above the highest close of the previous 252 bars; the purchase is made at the next open; decision points and the sell-out are read on closes, adds at the close of the day a point is first reached (as in fmirs_reverse_scale); (2) the $15 price floor is not applied: it needs unadjusted US closes, which the vault does not hold (R4 #488a, decision #166), so the printed rule is NeedsData on that point; (3) the defensive-sector weeding is not applied (no sector data); (4) the choice among several simultaneous highs (small caps preferred) is not a rule of one stock, the card runs one stock at a time; (5) the unit allocation is split into the example table's 5 equal-dollar purchases (entry and decision points 1-4, each one fifth) although printed Rule 1 has no cap: no purchase beyond decision point 4 because the engine's unit allocation cannot hold more; (6) the S&P gate: after a sell-out the next purchase needs a stock new-high signal on a day after the S&P 500 index has closed above the highest close of its previous 252 bars; the first campaign of a run needs no gate. Not coded: margin (Ch.8), the discretionary chart and takeover screen (p.30).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Reverse Scale Strategy on new 52-week highs: equal-dollar adds every 50 percent, sell back at the previous decision point, S&P new-high re-entry gate", group: "Glett · The Five Minute Investor", session: 0,
        dir: "Long", status: Status::NotTestable("Withheld (R4 #339 / #484, REV-1217f): six counted readings, more than four, one of them the printed $15 price floor that needs unadjusted US closes (#166); the code and the independent reference are kept, no result is published"), needs_volume: false, needs_vix: false, needs_series: &["SPX_CLOSE"], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|\"Restrict your stock picking to the 52-week highs list ... Weed out stocks selling for less than $15/share\" (Step 4, p.67); initial equal-dollar position bought \"at the market open\" after the signal (p.68); Rule 1: \"Whenever a stock advances so that it touches a Decision Point not previously achieved, add a dollar amount to your position in that stock approximately equal to the dollar amount originally bought\" (p.70); decision points = entry price x 1.5 successively (p.53)",
            "X|Rule 2: \"Whenever a stock declines to touch the previous Decision Point, sell the entire position\" (p.71); initial stop = entry / 1.5 (p.55: 20 to 13 1/4); Rule 4: after being sold out, do not reinvest until the S&P 500 makes a new 52-week high (p.72)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("fmirs_reverse_scale", "Reverse scale", "new-high entry, S&P gate")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "step", label: "Decision-point multiple (printed 1.5 = 50 percent)", def: 1.5, min: 1.1, max: 3., step: 0.1 },
        ParamDef { key: "hi", label: "New-high look-back in bars (52 weeks, read as 252)", def: 252., min: 60., max: 504., step: 1. },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let Some(spx) = x.series("SPX_CLOSE") else { return Some(Vec::new()) };
    let step = p.get("step").copied().unwrap_or(1.5).max(1.01);
    let hi = p.get("hi").copied().unwrap_or(252.).round() as usize;
    let n = to + 1; let (o, c) = (&x.o[..n], &x.c[..n]);
    let top = |v: &[f64], t: usize| v[t - hi..t].iter().cloned().fold(f64::MIN, f64::max);
    let mut out = Vec::new();
    let mut gated = false;
    let mut t = from.max(hi);
    while t + 1 <= to {
        if gated {
            if t < spx.len() && spx[t].is_finite() && spx[t] > top(spx, t) { gated = false; }
            t += 1; continue;
        }
        if !(c[t] > top(c, t)) { t += 1; continue; }
        let j = t + 1; let p0 = o[j];
        let level = |k: i32| p0 * step.powi(k);
        let mut legs = vec![Leg { i: j, px: p0, w: 0.2 }];
        let mut k: i32 = 0; let mut ended: Option<(usize, &str)> = None;
        for u in j..=to {
            if k == 0 && c[u] <= p0 / step { ended = Some((u, "loss-cutting point")); break; }
            if k >= 1 && c[u] <= level(k - 1) { ended = Some((u, "back to previous decision point")); break; }
            while k < 4 && c[u] >= level(k + 1) { k += 1; legs.push(Leg { i: u, px: c[u], w: 0.2 }); }
        }
        match ended {
            Some((u, why)) => { out.push(Trade { dir: 1., legs, exit_i: u, exit_px: c[u], reason: why.into(), entry_kind: "open", signal_i: t, open: false, exits: vec![] }); gated = true; t = u; }
            None => { out.push(Trade { dir: 1., legs, exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: t, open: true, exits: vec![] }); break; }
        }
    }
    Some(out)
}
