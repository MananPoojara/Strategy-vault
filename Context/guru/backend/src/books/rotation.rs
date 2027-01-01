//! Rotation / ranking rules across several actual ETFs (lane K28, 3 Nov 2026, decision #169 item 3).
//! The engine runs one ticker per request; these rules hold several ETFs at once, so they run on the SPY calendar
//! (SPY supplies the dates and the buy-and-hold benchmark) and read the other ETFs' own daily rows from the price file
//! the engine already loaded (`PRELOADED`, set once by main). Each position is valued every day at its own ETF's close,
//! through the existing multi-position account shape (`options::Account`, with its own model/basis text).
//! The rule definitions live in their books (stv7, fbrs, fgtofd in fontanills.rs, alpha); the rankings are here.
//! Independent check: authors/titles-1030/K28w/k28_ref.py (0 mismatches on every holding and trade).
use crate::connors::{Ctx, Leg, Params, Trade};
use crate::Row;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Every row of the engine's own price file (us_data.csv / idx_data.csv), set once at start-up.
pub static PRELOADED: OnceLock<&'static BTreeMap<String, Vec<Row>>> = OnceLock::new();

/// Unadjusted futures closes (ticker -> date -> close), set once by main beside PRELOADED.
pub static RAW_CLOSE: OnceLock<BTreeMap<String, BTreeMap<String, f64>>> = OnceLock::new();

pub const IDS: &[&str] = &["cgtdd_rel_strength", "kbttm_rotation", "kbttm_tlt_shy", "dvetf_basic_rotation", "dvetf_style_weekly", "dvetf_style_index", "dvetf_style_bond", "dvetf_style_intl", "dvetf_ishares_sectors_rs", "dvetf_sector_1y", "ggth_futures_mom", "fzhci_xsmom", "hbqts_rotation", "hbiab_sector_portfolio", "rubpi_floor0", "ggeai_cppi", "alpha_dyn_treasuries", "alpha_rising_assets", "fbrs_combo_top3", "fgitc_rotation", "fgtofd_sector_tilt", "kfgei_alloc_combined",
    "kfgei_alloc_corr", "kfgei_alloc_rar", "kfgei_alloc_vol", "stv7_bull_someplace", "stv7_sell_in_may", "sglr_jan_small", "maetf_growth_value", "maetf_ultimate", "maetf_small_large", "maetf_eafe_sp", "ftfed_small_large", "gadm_gem", "gadm_abs_sp500", "gadm_rel_acwi", "gadm_ma10_sp500", "gadm_appb_abs", "iaa_simpleton", "fkpp_permanent", "fkpp_permanent_yearly", "mwusmg_401k_rotation", "mwusmg_best_alpha", "gaa_6040", "fasi_6040", "bgii_5050", "vinphf_top2", "vinphf_sma200", "vinphf_swensen", "apbtm3m_top2", "apbtm3m_definitive", "rbmm_all_seasons", "cisr_7twelve", "jfm_model_portfolios", "pnf_rs_pair", "pnf_rs_columns", "pnf_rs_matrix", "ddiv_portfolios", "bkmei_age_mix", "tywew_sector_sma50", "bkmess_age_mix", "bkmess_safety_first", "hpifd_small_value", "bkmess_70_20_10"]; // + lane K2 (R4 #1046, D051140): point-and-figure relative-strength switches; + lane K1 (22 Dec 2026, D057201): the Armstrong 60/40 (SPY and AGG, yearly rebalance) + lane K1 (22 Dec 2026, D017647): the Faber 60/40 benchmark (SPY and IEF, monthly rebalance) + lane K2 (21 Dec 2026, D044366): Weiss 401(k) rotation over SPY / QQQ / IWM / EFA / AGG and a DTB3 bill index + lane K5 (21 Dec 2026, D016257): the Permanent Portfolio (SPY, TLT, GLD and a DTB3 bill index) + lane K4 (17 Dec 2026, D039034): the ACWI and 10-month-average cards of the same book; + lane K5 (15 Dec 2026, R4 #340: SPY / EFA / AGG price ETFs and DTB3 stand in for the total-return indexes and the bill) + lane D1 pass 2 (R4 #340: IWM / SPY and EFA / SPY stand in for the Russell and EAFE indexes) + lane K54 (decision #229 (5), (10))
pub fn is_rotation(id: &str) -> bool { IDS.contains(&id) }
pub const ANCHOR: &str = "SPY";
pub const SECTORS: &[&str] = &["XLB", "XLE", "XLF", "XLI", "XLK", "XLP", "XLU", "XLV", "XLY"];
pub const RISING: &[&str] = &["SPY", "IWM", "QQQ", "EFA", "EEM", "VNQ", "LQD", "GLD", "SHY", "IEF", "TLT", "AGG"];
pub const TREASURY: &[&str] = &["IEI", "IEF", "TLH", "TLT"];
/// Fontanills, The Index Trading Course p.251 Table 11.8 "ETFs by Country": all 20, every one in the US price file (lane K54).
pub const COUNTRIES: &[&str] = &["EWA", "EWC", "EWD", "EWG", "EWH", "EWI", "EWJ", "EWK", "EWL", "EWM", "EWN", "EWO", "EWP", "EWQ", "EWS", "EWT", "EWU", "EWW", "EWY", "EWZ"];
/// Vivanti & Kaufman ch.7: the United States, Japan and Germany in US dollars; their US-listed funds DIA, EWJ, EWG (labelled, #229 (5)).
/// The chapter's US market is the Dow (p.220), so the Dow fund DIA, not SPY (R4 #248 (4), lane K61); SPY stays the calendar.
pub const GEI: &[&str] = &["DIA", "EWJ", "EWG"];

pub const MODEL: &str = "rotation_multi_etf_v1";
pub const BASIS: &str = "Rotation account (lane K28). The rule ranks or weights several actual ETFs from the vault's US price file (price-only daily closes and opens, no dividends). SPY supplies only the trading calendar and the buy-and-hold benchmark; the chart's price line is SPY's, while each trade's prices are those of the ETF named in its reason. Positions are valued every day at their own ETF's close; no price is filled in or carried. Rules that keep a holding until it leaves the selection pass a sold holding's proceeds to its replacement; rules that set weights at every rebalance close each position and reopen it at the new weight, so a continuing holding is one trade per rebalance period. Costs: the vault fee and slippage setting is charged per side on each position (0 by default). No rotation is run before every ETF of the universe has the history the ranking needs.";
pub const SLOTS_BASIS: &str = "Slot account (lane K1). Each actual ETF from the vault's US price file (price-only daily closes, no dividends) is bought and sold on its own signal; at most 3 are held, each funded with a third of equity, and a buy is passed when there is no free slot or not enough cash. SPY supplies only the trading calendar and the buy-and-hold benchmark; the chart's price line is SPY's, while each trade's prices are those of the ETF named in its reason. Positions are valued every day at their own ETF's close; no price is filled in or carried. Costs: the vault fee and slippage setting is charged per side on each position (0 by default). An ETF gives no signal before it has 21 closes.";

/// Closes and opens of the universe aligned to the anchor's dates (NaN where the ETF has no bar that day).
struct U { names: Vec<&'static str>, o: Vec<Vec<f64>>, c: Vec<Vec<f64>> }
fn universe(x: &Ctx, data: &BTreeMap<String, Vec<Row>>, names: &[&'static str]) -> Result<U, String> {
    let (mut o, mut c) = (vec![], vec![]);
    for n in names {
        if *n == BILLS { let b = bills(x).ok_or("needs_data: the bill leg needs the FRED DTB3 series, which is not loaded")?; o.push(b.clone()); c.push(b); continue; }
        // lane K4: a fund absent from the price file may come as the extra series ETF_<T>.Open / .Close (books/vinphf.rs)
        if !data.contains_key(*n) {
            if let (Some(eo), Some(ec)) = (x.extra.get(&format!("ETF_{n}.Open")), x.extra.get(&format!("ETF_{n}.Close"))) { o.push(eo.clone()); c.push(ec.clone()); continue; }
            // lane K5 (kbttm): an index held as a close-only series (XOI_INDEX, PHLX_UTILITY)
            if let Some(v) = x.extra.get(*n) { o.push(v.clone()); c.push(v.clone()); continue; }
        }
        let rows = data.get(*n).ok_or_else(|| format!("needs_data: the rotation universe needs {n}, which is not in the loaded price file"))?;
        let m: BTreeMap<&str, &Row> = rows.iter().map(|r| (r.date.as_str(), r)).collect();
        o.push(x.r.iter().map(|r| m.get(r.date.as_str()).map_or(f64::NAN, |v| v.open)).collect());
        c.push(x.r.iter().map(|r| m.get(r.date.as_str()).map_or(f64::NAN, |v| v.close)).collect());
    }
    Ok(U { names: names.to_vec(), o, c })
}
/// Synthetic 3-month bill index (declared adaptation, D016257): 100 on the first bar, then each bar compounds the DTB3 print known before the previous close,
/// simple annual rate on actual/360 over the calendar days between the two bars. NaN until a print exists. Open = close (cash has no open).
const BILLS: &str = "TBILL";
pub(crate) fn bills(x: &Ctx) -> Option<Vec<f64>> {
    let tb = x.extra.get("DTB3")?;
    let mut v = vec![f64::NAN; x.r.len()];
    if v.is_empty() { return Some(v); }
    v[0] = 100.;
    for k in 1..x.r.len() {
        let r = (k.saturating_sub(9)..k - 1).rev().map(|i| tb[i]).find(|r| r.is_finite());
        // no print yet (the first bars of the file): the index stays flat
        v[k] = v[k - 1] * (1. + r.unwrap_or(0.) / 100. * (crate::day_number(&x.r[k].date) - crate::day_number(&x.r[k - 1].date)) as f64 / 360.);
    }
    Some(v)
}
fn ok(v: f64) -> bool { v.is_finite() && v > 0. }
impl U {
    fn all(&self, ks: &[usize]) -> bool { self.c.iter().all(|c| ks.iter().all(|&k| ok(c[k]))) }
    /// asset indices sorted by score, best first; ties by ticker
    fn rank(&self, score: &[f64]) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.names.len()).collect();
        v.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(self.names[a].cmp(self.names[b])));
        v
    }
}

/// A rebalance at bar k (at the open or the close): hold these assets (weights used only in reweight mode).
struct Ev { k: usize, open: bool, hold: Vec<(usize, f64)>, why: String }

/// Appel's 10% rule on (bar, growth/value ratio) month ends: (bar, 0 growth / 1 value, ratio, the trough or peak it moved off; None at the start).
fn growth_value_switches(m: &[(usize, f64)]) -> Vec<(usize, usize, f64, Option<f64>)> {
    let (mut out, mut held, mut ext) = (vec![], 1, f64::NAN);
    for &(k, r) in m {
        if out.is_empty() { out.push((k, held, r, None)); ext = r; continue; }
        ext = if held == 1 { ext.min(r) } else { ext.max(r) };
        if (held == 1 && r >= ext * 1.1) || (held == 0 && r <= ext * 0.9) { out.push((k, 1 - held, r, Some(ext))); held = 1 - held; ext = r; }
    }
    out
}

