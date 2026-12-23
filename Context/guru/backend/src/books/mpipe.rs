//! Martin J. Pring, "Investment Psychology Explained" (Wiley 1993; D012711), Table 6-2 (pp.52-53, "Rules for Buying and Selling the Pound Sterling", first printed in Technical Analysis Explained): "Rule 1 Go long when the pound is above its 10-week moving average and 13-week rate of change is above 0 and 6-week rate of change is above 0. Rule 2 Go short when all conditions in Rule 1 are reversed, i.e., price below 10-week moving average and both [rates of change below 0]".
//! Book id `mpipe`. Lane K1 (22 Dec 2026). One card on the Norgate continuous British Pound (futures.rs CARDS_K1PR). The book's 10 percent margin / reinvestment growth figure is not reproduced (the Norgate series starts 20 Mar 1979, the figure is for 1974-80).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "mpipe";
pub const POUND: &str = "mpipe_pound_system";
pub fn reviewed(id: &str) -> bool { id == POUND }

const NOTE: &str = "[Printed system, no printed trade list; unverified] Pring Table 6-2 (p.52): long when the weekly close is above its 10-week average and both the 13-week and 6-week rates of change are above 0; short when all three are reversed. 4 unstated choices (R4 #339): (1) a week is Monday-Friday and its close is the last daily close of that week; (2) the state is read at the last trading day's close of a week and the position changes at the next day's open (no look-ahead); (3) while the three conditions disagree neither rule applies and the position stays as it was; (4) flat until the first week with all three conditions in one direction. The rate of change is the percent change of the weekly close (its sign does not depend on the ratio-or-difference form). Not reproduced: the printed 10 percent margin growth of $10,000 to over $1,000,000 by 1980 (the Norgate pound starts 20 Mar 1979).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: POUND, name: "Pring: pound sterling 10-week average with 13- and 6-week rate of change (British Pound)", group: "Pring Investment Psychology Explained · British Pound", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"Go long when the pound is above its 10-week moving average and 13-week rate of change is above 0 and 6-week rate of change is above 0\" (Table 6-2, Rule 1, p.52)",
            "X|\"Go short when all conditions in Rule 1 are reversed, i.e., price below 10-week moving average and both [rates of change below 0]\" (Rule 2): the short closes and reverses the long, so the system is always in once the first signal has come"], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("mpipe", "Pring Investment Psychology Explained · British Pound", "moving average and rate of change")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "ma", label: "Moving average, weeks (printed 10)", def: 10., min: 3., max: 52., step: 1. },
        ParamDef { key: "roc1", label: "Long rate of change, weeks (printed 13)", def: 13., min: 2., max: 52., step: 1. },
        ParamDef { key: "roc2", label: "Short rate of change, weeks (printed 6)", def: 6., min: 2., max: 52., step: 1. }])
}

