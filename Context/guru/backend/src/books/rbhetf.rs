//! Robert B. Hanna, *The Hanna ETF Money Flow System* (TradingMarkets / Connors Group, January 2005). Book id `rbhetf`.
//! Source: research drive "Trading Knowledge II/@TradingMarkets.com & TradersLibrary.com/Robert B.Hanna - The Hanna ETF
//! Money Flow System/Hanna ETF 15th January 2005.pdf" (text PDF, read in place; copy refused - COPY PENDING, see
//! library/rbhetf/README.md). Page refs are the manual's printed pages.
//! Lane K3 (24 Nov 2026, Q399 (a), R4 #392): the four scenarios run on the two-leg spread account (crate::spread) on the five NSE indices
//! the vault holds, with India VIX as the VXO: a declared India adaptation of the book's eight US indices. Gate allowed = NIFTY 50.
//! The four scenarios are spread trades between indices chosen by their ReIS rank each day, scaled in over up to three VXO triggers.
//! The book trades ETFs but its own tested series are indices (p.4, 47-50), so indices are the book's own series, not a substitute.
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::options::Pos;
use crate::spread::{self, Leg};

pub const BOOK: &str = "rbhetf";

const NOTE: &str = "[Unverified. NIFTY 50: India adaptation, R4 #340, 4 labelled readings. S&P 500 Index: the book's market, R4 #922] The book tested eight US indices (S&P 500, Russell 2000, Nasdaq 100, DJIA, SOX, DRG, BTK, S&P 400) with the VXO; the vault holds five NSE indices and India VIX, so one run is on NIFTY 50 (the S&P 500: 200-day average, the Measured Period and the SPY leg), ranking NIFTY 50, NIFTY BANK, NIFTY IT, NIFTY MIDCAP 100 and NIFTY MIDCAP SELECT, with India VIX as the VXO. Readings: (1) the 10-day average of the VIX closes includes today; the low-VIX test is close <= 0.90 x average or intraday low <= 0.88 x average (the high test mirrored); (2) one third of the portfolio per valid trigger: every later trigger day while the position is open and fewer than three tranches are held adds a tranche, each tranche ranks ReIS afresh on its own day, all tranches exit together; (3) a 3-day look-back that is exactly zero continues the current leg, and a tranche whose lowest-ReIS index is NIFTY 50 itself nets to zero; (4) signals are taken and filled at the close. Conventions: only dates where all five indices and India VIX have a bar count; ties in ReIS go to the first index in the list; a trade's return is the portfolio return, each tranche on its own gross exposure times 1/3. Book method: ReIS (p.16-17): Measured Period starts at 3 on the day the S&P 500's close vs its close 3 days earlier changes sign (upleg/downleg) and grows by 1 each day the leg continues; ReIS = % change of each index over the Measured Period. Scale-in: 1/3 of the portfolio per valid VXO trigger, up to three (p.24-25). Book test: indices (not ETFs), 1/1/1996-6/14/2004: 349 triggers, 65.9% profitable, average +1.24%, max drawdown -8.9%, 17.8% compound annual gain 1/1/95-6/14/04 (p.4, 47-50). Book-market run (S&P 500 Index, Norgate $SPX): the book's eight indices with the VXO from 5 Mar 1997 (SOX and BTK start then), so the printed window from 1 Jan 1996 cannot be repeated in full; the averages and the Measured Period use the S&P's and the VXO's own earlier bars. Four labelled choices: (1) both moving averages include today's close; (2) a 3-day look-back of exactly zero continues the leg; (3) one limit of three tranches across the four scenarios, each card showing only its own; (4) a VXO 12% stretch inside a day that closes across the average enters at that close (also on a day that close ends the position) and exits at the next close at the earliest. Fill: the signal close (p.20); option fill = 1 takes the next close instead [Not from the book].";