fn month_end(x: &Ctx, k: usize) -> bool { k + 1 < x.r.len() && x.r[k].date[..7] != x.r[k + 1].date[..7] }
fn year_end(x: &Ctx, k: usize) -> bool { k + 1 < x.r.len() && x.r[k].date[..4] != x.r[k + 1].date[..4] }
fn sd(v: &[f64]) -> f64 { let m = v.iter().sum::<f64>() / v.len() as f64; (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt() }
fn corr(a: &[f64], b: &[f64]) -> f64 {
    let (ma, mb) = (a.iter().sum::<f64>() / a.len() as f64, b.iter().sum::<f64>() / b.len() as f64);
    let cov: f64 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
    cov / (a.iter().map(|x| (x - ma).powi(2)).sum::<f64>() * b.iter().map(|y| (y - mb).powi(2)).sum::<f64>()).sqrt()
}
/// First index of the smallest (largest when `max`) finite value; NaN never wins; ties keep the earlier market (US, Japan, Germany).
fn pick(v: &[f64], max: bool) -> Option<usize> {
    (0..v.len()).filter(|&a| v[a].is_finite()).fold(None, |b: Option<usize>, a| match b { Some(b) if (if max { v[a] <= v[b] } else { v[a] >= v[b] }) => Some(b), _ => Some(a) })
}
fn week(x: &Ctx, k: usize) -> i64 { (crate::day_number(&x.r[k].date) + 3).div_euclid(7) } // Monday-based weeks
fn week_end(x: &Ctx, k: usize) -> bool { k + 1 < x.r.len() && week(x, k) != week(x, k + 1) }
/// The bars that hold each week's Tuesday close (Monday's when the market is closed on Tuesday).
pub(crate) fn tuesdays(days: &[i64]) -> Vec<usize> {
    let (week, wd) = (|k: usize| (days[k] + 3).div_euclid(7), |k: usize| (days[k] + 3).rem_euclid(7));
    (0..days.len()).filter(|&k| wd(k) == 1 || (wd(k) == 0 && k + 1 < days.len() && (week(k + 1) != week(k) || wd(k + 1) > 1))).collect()
}
fn ret(c: &[f64], k: usize, n: usize) -> f64 { c[k] / c[k - n] - 1. }
fn pct(v: f64) -> String { format!("{:+.2}%", v * 100.) }

/// The rule's rebalances for bars from..=to, and whether it keeps holdings until they leave (true) or reweights (false).
fn events(id: &str, x: &Ctx, u: &U, from: usize, to: usize, p: &Params) -> (Vec<Ev>, bool) {
    let n = x.r.len();
    let mut ev = vec![];
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k)).collect();
    let name = |a: usize| u.names[a];
    match id {
        "kbttm_tlt_shy" => {
            // TLT's own 32-day close Donchian, traded on the next close; nothing before its first signal
            let st = super::kbttm::donchian_state(&u.c[0], 32);
            let mut last = 0i8;
            for k in from..=to {
                let s = if k > 0 { st[k - 1] } else { 0 };
                if s == 0 || s == last { continue; }
                let hold = usize::from(s != 1);
                if !u.c[hold][k].is_finite() { continue; }
                last = s;
                ev.push(Ev { k, open: false, hold: vec![(hold, 1.)], why: format!("TLT 32-day close Donchian turned {}", if s == 1 { "up" } else { "down" }) });
            }
            (ev, true)
        }
        "kbttm_rotation" => {
            // signals on the second series, traded on the next close; a standing signal is taken on the first day (#933)
            let (mix, st) = (p.get("mix").copied().unwrap_or(0.).round() as i64, super::kbttm::donchian_state(&u.c[1], p.get("n").copied().unwrap_or(32.).round().max(2.) as usize));
            let mut last = None;
            for k in from..=to {
                let up = k > 0 && st[k - 1] == 1;
                if last == Some(up) { continue; }
                last = Some(up);
                let hold = match mix {
                    1 => if up { vec![(0, 0.5), (1, 0.5)] } else { vec![(0, 0.5)] },
                    2 => vec![(0, if up { 1. } else { 0.25 })],
                    _ => vec![(usize::from(up), 1.)],
                };
                if hold.iter().any(|&(a, _)| !u.c[a][k].is_finite()) { last = None; continue; } // not listed yet: stay out
                let why = if up { format!("{} closed above its highest close of the band days", name(1)) } else { format!("no buy signal in force on {}", name(1)) };
                ev.push(Ev { k, open: false, hold, why });
            }
            (ev, mix != 2)
        }
        "vinphf_top2" | "vinphf_sma200" | "vinphf_swensen" => {
            let next = p.get("fill").copied().unwrap_or(0.) >= 0.5;
            let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
            for (k, hold) in super::vinphf::decisions(id, &dates, &u.c) {
                if next && k + 1 >= n { continue; }
                let w = 1. / hold.len() as f64;
                let why = match id { "vinphf_top2" => "one of the two best of the previous quarter", "vinphf_swensen" => "rebalanced to the fixed weight at the quarter date", _ => "above its 200-day average at the quarter date" };
                let weight = |a: usize| if id == "vinphf_swensen" { super::vinphf::WEIGHTS[a] } else { w };
                ev.push(Ev { k: if next { k + 1 } else { k }, open: next, hold: hold.into_iter().map(|a| (a, weight(a))).collect(), why: why.into() });
            }
            (ev, false)
        }
        "bkmess_safety_first" => {
            let next = p.get("fill").copied().unwrap_or(0.) >= 0.5;
            let get = |key, def: f64| p.get(key).copied().unwrap_or(def);
            let listed: Vec<usize> = (from..n).filter(|&k| u.all(&[k])).collect();
            let checks: Vec<usize> = listed.first().copied().into_iter().chain(listed.iter().skip(1).copied().filter(|&k| month_end(x, k))).collect();
            for (k, w) in super::fixmix::safety_first(&u.c[0], &u.c[1], &checks, get("base", 0.6), get("floor", 0.8), get("band", 0.25)) {
                if next && k + 1 >= n { continue; }
                let hold = [(0, w), (1, 1. - w)].into_iter().filter(|h| h.1 > 0.).collect();
                ev.push(Ev { k: if next { k + 1 } else { k }, open: next, hold, why: "stock share set by the distance to the floor".into() });
            }
            (ev, false)
        }
        "rbmm_all_seasons" | "cisr_7twelve" | "jfm_model_portfolios" | "ddiv_portfolios" | "bkmei_age_mix" | "bkmess_age_mix" | "hpifd_small_value" | "bkmess_70_20_10" => {
            let next = p.get("fill").copied().unwrap_or(0.) >= 0.5;
            let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
            let w = match id { "ddiv_portfolios" => super::ddiv::weights(p), "bkmei_age_mix" => super::bkmei_mix::weights(p), _ => super::fixmix::weights(id, p) };
            let mut dec = super::fixmix::decisions(&dates, |k| u.all(&[k]), from);
            if p.get("band").copied().unwrap_or(0.) >= 0.5 { dec = super::fixmix::banded(dec, &w, &u.c); }
            for k in dec {
                if next && k + 1 >= n { continue; }
                ev.push(Ev { k: if next { k + 1 } else { k }, open: next, hold: w.iter().copied().enumerate().filter(|h| h.1 > 0.).collect(), why: "brought to the fixed weight".into() });
            }
            (ev, false)
        }
        "dvetf_basic_rotation" | "dvetf_style_weekly" | "dvetf_style_index" | "dvetf_style_bond" | "dvetf_style_intl" | "dvetf_ishares_sectors_rs" | "dvetf_sector_1y" => {
            let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
            for s in super::dvetf::plan(id, &dates, &u.c, from, to) {
                let why = if s.rebalance { "rebalance" } else { "one of the two held from the relative strength report" };
                ev.push(Ev { k: s.k, open: false, hold: s.hold.into_iter().map(|a| (a, 0.5)).collect(), why: why.into() });
            }
            (ev, true)
        }
        "apbtm3m_top2" => {
            let next = p.get("fill").copied().unwrap_or(0.) >= 0.5;
            let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
            let Some(adj) = super::apbtm3m::FUNDS.iter().map(|t| x.extra.get(&format!("ADJ_{t}")).map(|v| &v[..])).collect::<Option<Vec<_>>>() else { return (ev, false) };
            for (k, hold) in super::apbtm3m::decisions(&dates, &adj) {
                if next && k + 1 >= n { continue; }
                ev.push(Ev { k: if next { k + 1 } else { k }, open: next, hold: hold.into_iter().map(|a| (a, 0.5)).collect(), why: "one of the two best total returns of the quarter".into() });
            }
            (ev, false)
        }
        "apbtm3m_definitive" => {
            let next = p.get("fill").copied().unwrap_or(0.) >= 0.5;
            let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
            let Some(adj) = super::apbtm3m::DEF_FUNDS.iter().map(|t| x.extra.get(&format!("ADJ_{t}")).map(|v| &v[..])).collect::<Option<Vec<_>>>() else { return (ev, false) };
            for (k, hold) in super::apbtm3m::definitive(&dates, &adj) {
                if next && k + 1 >= n { continue; }
                ev.push(Ev { k: if next { k + 1 } else { k }, open: next, hold, why: "held by the Definitive Portfolio's quarterly rules".into() });
            }
            (ev, false)
        }
        // u = [SPY, TBILL]: target weights at each revision (books/rubpi.rs)
        "rubpi_floor0" => {
            let Some(tb) = x.extra.get("DTB3") else { return (ev, false) };
            for (k, w, why) in super::rubpi::events(x, &u.c[0], (!crate::connors::at_close(p)).then(|| (&u.o[0][..], &u.o[1][..])), &u.c[1], tb, from, to, p) {
                let next = !crate::connors::at_close(p);
                let Some(f) = (if next { crate::connors::next_real(x, k, n - 1) } else { Some(k) }) else { continue };
                ev.push(Ev { k: f, open: next, hold: [(0, w), (1, 1. - w)].into_iter().filter(|h| h.1 > 0.).collect(), why });
            }
            (ev, false)
        }
        // u = [SPY, TBILL] (books/gregoriou.rs)
        "ggeai_cppi" => {
            let Some(tb) = x.extra.get("DTB3") else { return (ev, false) };
            let next = !crate::connors::at_close(p);
            for (k, w, why) in super::gregoriou::cppi_events(x, &u.c[0], next.then(|| (&u.o[0][..], &u.o[1][..])), &u.c[1], tb, from, to, p) {
                let Some(f) = (if next { crate::connors::next_real(x, k, x.r.len() - 1) } else { Some(k) }) else { continue };
                ev.push(Ev { k: f, open: next, hold: [(0, w), (1, 1. - w)].into_iter().filter(|h| h.1 > 0.).collect(), why });
            }
            (ev, false)
        }
        // Bandy QTS Fig 15.1 (p.200-201): score -ROC(C,5), only a positive score ranks; hold 2, a holding stays while ranked 5th or better
        "hbqts_rotation" => {
            let next = p.get("next_open").copied().unwrap_or(0.) >= 0.5; // book: Close, delay 0 (pp.36, 65-66, 131)
            let mut held: Vec<usize> = vec![];
            for k in from.max(5)..=to.saturating_sub(next as usize) {
                if !u.all(&[k, k - 5]) { continue; }
                let sc: Vec<f64> = (0..u.names.len()).map(|a| -ret(&u.c[a], k, 5)).collect();
                let order: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a] > 0.).collect();
                let mut want: Vec<usize> = held.iter().copied().filter(|a| order.iter().position(|b| b == a).is_some_and(|r| r < 5)).collect();
                let new: Vec<usize> = order.iter().copied().filter(|a| !want.contains(a)).take(2 - want.len()).collect();
                want.extend(new);
                if want.len() == held.len() && want.iter().all(|a| held.contains(a)) { continue; }
                // a missing next open skips this signal (as fgitc / stv7), it does not refuse the run
                if next && held.iter().chain(&want).any(|&a| !ok(u.o[a][k + 1])) { continue; }
                let why = format!("bought on the 5-day fall to {} ({})", x.r[k].date, want.iter().filter(|a| !held.contains(a)).map(|&a| format!("{} {}", name(a), pct(-sc[a]))).collect::<Vec<_>>().join(", "));
                ev.push(Ev { k: k + next as usize, open: next, hold: want.iter().map(|&a| (a, 0.5)).collect(), why });
                held = want;
            }
            (ev, true)
        }
        "stv7_sell_in_may" => {
            // u = [SPY, XLP or XLV]: buy the sector at April's last close, SPY at October's last close
            for &k in &me {
                let m = &x.r[k].date[5..7];
                if (m == "04" || m == "10") && u.all(&[k]) {
                    let a = if m == "04" { 1 } else { 0 };
                    ev.push(Ev { k, open: false, hold: vec![(a, 1.)], why: format!("{} held {}", name(a), if a == 1 { "May-October (bought at April's last close)" } else { "November-April (bought at October's last close)" }) });
                }
            }
            (ev, true)
        }
        "sglr_jan_small" => {
            // u = [IWM, SPY]: IWM from December's last close, SPY from January's last close
            for &k in &me {
                let m = &x.r[k].date[5..7];
                if (m == "12" || m == "01") && u.all(&[k]) {
                    let a = if m == "12" { 0 } else { 1 };
                    ev.push(Ev { k, open: false, hold: vec![(a, 1.)], why: format!("{} held {}", name(a), if a == 0 { "for January (bought at December's last close)" } else { "February-December (bought at January's last close)" }) });
                }
            }
            (ev, true)
        }
        "maetf_small_large" => {
            // u = [IWM, SPY]: on each year's last trading day hold whichever returned more over that calendar year, for the next year
            let ye: Vec<usize> = (0..n).filter(|&k| year_end(x, k)).collect();
            for j in 1..ye.len() {
                let (k, b) = (ye[j], ye[j - 1]);
                if !u.all(&[k, b]) { continue; }
                let (r0, r1) = (ret(&u.c[0], k, k - b), ret(&u.c[1], k, k - b));
                let a = if r0 > r1 { 0 } else { 1 };
                ev.push(Ev { k, open: false, hold: vec![(a, 1.)], why: format!("{} returned more in {} (IWM {}, SPY {}); held the next calendar year", name(a), &x.r[k].date[..4], pct(r0), pct(r1)) });
            }
            (ev, true)
        }
        "ftfed_small_large" => {
            // u = [IWM, SPY]. Roberts 'Follow the Fed' standard strategy: at month t, T-bill-12m(t) (12 monthly bill returns compounded) below Inflation-12m(t) (CPI 12-month change) = Small, else Large;
            // the signal of month t is applied two months later (the book's revision lag): decided at the last close of month t+1 with the CPI released by then, held from the first open of month t+2
            let (Some(tb), Some(cpi)) = (x.extra.get("DTB3"), x.extra.get("CPIAUCNS_yoy_release")) else { return (ev, true) };
            let rate = |k: usize| (k.saturating_sub(6)..=k).rev().map(|i| tb[i]).find(|v| v.is_finite());
            for j in 11..me.len().saturating_sub(1) {
                let (k, f) = (me[j + 1], me[j + 1] + 1);
                if f >= n || !u.all(&[f]) || !cpi[k].is_finite() { continue; }
                let rs: Vec<Option<f64>> = (j - 11..=j).map(|m| rate(me[m])).collect();
                if rs.iter().any(|r| r.is_none()) { continue; }
                let tb12 = (rs.iter().map(|r| 1. + r.unwrap() / 1200.).product::<f64>() - 1.) * 100.;
                let a = if tb12 < cpi[k] { 0 } else { 1 };
                ev.push(Ev { k: f, open: true, hold: vec![(a, 1.)], why: format!("{} (T-bill-12m {:.2}% {} inflation-12m {:.2}%; month {} signal applied two months later)", if a == 0 { "Small (IWM)" } else { "Large (SPY)" }, tb12, if a == 0 { "below" } else { "at or above" }, cpi[k], &x.r[me[j]].date[..7]) });
            }
            (ev, true)
        }
        "gadm_gem" | "gadm_abs_sp500" | "gadm_abs_acwi" => {
            // Antonacci, Dual Momentum Investing ch.8 (GEM p.101, Table 8.1 p.95). u = [SPY, EFA, AGG] (GEM) or [SPY, AGG]: at each month's last close compare the 12-month returns of SPY and EFA
            // (GEM only), take the better one; hold it if its 12-month return beats the 12 compounded monthly bill returns (DTB3 / 12), else the aggregate bond ETF. R4 #372 (publication timing): each month's bill yield is the DTB3
            // print of the last business day BEFORE the month end (published by then); the decision is made at the month-end close and filled at the open of the SECOND trading day of the next month
            let gem = id == "gadm_gem";
            let acwi = id == "gadm_abs_acwi"; // Table 8.3: hold the ACWI stand-in (half SPY, half EFA) while the S&P 500 beats bills, else the aggregate bond ETF
            let agg = if gem || acwi { 2 } else { 1 };
            let Some(tb) = x.extra.get("DTB3") else { return (ev, true) };
            let rate = |k: usize| (k.saturating_sub(7)..k).rev().map(|i| tb[i]).find(|v| v.is_finite());
            for j in 12..me.len() {
                let (k, b) = (me[j], me[j - 12]);
                let f = k + 2;
                if f >= n || !(ok(u.c[0][k]) && ok(u.c[0][b]) && ok(u.o[agg][f]) && ok(u.o[0][f])) { continue; }
                if (gem || acwi) && !(ok(u.c[1][k]) && ok(u.c[1][b]) && ok(u.o[1][f])) { continue; }
                let rs: Vec<Option<f64>> = (j - 11..=j).map(|m| rate(me[m])).collect();
                if rs.iter().any(|r| r.is_none()) { continue; }
                let tb12 = rs.iter().map(|r| 1. + r.unwrap() / 1200.).product::<f64>() - 1.;
                let r_us = ret(&u.c[0], k, k - b);
                let (a, r) = if gem { let r_ex = ret(&u.c[1], k, k - b); if r_ex > r_us { (1, r_ex) } else { (0, r_us) } } else { (0, r_us) };
                let hold = if r > tb12 { a } else { agg };
                ev.push(Ev { k: f, open: true, hold: if acwi { if r > tb12 { vec![(0, 0.5), (1, 0.5)] } else { vec![(2, 1.)] } } else { vec![(hold, 1.)] }, why: format!("{} held ({}: 12-month {} vs bills {}; decided at the month-end close, filled at the open of the second trading day of the next month)", if acwi && r > tb12 { "SPY + EFA (ACWI stand-in)" } else { name(hold) }, if acwi { "S&P 500".to_string() } else { format!("better of {}", if gem { "SPY and EFA" } else { "SPY" }) }, pct(r), pct(tb12)) });
            }
            (ev, true)
        }
        "mwusmg_401k_rotation" => {
            // Weiss, Ultimate Safe Money Guide Approach 3 (pp.99-101). u = [SPY, QQQ, IWM, EFA, AGG, TBILL]. Beta vs SPY over 756 bars at the last close of the previous year (kept when <= 1.5);
            // each week's last close: keep funds above their 50-day SMA, rank by the 21-bar return, hold 100% in the best; sell when the held fund is not in the top 2 of that list or its close is >5% under
            // the purchase (next-open) price, then buy the new #1 at the next open (a fund sold on the 5% rule that is still #1 is bought again).
            const BETA: usize = 756;
            let beta_ok = |j: usize| -> Option<Vec<bool>> {
                if j < BETA || !u.all(&(j - BETA..=j).collect::<Vec<_>>()) { return None; }
                let r = |a: usize| (j + 1 - BETA..=j).map(|t| u.c[a][t] / u.c[a][t - 1] - 1.).collect::<Vec<f64>>();
                let (m, mb) = (r(0), r(0).iter().sum::<f64>() / BETA as f64);
                let var: f64 = m.iter().map(|v| (v - mb).powi(2)).sum();
                Some((0..u.names.len()).map(|a| { let (ra, ma) = (r(a), r(a).iter().sum::<f64>() / BETA as f64); ra.iter().zip(&m).map(|(x, y)| (x - ma) * (y - mb)).sum::<f64>() / var <= 1.5 }).collect())
            };
            let (mut held, mut year, mut elig) = (None::<(usize, f64)>, "", None::<Vec<bool>>);
            for k in from..=to {
                if year != &x.r[k].date[..4] { year = &x.r[k].date[..4]; elig = (0..k).rev().find(|&j| &x.r[j].date[..4] != year).and_then(beta_ok); }
                let Some(el) = &elig else { continue };
                if !week_end(x, k) || k < 49 || !u.all(&(k - 49..=k).collect::<Vec<_>>()) || !u.o.iter().all(|o| ok(o[k + 1])) { continue; }
                let s: Vec<f64> = u.c.iter().map(|c| ret(c, k, 21)).collect();
                let mut list = u.rank(&s);
                list.retain(|&a| el[a] && u.c[a][k] > u.c[a][k - 49..=k].iter().sum::<f64>() / 50.);
                let sell = match held {
                    None => Some(String::new()),
                    Some((h, bp)) => {
                        let place = list.iter().position(|&a| a == h);
                        if u.c[h][k] / bp - 1. < -0.05 { Some(format!("{} is {} under its purchase price at the Friday close (more than 5% loss); ", name(h), pct(u.c[h][k] / bp - 1.))) }
                        else if place.map_or(true, |q| q >= 2) { Some(format!("{} {}; ", name(h), place.map_or("is out of the list (beta above 1.5 or below its 50-day average)".to_string(), |q| format!("fell to number {}", q + 1)))) }
                        else { None }
                    }
                };
                let Some(sell) = sell else { continue };
                if held.is_none() && list.is_empty() { continue; }
                let hold = list.first().map(|&t| vec![(t, 1.)]).unwrap_or_default();
                let why = match list.first() { Some(&t) => format!("week ending {}: {sell}bought number 1 of {} funds, {} with a 1-month return of {}", x.r[k].date, list.len(), name(t), pct(s[t])), None => format!("week ending {}: {sell}no fund passes the filters", x.r[k].date) };
                held = list.first().map(|&t| (t, u.o[t][k + 1]));
                ev.push(Ev { k: k + 1, open: true, hold, why });
            }
            (ev, false)
        }
        "mwusmg_best_alpha" => {
            // Weiss Approach 4 (pp.104-107): each week end rank by 30-day alpha; two holdings, sold below the top 10% or 5% under the fill price.
            const N: usize = 30;
            let na = u.names.len();
            let spy = u.names.iter().position(|&s| s == ANCHOR).unwrap();
            let last: Vec<usize> = u.c.iter().map(|c| c.iter().rposition(|&v| ok(v)).unwrap_or(0)).collect();
            let reg = |a: usize, k: usize| -> Option<(f64, f64)> {
                if k < N || !(k - N..=k).all(|j| ok(u.c[a][j]) && ok(u.c[spy][j])) { return None; }
                let r = |i: usize| (k + 1 - N..=k).map(|t| u.c[i][t] / u.c[i][t - 1] - 1.).collect::<Vec<f64>>();
                let (y, m) = (r(a), r(spy));
                let (ym, mm) = (y.iter().sum::<f64>() / N as f64, m.iter().sum::<f64>() / N as f64);
                let var: f64 = m.iter().map(|v| (v - mm).powi(2)).sum();
                let beta = y.iter().zip(&m).map(|(a, b)| (a - ym) * (b - mm)).sum::<f64>() / var;
                Some((ym - beta * mm, beta))
            };
            let mut admit: Vec<Option<bool>> = vec![None; na];
            let mut held: Vec<(usize, f64)> = vec![];
            for k in 0..to {
                if !week_end(x, k) { continue; }
                let next = (k + 1..n).find(|&j| week_end(x, j)).unwrap_or(n - 1);
                let mut score = vec![f64::NAN; na];
                for a in 0..na {
                    let Some((alpha, beta)) = reg(a, k) else { continue };
                    let kept = *admit[a].get_or_insert(beta < 1.5);
                    if kept && (last[a] > next || last[a] == n - 1) { score[a] = alpha; }
                }
                if k < from { continue; }
                let mut list = u.rank(&score);
                list.retain(|&a| score[a].is_finite());
                if list.len() < 20 { continue; }
                let mut why = String::new();
                let mut stay = vec![];
                for &(h, bp) in &held {
                    let place = list.iter().position(|&a| a == h);
                    if u.c[h][k] / bp - 1. < -0.05 { why += &format!("{} is {} under its purchase price; ", name(h), pct(u.c[h][k] / bp - 1.)); }
                    else if place.map_or(true, |q| 10 * (q + 1) > list.len()) { why += &format!("{} {}; ", name(h), place.map_or("left the list".to_string(), |q| format!("fell to number {} of {}", q + 1, list.len()))); }
                    else { stay.push((h, bp)); }
                }
                if stay.len() == 2 { continue; }
                let sold = stay.len() < held.len();
                let new: Vec<usize> = list.iter().copied().filter(|&a| !stay.iter().any(|s| s.0 == a) && ok(u.o[a][k + 1])).take(2 - stay.len()).collect();
                let kept: Vec<(usize, f64)> = stay.iter().map(|s| (s.0, 1.)).collect();
                let why = format!("week ending {}: {why}bought {} of {} funds by 30-day alpha", x.r[k].date, new.iter().map(|&a| format!("{} (number {})", name(a), list.iter().position(|&b| b == a).unwrap() + 1)).collect::<Vec<_>>().join(" and "), list.len());
                // sells first, then buys: a fund sold on the 5% rule may be bought again at the same open
                if sold { ev.push(Ev { k: k + 1, open: true, hold: kept.clone(), why: why.clone() }); }
                let w = 1. / new.len() as f64;
                ev.push(Ev { k: k + 1, open: true, hold: kept.into_iter().chain(new.iter().map(|&a| (a, w))).collect(), why });
                held = stay.into_iter().chain(new.iter().map(|&a| (a, u.o[a][k + 1]))).collect();
            }
            (ev, true)
        }
        "fkpp_permanent" | "fkpp_permanent_yearly" => {
            // Harry Browne's Permanent Portfolio (Bauman, Forbidden Knowledge pp.268-271; the _yearly id: Mark Tier, Becoming Rich, pdf p.312, rebalanced every year). u = [SPY, TLT, GLD, TBILL]: 25% each at the first bar all four exist (close fill); at each calendar year's last
            // close, if any holding is >= 35% or <= 15% of the portfolio (_yearly: always), every holding is brought back to 25% (all four closed and reopened at that close), otherwise nothing is done.
            let Some(s) = (from..n).find(|&k| u.all(&[k])) else { return (ev, false) };
            let q = |w: &[f64]| (0..4).map(|a| (a, w[a])).collect::<Vec<_>>();
            ev.push(Ev { k: s, open: false, hold: q(&[0.25; 4]), why: "25% of the portfolio in each of stocks, long bonds, gold and bills (start)".into() });
            let mut b = s;
            for k in s + 1..n {
                if !year_end(x, k) || !u.all(&[k]) { continue; }
                let v: Vec<f64> = (0..4).map(|a| u.c[a][k] / u.c[a][b]).collect();
                let w: Vec<f64> = v.iter().map(|y| y / v.iter().sum::<f64>()).collect();
                let every_year = id == "fkpp_permanent_yearly";
                if every_year || w.iter().any(|&y| y >= 0.35 || y <= 0.15) {
                    let t = |a: usize| format!("{} {:.1}%", name(a), w[a] * 100.);
                    ev.push(Ev { k, open: false, hold: q(&[0.25; 4]), why: format!("year-end check: {}, {}, {}, {} - {}back to 25% each", t(0), t(1), t(2), t(3), if every_year { "yearly rebalance, " } else { "a holding is at 35% or more or 15% or less, " }) });
                    b = k;
                }
            }
            (ev, false)
        }
        "iaa_simpleton" => {
            // Bernstein, The Intelligent Asset Allocator, introduction ('simpleton's portfolio'): u = [SPY, IWM, EFA, SHY], 25% each from the first bar all four exist, brought back to 25% each at every calendar year's last close (all four closed and reopened at that close).
            let Some(s) = (from..n).find(|&k| u.all(&[k])) else { return (ev, false) };
            let q: Vec<(usize, f64)> = (0..4).map(|a| (a, 0.25)).collect();
            ev.push(Ev { k: s, open: false, hold: q.clone(), why: "one quarter each in US large stocks, US small stocks, foreign stocks and a short-term bond fund (start)".into() });
            for k in s + 1..n {
                if year_end(x, k) && u.all(&[k]) { ev.push(Ev { k, open: false, hold: q.clone(), why: "year-end rebalance: the four funds back to equal size (25% each)".into() }); }
            }
            (ev, false)
        }
        "gaa_6040" => {
            // Faber, Global Asset Allocation pp.32-33: u = [SPY, IEF], 60% / 40% from the first bar both exist, brought back to 60/40 at every month's last close (all holdings closed and reopened at that close).
            let Some(s) = (from..n).find(|&k| u.all(&[k])) else { return (ev, false) };
            ev.push(Ev { k: s, open: false, hold: vec![(0, 0.6), (1, 0.4)], why: "60% of the portfolio in stocks and 40% in 10-year Treasuries (start)".into() });
            for &k in me.iter().filter(|&&k| k > s) {
                if u.all(&[k]) { ev.push(Ev { k, open: false, hold: vec![(0, 0.6), (1, 0.4)], why: "month-end rebalance back to 60% stocks / 40% bonds".into() }); }
            }
            (ev, false)
        }
        "bgii_5050" => {
            // Graham, The Intelligent Investor pp.90-91: u = [SPY, IEF], halves once both exist; a close with stocks at 55% or more, or 45% or less, restores the halves at the next open (R4 #469a; fill = 1: that close).
            let Some(s) = (from..n).find(|&k| u.all(&[k])) else { return (ev, false) };
            let next = !crate::connors::at_close(p);
            let q = vec![(0, 0.5), (1, 0.5)];
            let fill = |k: usize| if next { crate::connors::next_real(x, k, n - 1) } else { Some(k) };
            let Some(mut b) = fill(s) else { return (ev, false) };
            ev.push(Ev { k: b, open: next, hold: q.clone(), why: "half of the portfolio in stocks and half in Treasury bonds (start)".into() });
            let calendar = p.get("calendar").is_some_and(|&v| v > 0.5);
            let mut half = crate::books::bgii::half_year(&x.r[b].date);
            for k in s + 1..n {
                if k < b || !u.all(&[k]) { continue; }
                if calendar {
                    let now = crate::books::bgii::half_year(&x.r[k].date);
                    if now != half { half = now; ev.push(Ev { k, open: next, hold: q.clone(), why: "half-yearly restore to halves".into() }); }
                    continue;
                }
                let px = |a: usize| if next { u.o[a][b] } else { u.c[a][b] };
                let (v, w) = (u.c[0][k] / px(0), u.c[1][k] / px(1));
                let share = v / (v + w);
                if share >= 0.55 || share <= 0.45 {
                    let Some(f) = fill(k) else { continue };
                    ev.push(Ev { k: f, open: next, hold: q.clone(), why: format!("stocks at {:.1}% of the portfolio at the close: back to halves", share * 100.) });
                    b = f;
                }
            }
            (ev, false)
        }
        "fasi_6040" => {
            // Armstrong, Investment Strategies for the 21st Century ch.12 p.194: u = [SPY, AGG], 60% / 40% from the first bar both exist, brought back to 60/40 at each calendar year's last close (all holdings closed and reopened at that close).
            let Some(s) = (from..n).find(|&k| u.all(&[k])) else { return (ev, false) };
            ev.push(Ev { k: s, open: false, hold: vec![(0, 0.6), (1, 0.4)], why: "60% of the portfolio in the S&P 500 and 40% in the corporate/government bond index (start)".into() });
            for k in s + 1..n {
                if year_end(x, k) && u.all(&[k]) { ev.push(Ev { k, open: false, hold: vec![(0, 0.6), (1, 0.4)], why: "year-end rebalance back to 60% stocks / 40% bonds".into() }); }
            }
            (ev, false)
        }
        "gadm_appb_abs" => {
            // Antonacci Appendix B pp.148-149. u = [asset, TBILL]; same timing as gadm_gem. EFA's signal uses its dividend-adjusted closes, fills stay on price.
            let adj = if name(0) == "EFA" { x.extra.get("ADJ_EFA").map(|v| &v[..]) } else { Some(&u.c[0][..]) };
            let (Some(tb), Some(sig)) = (x.extra.get("DTB3"), adj) else { return (ev, true) };
            let rate = |k: usize| (k.saturating_sub(7)..k).rev().map(|i| tb[i]).find(|v| v.is_finite());
            for j in 12..me.len() {
                let (k, b) = (me[j], me[j - 12]);
                let f = k + 2;
                if f >= n || !(ok(sig[k]) && ok(sig[b]) && ok(u.o[0][f]) && ok(u.o[1][f])) { continue; }
                let rs: Vec<Option<f64>> = (j - 11..=j).map(|m| rate(me[m])).collect();
                if rs.iter().any(|r| r.is_none()) { continue; }
                let tb12 = rs.iter().map(|r| 1. + r.unwrap() / 1200.).product::<f64>() - 1.;
                let r = sig[k] / sig[b] - 1.;
                let hold = if r > tb12 { 0 } else { 1 };
                ev.push(Ev { k: f, open: true, hold: vec![(hold, 1.)], why: format!("{} held ({} 12-month {} vs bills {}; decided at the month-end close)", name(hold), name(0), pct(r), pct(tb12)) });
            }
            (ev, true)
        }
        "gadm_rel_acwi" => {
            // Antonacci Table 8.3 (p.98): relative momentum applied to ACWI = the stronger of its two components (S&P 500, ACWI ex-U.S.) over the preceding 12 months, re-evaluated monthly. u = [SPY, EFA] (EFA stands for ACWI ex-U.S.)
            for j in 12..me.len() {
                let (k, b) = (me[j], me[j - 12]);
                let f = k + 2;
                if f >= n || !(ok(u.c[0][k]) && ok(u.c[0][b]) && ok(u.c[1][k]) && ok(u.c[1][b]) && ok(u.o[0][f]) && ok(u.o[1][f])) { continue; }
                let (r_us, r_ex) = (ret(&u.c[0], k, k - b), ret(&u.c[1], k, k - b));
                let a = if r_ex > r_us { 1 } else { 0 };
                ev.push(Ev { k: f, open: true, hold: vec![(a, 1.)], why: format!("{} held (12-month SPY {} vs EFA {}; decided at the month-end close, filled at the open of the second trading day of the next month)", name(a), pct(r_us), pct(r_ex)) });
            }
            (ev, true)
        }
        "gadm_ma10_sp500" => {
            // Antonacci Table 9.1 (p.122, Faber's rule): hold the S&P 500 while its month-end price is above its 10-month moving average of month-end prices, else the aggregate bond index. u = [SPY, AGG]
            for j in 9..me.len() {
                let k = me[j];
                let f = k + 2;
                if f >= n || !(ok(u.o[0][f]) && ok(u.o[1][f]) && me[j - 9..=j].iter().all(|&m| ok(u.c[0][m]))) { continue; }
                let ma = me[j - 9..=j].iter().map(|&m| u.c[0][m]).sum::<f64>() / 10.0;
                let a = if u.c[0][k] > ma { 0 } else { 1 };
                ev.push(Ev { k: f, open: true, hold: vec![(a, 1.)], why: format!("{} held (SPY month-end {:.2} {} its 10-month average {:.2}; decided at the month-end close, filled at the open of the second trading day of the next month)", name(a), u.c[0][k], if a == 0 { "above" } else { "at or below" }, ma) });
            }
            (ev, true)
        }
        "maetf_growth_value" => {
            // u = [growth, value]. Signal: month-end ratio of the dividend-adjusted closes; start in value (p.189), 10% off the trough or peak switches
            let (Some(g), Some(v)) = (x.extra.get(&format!("ADJ_{}", name(0))), x.extra.get(&format!("ADJ_{}", name(1)))) else { return (ev, false) };
            let m: Vec<(usize, f64)> = me.iter().filter(|&&k| u.all(&[k]) && g[k].is_finite() && v[k].is_finite()).map(|&k| (k, g[k] / v[k])).collect();
            let sw = growth_value_switches(&m);
            // every month end carries the side in force, so a window opening mid-trend buys it at once
            for &(k, _) in &m {
                let Some(&(_, a, ratio, moved)) = sw.iter().rev().find(|s| s.0 <= k) else { continue };
                let why = match moved { None => format!("{} held: the start, in value", name(a)), Some(e) => format!("{} held: {}/{} total-return ratio {ratio:.4}, 10% off its {} {e:.4}", name(a), name(0), name(1), if a == 0 { "trough" } else { "peak" }) };
                ev.push(Ev { k, open: false, hold: vec![(a, 1.)], why });
            }
            (ev, true)
        }
        "maetf_ultimate" => {
            // u = [AGG, ICF, EFA, SPY, TBILL, IWM, IWF, IWD, IWO, IWN]. The signals are the four separate cards' own events (books/maetf.rs)
            let part = |ks: &[usize]| U { names: ks.iter().map(|&a| u.names[a]).collect(), o: ks.iter().map(|&a| u.o[a].clone()).collect(), c: ks.iter().map(|&a| u.c[a].clone()).collect() };
            let sig = |card: &str, ks: &[usize]| events(card, x, &part(ks), from, to, p).0;
            let (eafe, size, large, small) = (sig("maetf_eafe_sp", &[2, 3]), sig("maetf_small_large", &[5, 3]), sig("maetf_growth_value", &[6, 7]), sig("maetf_growth_value", &[8, 9]));
            let Some(rates) = super::maetf::rate_positions("maetf_composite_rates", x, to) else { return (ev, false) };
            let at = |e: &[Ev], k: usize| e.iter().take_while(|e| e.k <= k).last().map(|e| e.hold[0].0);
            let equity_only = p.get("mix").copied().unwrap_or(0.) >= 0.5;
            // (slot in eafe [EFA, SPY], size [IWM, SPY], large and small [growth, value]) at the close of bar k
            let state = |k: usize| Some((at(&eafe, k)?, at(&size, k)?, at(&large, k)?, at(&small, k)?));
            let target = |(e, s, l, m): (usize, usize, usize, usize), stocks: i8| {
                let world = if e == 0 { 2 } else if stocks == 1 { 3 } else { 4 };
                // growth only when it leads in both pairs (p.228-229)
                let style = if s == 0 { 8 } else { 6 } + usize::from(l == 1 || m == 1);
                if equity_only { vec![1, world, style] } else { vec![0, 1, world, style] }
            };
            let mut held: Vec<usize> = vec![];
            let mut put = |k: usize, open: bool, t: Vec<usize>, held: &mut Vec<usize>| {
                let w = 1. / t.len() as f64;
                let why = format!("{} at {:.0}% each", t.iter().map(|&a| name(a)).collect::<Vec<_>>().join(", "), w * 100.);
                ev.push(Ev { k, open, hold: t.iter().map(|&a| (a, w)).collect(), why });
                *held = t;
            };
            for k in from..=to {
                if !held.is_empty() && rates[k] != rates[k - 1] {
                    if let Some(s) = state(k - 1) { let t = target(s, rates[k]); if t != held { put(k, true, t, &mut held); } }
                }
                let Some(s) = state(k) else { continue };
                let t = target(s, rates[k]);
                if (held.is_empty() && t.iter().all(|&a| ok(u.c[a][k]))) || (!held.is_empty() && (t != held || year_end(x, k))) { put(k, false, t, &mut held); }
            }
            (ev, false)
        }
        "maetf_eafe_sp" => {
            // u = [EFA, SPY]: month-end ratio R = EFA / SPY; start in SPY; to EFA when R is more than 15% above its trough, back to SPY when R is 15% or more below its peak
            let (mut asset, mut ext) = (usize::MAX, 0.0f64);
            for &k in &me {
                if !u.all(&[k]) { continue; }
                let r = u.c[0][k] / u.c[1][k];
                if asset == usize::MAX {
                    (asset, ext) = (1, r);
                    ev.push(Ev { k, open: false, hold: vec![(1, 1.)], why: "start: the S&P 500 (the book's own state from 6/30/2001)".into() });
                } else if asset == 1 {
                    ext = ext.min(r);
                    if r > ext * 1.15 { ev.push(Ev { k, open: false, hold: vec![(0, 1.)], why: format!("the S&P 500 lags EFA by more than 15%: EFA/SPY {r:.4} vs trough {ext:.4}") }); (asset, ext) = (0, r); }
                } else {
                    ext = ext.max(r);
                    if r <= ext * 0.85 { ev.push(Ev { k, open: false, hold: vec![(1, 1.)], why: format!("EFA lags the S&P 500 by 15% or more: EFA/SPY {r:.4} vs peak {ext:.4}") }); (asset, ext) = (1, r); }
                }
            }
            (ev, true)
        }
        "stv7_bull_someplace" => {
            for j in 12..me.len() {
                let (k, b) = (me[j], me[j - 12]);
                if k + 1 >= n || !u.all(&[k, b]) || !u.o.iter().all(|o| ok(o[k + 1])) { continue; }
                let s: Vec<f64> = u.c.iter().map(|c| c[k] / c[b] - 1.).collect();
                let top = u.rank(&s);
                ev.push(Ev { k: k + 1, open: true, hold: top[..3].iter().map(|&a| (a, 1. / 3.)).collect(),
                    why: format!("top 3 by 12-month price change to {}: {}", x.r[k].date, top[..3].iter().map(|&a| format!("{} {}", name(a), pct(s[a]))).collect::<Vec<_>>().join(", ")) });
            }
            (ev, true)
        }
        "fbrs_combo_top3" => {
            let top_n = p.get("top").copied().unwrap_or(3.).round().clamp(1., 9.) as usize;
            let months = p.get("months").copied().unwrap_or(0.).round().clamp(0., 12.) as usize;
            let ms: Vec<usize> = if months == 0 { vec![1, 3, 6, 9, 12] } else { vec![months] };
            for j in 12..me.len() {
                let k = me[j];
                let ks: Vec<usize> = std::iter::once(k).chain(ms.iter().map(|m| me[j - m])).collect();
                if !u.all(&ks) { continue; }
                let s: Vec<f64> = u.c.iter().map(|c| ms.iter().map(|m| c[k] / c[me[j - m]] - 1.).sum::<f64>() / ms.len() as f64).collect();
                let top = u.rank(&s);
                ev.push(Ev { k, open: false, hold: top[..top_n].iter().map(|&a| (a, 1. / top_n as f64)).collect(),
                    why: format!("top {top_n} by {} at {}: {}", if months == 0 { "the 1/3/6/9/12-month average return".to_string() } else { format!("{months}-month return") }, x.r[k].date, top[..top_n].iter().map(|&a| format!("{} {}", name(a), pct(s[a]))).collect::<Vec<_>>().join(", ")) });
            }
            (ev, false)
        }
        "tywew_sector_sma50" => {
            let len = p.get("len").copied().unwrap_or(50.).round().max(2.) as usize;
            for (k, hold) in super::tywew::sector_plan(&u.c, len, from, to) {
                let why = format!("above the {len}-day average at {}: {}", x.r[k].date, if hold.is_empty() { "none".into() } else { hold.iter().map(|&a| name(a)).collect::<Vec<_>>().join(", ") });
                ev.push(Ev { k, open: false, hold: hold.into_iter().map(|a| (a, 1. / 9.)).collect(), why });
            }
            (ev, true)
        }
        "fgtofd_sector_tilt" if p.get("mode").copied().unwrap_or(0.) >= 0.5 => {
            // weekly: long half in the top 14-day ROC sector, short half in the bottom one; traded only when either changes
            let mut held = None;
            for k in from.max(14)..=to {
                if !week_end(x, k) || !u.all(&[k, k - 14]) { continue; }
                let sc: Vec<f64> = u.c.iter().map(|c| ret(c, k, 14)).collect();
                let r = u.rank(&sc);
                let pick = (r[0], r[r.len() - 1]);
                if held != Some(pick) {
                    held = Some(pick);
                    ev.push(Ev { k, open: false, hold: vec![(pick.0, 0.5), (pick.1, -0.5)], why: format!("long {} {} (strongest), short {} {} (weakest) by 14-day ROC", name(pick.0), pct(sc[pick.0]), name(pick.1), pct(sc[pick.1])) });
                }
            }
            (ev, false)
        }
        "fgtofd_sector_tilt" => {
            // SPY 50/200-day SMAs on the anchor's own closes
            let sma = |len: usize, k: usize| if k + 1 >= len { x.c[k + 1 - len..=k].iter().sum::<f64>() / len as f64 } else { f64::NAN };
            let (mut held, mut weak) = (None::<usize>, 0usize);
            for k in from.max(199)..=to {
                let (f, s) = (sma(50, k), sma(200, k));
                let ranks = (k >= 63 && u.all(&[k, k - 63])).then(|| { let sc: Vec<f64> = u.c.iter().map(|c| ret(c, k, 63)).collect(); (u.rank(&sc), sc) });
                if held.is_some() && f < s {
                    ev.push(Ev { k, open: false, hold: vec![], why: "SPY 50-day SMA below the 200-day SMA: bearish, sector position exited".into() });
                    held = None;
                } else if held.is_none() && f > s {
                    if let Some((r, sc)) = &ranks {
                        ev.push(Ev { k, open: false, hold: vec![(r[0], 1.)], why: format!("bullish (SPY 50-day SMA above the 200-day): bought the top 3-month ETF {} {}", name(r[0]), pct(sc[r[0]])) });
                        held = Some(r[0]); weak = 0;
                    }
                } else if let (Some(h), true, Some((r, sc))) = (held, week_end(x, k), &ranks) {
                    let place = r.iter().position(|&a| a == h).unwrap() + 1;
                    weak = if place > 3 { weak + 1 } else { 0 };
                    if weak >= 2 {
                        ev.push(Ev { k, open: false, hold: vec![(r[0], 1.)], why: format!("{} ranked {place} of 9 for a second week: switched to the top 3-month ETF {} {}", name(h), name(r[0]), pct(sc[r[0]])) });
                        held = Some(r[0]); weak = 0;
                    }
                }
            }
            (ev, true)
        }
        "alpha_rising_assets" => {
            for &k in &me {
                if k < 252 || !u.all(&(k - 252..=k).collect::<Vec<_>>()) { continue; }
                let s: Vec<f64> = u.c.iter().map(|c| [21, 63, 126, 252].iter().map(|&m| ret(c, k, m)).sum::<f64>() / 4.).collect();
                let vol: Vec<f64> = u.c.iter().map(|c| {
                    let r: Vec<f64> = (k - 62..=k).map(|t| c[t] / c[t - 1] - 1.).collect();
                    let mu = r.iter().sum::<f64>() / 63.;
                    (r.iter().map(|v| (v - mu).powi(2)).sum::<f64>() / 62.).sqrt()
                }).collect();
                let top = u.rank(&s);
                let inv: f64 = top[..5].iter().map(|&a| 1. / vol[a]).sum();
                ev.push(Ev { k, open: false, hold: top[..5].iter().map(|&a| (a, 1. / vol[a] / inv)).collect(),
                    why: format!("top 5 momentum at {}, weights by inverse 63-day volatility: {}", x.r[k].date, top[..5].iter().map(|&a| format!("{} {:.1}%", name(a), 100. / vol[a] / inv)).collect::<Vec<_>>().join(", ")) });
            }
            (ev, false)
        }
        "alpha_dyn_treasuries" => {
            // u = [IEI, IEF, TLH, TLT]
            for k in (105..n).filter(|&k| week_end(x, k)) {
                if !u.all(&[k, k - 21, k - 42, k - 63, k - 84, k - 105]) { continue; }
                let w: Vec<f64> = (1..4).map(|a| 0.05 * [21, 42, 63, 84, 105].iter().filter(|&&m| ret(&u.c[a], k, m) > 0.).count() as f64).collect();
                let mut hold = vec![(0, 1. - w.iter().sum::<f64>())];
                hold.extend(w.iter().enumerate().map(|(i, &v)| (i + 1, v)));
                hold.retain(|h| h.1 > 1e-12);
                ev.push(Ev { k, open: false, why: format!("week-end weights: {}", hold.iter().map(|&(a, v)| format!("{} {:.0}%", name(a), v * 100.)).collect::<Vec<_>>().join(", ")), hold });
            }
            (ev, false)
        }
        "pnf_rs_pair" | "pnf_rs_columns" | "pnf_rs_matrix" => {
            // Lane K2 (R4 #1046): relative strength = 100 * close A / close B charted in percentage boxes, 3-box reversal,
            // read at each week's last close (books/pnf.rs rs_states). Filled at that close.
            let pct_box = p.get("box").copied().unwrap_or(6.5);
            let funds = if id == "pnf_rs_columns" { SECTORS.len() } else { u.names.len() };
            // Dorsey's Trading Tips p.92: the sector chart is updated once a week with Tuesday's close
            let tue = id == "pnf_rs_columns" && p.get("tuesday").copied().unwrap_or(0.) >= 0.5;
            let days: Vec<usize> = if tue { tuesdays(&x.r.iter().map(|r| crate::day_number(&r.date)).collect::<Vec<_>>()) } else { (0..n).collect() };
            let pick = |c: &[f64]| days.iter().map(|&k| c[k]).collect::<Vec<f64>>();
            let states: Vec<Vec<Vec<(i8, i8)>>> = (0..funds).map(|a| {
                let against: Vec<usize> = match id { "pnf_rs_pair" => vec![1], "pnf_rs_columns" => vec![funds], _ => (0..funds).collect() };
                against.iter().map(|&b| super::pnf::rs_states(&pick(&u.c[a]), &pick(&u.c[b]), pct_box)).collect()
            }).collect();
            let mut held: Vec<usize> = Vec::new();
            // j indexes `states`, k the bar
            for (j, &k) in days.iter().enumerate().filter(|&(_, &k)| (tue || week_end(x, k)) && k >= from) {
                let (hold, why): (Vec<usize>, String) = match id {
                    "pnf_rs_pair" => {
                        let (column, signal) = states[0][0][j];
                        let s = if p.get("read").copied().unwrap_or(0.) >= 0.5 { column } else { signal };
                        if s == 0 { continue; }
                        (vec![usize::from(s < 0)], format!("RS chart {}/{} on {}", name(0), name(1), if s > 0 { "a buy / X" } else { "a sell / O" }))
                    }
                    "pnf_rs_columns" => {
                        let v: Vec<usize> = (0..funds).filter(|&a| states[a][0][j].0 > 0).collect();
                        let why = format!("RS column in X against {}: {}", name(funds), v.iter().map(|&a| name(a)).collect::<Vec<_>>().join(", "));
                        (v, why)
                    }
                    _ => {
                        // wins = RS charts on a buy signal; ties go to the charts in a column of X's
                        let score: Vec<f64> = (0..funds).map(|a| states[a].iter().enumerate().filter(|(b, _)| *b != a).map(|(_, v)| if v[j].1 > 0 { 100. } else { 0. } + if v[j].0 > 0 { 1. } else { 0. }).sum()).collect();
                        if score.iter().all(|&s| s < 100.) { continue; }
                        let mut order: Vec<usize> = (0..funds).collect();
                        order.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(a.cmp(&b)));
                        // declared reading of "loses significant RS": the fund drops out of the top half of the matrix
                        let mut v: Vec<usize> = held.iter().copied().filter(|a| order[..funds / 2].contains(a)).collect();
                        for &a in &order { if v.len() < 5 && !v.contains(&a) { v.push(a); } }
                        let why = format!("matrix of relative strength: {}", v.iter().map(|&a| name(a)).collect::<Vec<_>>().join(", "));
                        (v, why)
                    }
                };
                let mut sorted = hold.clone();
                sorted.sort();
                let mut before = held.clone();
                before.sort();
                if sorted == before { continue; }
                let w = 1. / if id == "pnf_rs_matrix" { 5. } else { hold.len().max(1) as f64 };
                held = hold.clone();
                ev.push(Ev { k, open: false, hold: hold.into_iter().map(|a| (a, w)).collect(), why });
            }
            (ev, id == "pnf_rs_matrix")
        }
        "fgitc_rotation" => {
            // Table 11.8 country ETFs (lane K54): after the month's last close rank the 20 by their 240-trading-day gain; equal
            // fifths in the five with the largest gain, a fifth in cash for each of those five without a positive gain (p.251-252)
            let next = p.get("fill").copied().unwrap_or(0.) >= 0.5;
            for &k in &me {
                if k < 240 || !u.all(&[k, k - 240]) || (next && !u.o.iter().all(|o| ok(o[k + 1]))) { continue; }
                let s: Vec<f64> = u.c.iter().map(|c| ret(c, k, 240)).collect();
                let top: Vec<usize> = u.rank(&s).into_iter().take(5).collect();
                let hold: Vec<(usize, f64)> = top.iter().filter(|&&a| s[a] > 0.).map(|&a| (a, 0.2)).collect();
                let cash = 5 - hold.len();
                ev.push(Ev { k: if next { k + 1 } else { k }, open: next, hold, why: format!("top 5 by 240-day gain to {}: {}{}", x.r[k].date,
                    top.iter().map(|&a| format!("{} {}", name(a), pct(s[a]))).collect::<Vec<_>>().join(", "), if cash > 0 { format!("; {cash} fifth(s) in cash (no positive gain)") } else { String::new() }) });
            }
            (ev, false)
        }
        s if s.starts_with("kfgei_alloc_") => {
            // Vivanti & Kaufman ch.7 (lane K54): at each year's last close, from the last three calendar-year returns (price only, USD
            // funds), set next year's weights; u = [DIA, EWJ, EWG]
            let monthly = p.get("corr").copied().unwrap_or(0.) >= 0.5;
            let ye: Vec<usize> = (0..n).filter(|&k| year_end(x, k)).collect();
            for j in 3..ye.len() {
                let (k, ks) = (ye[j], &ye[j - 3..=j]);
                if !u.all(ks) { continue; }
                let r: Vec<Vec<f64>> = u.c.iter().map(|c| (1..4).map(|q| c[ks[q]] / c[ks[q - 1]] - 1.).collect()).collect();
                let w_one = |best: Option<usize>| -> Option<Vec<f64>> { let b = best?; Some((0..3).map(|a| if a == b { 2. / 3. } else { 1. / 6. }).collect()) };
                let vol = w_one(pick(&r.iter().map(|v| sd(v)).collect::<Vec<_>>(), false));
                let rar = w_one(pick(&r.iter().map(|v| (v.iter().map(|x| 1. + x).product::<f64>().powf(1. / 3.) - 1.) / sd(v)).collect::<Vec<_>>(), true));
                let cr = if monthly {
                    let me36: Vec<usize> = me.iter().copied().filter(|&m| m <= k).collect();
                    (me36.len() >= 37 && u.all(&me36[me36.len() - 37..])).then(|| {
                        let m = &me36[me36.len() - 37..];
                        let mr: Vec<Vec<f64>> = u.c.iter().map(|c| (1..37).map(|q| c[m[q]] / c[m[q - 1]] - 1.).collect()).collect();
                        [f64::NAN, corr(&mr[0], &mr[1]), corr(&mr[0], &mr[2])]
                    })
                } else { Some([f64::NAN, corr(&r[0], &r[1]), corr(&r[0], &r[2])]) };
                let corr_w = cr.and_then(|cv| pick(&cv, false)).map(|b| (0..3).map(|a| if a == 0 { 0.7 } else if a == b { 0.3 } else { 0. }).collect::<Vec<f64>>());
                let w = match id {
                    "kfgei_alloc_vol" => vol,
                    "kfgei_alloc_rar" => rar,
                    "kfgei_alloc_corr" => corr_w,
                    _ => match (vol, rar, corr_w) { (Some(a), Some(b), Some(c)) => Some((0..3).map(|q| (a[q] + b[q] + c[q]) / 3.).collect()), _ => None },
                };
                let Some(w) = w else { continue };
                let yr = |q: usize| &x.r[ks[q]].date[..4];
                ev.push(Ev { k, open: false, hold: (0..3).filter(|&a| w[a] > 0.).map(|a| (a, w[a])).collect(),
                    why: format!("weights for {} from {}-{} yearly returns: {}", yr(3).parse::<i32>().map_or(String::new(), |y| (y + 1).to_string()), yr(1), yr(3),
                        (0..3).map(|a| format!("{} {:.1}%", name(a), 100. * w[a])).collect::<Vec<_>>().join(", ")) });
            }
            (ev, false)
        }
        _ => (ev, true),
    }
}

/// dir -1: a short with its full value reserved in cash (no leverage).
struct Pos { a: usize, i: usize, px: f64, alloc: f64, open_fill: bool, why: String, dir: f64 }

