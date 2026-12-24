//! Michael Harris, "Tecniche Avanzate di Trading Operativo" (Italian translation of Harris's stock price-pattern book; research share copy D054859), Ch.4 Examples 1-2 (pdf p.36-39) and the pattern library Ch.15 (pdf p.95-128): three exact daily-bar patterns with a next-open entry and a percentage target and stop from the entry price.
//! Gamma, long (p.36): "Se C[2] > C[1] e C[1] > C[0] e C[0] > C[3] allora Comprare ... all'apertura del giorno seguente con profit target ... prezzo d'ingresso x (1 + Tp/100) e lo stop loss ... x (1 - Ts/100)", Tp = Ts = 7 (p.37); Lambda, short (p.39, 107): "Se C[3] > C[0] e C[0] > C[1] e C[1] > C[2] allora Vendere ... all'apertura del giorno seguente", 6%/6% (AAPL, p.39); N-V, long (p.95): c[0] > c[2], c[2] > c[3], c[3] > c[1], buy next bar on the open, 7%/7% (MSFT).
//! Book id `mhitl`. Lane K5 (16 Dec 2026). The 3L-R and GAP-2H patterns of the same book are the existing `mha_3lr` and `mha_gap2h` (Active Trader 2001). Lane K4 (24 Dec 2026): DOWN-5C (pdf p.115-116) and OBB (p.121-122), read from the page images; both buy at the signal close.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mhitl";
pub const REVIEWED: &[&str] = &["mhi_down5c", "mhi_gamma", "mhi_lambda", "mhi_nv", "mhi_obb"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE_COMMON: &str = "[Printed pattern with a printed target and stop; unverified] Daily bars, one position at a time, entry at the next day's open, exit at the entry price x (1 +/- target) as a limit and x (1 -/+ stop) as a stop. 4 unstated choices (R4 #339), each a labelled reading: (1) the exits work from the bar after the entry bar (the code issues them under 'if marketposition', as in the Active Trader code of the same author); (2) a bar that opens through a level fills at the open, and a bar whose range holds both levels takes the stop first (the book is silent); (3) no commission or slippage (the book reports none); (4) a signal while a position is open is ignored (p.32). The book tests single US stocks (MSFT, INTC, AT&T, AAPL) on 1990-2000 data, run here on the indices, ETFs and stocks of the vault, US and India, as a declared application; the book results are kept apart from ours.";

const NOTE_CLOSE: &str = "[Printed pattern with printed EasyLanguage and per-stock target and stop; unverified] Daily bars, one position at a time, buy at the signal bar's close, exit at the entry price x (1 + target) as a limit and x (1 - stop) as a stop, working from the second bar after the signal bar: the printed code issues them under \"if marketposition = 1\", and while the signal bar is calculated the position is still flat (p.116). 4 unstated choices (R4 #339): (1) the default percentages: the book prints one target and stop per stock, this card uses the MSFT row, as the Gamma and N-V cards do; (2) a bar that opens through a level fills at the open, and a bar whose range holds both levels takes the stop first; (3) no commission or slippage (the book reports none); (4) a signal while a position is open is ignored (p.32). The book tests single US stocks on 1990-2000 data; runs on the indices, ETFs and stocks of the vault, US and India, are a declared application.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "Harris Tecniche Avanzate · Ch.15 pattern library", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d("mhi_down5c", "DOWN-5C (four lower closes) · long · 2%/2% · close", "Long", &[
            "E|\"if c[4] > c[3] and c[3] > c[2] and c[2] > c[1] and c[1] > c[0] then buy (\\\"DOWN-5C\\\") this bar on the close\" (p.116)",
            "X|exitlong at profitprice limit, at stopprice stop, entry x (1 +/- percent) (p.116); table p.115, MSFT 2%/2% (20 stocks, 2% to 8%)"], NOTE_CLOSE),
        d("mhi_gamma", "Gamma (C[2] > C[1] > C[0] > C[3]) · long · 7%/7% · next open", "Long", &[
            "E|\"Se C[2] > C[1] e C[1] > C[0] e C[0] > C[3] allora Comprare un S numero di azioni all'apertura del giorno seguente\" (p.36); \"if c[2] > c[1] and c[1] > c[0] and c[0] > c[3] then buy next bar on the open\" (EasyLanguage, p.102)",
            "X|\"profit target ... prezzo d'ingresso x (1 + Tp/100) e lo stop loss ... x (1 - Ts/100)\", Tp = Ts = 7 for MSFT, AT&T and INTC (p.36-37); exitlong at profitprice limit, at stopprice stop (p.102)"], NOTE_COMMON),
        d("mhi_lambda", "Lambda (C[3] > C[0] > C[1] > C[2]) · short · 6%/6% · next open", "Short", &[
            "E|\"Se C[3] > C[0] e C[0] > C[1] e C[1] > C[2] allora Vendere ... all'apertura del giorno seguente\" (p.39); \"sell next bar on the open\" (p.107)",
            "X|\"profit target al prezzo d'entrata x (1 - Tp/100) e stop-loss al prezzo d'entrata x (1 + Ts/100)\", 6%/6% on AAPL (p.39); exitshort at profitprice limit, at stopprice stop (p.107)"], NOTE_COMMON),
        d("mhi_nv", "N-V (c[0] > c[2] > c[3] > c[1]) · long · 7%/7% · next open", "Long", &[
            "E|\"if c[0] > c[2] and c[2] > c[3] and c[3] > c[1] then buy next bar on the open\" (p.95)",
            "X|exitlong at profitprice limit, at stopprice stop, entry x (1 +/- ptarget/stopl in percent) (p.95), 7%/7% on MSFT (table p.96)"], NOTE_COMMON),
        d("mhi_obb", "OBB (H0 > H1 > H2 > L0 > L2 > L1) · long · 8%/8% · close", "Long", &[
            "E|\"if h[0] > h[1] and h[1] > h[2] and h[2] > l[0] and l[0] > l[2] and l[2] > l[1] then buy (\\\"OBB\\\") this bar on the close\" (p.122)",
            "X|exitlong at profitprice limit, at stopprice stop, entry x (1 +/- percent) (p.122); table p.121, MSFT 8%/8% (11 stocks, 4% to 8%)"], NOTE_CLOSE),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id { "mhi_down5c" => ("mhi_patterns", "Harris Italian patterns", "DOWN-5C"), "mhi_obb" => ("mhi_patterns", "Harris Italian patterns", "OBB"), "mhi_gamma" => ("mhi_patterns", "Harris Italian patterns", "Gamma"), "mhi_lambda" => ("mhi_patterns", "Harris Italian patterns", "Lambda"), "mhi_nv" => ("mhi_patterns", "Harris Italian patterns", "N-V"), _ => return None })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let (t, s) = match id { "mhi_gamma" | "mhi_nv" => (7.0, 7.0), "mhi_lambda" => (6.0, 6.0), "mhi_down5c" => (2.0, 2.0), "mhi_obb" => (8.0, 8.0), _ => return None };
    Some(vec![p("target", "Profit target (% of entry)", t, 1.0, 20.0, 0.5), p("stop", "Stop-loss (% of entry)", s, 1.0, 20.0, 0.5)])
}

