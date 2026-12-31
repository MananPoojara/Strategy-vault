//! Perry Kaufman, 'Alpha Trading' (Wiley 2011), Chapter 3: the stochastic-difference STOCK pairs, airlines (pdf pp.49-66) and home
//! builders (pdf pp.75-88). Book id `kfat`; the futures pairs of Chapter 4 are books::kaaep, whose stochastic and ATR are used here.
//! Lane K4 (31 Dec 2026, R4 #1310). Runs on the two-leg spread account (crate::spread) on the SPY calendar.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::books::kaaep::{atr, stochastic};
use crate::spread::{self, Leg};

pub const PAIR: &str = "kfat_stoch_pairs";
/// (leg 1, its basket, leg 2, its basket). Leg 1 has the fixed share count. 0-2 airlines (AMR is not held), 3-12 home builders.
pub const PAIRS: &[(&str, &str, &str, &str)] = &[
    ("LCC-201312", "us_russell2000_past", "CAL-201009", "us_russell2000_past"),
    ("LCC-201312", "us_russell2000_past", "LUV", "us_sp500"),
    ("CAL-201009", "us_russell2000_past", "LUV", "us_sp500"),
    ("LEN", "us_sp500", "PHM", "us_sp500"), ("LEN", "us_sp500", "KBH", "us_sp500_past"),
    ("LEN", "us_sp500", "TOL", "us_russell2000_past"), ("LEN", "us_sp500", "HOV", "us_russell2000_past"),
    ("PHM", "us_sp500", "KBH", "us_sp500_past"), ("PHM", "us_sp500", "TOL", "us_russell2000_past"),
    ("PHM", "us_sp500", "HOV", "us_russell2000_past"), ("KBH", "us_sp500_past", "TOL", "us_russell2000_past"),
    ("KBH", "us_sp500_past", "HOV", "us_russell2000_past"), ("TOL", "us_russell2000_past", "HOV", "us_russell2000_past"),
];
const AIRLINES: usize = 3;
pub fn is_pair(id: &str) -> bool { id == PAIR }
pub fn pair_index(p: &Params) -> usize { num(p, "pair", 0.).round().clamp(0., (PAIRS.len() - 1) as f64) as usize }
pub fn key(sym: &str, field: &str) -> String { format!("PAIR.{sym}.{field}") }
/// The stocks' daily high, low and close from the basket files, attached to the SPY calendar (exact date).
pub fn pair_series(cat: &crate::baskets::Catalogue) -> Vec<((String, String), std::collections::BTreeMap<String, f64>)> {
    let mut out = Vec::new();
    let mut done = std::collections::BTreeSet::new();
    for &(a, ba, b, bb) in PAIRS {
        for (sym, basket) in [(a, ba), (b, bb)] {
            let q = format!("basket:{basket}:{sym}");
            if !done.insert(sym) || !cat.contains(&q) { continue; }
            match cat.ranking_rows(&q) {
                Ok(rows) => for (field, f) in [("High", (|r: &crate::Row| r.high) as fn(&crate::Row) -> f64), ("Low", |r| r.low), ("Close", |r| r.close)] {
                    out.push((("SPY".to_string(), key(sym, field)), rows.iter().map(|r| (r.date.clone(), f(r))).collect()));
                },
                Err(e) => eprintln!("warning: kfat stock {q} not loaded: {e}"),
            }
        }
    }
    out
}

const NOTE: &str = "[3 card-specific unstated choices (R4 #339); unverified] (1) the true range is the standard largest of high minus low, high minus the previous close and the previous close minus low (the printed sentence says 'the high minus the previous low', pdf p.56, which is not a true range); (2) the second leg's shares, 100 x ATR of leg 1 / ATR of leg 2, are rounded to whole shares and never fewer than 1; (3) the ATR is the average of the last n true ranges ending on the signal day, n = the stochastic period (pdf p.56). Signal and fill are the same day's close, as in the book's trade list (Table 3.3, pdf p.55). The book's airline pairs that use American Airlines (AMR) are left out: no AMR file is held, so three of its six pairs run. Its low-volatility filter is tested but not adopted and is not coded. Target-volatility scaling of the portfolio is not coded (each pair is its own account).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: PAIR, name: "Stock pair, difference of two stochastics (airlines, home builders)", group: "Kaufman · Alpha Trading", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: crate::books::kaaep::BOOK,
        rules: &[
            "E|raw stochastic of each stock over n days; difference = stock 1 minus stock 2: sell stock 1 and buy stock 2 above the threshold, the reverse below minus the threshold (pdf p.54); airlines n = 7, threshold 50 (Table 3.8, pdf p.64; 60 in Table 3.9); home builders n = 4, threshold 40 (pdf p.85, Table 3.16)",
            "X|\"Exits will initially be at retracements to zero\" (pdf p.54); both legs on the same close",
            "E|size: stock 1 is 100 shares, stock 2 is sized so both legs carry the same average true range in dollars (pdf p.56)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == PAIR).then_some(("kfatsp", "Kaufman stock pairs, stochastic difference", "airlines 7 / 50, builders 4 / 40")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != PAIR { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("pair", "Pair (0 LCC/CAL, 1 LCC/LUV, 2 CAL/LUV, 3-12 home builders: LEN-PHM, LEN-KBH, LEN-TOL, LEN-HOV, PHM-KBH, PHM-TOL, PHM-HOV, KBH-TOL, KBH-HOV, TOL-HOV)", 0., 0., 12., 1.),
        p("n", "Stochastic and ATR period, days (0 = the book's: 7 airlines, 4 builders)", 0., 0., 60., 1.),
        p("th", "Entry threshold (0 = the book's: 50 airlines, 40 builders)", 0., 0., 95., 5.),
        p("ex", "Exit threshold (book 0)", 0., 0., 50., 5.),
        p("q", "Shares of stock 1 (book 100)", 100., 1., 10000., 1.)])
}
pub const POLICY_TEXT: &str = "Kaufman, Alpha Trading (2011), Chapter 3: the stochastic-difference stock pairs (airlines, home builders) on the two-leg spread engine (books::kfatsp): two actual US stocks read from the vault basket files on the SPY calendar (SPY is the calendar and the benchmark, never a stand-in). American Airlines is not held. UNVERIFIED.";

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == PAIR).then(|| trade(x, from, to, p)) }