/// Daily account from the rebalances: (trades, allocation at entry, equity per bar from..=to).
/// net (R4 #1239 (2), ggeai_cppi only): a side's cost is paid on the change in each holding, not on a full sell and rebuy.
fn simulate(x: &Ctx, u: &U, ev: &[Ev], keep: bool, slot: f64, from: usize, to: usize, cost: f64, net: bool) -> Result<(Vec<Trade>, Vec<f64>, Vec<f64>), String> {
    let mut ev = ev.iter().filter(|e| e.k >= from && e.k <= to).peekable();
    let (mut cash, mut pos, mut trades, mut alloc, mut eq) = (1.0f64, Vec::<Pos>::new(), vec![], vec![], vec![]);
    let gap = |a: usize, k: usize| format!("needs_data: {} has no price on {} while held; no price is carried or filled in", u.names[a], x.r[k].date);
    // signal_i: the bar whose close decided the exit (the bar before a next-open fill)
    let close = |p: Pos, k: usize, px: f64, at_open: bool, open: bool, why: &str, trades: &mut Vec<Trade>, alloc: &mut Vec<f64>| {
        trades.push(Trade { dir: p.dir, legs: vec![Leg { i: p.i, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: format!("{}: {}; {}", u.names[p.a], p.why, why),
            entry_kind: if p.open_fill && u.names[p.a] != BILLS { "open" } else { "close" }, signal_i: if at_open { k.saturating_sub(1).max(p.i) } else { k }, open, exits: vec![] });
        alloc.push(p.alloc);
        p.alloc * (1. + p.dir * (px / p.px - 1.) - if net { 0. } else { 2. * cost })
    };
    for k in from..=to {
        // a year-end rebalance is two events on one bar: sell all (empty hold), then buy the holdings again
        while let Some(e) = ev.next_if(|e| e.k == k) {
            let px = |a: usize| if e.open { u.o[a][k] } else { u.c[a][k] };
            let wanted: Vec<usize> = e.hold.iter().map(|h| h.0).collect();
            let (go, stay): (Vec<Pos>, Vec<Pos>) = pos.into_iter().partition(|p| !keep || !wanted.contains(&p.a));
            pos = stay;
            let held: Vec<(usize, f64)> = if net { go.iter().map(|p| (p.a, p.alloc * (1. + p.dir * (px(p.a) / p.px - 1.)))).collect() } else { vec![] };
            for p in go {
                let a = p.a;
                if !ok(px(a)) { return Err(gap(a, k)); }
                cash += close(p, k, px(a), e.open, false, if e.hold.is_empty() && e.why == "rebalance" { "closed for the year-end rebalance" } else if keep { "sold: left the selection" } else { "closed at the rebalance" }, &mut trades, &mut alloc);
            }
            let new: Vec<(usize, f64)> = e.hold.iter().copied().filter(|h| !pos.iter().any(|p| p.a == h.0)).collect();
            if net {
                let was = |a: usize| held.iter().filter(|h| h.0 == a).map(|h| h.1).sum::<f64>();
                let traded: f64 = new.iter().map(|&(a, w)| (cash * w.abs() - was(a)).abs()).sum::<f64>()
                    + held.iter().filter(|h| !new.iter().any(|n| n.0 == h.0)).map(|h| h.1).sum::<f64>();
                cash -= cost * traded;
            }
            let (pool, count) = (cash, new.len() as f64);
            // slot > 0: each buy is that fraction of account equity, capped by free cash (no rebalancing)
            let equity = cash + pos.iter().map(|p| p.alloc * (1. + p.dir * (px(p.a) / p.px - 1.))).sum::<f64>();
            for (a, w) in new {
                if !ok(px(a)) { return Err(gap(a, k)); }
                // keep mode: the free cash (a sold holding's proceeds) is split equally among the newcomers
                let amount = if slot > 0. { (slot * equity).min(cash) } else if keep && (slot >= 0. || !pos.is_empty()) { pool / count } else { pool * w.abs() };
                cash -= amount;
                pos.push(Pos { a, i: k, px: px(a), alloc: amount, open_fill: e.open, why: e.why.clone(), dir: w.signum() });
            }
            if cash.abs() < 1e-12 { cash = 0.; }
        }
        let mut v = cash;
        for p in &pos {
            if !ok(u.c[p.a][k]) { return Err(gap(p.a, k)); }
            v += p.alloc * (1. + p.dir * (u.c[p.a][k] / p.px - 1.) - if net { 0. } else { cost });
        }
        if v <= 0. { return Err(format!("not_testable: the account's equity reached zero on {} (short losses beyond the reserved principal)", x.r[k].date)); }
        eq.push(v);
    }
    for p in pos { let px = u.c[p.a][to]; close(p, to, px, false, true, "still held at the last bar (marked at its close)", &mut trades, &mut alloc); }
    let mut order: Vec<usize> = (0..trades.len()).collect();
    order.sort_by_key(|&j| (trades[j].legs[0].i, trades[j].exit_i, trades[j].reason.clone()));
    Ok((order.iter().map(|&j| trades[j].clone()).collect(), order.iter().map(|&j| alloc[j]).collect(), eq))
}

/// Bandy QTS Fig 15.1: replace the generic exit text with why the fund left, using the exit signal bar's numbers.
fn rotation_exit_reasons(x: &Ctx, u: &U, trades: &mut [Trade]) {
    for t in trades.iter_mut().filter(|t| !t.open) {
        let k = t.signal_i;
        let Some(a) = (0..u.names.len()).find(|&a| t.reason.starts_with(&format!("{}:", u.names[a]))) else { continue };
        let sc: Vec<f64> = (0..u.names.len()).map(|b| -ret(&u.c[b], k, 5)).collect();
        let why = if sc[a] > 0. {
            format!("sold: ranked {} of the funds that fell on {} (kept only to 5th), 5-day change {}", u.rank(&sc).iter().position(|&b| b == a).unwrap() + 1, x.r[k].date, pct(-sc[a]))
        } else {
            format!("sold: 5-day change {} on {} is no longer negative", pct(-sc[a]), x.r[k].date)
        };
        if let Some(i) = t.reason.rfind("; sold:") { t.reason = format!("{}; {}", &t.reason[..i], why); }
    }
}

/// Bandy, Introduction to AmiBroker pp.497-501 (BacktestExample): each ETF's SMA5/SMA20 cross, at most 3 holdings, each a third of
/// account equity, all at the signal bar's close. Sells first; several buys take slots in ticker order; a buy is skipped when the
/// free cash is below a third of equity (p.498 "sufficient funds").
fn slots(x: &Ctx, u: &U, from: usize, to: usize, cost: f64) -> Result<(Vec<Trade>, Vec<f64>, Vec<f64>), String> {
    let sma = |a: usize, k: usize, n: usize| u.c[a][k + 1 - n..=k].iter().sum::<f64>() / n as f64;
    // +1 buy cross, -1 sell cross, 0 none (also 0 until 21 closes of this ETF exist)
    let cross = |a: usize, k: usize| {
        if k < 20 || !u.c[a][k - 20..=k].iter().all(|&v| ok(v)) { return 0; }
        let (f0, s0, f1, s1) = (sma(a, k - 1, 5), sma(a, k - 1, 20), sma(a, k, 5), sma(a, k, 20));
        if f1 > s1 && f0 <= s0 { 1 } else if s1 > f1 && s0 <= f0 { -1 } else { 0 }
    };
    let gap = |a: usize, k: usize| format!("needs_data: {} has no price on {} while held; no price is carried or filled in", u.names[a], x.r[k].date);
    let (mut cash, mut pos, mut trades, mut alloc, mut eq) = (1.0f64, Vec::<Pos>::new(), vec![], vec![], vec![]);
    let close = |p: &Pos, k: usize, open: bool, why: &str, trades: &mut Vec<Trade>, alloc: &mut Vec<f64>| {
        let px = u.c[p.a][k];
        trades.push(Trade { dir: 1., legs: vec![Leg { i: p.i, px: p.px, w: 1. }], exit_i: k, exit_px: px, reason: format!("{}: {}; {}", u.names[p.a], p.why, why),
            entry_kind: "close", signal_i: k, open, exits: vec![] });
        alloc.push(p.alloc);
        p.alloc * (px / p.px - 2. * cost)
    };
    let value = |cash: f64, pos: &[Pos], k: usize| pos.iter().try_fold(cash, |v, p| if ok(u.c[p.a][k]) { Ok(v + p.alloc * (u.c[p.a][k] / p.px - cost)) } else { Err(gap(p.a, k)) });
    for k in from..=to {
        for j in (0..pos.len()).rev() {
            if cross(pos[j].a, k) < 0 {
                if !ok(u.c[pos[j].a][k]) { return Err(gap(pos[j].a, k)); }
                let p = pos.remove(j);
                cash += close(&p, k, false, "5-day average crossed below the 20-day", &mut trades, &mut alloc);
            }
        }
        for a in 0..u.names.len() {
            if pos.len() >= 3 || cross(a, k) <= 0 || pos.iter().any(|p| p.a == a) { continue; }
            let amount = value(cash, &pos, k)? / 3.;
            if amount > cash + 1e-12 { continue; }
            cash -= amount;
            pos.push(Pos { a, i: k, px: u.c[a][k], alloc: amount, open_fill: false, why: "5-day average crossed above the 20-day".into(), dir: 1. });
        }
        eq.push(value(cash, &pos, k)?);
    }
    for p in &pos { close(p, to, true, "still held at the last bar (marked at its close)", &mut trades, &mut alloc); }
    let mut order: Vec<usize> = (0..trades.len()).collect();
    order.sort_by_key(|&j| (trades[j].legs[0].i, trades[j].exit_i, trades[j].reason.clone()));
    Ok((order.iter().map(|&j| trades[j].clone()).collect(), order.iter().map(|&j| alloc[j]).collect(), eq))
}

/// The rotation account (None = not a rotation rule; Err = refused or a data gap).
/// Gregoriou, Handbook of Trading ch.5 pp.69-71: the 18 contracts in the book's order (Norgate symbols; S&P = the big contract &SP).
pub const GGTH_FUT: [&str; 18] = ["&6E", "&6J", "&6C", "&6B", "&6A", "&6S", "&DX", "&FCE", "&LFT", "&NKD", "&SP", "&FSMI", "&FESX", "&FGBL", "&CGB", "&ZT", "&ZF", "&ZN"];
/// Fabozzi/Fuss/Kaiser, Handbook of Commodity Investing ch.8: the 12 contracts of Exhibit 8.1 (p.207) in its order.
pub const FZHCI_FUT: [&str; 12] = ["&HO", "&LE", "&HE", "&ZW", "&ZC", "&ZS", "&SB", "&KC", "&CT", "&GC", "&SI", "&HG"];
pub const FZHCI_BASIS: &str = "Commodity momentum account. At each month-end close the rule ranks the 12 commodity futures of Exhibit 8.1 (Norgate continuous contracts, SPY calendar) on their 12-month return, buys the best four and sells the worst four for one month, one-eighth of the account each (100 percent gross: about half the return of the book's 100 long / 100 short spread). Returns are point changes of the back-adjusted close over the previous unadjusted close. No collateral interest, costs as chosen.";
/// cgtdd_rel_strength: the two futures universes above together.
pub const CGTDD_FUT: [&str; 30] = ["&6E", "&6J", "&6C", "&6B", "&6A", "&6S", "&DX", "&FCE", "&LFT", "&NKD", "&SP", "&FSMI", "&FESX", "&FGBL", "&CGB", "&ZT", "&ZF", "&ZN", "&HO", "&LE", "&HE", "&ZW", "&ZC", "&ZS", "&SB", "&KC", "&CT", "&GC", "&SI", "&HG"];
pub const CGTDD_BASIS: &str = "Futures relative-strength account. At each week's last close the rule ranks 30 Norgate continuous futures (SPY calendar) by the average close of the last 3 days over the average close 46 to 50 days earlier, holds the strongest rising markets long and the weakest falling markets short, and trades at the next day's close. Each new position takes an equal share of equity, without leverage. Prices are a compounded index (point change of the back-adjusted close over the previous unadjusted close); no dividends, no roll costs; data ends 2020-09-11.";
/// The contracts a futures ranking rule reads, and its account text.
pub fn futures_universe(id: &str) -> Option<(&'static [&'static str], &'static str)> {
    match id { "cgtdd_rel_strength" => Some((&CGTDD_FUT, CGTDD_BASIS)), "ggth_futures_mom" => Some((&GGTH_FUT, FUT_BASIS)), "fzhci_xsmom" => Some((&FZHCI_FUT, FZHCI_BASIS)), _ => None }
}
pub const FUT_BASIS: &str = "Futures momentum account (lane K1). The rule ranks 18 financial futures (Norgate continuous contracts) on the SPY calendar and holds six long and six short on one account without leverage (half the equity long, half short; the book's winners-minus-losers return is 100 percent on each side). Each contract is a ratio series: daily change of the back-adjusted close divided by the previous unadjusted close, so trade prices are index levels starting at 100, not contract quotes; non-US contracts are measured in their own currency. SPY supplies only the calendar (from 1993) and the buy-and-hold benchmark; a contract without a bar on a month-end is not ranked or filled. Costs: the vault fee and slippage per side (0 by default).";

/// Compounded price index of one futures market: point change of the back-adjusted close over the previous unadjusted close.
fn ratio_series(rows: &[Row], raw: &BTreeMap<String, f64>) -> Vec<Row> {
    let (mut v, mut out) = (100.0f64, Vec::with_capacity(rows.len()));
    for (i, r) in rows.iter().enumerate() {
        if i > 0 { if let Some(&p) = raw.get(&rows[i - 1].date) { if p > 0. { v *= 1. + (r.close - rows[i - 1].close) / p; } } }
        out.push(Row { ticker: r.ticker.clone(), date: r.date.clone(), open: v, high: v, low: v, close: v, volume: None });
    }
    out
}

fn rank_futures(id: &str, x: &Ctx, data: &BTreeMap<String, Vec<Row>>, raw: Option<&BTreeMap<String, BTreeMap<String, f64>>>, from: usize, to: usize, cost: f64, p: &Params) -> Result<crate::options::Account, String> {
    let raw = raw.ok_or("needs_data: the unadjusted futures series are not loaded")?;
    let (universe, basis) = futures_universe(id).ok_or("not a futures ranking rule")?;
    let mut rows = vec![];
    for &sym in universe {
        let t = crate::futures::MARKETS.iter().find(|m| m.sym == sym).map(crate::futures::ticker).unwrap();
        let (Some(a), Some(r)) = (data.get(&t), raw.get(&t)) else { return Err(format!("needs_data: the futures universe needs {t}, which is not loaded")) };
        rows.push((t, ratio_series(a, r)));
    }
    let m = Members::new(x, rows);
    if id == "cgtdd_rel_strength" {
        let (plans, book) = pooled(goslin_strength(x, &m, from, to, pint(p, "count", 4., 1., 8.)), 1);
        let (trades, alloc, equity, _) = simulate5(&m, &plans, &book, from, to, cost)?;
        let (_, _, gross, _) = simulate5(&m, &plans, &book, from, to, 0.)?;
        return Ok(crate::options::Account { trades, alloc, equity, gross, ruin: None, model: MODEL, basis, leverage: None, turnover: Vec::new() });
    }
    let (j, k, count) = if id == "fzhci_xsmom" { (pint(p, "n", 12., 1., 24.), 1, 4) } else { let f = pint(p, "f", 6., 1., 24.); (f, f, 6) };
    let plans = momentum(x, &m, from, to, &Mom { j, k, high52: false, frac: 0., count, entry_days: 0, exit_days: 0, skip_month: false, long_only: false, skip_recent: 0, annual: false });
    let book = Book5 { sleeves: k, prev_equity: false, cash_px: None, pro_rata: false };
    let (trades, alloc, equity, _) = simulate5(&m, &plans, &book, from, to, cost)?;
    let (_, _, gross, _) = simulate5(&m, &plans, &book, from, to, 0.)?;
    Ok(crate::options::Account { trades, alloc, equity, gross, ruin: None, model: MODEL, basis, leverage: None, turnover: Vec::new() })
}

/// Goslin pdf 146: rank by mean close of the last 3 days / mean close 46..50 days earlier; weekly, `count` a side.
fn goslin_strength(x: &Ctx, m: &Members, from: usize, to: usize, count: usize) -> Vec<P5> {
    let n = x.r.len();
    let mut held: Vec<Option<(usize, f64, String)>> = vec![None; m.len()]; // (entry bar, direction, why)
    let mut plans = vec![];
    let plan = |a: usize, (i, dir, why): (usize, f64, String), at: usize, plans: &mut Vec<P5>| {
        let (xi, gone) = m.exit_at(a, at);
        plans.push(P5 { px: 0., a, dir, i, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: 2 * count, why, xwhy: if gone { "the price file ends".into() } else { "no longer selected at the weekly ranking".into() } });
    };
    for s in 50..n.saturating_sub(1) {
        let e = s + 1;
        if !week_end(x, s) || e < from || e > to { continue; }
        let mean = |a: usize, k: std::ops::RangeInclusive<usize>| k.clone().all(|k| m.has(a, k)).then(|| k.clone().map(|k| m.u.c[a][k]).sum::<f64>() / k.count() as f64);
        let mut rank: Vec<(usize, f64)> = (0..m.len()).filter(|&a| m.live(a, s)).filter_map(|a| Some((a, mean(a, s - 2..=s)? / mean(a, s - 50..=s - 46)?))).collect();
        rank.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut want = vec![0.0; m.len()];
        for &(a, v) in rank.iter().take(count) { if v > 1. { want[a] = 1.; } }
        for &(a, v) in rank.iter().rev().take(count) { if v < 1. { want[a] = -1.; } }
        for a in 0..m.len() {
            if held[a].as_ref().map_or(0., |h| h.1) == want[a] { continue; }
            if let Some(h) = held[a].take() { plan(a, h, e, &mut plans); }
            if want[a] != 0. && m.can_buy(a, e) {
                let r = rank.iter().position(|v| v.0 == a).unwrap() + 1;
                held[a] = Some((e, want[a], format!("{}: rank {r} of {}, ratio {:.4} at {}", if want[a] > 0. { "bought" } else { "sold short" }, rank.len(), rank[r - 1].1, x.r[s].date)));
            }
        }
    }
    for a in 0..m.len() { if let Some(h) = held[a].take() { plan(a, h, n, &mut plans); } }
    plans
}

/// K6 (REV-1225-k6-gadm): the bar at whose month-end close an asset first has a 12-month return (12th month end after the first one it trades in).
pub fn first_signal(dates: &[&str], asset_first: &str) -> Option<usize> {
    (0..dates.len().saturating_sub(1)).filter(|&k| dates[k + 1][..7] != dates[k][..7] && dates[k] >= asset_first).nth(12)
}

pub fn account(id: &str, x: &Ctx, from: usize, to: usize, cost: f64, p: &Params, data: Option<&BTreeMap<String, Vec<Row>>>) -> Option<Result<crate::options::Account, String>> {
    if !is_rotation(id) { return None; }
    Some((|| {
        // lane K5: the NASDAQ Composite index file ends before SPY's calendar does, so that card runs on its own dates
        if id == "kbttm_rotation" && x.r.first().map(|r| r.ticker.as_str()) != Some(crate::futures::COMP_TICKER) {
            return Err("not_testable: this rotation runs on the NASDAQ Composite (Norgate $COMP) calendar only; the holdings are named in each trade".into());
        }
        if id != "kbttm_rotation" && x.r.first().map(|r| r.ticker.as_str()) != Some(ANCHOR) {
            return Err(format!("not_testable: this rotation holds several ETFs and runs on the {ANCHOR} calendar only (SPY is the calendar and the benchmark; the holdings are the ETFs named in each trade)"));
        }
        let data = data.ok_or("needs_data: the loaded price file is not available to the rotation")?;
        if futures_universe(id).is_some() { return rank_futures(id, x, data, RAW_CLOSE.get(), from, to, cost, p); }
        let names: Vec<&'static str> = match id {
            "stv7_sell_in_may" => vec!["SPY", if p.get("sector").copied().unwrap_or(0.) >= 0.5 { "XLV" } else { "XLP" }],
            "maetf_small_large" | "ftfed_small_large" | "sglr_jan_small" => vec!["IWM", "SPY"],
            "maetf_growth_value" => if p.get("size").copied().unwrap_or(0.) >= 0.5 { vec!["IWF", "IWD"] } else { vec!["IWO", "IWN"] },
            "gadm_gem" | "gadm_abs_acwi" => vec!["SPY", "EFA", "AGG"],
            "gadm_rel_acwi" => vec!["SPY", "EFA"],
            "gadm_ma10_sp500" => vec!["SPY", "AGG"],
            "fkpp_permanent" | "fkpp_permanent_yearly" => vec!["SPY", "TLT", "GLD", BILLS],
            "gaa_6040" | "bgii_5050" => vec!["SPY", "IEF"],
            "vinphf_top2" | "vinphf_sma200" | "vinphf_swensen" => super::vinphf::FUNDS.to_vec(),
            "apbtm3m_top2" | "apbtm3m_definitive" => super::apbtm3m::funds(id).to_vec(),
            "rbmm_all_seasons" | "cisr_7twelve" | "jfm_model_portfolios" | "bkmess_age_mix" | "bkmess_safety_first" | "hpifd_small_value" | "bkmess_70_20_10" => super::fixmix::funds(id, p),
            "ddiv_portfolios" => super::ddiv::funds(p),
            "bkmei_age_mix" => super::bkmei_mix::funds(p),
            "rubpi_floor0" | "ggeai_cppi" => vec!["SPY", BILLS],
            "fasi_6040" => vec!["SPY", "AGG"],
            "iaa_simpleton" => vec!["SPY", "IWM", "EFA", "SHY"],
            "mwusmg_401k_rotation" => vec!["SPY", "QQQ", "IWM", "EFA", "AGG", BILLS],
            "mwusmg_best_alpha" => super::mwusmg::ALPHA_FUNDS.to_vec(),
            "gadm_abs_sp500" => vec!["SPY", "AGG"],
            "gadm_appb_abs" => vec![match p.get("asset").copied().unwrap_or(0.).round() as i64 { 1 => "EFA", 2 => "GLD", _ => "SPY" }, BILLS],
            "maetf_eafe_sp" => vec!["EFA", "SPY"],
            "maetf_ultimate" => vec!["AGG", "ICF", "EFA", "SPY", BILLS, "IWM", "IWF", "IWD", "IWO", "IWN"],
            "kbttm_tlt_shy" => vec!["TLT", "SHY"],
            "alpha_rising_assets" => RISING.to_vec(),
            "alpha_dyn_treasuries" => TREASURY.to_vec(),
            // universe=1: sector ETFs in place of the Fidelity Select funds of pdf 270-271 (not held; declared adaptation)
            "fgitc_rotation" if p.get("universe").copied().unwrap_or(0.) >= 0.5 => SECTORS.to_vec(),
            "fgitc_rotation" | "pnf_rs_matrix" => COUNTRIES.to_vec(),
            "pnf_rs_pair" => vec![if p.get("pair").copied().unwrap_or(1.) >= 1.5 { "EFA" } else { "AGG" }, "SPY"],
            "pnf_rs_columns" => SECTORS.iter().copied().chain(["SPY"]).collect(),
            s if s.starts_with("kfgei_alloc_") => GEI.to_vec(),
            s if super::dvetf::funds(s).is_some() => super::dvetf::funds(s).unwrap().to_vec(),
            _ => SECTORS.to_vec(),
        };
        let names = if id != "kbttm_rotation" { names } else {
            let (comp, spx) = (crate::futures::COMP_TICKER, crate::futures::SPX_TICKER);
            match (p.get("mix").copied().unwrap_or(0.).round() as i64, p.get("sector").copied().unwrap_or(0.).round() as i64) {
                (2, _) => vec!["QQQ", comp],
                (_, 1) => vec![spx, "XOI_INDEX"],
                (_, 2) => vec![spx, "PHLX_UTILITY"],
                _ => vec![spx, comp],
            }
        };
        let u = universe(x, data, &names)?;
        if id.starts_with("apbtm3m_") {
            let dates: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
            if let Some(adj) = super::apbtm3m::funds(id).iter().map(|t| x.extra.get(&format!("ADJ_{t}")).map(|v| &v[..])).collect::<Option<Vec<_>>>() {
                if let Some((k, f)) = super::apbtm3m::gap(&dates, &adj, from, to) { return Err(format!("needs_data: no dividend-adjusted close to rank {} at the quarter end {}; nothing is filled in", super::apbtm3m::funds(id)[f], dates[k])); }
            }
        }
        let plan = (id != "hbiab_sector_portfolio").then(|| events(id, x, &u, from, to, p)); // the same plan for net and gross
        let sim = |cost: f64| match &plan { Some((ev, keep)) => simulate(x, &u, ev, *keep, match id { "hbqts_rotation" => 0.5, "tywew_sector_sma50" => 1. / 9., "kbttm_rotation" if p.get("mix").copied().unwrap_or(0.).round() == 1. => -1., _ => 0. }, from, to, cost, id == "ggeai_cppi"), None => slots(x, &u, from, to, cost) };
        let (mut trades, alloc, equity) = sim(cost)?;
        if id == "hbqts_rotation" { rotation_exit_reasons(x, &u, &mut trades); }
        if matches!(id, "rubpi_floor0" | "ggeai_cppi") { for t in trades.iter_mut().filter(|t| !t.open) { while t.signal_i > t.legs[0].i && crate::connors::filler(x, t.signal_i) { t.signal_i -= 1; } } }
        let (_, _, gross) = sim(0.)?;
        Ok(crate::options::Account { trades, alloc, equity, gross, ruin: None, model: MODEL, basis: match id { "hbiab_sector_portfolio" => SLOTS_BASIS, "vinphf_top2" | "vinphf_sma200" | "vinphf_swensen" => super::vinphf::BASIS, "apbtm3m_top2" => super::apbtm3m::BASIS, "apbtm3m_definitive" => super::apbtm3m::DEF_BASIS, "rbmm_all_seasons" | "cisr_7twelve" | "jfm_model_portfolios" | "bkmess_age_mix" | "bkmess_safety_first" | "hpifd_small_value" | "bkmess_70_20_10" => super::fixmix::basis(id), "ddiv_portfolios" | "bkmei_age_mix" => super::ddiv::BASIS, "dvetf_ishares_sectors_rs" | "dvetf_sector_1y" => super::dvetf::SECTOR_BASIS, s if super::dvetf::funds(s).is_some() => super::dvetf::BASIS, _ => BASIS }, leverage: None, turnover: Vec::new() })
    })())
}

// ================================================================ EP5: basket ranking portfolio (lane K56, 5 Nov 2026; #20, #229)
// Ranks the members of a vault stock basket on a schedule (daily, weekly, monthly) and holds the chosen stocks on one account:
// top/bottom N or a fraction, long or long/short, overlapping equal-weight vintages (one cash sleeve per vintage, as Daragan's
// A/B/C parts and Jegadeesh-Titman's K portfolios), or slots sized at a fraction of equity. Every decision reads data up to its
// signal bar only; fills are at the member's own open or close of the fill bar. A member with no bar on a day is not ranked or
// traded that day; nothing is filled in. Rules: alpha, atm04, cjlmom, dgstt, gh52w, ggth (gregoriou), hmrw, jtwl modules.
// Independent check: authors/titles-1030/K56w/k56_ref.py.
pub const BASKET_IDS: &[&str] = &["hsta_free_lunch", "kdta_rs_alpha", "kdta_rs_slope", "hbqts_portfolio_rank", "t2w_ste_portfolio", "r3r4_portfolio", "prap1_portfolio", "prap2_portfolio", "atm02_pair_ema", "atm02_pair_rank", "atm02_pair_trend", "lomk_contrarian_weekly", "alpha_weekly_mr", "atm04_mtpg", "atm10_weak_rotation", "cjlmom_r6", "brbthl_losers35", "dbthl_losers35", "ecqt_yoy_seasonal", "ckbtm_rs_triggers", "clsom_stocks_on_the_move", "dgstt_low_risk", "elgr_levy_rs27", "fqmom_ls_quintile", "ggth_momentum", "gh52w_52wh_6x6", "hltm_ultimate_weapon", "hmrw_sp500_rotation", "hnvmt_momentum_score", "jansen_mr_weekly", "jowws_rs50", "jtwl_jk", "jtwl_jk_skip", "falkfa_beta_arb", "kotok_rs10", "mscvc_top30_volume", "qmgv_fip_mom", "rothbb_dow_losers5", "tortor_52wk_range", "tortor_rs7", "zsjml_same_month", "hbiab_rsi_rotation"];
pub fn is_basket(id: &str) -> bool { BASKET_IDS.contains(&id) }
pub const BASKET_MODEL: &str = "basket_ranking_v1";
pub const BASKET_BASIS: &str = "Basket ranking account (EP5, lane K56). The rule ranks the stocks of a vault US basket on the SPY calendar and holds the chosen stocks on one account. Universe (#239): every stock in the vault that was ever in the index (us_sp500_past / us_dow30_past: the current members and the former members with their own price files, e.g. old GM and Sears); membership dates are not known, so a stock is ranked whenever it has prices, also before it joined or after it left the index. p.members = 1 ranks today's list only (us_sp500 / us_dow30, the Norgate snapshot of 8 Sep 2020), a labelled option with survivorship bias. India: withheld, the NSE basket is the 2026 member list (#239 (2)). Prices are the vault's split-adjusted daily files, price only (no dividends). SPY supplies only the calendar and the buy-and-hold benchmark; each trade's prices are those of the stock named in its reason. A stock is ranked or traded only on days it has its own bar (a chosen stock without a bar on the fill day is not bought and its share of the vintage stays in cash; a slot entry the account cannot pay for is not bought and its slot stays open); a held stock with no bar on a day keeps its last real close in the equity line (a mark, never a fill), and an exit that falls on such a day happens at the stock's next real bar. A held stock whose file ends (a delisting, merger or rename) is sold at its last real close (a data-end convention, as the vault's basket portfolio). Idle cash that a rule puts in an ETF grows only between two consecutive days that both have the ETF's close. Shorts reserve their own principal (no leverage): a long/short vintage puts equal money on every leg. Costs: the vault fee and slippage setting per side on each position (0 by default). The run ends where the basket's price files end (11 Sep 2020).";
/// R4 #680: the weak-stock card ranks its own printed list by default, so the shared basket text would misstate it.
pub const KNAPP_BASIS: &str = "Basket ranking account. The rule ranks a list of US stocks on the SPY calendar and holds the chosen stocks on one account. Default (p.members = 0): the 30 stocks printed in the article (p.45). p.members = 1: every past Dow 30 stock held in the vault (us_dow30_past; membership dates are not known). p.members = 2: the 2020 members (us_dow30). Prices are the vault's split-adjusted daily files, price only (no dividends). SPY supplies only the calendar and the buy-and-hold benchmark; each trade's prices are those of the stock named in its reason. A stock is ranked or traded only on days it has its own bar; a held stock with no bar on a day keeps its last real close in the equity line, and one whose file ends is sold at its last real close. Costs: the vault fee and slippage setting per side (0 by default). The data ends on 4 Sep 2020.";
/// #239 (2): the India results are withheld (no dated or former-member NSE list exists)
pub const INDIA_HELD: &str = "Withheld (decision #239): the NSE basket is the 2026 member list; a ranking over 20 years of today's members is dominated by survivorship bias. No India result is published until dated members are supplied.";

pub const ANCHOR_IN: &str = "NIFTY 50";
/// Active Trader's 18-stock Standard Stock Portfolio (TSL Jul 2004 p.57, Aug 2004 p.38): the 2004 symbol and the vault file
/// that holds that company's history (us_sp500_past): GM = old General Motors, S = Sears Roebuck, T = old AT&T.
pub const ATM04_18: &[(&str, &str)] = &[("AAPL", "AAPL"), ("BA", "BA"), ("C", "C"), ("CAT", "CAT"), ("CSCO", "CSCO"), ("DIS", "DIS"), ("GM", "MTLQQ-201103"), ("HPQ", "HPQ"),
    ("IBM", "IBM"), ("INTC", "INTC"), ("IP", "IP"), ("JPM", "JPM"), ("KO", "KO"), ("MSFT", "MSFT"), ("S", "S-200503"), ("SBUX", "SBUX"), ("T", "T-200511"), ("WMT", "WMT")];

/// Active Trader Mar 2010 p.45: the 30 stocks of Knapp's own test (the Dow of November 2009) as (printed symbol, vault file in
/// us_dow30_past): AA is now HWM, KFT MDLZ, UTX RTX; DD is the du Pont file that ends in 2017.
pub const KNAPP_30: &[(&str, &str)] = &[("AA", "HWM"), ("AXP", "AXP"), ("BA", "BA"), ("BAC", "BAC"), ("CAT", "CAT"), ("CSCO", "CSCO"), ("CVX", "CVX"), ("DD", "DD-201708"),
    ("DIS", "DIS"), ("GE", "GE"), ("HD", "HD"), ("HPQ", "HPQ"), ("IBM", "IBM"), ("INTC", "INTC"), ("JNJ", "JNJ"), ("JPM", "JPM"), ("KFT", "MDLZ"), ("KO", "KO"), ("MCD", "MCD"),
    ("MMM", "MMM"), ("MRK", "MRK"), ("MSFT", "MSFT"), ("PFE", "PFE"), ("PG", "PG"), ("T", "T"), ("TRV", "TRV"), ("UTX", "RTX"), ("VZ", "VZ"), ("WMT", "WMT"), ("XOM", "XOM")];

/// Lane K4: the Feb 2002 pair list, leg A then leg B (name, vault basket, file). NOK/ERICY is left out: Nokia is not held (ERIC is Ericsson).
const PAIRS_0202: &[(&str, &str, &str)] = &[("HAL", "us_sp500_past", "HAL"), ("SLB", "us_sp500_past", "SLB"), ("DELL", "us_sp500_past", "DELL-201310"), ("CPQ", "us_sp500_past", "CPQ-200205"),
    ("BGEN", "us_sp500_past", "BGEN-200311"), ("HGSI", "us_nasdaq100_past", "HGSI-201208")];
/// Lane K4: the Jan/Apr 2002 semiconductor list without KYO (not held).
const SEMIS_0201: &[(&str, &str, &str)] = &[("ADI", "us_sp500_past", "ADI"), ("AMAT", "us_sp500_past", "AMAT"), ("INTC", "us_sp500_past", "INTC"), ("KLAC", "us_sp500_past", "KLAC"),
    ("LLTC", "us_sp500_past", "LLTC-201703"), ("MXIM", "us_sp500_past", "MXIM"), ("NVLS", "us_sp500_past", "NVLS-201206"), ("TXN", "us_sp500_past", "TXN"), ("XLNX", "us_sp500_past", "XLNX")];
/// The rules that trade a fixed list of companies instead of a whole basket.
fn named_list(id: &str, p: &Params) -> Option<&'static [(&'static str, &'static str, &'static str)]> {
    static ATM04: std::sync::OnceLock<Vec<(&str, &str, &str)>> = std::sync::OnceLock::new();
    static KNAPP: std::sync::OnceLock<Vec<(&str, &str, &str)>> = std::sync::OnceLock::new();
    match id {
        "atm04_mtpg" => Some(ATM04.get_or_init(|| ATM04_18.iter().map(|&(s, f)| (s, "us_sp500_past", f)).collect())),
        "atm02_pair_ema" => Some(PAIRS_0202),
        "atm10_weak_rotation" if p.get("members").copied().unwrap_or(0.) < 0.5 => Some(KNAPP.get_or_init(|| KNAPP_30.iter().map(|&(s, f)| (s, "us_dow30_past", f)).collect())),
        "atm02_pair_rank" | "atm02_pair_trend" => Some(SEMIS_0201),
        _ => None,
    }
}

/// The basket a rule ranks in the engine's anchor context (None: no home there; India is withheld, #239 (2)).
/// US default: every stock ever in the index (`_past`); p.members = 1: today's members only (labelled option).
pub fn basket_for(id: &str, anchor: &str, p: &Params) -> Option<&'static str> {
    let today = p.get("members").copied().unwrap_or(0.) >= 0.5;
    match (id, anchor) {
        ("hbqts_portfolio_rank", ANCHOR) => Some("us_nasdaq100_past"),
        ("atm04_mtpg" | "atm02_pair_ema" | "atm02_pair_rank" | "atm02_pair_trend", ANCHOR) => Some("us_sp500_past"),
        // 0 = the book's printed 30 (read from the past-members files), 1 = every past Dow stock, 2 = the 2020 members
        ("atm10_weak_rotation", ANCHOR) => Some(if p.get("members").copied().unwrap_or(0.) >= 1.5 { "us_dow30" } else { "us_dow30_past" }),
        ("ggth_momentum" | "rothbb_dow_losers5", ANCHOR) => Some(if today { "us_dow30" } else { "us_dow30_past" }),
        (_, ANCHOR) => Some(if today { "us_sp500" } else { "us_sp500_past" }),
        _ => None,
    }
}

