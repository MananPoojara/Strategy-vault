//! Mark Crisp, "Momentum Trading System" (stressfreetrading.com, 2003; research share USB HDD 2/tRADING KNO-2/Mark Crisp - Momentum Share
//! Trading System + elas/Mts.pdf, a 131-page scan read through OCR: authors/conv-1123/K1/q9002/ocr_all.txt, page numbers cited). Book id `crmts`.
//! Long side of the printed system: a share at an all-time high on a surge in volume, a three-day-high "ceiling" +1% buy stop, a three-day-low
//! "floor" -1% abandon line, an initial stop 8% below the fill or at the floor, whichever is closer, a second (double-size) buy at the next ceiling, floor-trailed stops, the volatility and profit
//! exits. Stocks only. Lane K1 (2 Dec 2026, queue row 9002). Independent reference authors/conv-1123/K1/q9002/crmts_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "crmts";
const ID: &str = "crmts_momentum";

const NOTE: &str = "[Declared readings; 11 card-specific unstated choices, above the 4-choice cap of R4 #400 and listed one per item; kept live pending the lead's decision] The manual (read through OCR, 131 pages: the rules are pp.14-67) is objective for the long side; the short side repeats it 'in reverse' but adds judgement filters (never short a share in a hot sector, the uptick rule) and is not coded; position sizing is shown for an $18,000 account (a third per trade, first buy a third of that, second buy twice as much) and is read as relative leg weights 1 : 2. Source-spoken: volume surge = at least double the previous six-month average volume; share at an all-time high (two-year or one-year highs only as a fallback); at least 12 months listed; ceiling = a high not exceeded for three days, floor = a low not exceeded for three days and only after a ceiling; buy stop 1% above the ceiling; abandon (scratch) if the price CLOSES below 1% under the floor before the fill; stop 7% below the fill; trailing stop 1% below each new floor; the stop is never lowered; second buy at the next ceiling +1% (two buys only); volatility exit = a daily bar three times the average bar of the past three months: stop moved to just below it; profit exit = protect 50% of the profit once 25% up. Choices: (1) the all-time high is the highest high of the series held (data start 2000 for the Nifty stocks) and the surge compares the bar's volume with the mean of the previous 126 bars; (2) a setup day is that bar; ceilings count from it, and a ceiling is any bar whose high is not exceeded by the next three bars (equal highs allowed), known at the third bar's close; (3) the buy order is live from the day after the ceiling is known and fills at the level or at the open when it opens above; (4) the floor must come after the ceiling and the first ceiling is kept until fill or scratch; (5) the initial stop is 8% below the fill or the floor line (1% under the last three-day floor found before the fill), whichever is closer (p.51 chart caption and the Chart A1 text: 'stopped out below support ONLY if it is less than 8% below the buy-in point'; the main text also says 7% three times: p.stop = 7 and p.floorstop = 0 give that reading); (6) after the fill ceilings and floors are taken from the fill day on, the add-on level follows the latest ceiling until the second buy and a floor stop only ever rises; (7) the volatility exit's 'a fraction below the most volatile bar' = 1% below that bar's low, average bar = high minus low over the previous 63 bars; (8) the profit exit uses the weighted average cost and the highest high since entry (stop at cost + 50% of (highest high - cost) once the high reaches cost x 1.25) and applies only once a three-day floor exists after the fill: the printed Amazon trade (held to $76) contradicts applying it from the first 25% day (p.profexit = 2 is the labelled alternative, 0 turns it off); (9) within a day the stop is tested before the buy orders and fills at its level or the open when gapped; (10) one position at a time per stock, a new setup needs a new all-time high with surge after the exit; (11) the screening pages (P/E, market cap, price over $15) need fundamentals and are not applied. Stocks only (US S&P 500 and NSE Nifty 50 baskets), India a declared adaptation.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Crisp Momentum Trading System: buy an all-time high on a volume surge above the first three-day ceiling +1%, 8%-or-floor stop, add once, floor-trailed exit", group: "Crisp · Momentum Share Trading System", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Only consider shares, at least 12 months on the market, hitting all time highs.\" (rule 2, p.25); \"AT LEAST a DOUBLING of the previous 6 monthly average volume for that share\" (p.14): no surge in volume, no buy",
            "F|\"A high point is now defined as a high which is not taken out for AT LEAST THREE days. A low point ... not taken out for AT LEAST THREE days.\" A floor is only looked for once a ceiling is in place (pp.33-39)",
            "E|\"You have to wait for a three day high. Now draw a line a fraction above this point ... a 1% higher basis ... When a three day low has been made draw a line 1% below. ... the price can fall below the line and the trade is scrapped\" (p.58); filled -> \"protective sell stop @ 7% below your fill price\"",
            "E|\"The three day high point now becomes the point at which you add to your position\"; \"I will only make two buys\", the second twice the first (pp.58-60)",
            "X|Reversal exit: the stop trails 1% below each new three-day floor (p.58, p.64); Volatility exit: a daily bar three times the average over the past three months, stop just below it (p.65); Profit exit: 'I ALWAYS protect 50% of my profits once I am 25% up' (p.65)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("crmts_momentum", "Crisp momentum trading system", "ceiling / floor with volume surge")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("stop", "Initial stop below the fill, % (printed: 8% below the purchase price or below the floor, whichever is closer, p.51; the text also says 7%)", 8., 3., 15., 1.), p("floorstop", "Initial stop at the floor line when that is closer than the % stop (1, printed p.51) or always the fixed % (0)", 1., 0., 1., 1.), p("surge", "Volume surge multiple of the 6-month average (printed 2)", 2., 1., 5., 0.5), p("volexit", "Volatility exit on (1) or off (0): the manual does not say how far below the volatile bar the stop goes (reading: 1% below its low)", 1., 0., 1., 1.), p("profexit", "Profit exit: 0 off, 1 from the first three-day floor on (default: the printed Amazon trade is not stopped out two days after entry, p.28-30), 2 as soon as the high is 25% above cost", 1., 0., 2., 1.)])
}