macro_rules! nd {
    ($id:expr, $name:expr, $dir:expr, $rules:expr, $claim:expr) => {
        StrategyDef { id: $id, name: $name, group: "Part 2 · System trading rules (p.19-25)", session: 0, dir: $dir, status: Status::Live,
            needs_volume: false, needs_vix: true, needs_series: &[], book: BOOK, rules: $rules, notes: NOTE, claim: $claim }
    };
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        nd!("rbhetf_s1", "Scenario #1: low VXO stretch, S&P 500 below its 200-day SMA", "Long/Short",
            &["F|\"If S&P 500 is below its 200 day simple moving average\" (p.19)",
              "E|\"The VXO must close at least 10% below its 10-day moving average or trade at least 12% below its 10-day moving average intraday.\"",
              "E|\"Short one unit of the SPY's and buy one unit of ETF with the lowest ReIS rating.\"",
              "X|\"Exit both positions when the VXO closes above its 10-day moving average.\""],
            claim("43", "69.77%", "+1.26%", "", "Scenario #1, 1/1/1996-6/14/2004, 3-tier scale-in (p.51)")),
        nd!("rbhetf_s2", "Scenario #2: high VXO stretch, S&P 500 below its 200-day SMA", "Long/Short",
            &["F|\"If S&P 500 is below its 200 day simple moving average\" (p.19)",
              "E|\"The VXO must close at least 10% above its 10-day moving average or trade at least 12% above its 10-day moving average intraday.\"",
              "E|\"Short one unit of the ETF with the highest ReIS rating and buy one unit of the ETF with the lowest ReIS rating.\"",
              "X|\"Exit when VXO closes below its 10-day moving average.\""],
            claim("80", "57.50%", "+0.95%", "", "Scenario #2, 1/1/1996-6/14/2004 (p.51)")),
        nd!("rbhetf_s3", "Scenario #3: low VXO stretch, S&P 500 above its 200-day SMA", "Long/Short",
            &["F|\"If S&P 500 is above its 200 day simple moving average\" (p.19)",
              "E|\"The VXO must close at least 10% below its 10-day moving average or trade at least 12% below its 10-day moving average intraday.\"",
              "E|\"Short one unit of the SPY's and buy one unit of the ETF with the lowest ReIS rating.\"",
              "X|\"Exit both positions when the VXO closes above its 10-day moving average.\""],
            claim("84", "55.95%", "+0.34%", "", "Scenario #3, 1/1/1996-6/14/2004 (p.52)")),
        nd!("rbhetf_s4", "Scenario #4: high VXO stretch, S&P 500 above its 200-day SMA", "Long",
            &["F|\"If S&P 500 is above its 200 day simple moving average\" (p.19)",
              "E|\"The VXO must close at least 10% above its 10-day moving average or trade at least 12% above its 10-day moving average intraday.\"",
              "E|\"Buy 2 units of the ETF with the lowest ReIS rating.\"",
              "X|\"Exit when the VXO closes below its 10-day moving average.\""],
            claim("142", "75.35%", "+1.92%", "", "Scenario #4, 1/1/1996-6/14/2004 (p.52)")),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "rbhetf_s1" => ("rbhetf_money_flow", "Hanna ETF Money Flow", "Scenario 1"),
        "rbhetf_s2" => ("rbhetf_money_flow", "Hanna ETF Money Flow", "Scenario 2"),
        "rbhetf_s3" => ("rbhetf_money_flow", "Hanna ETF Money Flow", "Scenario 3"),
        "rbhetf_s4" => ("rbhetf_money_flow", "Hanna ETF Money Flow", "Scenario 4"),
        _ => return None,
    })
}
pub const IDS: &[&str] = &["rbhetf_s1", "rbhetf_s2", "rbhetf_s3", "rbhetf_s4"];
pub fn is_spread(id: &str) -> bool { IDS.contains(&id) }
/// The NSE indices ranked by ReIS (the first is the S&P 500 / SPY stand-in, the run's own ticker); the others are loaded as `IDX.<ticker>.Close` series.
pub const UNIVERSE: &[&str] = &["NIFTY 50", "NIFTYBANK", "NIFTYIT", "NIFTYMIDCAP100", "NIFTYMIDCAPSELECT"];
pub fn idx_key(t: &str) -> String { format!("IDX.{t}.Close") }
/// R4 #922 (2): the book-market run on S&P 500 Index (Norgate $SPX). p.14's other seven indices, in the page's order (series of futures::INDEX_SERIES).
pub const US_UNIVERSE: &[&str] = &["RUSSELL_2000", "NASDAQ_100", "DJ_INDUSTRIAL", "PHLX_SEMI", "ARCA_DRUG", "ARCA_BIOTECH", "SP_MIDCAP400"];
/// First bar on which all eight book indices and the VXO exist (SOX and BTK start 5 Mar 1997).
pub fn us_start(x: &Ctx) -> Option<usize> {
    let mut s: Vec<&[f64]> = US_UNIVERSE.iter().map(|n| x.series(n)).collect::<Option<_>>()?;
    s.push(x.series("VXO_OHLC.Close")?);
    spread::joint(&s).first().copied()
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    is_spread(id).then(|| vec![p("tiers", "Scale-in tranches (the book: 3)", 3., 1., 5., 1.), p("lookback", "Look-back days for the Measured Period (the book: 3)", 3., 1., 10., 1.), p("fill", "Fill: 0 = the signal close (p.20: the close decides and fills at once), 1 = the next close [Not from the book]", 0., 0., 1., 1.)])
}
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

