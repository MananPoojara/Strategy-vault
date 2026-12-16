//! "Momentum Trading System" (Mts.pdf, research share Manan Pujara/Book-to-rust/Books/Mark Crisp/Mts.pdf; typed scan, 131 pages; the PDF names no
//! author, the folder is "Mark Crisp"). Book id `mtsys`. Lane K6 (catalogue 15 Dec 2026, D038549, second read that reopened the book).
//! The pivot system: a volume surge, a new all-time high, then the three-day pivot pattern to enter, add and trail the stop (pp.13-15, 36-61, 64-65, 109-116).
//! Daily stock bars, long only. Independent reference authors/catalog-1214/K6/mtsys_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mtsys";
const ID: &str = "mtsys_pivot";

const NOTE: &str = "The book prints (pp.13-15, 36-61, 109-116): 'A SURGE IN VOLUME ... AT LEAST a DOUBLING of the previous 6 monthly average volume'; a share 'hitting all time highs'; 'A high point is now defined as a high which is not taken out for AT LEAST THREE days. A low point ... a low which is not taken out for AT LEAST THREE days'; wait for a three-day high, 'draw a line a fraction above this point ... I work on a 1% higher basis' and place the buy order; 'Once you have a high established look for the low' and draw a line 1% below, the abandon level; once filled 'place a protective sell stop @ 7% below your fill price', 'you must not put the initial stop below the first floor'; each new three-day low less 1% is the new sell point and each new three-day high plus 1% is where 'to add to your position'; 'I will only make two buys' (half the intended position, then the other half). The volatility exit (a bar three times the 3-month average length, the stop 'a fraction below the most volatile bar'), the profit exit ('how much of your profits will you protect? This is up to your comfort level') and the market and sector filters (steps 1-3 of the p.116 summary, 'the 2 week high / low rule') are discretionary and are not coded. Declared choices (4): (1) the volume surge is a day in the last 126 trading days whose volume is at least twice the mean of the 126 days before it, tested when the pivot high is confirmed; (2) 'all time high' is read as the pivot high being a new highest high of the stock's whole available history; (3) a pivot is confirmed at the close of the third day after it (a high not exceeded by the next three highs, a low not undercut by the next three lows), the buy stop works from the next day, the first confirmed high before a low is the ceiling (a later confirmed high replaces it until a floor exists), the abandon level is the first floor less 1%, the first stop is the higher of 7% below the fill and the first floor less 1%, and the stop only moves up; (4) daily-bar fills: an order fills at its level or at the open when the bar opens through it, and when one bar reaches both the stop and the add level (or the abandon level and the buy level) the adverse one is taken first. The second half is bought at the next confirmed three-day high plus 1% after the first buy; a trade that never adds is one half-size lot.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Momentum Trading System: volume surge, all-time high, then buy the 3-day pivot high plus 1%, trail on 3-day lows", group: "Momentum Trading System",
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|\"A SURGE IN VOLUME ... AT LEAST a DOUBLING of the previous 6 monthly average volume for that share\" (p.14); a share breaking into an all time high (p.22)",
            "E|\"A high point is now defined as a high which is not taken out for AT LEAST THREE days\"; buy order 1% above it (pp.36, 58); second buy at the next three-day high, \"I will only make two buys\" (p.60)",
            "X|\"place a protective sell stop @ 7% below your fill price\" (p.58); each new three-day low less 1% is the new sell point, the reversal exit (pp.58, 64)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("mtsys", "Momentum Trading System pivots", "volume surge, new high, 3-day pivots")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("surge", "Volume surge: multiple of the previous 6-month average (printed 2)", 2., 1.5, 5., 0.5), p("n", "Pivot: days a high or low must hold (printed 3)", 3., 2., 10., 1.),
        p("buy", "Buy stop above the pivot high, percent (printed 1)", 1., 0., 5., 0.5), p("stop", "Initial stop below the fill, percent (printed 7)", 7., 2., 20., 1.),
        p("floor", "Floor stop below the three-day low, percent (printed 1)", 1., 0., 5., 0.5)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from >= to { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (mult, n, buy, stp, flo) = (g("surge", 2.), g("n", 3.) as usize, 1. + g("buy", 1.) / 100., 1. - g("stop", 7.) / 100., 1. - g("floor", 1.) / 100.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    const W: usize = 126;
    // surge day d: volume at least `mult` times the mean of the W days before it
    let mut sd = vec![false; c.len()];
    for d in W..c.len() { let m: f64 = vol[d - W..d].iter().sum::<f64>() / W as f64; sd[d] = vol[d] >= mult * m && m > 0.; }
    let surge = |t: usize| (t.saturating_sub(W - 1)..=t).any(|d| sd[d]);
    let mut ath = vec![f64::MIN; c.len()]; let mut m = f64::MIN;
    for i in 0..c.len() { ath[i] = m; m = m.max(h[i]); }                          // ath[i] = highest high before bar i
    let is_high = |t: usize| t + n < c.len() && (1..=n).all(|k| h[t + k] <= h[t]);
    let is_low = |t: usize| t + n < c.len() && (1..=n).all(|k| l[t + k] >= l[t]);
    let mut out: Vec<Trade> = vec![];
    // look phase
    let (mut ceil, mut ceil_t, mut floor): (Option<f64>, usize, Option<f64>) = (None, 0, None);
    // position phase
    struct P { e: usize, px: f64, lot2: Option<(usize, f64)>, stop: f64, add: Option<f64>, hi_t: Option<usize>, lo_ok: bool }
    let mut pos: Option<P> = None;
    for b in from..=to {
        if let Some(ps) = pos.as_mut() {
            // orders working on bar b: sell stop, and the add buy stop
            let hit_stop = o[b] <= ps.stop || l[b] <= ps.stop;
            let add_lvl = if ps.lot2.is_none() { ps.add } else { None };
            let gap_add = add_lvl.map_or(false, |a| o[b] >= a);
            if hit_stop {
                let xp = if o[b] <= ps.stop { o[b] } else { ps.stop };
                let legs = match ps.lot2 { Some((i2, p2)) => vec![Leg { i: ps.e, px: ps.px, w: 0.5 }, Leg { i: i2, px: p2, w: 0.5 }], None => vec![Leg { i: ps.e, px: ps.px, w: 1.0 }] };
                out.push(Trade { dir: 1., legs, exit_i: b, exit_px: xp, reason: "stop".into(), entry_kind: "stop", signal_i: ps.e, open: false, exits: vec![] });
                pos = None; ceil = None; floor = None;
            } else if let Some(a) = add_lvl { if gap_add || h[b] >= a { ps.lot2 = Some((b, if gap_add { o[b] } else { a })); } }
        } else if let Some(cl) = ceil {
            let bl = cl * buy;
            let ab = floor.map(|f| f * flo);
            let gap_buy = o[b] >= bl;
            let abandon = !gap_buy && ab.map_or(false, |a| o[b] <= a || l[b] <= a);
            if abandon { ceil = None; floor = None; }
            else if gap_buy || h[b] >= bl {
                let px = if gap_buy { o[b] } else { bl };
                let s0 = (px * stp).max(floor.map_or(0., |f| f * flo));
                pos = Some(P { e: b, px, lot2: None, stop: s0, add: None, hi_t: None, lo_ok: false });
            }
        }
        // confirm pivots at the close of b: pivot bar t = b - n
        if b >= n + 1 {
            let t = b - n;
            match pos.as_mut() {
                None => {
                    if is_high(t) && h[t] >= ath[t] && surge(t) && (floor.is_none()) { ceil = Some(h[t]); ceil_t = t; }
                    else if ceil.is_some() && floor.is_none() && t > ceil_t && is_low(t) { floor = Some(l[t]); }
                }
                Some(ps) => {
                    if t > ps.e {
                        if is_high(t) { ps.add = Some(h[t] * buy); ps.hi_t = Some(t); ps.lo_ok = true; }
                        else if ps.lo_ok && ps.hi_t.map_or(false, |ht| t > ht) && is_low(t) { ps.stop = ps.stop.max(l[t] * flo); ps.lo_ok = false; }
                    }
                }
            }
        }
    }
    if let Some(ps) = pos { let legs = match ps.lot2 { Some((i2, p2)) => vec![Leg { i: ps.e, px: ps.px, w: 0.5 }, Leg { i: i2, px: p2, w: 0.5 }], None => vec![Leg { i: ps.e, px: ps.px, w: 1.0 }] };
        out.push(Trade { dir: 1., legs, exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: ps.e, open: true, exits: vec![] }); }
    Some(out)
}