/// Members aligned to the anchor's dates (NaN where a member has no bar), with each member's first and last bar.
pub struct Members { u: U, dv: Vec<Vec<f64>>, last: Vec<usize>, atr: Vec<Vec<f64>>, atr9: Vec<Vec<f64>>, want9: bool, filler: Vec<Vec<bool>> }
impl Members {
    /// Members from (name, own rows); rows off the anchor calendar are not used.
    pub fn new(x: &Ctx, rows: Vec<(String, Vec<Row>)>) -> Self {
        let mut m = Members::empty();
        let pos = Members::dates(x);
        for (name, rs) in rows { m.add(&pos, name, &rs); }
        m
    }
    fn empty() -> Self { Members { u: U { names: vec![], o: vec![], c: vec![] }, dv: vec![], last: vec![], atr: vec![], atr9: vec![], want9: false, filler: vec![] } }
    /// stock a's printed close on anchor bar k (the bars themselves are distribution-adjusted, R4 #755)
    fn stored_close(&self, x: &Ctx, a: usize, k: usize) -> f64 { self.u.c[a][k] / crate::baskets::distribution_factor(self.u.names[a], &x.r[k].date) }
    fn dates<'a>(x: &'a Ctx) -> BTreeMap<&'a str, usize> { x.r.iter().enumerate().map(|(k, r)| (r.date.as_str(), k)).collect() }
    /// one stock's own rows, aligned to the anchor's dates (rows off the calendar are not used); a stock with no bar there is left out
    fn add(&mut self, pos: &BTreeMap<&str, usize>, name: String, rs: &[Row]) {
        let n = pos.len();
        let (mut oo, mut cc, mut vv) = (vec![f64::NAN; n], vec![f64::NAN; n], vec![f64::NAN; n]);
        let (mut hh, mut ll) = (vec![f64::NAN; n], vec![f64::NAN; n]);
        for r in rs { if let Some(&k) = pos.get(r.date.as_str()) { oo[k] = r.open; cc[k] = r.close; hh[k] = r.high; ll[k] = r.low; vv[k] = r.volume.map_or(f64::NAN, |v| crate::baskets::stored_price(r, v * r.close)); } }
        let Some(l) = cc.iter().rposition(|v| ok(*v)) else { return };
        // R4 #779: a filler bar (zero volume, open = high = low = close = previous close): nobody traded. parse_rows stores zero volume as
        // None, so only a file that has volume at all can hold one. Compared on stored prices (the distribution factor divided out).
        let mut filler = vec![false; n];
        if rs.iter().any(|r| r.volume.is_some()) {
            let raw = |r: &Row, v: f64| v / crate::baskets::distribution_factor(&name, &r.date);
            for w in rs.windows(2) {
                let (p, r) = (&w[0], &w[1]);
                let Some(&k) = pos.get(r.date.as_str()) else { continue };
                filler[k] = r.volume.is_none() && r.open == r.close && r.high == r.close && r.low == r.close && (raw(r, r.close) - raw(p, p.close)).abs() <= 1e-9 * raw(p, p.close).abs();
            }
        }
        self.filler.push(filler);
        // ATR20 on the stock's own bars: simple mean of the last 20 true ranges (true range against the stock's previous own close)
        let (mut aa, mut tr, mut prev) = (vec![f64::NAN; n], Vec::<f64>::new(), f64::NAN);
        for k in 0..n {
            if !ok(cc[k]) { continue; }
            if ok(prev) {
                let (h, lo) = (hh[k], ll[k]);
                tr.push(if ok(h) && ok(lo) { (h - lo).max((h - prev).abs()).max((lo - prev).abs()) } else { f64::NAN });
                if tr.len() >= 20 { let w = &tr[tr.len() - 20..]; if w.iter().all(|v| v.is_finite()) { aa[k] = w.iter().sum::<f64>() / 20.; } }
            }
            prev = cc[k];
        }
        self.atr.push(aa);
        // lane K4: ATR9 (simple mean of 9 true ranges, TradeStation AvgTrueRange) for the named lists that size on it
        let mut a9 = vec![];
        if self.want9 {
            a9 = vec![f64::NAN; n];
            let (mut tr, mut prev) = (Vec::<f64>::new(), f64::NAN);
            for k in 0..n {
                if !ok(cc[k]) { continue; }
                if ok(prev) { tr.push((hh[k] - ll[k]).max((hh[k] - prev).abs()).max((ll[k] - prev).abs())); if tr.len() >= 9 { a9[k] = tr[tr.len() - 9..].iter().sum::<f64>() / 9.; } }
                prev = cc[k];
            }
        }
        self.atr9.push(a9);
        self.last.push(l);
        self.u.names.push(&*Box::leak(name.into_boxed_str())); self.u.o.push(oo); self.u.c.push(cc); self.dv.push(vv);
    }
    fn filler(&self, a: usize, k: usize) -> bool { self.filler[a][k] }
    /// a bar on which the stock traded: only such a bar is selected on, filled or closed on (lookbacks keep the filler bars)
    fn live(&self, a: usize, k: usize) -> bool { self.has(a, k) && !self.filler(a, k) }
    fn len(&self) -> usize { self.u.names.len() }
    fn has(&self, a: usize, k: usize) -> bool { ok(self.u.c[a][k]) }
    /// f over the member's own bars, written back on the anchor's dates (NaN on days without a bar)
    fn own(&self, a: usize, v: &[f64], f: impl Fn(&[f64]) -> Vec<f64>) -> Vec<f64> {
        let ix = self.ix(a);
        let w = f(&ix.iter().map(|&k| v[k]).collect::<Vec<_>>());
        let mut out = vec![f64::NAN; v.len()];
        for (j, &k) in ix.iter().enumerate() { out[k] = w[j]; }
        out
    }
    /// where an exit planned for bar k happens: (bar, at its own fill, data ended). k or the stock's next real bar; when the stock's
    /// file ends first, its last real close; usize::MAX when it is still held where the basket's files end
    fn exit_at(&self, a: usize, k: usize) -> (usize, bool) {
        if let Some(j) = (k..=self.last[a]).find(|&j| self.live(a, j)) { return (j, false); }
        if self.last[a] < self.end(false).unwrap_or(0) { (self.last[a], true) } else { (usize::MAX, false) }
    }
    /// a stock is bought only on its own bar
    fn can_buy(&self, a: usize, k: usize) -> bool { self.has(a, k) }
    fn ix(&self, a: usize) -> Vec<usize> { (0..self.u.c[a].len()).filter(|&k| self.has(a, k)).collect() }
    /// last real close of member a at or before bar k (a mark only)
    fn mark(&self, a: usize, k: usize) -> f64 { (0..=k).rev().map(|j| self.u.c[a][j]).find(|v| ok(*v)).unwrap_or(f64::NAN) }
    /// last bar on which the rule's stocks have prices: the latest member end, or for a fixed named list the earliest one
    pub fn end(&self, all: bool) -> Option<usize> { if all { self.last.iter().min().copied() } else { self.last.iter().max().copied() } }
}

/// The run's members, loaded once per basket from VAULT_BASKET_DATA_DIR (the engine's own basket files, checksums verified).
fn members(id: &str, x: &Ctx, p: &Params) -> Result<std::sync::Arc<Members>, String> {
    // one entry per basket of this engine (at most three: us_sp500, us_dow30 and the named list; India nse500 and nifty50)
    static CACHE: std::sync::Mutex<BTreeMap<String, std::sync::Arc<Members>>> = std::sync::Mutex::new(BTreeMap::new());
    let anchor = x.r[0].ticker.as_str();
    let basket = basket_for(id, anchor, p).ok_or_else(|| format!("not_testable: this basket rule has no stock basket in the {anchor} context"))?;
    let named = named_list(id, p);
    let dir = std::env::var("VAULT_BASKET_DATA_DIR").map_err(|_| format!("needs_data: the {basket} stock basket is not loaded in this engine"))?;
    // the calendar's identity: every date (FNV-1a), not only its length and ends
    let cal = x.r.iter().flat_map(|r| r.date.bytes()).fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    let key = format!("{dir}|{basket}|{}|{anchor}|{}|{cal:016x}", named.map_or("", |_| id), x.r.len());
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = cache.get(&key) { return Ok(m.clone()); }
    let cat = crate::baskets::Catalogue::load(std::path::Path::new(&dir)).map_err(|e| format!("needs_data: the {basket} stock basket is unavailable ({e})"))?;
    let list = cat.members(basket);
    if list.is_empty() { return Err(format!("needs_data: the {basket} stock basket is not in this engine's basket data")); }
    // stock by stock: each file's rows are aligned and dropped before the next is read (bounded memory)
    let (mut mm, pos) = (Members::empty(), Members::dates(x));
    if let Some(named) = named {
        mm.want9 = id.starts_with("atm02_");
        for &(sym, home, file) in named {
            let m = cat.members(home).into_iter().find(|m| m.symbol == file).ok_or_else(|| format!("needs_data: {sym} ({file}) is not in the {home} files; the rule's stock list is incomplete"))?;
            let rs = cat.adjusted_rows(&m.key).map_err(|e| format!("needs_data: {file}: {e}"))?;
            mm.add(&pos, if sym == file { sym.to_string() } else { format!("{sym} ({file})") }, &rs);
        }
    } else {
        // PERF-1 (10 Dec 2026): the files are read, checksum-verified and parsed on `summary_workers()` scoped threads, a chunk of 8 files per
        // worker at a time, then added in basket order exactly as before (same rows, same order, the first failing file in basket order is
        // the error); memory stays bounded to one chunk of files (~64 stocks' rows). A cold S&P 500 load (1,802 files) held every basket
        // rule of a summary ~19 s behind this mutex (cold minus warm run of the slowest rule); on 8 cores the load takes ~5 s.
        let workers = crate::summary_workers().max(1);
        for chunk in list.chunks(8 * workers) {
            let got = crate::ordered_parallel_map(chunk.len(), workers, |k| cat.adjusted_rows(&chunk[k].key));
            for (m, rs) in chunk.iter().zip(got) { let rs = rs.map_err(|e| format!("needs_data: {}: {e}", m.symbol))?; mm.add(&pos, m.symbol.clone(), &rs); }
        }
    }
    let m = std::sync::Arc::new(mm);
    if named.is_some_and(|n| m.len() != n.len()) { return Err("needs_data: a stock of the rule's named list has no bar on this calendar".into()); }
    cache.insert(key, m.clone());
    Ok(m)
}

/// Last bar of the basket's prices in this context (readiness::auto_end); None when the rule is not a basket rule here.
pub fn basket_end(id: &str, x: &Ctx, p: &Params) -> Option<usize> {
    if !is_basket(id) || x.r.is_empty() || basket_for(id, &x.r[0].ticker, p).is_none() { return None; }
    members(id, x, p).ok()?.end(id == "atm04_mtpg")
}

/// A futures ranking rule ends where the first of its futures files ends.
pub fn futures_end(id: &str, x: &Ctx) -> Option<usize> {
    let universe = futures_universe(id)?.0;
    let data = PRELOADED.get()?;
    let last = universe.iter().filter_map(|s| data.get(&crate::futures::ticker(crate::futures::MARKETS.iter().find(|m| m.sym == *s)?))?.last()).map(|r| r.date.as_str()).min()?;
    x.r.partition_point(|r| r.date.as_str() <= last).checked_sub(1)
}

/// One planned position: entry at bar i (open or close), exit at bar x (usize::MAX = held to the end), its cash sleeve and size
/// (0 = 1/legs of the sleeve's free cash, legs = the vintage's selected stocks, so a leg without a bar leaves its share in cash;
/// f > 0 = f x equity, now or at the prior close).
struct P5 { px: f64, a: usize, dir: f64, i: usize, io: bool, x: usize, xo: bool, sleeve: usize, size: f64, legs: usize, why: String, xwhy: String }
struct Book5 { sleeves: usize, prev_equity: bool, cash_px: Option<Vec<f64>>, pro_rata: bool }

/// (trades, allocation at entry, equity per bar, plans that could not be funded)
fn simulate5(m: &Members, plans: &[P5], b: &Book5, from: usize, to: usize, cost: f64) -> Result<(Vec<Trade>, Vec<f64>, Vec<f64>, Vec<usize>), String> {
    let u = &m.u;
    let mut cash = vec![1.0 / b.sleeves as f64; b.sleeves];
    let (mut open, mut trades, mut alloc, mut eq) = (Vec::<(usize, f64, f64)>::new(), vec![], vec![], vec![]); // (plan, amount, entry px)
    let mut prev = 1.0f64;
    let mut skipped = vec![];
    let mut by_entry: BTreeMap<(usize, bool), Vec<usize>> = BTreeMap::new();
    // R4 #779: no order is filled on a filler bar (it lapses, the money stays in cash) and no position is closed on one (the exit moves to the next real bar)
    for (j, p) in plans.iter().enumerate() { if p.i >= from && p.i <= to && !m.filler(p.a, p.i) { by_entry.entry((p.i, !p.io)).or_default().push(j); } }
    let out: Vec<(usize, bool, u8)> = plans.iter().map(|p| {
        if p.x == usize::MAX || !m.filler(p.a, p.x) { return (p.x, p.xo, 0); }
        // #784 (a): no real bar is left and the file has ended: the last real close, but the money is free only after that bar's orders
        let (x, gone) = m.exit_at(p.a, p.x);
        (x, p.xo && !gone, if gone { 2 } else { 1 })
    }).collect();
    let px_of = |a: usize, k: usize, at_open: bool| if at_open { u.o[a][k] } else { u.c[a][k] };
    let value = |p: &P5, amt: f64, p0: f64, px: f64, sides: f64| amt * (1. + p.dir * (px / p0 - 1.) - sides * cost);
    let close = |j: usize, amt: f64, p0: f64, k: usize, px: f64, at_open: bool, still: bool, trades: &mut Vec<Trade>, alloc: &mut Vec<f64>| {
        let p = &plans[j];
        trades.push(Trade { dir: p.dir, legs: vec![Leg { i: p.i, px: p0, w: 1. }], exit_i: k, exit_px: px, reason: format!("{}: {}; {}{}", u.names[p.a], p.why, if still { "still held at the last bar (marked at its last real close)" } else { &p.xwhy },
            match (still, out[j].2) {
                (true, _) if m.filler(p.a, k) => "; no trading at the end of the data: left open (R4 #784)",
                (false, 1) => "; no trading on the planned exit day: closed on the next real bar (R4 #779)",
                (false, 2) => "; no trading up to the end of the file: closed at the last real close (R4 #784)",
                _ => "" }),
            entry_kind: if p.io { "open" } else { "close" }, signal_i: if at_open { k.saturating_sub(1).max(p.i) } else { k }, open: still, exits: vec![] });
        alloc.push(amt);
    };
    for k in from..=to {
        // a long/short account is also checked at the open (equity at the opens, last real closes where a stock has no bar)
        if open.iter().any(|&(j, _, _)| plans[j].dir < 0.) {
            let v = cash.iter().sum::<f64>() + open.iter().map(|&(j, amt, p0)| { let p = &plans[j]; let px = px_of(p.a, k, true); value(p, amt, p0, if ok(px) { px } else { m.mark(p.a, k) }, 1.) }).sum::<f64>();
            if v <= 0. { return Err(format!("not_testable: the account's equity reached zero at the open of bar {k} (short losses beyond the reserved principal); there is no margin model, so no result is published")); }
        }
        for at_open in [true, false] {
            if !at_open {
                if let Some(v) = b.cash_px.as_ref().filter(|v| k > from && ok(v[k]) && ok(v[k - 1])) { for c in cash.iter_mut() { *c *= v[k] / v[k - 1]; } }
            }
            let mut keep = vec![];
            for (j, amt, p0) in std::mem::take(&mut open) {
                let p = &plans[j];
                if out[j].0 == k && out[j].1 == at_open && out[j].2 != 2 {
                    let px = px_of(p.a, k, at_open);
                    if !ok(px) { return Err(format!("needs_data: {} has no {} on {}; no price is filled in", u.names[p.a], if at_open { "open" } else { "close" }, k)); }
                    cash[p.sleeve] += value(p, amt, p0, px, 2.);
                    close(j, amt, p0, k, px, at_open, false, &mut trades, &mut alloc);
                } else { keep.push((j, amt, p0)); }
            }
            open = keep;
            let js = by_entry.get(&(k, !at_open)); // no `continue` here: the late closes below run on bars without a buy too
            let now = cash.iter().sum::<f64>() + open.iter().map(|&(j, amt, p0)| { let p = &plans[j]; let px = px_of(p.a, k, at_open); value(p, amt, p0, if ok(px) { px } else { m.mark(p.a, k) }, 1.) }).sum::<f64>();
            let free = cash.clone();
            // R4 #789.1: new legs that together cost more than the free cash all open at the same fraction (filling in order would be an accident of the list)
            let need: f64 = js.into_iter().flatten().map(|&j| plans[j].size * if b.prev_equity { prev } else { now }).sum();
            let scale = if b.pro_rata && need > free[0] * (1. + 1e-9) { free[0] / need } else { 1. };
            for &j in js.into_iter().flatten() {
                let p = &plans[j];
                let px = if p.px > 0. { p.px } else { px_of(p.a, k, at_open) }; // px: a limit order's own fill price
                if !ok(px) { return Err(format!("needs_data: {} has no fill price on bar {k}; no price is filled in", u.names[p.a])); }
                let amt = if p.size < 0. { free[p.sleeve] * -p.size } else if p.size > 0. { (scale * p.size * if b.prev_equity { prev } else { now }).min(cash[p.sleeve]) } else { free[p.sleeve] / p.legs as f64 };
                if amt <= 1e-12 { skipped.push(j); continue; }
                cash[p.sleeve] -= amt;
                if cash[p.sleeve].abs() < 1e-12 { cash[p.sleeve] = 0.; }
                open.push((j, amt, px));
            }
            if !at_open {
                for (j, amt, p0) in std::mem::take(&mut open) {
                    let p = &plans[j];
                    if out[j].0 == k && out[j].2 == 2 { let px = u.c[p.a][k]; cash[p.sleeve] += value(p, amt, p0, px, 2.); close(j, amt, p0, k, px, false, false, &mut trades, &mut alloc); } else { open.push((j, amt, p0)); }
                }
                // a stock whose file ends on its entry day is sold at that same close (the data-end convention)
                for (j, amt, p0) in std::mem::take(&mut open) {
                    let p = &plans[j];
                    if out[j].0 == k && !out[j].1 && out[j].2 == 0 && p.i == k { let px = u.c[p.a][k]; cash[p.sleeve] += value(p, amt, p0, px, 2.); close(j, amt, p0, k, px, false, false, &mut trades, &mut alloc); } else { open.push((j, amt, p0)); }
                }
            }
        }
        let v = cash.iter().sum::<f64>() + open.iter().map(|&(j, amt, p0)| { let p = &plans[j]; value(p, amt, p0, m.mark(p.a, k), 1.) }).sum::<f64>();
        if v <= 0. { return Err(format!("not_testable: the account's equity reached zero on bar {k} (short losses beyond the reserved principal); there is no margin model, so no result is published")); }
        eq.push(v);
        prev = v;
    }
    for (j, amt, p0) in open { let px = m.mark(plans[j].a, to); close(j, amt, p0, to, px, false, true, &mut trades, &mut alloc); }
    let mut both: Vec<(Trade, f64)> = trades.into_iter().zip(alloc).collect();
    both.sort_by(|(a, _), (b, _)| (a.legs[0].i, a.exit_i, &a.reason).cmp(&(b.legs[0].i, b.exit_i, &b.reason)));
    let (trades, alloc) = both.into_iter().unzip();
    Ok((trades, alloc, eq, skipped))
}

fn pint(p: &Params, k: &str, d: f64, lo: f64, hi: f64) -> usize { p.get(k).copied().unwrap_or(d).round().clamp(lo, hi) as usize }

/// Monthly cross-sectional momentum with overlapping vintages (Jegadeesh-Titman 1993, Chan-Jegadeesh-Lakonishok 1996,
/// George-Hwang 2004, Molchanov-Stork in Gregoriou 2010). Ranked at a month's last close on data up to that close.
struct Mom { j: usize, k: usize, high52: bool, frac: f64, count: usize, entry_days: usize, exit_days: usize, skip_month: bool, long_only: bool, skip_recent: usize, annual: bool }
/// Annual cards form at a December month-end; the 36-month card (brbthl) only in every third year, counted from 1926.
fn annual_formation(date: &str, j: usize) -> bool {
    &date[5..7] == "12" && (j != 36 || date[..4].parse::<u32>().map_or(false, |y| y % 3 == 0))
}
fn momentum(x: &Ctx, m: &Members, from: usize, to: usize, c: &Mom) -> Vec<P5> {
    let (n, u) = (x.r.len(), &m.u);
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k)).collect();
    let lb = if c.high52 { 12 } else { c.j + c.skip_recent }; // skip_recent (fqmom): the ranking return ends that many month-ends before the formation close; 0 for every other card
    let what = if c.high52 { "close / 12-month highest close".to_string() } else if c.skip_recent > 0 { format!("{}-month return ending {} month before formation", c.j, c.skip_recent) } else { format!("{}-month return", c.j) };
    let mut plans = vec![];
    for q in lb..me.len() {
        if c.annual && !annual_formation(&x.r[me[q]].date, c.j) { continue; } // dbthl: each December month-end; brbthl (j = 36): only every third year, counted from 1926
        let (s, b) = (me[q], me[q - lb]);
        let sr = me[q - c.skip_recent]; // end of the ranking window (the formation close itself when skip_recent is 0)
        let e = if c.skip_month { match me.get(q + 1) { Some(&v) => v, None => continue } } else { s + c.entry_days };
        if e >= n || e < from || e > to { continue; }
        let xb = me.get(q + c.k + c.skip_month as usize).map(|&v| v + c.exit_days).filter(|&v| v < n);
        let sc: Vec<f64> = (0..m.len()).map(|a| {
            if !(m.live(a, s) && m.has(a, sr) && m.has(a, b)) { return f64::NAN; }
            if c.high52 { u.c[a][s] / u.c[a][b + 1..=s].iter().copied().filter(|v| ok(*v)).fold(f64::NAN, f64::max) } else { u.c[a][sr] / u.c[a][b] - 1. }
        }).collect();
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        let nsel = if c.count > 0 { c.count } else { (elig.len() as f64 * c.frac).floor() as usize };
        if nsel == 0 || 2 * nsel > elig.len() { continue; }
        let legs: [(f64, &[usize], &str); 2] = if c.annual { [(1., &elig[elig.len() - nsel..], "losers"), (-1., &elig[..0], "")] } else { [(1., &elig[..nsel], "winners"), (-1., &elig[elig.len() - nsel..], "losers")] }; // dbthl: the long side is the worst prior-year stocks
        for (dir, set, tag) in legs {
            if dir < 0. && c.long_only { continue; }
            for &a in set {
                if !m.can_buy(a, e) { continue; } // no bar at the fill: that leg's share stays in cash
                let r = elig.iter().position(|&v| v == a).unwrap() + 1;
                let (xi, gone) = m.exit_at(a, xb.unwrap_or(n)); // exit month beyond the data: held, or sold where its file ends
                plans.push(P5 { px: 0., a, dir, i: e, io: false, x: xi, xo: false, sleeve: if c.j == 36 { 0 } else if c.annual { (q / 12) % (c.k / 12) } else { q % c.k }, size: 0., legs: if c.long_only { nsel } else { 2 * nsel },
                    why: format!("{} {tag}: rank {r} of {} by {what} {} at {}", if dir > 0. { "bought" } else { "sold short" }, elig.len(), if c.high52 { format!("{:.3}", sc[a]) } else { pct(sc[a]) }, x.r[s].date),
                    xwhy: if gone { "the stock's price file ends".into() } else { format!("{}-month holding period ended", c.k) } });
            }
        }
    }
    plans
}

/// R4 #909 / #913 (Jegadeesh-Titman p.68: 1/K of the whole portfolio is renewed each month): one pool of money; each new vintage takes
/// 1/K of the account's equity at that moment, equal money on every leg, limited to the free cash (all legs the same fraction, #789.1).
/// Per-vintage pots lost this: a pot gone negative on its shorts traded nothing for the rest of the run.
fn pooled(mut plans: Vec<P5>, k: usize) -> (Vec<P5>, Book5) {
    for p in &mut plans { p.sleeve = 0; p.size = 1. / (k * p.legs) as f64; }
    (plans, Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: true })
}

/// Haller, The Haller Theory of Stock Market Trends (1965), Part II ch.2 "The Ultimate Weapon" (pdf 86-87): at each month-end close rank the stocks priced at
/// least 10 dollars on their `j`-month percentage price change, buy the single top stock at the next open, switch into a new top stock at the next open after a ranking date,
/// and sell at the next open when a daily close is `stop` percent or more below the highest close since entry (rebought at a later ranking date). One position, no short, cash earns nothing.
fn haller(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let j = pint(p, "j", 6., 1., 12.);
    let stop = p.get("stop").copied().unwrap_or(25.) / 100.;
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k)).collect();
    let mut top: Vec<Option<(usize, f64, usize)>> = vec![None; n]; // at a ranking close: (stock, its change, how many ranked)
    for q in j..me.len() {
        let (s, b) = (me[q], me[q - j]);
        if s > to { break; }
        let mut best: Option<(usize, f64)> = None;
        let mut cnt = 0usize;
        for a in 0..na {
            if !(m.live(a, s) && m.has(a, b) && m.stored_close(x, a, s) >= 10.) { continue; }
            cnt += 1;
            let sc = u.c[a][s] / u.c[a][b] - 1.;
            if best.map_or(true, |(ba, bs)| sc > bs || (sc == bs && u.names[a] < u.names[ba])) { best = Some((a, sc)); }
        }
        top[s] = best.map(|(a, sc)| (a, sc, cnt));
    }
    let mut plans: Vec<P5> = vec![];
    let mut held: Option<(usize, usize, f64)> = None; // (plan, stock, highest close since entry)
    for k in 0..=to.min(n - 1) {
        if let Some((pi, a, hi)) = held {
            if m.has(a, k) && k >= plans[pi].i {
                let hi = if hi.is_finite() { hi.max(u.c[a][k]) } else { u.c[a][k] };
                let (xi, gone) = m.exit_at(a, k + 1);
                if u.c[a][k] <= hi * (1. - stop) && !gone {
                    if k + 1 < n && xi < n { plans[pi].x = xi; plans[pi].xo = true; plans[pi].xwhy = format!("close {:.4} is {}% or more below the highest close since entry {:.4}: sold at the next open", u.c[a][k], stop * 100., hi); }
                    held = None;
                } else { held = Some((pi, a, hi)); }
            }
            if let Some((pi, a, _)) = held { if k == m.last[a] && m.exit_at(a, k + 1).1 { plans[pi].x = k; plans[pi].xo = false; plans[pi].xwhy = "the stock's price file ends".into(); held = None; } }
        }
        let Some((t, sc, cnt)) = top[k] else { continue };
        let e = k + 1;
        if e >= n || e < from || e > to || held.map(|h| h.1) == Some(t) || !m.can_buy(t, e) { continue; }
        if let Some((pi, a, _)) = held {
            let (xi, _) = m.exit_at(a, e);
            plans[pi].x = xi; plans[pi].xo = true; plans[pi].xwhy = format!("{} became the top of the strongest-stock list at {}: switched at the next open", u.names[t], x.r[k].date);
        }
        plans.push(P5 { px: 0., a: t, dir: 1., i: e, io: true, x: usize::MAX, xo: false, sleeve: 0, size: 0., legs: 1,
            why: format!("top of {cnt} stocks priced 10 dollars or more by {j}-month change {} at {}", pct(sc), x.r[k].date), xwhy: String::new() });
        held = (!m.filler(t, e)).then(|| (plans.len() - 1, t, f64::NAN)); // a lapsed order holds nothing
        if k + 1 == m.last[t] && m.exit_at(t, k + 2).1 { let pl = plans.last_mut().unwrap(); pl.x = k + 1; pl.xo = false; pl.xwhy = "the stock's price file ends".into(); held = None; }
    }
    plans
}

/// Knapp, weak-stock rotation (Active Trader, Mar 2010 p.44-47): decided at each close, filled at the next open. Hold the five stocks with the
/// largest 14-bar percentage declines; a stock is sold once it has been held five days and is no longer among the five. w x equity each (the article: 15 percent).
fn weak_rotation(x: &Ctx, m: &Members, from: usize, to: usize, w: f64) -> Vec<P5> {
    let (n, u) = (x.r.len(), &m.u);
    let chg: Vec<Vec<f64>> = (0..m.len()).map(|a| m.own(a, &u.c[a], |c| (0..c.len()).map(|i| if i >= 14 { c[i] / c[i - 14] - 1. } else { f64::NAN }).collect())).collect();
    let mut plans: Vec<P5> = vec![];
    let mut held: Vec<(usize, usize)> = vec![]; // (plan, stock)
    for k in 0..n.min(to) {
        let mut weak: Vec<usize> = (0..m.len()).filter(|&a| chg[a][k] < 0. && (!m.filler(a, k) || held.iter().any(|h| h.1 == a))).collect();
        weak.sort_by(|&a, &b| chg[a][k].total_cmp(&chg[b][k]).then_with(|| u.names[a].cmp(&u.names[b])));
        weak.truncate(5);
        let e = k + 1;
        if e < from { continue; }
        held.retain(|&(pi, a)| {
            if k == m.last[a] && m.exit_at(a, e).1 { plans[pi].x = k; plans[pi].xwhy = "the stock's price file ends".into(); return false; }
            if e - plans[pi].i < 5 || weak.contains(&a) { return true; }
            let (xi, _) = m.exit_at(a, e);
            plans[pi].x = xi; plans[pi].xo = true; plans[pi].xwhy = "held five days and no longer among the five weakest: sold at the next open".into();
            false
        });
        let mut lapsed = 0; // orders not filled: their slot stays in cash until the next decision
        for &a in &weak {
            if held.len() + lapsed >= 5 { break; }
            if held.iter().any(|h| h.1 == a) || !m.can_buy(a, e) { continue; }
            if m.filler(a, e) { lapsed += 1; } else { held.push((plans.len(), a)); }
            plans.push(P5 { px: 0., a, dir: 1., i: e, io: true, x: usize::MAX, xo: false, sleeve: 0, size: w, legs: 5, why: format!("one of the five largest 14-day declines at {}: {:.2}%", x.r[k].date, 100. * chg[a][k]), xwhy: "still held at the last bar (marked at its close)".into() });
        }
    }
    plans
}

/// Henning, The Value and Momentum Trader (2009), ch.4 (pdf 61-67): a daily screen of the stocks (price over 5 dollars, 63-day average volume over 10,000 shares, 52-week multiple over 2, 3-month gain of
/// at least 30 percent), then one point each for % Lag at 3 percent or less, Inv Value at 100 or more, 3-month gain over 100 percent, and Rank (the Excel RANK of Inv Value down the screened list)
/// under 1.5; 3 points buy, 4 strong buy, 2 hold (kept if owned), below 2 or off the screen sold. Decided at each close, filled at the next open; equal weight 1/slots; buys in Rank order.
fn hnvmt(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let slots = pint(p, "slots", 12., 10., 12.);
    // the stock's own bars: lowest and highest close over 252 bars, lowest over 63 bars, average share volume over 63 bars (NaN unless every bar has a volume)
    let roll = |a: usize, v: &[f64], w: usize, f: fn(&[f64]) -> f64| m.own(a, v, |c| (0..c.len()).map(|i| if i + 1 >= w { f(&c[i + 1 - w..=i]) } else { f64::NAN }).collect());
    let (low52, high52, low3, avgv): (Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<Vec<f64>>) = {
        let (mut l52, mut h52, mut l3, mut av) = (vec![], vec![], vec![], vec![]);
        for a in 0..na {
            l52.push(roll(a, &u.c[a], 252, |w| w.iter().copied().fold(f64::INFINITY, f64::min)));
            h52.push(roll(a, &u.c[a], 252, |w| w.iter().copied().fold(f64::NEG_INFINITY, f64::max)));
            l3.push(roll(a, &u.c[a], 63, |w| w.iter().copied().fold(f64::INFINITY, f64::min)));
            let sh: Vec<f64> = (0..n).map(|k| m.dv[a][k] / m.stored_close(x, a, k)).collect();
            av.push(roll(a, &sh, 63, |w| { let mut t = 0.; for v in w { t += v; } t / w.len() as f64 }));
        }
        (l52, h52, l3, av)
    };
    let mut plans: Vec<P5> = vec![];
    let mut held: Vec<(usize, usize)> = vec![]; // (plan, stock)
    for k in 0..=to.min(n - 1) {
        // the screened list and every stock's points at this close
        let mut list: Vec<(usize, f64, f64, f64, f64)> = vec![]; // (stock, lag, inv, gain %, multiple)
        if k >= 252 {
            for a in 0..na {
                if !m.has(a, k) || (m.filler(a, k) && !held.iter().any(|h| h.1 == a)) { continue; }
                let (pr, l52, h52, l3, vol) = (u.c[a][k], low52[a][k], high52[a][k], low3[a][k], avgv[a][k]);
                if !(l52.is_finite() && h52.is_finite() && l3.is_finite() && vol.is_finite() && l52 > 0. && l3 > 0.) { continue; }
                let (mltp, gain) = (pr / l52, (pr - l3) / l3 * 100.);
                if !(m.stored_close(x, a, k) > 5. && vol > 10000. && mltp > 2. && gain >= 30.) { continue; }
                let lag = (h52 - if pr == h52 { pr - 0.02 } else { pr }) / h52;
                list.push((a, lag, 3. * mltp / (2. * lag), gain, mltp));
            }
        }
        let pts: Vec<(usize, u8, usize, f64)> = list.iter().map(|&(a, lag, inv, gain, _)| {
            let rank = 1 + list.iter().filter(|o| o.2 > inv).count(); // Excel RANK, order 0: the highest Inv Value is 1, ties share the rank
            let rv = (rank as f64 * 2. + 100.) / gain;
            (a, (lag <= 0.03) as u8 + (inv >= 100.) as u8 + (gain > 100.) as u8 + (rv < 1.5) as u8, rank, inv)
        }).collect();
        let e = k + 1;
        if e >= n || e < from || e > to { continue; }
        // sales: off the list or below 2 points; a stock whose file ends is sold at this close
        let mut still = vec![];
        for (pi, a) in std::mem::take(&mut held) {
            let tally = pts.iter().find(|t| t.0 == a).map(|t| t.1);
            if k == m.last[a] && m.exit_at(a, k + 1).1 { plans[pi].x = k; plans[pi].xo = false; plans[pi].xwhy = "the stock's price file ends".into(); continue; }
            if tally.map_or(true, |t| t < 2) {
                let (xi, _) = m.exit_at(a, e);
                plans[pi].x = xi; plans[pi].xo = true;
                plans[pi].xwhy = match tally { Some(t) => format!("score fell to {t} points at {}: sold at the next open", x.r[k].date), None => format!("left the screen at {}: sold at the next open", x.r[k].date) };
            } else { still.push((pi, a)); }
        }
        held = still;
        let mut buys: Vec<&(usize, u8, usize, f64)> = pts.iter().filter(|t| t.1 >= 3 && !held.iter().any(|h| h.1 == t.0) && m.can_buy(t.0, e)).collect();
        buys.sort_by(|a, b| a.2.cmp(&b.2).then(u.names[a.0].cmp(u.names[b.0])));
        let free = slots.saturating_sub(held.len());
        for t in buys.into_iter().take(free) {
            plans.push(P5 { px: 0., a: t.0, dir: 1., i: e, io: true, x: usize::MAX, xo: false, sleeve: 0, size: 1. / slots as f64, legs: 0,
                why: format!("{} points at {}: rank {} of {} on Inv Value {:.1}, bought at the next open", t.1, x.r[k].date, t.2, list.len(), t.3), xwhy: String::new() });
            if e == m.last[t.0] && m.exit_at(t.0, e + 1).1 { let pl = plans.last_mut().unwrap(); pl.x = e; pl.xo = false; pl.xwhy = "the stock's price file ends".into(); continue; }
            if !m.filler(t.0, e) { held.push((plans.len() - 1, t.0)); }
        }
    }
    plans
}