/// Weekly closes of the daily bars: (index of the last daily bar of each Monday-Friday week, its close). The week is the ISO week of the date string.
fn weeks(dates: &[String], c: &[f64], to: usize) -> Vec<(usize, f64)> {
    let key = |s: &str| -> Option<i64> {
        let (y, m, d) = (s.get(0..4)?.parse::<i64>().ok()?, s.get(5..7)?.parse::<i64>().ok()?, s.get(8..10)?.parse::<i64>().ok()?);
        // days since 1970-01-01 (civil from days), Monday-based week number
        let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
        let era = yy.div_euclid(400); let yoe = yy - era * 400;
        let doy = (153 * mm + 2) / 5 + d - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146097 + doe - 719468;
        Some((days + 3).div_euclid(7)) // 1970-01-01 is a Thursday: +3 puts Monday at the week start
    };
    let mut out: Vec<(usize, f64)> = vec![];
    for i in 0..=to.min(c.len() - 1) {
        let Some(k) = key(&dates[i]) else { continue };
        let last_of_week = i == to || dates.get(i + 1).and_then(|s| key(s)).map_or(true, |k2| k2 != k);
        if last_of_week { out.push((i, c[i])); }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (nm, n1, n2) = (g("ma", 10.).round().max(2.) as usize, g("roc1", 13.).round().max(1.) as usize, g("roc2", 6.).round().max(1.) as usize);
    let (o, c) = (&x.o, &x.c);
    let dates: Vec<String> = x.r.iter().map(|r| r.date.clone()).collect();
    let w = weeks(&dates, c, to);
    let (mut pos, mut out) = (None::<(f64, usize, f64)>, vec![]);
    for k in nm.max(n1).max(n2)..w.len() {
        let (i, wc) = w[k];
        if i + 1 > to { break; }
        let ma = w[k + 1 - nm..=k].iter().map(|z| z.1).sum::<f64>() / nm as f64;
        let (r1, r2) = (wc / w[k - n1].1 - 1., wc / w[k - n2].1 - 1.);
        let st = if wc > ma && r1 > 0. && r2 > 0. { 1. } else if wc < ma && r1 < 0. && r2 < 0. { -1. } else { 0. };
        if st == 0. || pos.map_or(false, |q| q.0 == st) { continue; }
        if let Some((d, e, ep)) = pos { if e >= from { out.push(mk(d, e, ep, "open", i + 1, o[i + 1], "reverse", false, i)); } }
        pos = Some((st, i + 1, o[i + 1]));
    }
    if let Some((d, e, ep)) = pos { if e >= from && e <= to { out.push(mk(d, e, ep, "open", to, c[to], "open", true, e)); } }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows() -> Vec<Row> {
        // 2000-01-03 is a Monday; five trading days per week, c oscillates with a 40-week period
        let mut v = vec![]; let mut d = 10957i64; // days since epoch of 2000-01-01 (Saturday)
        while v.len() < 1500 {
            d += 1; let wd = (d + 3).rem_euclid(7); if wd >= 5 { continue; }
            let i = v.len() as f64; let c = 100. + 20. * (i / 35.).sin() + 2. * (i / 3.1).cos();
            let (y, m, dd) = civil(d);
            v.push(Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", y, m, dd), open: c + 0.1, high: c + 1., low: c - 1., close: c, volume: None });
        }
        v
    }
    fn civil(z: i64) -> (i64, i64, i64) {
        let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (if m <= 2 { y + 1 } else { y }, m, d)
    }
    #[test]
    fn pound_system_reverses_and_fills_next_open() {
        let r = rows(); let x = Ctx::new(&r, &r, &[]);
        let t = run(POUND, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 4 && t.iter().any(|z| z.dir == 1.) && t.iter().any(|z| z.dir == -1.));
        // signals come on the last trading day of a week (Friday here) and fill the next day
        assert!(t.iter().all(|z| z.legs[0].i % 5 == 0), "entries on a Monday open");
        assert!(run("mpipe_x", &x, 0, 5, &Params::new()).is_none());
    }
    /// K1_MPIPE_OUT=<csv> VAULT_FUT=<dir with &6B.csv and &6B_CCB.csv> cargo test --release k1_mpipe_dump -- --ignored; compared by authors/conv-1222/k1/mpipe_ref.py.
    #[test]
    #[ignore]
    fn k1_mpipe_dump() {
        use std::io::Write;
        let mut data = std::collections::BTreeMap::new();
        crate::futures::load(std::path::Path::new(&std::env::var("VAULT_FUT").unwrap()), &mut data);
        let mk = crate::futures::MARKETS.iter().find(|x| x.sym == "&6B").unwrap();
        let rows = &data[&crate::futures::ticker(mk)];
        let x = Ctx::new(rows, rows, &[]);
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K1_MPIPE_OUT").unwrap()).unwrap());
        for z in run(POUND, &x, 0, rows.len() - 1, &Params::new()).unwrap() {
            writeln!(f, "{},{},{:.6},{},{:.6},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open).unwrap();
        }
    }
}
