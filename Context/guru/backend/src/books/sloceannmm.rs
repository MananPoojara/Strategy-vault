//! Jim Sloman, "Ocean Theory: An Introduction", Ch.4-5 printed pp.42-43, 50-51, 56-57. Book id `sloceannmm`.
//! One rule: the Natural Market Mirror NMM(40), the average of OceanIndex o1..o40, its sign gives the position (stop and reverse).
//! Lane K1 (16 Dec 2026). Independent check authors/titles-1030/K1w/k1_nmm_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["sloceannmm_nmm40"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] The book gives no trade list for this rule (its chart sums the points of six commodities over about 10 years). (1) Always in the market: a positive NMM is long, a negative NMM is short (the book says the positive or negative NMM signals are used to generate buy or sell signals). (2) Daily closes; the sign on a day's close is filled at the next bar's open. (3) A zero NMM keeps the previous position. Reachback 40 is the ridge of the book's profit chart (p.57).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "sloceannmm_nmm40", name: "Ocean Theory Natural Market Mirror (reachback 40): long when the average of o1..o40 is positive, short when negative", group: "Sloman Ocean Theory, Ch.5",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "sloceannmm", rules: &[
            "F|\"the difference between the (natural) log price today and the (natural) log price k days ago, divided by the square root of k ... multiply the result by 100\" = OceanIndex ok (pp.42-43)",
            "F|\"each day we're taking the 40 sequential OceanIndexes from o1 through o40 and averaging them to get our NMM index\" (PDF p.52)",
            "E|\"the positive or negative NMM signals are used to generate buy or sell signals in that market\" (PDF p.55)",
            "X|[Declared reading] the position is closed and reversed when the NMM changes sign (a stop-and-reverse; the book prints no other exit)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "sloceannmm_nmm40").then_some(("sloceannmm_nmm40", "Ocean Theory NMM sign (Sloman)", "NMM reachback 40"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "sloceannmm_nmm40").then(|| vec![p("reach", "NMM reachback days (40)", 40., 2., 120., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let reach = p.get("reach").copied().unwrap_or_else(|| schema[0].def).round().max(1.) as usize;
    let ln: Vec<f64> = x.c.iter().map(|v| v.ln()).collect();
    let mut tgt = vec![0i8; x.r.len()];
    for i in 0..x.r.len() {
        if i < reach { continue; }
        let nmm: f64 = (1..=reach).map(|k| 100. * (ln[i] - ln[i - k]) / (k as f64).sqrt()).sum::<f64>() / reach as f64;
        tgt[i] = if nmm > 0. { 1 } else if nmm < 0. { -1 } else { tgt[i - 1] };
    }
    Some(target_trades(x, &tgt, from, to, true, "NMM changed sign"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bars(c: &[f64]) -> Vec<Row> { c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 360, 1 + (i % 360) / 30, 1 + i % 30), open: v, high: v + 1., low: v - 1., close: v, volume: None }).collect() }
    #[test]
    fn long_then_reverse() {
        let mut c: Vec<f64> = (0..80).map(|i| 100. + i as f64).collect();
        c.extend((0..80).map(|i| 180. - 2. * i as f64));
        let r = bars(&c);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sloceannmm_nmm40", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2 && t[0].dir == 1. && t[1].dir == -1.);
    }
    #[test]
    fn matches_independent_reference() {
        let txt = include_str!("../../testdata/sloceannmm_ref.txt");
        let (mut r, mut want) = (vec![], vec![]);
        for l in txt.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f[0] == "B" { let v: Vec<f64> = f[1..].iter().map(|s| s.parse().unwrap()).collect(); let i = r.len();
                r.push(Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 360, 1 + (i % 360) / 30, 1 + i % 30), open: v[0], high: v[1], low: v[2], close: v[3], volume: None }); }
            else { want.push((f[1].parse::<f64>().unwrap(), f[2].parse::<usize>().unwrap(), f[3].parse::<f64>().unwrap(), f[4].parse::<usize>().unwrap(), f[5].parse::<f64>().unwrap(), f[6] == "1")); }
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sloceannmm_nmm40", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), want.len());
        assert!(want.len() > 4);
        for (a, w) in t.iter().zip(&want) {
            assert_eq!((a.dir, a.legs[0].i, a.exit_i, a.open), (w.0, w.1, w.3, w.5));
            assert!((a.legs[0].px - w.2).abs() < 1e-9 && (a.exit_px - w.4).abs() < 1e-9);
        }
    }
}

// Instrument admission: Sloman, Ocean Theory (lane K1, 16 Dec 2026). A declared application on actual indices, ETFs and stocks.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "sloceannmm" && crate::books::sloceannmm::reviewed(def.id),
    label: "A log-return momentum average printed with a profit chart of six commodities, no trade list; ETFs, US/India indices and stocks are a declared application.",
    basis: "Jim Sloman, Ocean Theory: An Introduction, Ch.4-5 printed pp.42-43, 50-51, 56-57",
};