/// Clenow, Stocks on the Move (2015), ch.10 "The Exact Trading Rules" (pdf 82-84, flow chart Figure 10 1; ranking p.68, sizing p.73): trade only on Wednesdays; rank the S&P 500 stocks by the
/// annualised exponential-regression slope of the last 90 closes times R squared; a stock below its 100-day average or with a move over 15 percent in the last 90 days is disqualified; size = account x 0.001 / ATR20;
/// new buys only while the index closes above its 200-day average, from the top of the list (top 100 = the flow chart's "Top 100") until the cash is used; each Wednesday sell a held stock that left the top 100,
/// fell below its 100-day average, had a 15 percent gap, or left the index (its price file ends). The book's rebalance of position sizes every second Wednesday is not coded (declared adaptation).
/// Decided at the Wednesday close, filled at the next bar's open (the position's size is fixed at the Wednesday close as a share of the account).
fn clsom(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let top = pint(p, "top", 100., 20., 250.);
    let spy = crate::connors::sma(&x.c, 200);
    let ix: Vec<Vec<usize>> = (0..na).map(|a| m.ix(a)).collect();
    let pos: Vec<Vec<i32>> = ix.iter().map(|v| { let mut o = vec![-1i32; n]; for (j, &k) in v.iter().enumerate() { o[k] = j as i32; } o }).collect();
    let gend = m.end(false).unwrap_or(0);
    // (score, below the 100-day average, gap over 15 percent) of stock a at bar w; None without 100 own closes
    let eval = |a: usize, w: usize| -> Option<(f64, bool, bool)> {
        let j = pos[a][w]; if j < 99 { return None; }
        let j = j as usize;
        let cl = |i: usize| u.c[a][ix[a][i]];
        let y: Vec<f64> = (0..90).map(|i| cl(j - 89 + i).ln()).collect();
        let (xb, yb) = (44.5, y.iter().sum::<f64>() / 90.);
        let (mut sxy, mut sxx, mut syy) = (0., 0., 0.);
        for (i, v) in y.iter().enumerate() { let dx = i as f64 - xb; sxy += dx * (v - yb); sxx += dx * dx; syy += (v - yb) * (v - yb); }
        let (b, r2) = (sxy / sxx, if syy > 0. { sxy * sxy / (sxx * syy) } else { 0. });
        let score = (b.exp().powf(250.) - 1.) * r2;
        let ma = (0..100).map(|i| cl(j - 99 + i)).sum::<f64>() / 100.;
        let gap = (j - 89..=j).any(|i| (cl(i) / cl(i - 1) - 1.).abs() > 0.15);
        Some((score, !(cl(j) >= ma), gap))
    };
    let mut plans: Vec<P5> = vec![];
    let mut held: Vec<(usize, f64, f64)> = vec![]; // (plan, amount, entry price)
    let mut cash = 1.0f64;
    for w in 0..n {
        if (crate::day_number(&x.r[w].date) + 3).rem_euclid(7) != 2 { continue; } // Wednesday
        let e = w + 1;
        if e >= n || e < from || e > to { continue; }
        // a stock whose price file has ended has left the index: sold at its last close
        for &(pi, _, _) in &held { let a = plans[pi].a; if plans[pi].x == usize::MAX && m.last[a] < gend && m.last[a] <= w { plans[pi].x = m.last[a]; plans[pi].xo = false; plans[pi].xwhy = "the stock left the index (its price file ends)".into(); } }
        let mut list: Vec<(usize, f64, bool, bool)> = vec![];
        for a in 0..na { if m.has(a, w) { if let Some((s, below, gap)) = eval(a, w) { list.push((a, s, below, gap)); } } }
        list.sort_by(|a, b| b.1.total_cmp(&a.1).then(u.names[a.0].cmp(u.names[b.0])));
        let nl = list.len();
        for &(pi, _, _) in &held {
            let a = plans[pi].a;
            if plans[pi].x != usize::MAX || !m.has(a, w) { continue; }
            let why = match list.iter().position(|t| t.0 == a) {
                None => Some("no 100-day history".to_string()),
                Some(r) if r + 1 > top => Some(format!("rank {} is outside the top {top}", r + 1)),
                Some(r) if list[r].2 => Some("below its 100-day average".to_string()),
                Some(r) if list[r].3 => Some("a move over 15 percent in the last 90 days".to_string()),
                _ => None };
            if let Some(why) = why { let (xi, _) = m.exit_at(a, e); plans[pi].x = xi; plans[pi].xo = true; plans[pi].xwhy = format!("sold at the next open after Wednesday {}: {why}", x.r[w].date); }
        }
        // exits that happen before this fill (open of bar e or earlier) release their cash
        let mut keep = vec![];
        for (pi, amt, p0) in std::mem::take(&mut held) {
            let (a, xk) = (plans[pi].a, plans[pi].x);
            if xk < e || (xk == e && plans[pi].xo) { cash += amt * (if plans[pi].xo { u.o[a][xk] } else { u.c[a][xk] } / p0); } else { keep.push((pi, amt, p0)); }
        }
        held = keep;
        if !(x.c[w] > spy[w]) { continue; } // index filter: no new buys
        let now = cash + held.iter().map(|&(pi, amt, p0)| { let a = plans[pi].a; let px = u.o[a][e]; amt * (if ok(px) { px } else { m.mark(a, e) } / p0) }).sum::<f64>();
        for (r, &(a, s, below, gap)) in list.iter().enumerate().take(top) {
            if below || gap || !m.live(a, w) || !m.live(a, e) || held.iter().any(|h| plans[h.0].a == a) { continue; }
            let atr = m.atr[a][w];
            if !(atr.is_finite() && atr > 0.) { continue; }
            let size = 0.001 * u.c[a][w] / atr;
            let amt = (size * now).min(cash);
            if amt <= 1e-12 { break; }
            cash -= amt;
            if cash.abs() < 1e-12 { cash = 0.; }
            plans.push(P5 { px: 0., a, dir: 1., i: e, io: true, x: usize::MAX, xo: false, sleeve: 0, size, legs: 0,
                why: format!("Wednesday {}: rank {} of {nl} by 90-day regression slope x R2 ({}), index above its 200-day average, ATR20 {:.2} so {:.2} percent of the account, bought at the next open", x.r[w].date, r + 1, pct(s), atr, size * 100.), xwhy: String::new() });
            let pi = plans.len() - 1;
            if e == m.last[a] && m.last[a] < gend { plans[pi].x = e; plans[pi].xo = false; plans[pi].xwhy = "the stock left the index (its price file ends)".into(); }
            held.push((pi, amt, u.o[a][e]));
        }
    }
    plans
}

/// Zaremba & Shemer, Januaries, Mays, and Lunar Cycles (2018) p.201-203 (after Keloharju et al. 2016): each month rank the stocks on their
/// average return in the same calendar month over the previous 20 years, form quintiles, long the top and short the bottom (equal weight).
/// Held one calendar month: entered at the prior month's last close, sold at this month's last close (one sleeve). A stock is ranked only
/// with all 20 same-month returns (each from two real month-end closes).
fn zsjml(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    const YEARS: i32 = 20;
    let (n, u, long_only) = (x.r.len(), &m.u, p.get("long_only").copied().unwrap_or(0.) >= 0.5);
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k)).collect();
    let ym: Vec<(i32, &str)> = me.iter().map(|&k| (x.r[k].date[..4].parse::<i32>().unwrap_or(0), &x.r[k].date[5..7])).collect();
    // monthly return of each member over month q (previous month's last close to this month's last close)
    let mr: Vec<Vec<f64>> = (0..m.len()).map(|a| (0..me.len()).map(|q| if q > 0 && m.has(a, me[q]) && m.has(a, me[q - 1]) { u.c[a][me[q]] / u.c[a][me[q - 1]] - 1. } else { f64::NAN }).collect()).collect();
    let mut plans = vec![];
    for q in 1..me.len() {
        let (s, e) = (me[q - 1], me[q]);
        if s < from || s > to { continue; }
        let hist: Vec<usize> = (0..q).filter(|&h| ym[h].1 == ym[q].1 && ym[q].0 - ym[h].0 >= 1 && ym[q].0 - ym[h].0 <= YEARS).collect();
        if hist.len() < YEARS as usize { continue; }
        let sc: Vec<f64> = (0..m.len()).map(|a| {
            if !m.live(a, s) { return f64::NAN; }
            let v: Vec<f64> = hist.iter().map(|&h| mr[a][h]).collect();
            if v.iter().all(|r| r.is_finite()) { v.iter().sum::<f64>() / v.len() as f64 } else { f64::NAN }
        }).collect();
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        let nsel = (elig.len() as f64 * 0.2).floor() as usize;
        if nsel == 0 || 2 * nsel > elig.len() { continue; }
        for (dir, set, tag) in [(1., &elig[..nsel], "top quintile"), (-1., &elig[elig.len() - nsel..], "bottom quintile")] {
            if dir < 0. && long_only { continue; }
            for &a in set {
                let r = elig.iter().position(|&v| v == a).unwrap() + 1;
                let (xi, gone) = m.exit_at(a, e);
                plans.push(P5 { px: 0., a, dir, i: s, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: if long_only { nsel } else { 2 * nsel },
                    why: format!("{} {tag}: rank {r} of {} by the average {} return of the previous {YEARS} years {} at {}", if dir > 0. { "bought" } else { "sold short" }, elig.len(), ym[q].1, pct(sc[a]), x.r[s].date),
                    xwhy: if gone { "the stock's price file ends".into() } else { "one-month holding period ended".into() } });
            }
        }
    }
    plans
}

/// Kirkpatrick, Beat the Market (2008) ch.9 (p.95-108, Table 9.1) and ch.12: each week the ratio of the weekly close to the 26-week moving average of the weekly closes, ranked in percentiles 0-99 over the basket;
/// buy when the percentile is 90 or more, sell when it falls below 52 (Table 9.1 bull-market standard); equal weights, weekly adjustment. Unstated, coded and labelled (R4 #339): the fill is the close of the week-end bar that
/// gives the rank; at most `slots` names (default 20, best rank first, each 1/slots of the equity); the percentile of rank position r among n is floor(100 r / n) counted from the lowest; a stock needs all 26 weekly closes.
/// A held stock whose file ends is sold at its last close. The book's $10 floor and market-cap filter belong to the Growth and Value Lists, not to this price-strength list, and are not applied.
fn ckbtm_ps(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    const W: usize = 26;
    let (n, u) = (x.r.len(), &m.u);
    let slots = pint(p, "slots", 20., 1., 100.);
    let we: Vec<usize> = (0..n).filter(|&k| week_end(x, k)).collect();
    let mut held: Vec<(usize, usize, String, usize)> = vec![]; // (asset, entry bar, why, buy sequence)
    let mut seq = 0usize;
    let mut plans: Vec<(usize, usize, P5)> = vec![]; // (entry bar, buy sequence, plan): the account funds the plans of one bar in buy order, best rank first
    let mk = |a: usize, i: usize, sq: usize, xi: usize, why: String, xwhy: String| (i, sq, P5 { px: 0., a, dir: 1., i, io: false, x: xi, xo: false, sleeve: 0, size: 1. / slots as f64, legs: 0, why, xwhy });
    for q in (W - 1)..we.len() {
        let k = we[q];
        if k < from || k > to { continue; }
        let sc: Vec<f64> = (0..m.len()).map(|a| {
            let ks = &we[q + 1 - W..=q];
            if !ks.iter().all(|&j| m.has(a, j)) { return f64::NAN; }
            u.c[a][k] / (ks.iter().map(|&j| u.c[a][j]).sum::<f64>() / W as f64)
        }).collect();
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        let en = elig.len();
        let pctl = |a: usize| -> Option<usize> { elig.iter().position(|&v| v == a).map(|r| ((en - 1 - r) * 100) / en) };
        // sells first
        let mut keep = vec![];
        for (a, i, why, sq) in std::mem::take(&mut held) {
            match pctl(a) {
                Some(pc) if pc >= 52 => keep.push((a, i, why, sq)),
                Some(pc) => plans.push(mk(a, i, sq, k, why, format!("relative price strength percentile {pc} fell below 52 at {}", x.r[k].date))),
                None => { let (xi, _) = m.exit_at(a, k); plans.push(mk(a, i, sq, xi, why, "the stock has no 26-week ratio (price file ended)".into())); }
            }
        }
        held = keep;
        for &a in &elig {
            if held.len() >= slots { break; }
            let pc = pctl(a).unwrap_or(0);
            if pc < 90 { break; }
            if held.iter().any(|h| h.0 == a) || !m.live(a, k) { continue; }
            seq += 1;
            held.push((a, k, format!("bought: relative price strength percentile {pc} of {en} (close / 26-week average {:.3}) at {}", sc[a], x.r[k].date), seq));
        }
    }
    for (a, i, why, sq) in held { plans.push(mk(a, i, sq, usize::MAX, why, "still held where the data ends".into())); }
    plans.sort_by_key(|q| (q.0, q.1));
    plans.into_iter().map(|q| q.2).collect()
}

/// Gray & Vogel, Quantitative Momentum (2016) ch.8 pp.120-122 (Figure 8.1; the FIP of Da, Gurun, Warachka): at the last close of Feb, May, Aug and Nov
/// take the top 10 percent of the universe on the 12-2 return (close one month ago / close 12 months ago, minus 1), rank those on
/// FIP = sign(past return) x (share of negative days - share of positive days) over the last 252 trading days, lower is better, keep the best
/// half, equal weight, held three months (next rebalance). A stock needs the 12-2 return and all 252 daily returns. Ties: ticker.
fn qmgv(x: &Ctx, m: &Members, from: usize, to: usize) -> Vec<P5> {
    let (n, u) = (x.r.len(), &m.u);
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k)).collect();
    let mut plans = vec![];
    for q in 12..me.len() {
        let s = me[q];
        if s < from || s > to || !matches!(&x.r[s].date[5..7], "02" | "05" | "08" | "11") || s < 252 { continue; }
        let e = me.get(q + 3).copied();
        let mut sc = vec![f64::NAN; m.len()];
        let mut fip = vec![f64::NAN; m.len()];
        for a in 0..m.len() {
            if !m.live(a, s) || !m.has(a, me[q - 1]) || !m.has(a, me[q - 12]) || !(s - 252..=s).all(|k| m.has(a, k)) { continue; }
            sc[a] = u.c[a][me[q - 1]] / u.c[a][me[q - 12]] - 1.;
            let (mut neg, mut pos) = (0usize, 0usize);
            for k in s - 251..=s { let r = u.c[a][k] / u.c[a][k - 1] - 1.; if r < 0. { neg += 1; } else if r > 0. { pos += 1; } }
            fip[a] = (if sc[a] > 0. { 1. } else if sc[a] < 0. { -1. } else { 0. }) * (neg as f64 / 252. - pos as f64 / 252.) + 0.; // + 0. turns -0.0 into 0.0 (a tie is a tie)
        }
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        let dec = (elig.len() as f64 * 0.1).floor() as usize;
        let nsel = dec / 2;
        if nsel == 0 { continue; }
        let mut top: Vec<usize> = elig[..dec].to_vec();
        top.sort_by(|&a, &b| fip[a].total_cmp(&fip[b]).then(u.names[a].cmp(u.names[b])));
        for (r, &a) in top[..nsel].iter().enumerate() {
            let (xi, gone) = m.exit_at(a, e.unwrap_or(n));
            plans.push(P5 { px: 0., a, dir: 1., i: s, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: nsel,
                why: format!("bought: FIP rank {} of {} (lowest FIP {:+.3}) among the {} top-decile stocks of {} by the 12-2 return {} at {}", r + 1, dec, fip[a], dec, elig.len(), pct(sc[a]), x.r[s].date),
                xwhy: if gone { "the stock's price file ends".into() } else { "three-month holding period ended".into() } });
        }
    }
    plans
}

/// Tortoriello, Quantitative Strategies for Achieving Alpha (2009) ch.9: at each year's last close (the book's December formation) rank the basket
/// on the 52-week price range (close - 52-week low) / (52-week high - low), highs and lows of the last 252 closes (p.290), or on the 7-month rate of change
/// (close / the month-end close seven months back, p.277); buy the top 20 percent (floor(0.2 x ranked), at least one), equal weight, sell at the next year-end
/// close (12-month holding period, p.33). A stock needs a price on all 252 days (and on the month-end close for the 7-month rule). Ties: ticker.
fn tortor(x: &Ctx, m: &Members, from: usize, to: usize, rs7: bool) -> Vec<P5> {
    let (n, u) = (x.r.len(), &m.u);
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k)).collect();
    let ye: Vec<usize> = (0..n).filter(|&k| year_end(x, k)).collect();
    let mut plans = vec![];
    for q in 0..ye.len() {
        let s = ye[q];
        if s < from || s > to || s < 252 { continue; }
        let Some(mq) = me.iter().position(|&k| k == s) else { continue };
        if rs7 && mq < 7 { continue; }
        let mut sc = vec![f64::NAN; m.len()];
        for a in 0..m.len() {
            if !m.live(a, s) || !(s - 251..=s).all(|k| m.has(a, k)) { continue; }
            if rs7 {
                if !m.has(a, me[mq - 7]) { continue; }
                sc[a] = u.c[a][s] / u.c[a][me[mq - 7]] - 1.;
            } else {
                let w = &u.c[a][s - 251..=s];
                let (hi, lo) = (w.iter().cloned().fold(f64::MIN, f64::max), w.iter().cloned().fold(f64::MAX, f64::min));
                if hi > lo { sc[a] = (u.c[a][s] - lo) / (hi - lo); }
            }
        }
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        let nsel = ((elig.len() as f64 * 0.2).floor() as usize).max(if elig.is_empty() { 0 } else { 1 });
        for (r, &a) in elig[..nsel].iter().enumerate() {
            let (xi, gone) = m.exit_at(a, ye.get(q + 1).copied().unwrap_or(n));
            plans.push(P5 { px: 0., a, dir: 1., i: s, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: nsel,
                why: format!("bought: rank {} of {} (top quintile = {}) by the {} {} at {}", r + 1, elig.len(), nsel, if rs7 { "7-month rate of change" } else { "52-week price range" }, if rs7 { pct(sc[a]) } else { format!("{:.3}", sc[a]) }, x.r[s].date),
                xwhy: if gone { "the stock's price file ends".into() } else { "12-month holding period ended".into() } });
        }
    }
    plans
}

/// lane K81: O'Shaughnessy, What Works on Wall Street (1997) p.28, 192: at each year's last close buy the 50 stocks with the
/// largest price change over the year (this close / the previous year-end close), equal weight, sold at the next year-end
/// close; p.worst = 1: the 50 worst. One portfolio a year (one sleeve).
fn jowws(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    const N: usize = 50;
    let (n, u) = (x.r.len(), &m.u);
    let worst = p.get("worst").copied().unwrap_or(0.) >= 0.5;
    let ye: Vec<usize> = (0..n).filter(|&k| year_end(x, k)).collect();
    let mut plans = vec![];
    for q in 1..ye.len() {
        let (s, b) = (ye[q], ye[q - 1]);
        if s < from || s > to { continue; }
        let sc: Vec<f64> = (0..m.len()).map(|a| if m.live(a, s) && m.has(a, b) { u.c[a][s] / u.c[a][b] - 1. } else { f64::NAN }).collect();
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        if elig.len() < N { continue; }
        let set = if worst { &elig[elig.len() - N..] } else { &elig[..N] };
        for &a in set {
            let r = elig.iter().position(|&v| v == a).unwrap() + 1;
            let (xi, gone) = m.exit_at(a, ye.get(q + 1).copied().unwrap_or(n));
            plans.push(P5 { px: 0., a, dir: 1., i: s, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: N,
                why: format!("bought: rank {r} of {} by the 1-year price change {} at {}", elig.len(), pct(sc[a]), x.r[s].date),
                xwhy: if gone { "the stock's price file ends".into() } else { "1-year holding period ended".into() } });
        }
    }
    plans
}

/// Falkenstein, Finding Alpha (2009) ch.13 pdf pp.256-257 (printed pp.245-246): every six months (last close of June and December) take the 100 lowest-beta and the
/// 100 highest-beta stocks, beta = slope of the stock's daily return on SPY's over the prior 252 trading days; legs sized so the position is long one unit at zero
/// net beta: pl - ps = 1 and pl * bl = ps * bs (bl, bs = the equal-weight average beta of the low and high leg), so ps = bl / (bs - bl), pl = bs / (bs - bl). The account
/// has no leverage (each position uses cash), so the legs are scaled to the whole equity: a long stock gets pl / (pl + ps) / 100 = bs / (bs + bl) / 100 of equity, a
/// short stock bl / (bs + bl) / 100 (hedge ratio kept, long one unit becomes pl / (pl + ps) of equity). Held to the next rebalance. A stock needs a close on all 253 days.
fn falk(x: &Ctx, m: &Members, from: usize, to: usize) -> Vec<P5> {
    const N: usize = 100;
    const W: usize = 252;
    let (n, u) = (x.r.len(), &m.u);
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k) && matches!(&x.r[k].date[5..7], "06" | "12")).collect();
    let mkt: Vec<f64> = (0..n).map(|k| if k > 0 { x.r[k].close / x.r[k - 1].close - 1. } else { f64::NAN }).collect();
    let mut plans = vec![];
    for q in 0..me.len() {
        let s = me[q];
        if s < from || s > to || s < W { continue; }
        let mm = (s - W + 1..=s).map(|k| mkt[k]).sum::<f64>() / W as f64;
        let vm = (s - W + 1..=s).map(|k| (mkt[k] - mm) * (mkt[k] - mm)).sum::<f64>();
        if vm <= 0. { continue; }
        let sc: Vec<f64> = (0..m.len()).map(|a| {
            if !m.live(a, s) || !(s - W..=s).all(|k| m.has(a, k)) { return f64::NAN; }
            let r: Vec<f64> = (s - W + 1..=s).map(|k| u.c[a][k] / u.c[a][k - 1] - 1.).collect();
            let ma = r.iter().sum::<f64>() / W as f64;
            (s - W + 1..=s).map(|k| (r[k - (s - W + 1)] - ma) * (mkt[k] - mm)).sum::<f64>() / vm
        }).collect();
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        if elig.len() < 2 * N { continue; }
        let (hi, lo) = (&elig[..N], &elig[elig.len() - N..]);
        let (bs, bl) = (hi.iter().map(|&a| sc[a]).sum::<f64>() / N as f64, lo.iter().map(|&a| sc[a]).sum::<f64>() / N as f64);
        if !(bl > 0. && bs > bl) { continue; }
        let e = me.get(q + 1).copied();
        for (dir, set, size, tag) in [(1., lo, bs / (bs + bl) / N as f64, "lowest-beta leg (long)"), (-1., hi, bl / (bs + bl) / N as f64, "highest-beta leg (short)")] {
            for &a in set {
                let (xi, gone) = m.exit_at(a, e.unwrap_or(n));
                plans.push(P5 { px: 0., a, dir, i: s, io: false, x: xi, xo: false, sleeve: 0, size, legs: N,
                    why: format!("{} {tag}: beta {:.3} on the prior {W} days; leg betas bl {:.3}, bs {:.3} so the long leg is {:.1}% of equity at zero net beta, at {}", if dir > 0. { "bought" } else { "sold short" }, sc[a], bl, bs, 100. * bs / (bs + bl), x.r[s].date),
                    xwhy: if gone { "the stock's price file ends".into() } else { "six-month holding period ended".into() } });
            }
        }
    }
    plans
}

/// Kotok, Sciarretta et al., Invest in Europe Now! (2009) ch.6 pdf pp.115, 123 (printed pp.91, 99): at 31 December 1998 and every third year after, buy the 10 stocks with
/// the highest this-year-end / last-year-end price ratio, equal weight, held to the next three-yearly 31 December (the book's last interval, 2007-08, is
/// one year because the test ends; here the last portfolio is held to the next rebalance date or the end of the data). Needs 10 ranked stocks. Ties: ticker.
fn kotok(x: &Ctx, m: &Members, from: usize, to: usize) -> Vec<P5> {
    const N: usize = 10;
    let (n, u) = (x.r.len(), &m.u);
    let yr = |k: usize| x.r[k].date[..4].parse::<i32>().unwrap_or(0);
    let ye: Vec<usize> = (0..n).filter(|&k| year_end(x, k)).collect();
    let mut plans = vec![];
    for q in 1..ye.len() {
        let (s, b) = (ye[q], ye[q - 1]);
        if s < from || s > to || (yr(s) - 1998).rem_euclid(3) != 0 { continue; }
        let sc: Vec<f64> = (0..m.len()).map(|a| if m.live(a, s) && m.has(a, b) { u.c[a][s] / u.c[a][b] - 1. } else { f64::NAN }).collect();
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        if elig.len() < N { continue; }
        let e = ye.iter().copied().find(|&k| yr(k) == yr(s) + 3).unwrap_or(n);
        for (r, &a) in elig[..N].iter().enumerate() {
            let (xi, gone) = m.exit_at(a, e);
            plans.push(P5 { px: 0., a, dir: 1., i: s, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: N,
                why: format!("bought: rank {} of {} by the 1-year price ratio {} at {}", r + 1, elig.len(), pct(sc[a]), x.r[s].date),
                xwhy: if gone { "the stock's price file ends".into() } else { "three-year holding period ended".into() } });
        }
    }
    plans
}

/// Rothchild, The Bear Book (1998) pp.183-184 (pdf), the O'Higgins "5 Stock" rule: at each year end buy the five worst price performers of the Dow Industrials over
/// the year just ended, equal weight, hold the following year, then re-rank. Universe: the Dow basket (default: every stock the vault holds that was ever in the Dow,
/// undated). Needs 5 ranked stocks. Ties: ticker.
fn rothbb(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let count = if p.get("count").copied().unwrap_or(5.) > 7.5 { 10 } else { 5 };
    let (n, u) = (x.r.len(), &m.u);
    let ye: Vec<usize> = (0..n).filter(|&k| year_end(x, k)).collect();
    let mut plans = vec![];
    for q in 1..ye.len() {
        let (s, b) = (ye[q], ye[q - 1]);
        if s < from || s > to { continue; }
        let sc: Vec<f64> = (0..m.len()).map(|a| if m.live(a, s) && m.has(a, b) { u.c[a][s] / u.c[a][b] - 1. } else { f64::NAN }).collect();
        let mut elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        if elig.len() < count { continue; }
        elig.reverse(); // rank() is best first: the five worst are the last five, worst first
        let e = ye.get(q + 1).copied().unwrap_or(n);
        for (r, &a) in elig[..count].iter().enumerate() {
            let (xi, gone) = m.exit_at(a, e);
            plans.push(P5 { px: 0., a, dir: 1., i: s, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: count,
                why: format!("bought: worst {} of {} by the 1-year price change {} at {}", r + 1, elig.len(), pct(sc[a]), x.r[s].date),
                xwhy: if gone { "the stock's price file ends".into() } else { "one-year holding period ended, re-ranked".into() } });
        }
    }
    plans
}

/// Stock Trader's Almanac "free lunch" (Book of Investing Rules p.214): at the close of the last trading day up to 15 December buy the n stocks at a 252-day
/// closing low that stand furthest below their 252-day high; sell at the first close from 15 February. Ties: ticker.
fn free_lunch(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let (n, u) = (x.r.len(), &m.u);
    let want = pint(p, "n", 10., 5., 50.);
    let md = |k: usize| &x.r[k].date[5..10];
    let mut plans = vec![];
    for s in from.max(251)..=to {
        if !(&md(s)[..2] == "12" && md(s) <= "12-15" && s + 1 < n && (&md(s + 1)[..2] != "12" || md(s + 1) > "12-15")) { continue; }
        let sc: Vec<f64> = (0..m.len()).map(|a| {
            if !m.live(a, s) || !(s - 251..=s).all(|k| m.has(a, k)) { return f64::NAN; }
            let w = &u.c[a][s - 251..=s];
            let (lo, hi) = w.iter().fold((f64::INFINITY, 0.0f64), |(l, h), &v| (l.min(v), h.max(v)));
            if u.c[a][s] <= lo { 1. - u.c[a][s] / hi } else { f64::NAN }
        }).collect();
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        if elig.is_empty() { continue; }
        let e = (s + 1..n).find(|&k| x.r[k].date[..4] != x.r[s].date[..4] && md(k) >= "02-15").unwrap_or(n);
        let chosen = &elig[..want.min(elig.len())];
        for (r, &a) in chosen.iter().enumerate() {
            let (xi, gone) = m.exit_at(a, e);
            plans.push(P5 { px: 0., a, dir: 1., i: s, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: chosen.len(),
                why: format!("bought: mid-December low, {} below its 252-day high (rank {} of {})", pct(sc[a]), r + 1, elig.len()),
                xwhy: if gone { "the stock's price file ends".into() } else { "15 February".into() } });
        }
    }
    plans
}

/// Elton, Gruber, Brown, Goetzmann, Modern Portfolio Theory and Investment Analysis (6th ed.) ch.17 pdf p.216, Levy's relative strength rule: RS = price / the average
/// price of the last 27 weeks; buy the top X% (5) by RS in equal dollars; when a held stock's RS falls below the RS of K% (70) of the stocks, sell it and put the
/// proceeds into the top X%. Weekly bars (last close of each week); the average is of the last 27 week-end closes including this one; X% = floor(X x ranked), at
/// least 1; a held stock stays while its RS rank is within the top (100 - K)% (ceil); freed cash buys the best-ranked stocks not held, in equal parts. Ties: ticker.
/// Intercept of the least-squares line of y on x.
fn intercept_slope(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    let cov: f64 = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let var: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let b = cov / var;
    (my - b * mx, b)
}

/// Kirkpatrick & Dahlquist pp.538-539: at each month end rank by the alpha of weekly returns on the calendar's (SPY) weekly
/// returns, or by the slope of the weekly closes in percent of the first one; hold the top `top`, sell a name that leaves them.
fn kdta_rs(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params, alpha: bool) -> Vec<P5> {
    let (n, u) = (x.r.len(), &m.u);
    let (top, w) = (pint(p, "top", 10., 1., 50.), if alpha { pint(p, "weeks", 52., 26., 104.) } else { pint(p, "weeks", 26., 13., 104.) });
    let we: Vec<usize> = (0..n).filter(|&k| week_end(x, k)).collect();
    let mut plans: Vec<P5> = vec![];
    let mut held: Vec<(usize, usize)> = vec![]; // (stock, index into plans)
    for s in (0..n).filter(|&k| month_end(x, k) && k >= from && k <= to) {
        // w completed weekly returns need w + 1 closes; the formation close stands for the current week
        let past: Vec<usize> = we.iter().copied().filter(|&k| week(x, k) < week(x, s)).collect();
        if past.len() < w { continue; }
        let wk: Vec<usize> = past[past.len() - w..].iter().copied().chain([s]).collect();
        let rets = |c: &[f64]| wk.windows(2).map(|d| (c[d[1]] / c[d[0]] - 1.) * 100.).collect::<Vec<f64>>();
        let spy = rets(&x.c);
        let weeks: Vec<f64> = (0..wk.len()).map(|i| i as f64).collect();
        let sc: Vec<f64> = (0..m.len()).map(|a| {
            if !(m.live(a, s) || (m.has(a, s) && held.iter().any(|h| h.0 == a))) || !wk.iter().all(|&k| m.has(a, k)) { return f64::NAN; }
            if alpha { intercept_slope(&spy, &rets(&u.c[a])).0 } else { intercept_slope(&weeks, &wk.iter().map(|&k| u.c[a][k] / u.c[a][wk[0]] * 100.).collect::<Vec<_>>()).1 }
        }).collect();
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        if elig.len() < 2 * top { continue; }
        let what = if alpha { "alpha (percent a week)" } else { "slope (percent a week)" };
        let rank = |a: usize| elig.iter().position(|&v| v == a);
        let mut still = vec![];
        for (a, j) in std::mem::take(&mut held) {
            if rank(a).is_some_and(|r| r < top) { still.push((a, j)); continue; }
            let (xi, gone) = m.exit_at(a, s);
            plans[j].x = xi;
            plans[j].xwhy = if gone { "the stock's price file ends".into() } else { format!("sold: no longer in the top {top} by {what} at {}", x.r[s].date) };
        }
        held = still;
        let fresh: Vec<usize> = elig[..top].iter().copied().filter(|&a| !held.iter().any(|h| h.0 == a) && m.can_buy(a, s)).collect();
        for &a in &fresh {
            plans.push(P5 { px: 0., a, dir: 1., i: s, io: false, x: usize::MAX, xo: false, sleeve: 0, size: 0., legs: fresh.len(),
                why: format!("bought: rank {} of {} by {what} {:.3} at {}", rank(a).unwrap() + 1, elig.len(), sc[a], x.r[s].date),
                xwhy: "still held at the end of the data".into() });
            held.push((a, plans.len() - 1));
        }
    }
    plans
}

fn levy(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let (n, u) = (x.r.len(), &m.u);
    let (tp, kp) = (pint(p, "top", 5., 1., 20.), pint(p, "k", 70., 50., 95.));
    // R4 #1039 (Kirkpatrick p.539 options): `weeks` closes in the average (27 = Elton, 26 = Levy's 131 days); `market` = 1 buys only while the calendar (SPY) is above its own average
    let (w, filter) = (pint(p, "weeks", 27., 26., 27.), p.get("market").copied().unwrap_or(0.) >= 0.5); // whole percents: counts by integer arithmetic, no float rounding
    let we: Vec<usize> = (0..n).filter(|&k| week_end(x, k)).collect();
    let mut plans: Vec<P5> = vec![];
    let mut held: Vec<(usize, usize)> = vec![]; // (stock, index into plans)
    for q in w - 1..we.len() {
        let s = we[q];
        if s < from || s > to { continue; }
        let wk = &we[q + 1 - w..=q];
        let mut sc = vec![f64::NAN; m.len()];
        for a in 0..m.len() {
            if !(m.live(a, s) || (m.has(a, s) && held.iter().any(|h| h.0 == a))) || !wk.iter().all(|&k| m.has(a, k)) { continue; }
            sc[a] = u.c[a][s] / (wk.iter().map(|&k| u.c[a][k]).sum::<f64>() / w as f64);
        }
        let elig: Vec<usize> = u.rank(&sc).into_iter().filter(|&a| sc[a].is_finite()).collect();
        if elig.is_empty() { continue; }
        let cnt = elig.len();
        let nsel = (cnt * tp / 100).max(1);
        let stay = (cnt * (100 - kp) + 99) / 100;
        let rank = |a: usize| elig.iter().position(|&v| v == a);
        let mut still = vec![];
        for (a, j) in std::mem::take(&mut held) {
            match rank(a) {
                Some(r) if r < stay => still.push((a, j)),
                other => {
                    let (xi, gone) = m.exit_at(a, s);
                    plans[j].x = xi;
                    plans[j].xwhy = match other { Some(r) => format!("sold: RS rank {} of {} fell below the {}th percentile at {}", r + 1, elig.len(), kp, x.r[s].date), None => if gone { "the stock's price file ends".into() } else { "sold: no RS (missing weekly closes)".into() } };
                }
            }
        }
        held = still;
        let fresh: Vec<usize> = elig.iter().copied().filter(|a| !held.iter().any(|h| h.0 == *a)).take(if filter && x.r[s].close <= wk.iter().map(|&k| x.r[k].close).sum::<f64>() / w as f64 { 0 } else { nsel.saturating_sub(held.len()) }).collect();
        for &a in &fresh {
            plans.push(P5 { px: 0., a, dir: 1., i: s, io: false, x: usize::MAX, xo: false, sleeve: 0, size: 0., legs: fresh.len(),
                why: format!("bought: RS rank {} of {} (price / {w}-week average {:.3}) at {}", rank(a).unwrap() + 1, elig.len(), sc[a], x.r[s].date),
                xwhy: "still held at the end of the data".into() });
            held.push((a, plans.len() - 1));
        }
    }
    plans
}

/// What one stock's file says: orders as (bar, rank, limit for the next day, second unit) and, per bar, whether its close meets
/// the exit. A limit of infinity is a market order at the next open.
type Scan = (Vec<(usize, f64, f64, bool)>, Vec<bool>);

/// Ranked stock slots. After each close, one next-day limit order per empty slot, for the highest-ranked setups of stocks not
/// held; an unfilled order leaves its slot empty that day. A second-unit order counts only for a stock whose first unit was
/// bought the day before, and takes its own slot. Sold at the next open after the exit close.
/// prap1 buys at the open (market order); the other slot cards fill at a limit inside the day.
fn buys_at_open(id: &str) -> bool { id == "prap1_portfolio" }