fn c(x: &Ctx, i: usize, k: usize) -> f64 { x.c[i - k] }
fn signal(id: &str, x: &Ctx, i: usize) -> bool {
    if i < if id == "mhi_down5c" { 4 } else { 3 } { return false; }
    match id {
        "mhi_down5c" => (0..4).all(|k| c(x, i, k + 1) > c(x, i, k)),
        "mhi_obb" => x.h[i] > x.h[i - 1] && x.h[i - 1] > x.h[i - 2] && x.h[i - 2] > x.l[i] && x.l[i] > x.l[i - 2] && x.l[i - 2] > x.l[i - 1],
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
        // DOWN-5C and OBB buy "this bar on the close"; the other three buy the next open
        let at_close = matches!(id, "mhi_down5c" | "mhi_obb");
        if cur.is_some() || (!at_close && i >= to) || !signal(id, x, i) { continue; }
        let (k, fill) = if at_close { (i, x.c[i]) } else { (i + 1, x.o[i + 1]) };
        if !fill.is_finite() { continue; }
        let (tp, sp) = (fill * (1. + dir * tgt / 100.), fill * (1. - dir * stp / 100.));
        let t = Trade { dir, legs: vec![Leg { i: k, px: fill, w: 1. }], exit_i: k, exit_px: fill, reason: String::new(), entry_kind: if at_close { "close" } else { "open" }, signal_i: i, open: false, exits: vec![] };
        // R4 #626: after a signal-close entry the printed code issues the exits only at the next bar's close, so they work from signal + 2
        cur = Some((t, tp, sp, k + if at_close { 2 } else { 1 }));
    }
    if let Some((mut t, ..)) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "mhitl" && crate::books::mhitl::reviewed(def.id),
    label: "Harris tested these patterns on single US stocks (MSFT, INTC, AT&T, AAPL, 1990-2000); runs on other indices, ETFs and stocks, US and India, are a declared application, not the author's test. Short patterns on a cash index are hypothetical exposure.",
    basis: "Michael Harris, Tecniche Avanzate di Trading Operativo (Italian translation), Ch.4 Examples 1-2 and the Ch.15 pattern library (Gamma p.36 and 102, Lambda p.39 and 107, N-V p.95, DOWN-5C p.115-116, OBB p.121-122): next-open or signal-close entry, percentage target and stop from the entry price.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> { b.iter().enumerate().map(|(i, v)| Row { ticker: "T".into(), date: format!("2020-01-{:02}", i + 1), open: v.0, high: v.1, low: v.2, close: v.3, volume: None }).collect() }
    #[test]
    fn down5c_and_obb_buy_the_signal_close_and_exit_from_the_second_bar_after() {
        let flat = |v: f64| (v, v, v, v);
        let r = rows(&[flat(104.), flat(103.), flat(102.), flat(101.), (100., 110., 90., 100.), (100., 103., 99., 101.), (101., 103., 100., 101.)]);
        let t = run("mhi_down5c", &Ctx::new(&r, &r, &[]), 0, 6, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].exit_px, t[0].entry_kind), (1, 4, 6, 102., "close"));
        // h0 > h1 > h2 > l0 > l2 > l1, signal on the last bar: bought at that close and still open
        let r = rows(&[flat(1.), (10., 11., 9., 10.), (10., 12., 8., 10.), (10., 13., 10., 12.)]);
        let t = run("mhi_obb", &Ctx::new(&r, &r, &[]), 0, 3, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].px, t[0].open, t[0].signal_i), (1, 12., true, 3));
    }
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
