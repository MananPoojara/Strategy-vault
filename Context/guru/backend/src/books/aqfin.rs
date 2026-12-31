//! W. Härdle, T. Kleinow, G. Stahl, "Applied Quantitative Finance" (Springer 2002; catalogue row D050741; book id `aqfin`), chapter 14 "Long Memory Effects Trading Strategy"
//! (printed pp.340-342): the voting / non-voting share pairs rule. X_t = log(voting price) - log(non-voting price). "If the current difference is more negative than the minimum over
//! the last M trading days, we proceed from the assumption that a reverse is to come ... thereby triggering a long voting and short non-voting position. A difference greater than the
//! M day maximum releases the opposite position." M = 50, 100 or 150, stop and reverse on the opposite signal, cash neutral. The book tests German pairs (WMF, Dyckerhoff, KSB, RWE,
//! 1973-2000), which the vault does not hold: the card runs on US dual-class pairs held in the vault basket files, a declared data adaptation (R4 #340). Lane K5 (17 Dec 2026, lead audit
//! result 04:26). Runs on the two-leg spread account (crate::spread) on the SPY calendar. Reference authors/conv-1214/k5/aqfin/aqfin_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::spread::{self, Leg};

pub const BOOK: &str = "aqfin";
pub const PAIR: &str = "aqfin_voting_pair";
/// (voting class, non-voting class, basket): the class with the vote first. Listed shares the vault holds from the basket files.
pub const PAIRS: &[(&str, &str, &str)] = &[("GEF.B", "GEF", "us_russell2000"), ("DISCA", "DISCK", "us_sp500"), ("LBTYA", "LBTYK", "us_nasdaq100"), ("UAA", "UA", "us_sp500"), ("NWS", "NWSA", "us_sp500"), ("GOOGL", "GOOG", "us_sp500")];

const NOTE: &str = "[Declared data adaptation (R4 #340) + 4 counted unstated choices (R4 #339); unverified] Printed (ch.14, pp.340-342): X_t = log of the voting share price minus log of the non-voting share price; if X_t is below the minimum of the preceding M trading days go long one voting share and short non-voting shares (cash neutral), if it is above the M-day maximum take the inverse position; stop and reverse on the opposite signal; M = 50, 100, 150. The book's German pairs (WMF, Dyckerhoff, KSB, RWE) are not held: this runs on US share classes of one company read from the vault basket files on the SPY calendar (voting class first: Greif B / A, Discovery A / C, Liberty Global A / C, Under Armour A / C, News Corp B / A, Alphabet A / C; the vote of each class is not in any vault file; it is from the companies' public share-class terms: Greif Class B votes and Class A does not, Discovery Series A votes and C does not, Liberty Global Class A votes and Class C does not, Under Armour Class A votes and Class C does not, News Corp Class B votes and Class A does not, Alphabet Class A votes and Class C does not). Unstated choices: (1) M = 100 of the printed 50, 100, 150 (param m); (2) cash neutral = equal dollars in each leg at the entry close, one position at a time; (3) signals and fills at the close of the signal day (exact-date join with SPY, no price carried forward); (4) the first position opens at the first signal after M joint observations; a position open at the window end is marked at its close. Transaction costs of the book (0.5 / 1 percent per share) are not coded: the engine's own cost setting applies (the run's cost parameter, 0 unless the user sets it). The pair is chosen with param pair (0 Greif, 1 Discovery, 2 Liberty Global, 3 Under Armour, 4 News Corp, 5 Alphabet). Where only one class was split or received a distribution (the held event table of R4 #755), its earlier prices are scaled by the event's factor, so the date is not read as a price move.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: PAIR, name: "Voting / non-voting share pair: long voting and short non-voting when the log difference breaks its M-day minimum, the inverse at the maximum, stop and reverse", group: "Long memory effects trading strategy", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|X_t = log S(voting) - log S(non-voting); \"If the current difference is more negative than the minimum over the last M trading days, we proceed from the assumption that a reverse is to come\" (p.341); M = 50, 100, 150",
            "E|a difference below the M-day minimum triggers \"a long voting and short non-voting position\"; a difference \"greater than the M day maximum releases the opposite position\" (p.341), cash neutral",
            "X|stop and reverse: each position is held until the opposite signal (p.341)",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == PAIR).then_some(("aqfin", "Voting / non-voting pairs", "M-day min / max of the log price difference")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != PAIR { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("m", "M, trading days of the minimum / maximum (printed 50, 100, 150)", 100., 10., 250., 10.), p("pair", "Share-class pair (0 Greif, 1 Discovery, 2 Liberty Global, 3 Under Armour, 4 News Corp, 5 Alphabet)", 0., 0., 5., 1.)])
}
pub fn is_pair(id: &str) -> bool { id == PAIR }
pub fn pair_key(sym: &str) -> String { format!("PAIR.{sym}.Close") }
/// The pairs' daily closes from the vault basket files, attached to the SPY calendar (exact date; NaN where the stock has no bar).
pub fn pair_series(cat: &crate::baskets::Catalogue) -> Vec<((String, String), std::collections::BTreeMap<String, f64>)> {
    let mut out = Vec::new();
    for (v, n, basket) in PAIRS {
        for sym in [*v, *n] {
            let key = format!("basket:{basket}:{sym}");
            if !cat.contains(&key) { continue; }
            match cat.adjusted_rows(&key) { // R4 #785: a split or distribution of one class only is not a price move
                Ok(rows) => out.push((("SPY".to_string(), pair_key(sym)), rows.into_iter().map(|r| (r.date, r.close)).collect())),
                Err(e) => eprintln!("warning: aqfin stock {key} not loaded: {e}"),
            }
        }
    }
    out
}

fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == PAIR).then(|| pair(x, from, to, p)) }

fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the voting / non-voting pairs rule holds two actual stocks and runs only on the SPY calendar (the index ETF is the calendar and the benchmark, the trades are the two share classes)".into());
    }
    let (v, n, _) = PAIRS[(num(p, "pair", 0.).round().clamp(0., (PAIRS.len() - 1) as f64)) as usize];
    let miss = |s: &str| format!("needs_data: the {s} stock prices are not loaded in this engine (pair {v}/{n}); no price is filled in");
    let (pv, pn) = (x.series(&pair_key(v)).ok_or_else(|| miss(v))?, x.series(&pair_key(n)).ok_or_else(|| miss(n))?);
    let m = num(p, "m", 100.).round().max(2.) as usize;
    let j = spread::joint(&[pv, pn, &x.c]);
    let xs: Vec<f64> = j.iter().map(|&i| pv[i].ln() - pn[i].ln()).collect();
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64)> = None; // (joint index of the entry, dir)
    let mk = |ke: usize, kx: usize, dir: f64, why: String, open: bool| {
        let (e, xi) = (j[ke], j[kx]);
        let legs = [Leg { qty: 100. / pv[e], px: pv, base: pv, mult: 1. }, Leg { qty: -100. / pn[e], px: pn, base: pn, mult: 1. }];
        let side = if dir > 0. { format!("long {v} {:.2}, short {n} {:.2}", pv[e], pn[e]) } else { format!("short {v} {:.2}, long {n} {:.2}", pv[e], pn[e]) };
        let reason = format!("{side} at the {} close (log difference {:.4}); {why}", x.r[e].date, xs[ke]);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive exposure on {}", x.r[e].date))
    };
    for k in m..j.len() {
        let i = j[k];
        if i > to { break; }
        let win = &xs[k - m..k];
        let (lo, hi) = (win.iter().cloned().fold(f64::INFINITY, f64::min), win.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        let sig = if xs[k] < lo { 1. } else if xs[k] > hi { -1. } else { continue };
        match pos {
            Some((ke, dir)) if dir == sig => { let _ = ke; }
            Some((ke, dir)) => {
                out.push(mk(ke, k, dir, format!("reversed at the {} close, the log difference {:.4} broke its {m}-day {}", x.r[i].date, xs[k], if sig > 0. { "minimum" } else { "maximum" }), false)?);
                pos = Some((k, sig));
            }
            None if i >= from => pos = Some((k, sig)),
            None => {}
        }
    }
    if let Some((ke, dir)) = pos {
        let kx = j.partition_point(|&i| i <= to).saturating_sub(1).max(ke);
        out.push(mk(ke, kx, dir, "still open at the last bar (marked at its close)".into(), true)?);
    }
    Ok(out)
}

pub const POLICY_TEXT: &str = "Härdle, Kleinow and Stahl, Applied Quantitative Finance, ch.14 pp.340-342: the voting / non-voting share pairs rule on the two-leg spread engine (books::aqfin, lane K5): two actual US share classes read from the vault basket files on the SPY calendar (SPY is the calendar and the benchmark, never a stand-in). The book's German pairs (1973-2000) are not held, so this is a declared data adaptation (R4 #340); UNVERIFIED.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(t: &str, c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &v)| Row { ticker: t.into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v, high: v, low: v, close: v, volume: None }).collect()
    }
    #[test]
    fn breaks_of_the_min_and_max_reverse_the_position() {
        let n = 90;
        let pv: Vec<f64> = (0..n).map(|i| 20. + 0.1 * (i % 3) as f64).collect();
        let mut pn: Vec<f64> = (0..n).map(|i| 10. + 0.05 * (i % 2) as f64).collect();
        pn[40] = 14.; // non-voting jumps: X falls under the minimum -> long voting, short non-voting
        pn[60] = 7.;  // non-voting falls: X rises over the maximum -> reverse
        let r = rows("SPY", &vec![100.; n]);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(pair_key("GEF.B"), pv.clone());
        x.extra.insert(pair_key("GEF"), pn.clone());
        let mut prm = Params::new(); prm.insert("m".into(), 30.);
        let pos = pair(&x, 0, n - 1, &prm).unwrap();
        assert_eq!((pos[0].entry_i, pos[0].dir, pos[0].exit_i), (40, 1., 60));
        assert_eq!((pos[1].entry_i, pos[1].dir), (60, -1.));
        assert!(pos[1].open);
        let q = rows("QQQ", &vec![100.; n]);
        assert!(pair(&Ctx::new(&q, &q, &[]), 0, n - 1, &prm).err().unwrap().starts_with("not_testable"));
        let mut y = Ctx::new(&r, &r, &[]);
        y.extra.insert(pair_key("GEF.B"), pv);
        assert!(pair(&y, 0, n - 1, &prm).err().unwrap().starts_with("needs_data"));
    }
}