fn order_slots(x: &Ctx, m: &Members, id: &str, from: usize, to: usize, p: &Params, slots: usize,
               scan: &(dyn Fn(&[Row]) -> Scan + Sync), why: &dyn Fn(f64) -> String, exit_why: &str, exit_after: usize, strict: bool) -> Result<Vec<P5>, String> {
    let n = x.r.len();
    let dir = std::env::var("VAULT_BASKET_DATA_DIR").map_err(|_| "needs_data: the stock basket is not loaded in this engine".to_string())?;
    let cat = crate::baskets::Catalogue::load(std::path::Path::new(&dir)).map_err(|e| format!("needs_data: the stock basket is unavailable ({e})"))?;
    let list = cat.members(basket_for(id, &x.r[0].ticker, p).unwrap_or("us_sp500_past"));
    let index: BTreeMap<&str, usize> = (0..m.len()).map(|a| (m.u.names[a], a)).collect();
    let pos = Members::dates(x);
    // (order day, rank, stock, fill if the order trades, second unit) and the days whose close meets the exit
    type Order = (usize, f64, usize, Option<f64>, bool);
    let workers = crate::summary_workers().max(1);
    let mut orders: Vec<Order> = vec![];
    let mut exits: Vec<Vec<usize>> = vec![vec![]; m.len()];
    for chunk in list.chunks(8 * workers) {
        let got = crate::ordered_parallel_map(chunk.len(), workers, |k| -> Result<Option<(usize, Vec<Order>, Vec<usize>)>, String> {
            let Some(&a) = index.get(chunk[k].symbol.as_str()) else { return Ok(None) };
            let mut rows = cat.adjusted_rows(&chunk[k].key).map_err(|e| format!("needs_data: {}: {e}", chunk[k].symbol))?;
            rows.retain(|r| pos.contains_key(r.date.as_str()));
            let (found, exit) = scan(&rows);
            let e = (0..rows.len()).filter(|&i| exit[i]).map(|i| pos[rows[i].date.as_str()]).collect();
            let o = found.into_iter().filter_map(|(i, rank, limit, second)| {
                let k = pos[rows[i].date.as_str()];
                // R4 #779: not selected on a filler bar; a lapsed order is not replaced
                if m.filler(a, k) || k + 1 >= n || k + 1 < from || k + 1 > to { return None; }
                // the order is good for the next market day only
                let fill = rows.get(i + 1).filter(|r| pos[r.date.as_str()] == k + 1 && m.live(a, k + 1) && (r.low < limit || (!strict && r.low == limit))).map(|r| r.open.min(limit));
                Some((k + 1, rank, a, fill, second))
            }).collect();
            Ok(Some((a, o, e)))
        });
        for r in got { if let Some((a, o, e)) = r? { orders.extend(o); exits[a] = e; } }
    }
    orders.sort_by(|p, q| p.0.cmp(&q.0).then(q.1.total_cmp(&p.1)).then(m.u.names[p.2].cmp(m.u.names[q.2])));
    let mut plans: Vec<P5> = vec![];
    let mut held: Vec<usize> = vec![]; // plans still in a slot
    for day in orders.chunk_by(|p, q| p.0 == q.0) {
        let t = day[0].0;
        held.retain(|&j| plans[j].x > t || (plans[j].x == t && !plans[j].xo));
        let free = slots - held.len();
        let eligible = |o: &&Order| {
            let mut mine = held.iter().filter(|&&j| plans[j].a == o.2);
            let (first, more) = (mine.next(), mine.next());
            if o.4 { first.is_some_and(|&j| plans[j].i + 1 == t) && more.is_none() } else { first.is_none() }
        };
        for &(_, rank, a, fill, second) in day.iter().filter(eligible).take(free).collect::<Vec<_>>() {
            let Some(px) = fill else { continue };
            let e = &exits[a];
            let (xi, gone) = match e.get(e.partition_point(|&k| k < t + exit_after))  // exit_after 1: the fill day's close does not count
             { Some(&k) => m.exit_at(a, k + 1), None => m.exit_at(a, n) };
            held.push(plans.len());
            plans.push(P5 { px, a, dir: 1., i: t, io: buys_at_open(id), x: xi, xo: !gone && xi != usize::MAX, sleeve: 0, size: 1. / slots as f64, legs: 0,
                why: format!("{} {} {}", if second { "second entry, next day under the 2-day SMA on" } else { "set up on" }, x.r[t - 1].date, why(rank)),
                xwhy: if gone { "the stock's price file ends".into() } else { exit_why.into() } });
        }
    }
    Ok(plans)
}

/// Liquidity Filter on printed prices: it is dollar volume, and the basket bars are distribution-adjusted (R4 #755).
fn printed_lf(rows: &[Row], spx: &[Row]) -> Vec<f64> {
    let mut printed = rows.to_vec();
    for r in &mut printed { r.close = crate::baskets::stored_price(r, r.close); }
    crate::connors::liquidity_filter(&printed, spx)
}

/// Swing Traders Edge manual p.4-6: ten slots, ranked by the largest 4-day drop, limit 3% below the close.
fn ste_slots(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Result<Vec<P5>, String> {
    let scan = |rows: &[Row]| -> Scan {
        let s = Ctx::new(rows, &[], &[]);
        let mf = crate::connors::sma(&rows.iter().map(|r| r.volume.map_or(f64::NAN, |v| crate::baskets::stored_price(r, v * r.close))).collect::<Vec<_>>(), 20);
        let o = (4..rows.len()).filter(|&i| crate::books::t2w::ste_setup(&s, &mf, i, (4, 20., 20., 4_000_000.)))
            .map(|i| (i, (s.c[i - 4] - s.c[i]) / s.c[i - 4], s.c[i] * 0.97, false)).collect();
        (o, // scaled bars (R4 #755) can miss an exact tie by one ulp (HWM 1996-04-15), hence the 1e-9
        (0..rows.len()).map(|i| s.c[i] >= s.ma5[i] * (1. - 1e-9)).collect())
    };
    order_slots(x, m, "t2w_ste_portfolio", from, to, p, 10, &scan, &|drop| format!("(fell {:.2}% over 4 days); limit 3% below that close filled", drop * 100.),
                "close at or above its 5-day SMA; sold at the next open", 0, false)
}

/// R3/R4 Guide p.6 (rules 1-8) and p.9: base rules, 10 or 20 slots, highest 100-day HV first, limit 5% below the close.
fn r3r4_slots(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Result<Vec<P5>, String> {
    let spx = PRELOADED.get().and_then(|d| d.get("SPX")).ok_or("needs_data: the Liquidity Filter needs the SPX benchmark's close and volume, which are not loaded")?;
    let scan = |rows: &[Row]| -> Scan {
        let mut s = Ctx::new(rows, spx, &[]);
        s.lf = printed_lf(rows, spx);
        let trend = crate::connors::sma(&s.c, 200);
        let o = (4..rows.len()).filter(|&i| crate::books::r3r4::base_setup(&s, &trend, i)).map(|i| (i, s.hv100[i], s.c[i] * 0.95, false)).collect();
        // same one-ulp tie on scaled bars for "above" (HWM 1996-09-27)
        (o, (0..rows.len()).map(|i| s.c[i] > s.ma5[i] * (1. + 1e-9)).collect())
    };
    order_slots(x, m, "r3r4_portfolio", from, to, p, pint(p, "slots", 10., 10., 20.), &scan, &|hv| format!("(HV(100) {hv:.1}); limit 5% below that close filled"),
                "close above its 5-day SMA; sold at the next open", 0, false)
}

/// Raptor deck and intro rules 2-10: 10, 20 or 50 slots, highest 100-day HV first, bought and sold at the next open.
fn prap1_slots(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Result<Vec<P5>, String> {
    let spx = PRELOADED.get().and_then(|d| d.get("SPX")).ok_or("needs_data: the rules need the SPX benchmark's close and volume, which are not loaded")?;
    let bench = crate::connors::hv_ddof(&spx.iter().map(|r| r.close).collect::<Vec<_>>(), 100, 0.);
    let bench: BTreeMap<&str, f64> = spx.iter().zip(bench).map(|(r, v)| (r.date.as_str(), v)).collect();
    let scan = |rows: &[Row]| -> Scan {
        let mut s = Ctx::new(rows, spx, &[]);
        s.lf = printed_lf(rows, spx);
        let (trend, ma2, hv) = (crate::connors::sma(&s.c, 200), crate::connors::sma(&s.c, 2), crate::connors::hv_ddof(&s.c, 100, 0.));
        let exit: Vec<bool> = (0..rows.len()).map(|i| s.rsi2[i] > 75.).collect();
        let (mut o, mut under) = (vec![], 0);
        for i in 0..rows.len() {
            under = if s.c[i] < ma2[i] { under + 1 } else { 0 };
            let b = bench.get(rows[i].date.as_str()).copied().unwrap_or(f64::NAN);
            if !(under == 5 && s.c[i] > trend[i] && s.rsi2[i] < 75. && s.adx10[i] > 35. && s.lf[i] > 300. && hv[i] >= 2. * b) { continue; }
            o.push((i, hv[i], f64::INFINITY, false));
            if i + 1 < rows.len() && !exit[i + 1] && s.c[i + 1] < ma2[i + 1] { o.push((i + 1, hv[i + 1], f64::INFINITY, true)); }
        }
        (o, exit)
    };
    order_slots(x, m, "prap1_portfolio", from, to, p, pint(p, "slots", 10., 10., 50.), &scan, &|hv| format!("(HV(100) {hv:.1}); bought at the open"),
                "RSI(2) above 75; sold at the next open", 0, false)
}

/// Raptor-II Guidebook p.5-9, deck slides 9, 30, 33: 10, 15 or 20 slots, highest 100-day HV first, limit 8% below the close.
fn prap2_slots(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Result<Vec<P5>, String> {
    let spx = PRELOADED.get().and_then(|d| d.get("SPX")).ok_or("needs_data: the Liquidity Filter needs the SPX benchmark's close and volume, which are not loaded")?;
    let scan = |rows: &[Row]| -> Scan {
        let mut s = Ctx::new(rows, spx, &[]);
        s.lf = printed_lf(rows, spx);
        let (long, short, hv) = (crate::connors::sma(&s.c, 200), crate::connors::sma(&s.c, 20), crate::connors::hv_ddof(&s.c, 100, 0.));
        let o = (5..rows.len()).filter(|&i| {
            let c = &s.c;
            c[i] > long[i] && c[i] < short[i] && s.rsi2[i] < 5. && s.adx10[i] > 20. && hv[i] > 20. && s.lf[i] > 3.
                && (c[i] / c[i - 5] < 0.85 || c[i] / c[i - 2] < 0.925)
        }).map(|i| (i, hv[i], s.c[i] * 0.92, false)).collect();
        (o, (0..rows.len()).map(|i| s.rsi2[i] > 70.).collect())
    };
    order_slots(x, m, "prap2_portfolio", from, to, p, pint(p, "slots", 10., 10., 20.), &scan, &|hv| format!("(HV(100) {hv:.1}); limit 8% below that close filled"),
                "RSI(2) above 70; sold at the next open", 1, true)
}

/// Daragan, Short-Term Trading Analysis ch.2-6: least-squares trend T and deviation D over the last N closes, i = 1..N.
fn daragan_td(c: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    let (mut t, mut d) = (vec![f64::NAN; c.len()], vec![f64::NAN; c.len()]);
    let nf = n as f64;
    let (si, sii) = (nf * (nf + 1.) / 2., nf * (nf + 1.) * (2. * nf + 1.) / 6.);
    for j in 32..c.len() { // at least 32 trading days of history before the day of analysis (p.25)
        let w = &c[j + 1 - n..=j];
        let sp: f64 = w.iter().sum();
        let sip: f64 = w.iter().enumerate().map(|(i, p)| (i + 1) as f64 * p).sum();
        let bb = (nf * sip - si * sp) / (nf * sii - si * si);
        let aa = (sp - bb * si) / nf;
        let sig = (w.iter().enumerate().map(|(i, p)| (p - aa - bb * (i + 1) as f64).powi(2)).sum::<f64>() / nf).sqrt();
        let fit = aa + bb * nf;
        t[j] = bb / fit * 100.;
        // a flat window has no deviation (0/0): its rounding noise must not enter the day's normalisation
        if sig > 0. && w.iter().any(|p| *p != w[0]) { d[j] = (w[n - 1] - fit) / sig; }
    }
    (t, d)
}
fn zscores(v: &[f64]) -> Vec<f64> {
    let f: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if f.len() < 2 { return vec![f64::NAN; v.len()]; }
    let mu = f.iter().sum::<f64>() / f.len() as f64;
    let sd = (f.iter().map(|x| (x - mu).powi(2)).sum::<f64>() / f.len() as f64).sqrt();
    v.iter().map(|x| if sd > 0. { (x - mu) / sd } else { f64::NAN }).collect()
}
/// `basic` = STTA ch.5: no level of selection, the two smallest CLO1/CLO0 are bought even if they rose (p.31).
fn dgstt(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params, basic: bool) -> Vec<P5> {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let level = 1. - p.get("drop").copied().unwrap_or(10.).clamp(0., 50.) / 100.;
    let td: Vec<[Vec<f64>; 4]> = (0..na).map(|a| {
        let ix = m.ix(a);
        let c: Vec<f64> = ix.iter().map(|&k| u.c[a][k]).collect();
        let mut out: [Vec<f64>; 4] = std::array::from_fn(|_| vec![f64::NAN; n]);
        for (f, len) in [16usize, 32].into_iter().enumerate() {
            let (t, d) = daragan_td(&c, len);
            for (j, &k) in ix.iter().enumerate() { out[2 * f][k] = t[j]; out[2 * f + 1][k] = d[j]; }
        }
        out
    }).collect();
    let mut plans = vec![];
    for t in from.max(1)..=to.min(n - 1) {
        let t0 = t - 1; // day #0, the day of analysis
        let z: Vec<Vec<f64>> = (0..4).map(|f| zscores(&td.iter().map(|v| v[f][t0]).collect::<Vec<_>>())).collect();
        let mut cand: Vec<(f64, usize)> = (0..na).filter(|&a| ((z[0][a] < -1. && z[1][a] < -1.) || (z[2][a] < -1. && z[3][a] < -1.)) && m.live(a, t) && m.has(a, t0))
            .map(|a| (u.c[a][t] / u.c[a][t0], a)).collect();
        cand.sort_by(|p, q| p.0.total_cmp(&q.0).then(u.names[p.1].cmp(u.names[q.1])));
        if cand.len() < 2 || !(basic || (cand[0].0 < level && cand[1].0 < level)) { continue; }
        for &(r, a) in &cand[..2] {
            let (xi, gone) = m.exit_at(a, (t + 3).min(n));
            plans.push(P5 { px: 0., a, dir: 1., i: t, io: false, x: xi, xo: !gone, sleeve: t % 3, size: 0., legs: 2,
                why: format!("potentially bullish on {} (T-D cell 13 in the 16 or 32 day frame), {} on day 1, one of the two lowest closes to the previous close of the {} listed", x.r[t0].date, pct(r - 1.), cand.len()),
                xwhy: if gone { "the stock's price file ends".into() } else { "sold at the open of day 4".into() } });
        }
    }
    plans
}

/// The indicators are computed once; the returned planner takes the entries the account could not pay for.
fn hmrw<'a>(x: &'a Ctx<'a>, m: &'a Members, from: usize, to: usize, p: &Params) -> impl Fn(&std::collections::BTreeSet<(usize, usize)>) -> Vec<P5> + 'a {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let rn = pint(p, "rsi_n", 2., 2., 14.);
    let (lim, hvmax) = (p.get("rsi").copied().unwrap_or(15.), p.get("hv").copied().unwrap_or(35.));
    let spy = crate::connors::sma(&x.c, 200);
    let ind: Vec<[Vec<f64>; 3]> = (0..na).map(|a| [m.own(a, &u.c[a], |c| crate::connors::sma(c, 200)), m.own(a, &u.c[a], |c| crate::connors::rsi(c, rn)), m.own(a, &u.c[a], |c| crate::connors::hv(c, 100))]).collect();
    let down2: Vec<Vec<f64>> = (0..na).map(|a| m.own(a, &u.c[a], |c| (0..c.len()).map(|j| if j >= 2 && c[j] < c[j - 1] && c[j - 1] < c[j - 2] { 1. } else { 0. }).collect())).collect();
    let we: Vec<usize> = (0..n).filter(|&k| week_end(x, k)).collect();
    move |unfunded| {
    let mut plans: Vec<P5> = vec![];
    for (wi, &w) in we.iter().enumerate() {
        if w < from || w > to || !(x.c[w] > spy[w]) { continue; }
        let mut q: Vec<usize> = (0..na).filter(|&a| m.live(a, w) && u.c[a][w] > ind[a][0][w] && down2[a][w] == 1. && ind[a][1][w] < lim && ind[a][2][w] < hvmax).collect();
        q.sort_by(|&a, &b| ind[b][2][w].total_cmp(&ind[a][2][w]).then(u.names[a].cmp(u.names[b])));
        let nq = q.len();
        let busy = plans.iter().filter(|p| p.i < w && p.x > w).count(); // positions whose exit was delayed by a missing bar
        q.retain(|&a| !plans.iter().any(|p| p.a == a && p.i < w && p.x > w) && !unfunded.contains(&(a, w)));
        for (r, &a) in q.iter().take(10usize.saturating_sub(busy)).enumerate() {
            let (xi, gone) = m.exit_at(a, we.get(wi + 1).copied().unwrap_or(n)); // no later week end: held, or sold where its file ends
            plans.push(P5 { px: 0., a, dir: 1., i: w, io: false, x: xi, xo: false, sleeve: 0, size: 0.1, legs: 0,
                why: format!("week-end {}: index above its 200-day SMA; above its 200-day SMA, down 2 days, RSI({rn}) {:.1} < {lim}, HV100 {:.1} < {hvmax}; {} of {nq} by highest HV100", x.r[w].date, ind[a][1][w], ind[a][2][w], r + 1),
                xwhy: if gone { "the stock's price file ends".into() } else { "sold at the next week-end close".into() } });
        }
    }
    plans
    }
}

/// Metelski & Sobieraj (JRFM 2022) s.2.2: each close, rank the basket's stocks on that day's trading volume and hold the top `n` (30), equal weight.
/// Stocks that leave the top n are sold at the next open and the entrants bought at it with the cash that frees up, split equally. `dollars` (default) ranks on volume x close; otherwise on the share count.
fn mscvc<'a>(x: &'a Ctx<'a>, m: &'a Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let top_n = pint(p, "n", 30., 1., 100.);
    let dollars = p.get("volume").copied().unwrap_or(0.) < 0.5; // 0 = dollar volume (the paper's own concentration axis, Figs 4-5), 1 = share count
    let mut plans: Vec<P5> = vec![];
    let mut held: Vec<(usize, usize)> = vec![]; // (stock, plan)
    for t in from.saturating_sub(1)..to.min(n - 1) {
        // volume on day t (shares = dollar volume / close); a stock without a bar or a volume that day is not ranked
        let mut r: Vec<(usize, f64)> = (0..na).filter(|&a| m.has(a, t) && ok(m.dv[a][t])).map(|a| (a, if dollars { m.dv[a][t] } else { m.dv[a][t] / m.stored_close(x, a, t) })).collect();
        r.sort_by(|a, b| b.1.total_cmp(&a.1).then(u.names[a.0].cmp(u.names[b.0])));
        let top: Vec<(usize, usize)> = r.iter().take(top_n).enumerate().map(|(i, v)| (v.0, i + 1)).collect();
        let mut kept = vec![];
        for (a, j) in std::mem::take(&mut held) {
            if top.iter().any(|v| v.0 == a) { kept.push((a, j)); continue; }
            let (xi, gone) = m.exit_at(a, t + 1);
            plans[j].x = xi; plans[j].xo = !gone && xi != usize::MAX;
            plans[j].xwhy = if gone { "the stock's price file ends".into() } else { format!("out of the top {top_n} by volume at the close of {}; sold at the next open", x.r[t].date) };
        }
        held = kept;
        // entrants: the day's freed cash is split equally among them (size 0 = free cash / legs), so one pass plans the account and nothing is skipped
        let ent: Vec<(usize, usize)> = top.iter().copied().filter(|&(a, _)| !held.iter().any(|h| h.0 == a) && m.can_buy(a, t + 1) && ok(u.o[a][t + 1])).collect();
        for &(a, rank) in &ent {
            if !m.filler(a, t + 1) { held.push((a, plans.len())); }
            plans.push(P5 { px: 0., a, dir: 1., i: t + 1, io: true, x: usize::MAX, xo: false, sleeve: 0, size: 0., legs: ent.len(),
                why: format!("top {top_n} by {} on {}: rank {rank} of {}; bought at the next open", if dollars { "dollar volume" } else { "share volume" }, x.r[t].date, r.len()), xwhy: String::new() });
        }
    }
    plans
}

/// `unfunded`: (stock, bar) entries the account could not pay for (no free cash); they are not bought and keep their slot open.
/// Bandy p.420 rotation: score = 50 - RSI, ranked by |score|; a positive score is held long, a negative one short, 25% of
/// equity each, at most 4; held until its rank is worse than 5 or its score is zero or changes sign. Orders at the next open.
fn rsi_rotation<'a>(x: &'a Ctx<'a>, m: &'a Members, from: usize, to: usize, p: &Params) -> impl Fn(&std::collections::BTreeSet<(usize, usize)>) -> Vec<P5> + 'a {
    let (n, na, len) = (x.r.len(), m.len(), pint(p, "rsi_n", 14., 2., 50.));
    let score: Vec<Vec<f64>> = (0..na).map(|a| m.own(a, &m.u.c[a], |c| crate::connors::rsi(c, len).iter().map(|r| 50. - r).collect())).collect();
    // per bar: the traded stocks with a non-zero score, best first; only the first 5 matter
    let top: Vec<Vec<usize>> = (0..=to.min(n - 1)).map(|k| {
        if k < from { return vec![]; }
        let mut q: Vec<usize> = (0..na).filter(|&a| m.live(a, k) && score[a][k].is_finite() && score[a][k] != 0.).collect();
        q.sort_by(|&a, &b| score[b][k].abs().total_cmp(&score[a][k].abs()).then(m.u.names[a].cmp(m.u.names[b])));
        q.truncate(5);
        q
    }).collect();
    move |unfunded| {
        let mut held: Vec<(usize, usize)> = vec![]; // (plan, member)
        let mut plans: Vec<P5> = vec![];
        for k in from..top.len() {
            let mut still = vec![];
            for (j, a) in std::mem::take(&mut held) {
                let pl = &mut plans[j];
                let s = score[a][k];
                if k >= pl.i && m.live(a, k) {
                    let why = if s == 0. { Some("score 50 - RSI is zero".to_string()) }
                        else if s * pl.dir < 0. { Some(format!("score 50 - RSI changed sign ({s:.1})")) }
                        else if !top[k].contains(&a) { Some(format!("score {s:.1}: rank below 5")) } else { None };
                    if let Some(why) = why { let (xi, gone) = m.exit_at(a, k + 1); pl.x = xi; pl.xo = !gone; pl.xwhy = format!("{why} at the close of {}", x.r[k].date); continue; }
                }
                if k == m.last[a] && m.exit_at(a, k + 1).1 { pl.x = k; pl.xo = false; pl.xwhy = "the stock's price file ends".into(); continue; }
                still.push((j, a));
            }
            held = still;
            if k + 1 > to.min(n - 1) { continue; }
            let mut free = 4usize.saturating_sub(held.len());
            for (r, &a) in top[k].iter().enumerate() {
                if free == 0 { break; }
                if held.iter().any(|h| h.1 == a) || unfunded.contains(&(a, k + 1)) { continue; }
                free -= 1;
                if !m.live(a, k + 1) { continue; } // no trading on the fill day: the order lapses, it is not passed on (#779)
                let s = score[a][k];
                plans.push(P5 { px: 0., a, dir: s.signum(), i: k + 1, io: true, x: usize::MAX, xo: false, sleeve: 0, size: 0.25, legs: 0,
                    why: format!("{} at the open: score 50 - RSI({len}) {s:.1} at the close of {}, rank {}", if s > 0. { "bought" } else { "sold short" }, x.r[k].date, r + 1),
                    xwhy: String::new() });
                held.push((plans.len() - 1, a));
            }
        }
        plans
    }
}

fn alpha_wmr<'a>(x: &'a Ctx<'a>, m: &'a Members, from: usize, to: usize, p: &Params) -> impl Fn(&std::collections::BTreeSet<(usize, usize)>) -> Vec<P5> + 'a {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let rn = pint(p, "rsi_n", 2., 2., 4.);
    let (lo, hi, stop) = (p.get("entry").copied().unwrap_or(20.), p.get("exit").copied().unwrap_or(80.), p.get("stop_pct").copied().unwrap_or(10.) / 100.);
    let slots = pint(p, "slots", 10., 1., 50.);
    let hv: Vec<Vec<f64>> = (0..na).map(|a| m.own(a, &u.c[a], |c| crate::connors::hv(c, 100))).collect();
    let adv: Vec<Vec<f64>> = (0..na).map(|a| m.own(a, &m.dv[a], |v| crate::connors::sma(v, 200))).collect();
    // weekly RSI: the stock's last real close of each Monday-Sunday week, written on the anchor's last bar of that week
    let wk: Vec<usize> = (0..n).filter(|&k| k + 1 == n || week(x, k) != week(x, k + 1)).collect();
    let wrsi: Vec<Vec<f64>> = (0..na).map(|a| {
        let mut ends = vec![]; let mut start = 0;
        for &e in &wk { if let Some(j) = (start..=e).rev().find(|&j| m.has(a, j)) { ends.push((e, u.c[a][j])); } start = e + 1; }
        let r = crate::connors::rsi(&ends.iter().map(|v| v.1).collect::<Vec<_>>(), rn);
        let mut out = vec![f64::NAN; n]; for (q, &(e, _)) in ends.iter().enumerate() { out[e] = r[q]; } out
    }).collect();
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k)).collect();
    move |unfunded| {
    let (mut liquid, mut mi) = (vec![false; na], 0usize);
    let mut held: Vec<(usize, usize)> = vec![]; // (plan, member)
    let mut plans: Vec<P5> = vec![];
    for k in 0..=to.min(n - 1) {
        while mi < me.len() && me[mi] <= k {
            // the 500 most liquid by 200-day average dollar volume, set at each month's last close
            let s = me[mi];
            let mut r: Vec<usize> = (0..na).filter(|&a| adv[a][s].is_finite()).collect();
            r.sort_by(|&a, &b| adv[b][s].total_cmp(&adv[a][s]).then(u.names[a].cmp(u.names[b])));
            liquid = vec![false; na]; for &a in r.iter().take(500) { liquid[a] = true; }
            mi += 1;
        }
        if k < from { continue; }
        let is_we = week_end(x, k);
        let (mut still, mut sold) = (vec![], vec![]);
        for (j, a) in std::mem::take(&mut held) {
            let pl = &mut plans[j];
            if m.has(a, k) && k > pl.i {
                let entry = u.c[a][pl.i];
                if u.c[a][k] < entry * (1. - stop) { pl.x = k; pl.xwhy = format!("close {:.4} more than {}% below the entry {:.4}", u.c[a][k], stop * 100., entry); sold.push(a); continue; }
                if is_we && wrsi[a][k] > hi { pl.x = k; pl.xwhy = format!("weekly RSI({rn}) {:.1} > {hi}", wrsi[a][k]); sold.push(a); continue; }
            }
            if k == m.last[a] && m.exit_at(a, k + 1).1 { pl.x = k; pl.xwhy = "the stock's price file ends".into(); continue; }
            still.push((j, a));
        }
        held = still;
        if !is_we || k < 126 || !(x.c[k] / x.c[k - 126] - 1. > 0.) || held.len() >= slots { continue; }
        let mut q: Vec<usize> = (0..na).filter(|&a| liquid[a] && m.live(a, k) && wrsi[a][k] < lo && hv[a][k].is_finite() && !held.iter().any(|h| h.1 == a) && !sold.contains(&a) && !unfunded.contains(&(a, k))).collect();
        q.sort_by(|&a, &b| hv[a][k].total_cmp(&hv[b][k]).then(u.names[a].cmp(u.names[b])));
        let free = slots - held.len();
        for &a in q.iter().take(free) {
            plans.push(P5 { px: 0., a, dir: 1., i: k, io: false, x: usize::MAX, xo: false, sleeve: 0, size: 1. / slots as f64, legs: 0,
                why: format!("week-end {}: index 126-day return {} > 0; weekly RSI({rn}) {:.1} < {lo}; HV100 {:.1}, lowest first of {} candidates for {free} open slot(s)", x.r[k].date, pct(x.c[k] / x.c[k - 126] - 1.), wrsi[a][k], hv[a][k], q.len()),
                xwhy: String::new() });
            if k == m.last[a] && m.exit_at(a, k + 1).1 { let pl = plans.last_mut().unwrap(); pl.x = k; pl.xwhy = "the stock's price file ends".into(); continue; } // sold at this close
            held.push((plans.len() - 1, a));
        }
    }
    plans
    }
}

/// Jansen, Machine Learning for Algorithmic Trading (2nd ed.) Ch.4-5 (pdf pp.139-141, 167-169), the MeanReversion factor: at each week's last close, for the stocks among the `screen` (1000) highest 30-day
/// average dollar volume, z = (the latest 21-day return - the mean of the last 252 21-day returns) / their sample standard deviation (the 252 include the latest); long the `n` (25) lowest z, short the `n` highest;
/// the orders go in at the next bar's open and the vintage is replaced at the following week's open (a name that stays is sold and bought again, the same equal weight).
fn jansen_mr(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let (nsel, screen, long_only) = (pint(p, "n", 25., 1., 200.), pint(p, "screen", 1000., 10., 5000.), p.get("long_only").copied().unwrap_or(0.) >= 0.5);
    let z: Vec<Vec<f64>> = (0..na).map(|a| m.own(a, &u.c[a], |c| {
        let l = c.len();
        let r: Vec<f64> = (0..l).map(|t| if t >= 21 { c[t] / c[t - 21] - 1. } else { f64::NAN }).collect();
        let (mut s1, mut s2) = (vec![0.; l + 1], vec![0.; l + 1]);
        for t in 0..l { let v = if r[t].is_finite() { r[t] } else { 0. }; s1[t + 1] = s1[t] + v; s2[t + 1] = s2[t] + v * v; }
        (0..l).map(|t| {
            if t < 21 + 251 { return f64::NAN; }
            let (a, b) = (t - 251, t + 1); let w = 252.;
            let (m1, v) = ((s1[b] - s1[a]) / w, (s2[b] - s2[a] - (s1[b] - s1[a]).powi(2) / w) / (w - 1.));
            if v > 0. { (r[t] - m1) / v.sqrt() } else { f64::NAN }
        }).collect()
    })).collect();
    let adv: Vec<Vec<f64>> = (0..na).map(|a| m.own(a, &m.dv[a], |d| {
        let l = d.len();
        (0..l).map(|t| if t >= 29 && d[t - 29..=t].iter().all(|v| v.is_finite()) { d[t - 29..=t].iter().sum::<f64>() / 30. } else { f64::NAN }).collect()
    })).collect();
    let wk: Vec<usize> = (0..n.saturating_sub(1)).filter(|&k| week_end(x, k)).collect();
    let mut plans = vec![];
    for (q, &k) in wk.iter().enumerate() {
        let ei = k + 1;
        if ei < from || ei > to { continue; }
        let mut el: Vec<usize> = (0..na).filter(|&a| m.live(a, k) && z[a][k].is_finite() && adv[a][k].is_finite()).collect();
        el.sort_by(|&a, &b| adv[b][k].total_cmp(&adv[a][k]).then(u.names[a].cmp(u.names[b])));
        el.truncate(screen);
        if el.len() < 2 * nsel { continue; }
        el.sort_by(|&a, &b| z[a][k].total_cmp(&z[b][k]).then(u.names[a].cmp(u.names[b])));
        let xe = wk.get(q + 1).map_or(n, |&k2| k2 + 1);
        let mut sel: Vec<(usize, f64, usize)> = el[..nsel].iter().enumerate().map(|(r, &a)| (a, 1., r + 1)).collect();
        if !long_only { sel.extend(el[el.len() - nsel..].iter().rev().enumerate().map(|(r, &a)| (a, -1., r + 1))); }
        let sel: Vec<_> = sel.into_iter().filter(|&(a, _, _)| m.can_buy(a, ei) && u.o[a][ei].is_finite()).collect();
        let legs = sel.len();
        for (a, dir, r) in sel {
            let (xi, gone) = m.exit_at(a, xe);
            plans.push(P5 { px: 0., a, dir, i: ei, io: true, x: xi, xo: !gone, sleeve: 0, size: 0., legs,
                why: format!("week-end {}: MeanReversion z {:+.2}, {} {r} of {} screened stocks ({} lowest first)", x.r[k].date, z[a][k], if dir > 0. { "lowest" } else { "highest" }, el.len(), nsel),
                xwhy: if gone { "the stock's price file ends".into() } else { "weekly rebalance: the stock is no longer wanted or is re-bought at the same weight".into() } });
        }
    }
    plans
}

/// Lo-MacKinlay eq. 5.3.1: at each week's last close, weight -(1/N)(last week's return - the equal-weighted mean); long and short are each half of equity.
/// Lo and MacKinlay's week (pdf p.132 footnote 4): Wednesday's close, Thursday's when the market is closed on Wednesday, else Tuesday's.
/// `days` are day numbers in order. A week whose Wednesday is not yet in the data has no bar.
fn wednesday_weeks(days: &[i64]) -> Vec<usize> {
    let week = |d: i64| (d + 3).div_euclid(7);
    let mut out = vec![];
    for k in 0..days.len() {
        if k > 0 && week(days[k - 1]) == week(days[k]) { continue; }
        let w = week(days[k]);
        let pick = [2, 3, 1].iter().find_map(|&wd| (k..days.len()).take_while(|&j| week(days[j]) == w).find(|&j| (days[j] + 3).rem_euclid(7) == wd));
        let wednesday = w * 7 - 1;
        if let Some(j) = pick { if days[days.len() - 1] >= wednesday { out.push(j); } }
    }
    out
}

/// Old Mirant (cancelled) and new Mirant in one file; 5-10 Jan 2006 carry the old shares' factor 15.362 on the new shares' prices
/// (21.96 -> 367.23 -> 24.98). A wrong series, left out (R4 #666).
const LOMK_BAD_SERIES: &str = "MIR-201012";

fn contrarian(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params) -> Vec<P5> {
    let (n, u, lag) = (x.r.len(), &m.u, pint(p, "lag", 1., 1., 4.));
    let wk = wednesday_weeks(&x.r.iter().map(|r| crate::day_number(&r.date)).collect::<Vec<_>>());
    let mut plans = vec![];
    for q in lag..wk.len() {
        let (k, a0, a1) = (wk[q], wk[q - lag], wk[q - lag + 1]);
        if k > to { break; }
        if k < from { continue; }
        let r: Vec<(usize, f64)> = (0..m.len()).filter(|&a| m.u.names[a] != LOMK_BAD_SERIES && m.has(a, a0) && m.has(a, a1) && m.live(a, k)).map(|a| (a, u.c[a][a1] / u.c[a][a0] - 1.)).collect();
        if r.len() < 2 { continue; }
        let mean = r.iter().map(|v| v.1).sum::<f64>() / r.len() as f64;
        let side: f64 = r.iter().map(|v| (v.1 - mean).abs()).sum::<f64>() / 2.; // the two sides are equal because the gaps sum to zero
        if !(side > 0.) { continue; }
        let xe = wk.get(q + 1).copied().unwrap_or(n);
        let legs = r.len();
        for (a, ri) in r {
            if ri == mean { continue; }
            let (xi, gone) = m.exit_at(a, xe);
            plans.push(P5 { px: 0., a, dir: if ri < mean { 1. } else { -1. }, i: k, io: false, x: xi, xo: false, sleeve: 0, size: 0.5 * (ri - mean).abs() / side, legs,
                why: format!("week to {}: return {} against the market's {}", x.r[a1].date, pct(ri), pct(mean)),
                xwhy: if gone { "the stock's price file ends".into() } else { "weekly re-formation".into() } });
        }
    }
    plans
}