/// Spread positions of the four scenarios (None = not one of them; Err = not on this context or data missing). One position per
/// episode: its P&L is the sum of the tranches' returns (each on its own gross exposure) times 1/tiers; s0 = 1.
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<Pos>, String>> {
    if !is_spread(id) { return None; }
    Some(episodes(id, x, from, to, p))
}

fn episodes(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<Pos>, String> {
    let us = x.r.first().is_some_and(|r| r.ticker == crate::futures::SPX_TICKER); // the book's own market
    let miss = || "needs_data: the index closes and volatility index of the Hanna basket are not loaded on this context (NIFTY 50 with India VIX, or S&P 500 Index with the VXO)".to_string();
    if !us && x.r.first().map_or(true, |r| r.ticker != UNIVERSE[0]) { return Err("not_testable: the Hanna basket runs only on S&P 500 Index (Norgate $SPX) and on the NIFTY 50 calendar (NIFTY 50 stands for the S&P 500)".into()); }
    let schema = params(id).ok_or_else(miss)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let (tiers, lb) = (g("tiers").round().max(1.) as usize, g("lookback").round().max(1.) as usize);
    let mut cl: Vec<&[f64]> = vec![&x.c[..]];
    if us { for n in US_UNIVERSE { cl.push(x.series(n).ok_or_else(miss)?); } } else { for t in &UNIVERSE[1..] { cl.push(x.series(&idx_key(t)).ok_or_else(miss)?); } }
    let vix = if us { "VXO_OHLC" } else { "VIX" };
    let v = |f: &str| x.series(&format!("{vix}.{f}")).ok_or_else(miss);
    let (vc, vh, vl) = (v("Close")?, v("High")?, v("Low")?);
    // US: the averages and the Measured Period run on the S&P's and the VXO's own bars, so they are warm on 5 Mar 1997
    let mut all: Vec<&[f64]> = if us { vec![&x.c[..]] } else { cl.clone() };
    all.extend([vc, vh, vl]);
    let j = spread::joint(&all);
    let m = j.len();
    let sma200 = |t: usize| (t >= 199).then(|| j[t - 199..=t].iter().map(|&b| x.c[b]).sum::<f64>() / 200.);
    let vma = |t: usize| (t >= 9).then(|| j[t - 9..=t].iter().map(|&b| vc[b]).sum::<f64>() / 10.);
    let mut mp = vec![0usize; m];
    let mut up = true;
    for t in lb..m {
        let (a, b0) = (x.c[j[t]], x.c[j[t - lb]]);
        let new_up = if a > b0 { true } else if a < b0 { false } else { up };
        mp[t] = if t == lb || new_up != up { 3 } else { mp[t - 1] + 1 };
        up = new_up;
    }
    let fill = (g("fill").round() > 0.5) as usize;
    let reis = |t: usize| -> Option<Vec<f64>> { let k = mp[t]; if k < 1 || t < k { return None; } let v: Vec<f64> = cl.iter().map(|c| c[j[t]] / c[j[t - k]] - 1.).collect(); v.iter().all(|z| z.is_finite()).then_some(v) };
    let pick = |v: &[f64], hi: bool| -> usize { let mut b = 0; for (i, &z) in v.iter().enumerate() { if (hi && z > v[b]) || (!hi && z < v[b]) { b = i; } } b };
    let mut out: Vec<Pos> = vec![];
    type Tranches = Vec<(usize, Vec<(usize, f64)>)>; // (entry bar, [(universe index, qty)])
    let finish = |legs_of: &Tranches, x_i: usize, reason: String, open: bool, out: &mut Vec<Pos>| {
        let e0 = legs_of[0].0;
        let mut pnl = vec![0.; x_i - e0 + 1];
        for (e, lg) in legs_of.iter() {
            // book run: equal money per unit (p.50, $16,666.67 a unit), so a leg is q / entry price; India keeps its published one-index-unit legs
            let legs: Vec<Leg> = lg.iter().map(|&(u, q)| Leg { qty: if us { q / cl[u][*e] } else { q }, px: cl[u], base: cl[u], mult: 1. }).collect();
            let Some(ps) = spread::position(&legs, 1., *e, x_i, String::new(), false) else { eprintln!("rbhetf: episode entered at bar {e0} dropped, a leg price is missing"); return; };
            for k in *e..=x_i { pnl[k - e0] += ps.pnl[k - *e] / ps.s0 / tiers as f64; }
        }
        out.push(Pos { dir: 1., s0: 1., entry_i: e0, exit_i: x_i, pnl, reason, open });
    };
    // The book (p.24-25, 48) has one portfolio of three tranches, so its four scenarios are run together and each card keeps its own
    // trades; the India run keeps the limit per card, as published.
    let id_one = [id];
    let sims: &[&str] = if us { IDS } else { &id_one };
    let mut open: Vec<Tranches> = vec![vec![]; sims.len()];
    let low = |s: &str| s == "rbhetf_s1" || s == "rbhetf_s3";
    let mut last = 0;
    for t in 0..m {
        let b = j[t];
        if b < from || b > to { continue; }
        last = t;
        let Some(ma) = vma(t) else { continue };
        let mut exited = vec![false; sims.len()];
        for (n, &s) in sims.iter().enumerate() {
            if open[n].is_empty() || !(if low(s) { vc[b] > ma } else { vc[b] < ma }) { continue; }
            // the next close: the exit fills one bar later; with no later bar in the window the position stays open
            if t + fill >= m || j[t + fill] > to { continue; }
            if s == id { finish(&open[n], j[t + fill], format!("{} closed {} its 10-day average", if us { "VXO" } else { "India VIX" }, if low(s) { "above" } else { "below" }), false, &mut out); }
            open[n].clear();
            exited[n] = true;
        }
        let Some(sm) = sma200(t) else { continue };
        for (n, &s) in sims.iter().enumerate() {
            let trig = if low(s) { vc[b] <= 0.90 * ma || vl[b] <= 0.88 * ma } else { vc[b] >= 1.10 * ma || vh[b] >= 1.12 * ma };
            let regime = if s == "rbhetf_s1" || s == "rbhetf_s2" { x.c[b] < sm } else { x.c[b] > sm };
            let used = if us { open.iter().map(Vec::len).sum() } else { open[n].len() };
            // R4 #922 addendum choice 4 (US): an intraday trigger on a day that closes across the average enters at that close, also when
            // that close has just ended the scenario's position. The India run keeps its published rule: no entry on an exit day.
            if !trig || !regime || used >= tiers || (exited[n] && !us) || t + fill >= m || j[t + fill] > to { continue; }
            if let Some(r) = reis(t) {
                let (lo, hi) = (pick(&r, false), pick(&r, true));
                let lg = match s { "rbhetf_s1" | "rbhetf_s3" => vec![(0, -1.), (lo, 1.)], "rbhetf_s2" => vec![(hi, -1.), (lo, 1.)], _ => vec![(lo, 2.)] };
                open[n].push((j[t + fill], lg));
            }
        }
    }
    for (n, &s) in sims.iter().enumerate() {
        if s == id && !open[n].is_empty() && j[last] > open[n][0].0 { finish(&open[n], j[last], "open".into(), true, &mut out); }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn book_run_shares_three_tranches_and_puts_equal_money_in_each_leg() {
        // S&P below its 200-day average; S2 triggers on bar 210 (intraday only: enters at that close, choice 4), S1 on 211-213
        let n = 216;
        let rows: Vec<crate::Row> = (0..n).map(|i| { let c = if i < 200 { 200. } else { 100. }; crate::Row { ticker: crate::futures::SPX_TICKER.into(), date: format!("d{i:03}"), open: c, high: c, low: c, close: c, volume: None } }).collect();
        let mut x = Ctx::new(&rows, &rows, &[]);
        for (k, name) in US_UNIVERSE.iter().enumerate() {
            let mut v = vec![50.; n]; if k == 0 { for z in &mut v[214..] { *z = 55.; } } // the lowest-ReIS pick (index 0 = S&P ties) gains on the exit day
            x.extra.insert((*name).into(), v);
        }
        let (mut c, mut h, mut l) = (vec![20.; n], vec![20.; n], vec![20.; n]);
        c[210] = 19.; h[210] = 25.; l[210] = 19.; // S2: 25 >= 1.12 x average, close below it
        for i in 211..214 { c[i] = 15.; h[i] = 15.; l[i] = 15.; } // S1 low stretch; ends S2 on 211
        c[214] = 30.; h[214] = 30.; l[214] = 30.; // closes above the average: S1 exits
        for (f, v) in [("Close", c), ("High", h), ("Low", l)] { x.extra.insert(format!("VXO_OHLC.{f}"), v); }
        let p = params("rbhetf_s1").unwrap().iter().map(|d| (d.key.to_string(), d.def)).collect::<Params>();
        let s2 = episodes("rbhetf_s2", &x, 0, n - 1, &p).unwrap();
        assert_eq!((s2[0].entry_i, s2[0].exit_i), (210, 211));
        let s1 = episodes("rbhetf_s1", &x, 0, n - 1, &p).unwrap();
        assert_eq!((s1[0].entry_i, s1[0].exit_i), (211, 214)); // exit of S2 on 211 frees the slot for S1's first tranche
        assert_eq!((s2.len(), s2[1].entry_i), (2, 214)); // a new S2 trigger on the bar S1 leaves
    }
}
