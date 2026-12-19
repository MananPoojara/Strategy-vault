//! Walter Bressert, The Power of Oscillator/Cycle Combinations (1991), Ch.13 "3-10 Oscillator" (printed pp.13-1 to 13-12, pdf pp.189-200):
//! Two Step Sell and Small Bump Sell. Book id `brosc`. Lane K6, 19 Dec 2026 (audit-found rule D050837, lead 20:55). Short only: the book gives sell patterns only.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::lc3::bars;
use super::msws::sma;
use super::tselhs::Book;

pub const ID: &str = "brosc_tss_sbs";
const NOTE: &str = "[Declared readings, 4 card-specific unstated choices] (1) Oscillator turns: a high (low) is a daily oscillator value above (below) both neighbours; a high counts only above the Zero Line and the Crossover and after a valid low, a low only below the Crossover and after a valid high (p.189 'valid' rule, applied to every turn including the high in the Two Step Sell). The Setup is the second consecutive down day after such a high (pp.191-192: Two Step Sell = high A, low B below the Crossover, higher high C above A; Small Bump Sell = low A, high B, lower low C below A, then a lower high D). (2) Trigger (p.197): a sell stop below the previous week's low; if that low has already been taken out this week, below the low of the current week so far; the order is re-set each day and cancelled after 15 trading days (the printed 3-week cancel belongs to the optional 6-week rule). (3) Protective buy stop (p.197) just above the highest daily high from the oscillator low before the pattern's last high through the day before entry (the book says 'the highest price high before entry' without a start); gaps fill at the open. (4) The book gives no profit exit (the table measures the fall to the Primary Cycle low, 3-10 weeks after entry, a hindsight figure): the card covers at the close of the 50th trading day after entry if the stop has not been hit. The optional 8-, 6- and 14-week rules need Primary Cycle lows and are not coded. 3-10 oscillator = 3-day minus 10-day simple average of closes, Crossover = 16-term simple average of the oscillator (p.189). The book's market is gold futures 1988-89; the table prints 18 completed entries between 364 and 453.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "3-10 oscillator Two Step Sell / Small Bump Sell, sell stop below the prior week's low, protective stop above the highest high", group: "Ch.13 3-10 oscillator", session: 0, dir: "Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "brosc", claim: None, notes: NOTE, rules: &[
            "F|3-10 oscillator = 3-day average minus 10-day average; Crossover = its 16-term average. Two Step Sell or Small Bump Sell Setup completed by a 2-day oscillator downturn (pp.191-192)",
            "E|\"The Trigger for market entry is a drop below the previous week's low, or the low of the current week\" (pp.191, 197): short on that sell stop",
            "X|\"A protective buy stop should be placed just above the high of the highest price high before entry\" (p.197); the card also covers at the close 50 trading days after entry (the table's 3-10 weeks to the cycle low)"] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("brosc", "Bressert 3-10 oscillator sell patterns", "Two Step Sell, Small Bump Sell")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == ID).then(|| vec![ParamDef { key: "hold", label: "Cover after (trading days)", def: 50., min: 10., max: 120., step: 5. }]) }

/// (setup day, index of the oscillator low before the pattern's last high) for each completed Two Step Sell or Small Bump Sell.
fn setups(osc: &[f64], cx: &[f64]) -> Vec<(usize, usize)> {
    let mut v: Vec<(bool, usize)> = vec![];
    let mut out = vec![];
    for i in 3..osc.len() {
        if !cx[i - 3].is_finite() { continue; }
        let (j, nx) = (i - 2, i - 1);
        if osc[j] > osc[j - 1] && osc[j] > osc[nx] {
            if osc[j] > cx[j] && osc[j] > 0. && v.last().map_or(true, |t| !t.0) { v.push((true, j)); } else { continue; }
        } else if osc[j] < osc[j - 1] && osc[j] < osc[nx] {
            if osc[j] < cx[j] && v.last().map_or(true, |t| t.0) { v.push((false, j)); }
            continue;
        } else { continue; }
        if !(osc[i] < osc[nx]) { continue; }
        let n = v.len();
        if n >= 3 && !v[n - 2].0 && v[n - 3].0 && osc[j] > osc[v[n - 3].1] { out.push((i, v[n - 2].1)); }
        else if n >= 4 && !v[n - 2].0 && v[n - 3].0 && !v[n - 4].0 && osc[v[n - 2].1] < osc[v[n - 4].1] && osc[j] < osc[v[n - 3].1] { out.push((i, v[n - 2].1)); }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let hold = p.get("hold").copied().unwrap_or(50.).max(1.) as usize;
    let (s3, s10) = (sma(&x.c, 3), sma(&x.c, 10));
    let osc: Vec<f64> = (0..x.c.len()).map(|i| s3[i] - s10[i]).collect();
    let cx = sma(&osc, 16);
    let sets = setups(&osc, &cx);
    let wk = bars(x, to, true);
    let mut wi = vec![0usize; to + 1];
    for (k, b) in wk.iter().enumerate() { for d in b.0..=b.1 { wi[d] = k; } }
    let mut pos = Book::new();
    let (mut stop, mut ent) = (f64::NAN, 0usize);
    let mut pend: Option<(usize, usize)> = None; // (setup day, pre idx)
    let mut si = 0;
    for i in from..=to {
        if pos.side() < 0. {
            if x.h[i] >= stop { pos.exit(i, x.o[i].max(stop), "stop"); }
            else if i >= ent + hold { pos.exit(i, x.c[i], "time"); }
        } else if let Some((sd, pre)) = pend {
            let w = wi[i];
            if w > 0 && i > sd {
                let pw = wk[w - 1].4;
                let cur = (wk[w].0..i).map(|d| x.l[d]).fold(f64::INFINITY, f64::min);
                let lvl = if cur < pw { cur } else { pw };
                if x.l[i] < lvl {
                    pos.enter(-1., i, x.o[i].min(lvl), "stop");
                    stop = (pre..i).map(|d| x.h[d]).fold(f64::NEG_INFINITY, f64::max); ent = i; pend = None;
                    if x.h[i] >= stop { pos.exit(i, stop, "stop"); }
                } else if i > sd + 15 { pend = None; }
            }
        }
        while si < sets.len() && sets[si].0 <= i { if sets[si].0 == i && i >= from && pos.side() == 0. { pend = Some(sets[si]); } si += 1; }
    }
    Some(pos.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_step_sell_setup_after_second_down_day() {
        // A high 3 (above crossover 1, zero), B low -2 (below), C high 5 > A, then two down days; the Setup day is the second one.
        let osc = [0., 0., 0., 0., 1., 2., 3., 2., 0., -2., -1., 2., 4., 5., 4., 3.];
        let cx: Vec<f64> = osc.iter().map(|_| 1.).collect();
        // start with a valid low first so the sequence alternates: -2 at 9 is low, 5 at 13 is high, A=3 at 6 is high
        let s = setups(&osc, &cx);
        assert_eq!(s, vec![(15, 9)]);
    }
}

// Instrument admission: Bressert, 3-10 oscillator, 2026-12-19 (lane K6).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "brosc" && def.id == ID,
    label: "Walter Bressert's 3-10 oscillator Two Step Sell and Small Bump Sell, shown on 1988-89 gold with a table of entries and falls to the cycle low (no profit exit). Runs on the Norgate gold continuous contract and is a declared application elsewhere.",
    basis: "The Power of Oscillator/Cycle Combinations, Ch.13 pp.13-1 to 13-12 (pdf pp.189-200)",
};