/// Lane K4: Bandy, Quantitative Trading Systems (2007) Fig 16.14 (p.212-213): MA8/MA7 cross of each stock's own closes, filled at that close, two positions of half the equity
/// (less when cash is short), exits first, buys ordered by the absolute value of PositionScore = -ROC(C,5) (AmiBroker's ranking rule); a buy without a free slot is dropped.
fn ma_rank(m: &Members, from: usize, to: usize) -> Vec<P5> {
    let u = &m.u;
    // per bar: the stocks whose MA8 crosses above MA7 there (with ROC5 in percent), and each stock's down-cross bars
    let mut buys: BTreeMap<usize, Vec<(usize, f64)>> = BTreeMap::new();
    let mut sells: Vec<Vec<usize>> = vec![vec![]; m.len()];
    for a in 0..m.len() {
        let ix = m.ix(a);
        let c: Vec<f64> = ix.iter().map(|&k| u.c[a][k]).collect();
        let ma = |i: usize, n: usize| c[i + 1 - n..=i].iter().sum::<f64>() / n as f64;
        // sign of MA8 - MA7; equal averages (common on penny prices) must not turn into a cross by rounding noise
        let side = |i: usize| { let (s, l) = (ma(i, 8), ma(i, 7)); if (s - l).abs() <= 1e-11 * l.abs() { 0 } else if s > l { 1 } else { -1 } };
        for i in 8..c.len() {
            let (now, was) = (side(i), side(i - 1));
            if now > 0 && was <= 0 { buys.entry(ix[i]).or_default().push((a, 100. * (c[i] / c[i - 5] - 1.))); }
            if now < 0 && was >= 0 { sells[a].push(ix[i]); }
        }
    }
    let mut plans: Vec<P5> = vec![];
    let mut held: Vec<(usize, usize)> = vec![]; // (stock, exit bar)
    for k in from..=to {
        held.retain(|h| h.1 > k);
        let Some(mut c) = buys.remove(&k) else { continue };
        c.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then_with(|| u.names[a.0].cmp(u.names[b.0])));
        for (a, roc) in c {
            if held.len() >= 2 { break; }
            if m.filler(a, k) || held.iter().any(|h| h.0 == a) { continue; }
            let sell = sells[a].get(sells[a].partition_point(|&j| j <= k)).copied();
            let (x, gone) = match sell { Some(j) => m.exit_at(a, j), None => if m.exit_at(a, usize::MAX).1 { (m.last[a], true) } else { (usize::MAX, false) } };
            held.push((a, x));
            plans.push(P5 { px: 0., a, dir: 1., i: k, io: false, x, xo: false, sleeve: 0, size: 0.5, legs: 1, why: format!("8-day average crossed above the 7-day; 5-day change {roc:.2}% (PositionScore {:.2})", -roc),
                xwhy: if gone { "the stock's price file ends".into() } else { "8-day average crossed below the 7-day".into() } });
        }
    }
    plans
}

/// Active Trader Feb 2002 pp.58-59: 9-day EMA of the close ratio A/B against its value 9 days ago, stop-and-reverse at the next
/// joint open. Members come as pairs (A, B); each pair owns one sleeve; leg money is in the book's share ratio (1/ATR9 each).
fn pair_ema(x: &Ctx, m: &Members, from: usize, to: usize) -> Vec<P5> {
    let mut plans: Vec<P5> = vec![];
    let end = m.end(false).unwrap_or(0);
    for s in 0..m.len() / 2 {
        let (a, b) = (2 * s, 2 * s + 1);
        let j: Vec<usize> = (0..x.r.len()).filter(|&k| m.has(a, k) && m.has(b, k)).collect();
        let mut ema: Vec<f64> = vec![];
        for &k in &j { let r = m.u.c[a][k] / m.u.c[b][k]; ema.push(ema.last().map_or(r, |&e| e + 0.2 * (r - e))); }
        let (mut side, mut wanted, mut legs) = (0.0f64, 0.0f64, Vec::<usize>::new());
        for t in 1..j.len() {
            let (sig, f) = (t - 1, j[t]);
            if f > to { break; }
            // 9 closes for the average and 9 more for the comparison
            if sig >= 17 && ema[sig] != ema[sig - 9] { wanted = if ema[sig] > ema[sig - 9] { 1. } else { -1. }; }
            let (atr_a, atr_b, oa, ob) = (m.atr9[a][j[sig]], m.atr9[b][j[sig]], m.u.o[a][f], m.u.o[b][f]);
            if f < from || wanted == side || !(ok(atr_a) && ok(atr_b) && ok(oa) && ok(ob)) { continue; }
            for p in legs.drain(..) { plans[p].x = f; plans[p].xo = true; plans[p].xwhy = "reversed".into(); }
            side = wanted;
            let (na, nb) = (oa / atr_a, ob / atr_b);
            let why = format!("EMA9 of {}/{} is {} its value 9 days ago on {}", m.u.names[a], m.u.names[b], if side > 0. { "above" } else { "below" }, x.r[j[sig]].date);
            for (leg, dir, share) in [(a, side, na / (na + nb)), (b, -side, nb / (na + nb))] {
                legs.push(plans.len());
                plans.push(P5 { px: 0., a: leg, dir, i: f, io: true, x: usize::MAX, xo: false, sleeve: s, size: -share, legs: 0, why: why.clone(), xwhy: String::new() });
            }
        }
        // one of the two files ends before the others: both legs close at the pair's last joint close
        if let Some(&last) = j.last() { if last < end && last <= to { for p in legs { plans[p].x = last; plans[p].xwhy = "a stock's price file ends".into(); } } }
    }
    plans
}

/// Active Trader Jan 2002 pp.64-65 and Apr 2002 pp.62-63: long the weakest and short the strongest of the list by 5-day ROC at the next
/// open (reversed by the Apr 2002 rule while the Nasdaq 100 trend is down), only when both are free; each leg out at the sixth open.
fn pair_roc(x: &Ctx, m: &Members, from: usize, to: usize, up: Option<&[Option<bool>]>) -> Vec<P5> {
    let mut plans: Vec<P5> = vec![];
    let mut busy = vec![0usize; m.len()];
    for f in from.max(6)..=to {
        let s = f - 1;
        let trend = match up { None => true, Some(u) => match u[s] { Some(v) => v, None => continue } };
        let (mut lo, mut hi): (Option<(f64, usize)>, Option<(f64, usize)>) = (None, None);
        for a in 0..m.len() {
            if !(m.live(a, s) && m.has(a, s - 5)) { continue; }
            let r = m.u.c[a][s] / m.u.c[a][s - 5] - 1.;
            if lo.is_none_or(|(v, _)| r < v) { lo = Some((r, a)); }
            if hi.is_none_or(|(v, _)| r > v) { hi = Some((r, a)); }
        }
        let (Some((rl, l)), Some((rh, h))) = (lo, hi) else { continue };
        if l == h || busy[l] > f || busy[h] > f || !(ok(m.u.o[l][f]) && ok(m.u.o[h][f])) { continue; }
        let legs = if trend { [(l, 1.0, "weakest", rl), (h, -1.0, "strongest", rh)] } else { [(h, 1.0, "strongest", rh), (l, -1.0, "weakest", rl)] };
        for (a, dir, what, roc) in legs {
            let (xi, gone) = m.exit_at(a, f + 6);
            if !m.filler(a, f) { busy[a] = xi; }
            plans.push(P5 { px: 0., a, dir, i: f, io: true, x: xi, xo: !gone, sleeve: 0, size: 0.1, legs: 0,
                why: format!("{what} 5-day ROC of the list ({}) on {}{}", pct(roc), x.r[s].date, if up.is_some() { if trend { ", Nasdaq 100 trend up" } else { ", Nasdaq 100 trend down" } } else { "" }),
                xwhy: if gone { "the stock's price file ends".into() } else { "out after six days".into() } });
        }
    }
    plans
}

/// Apr 2002: the trend is up when the 80-day average of the Nasdaq 100 is above its value 11 days ago (equal keeps the last reading).
fn ndx_trend(x: &Ctx) -> Result<Vec<Option<bool>>, String> {
    let rows = PRELOADED.get().and_then(|d| d.get("NDX")).ok_or("needs_data: the Nasdaq 100 (NDX) series is not loaded")?;
    let c: Vec<f64> = rows.iter().map(|r| r.close).collect();
    let ma: Vec<f64> = (79..c.len()).map(|k| c[k - 79..=k].iter().sum::<f64>() / 80.).collect();
    let mut state: BTreeMap<&str, bool> = BTreeMap::new();
    let mut last = None;
    for k in 11..ma.len() {
        if ma[k] != ma[k - 11] { last = Some(ma[k] > ma[k - 11]); }
        if let Some(v) = last { state.insert(rows[k + 79].date.as_str(), v); }
    }
    Ok(x.r.iter().map(|r| state.range(..=r.date.as_str()).next_back().map(|(_, v)| *v)).collect())
}

fn atm04(x: &Ctx, m: &Members, from: usize, to: usize, p: &Params, unfunded: &std::collections::BTreeSet<(usize, usize)>) -> Vec<P5> {
    let (n, u, na) = (x.r.len(), &m.u, m.len());
    let losers = p.get("losers").copied().unwrap_or(0.) >= 0.5;
    let top = pint(p, "top", 5., 1., 9.);
    let me: Vec<usize> = (0..n).filter(|&k| month_end(x, k)).collect();
    let mut held: Vec<(usize, usize)> = vec![];
    let mut plans: Vec<P5> = vec![];
    for q in 1..me.len() {
        let (s, b) = (me[q], me[q - 1]);
        let f2 = s + 2; // the second trading day of the next month
        if f2 >= n || f2 > to || f2 < from || x.r[f2].date[..7] != x.r[s + 1].date[..7] { continue; }
        if !(0..na).all(|a| m.has(a, s) && m.has(a, b)) { continue; } // the rule ranks all 18; a month with one missing is not ranked
        let mut sc: Vec<f64> = (0..na).map(|a| u.c[a][s] / u.c[a][b] - 1.).collect();
        if losers { for v in sc.iter_mut() { *v = -*v; } }
        let pick: Vec<usize> = u.rank(&sc).into_iter().take(top).collect();
        let mut still = vec![];
        for (j, a) in std::mem::take(&mut held) {
            if pick.contains(&a) { still.push((j, a)); continue; }
            if !m.has(a, f2) { // no bar on the rotation day: sold at its next real open (or its file's last close)
                let (xi, gone) = m.exit_at(a, f2);
                plans[j].x = xi; plans[j].xo = !gone; plans[j].xwhy = format!("no longer a top-{top} {} of {} (sold at its next real bar)", if losers { "loser" } else { "gainer" }, &x.r[s].date[..7]);
                continue;
            }
            plans[j].x = f2; plans[j].xo = true; plans[j].xwhy = format!("no longer a top-{top} {} of {}", if losers { "loser" } else { "gainer" }, &x.r[s].date[..7]);
        }
        held = still;
        for &a in &pick {
            if held.iter().any(|h| h.1 == a) || !m.has(a, f2) || m.filler(a, s) || unfunded.contains(&(a, f2)) { continue; } // an unpaid buy is not a holding
            let r = pick.iter().position(|&v| v == a).unwrap() + 1;
            plans.push(P5 { px: 0., a, dir: 1., i: f2, io: true, x: usize::MAX, xo: false, sleeve: 0, size: 0.18, legs: 0,
                why: format!("top-{top} {} of {} ({} {}), bought at the open of the second trading day", if losers { "loser" } else { "gainer" }, &x.r[s].date[..7], r, pct(u.c[a][s] / u.c[a][b] - 1.)), xwhy: String::new() });
            if !m.filler(a, f2) { held.push((plans.len() - 1, a)); }
        }
    }
    plans
}

/// Slot rules whose later choices depend on what is held: an entry the account cannot pay for (no free cash) is not a holding
/// and keeps its slot open, so the rule is planned again without it until every planned entry is funded.
fn funded(m: &Members, book: Book5, from: usize, to: usize, cost: f64, plan: impl Fn(&std::collections::BTreeSet<(usize, usize)>) -> Vec<P5>) -> Result<(Vec<P5>, Book5), String> {
    let mut unfunded = std::collections::BTreeSet::new();
    loop {
        let pl = plan(&unfunded);
        let skipped = simulate5(m, &pl, &book, from, to, cost)?.3;
        // only the earliest bar's skips are certain (everything before it is unchanged; cash cannot grow inside one bar's entries)
        let Some(first) = skipped.iter().map(|&j| pl[j].i).min() else { return Ok((pl, book)) };
        for j in skipped.into_iter().filter(|&j| pl[j].i == first) { unfunded.insert((pl[j].a, pl[j].i)); }
    }
}