fn trade(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the stock pairs hold two actual stocks and run only on the SPY calendar".into());
    }
    let ix = pair_index(p);
    let (a, _, b, _) = PAIRS[ix];
    let get = |s: &str, f: &str| x.series(&key(s, f)).ok_or_else(|| format!("needs_data: the {s} stock prices are not loaded in this engine (pair {a}/{b}); no price is filled in"));
    let (h1, l1, c1, h2, l2, c2) = (get(a, "High")?, get(a, "Low")?, get(a, "Close")?, get(b, "High")?, get(b, "Low")?, get(b, "Close")?);
    let (bn, bth) = if ix < AIRLINES { (7., 50.) } else { (4., 40.) };
    let pick = |k: &str, d: f64| Some(num(p, k, 0.)).filter(|v| *v > 0.).unwrap_or(d);
    let (n, th, ex, q1) = (pick("n", bn).round().max(2.) as usize, pick("th", bth), num(p, "ex", 0.), num(p, "q", 100.).round().max(1.));
    let j = spread::joint(&[h1, l1, c1, h2, l2, c2]);
    let col = |v: &[f64]| j.iter().map(|&i| v[i]).collect::<Vec<f64>>();
    let (jh1, jl1, jc1, jh2, jl2, jc2) = (col(h1), col(l1), col(c1), col(h2), col(l2), col(c2));
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64, f64)> = None; // (joint index of entry, dir, stochastic difference, shares of stock 2)
    let mk = |e: usize, xi: usize, dir: f64, d0: f64, q2: f64, why: String, open: bool| {
        let legs = [Leg { qty: q1, px: c1, base: c1, mult: 1. }, Leg { qty: -q2, px: c2, base: c2, mult: 1. }];
        let side = if dir > 0. { format!("long the spread: buy {q1} {a}, sell {q2} {b}") } else { format!("short the spread: sell {q1} {a}, buy {q2} {b}") };
        let reason = format!("{side} at the {} close (stochastic difference {a} - {b} = {d0:.2}, {n}-day); {why}", x.r[e].date);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[e].date))
    };
    for (k, &i) in j.iter().enumerate() {
        if i > to { break; }
        let Some(d) = stochastic(&jh1, &jl1, &jc1, k, n).zip(stochastic(&jh2, &jl2, &jc2, k, n)).map(|(s1, s2)| s1 - s2) else { continue };
        if let Some((ke, dir, d0, q2)) = pos {
            if if dir < 0. { d <= ex } else { d >= -ex } {
                out.push(mk(j[ke], i, dir, d0, q2, format!("exit: the difference returned to {d:.2} at the {} close", x.r[i].date), false)?);
                pos = None;
            }
            continue;
        }
        if i < from { continue; }
        let dir = if d > th { -1. } else if d < -th { 1. } else { continue };
        let Some((ta, tb)) = atr(&jh1, &jl1, &jc1, k, n).zip(atr(&jh2, &jl2, &jc2, k, n)) else { continue };
        if !(ta > 0. && tb > 0.) { continue; }
        pos = Some((k, dir, d, (q1 * ta / tb).round().max(1.)));
    }
    if let Some((ke, dir, d0, q2)) = pos {
        let xi = j[..j.partition_point(|&i| i <= to)].last().copied().unwrap_or(j[ke]);
        out.push(mk(j[ke], xi, dir, d0, q2, "still open at the last bar (marked at its close)".into(), true)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn sells_the_stronger_stock_sizes_by_atr_and_exits_at_zero() {
        let r: Vec<Row> = (0..12).map(|i| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: 100., high: 100., low: 100., close: 100., volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        // stock 1 rallies on bar 8 while stock 2 falls; both ranges are 2 and 4; bar 9 brings them back level
        for (s, rng, move8) in [("LEN", 1., 1.), ("PHM", 2., -1.)] {
            let c: Vec<f64> = (0..12).map(|i| if i == 8 { 50. + move8 * rng } else { 50. }).collect();
            x.extra.insert(key(s, "High"), c.iter().map(|v| v + rng).collect());
            x.extra.insert(key(s, "Low"), c.iter().map(|v| v - rng).collect());
            x.extra.insert(key(s, "Close"), c);
        }
        let prm = Params::from([("pair".to_string(), 3.)]);
        let pos = trade(&x, 0, 11, &prm).unwrap();
        assert_eq!((pos.len(), pos[0].entry_i, pos[0].dir, pos[0].exit_i, pos[0].open), (1, 8, -1., 9, false));
        // ATR 4 days ending bar 8: stock 1 (2,2,2,2 -> the bar-8 range from the previous close is 2) and stock 2 twice that: 50 shares
        assert!(pos[0].reason.contains("sell 100 LEN, buy 50 PHM"), "{}", pos[0].reason);
    }
}
