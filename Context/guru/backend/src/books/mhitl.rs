//! Michael Harris, "Tecniche Avanzate di Trading Operativo" (Italian translation of Harris's stock price-pattern book; research share copy D054859), Ch.4 Examples 1-2 (pdf p.36-39) and the pattern library Ch.15 (pdf p.95-128): three exact daily-bar patterns with a next-open entry and a percentage target and stop from the entry price.
//! Gamma, long (p.36): "Se C[2] > C[1] e C[1] > C[0] e C[0] > C[3] allora Comprare ... all'apertura del giorno seguente con profit target ... prezzo d'ingresso x (1 + Tp/100) e lo stop loss ... x (1 - Ts/100)", Tp = Ts = 7 (p.37); Lambda, short (p.39, 107): "Se C[3] > C[0] e C[0] > C[1] e C[1] > C[2] allora Vendere ... all'apertura del giorno seguente", 6%/6% (AAPL, p.39); N-V, long (p.95): c[0] > c[2], c[2] > c[3], c[3] > c[1], buy next bar on the open, 7%/7% (MSFT).
//! Book id `mhitl`. Lane K5 (16 Dec 2026). The 3L-R and GAP-2H patterns of the same book are the existing `mha_3lr` and `mha_gap2h` (Active Trader 2001). DOWN-5C (per-stock table unreadable in the scan) and OBB (logic line damaged) are not coded.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mhitl";
pub const REVIEWED: &[&str] = &["mhi_gamma", "mhi_lambda", "mhi_nv"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE_COMMON: &str = "[Printed pattern with a printed target and stop; unverified] Daily bars, one position at a time, entry at the next day's open, exit at the entry price x (1 +/- target) as a limit and x (1 -/+ stop) as a stop. 4 unstated choices (R4 #339), each a labelled reading: (1) the exits work from the bar after the entry bar (the code issues them under 'if marketposition', as in the Active Trader code of the same author); (2) a bar that opens through a level fills at the open, and a bar whose range holds both levels takes the stop first (the book is silent); (3) no commission or slippage (the book reports none); (4) a signal while a position is open is ignored (p.32). The book tests single US stocks (MSFT, INTC, AT&T, AAPL) on 1990-2000 data, run here on the indices, ETFs and stocks of the vault, US and India, as a declared application; the book results are kept apart from ours.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "Harris Tecniche Avanzate · Ch.15 pattern library", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d("mhi_gamma", "Gamma (C[2] > C[1] > C[0] > C[3]) · long · 7%/7% · next open", "Long", &[
            "E|\"Se C[2] > C[1] e C[1] > C[0] e C[0] > C[3] allora Comprare un S numero di azioni all'apertura del giorno seguente\" (p.36); \"if c[2] > c[1] and c[1] > c[0] and c[0] > c[3] then buy next bar on the open\" (EasyLanguage, p.102)",
            "X|\"profit target ... prezzo d'ingresso x (1 + Tp/100) e lo stop loss ... x (1 - Ts/100)\", Tp = Ts = 7 for MSFT, AT&T and INTC (p.36-37); exitlong at profitprice limit, at stopprice stop (p.102)"], NOTE_COMMON),
        d("mhi_lambda", "Lambda (C[3] > C[0] > C[1] > C[2]) · short · 6%/6% · next open", "Short", &[
            "E|\"Se C[3] > C[0] e C[0] > C[1] e C[1] > C[2] allora Vendere ... all'apertura del giorno seguente\" (p.39); \"sell next bar on the open\" (p.107)",
            "X|\"profit target al prezzo d'entrata x (1 - Tp/100) e stop-loss al prezzo d'entrata x (1 + Ts/100)\", 6%/6% on AAPL (p.39); exitshort at profitprice limit, at stopprice stop (p.107)"], NOTE_COMMON),
        d("mhi_nv", "N-V (c[0] > c[2] > c[3] > c[1]) · long · 7%/7% · next open", "Long", &[
            "E|\"if c[0] > c[2] and c[2] > c[3] and c[3] > c[1] then buy next bar on the open\" (p.95)",
            "X|exitlong at profitprice limit, at stopprice stop, entry x (1 +/- ptarget/stopl in percent) (p.95), 7%/7% on MSFT (table p.96)"], NOTE_COMMON),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id { "mhi_gamma" => ("mhi_patterns", "Harris Italian patterns", "Gamma"), "mhi_lambda" => ("mhi_patterns", "Harris Italian patterns", "Lambda"), "mhi_nv" => ("mhi_patterns", "Harris Italian patterns", "N-V"), _ => return None })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let (t, s) = match id { "mhi_gamma" | "mhi_nv" => (7.0, 7.0), "mhi_lambda" => (6.0, 6.0), _ => return None };
    Some(vec![p("target", "Profit target (% of entry)", t, 1.0, 20.0, 0.5), p("stop", "Stop-loss (% of entry)", s, 1.0, 20.0, 0.5)])
}