/// The basket ranking account (None = not a basket rule; Err = refused or a data gap).
pub fn basket_account(id: &str, x: &Ctx, from: usize, to: usize, cost: f64, p: &Params) -> Option<Result<crate::options::Account, String>> {
    if !is_basket(id) { return None; }
    Some((|| {
        let anchor = x.r.first().map(|r| r.ticker.as_str()).unwrap_or("");
        if anchor == ANCHOR_IN { return Err(format!("not_testable: {INDIA_HELD}")); }
        if basket_for(id, anchor, p).is_none() {
            return Err(format!("not_testable: this rule ranks a stock basket and runs only on the {ANCHOR} calendar (SPY is the calendar and the benchmark; the trades are the US stocks named in each trade)"));
        }
        if id == "clsom_stocks_on_the_move" { return Err("not_testable: withheld (R4 #484, #491): the card needs five unstated readings (fill, weekly against fortnightly buys, the gap definition, the last purchase, the size-deviation threshold of the printed every-second-Wednesday rebalance); no result is published".into()); }
        let m = members(id, x, p)?;
        let end = m.end(id == "atm04_mtpg").unwrap_or(0);
        if from >= end { return Err(format!("needs_data: the basket's stock prices end on {}; the selected period starts later, and no price is filled in", x.r[end].date)); }
        let side = p.get("long_only").copied().unwrap_or(0.) >= 0.5;
        let mom = |j: usize, k: usize, high52: bool, frac: f64, count: usize, entry_days: usize, exit_days: usize, skip_month: bool| Mom { j, k, high52, frac, count, entry_days, exit_days, skip_month, long_only: side, skip_recent: 0, annual: false };
        let (plans, book) = match id {
            "t2w_ste_portfolio" => (ste_slots(x, &m, from, to, p)?, Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }),
            "r3r4_portfolio" => (r3r4_slots(x, &m, from, to, p)?, Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }),
            "prap1_portfolio" => (prap1_slots(x, &m, from, to, p)?, Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }),
            "prap2_portfolio" => (prap2_slots(x, &m, from, to, p)?, Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }),
            "jtwl_jk" | "jtwl_jk_skip" => {
                let (j, k, d) = (pint(p, "j", 6., 1., 12.), pint(p, "k", 6., 1., 12.), if id == "jtwl_jk_skip" { 5 } else { 0 });
                pooled(momentum(x, &m, from, to, &mom(j, k, false, 0.1, 0, d, d, false)), k)
            }
            "cjlmom_r6" => { let k = pint(p, "k", 6., 6., 12.); pooled(momentum(x, &m, from, to, &mom(6, k, false, 0.1, 0, 5, 0, false)), k) }
            "brbthl_losers35" => (momentum(x, &m, from, to, &Mom { j: 36, k: 36, high52: false, frac: 0., count: 35, entry_days: 0, exit_days: 0, skip_month: false, long_only: true, skip_recent: 0, annual: true }), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "dbthl_losers35" => (momentum(x, &m, from, to, &Mom { j: 12, k: 60, high52: false, frac: 0., count: 35, entry_days: 0, exit_days: 0, skip_month: false, long_only: true, skip_recent: 0, annual: true }), Book5 { sleeves: 5, prev_equity: false, cash_px: None, pro_rata: false }),
            "fqmom_ls_quintile" => (momentum(x, &m, from, to, &Mom { j: 11, k: 1, high52: false, frac: 0.2, count: 0, entry_days: 0, exit_days: 0, skip_month: false, long_only: side, skip_recent: 1, annual: false }), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "clsom_stocks_on_the_move" => (clsom(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "hnvmt_momentum_score" => (hnvmt(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "hltm_ultimate_weapon" => (haller(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "gh52w_52wh_6x6" => (momentum(x, &m, from, to, &mom(12, 6, true, 0.3, 0, 0, 0, false)), Book5 { sleeves: 6, prev_equity: false, cash_px: None, pro_rata: false }),
            // Chan Example 7.7: at each month end rank by the return of the same month one year earlier than the month about to be held
            "ecqt_yoy_seasonal" => (momentum(x, &m, from, to, &Mom { j: 1, k: 1, high52: false, frac: 0.1, count: 0, entry_days: 0, exit_days: 0, skip_month: false, long_only: false, skip_recent: 11, annual: false }), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "atm10_weak_rotation" => (weak_rotation(x, &m, from, to, p.get("w").copied().unwrap_or(0.15).clamp(0.15, 0.2)), Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }),
            "ggth_momentum" => {
                let (j, k) = (pint(p, "j", 12., 1., 12.), pint(p, "k", 6., 1., 12.));
                (momentum(x, &m, from, to, &mom(j, k, false, 0., pint(p, "n", 5., 1., 10.), 0, 0, p.get("skip").map_or(true, |&v| v >= 0.5))), Book5 { sleeves: k, prev_equity: false, cash_px: None, pro_rata: false })
            }
            "lomk_contrarian_weekly" => (contrarian(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: true }),
            "jansen_mr_weekly" => (jansen_mr(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "dgstt_basic" | "dgstt_low_risk" => (dgstt(x, &m, from, to, p, id == "dgstt_basic"), Book5 { sleeves: 3, prev_equity: false, cash_px: None, pro_rata: false }),
            "jowws_rs50" => (jowws(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "kotok_rs10" => (kotok(x, &m, from, to), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "kdta_rs_alpha" | "kdta_rs_slope" => (kdta_rs(x, &m, from, to, p, id == "kdta_rs_alpha"), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "elgr_levy_rs27" => (levy(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "hsta_free_lunch" => (free_lunch(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "rothbb_dow_losers5" => (rothbb(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "falkfa_beta_arb" => (falk(x, &m, from, to), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: true }),
            "qmgv_fip_mom" => (qmgv(x, &m, from, to), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "ckbtm_rs_triggers" => (ckbtm_ps(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "tortor_52wk_range" | "tortor_rs7" => (tortor(x, &m, from, to, id == "tortor_rs7"), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "zsjml_same_month" => (zsjml(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "hmrw_sp500_rotation" => funded(&m, Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }, from, to, cost, hmrw(x, &m, from, to, p))?,
            "mscvc_top30_volume" => (mscvc(x, &m, from, to, p), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "hbiab_rsi_rotation" => funded(&m, Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }, from, to, cost, rsi_rotation(x, &m, from, to, p))?,
            "alpha_weekly_mr" => {
                // idle cash in SHY where the price file holds SHY (US); otherwise cash earns nothing
                let shy = if anchor == ANCHOR { PRELOADED.get().and_then(|d| universe(x, d, &["SHY"]).ok()).map(|v| v.c[0].clone()) } else { None };
                funded(&m, Book5 { sleeves: 1, prev_equity: false, cash_px: shy, pro_rata: false }, from, to, cost, alpha_wmr(x, &m, from, to, p))?
            }
            "hbqts_portfolio_rank" => (ma_rank(&m, from, to), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "atm02_pair_ema" => (pair_ema(x, &m, from, to), Book5 { sleeves: 3, prev_equity: false, cash_px: None, pro_rata: false }),
            "atm02_pair_rank" => (pair_roc(x, &m, from, to, None), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }),
            "atm02_pair_trend" => { let up = ndx_trend(x)?; (pair_roc(x, &m, from, to, Some(&up)), Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }) }
            "atm04_mtpg" => funded(&m, Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }, from, to, cost, |u| atm04(x, &m, from, to, p, u))?,
            _ => return Err("not_testable: unknown basket rule".into()),
        };
        let (trades, alloc, equity, _) = simulate5(&m, &plans, &book, from, to, cost)?;
        let gross = if cost == 0. { equity.clone() } else { simulate5(&m, &plans, &book, from, to, 0.)?.2 };
        Ok(crate::options::Account { trades, alloc, equity, gross, ruin: None, model: BASKET_MODEL, basis: if id == "atm10_weak_rotation" { KNAPP_BASIS } else { BASKET_BASIS }, leverage: None, turnover: Vec::new() })
    })())
}

#[cfg(test)]
mod tests {
    #[test]
    fn tuesday_bars_use_monday_only_when_tuesday_is_closed() {
        // Mon 3, Tue 4, Wed 5 Jan 2000; Mon 10, Wed 12 (no Tuesday); Mon 17 is the last bar
        let days: Vec<i64> = ["2000-01-03", "2000-01-04", "2000-01-05", "2000-01-10", "2000-01-12", "2000-01-17"].iter().map(|d| crate::day_number(d)).collect();
        assert_eq!(super::tuesdays(&days), vec![1, 3]);
    }
    /// D039005 p.420: the falling stock (RSI 0, score +50) is bought, the rising one (score -50) sold short, at the next open
    #[test]
    fn rsi_rotation_goes_long_the_falling_and_short_the_rising_stock() {
        let row = |d: usize, c: f64| super::Row { ticker: "SPY".into(), date: format!("2001-01-{d:02}"), open: c, high: c, low: c, close: c, volume: None };
        let spy: Vec<super::Row> = (1..=20).map(|d| row(d, 100.)).collect();
        let x = super::Ctx::new(&spy, &spy, &[]);
        // DOWN falls all the way; TURN rises to bar 16 and then falls hard enough for its score to turn positive
        let down = (1..=20).map(|d| row(d, 100. - d as f64)).collect();
        let turn = (1..=20).map(|d| row(d, if d <= 17 { 100. + d as f64 } else { 40. })).collect();
        let m = super::Members::new(&x, vec![("DOWN".into(), down), ("TURN".into(), turn)]);
        let pl = super::rsi_rotation(&x, &m, 0, 19, &super::Params::new())(&Default::default());
        let got: Vec<(usize, f64, usize, usize)> = pl.iter().map(|p| (p.a, p.dir, p.i, p.x)).collect();
        assert_eq!(got, vec![(0, 1., 15, usize::MAX), (1, -1., 15, 18), (1, 1., 18, usize::MAX)]);
        let t = super::simulate5(&m, &pl, &super::Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }, 0, 19, 0.).unwrap().0;
        let c = t.iter().find(|t| !t.open).unwrap();
        assert_eq!((c.exit_i, c.signal_i), (18, 17)); // signal_i = the close that triggered the next-open exit
    }
    #[test]
    fn intercept_and_slope_of_a_straight_line() {
        let (a, b) = super::intercept_slope(&[0., 1., 2., 3.], &[1., 3., 5., 7.]);
        assert!((a - 1.).abs() < 1e-12 && (b - 2.).abs() < 1e-12);
    }
    #[test]
    fn brbthl_forms_only_every_third_december() {
        let f = |d: &str, j| super::annual_formation(d, j);
        assert!(f("1998-12-31", 36) && f("2001-12-31", 36) && !f("1999-12-31", 36) && !f("2000-12-29", 36) && !f("1998-11-30", 36));
        assert!(f("1999-12-31", 12));
    }
    use super::*;
    #[test]
    fn net_costs_are_paid_only_on_what_a_revision_trades() {
        let spy: Vec<Row> = (1..=2).map(|d| Row { ticker: "SPY".into(), date: format!("2001-01-{d:02}"), open: 10., high: 10., low: 10., close: 10., volume: None }).collect();
        let x = Ctx::new(&spy, &spy, &[]);
        let u = U { names: vec!["A", "B"], o: vec![vec![10.; 2]; 2], c: vec![vec![10.; 2]; 2] };
        let ev = |k, w: f64| Ev { k, open: false, hold: vec![(0, w), (1, 1. - w)], why: String::new() };
        let plan = [ev(0, 0.5), ev(1, 0.7)];
        let run = |cost, net| simulate(&x, &u, &plan, false, 0., 0, 1, cost, net).unwrap().2;
        // buys 1.0 on bar 0 (equity 0.99), moves 0.198 from B to A on bar 1: fee 0.01 x 0.396
        let eq = run(0.01, true);
        assert!((eq[0] - 0.99).abs() < 1e-12 && (eq[1] - 0.98604).abs() < 1e-12, "{eq:?}");
        assert_eq!(run(0., true), run(0., false));
    }
    #[test]
    fn a_new_vintage_is_funded_after_an_older_one_lost_more_than_its_share() {
        let dates: Vec<String> = (1..=5).map(|d| format!("2001-01-{d:02}")).collect();
        let rows = |c: &[f64]| dates.iter().zip(c).map(|(d, &c)| Row { ticker: "SPY".into(), date: d.clone(), open: c, high: c, low: c, close: c, volume: None }).collect::<Vec<_>>();
        let spy = rows(&[100.; 5]);
        let x = Ctx::new(&spy, &spy, &[]);
        let m = Members::new(&x, vec![("A".into(), rows(&[10., 20., 25., 25., 25.])), ("B".into(), rows(&[10.; 5]))]);
        let plan = |a: usize, i: usize, xi: usize, dir: f64| P5 { px: 0., a, dir, i, io: false, x: xi, xo: false, sleeve: 0, size: 0., legs: 1, why: String::new(), xwhy: String::new() };
        // K = 2: the first vintage shorts A for half the account and loses 1.25 halves; the next one still gets half of what is left
        let (pl, book) = pooled(vec![plan(0, 0, 2, -1.), plan(1, 2, 4, 1.)], 2);
        let (t, al, eq, skipped) = simulate5(&m, &pl, &book, 0, 4, 0.).unwrap();
        assert!(t.len() == 2 && skipped.is_empty() && (eq[2] - 0.25).abs() < 1e-12 && (al[1] - 0.125).abs() < 1e-12, "{al:?} {eq:?}");
    }
    #[test]
    fn ma_rank_fills_two_places_by_absolute_score_and_ignores_equal_averages() {
        let dates: Vec<String> = (1..=14).map(|d| format!("2001-01-{d:02}")).collect();
        let rows = |c: &[f64]| dates.iter().zip(c).map(|(d, &c)| Row { ticker: "SPY".into(), date: d.clone(), open: c, high: c, low: c, close: c, volume: None }).collect::<Vec<_>>();
        let spy = rows(&[100.; 14]);
        let x = Ctx::new(&spy, &spy, &[]);
        // flat, then one jump at bar 9: MA8 crosses above MA7 when the jump leaves the 7-bar window but not the 8-bar one (bar 9 itself: MA7 is above)
        let spike = |up: f64| { let mut c = [10.; 14]; c[2] = up; c };
        let flat = [0.19; 14];
        let m = Members::new(&x, vec![("A".into(), rows(&spike(11.))), ("B".into(), rows(&spike(12.))), ("C".into(), rows(&spike(13.))), ("P".into(), rows(&flat))]);
        let got: Vec<&str> = ma_rank(&m, 0, 13).iter().map(|p| m.u.names[p.a]).collect();
        assert_eq!(got, ["A", "B"], "equal scores go to the first ticker, two places only, a flat penny stock never crosses");
    }
    #[test]
    fn a_filler_bar_fills_nothing_and_a_dead_tail_closes_only_after_the_file_ends() {
        let dates: Vec<String> = (1..=6).map(|d| format!("2001-01-{d:02}")).collect();
        let rows = |n: usize, f: &[usize]| { let mut c = 10.; dates[..n].iter().enumerate().map(|(k, d)| { let quiet = f.contains(&k); if !quiet { c += 1.; } Row { ticker: "SPY".into(), date: d.clone(), open: c, high: c, low: c, close: c, volume: (!quiet).then_some(100.) } }).collect::<Vec<_>>() };
        let spy = rows(6, &[]);
        let x = Ctx::new(&spy, &spy, &[]);
        // A: filler on bar 2 only; B: file ends at bar 4 in filler bars; C: on filler bars when the data ends
        let m = Members::new(&x, vec![("A".into(), rows(6, &[2])), ("B".into(), rows(5, &[3, 4])), ("C".into(), rows(6, &[4, 5]))]);
        assert!(m.filler(0, 2) && !m.filler(0, 3) && m.filler(1, 4) && !m.live(2, 5));
        let plan = |a: usize, i: usize, xi: usize, sleeve: usize| P5 { px: 0., a, dir: 1., i, io: false, x: xi, xo: false, sleeve, size: 0., legs: 1, why: String::new(), xwhy: String::new() };
        let book = Book5 { sleeves: 4, prev_equity: false, cash_px: None, pro_rata: false };
        // an order on a filler bar lapses; an exit on one moves to the next real bar
        let t = simulate5(&m, &[plan(0, 2, 5, 0), plan(0, 1, 2, 1)], &book, 0, 5, 0.).unwrap().0;
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 1, 3));
        // #784 (a): B is sold at its last real close (13), on the file's last bar; a buy of that bar cannot use the money
        let b = [plan(1, 1, 3, 0), plan(0, 4, 5, 0)];
        let (t, _, _, skipped) = simulate5(&m, &b, &book, 0, 5, 0.).unwrap();
        assert_eq!((t.len(), t[0].exit_i, t[0].exit_px, skipped), (1, 4, 13., vec![1]));
        assert!(t[0].reason.contains("#784"));
        let t = simulate5(&m, &b[..1], &book, 0, 5, 0.).unwrap().0; // no buy on that bar
        assert_eq!((t[0].exit_i, t[0].open), (4, false));
        // #784 (b): C's exit has no real bar left but its file is still running: left open
        let t = simulate5(&m, &[plan(2, 1, 4, 0)], &book, 0, 5, 0.).unwrap().0;
        assert!(t[0].open && t[0].reason.contains("left open"));
        // #789.1: two legs of 80% each with 100% cash both open at 50%; without the flag the second takes the rest
        let two = [plan(0, 1, 3, 0), plan(1, 1, 2, 0)].map(|p| P5 { size: 0.8, ..p });
        for (pro_rata, want) in [(true, [0.5, 0.5]), (false, [0.8, 0.2])] {
            let mut al = simulate5(&m, &two, &Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata }, 0, 5, 0.).unwrap().1;
            al.sort_by(|a, b| b.total_cmp(a));
            assert!(al.iter().zip(want).all(|(a, w)| (a - w).abs() < 1e-12), "{al:?}");
        }
    }
    #[test]
    fn lomk_weeks_are_wednesday_to_wednesday_and_the_weights_sum_to_zero() {
        // Jan 2001 from Tue 2nd; Wed 10th is missing (Thursday stands in), week of the 22nd has Mon and Tue only and the data go on
        let dates = ["2001-01-02", "2001-01-03", "2001-01-04", "2001-01-09", "2001-01-11", "2001-01-17", "2001-01-23", "2001-01-31", "2001-02-05"];
        let days: Vec<i64> = dates.iter().map(|d| crate::day_number(d)).collect();
        assert_eq!(wednesday_weeks(&days), [1, 4, 5, 6, 7]); // the week of 5 Feb has no Wednesday yet
        let rows = |t: &str, c: [f64; 9]| dates.iter().zip(c).map(|(d, c)| Row { ticker: t.into(), date: d.to_string(), open: c, high: c, low: c, close: c, volume: None }).collect::<Vec<_>>();
        let spy = rows("SPY", [100.; 9]);
        let x = Ctx::new(&spy, &spy, &[]);
        let px = |last: f64| [10., 10., 10., 10., last, last, last, last, last]; // bar 4 closes the only week with a move
        let m = Members::new(&x, vec![("A".into(), rows("A", px(13.))), ("B".into(), rows("B", px(10.))), ("C".into(), rows("C", px(8.))), (LOMK_BAD_SERIES.into(), rows("M", px(99.)))]);
        // returns +30%, 0, -20% around a mean of +3.33%: unequal gaps, so equal weights would fail
        let check = |pl: Vec<P5>, bar: usize| {
            assert_eq!(pl.iter().map(|p| (p.a, p.dir, p.i)).collect::<Vec<_>>(), [(0, -1., bar), (1, 1., bar), (2, 1., bar)]); // the bad series is left out
            assert!(pl.iter().zip([0.5, 0.0625, 0.4375]).all(|(p, w)| (p.size - w).abs() < 1e-12));
        };
        check(contrarian(&x, &m, 0, 4, &Params::new()), 4);
        let lag2 = Params::from([("lag".to_string(), 2.)]);
        check(contrarian(&x, &m, 5, 8, &lag2), 5); // signal two weeks back, plans after `from` are still made
        assert!(contrarian(&x, &m, 6, 8, &lag2).is_empty());
    }
    #[test]
    fn appel_growth_value_ten_percent_rule() {
        // the book's figure 9.5 readings: 2.0 start, 2.14 no switch, 2.25 switches, 2.05 no, 2.0 switches back, 1.75 low, 1.93 switches
        let m: Vec<(usize, f64)> = [2.0, 2.14, 2.25, 2.05, 2.0, 1.75, 1.93].into_iter().enumerate().collect();
        let got: Vec<(usize, usize)> = growth_value_switches(&m).iter().map(|s| (s.0, s.1)).collect();
        assert_eq!(got, [(0, 1), (2, 0), (4, 1), (6, 0)]);
    }
    fn rows(t: &str, closes: &[f64]) -> Vec<Row> {
        // 28 bars a month from January 2001
        closes.iter().enumerate().map(|(d, &c)| { let m = d / 28; Row { ticker: t.into(), date: format!("{}-{:02}-{:02}", 2001 + m / 12, m % 12 + 1, d % 28 + 1), open: c, high: c, low: c, close: c, volume: None } }).collect()
    }
    #[test]
    fn tortoriello_buys_the_top_quintile_by_52_week_range_and_by_7_month_rate_of_change() {
        // 3 years of 28-bar months, 50 stocks that all grow 0.05% a bar, but stock i closes each year's last bar (the formation day) (49 - i) x 0.4% below its trend,
        // so the range and the 7-month change both rank i = 49 first (no dip) and the top quintile is i = 40..49
        let n = 36 * 28;
        let spy = rows("SPY", &vec![100.; n]);
        let x = Ctx::new(&spy, &spy, &[]);
        let mem: Vec<(String, Vec<Row>)> = (0..50).map(|i| { let t = format!("S{i:02}"); let r = rows(&t, &(0..n).map(|k| 10. * 1.0005f64.powi(k as i32) * if k % 336 == 335 { 1. - (49 - i) as f64 * 0.004 } else { 1. }).collect::<Vec<_>>()); (t, r) }).collect();
        let m = Members::new(&x, mem);
        for rs7 in [false, true] {
            let pl = tortor(&x, &m, 0, n - 1, rs7);
            // year ends 335 (Dec 2001, needs 252 bars: ok) and 671; bar 1007 is the last bar
            assert_eq!(pl.len(), 20, "{rs7}");
            assert!(pl.iter().all(|p| (p.i == 335 || p.i == 671) && p.legs == 10 && m.u.names[p.a] >= "S40"));
            assert!(pl.iter().filter(|p| p.i == 335).all(|p| p.x == 671) && pl.iter().filter(|p| p.i == 671).all(|p| p.x == usize::MAX));
        }
        assert!(crate::gate::get("tortor_rs7").is_some_and(|g| g.allowed == Some(&["SPY"][..])) && crate::gate::get("tortor_52wk_range").is_some());
    }
    #[test]
    fn jowws_buys_the_50_best_one_year_performers_at_each_year_end() {
        // lane K81: 3 years of 28-bar months; stock i grows by (i + 1) / 10000 a bar, so the 50 best are i = 10..59
        let n = 36 * 28;
        let spy = rows("SPY", &vec![100.; n]);
        let x = Ctx::new(&spy, &spy, &[]);
        let mem: Vec<(String, Vec<Row>)> = (0..60).map(|i| { let t = format!("S{i:02}"); let r = rows(&t, &(0..n).map(|k| 10. * (1. + (i as f64 + 1.) / 10000.).powi(k as i32)).collect::<Vec<_>>()); (t, r) }).collect();
        let m = Members::new(&x, mem);
        let pl = jowws(&x, &m, 0, n - 1, &Params::new());
        // year ends: bars 335 (Dec 2001) and 671 (Dec 2002); bar 1007 is the last bar (not a year end): one portfolio, at 671, held to the end (usize::MAX)
        assert_eq!(pl.len(), 50);
        assert!(pl.iter().all(|p| p.i == 671 && p.x == usize::MAX && p.legs == 50 && m.u.names[p.a] >= "S10"));
        let w = jowws(&x, &m, 0, n - 1, &[("worst".to_string(), 1.)].into_iter().collect());
        assert!(w.iter().all(|p| m.u.names[p.a] < "S50") && w.len() == 50);
        assert!(crate::gate::get("jowws_rs50").is_some_and(|g| g.allowed == Some(&["SPY"][..])));
    }
    #[test]
    fn kotok_buys_the_10_best_one_year_performers_every_third_year_end_from_1998() {
        // 6 years of 28-bar months from Jan 2001 (only Dec 2004 qualifies: 2001 has no earlier year-end); stock i grows by (i + 1) / 10000 a bar
        let n = 72 * 28;
        let spy = rows("SPY", &vec![100.; n]);
        let x = Ctx::new(&spy, &spy, &[]);
        let mem: Vec<(String, Vec<Row>)> = (0..30).map(|i| { let t = format!("S{i:02}"); let r = rows(&t, &(0..n).map(|k| 10. * (1. + (i as f64 + 1.) / 10000.).powi(k as i32)).collect::<Vec<_>>()); (t, r) }).collect();
        let m = Members::new(&x, mem);
        let pl = kotok(&x, &m, 0, n - 1);
        let years: std::collections::BTreeSet<i32> = pl.iter().map(|p| x.r[p.i].date[..4].parse().unwrap()).collect();
        assert!(pl.len() % 10 == 0 && !pl.is_empty() && years.iter().all(|y| (y - 1998) % 3 == 0));
        assert!(pl.iter().all(|p| p.legs == 10 && m.u.names[p.a] >= "S20"));
        assert!(crate::gate::get("kotok_rs10").is_some_and(|g| g.allowed == Some(&["SPY"][..])));
    }
    #[test]
    fn levy_buys_the_top_5_percent_by_27_week_relative_strength_and_sells_below_the_70th_percentile() {
        // 80 weeks of 5-bar weeks from Jan 2001; 40 stocks: stock i grows (i + 1) / 20000 a bar, stock 39 turns down after week 40
        let n = 80 * 5;
        let spy = rows("SPY", &vec![100.; n]);
        let x = Ctx::new(&spy, &spy, &[]);
        let mem: Vec<(String, Vec<Row>)> = (0..40).map(|i| { let t = format!("S{i:02}"); let r = rows(&t, &(0..n).map(|k| { let g = (i as f64 + 1.) / 20000.; if i == 39 && k > 200 { 10. * (1. + g).powi(200) * (1. - 0.002f64).powi(k as i32 - 200) } else { 10. * (1. + g).powi(k as i32) } }).collect::<Vec<_>>()); (t, r) }).collect();
        let m = Members::new(&x, mem);
        let pl = levy(&x, &m, 0, n - 1, &Params::new());
        assert!(!pl.is_empty() && pl[0].legs == 2 && pl.iter().filter(|p| p.i == pl[0].i).all(|p| m.u.names[p.a] >= "S38")); // floor(5% of 40) = 2 best at the first week end
        let dropped = pl.iter().find(|p| m.u.names[p.a] == "S39" && p.x != usize::MAX); // the faller is sold, and replaced by the best not held (S38 is held)
        assert!(dropped.is_some() && pl.iter().any(|p| p.i == dropped.unwrap().x && p.legs == 1 && m.u.names[p.a] == "S37"));
        assert!(crate::gate::get("elgr_levy_rs27").is_some_and(|g| g.allowed == Some(&["SPY"][..])));
    }
    #[test]
    fn rothbb_buys_the_five_worst_one_year_performers_at_each_year_end() {
        // 6 years of 28-bar months from Jan 2001 (year ends 2001-2005, ranked from Dec 2002); stock i moves (i - 14.5) / 10000 a bar, so S00..S04 are the worst every year
        let n = 72 * 28;
        let spy = rows("SPY", &vec![100.; n]);
        let x = Ctx::new(&spy, &spy, &[]);
        let mem: Vec<(String, Vec<Row>)> = (0..30).map(|i| { let t = format!("S{i:02}"); let r = rows(&t, &(0..n).map(|k| 10. * (1. + (i as f64 - 14.5) / 10000.).powi(k as i32)).collect::<Vec<_>>()); (t, r) }).collect();
        let m = Members::new(&x, mem);
        let pl = rothbb(&x, &m, 0, n - 1, &Params::new());
        let years: std::collections::BTreeSet<i32> = pl.iter().map(|p| x.r[p.i].date[..4].parse().unwrap()).collect();
        assert!(years.len() >= 3 && pl.len() == 5 * years.len() && pl.iter().all(|p| p.legs == 5 && m.u.names[p.a] < "S05"));
        assert!(pl.iter().filter(|p| p.i == pl[0].i).all(|p| p.x == pl.iter().find(|q| q.i > pl[0].i).unwrap().i)); // held exactly to the next year end
        assert!(crate::gate::get("rothbb_dow_losers5").is_some_and(|g| g.allowed == Some(&["SPY"][..])));
    }
    #[test]
    fn falkfa_goes_long_the_100_lowest_beta_and_short_the_100_highest_with_zero_net_beta_legs() {
        // 3 years of 28-bar months from Jan 2001; SPY waves around 100, stock i moves b_i = 0.1 + i / 100 times SPY's wave (220 stocks)
        let n = 36 * 28;
        let spy = rows("SPY", &(0..n).map(|k| 100. + 5. * (k as f64 / 7.).sin()).collect::<Vec<_>>());
        let x = Ctx::new(&spy, &spy, &[]);
        let mem: Vec<(String, Vec<Row>)> = (0..220).map(|i| { let t = format!("S{i:03}"); let b = 0.1 + i as f64 / 100.; (t.clone(), rows(&t, &spy.iter().map(|r| 50. * (1. + b * (r.close / 100. - 1.))).collect::<Vec<_>>())) }).collect();
        let m = Members::new(&x, mem);
        let pl = falk(&x, &m, 0, n - 1);
        // rebalances need 252 prior days: Dec 2001 (bar 335), Jun 2002, Dec 2002, Jun 2003 (the last, bar 671 + ...) -> at least two dates
        assert!(pl.len() >= 400 && pl.len() % 200 == 0);
        let longs: Vec<&P5> = pl.iter().filter(|p| p.dir > 0.).collect();
        let shorts: Vec<&P5> = pl.iter().filter(|p| p.dir < 0.).collect();
        assert!(longs.len() == shorts.len() && longs.iter().all(|p| m.u.names[p.a] < "S110") && shorts.iter().all(|p| m.u.names[p.a] >= "S110"));
        let first = pl[0].i;
        let (sl, ss): (f64, f64) = (longs.iter().filter(|p| p.i == first).map(|p| p.size).sum(), shorts.iter().filter(|p| p.i == first).map(|p| p.size).sum());
        assert!((sl + ss - 1.).abs() < 1e-9 && sl > ss); // whole equity; the low-beta leg is the larger (bs > bl)
        assert!(crate::gate::get("falkfa_beta_arb").is_some_and(|g| g.allowed == Some(&["SPY"][..])));
    }
    #[test]
    fn weiss_401k_rotation_drops_beta_above_1_5_and_holds_the_best_fund_above_its_50_day_average() {
        // lane K2: 48 months of 28 bars; SPY waves around 100; QQQ has the strongest trend but moves w times SPY's wave, IWM moves with it (beta 1)
        let n = 48 * 28;
        let spy = rows("SPY", &(0..n).map(|k| 100. + 5. * (k as f64 / 9.).sin()).collect::<Vec<_>>());
        let x = Ctx::new(&spy, &spy, &[]);
        let fund = |w: f64, drift: f64| (0..n).map(|k| 50. * (1. + drift * k as f64) * (1. + w * (spy[k].close / 100. - 1.))).collect::<Vec<f64>>();
        let run = |qqq_w: f64| {
            let c = vec![spy.iter().map(|r| r.close).collect::<Vec<_>>(), fund(qqq_w, 0.003), fund(1., 0.0005), fund(0.2, 0.0001), fund(0.2, 0.0001), vec![100.; n]];
            events("mwusmg_401k_rotation", &x, &U { names: vec!["SPY", "QQQ", "IWM", "EFA", "AGG", "TBILL"], o: c.clone(), c }, 0, n - 1, &Params::new()).0
        };
        let (ev, control) = (run(3.), run(1.));
        // no beta before the first full 756-bar window ends (year 3's last bar 1007): the first decision is a week end of year 4, filled at the next open
        let bought = |v: &[Ev]| v.iter().flat_map(|e| e.hold.iter().map(|h| h.0)).collect::<Vec<usize>>();
        // an empty hold = no fund above its 50-day average (flat bills never are): sold, nothing bought
        assert!(ev[0].k > 1008 && ev.iter().all(|e| e.open && e.hold.len() <= 1 && e.hold.iter().all(|h| h.1 == 1.)));
        assert!(!bought(&ev).contains(&1) && bought(&ev).contains(&2));
        assert!(bought(&control).contains(&1), "with beta 1 the strongest trend (QQQ) is bought");
        assert!(crate::gate::get("mwusmg_401k_rotation").is_some_and(|g| g.verdict == "unverified" && g.allowed == Some(&["SPY"][..])));
    }
    #[test]
    fn weiss_best_alpha_buys_the_two_highest_alphas_and_sells_below_the_top_tenth() {
        // 25 funds moving with SPY plus their own drift; fund 1 leads until bar 100, then falls behind everything
        let n = 160;
        let spy = rows("SPY", &(0..n).map(|k| 100. + (k as f64 / 3.).sin()).collect::<Vec<_>>());
        let x = Ctx::new(&spy, &spy, &[]);
        let c: Vec<Vec<f64>> = (0..25).map(|a| {
            let mut v = 100.;
            (0..n).map(|k| { if k > 0 && a > 0 { let d = if a == 1 { if k < 100 { 0.01 } else { -0.004 } } else { 0.0002 * (25 - a) as f64 / 25. }; v *= spy[k].close / spy[k - 1].close + d; } if a == 0 { spy[k].close } else { v } }).collect()
        }).collect();
        let u = U { names: crate::books::mwusmg::ALPHA_FUNDS[..25].to_vec(), o: c.clone(), c };
        let (ev, keep) = events("mwusmg_best_alpha", &x, &u, 0, n - 1, &Params::new());
        assert!(keep && ev[0].hold.len() == 2 && ev[0].hold[0] == (1, 0.5) && ev[0].hold[1].0 == 2);
        assert!(!ev.last().unwrap().hold.iter().any(|h| h.0 == 1), "the fallen leader is sold");
    }
    #[test]
    fn sell_in_may_switches_at_april_and_october_closes_and_values_each_etf_at_its_own_close() {
        // 28 bars a month, Jan-Dec 2001: SPY flat at 100, XLP rises 1 a bar
        let spy = rows("SPY", &vec![100.; 336]);
        let xlp = rows("XLP", &(0..336).map(|i| 50. + i as f64).collect::<Vec<_>>());
        let data = BTreeMap::from([("SPY".to_string(), spy.clone()), ("XLP".to_string(), xlp)]);
        let x = Ctx::new(&spy, &spy, &[]);
        let a = account("stv7_sell_in_may", &x, 0, 335, 0., &Params::new(), Some(&data)).unwrap().unwrap();
        // April's last bar = index 111 (XLP 161), October's = 279 (XLP 329): one XLP trade, then SPY held to the end
        let t: Vec<_> = a.trades.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.open)).collect();
        assert_eq!(t, vec![(111, 161., 279, 329., false), (279, 100., 335, 100., true)]);
        assert!((a.equity[279] - 329. / 161.).abs() < 1e-12 && (a.equity[200] - 250. / 161.).abs() < 1e-12 && a.equity[50] == 1.);
        assert!(account("stv7_sell_in_may", &Ctx::new(&data["XLP"], &spy, &[]), 0, 335, 0., &Params::new(), Some(&data)).unwrap().is_err());
        assert!(account("f1a", &x, 0, 335, 0., &Params::new(), Some(&data)).is_none());
    }
    #[test]
    fn country_rotation_holds_fifths_of_the_top_five_and_cash_for_those_without_a_gain() {
        // lane K54: 12 months of 28 bars; country i grows (i - 16)/1000 a bar, so only EWW, EWY, EWZ (i = 17..19) gained over 240 days
        let n = 12 * 28;
        let spy = rows("SPY", &vec![100.; n]);
        let mut data = BTreeMap::from([("SPY".to_string(), spy.clone())]);
        for (i, s) in COUNTRIES.iter().enumerate() { data.insert(s.to_string(), rows(s, &(0..n).map(|k| 10. * (1. + (i as f64 - 16.) / 1000.).powi(k as i32)).collect::<Vec<_>>())); }
        let x = Ctx::new(&spy, &spy, &[]);
        let a = account("fgitc_rotation", &x, 0, n - 1, 0., &Params::new(), Some(&data)).unwrap().unwrap();
        // first month end with 240 days behind it: bar 9 x 28 - 1 = 251; three fifths invested at that close, two fifths cash
        let first: Vec<_> = a.trades.iter().filter(|t| t.legs[0].i == 251).map(|t| t.reason.split(':').next().unwrap().to_string()).collect();
        assert_eq!(first, vec!["EWW", "EWY", "EWZ"]);
        assert!(a.alloc[..3].iter().all(|v| (v - 0.2).abs() < 1e-12));
        let g = |i: f64| (1. + (i - 16.) / 1000.).powi(28);
        assert!((a.equity[251 + 28] - (0.4 + 0.2 * (g(17.) + g(18.) + g(19.)))).abs() < 1e-9);
    }
    #[test]
    fn gei_allocations_follow_the_three_yearly_returns() {
        // lane K54 / K61: prices constant inside each year; yearly returns DIA 10/10/5%, EWJ +30/-20/+30%, EWG -20/+30/-20%;
        // SPY is only the calendar (flat), so a US weight on SPY instead of DIA would fail here
        let year = 12 * 28; let n = 5 * year;
        let px = |p: [f64; 5]| (0..n).map(|k| p[k / year]).collect::<Vec<f64>>();
        let spy = rows("SPY", &vec![50.; n]);
        let data = BTreeMap::from([("SPY".to_string(), spy.clone()), ("DIA".to_string(), rows("DIA", &px([100., 110., 121., 127.05, 127.05]))),
            ("EWJ".to_string(), rows("EWJ", &px([100., 130., 104., 135.2, 135.2]))), ("EWG".to_string(), rows("EWG", &px([100., 80., 104., 83.2, 83.2])))]);
        let x = Ctx::new(&spy, &spy, &[]);
        let w = |id: &str| { let a = account(id, &x, 0, n - 1, 0., &Params::new(), Some(&data)).unwrap().unwrap();
            let k = 4 * year - 1; // the 4th year-end: the first with three yearly returns behind it
            let mut v: Vec<(String, f64)> = a.trades.iter().zip(&a.alloc).filter(|(t, _)| t.legs[0].i == k).map(|(t, &al)| (t.reason.split(':').next().unwrap().to_string(), al)).collect();
            v.sort_by(|p, q| p.0.cmp(&q.0)); v };
        let near = |v: Vec<(String, f64)>, want: &[(&str, f64)]| v.len() == want.len() && v.iter().zip(want).all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < 1e-9);
        assert!(near(w("kfgei_alloc_vol"), &[("DIA", 2. / 3.), ("EWG", 1. / 6.), ("EWJ", 1. / 6.)])); // DIA: the lowest SD
        assert!(near(w("kfgei_alloc_rar"), &[("DIA", 2. / 3.), ("EWG", 1. / 6.), ("EWJ", 1. / 6.)])); // DIA: the best return / SD
        assert!(near(w("kfgei_alloc_corr"), &[("DIA", 0.7), ("EWJ", 0.3)])); // EWJ moves against DIA, EWG with it
        assert!(near(w("kfgei_alloc_combined"), &[("DIA", (4. / 3. + 0.7) / 3.), ("EWG", 1. / 9.), ("EWJ", 0.6333333333333333 / 3.)]));
    }
    #[test]
    fn faber_reweights_every_month_end_and_bull_someplace_keeps_its_three_holders() {
        // 26 months; sector i grows by (i+1)/1000 a bar, so the top 3 are always XLY, XLV, XLU
        let n = 26 * 28;
        let spy = rows("SPY", &vec![100.; n]);
        let mut data = BTreeMap::from([("SPY".to_string(), spy.clone())]);
        for (i, s) in SECTORS.iter().enumerate() { data.insert(s.to_string(), rows(s, &(0..n).map(|k| 10. * (1. + (i + 1) as f64 / 1000.).powi(k as i32)).collect::<Vec<_>>())); }
        let x = Ctx::new(&spy, &spy, &[]);
        // Stovall: first ranking at the 13th month end (bar 363), bought at the next open (bar 364), never sold
        let a = account("stv7_bull_someplace", &x, 0, n - 1, 0., &Params::new(), Some(&data)).unwrap().unwrap();
        let mut held: Vec<_> = a.trades.iter().map(|t| (t.legs[0].i, t.open, t.reason.split(':').next().unwrap().to_string())).collect();
        held.sort();
        assert_eq!(held, vec![(364, true, "XLU".into()), (364, true, "XLV".into()), (364, true, "XLY".into())]);
        assert!(a.alloc.iter().all(|v| (v - 1. / 3.).abs() < 1e-12) && a.equity[363] == 1.);
        // Faber: reweighted at every month end from bar 363 (close fills): 3 trades a month, last 3 still open
        let b = account("fbrs_combo_top3", &x, 0, n - 1, 0., &Params::new(), Some(&data)).unwrap().unwrap();
        let month_ends = (12..25).count(); // month ends 13..25 (the final bar is not a known month end)
        assert_eq!((b.trades.len(), b.trades.iter().filter(|t| t.open).count()), (3 * month_ends, 3));
        assert_eq!(b.trades[0].legs[0].i, 363);
        let k = 363 + 28; // after one month the equity is the mean of the three growth factors
        let g = |i: i32| (1. + (i + 1) as f64 / 1000.).powi(28);
        assert!((b.equity[k] - (g(8) + g(7) + g(6)) / 3.).abs() < 1e-9);
    }
    #[test]
    fn slots_holds_three_in_ticker_order_and_sells_on_the_cross_down() {
        // flat 100, all nine cross up on bar 25 (XLB, XLE, XLF take the slots); XLB halves on bar 30 and is sold, nobody re-crosses
        let spy = rows("SPY", &vec![100.; 40]);
        let mut data = BTreeMap::from([("SPY".to_string(), spy.clone())]);
        for s in SECTORS { data.insert(s.to_string(), rows(s, &(0..40).map(|k| if k < 25 { 100. } else if k >= 30 && *s == "XLB" { 50. } else { 110. }).collect::<Vec<_>>())); }
        let x = Ctx::new(&spy, &spy, &[]);
        let a = account("hbiab_sector_portfolio", &x, 0, 39, 0., &Params::new(), Some(&data)).unwrap().unwrap();
        let got: Vec<_> = a.trades.iter().map(|t| (t.reason.split(':').next().unwrap(), t.legs[0].i, t.exit_i, t.open)).collect();
        assert_eq!(got, vec![("XLB", 25, 30, false), ("XLE", 25, 39, true), ("XLF", 25, 39, true)]);
        assert!((a.equity[39] - (2. / 3. + 50. / 330.)).abs() < 1e-12 && a.basis == SLOTS_BASIS);
    }
    #[test]
    fn hbqts_rotation_keeps_to_rank_5_sells_a_zero_score_and_fills_at_the_signal_close() {
        // flat 100. Bar 10: XLB -10%, XLE -5%, bought at that close. Bar 12: XLF -20%, XLI -15% push them to ranks 3 and 4: kept.
        // Bar 15: XLB and XLE show a 0% 5-day change: sold, XLF and XLI bought. Bar 17: those show 0% and are sold.
        let spy = rows("SPY", &vec![100.; 30]);
        let mut data = BTreeMap::from([("SPY".to_string(), spy.clone())]);
        for s in SECTORS {
            let (from, px) = match *s { "XLB" => (10, 90.), "XLE" => (10, 95.), "XLF" => (12, 80.), "XLI" => (12, 85.), _ => (99, 100.) };
            data.insert(s.to_string(), rows(s, &(0..30).map(|k| if k >= from { px } else { 100. }).collect::<Vec<_>>()));
        }
        let x = Ctx::new(&spy, &spy, &[]);
        let a = account("hbqts_rotation", &x, 0, 29, 0., &Params::new(), Some(&data)).unwrap().unwrap();
        let got: Vec<_> = a.trades.iter().map(|t| (t.reason.split(':').next().unwrap(), t.legs[0].i, t.exit_i, t.signal_i)).collect();
        assert_eq!(got, vec![("XLB", 10, 15, 15), ("XLE", 10, 15, 15), ("XLF", 15, 17, 17), ("XLI", 15, 17, 17)]);
        assert_eq!(a.alloc[0], 0.5);
        assert!(a.trades[0].reason.contains("is no longer negative"), "{}", a.trades[0].reason);
        let next = [("next_open".to_string(), 1.)].into_iter().collect();
        let b = account("hbqts_rotation", &x, 0, 29, 0., &next, Some(&data)).unwrap().unwrap();
        assert_eq!((b.trades[0].legs[0].i, b.trades[0].exit_i, b.trades[0].signal_i), (11, 16, 15));
    }
    #[test]
    fn a_prap1_buy_is_an_open_entry_at_the_open() {
        let spy = rows("SPY", &[10.; 4]);
        let x = Ctx::new(&spy, &spy, &[]);
        let mut a = rows("A", &[10., 12., 13., 14.]);
        a[1].open = 11.;
        let m = Members::new(&x, vec![("A".into(), a)]);
        let plan = P5 { px: 11., a: 0, dir: 1., i: 1, io: buys_at_open("prap1_portfolio"), x: 2, xo: true, sleeve: 0, size: 0.1, legs: 0, why: String::new(), xwhy: String::new() };
        let t = simulate5(&m, &[plan], &Book5 { sleeves: 1, prev_equity: true, cash_px: None, pro_rata: false }, 0, 3, 0.).unwrap().0;
        assert_eq!((t[0].entry_kind, t[0].legs[0].px), ("open", 11.));
        assert!(!buys_at_open("prap2_portfolio"));
    }
    // ---------------------------------------------------------------- EP5 (lane K56)
    fn basket(n: usize, px: impl Fn(usize, usize) -> f64, k: usize) -> (Vec<Row>, Vec<(String, Vec<Row>)>) {
        // anchor rising 0.1 a bar (index above its averages, positive 126-day return); members with volume
        let spy = rows("SPY", &(0..n).map(|d| 100. + d as f64 / 10.).collect::<Vec<_>>());
        let mem = (0..k).map(|a| { let nm = format!("S{a:02}"); (nm.clone(), rows(&nm, &(0..n).map(|d| px(a, d)).collect::<Vec<_>>()).into_iter().map(|mut r| { r.volume = Some(1000.); r }).collect()) }).collect();
        (spy, mem)
    }
    fn every_fill_is_a_real_bar(m: &Members, t: &[Trade]) {
        for tr in t {
            let a = m.u.names.iter().position(|nm| tr.reason.starts_with(&format!("{nm}:"))).unwrap();
            let e = if tr.entry_kind == "open" { m.u.o[a][tr.legs[0].i] } else { m.u.c[a][tr.legs[0].i] };
            assert_eq!(e, tr.legs[0].px, "{}", tr.reason);
            assert!(m.has(a, tr.exit_i) && (tr.exit_px == m.u.c[a][tr.exit_i] || tr.exit_px == m.u.o[a][tr.exit_i]), "{}", tr.reason);
        }
    }
    #[test]
    fn ep5_ties_rank_by_ticker_and_deciles_take_the_extremes() {
        // 20 stocks, 8 months: S00-S09 rise 1%/bar, S10-S19 flat; equal scores inside each group
        let n = 8 * 28;
        let (spy, mem) = basket(n, |a, d| if a < 10 { 10. * 1.01f64.powi(d as i32) } else { 10. }, 20);
        let x = Ctx::new(&spy, &spy, &[]);
        let m = Members::new(&x, mem);
        let pl = momentum(&x, &m, 0, n - 1, &Mom { j: 1, k: 1, high52: false, frac: 0.1, count: 0, entry_days: 0, exit_days: 0, skip_month: false, long_only: false, skip_recent: 0, annual: false });
        // decile of 20 = 2: winners S00, S01 (ties by ticker), losers the last two by ticker S18, S19
        let first: Vec<(&str, f64)> = pl.iter().filter(|p| p.i == 55).map(|p| (m.u.names[p.a], p.dir)).collect();
        assert_eq!(first, vec![("S00", 1.), ("S01", 1.), ("S18", -1.), ("S19", -1.)]);
    }
    #[test]
    fn ep5_overlapping_vintages_roll_their_own_sleeve_and_shorts_reserve_principal() {
        // 4 stocks; S00 rises 1%/bar, S03 falls 1%/bar, the others flat; J = 1, K = 3, winner and loser = 1 each (count)
        let n = 10 * 28;
        let (spy, mem) = basket(n, |a, d| match a { 0 => 10. * 1.01f64.powi(d as i32), 3 => 10. * 0.99f64.powi(d as i32), _ => 10. }, 4);
        let x = Ctx::new(&spy, &spy, &[]);
        let m = Members::new(&x, mem);
        let c = Mom { j: 1, k: 3, high52: false, frac: 0., count: 1, entry_days: 0, exit_days: 0, skip_month: false, long_only: false, skip_recent: 0, annual: false };
        let pl = momentum(&x, &m, 0, n - 1, &c);
        let (t, al, eq, _) = simulate5(&m, &pl, &Book5 { sleeves: 3, prev_equity: false, cash_px: None, pro_rata: false }, 0, n - 1, 0.).unwrap();
        every_fill_is_a_real_bar(&m, &t);
        // first formation at month end 2 (bar 55): sleeve 1 of 3 = 1/3, half long S00, half short S03; exits 3 month ends later (bar 139)
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (55, 139));
        assert!((al[0] - 1. / 6.).abs() < 1e-12 && (al[1] - 1. / 6.).abs() < 1e-12);
        // the vintage formed at bar 139 reuses the cash of the one it replaces (same sleeve)
        let v = 1. / 12. * (1.01f64.powi(84) + 2. - 0.99f64.powi(84)); // the sleeve's proceeds, split over the 2 new legs
        let re: Vec<f64> = t.iter().zip(&al).filter(|(tr, _)| tr.legs[0].i == 139).map(|(_, &a)| a).collect();
        assert!(re.iter().all(|a| (a - v).abs() < 1e-9), "{re:?} {v}");
        // with three vintages running, no cash is idle: equity at a month end = cash 0 + marks
        assert!(eq.iter().all(|v| v.is_finite() && *v > 0.));
    }
    #[test]
    fn ep5_skip_month_buys_a_month_after_the_ranking_and_exits_k_months_later() {
        let n = 10 * 28;
        let (spy, mem) = basket(n, |a, d| 10. + (a * d) as f64 / 100., 12);
        let x = Ctx::new(&spy, &spy, &[]);
        let m = Members::new(&x, mem);
        let pl = momentum(&x, &m, 0, n - 1, &Mom { j: 1, k: 2, high52: false, frac: 0., count: 5, entry_days: 0, exit_days: 0, skip_month: true, long_only: false, skip_recent: 0, annual: false });
        // ranked at month end 1 (bar 27 vs bar ... ) : first ranking needs J = 1 month: me[1] = 55 vs me[0] = 27; bought at me[2] = 83
        assert_eq!(pl[0].i, 83);
        assert!(pl[0].why.contains(&x.r[55].date));
        assert!(pl.iter().all(|p| p.x == p.i + 2 * 28 || p.x == usize::MAX));
        assert_eq!(pl.iter().filter(|p| p.i == 83 && p.dir > 0.).map(|p| m.u.names[p.a]).collect::<Vec<_>>(), vec!["S11", "S10", "S09", "S08", "S07"]);
    }
    #[test]
    fn ep5_no_look_ahead_truncated_data_keeps_every_earlier_decision() {
        // pseudo-random prices; plans that enter before the cut are identical when the data stop at the cut
        let n = 30 * 28;
        let f = |a: usize, d: usize| { let h = ((a as f64 * 12.9898 + d as f64 * 78.233).sin() * 43758.5453).fract().abs(); 20. * (1. + (a as f64 - 10.) / 2000.).powi(d as i32) * (0.8 + 0.4 * h) };
        let (spy, mem) = basket(n, f, 25);
        let cut = 20 * 28 + 5;
        let (spy2, mem2) = (spy[..cut].to_vec(), mem.iter().map(|(nm, r)| (nm.clone(), r[..cut].to_vec())).collect::<Vec<_>>());
        let (x, x2) = (Ctx::new(&spy, &spy, &[]), Ctx::new(&spy2, &spy2, &[]));
        let (m, m2) = (Members::new(&x, mem), Members::new(&x2, mem2));
        let key = |v: Vec<P5>, lim: usize| v.into_iter().filter(|p| p.i < lim).map(|p| (p.a, p.i, p.dir, if p.x < lim { p.x } else { 0 })).collect::<Vec<_>>();
        let mom = Mom { j: 3, k: 3, high52: true, frac: 0.3, count: 0, entry_days: 0, exit_days: 0, skip_month: false, long_only: false, skip_recent: 0, annual: false };
        assert_eq!(key(momentum(&x, &m, 0, n - 1, &mom), cut - 1), key(momentum(&x2, &m2, 0, cut - 1, &mom), cut - 1));
        let p = Params::new();
        let pd = Params::from([("drop".to_string(), 0.)]); // any decline on day 1, so this small random basket has picks
        assert_eq!(key(dgstt(&x, &m, 0, n - 1, &pd, false), cut - 4), key(dgstt(&x2, &m2, 0, cut - 1, &pd, false), cut - 4));
        assert_eq!(key(alpha_wmr(&x, &m, 0, n - 1, &p)(&Default::default()), cut - 1), key(alpha_wmr(&x2, &m2, 0, cut - 1, &p)(&Default::default()), cut - 1));
        assert_eq!(key(hmrw(&x, &m, 0, n - 1, &p)(&Default::default()), cut - 6), key(hmrw(&x2, &m2, 0, cut - 1, &p)(&Default::default()), cut - 6));
        for (nm, v) in [("momentum", momentum(&x, &m, 0, n - 1, &mom)), ("dgstt", dgstt(&x, &m, 0, n - 1, &pd, false)), ("alpha", alpha_wmr(&x, &m, 0, n - 1, &p)(&Default::default()))] { assert!(v.iter().filter(|q| q.i < cut - 4).count() > 0, "{nm} made no decision"); }
    }
    #[test]
    fn ep5_a_chosen_stock_without_a_fill_bar_leaves_its_share_in_cash() {
        // skip-month vintage: S03 (the loser) has no bar on the fill day (83); the winner gets half the sleeve, not all of it
        let n = 6 * 28;
        let (spy, mut mem) = basket(n, |a, d| match a { 0 => 10. * 1.01f64.powi(d as i32), 3 => 10. * 0.99f64.powi(d as i32), _ => 10. }, 4);
        mem[3].1.retain(|r| r.date != spy[83].date);
        let x = Ctx::new(&spy, &spy, &[]);
        let m = Members::new(&x, mem);
        let pl = momentum(&x, &m, 0, n - 1, &Mom { j: 1, k: 1, high52: false, frac: 0., count: 1, entry_days: 0, exit_days: 0, skip_month: true, long_only: false, skip_recent: 0, annual: false });
        let (t, al, eq, skipped) = simulate5(&m, &pl, &Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }, 0, n - 1, 0.).unwrap();
        assert!(skipped.is_empty() && !pl.iter().any(|p| p.a == 3 && p.i == 83));
        let (j, tr) = t.iter().enumerate().find(|(_, tr)| tr.legs[0].i == 83).unwrap();
        assert!(tr.reason.starts_with("S00:") && (al[j] - 0.5).abs() < 1e-12);
        assert!((eq[83] - 1.).abs() < 1e-12);
    }
    #[test]
    fn ep5_a_missing_member_bar_is_never_filled() {
        // S00 rises (the winner) but has no bar on bars 83-84: the planned month-end exit (83) and the next formation
        let n = 8 * 28;
        let (spy, mut mem) = basket(n, |a, d| if a == 0 { 10. * 1.01f64.powi(d as i32) } else { 10. + a as f64 }, 10);
        mem[0].1.retain(|r| r.date != spy[83].date && r.date != spy[84].date);
        let x = Ctx::new(&spy, &spy, &[]);
        let m = Members::new(&x, mem);
        assert!(!m.has(0, 83) && m.mark(0, 84) == m.u.c[0][82]);
        let pl = momentum(&x, &m, 0, n - 1, &Mom { j: 1, k: 1, high52: false, frac: 0., count: 1, entry_days: 0, exit_days: 0, skip_month: false, long_only: true, skip_recent: 0, annual: false });
        assert!(!pl.iter().any(|p| p.a == 0 && p.i == 83)); // not ranked or bought on a day without its own bar
        assert_eq!(pl.iter().find(|p| p.a == 0 && p.i == 55).unwrap().x, 85); // its exit falls on its next real bar
        let (t, _, eq, _) = simulate5(&m, &pl, &Book5 { sleeves: 1, prev_equity: false, cash_px: None, pro_rata: false }, 0, n - 1, 0.).unwrap();
        every_fill_is_a_real_bar(&m, &t);
        assert!(eq.iter().all(|v| v.is_finite()));
        assert!(eq[82] == eq[83] && eq[83] == eq[84]); // marked at its last real close; the stock due at 83 got no cash
        assert!(t.iter().all(|tr| tr.legs[0].i != 83));
    }
}

#[cfg(test)]
mod first_signal_test {
    #[test]
    fn twelfth_month_end_after_the_first_traded_month() {
        let d: Vec<String> = (0..15).flat_map(|m| [format!("{}-{:02}-01", 2000 + m / 12, m % 12 + 1), format!("{}-{:02}-28", 2000 + m / 12, m % 12 + 1)]).collect();
        let d: Vec<&str> = d.iter().map(|s| s.as_str()).collect();
        assert_eq!(super::first_signal(&d, "2000-02-15").map(|k| d[k]), Some("2001-02-28"));
        assert_eq!(super::first_signal(&d, "2001-01-01"), None);
    }
}
