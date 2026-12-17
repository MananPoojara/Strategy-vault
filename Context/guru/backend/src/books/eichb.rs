//! Eichberger, "Handbook for Developing Trading Strategies" (research share), the worked RSI example, pdf pp.4-5 (TradeStation code) with the ES 10- and 20-minute tests pp.14-22:
//! `if RSIValue crosses above OverSold then Buy next bar market; if RSIValue crosses below OverBought then SellShort next bar market` (RSI(Close,14), 30 / 70), an always-in reversal;
//! catalogue book D049976, audit report authors/catalog-1214/audit-reads/reports/D049976.md. Book id `eichb`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/eichb_ref.py. Runs on the 1-minute bars of SPY, and on the NIFTY 50 near-month futures minutes (FUT1 re-open, 17 Dec 2026), resampled to N-minute bars from the session open (R4 #476).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::session_open;
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["eichb_rsi_sar"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared adaptation (R4 #340, #476) + 4 card-specific unstated choices, numbered one per item] The book tests the rule on E-mini S&P 500 10- and 20-minute bars (p.14, p.22); here the 1-minute bars of SPY are resampled to N-minute bars counted from the regular-session open, one running series over all days (the chart is continuous; the overnight gap is one bar step). (1) RSI is Wilder's (TradeStation's RSI): the first average is the simple mean of the first 14 changes of the bar closes, then (previous x 13 + new) / 14. (2) 'Crosses above 30' = the previous bar's RSI at or below 30 and this bar's above 30 (below 70 mirrored); the order is placed on that completed bar and filled at the open of the next bar of the series, the first bar of the next day if it is the day's last. (3) Always in: the opposite signal closes and reverses at the same fill; the account starts flat; no end-of-day exit, as in the printed code. (4) Parameters: the book's default 14 / 30 / 70 on 10-minute bars (the reported optimum 30 / 44 / 72 and the 20-minute bars are one parameter edit away); no costs. Only regular-session minutes are used (09:30 ET for SPY; the India 09:15 IST session for NIFTY 50 FUT1). Two runs: SPY, and NIFTY 50 on the near-month futures minutes (FUT1, R4 #476, tradable; labelled: 10-minute bars from 9:15 built from the futures minutes, each day's minutes lifted by that day's back-adjustment offset so the RSI runs on one continuous series, prices on the contract held at entry, window 2018-12 to 2026-10). The NSE cash-index minutes are not a tradable series, so SPX, NIFTYBANK, stocks and other ETFs get no run. The book's reported figures are its own 'strategy potential' statistics from its software, not a net profit table of this rule (R4 #477).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "eichb_rsi_sar", name: "Eichberger RSI stop-and-reverse: buy next bar when RSI(14) crosses above 30, sell short when it crosses below 70, on N-minute bars", group: "Handbook for Developing Trading Strategies (pp.4-5, 14-22)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "eichb", rules: &[
            "E|\"if RSIValue crosses above OverSold then Buy(\\\"Long\\\") next bar market; if RSIValue crosses below OverBought then SellShort(\\\"Short\\\") next bar market\" with RSILength(14), OverSold(30), OverBought(70) (p.5)",
            "X|the same two orders reverse an open position: \"Logic which determines when the strategy starts/reverses a position\" (p.29); no other exit is coded in the example",
            "F|run on E-mini S&P 500 10-minute bars, a year of data (p.14), and 20-minute bars (p.22)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "eichb_rsi_sar").then_some(("eichb_rsi_sar", "Eichberger RSI cross stop-and-reverse", "RSI 14, 30 / 70, 10-minute bars"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("len", "RSI length (14)", 14., 2., 60., 1.), p("os", "Oversold level (30)", 30., 5., 60., 1.), p("ob", "Overbought level (70)", 70., 40., 95., 1.), p("bar", "Bar length in minutes (10)", 10., 1., 60., 1.)])
}

struct Bar { day: usize, o: f64, c: f64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (n, os, ob, bm) = (g("len").round().max(2.) as usize, g("os"), g("ob"), g("bar").round().max(1.) as u16);
    // SPY only (REV-1216k, R4 #476): the NSE cash-index minutes are not a tradable series; NIFTY 50 runs only inside the FUT1 re-open (fut1::active); no other ticker gets a run
    // R4 #476 (lead 07:31): and NIFTY 50 inside the FUT1 re-open (crate::fut1::reopen), whose context carries the futures minutes lifted by the roll offset
    if x.r.first().map_or(true, |r| !(r.ticker == "SPY" || (r.ticker == "NIFTY 50" && crate::fut1::active()))) { return None; }
    let mm = x.minutes?;
    let mut bars: Vec<Bar> = vec![];
    for i in 0..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let mut slot = u16::MAX;
        for m in min.iter().filter(|b| b.m >= open) {
            let s = (m.m - open) / bm;
            if s != slot { slot = s; bars.push(Bar { day: i, o: m.o, c: m.c }); } else { bars.last_mut().unwrap().c = m.c; }
        }
    }
    let nb = bars.len();
    if nb <= n + 2 { return Some(vec![]); }
    // Wilder RSI on the bar closes
    let mut rsi = vec![f64::NAN; nb];
    let (mut au, mut ad) = (0f64, 0f64);
    for k in 1..nb {
        let d = bars[k].c - bars[k - 1].c;
        let (u, dn) = (d.max(0.), (-d).max(0.));
        if k <= n { au += u; ad += dn; if k == n { au /= n as f64; ad /= n as f64; rsi[k] = if ad == 0. { 100. } else { 100. - 100. / (1. + au / ad) }; } }
        else { au = (au * (n as f64 - 1.) + u) / n as f64; ad = (ad * (n as f64 - 1.) + dn) / n as f64; rsi[k] = if ad == 0. { 100. } else { 100. - 100. / (1. + au / ad) }; }
    }
    let mut out = vec![];
    let mut cur: Option<(f64, usize, f64)> = None; // dir, entry day, entry price
    let mut cur_sig = 0usize;
    for k in n + 1..nb - 1 {
        let (a, b) = (rsi[k - 1], rsi[k]);
        let d = if a <= os && b > os { 1. } else if a >= ob && b < ob { -1. } else { continue };
        let (fd, fp) = (bars[k + 1].day, bars[k + 1].o);
        if fd > to { break; }
        if let Some((cd, ed, ep)) = cur { if cd == d { continue; } if ed >= from { out.push(mk(cd, ed, ep, "open", fd, fp, "opposite RSI cross", false, cur_sig)); } cur = None; }
        cur = Some((d, fd, fp)); cur_sig = bars[k].day;
    }
    if let Some((cd, ed, ep)) = cur {
        if ed >= from {
            let last = bars.iter().rev().find(|b| b.day <= to).unwrap();
            out.push(mk(cd, ed, ep, "open", last.day, last.c, "open", true, last.day));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_spy_runs_and_every_other_ticker_is_refused() {
        for tk in ["SPY", "SPX", "NIFTY 50", "NIFTYBANK", "AAPL", "DIA"] {
            let r: Vec<crate::Row> = (0..300).map(|i| crate::Row { ticker: tk.into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
            let x = Ctx::new(&r, &r, &[]);
            let got = run("eichb_rsi_sar", &x, 0, r.len() - 1, &Params::new());
            assert!(got.is_none(), "{tk}"); // SPY without minutes is refused too (no minute file in the unit context)
        }
        let r: Vec<crate::Row> = (0..30).map(|i| crate::Row { ticker: "SPY".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("eichb_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "eichb" && reviewed(def.id),
    label: "The handbook tests the rule on E-mini S&P 500 10- and 20-minute bars; run on the 1-minute bars of SPY, and on the NIFTY 50 near-month futures minutes (FUT1), resampled to N-minute bars as a declared adaptation (R4 #340, #476); every other instrument is refused.",
    basis: "Eichberger, Handbook for Developing Trading Strategies, pp.4-5, 14-22; independent check authors/catalog-1214/K2w/eichb_ref.py",
};