fn mean(v: &[f64], a: usize, b: usize) -> f64 { v[a..b].iter().sum::<f64>() / (b - a) as f64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (stop_pct, surge, volexit) = (g("stop", 8.) / 100., g("surge", 2.), g("volexit", 1.) >= 0.5);
    let profexit = g("profexit", 1.).round() as i32;
    let floorstop = g("floorstop", 1.) >= 0.5;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(f64::NAN)).collect();
    let rng: Vec<f64> = (0..c.len()).map(|i| h[i] - l[i]).collect();
    let mut out: Vec<Trade> = Vec::new();
    let mut t = 252usize.max(from);
    // stalk state: None = idle; Some((setup, ceiling idx, buy level, floor line))
    let mut stalk: Option<(usize, Option<usize>, f64, Option<f64>)> = None;
    while t < to {
        // ---- idle: new all-time high with a volume surge
        if stalk.is_none() {
            let ath = h[..t].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let av = mean(&vol, t - 126, t);
            if h[t] >= ath && av.is_finite() && vol[t] >= surge * av { stalk = Some((t, None, f64::NAN, None)); }
            t += 1; continue;
        }
        let (su, mut ce, mut lvl, mut fl) = stalk.unwrap();
        // ---- day t: the buy order (known at the close of t-1) is tested first
        if ce.is_some() && h[t] >= lvl {
            let e1 = o[t].max(lvl);
            // position opened on bar j at e1 (weight 1); the add-on buy (weight 2) comes at most once
            let j = t;
            let mut stop = e1 * (1.0 - stop_pct);
            if floorstop { if let Some(f) = fl { if f < e1 { stop = stop.max(f); } } }
            let (mut b2, mut e2): (Option<usize>, f64) = (None, f64::NAN);
            let mut cost = e1;
            let mut maxh = e1.max(h[j]);
            let (mut lastc, mut add_lvl): (Option<usize>, f64) = (None, f64::NAN);
            let mut floor_seen = false;
            let (mut xi, mut xp, mut why, mut closed) = (to, c[to], "open", false);
            let mut b = j;
            loop {
                // bar b: stop first, then the add-on buy
                if l[b] <= stop { xi = b; xp = o[b].min(stop); why = "Stop"; closed = true; break; }
                if b > j {
                    if b2.is_none() && add_lvl.is_finite() && h[b] >= add_lvl { e2 = o[b].max(add_lvl); b2 = Some(b); cost = (e1 + 2.0 * e2) / 3.0; }
                    maxh = maxh.max(h[b]);
                }
                if b >= to { break; }
                // close of bar b: volatility and profit exits, then ceilings and floors
                if volexit && b > j && rng[b] >= 3.0 * mean(&rng, b - 63, b) { stop = stop.max(l[b] * 0.99); }
                if (profexit == 2 || (profexit == 1 && floor_seen)) && maxh >= 1.25 * cost { stop = stop.max(cost + 0.5 * (maxh - cost)); }
                if b >= j + 3 {
                    let cc = b - 3;
                    if cc >= j && h[cc] >= h[cc + 1] && h[cc] >= h[cc + 2] && h[cc] >= h[cc + 3] { lastc = Some(cc); if b2.is_none() { add_lvl = h[cc] * 1.01; } }
                    if let Some(lc) = lastc { if cc > lc && l[cc] <= l[cc + 1] && l[cc] <= l[cc + 2] && l[cc] <= l[cc + 3] { floor_seen = true; stop = stop.max(l[cc] * 0.99); } }
                }
                b += 1;
            }
            let mut legs = vec![Leg { i: j, px: e1, w: if b2.is_some() { 1.0 / 3.0 } else { 1.0 } }];
            if let Some(k) = b2 { legs.push(Leg { i: k, px: e2, w: 2.0 / 3.0 }); }
            out.push(Trade { dir: 1.0, legs, exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: su, open: !closed, exits: vec![] });
            stalk = None;
            if !closed { break; }
            t = xi; continue;
        }
        // ---- close of day t: ceiling / floor search, scratch test
        if t >= su + 3 {
            let cc = t - 3;
            if ce.is_none() && cc >= su && h[cc] >= h[cc + 1] && h[cc] >= h[cc + 2] && h[cc] >= h[cc + 3] { ce = Some(cc); lvl = h[cc] * 1.01; }
            if let Some(c0) = ce { if fl.is_none() && cc > c0 && l[cc] <= l[cc + 1] && l[cc] <= l[cc + 2] && l[cc] <= l[cc + 3] { fl = Some(l[cc] * 0.99); } }
        }
        if let Some(f) = fl { if c[t] < f { stalk = None; t += 1; continue; } }
        stalk = Some((su, ce, lvl, fl));
        t += 1;
    }
    Some(out.into_iter().filter(|z| z.legs[0].i >= from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crmts_orders_are_sane() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for z in &t { assert!(z.exit_i >= z.legs[0].i); }
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
