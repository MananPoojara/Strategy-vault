//! Oliver L. Velez with Paul Lange / Lange, "Strategies for Profiting on Every Trade" (Pristine; catalogue row D038123). Book id `vlpbs`. The daily Pristine Buy Set-up (PBS), Ch.1 and Ch.3 and Appendix A (printed pp.22-25, 73-78, 91, 217-222):
//! an uptrend (higher highs and lows, rising 20- and 40-period simple moving averages, the 20 above the 40 in a Stage 2 uptrend), 3 to 5 lower highs (days down), "buy over yesterday's high", "the stop would be under yesterday's
//! low", the target the attack on the recent high in a Stage 2 uptrend, otherwise a 40 percent retracement of the recent high to the pullback; a gap of 50 cents (p.78) or 5/8 (p.91) above the entry cancels it; the trade is taken only when the planned profit is at least the planned loss (p.73, R4 #957). The Pristine Sell Set-up is the stated mirror (p.217). Lane K3 (16 Dec 2026).
use crate::connors::{dm_gt, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "vlpbs";
const ID: &str = "vlpbs_buy_setup";

const NOTE: &str = "[4 counted unstated choices (#339/#400)] Printed: an uptrend of higher highs and higher lows with rising 20- and 40-period simple moving averages of the close; 3 to 5 days down (3 to 5 lower highs); buy over yesterday's high; the stop under yesterday's low; the target is the attack on the recent high when the stock is in a Stage 2 uptrend (the 20 above the 40, both rising), otherwise a 40 percent retracement from the recent high to the pullback; a gap of 50 cents (p.78, \"average priced stocks\") or 5/8 (p.91) or more above the entry invalidates it; \"at least a one-to-one ratio\" of potential profit to potential loss (p.73; p.74 calls 0.75 \"not a good idea\" for this set-up), measured on the planned entry, stop and target (parameter min_ratio, 0 = no test; a ratio of 1 within 1e-9 of the price meets it); the swing horizon is 2 to 5 days. Chosen: (1) 'higher highs and lows with rising averages' = both averages above their value 5 bars earlier (the 20 and 40 averages carry the higher-highs-and-lows trend); (2) the 'recent high' = the highest high of the 20 bars up to the set-up day, and the pullback low = the lowest low of the lower-high run; (3) a time exit at the close of the 5th day when neither stop nor target was hit (the book gives a 2 to 5 day horizon but no time stop); (4) entry is a buy stop one tick (0.01) over the set-up day's high on the next day only (the set-up expires after one day), filled at the level or the open when it gapped over it, cancelled when the open is 0.625 or more above it; the stop is one tick under the set-up day's low and is checked from the entry day, stop before target. The book names Stage 2 (p.74, pp.219-220) and does not define it; it is read from the same averages (p.24: \"for the best trends, look for the 20 to be above the 40\"), so a trade with the 20 below the 40 uses the 40 percent retracement target. Individual stocks only (the book trades stocks over $4 with more than 1 million shares a day; the vault's stock files carry the price, the volume screen is not applied: declared, R4 #340); no costs, one position at a time. On about 14 % of the trades over all US stocks (8.7 % on AAPL) the daily bar does not show whether the stop was hit before or after the entry; our limit is 5 %. These trades are counted as stopped out, the cautious choice, so treat the result as uncertain.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pristine Buy Set-up (daily): 3-5 lower highs in an uptrend, buy over yesterday's high, stop under yesterday's low, target the recent high", group: "Pristine set-ups", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Uptrend: \"stocks that have higher highs and higher lows, and have rising 20- and 40-period moving averages\"; the set-up: \"stocks that have 3-5 days down (3-5 lower highs)\" (p.24); Stage 2 is named, not defined (p.74, pp.219-220): ours = the 20 rising, the 40 rising, the 20 above the 40",
            "E|\"Following the rules of the strategy, you would seek to buy over yesterday's high\" (p.74); an open 0.625 or more above the entry cancels it (\"5/8 or over\", p.91; p.78 says 50 cents)",
            "X|\"The stop would be under yesterday's low\"; the target is the attack on the previous high in a Stage 2 uptrend, otherwise \"a 40 percent retracement from the recent high to the current pull back area\" (p.74)",
            "F|Averages equal within 1e-9 of the price are equal: a flat average is not rising and an equal 20 is not above the 40",
            "F|Taken only when the planned profit (target less entry) is at least the planned loss (entry less stop): \"at least a one-to-one ratio or, preferably, a two-to-one\" (p.73)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("vlpbs", "Velez Pristine Buy Set-up", "3-5 lower highs in an uptrend, buy over yesterday's high")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("gap", "Gap above the entry that cancels the entry, dollars (book 0.50 to 0.625)", 0.625, 0.25, 1.0, 0.125), p("hold", "Time exit, days (book swing horizon 2 to 5)", 5., 2., 10., 1.), p("min_ratio", "Least planned profit / planned loss (printed 1, preferably 2); 0 = no test", 1., 0., 3., 0.5)])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> { let mut o = vec![f64::NAN; v.len()]; let mut s = 0.; for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } } o }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (gap, hold) = (g("gap", 0.625), g("hold", 5.).round().max(1.) as usize);
    let ratio = g("min_ratio", 1.);
    let n = to + 1;
    let (m20, m40) = (sma(&x.c[..n], 20), sma(&x.c[..n], 40));
    let mut out = Vec::new();
    let mut free = from;
    for s in from.max(46)..to {
        if s < free { continue; }
        // trend: both averages above their value five bars earlier
        // averages equal within 1e-9 of the price are equal, not rising or above (#924 (b))
        if !(dm_gt(m20[s], m20[s - 5], x.c[s]) && dm_gt(m40[s], m40[s - 5], x.c[s])) { continue; }
        // the run of lower highs ending on the set-up day: 3 to 5
        let mut k = 0;
        while s >= k + 1 && x.h[s - k] < x.h[s - k - 1] { k += 1; }
        if !(3..=5).contains(&k) { continue; }
        let stage2 = dm_gt(m20[s], m40[s], x.c[s]);
        let recent = x.h[s + 1 - 20..=s].iter().cloned().fold(f64::MIN, f64::max);
        let pull = x.l[s + 1 - k..=s].iter().cloned().fold(f64::MAX, f64::min);
        let entry = x.h[s] + 0.01;
        let stop = x.l[s] - 0.01;
        let target = if stage2 { recent } else { pull + 0.4 * (recent - pull) };
        let ei = s + 1;
        if ei > to || x.h[ei] < entry || x.o[ei] >= entry + gap { continue; }
        if target <= entry || stop >= entry { continue; }
        if ratio > 0. && target - entry < ratio * (entry - stop) - 1e-9 * entry { continue; }
        let ep = x.o[ei].max(entry);
        let mut done: Option<(usize, f64, &str)> = None;
        for j in ei..=to.min(ei + hold - 1) {
            if x.l[j] <= stop && !(j > ei && x.o[j] >= target) { done = Some((j, if j == ei { stop } else { x.o[j].min(stop) }, "stop")); break; }
            if x.h[j] >= target { done = Some((j, if j == ei { target.max(ep) } else { x.o[j].max(target) }, "target")); break; }
        }
        let last = to.min(ei + hold - 1);
        match done {
            Some((j, xp, w)) => { out.push(day_trade(1., ei, ep, j, xp, w, "stop", false)); free = j + 1; }
            None => { let open = ei + hold - 1 > to; out.push(day_trade(1., ei, ep, last, x.c[last], if open { "open" } else { "time exit" }, "stop", open)); free = last + 1; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vlpbs_runs_long_only() {
        let rows = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.dir == 1.));
        let all = run(ID, &x, 0, rows.len() - 1, &Params::from([("min_ratio".to_string(), 0.)])).unwrap();
        let two = run(ID, &x, 0, rows.len() - 1, &Params::from([("min_ratio".to_string(), 2.)])).unwrap();
        assert!(two.len() <= t.len() && t.len() <= all.len());
    }
}