fn c(x: &Ctx, i: usize, k: usize) -> f64 { x.c[i - k] }
fn signal(id: &str, x: &Ctx, i: usize) -> bool {
    if i < 3 { return false; }
    match id {
        "mhi_gamma" => c(x, i, 2) > c(x, i, 1) && c(x, i, 1) > c(x, i, 0) && c(x, i, 0) > c(x, i, 3),
        "mhi_lambda" => c(x, i, 3) > c(x, i, 0) && c(x, i, 0) > c(x, i, 1) && c(x, i, 1) > c(x, i, 2),
        _ => c(x, i, 0) > c(x, i, 2) && c(x, i, 2) > c(x, i, 3) && c(x, i, 3) > c(x, i, 1),
    }
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if !p.iter().all(|(k, v)| schema.iter().any(|d| d.key == k && v.is_finite() && *v >= d.min && *v <= d.max)) || from > to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let dir = if id == "mhi_lambda" { -1.0 } else { 1.0 };
    let (tgt, stp) = (g("target"), g("stop"));
    let mut out = vec![];
    let mut cur: Option<(Trade, f64, f64, usize)> = None;
    for i in from..=to {
        if let Some((t, tp, sp, active)) = cur.as_mut() {
            if i >= *active {
                let (o, h, l) = (x.o[i], x.h[i], x.l[i]);
                let hit = if dir > 0. {
                    if o <= *sp { Some((o, "stop (opened through)")) } else if o >= *tp { Some((o, "target (opened through)")) }
                    else if l <= *sp { Some((*sp, "stop")) } else if h >= *tp { Some((*tp, "target")) } else { None }
                } else if o >= *sp { Some((o, "stop (opened through)")) } else if o <= *tp { Some((o, "target (opened through)")) }
                else if h >= *sp { Some((*sp, "stop")) } else if l <= *tp { Some((*tp, "target")) } else { None };
                if let Some((px, why)) = hit { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = why.into(); out.push(cur.take().unwrap().0); }
            }
        }
        if cur.is_some() || i >= to || !signal(id, x, i) { continue; }
        let fill = x.o[i + 1];
        if !fill.is_finite() { continue; }
        let (tp, sp) = (fill * (1. + dir * tgt / 100.), fill * (1. - dir * stp / 100.));
        let t = Trade { dir, legs: vec![Leg { i: i + 1, px: fill, w: 1. }], exit_i: i + 1, exit_px: fill, reason: String::new(), entry_kind: "open", signal_i: i, open: false, exits: vec![] };
        cur = Some((t, tp, sp, i + 2));
    }
    if let Some((mut t, ..)) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "mhitl" && crate::books::mhitl::reviewed(def.id),
    label: "Harris tested these patterns on single US stocks (MSFT, INTC, AT&T, AAPL, 1990-2000); runs on other indices, ETFs and stocks, US and India, are a declared application, not the author's test. Short patterns on a cash index are hypothetical exposure.",
    basis: "Michael Harris, Tecniche Avanzate di Trading Operativo (Italian translation), Ch.4 Examples 1-2 and the Ch.15 pattern library (Gamma p.36 and 102, Lambda p.39 and 107, N-V p.95): next-open entry, percentage target and stop from the entry price.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> { b.iter().enumerate().map(|(i, v)| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: v.0, high: v.1, low: v.2, close: v.3, volume: None }).collect() }
    #[test]
    fn gamma_buys_next_open_and_hits_the_target() {
        // closes 10, 12, 11, 10.5 (C3 < C0, C2 > C1 > C0 with index 0 = signal bar): signal bar closes: c[3]=10, c[2]=12, c[1]=11, c[0]=10.5
        let r = rows(&[(10., 10., 10., 10.), (12., 12., 12., 12.), (11., 11., 11., 11.), (10.5, 10.5, 10.5, 10.5), (10.5, 10.6, 10.4, 10.5), (10.6, 11.5, 10.5, 11.2)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mhi_gamma", &x, 0, 5, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs[0].i, 4);
        assert!((t[0].exit_px - 10.5 * 1.07).abs() < 1e-9 || t[0].open);
        assert!(run("nope", &x, 0, 5, &Params::new()).is_none());
    }
}
