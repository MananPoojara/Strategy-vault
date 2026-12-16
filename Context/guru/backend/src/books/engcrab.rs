//! Eng, "The Day Trader's Manual" (Wiley 1993), Ch.10 printed pp.173-174: Toby Crabel's two-day open-gap pattern in live cattle.
//! Book id `engcrab`. Lane K1 (16 Dec 2026, D012386). Independent check authors/titles-1030/K1w/k1_engcrab_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["engcrab_gap2"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] The book (Crabel's study, live cattle, 1390 trades) prints: 46% winners, average win $173, average loss $135, gross profit $10,389, and that costs above $7.80 a round turn turn it into a net loser (p.174). (1) The sale is made at the day-2 open (the text says only 'a sale made in the second day'). (2) The Norgate continuous live cattle series is the held series (R4 #340 adaptation; nearby/roll not printed). (3) No commission or slippage; one contract. (4) No stop (the time exit is the whole exit).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "engcrab_gap2", name: "Crabel two-day open gap: sell the day-2 open after two higher opens, out at the day-2 close", group: "Eng Day Trader's Manual, Ch.10",
        session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "engcrab", rules: &[
            "F|\"On day one, the opening price is higher than the previous day's closing price. On the second trading day, the opening price is higher than the closing price of the first day.\" (p.174)",
            "E|\"A sale made in the second day\" (p.174)",
            "X|\"closed out around the closing price of the second day\" (p.174)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "engcrab_gap2").then_some(("engcrab_gap2", "Crabel two-day open gap (Eng)", "short day 2 open to close"))
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    let mut out = vec![];
    for i in from.max(2)..=to {
        if x.o[i - 1] > x.c[i - 2] && x.o[i] > x.c[i - 1] { out.push(mk(-1., i, x.o[i], "open", i, x.c[i], "closed at the day-2 close", false, i)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn two_higher_opens() {
        let rows = [(100., 100.), (101., 100.5), (102., 101.), (99., 98.), (98.5, 99.)];
        let r: Vec<Row> = rows.iter().enumerate().map(|(i, &(o, c))| Row { ticker: "T".into(), date: format!("2001-01-{:02}", 2 + i), open: o, high: o.max(c) + 1., low: o.min(c) - 1., close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("engcrab_gap2", &x, 0, 4, &Params::new()).unwrap();
        // bar 1: o1 101 > c0 100, but bar 0 has no predecessor; bar 2: o1=101>c0=100 and o2=102>c1=100.5 -> short; bar 3: o2 102 > c1 100.5 yes, o3 99 > c2 101 no
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_px), (-1., 2, 102., 101.));
    }
    #[test]
    fn matches_independent_reference() {
        let txt = include_str!("../../testdata/engcrab_ref.txt");
        let (mut r, mut want) = (vec![], vec![]);
        for l in txt.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f[0] == "B" { let v: Vec<f64> = f[2..].iter().map(|s| s.parse().unwrap()).collect(); r.push(Row { ticker: "T".into(), date: f[1].into(), open: v[0], high: v[1], low: v[2], close: v[3], volume: None }); }
            else { want.push((f[2].parse::<usize>().unwrap(), f[3].parse::<f64>().unwrap(), f[5].parse::<f64>().unwrap())); }
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run("engcrab_gap2", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), want.len());
        assert!(want.len() > 50);
        for (a, w) in t.iter().zip(&want) { assert_eq!(a.legs[0].i, w.0); assert!((a.legs[0].px - w.1).abs() < 1e-9 && (a.exit_px - w.2).abs() < 1e-9); }
    }
}
