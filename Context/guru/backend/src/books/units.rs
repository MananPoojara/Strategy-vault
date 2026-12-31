//! Multi-unit position account (lane K43, 4 Nov 2026, decision #211, engine piece EP3).
//! The single-position engine (main.rs equity_curve + trade_validation) refuses a position larger than one unit and
//! overlapping positions of one rule. The rules here need exactly that: pyramids (units added on rules), unequal lots
//! (a 200-share entry after a 100-share one), units that leave the position at different prices, and independent
//! positions that overlap (one contract per signal). Their book modules already produce the positions (`Trade`s whose
//! legs are the units); this account sizes and marks every unit on one account and lists each unit as its own trade.
//!
//! Sizing (stated once, the same for every rule):
//! * a position (one `Trade` of the module) is sized when its first unit fills, at the account value at that moment:
//!   cash after the bar's earlier exits, plus every open unit marked at the fill price (all units are on the same
//!   instrument). With one position at a time this is exactly the single-position engine's compounding;
//! * a unit's allocation = its weight x that starting value. Weights are read as the module prints them: `Qty` = the
//!   printed contract/share count relative to the position's first unit (one more contract = the same quantity again,
//!   so its money weight is count x its fill / the first fill); `Money` = a money fraction of the starting value
//!   (rcmm's unit = 1% of equity at risk over 2 ATR, which already makes every unit the same quantity);
//! * vixr_all is one position for the whole run ("one S&P for each signal ... no further leverage or increased account
//!   size", p.82): every signal adds the same quantity, sized once from the starting value, never compounded;
//! * same-bar order (R4 #265, lane K68): a bar's fills are taken in time order: fills at the open first, then fills at
//!   an intraday stop or limit level, then fills at the close; at the same moment exits come before entries (a reversal
//!   at the exit price). A fill's moment is read from its price: the bar's open, its close, or a level in between (when
//!   open = close = price, a close entry counts as the close and an exit as the open, e.g. a stop gapped through at
//!   an open that is also the close). So a position opened at the open is sized before an exit later that day is
//!   booked: that exit's unit is still open at the entry and is marked at the entry price. Two fills at intraday
//!   levels keep exits first (a daily bar does not order them); a unit added on the bar its position opens fills after
//!   the position's first unit;
//! * a unit's P&L = allocation x direction x (price / its fill - 1); costs = the vault's side rate on each unit's
//!   allocation at entry and at exit (0 by default); no financing, margin or borrowing cost is modelled.
//! Equity is marked at every close. If it reaches 0 the account is wiped out: open units end that day at the close and
//! later units are dropped. The detail JSON reuses the multi-position shape of `options::Account` (per-trade allocation).
use crate::connors::{Ctx, Leg, Params, Trade};

pub const MODEL: &str = "multi_unit_position_v1";
pub const BASIS: &str = "Multi-unit position account (lane K43, decision 211). Each unit of a position is listed as its own trade. A position is sized when its first unit fills, at the account value at that moment (cash plus every open unit marked at the fill price); each unit's allocation is its printed size relative to the position's first unit (contracts or shares, or the book's own risk-based unit) times that value, so a pyramided or doubled position is leveraged exactly as printed. Units are marked at every close; overlapping positions are carried together. Costs: the vault's fee and slippage settings per side on each unit's allocation (0 by default); no margin, financing or borrowing cost is modelled. If equity reaches 0 the account is wiped out and the run ends that day.";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum W { Qty, Money, Now }

/// The rules this account runs: (id, weight reading, the module lists one exit piece per leg in leg order, every unit of
/// the run is one position: a fixed quantity per signal, never resized).
const RULES: &[(&str, W, bool, bool)] = &[
    // lane K2, Encyclopedia of Alternative Investments p.485: three overlapping monthly parts, a third of the account each
    ("ggeai_mom_3_6_12", W::Money, false, false),
    // lane K2, Kestner pdf 236/241: units 1/2/3 of the Multiple Entry Oscillator, one allocation each, open side by side
    ("lkqts_meo", W::Qty, false, false),
    // lane K6: Brooks breakout mode takes the reversal at double size (2x the account for that trade)
    ("brooks_breakout_mode", W::Money, false, false),
    ("bwntd_fractal", W::Qty, false, false), ("rhvix_gld_vix", W::Qty, false, false), ("phbt_vix_bb_weekly", W::Qty, false, false), ("bwtc2_fractal_sao", W::Qty, false, false),
    ("rcmm_20", W::Money, true, false), ("rcmm_55", W::Money, true, false),
    ("stad2_obv", W::Qty, false, false), ("stad2_stoch", W::Qty, false, false),
    ("stad8_stampede", W::Qty, false, false), ("stad9_luxor", W::Qty, false, false), ("stad13_luxor", W::Qty, false, false),
    ("tcdt_ut1", W::Qty, false, false), ("tcdt_ut2", W::Qty, false, false), ("tcdt_ut3", W::Qty, false, false), ("tcdt_ut4", W::Qty, false, false), ("tcdt_ut5", W::Qty, false, false), ("tcdt_oc_spring", W::Qty, false, false),
    // Section Four p.82: "one S&P ... for each signal" and "using no further leverage or increased account size"
    // lane K1 (R4 #572): Trend Dynamics WRB, every breakout of the study is taken, also while an earlier one is open, one allocation each
    ("tdwrb_1x", W::Qty, false, false), ("tdwrb_15x", W::Qty, false, false), ("tdwrb_2x", W::Qty, false, false),
    ("vixr_all", W::Qty, false, true),
    // lane K44: Active Trader TSL Jun 2000 p.49, "Add the same number of shares/contracts as in the initial entry"
    ("atm00_fourplay", W::Qty, false, false),
    // lane K55: STAD Vol 2 Opening Gap p.74, "Maximum number of entries per position" 4, one contract per entry
    ("stad2_opengap", W::Qty, false, false),
    // lane K67 (R4 #264 (3)): Active Trader Nov 2003 Table 3 takes every spike-reversal signal, overlapping ones too (one
    // contract each, entered and exited on the close)
    ("atm03_spike", W::Qty, false, false),
    // R4 #1048, lane K6: Schwager pyramid plan p.253, up to three units, the pyramid units leave on their own stop
    ("jscgf_pyr", W::Qty, true, false),
    // R4 #867, lane K6: Active Trader Mar/Apr 2010 short rule, up to three units (p.34), a third of the account each, all covered together
    ("atm10_sysdes_short", W::Money, false, false),
    // lane K68 (R4 #265): Active Trader May 2003 p.54, gap closer: "The system will maintain multiple open long positions",
    // "Risk 9 percent of account equity per trade" (each gap its own position, p.w of the account value at its open fill)
    ("atm03_gap_closer", W::Money, false, false),
    // lane K74 (R4 #277): Original Turtle Rules p.14-15, "Unit = 1% of Account / (N x Dollars per Point)" (books::covel weight
    // = 1% x fill / N), up to 4 units (p.17); a gapped unit can leave alone (one exit piece per leg)
    ("cov_turtle_s1", W::Money, true, false), ("cov_turtle_s2", W::Money, true, false), ("cov_turtle_whipsaw", W::Money, true, false),
    // lane K81: Cole, Graphs and Their Application to Speculation p.158, Plan No. 5: "every other day a unit is accumulated with
    // the trend", one unit (5,000 bushels) each, the whole line reversed at once
    ("gcgas_plan5", W::Qty, false, false),
    // Q417 (lane K2, 25 Nov 2026): positions the single-position engine refused for exposure above 1 (R4 #419: the overlap guard stays)
    // STAD Vol 2 p.39 code: "AD Buy 100" / "AD Buy 200" shares (the same share-count reading as stad2_obv)
    ("stad2_addiv", W::Qty, false, false),
    // Active Trader Dec 2003 p.48: "Each trade was sized to equal 10 percent of the current account equity" - every scale-in is sized
    // at the account value at its own fill (W::Now), not at the first unit's
    ("atm03_cmo_srsi", W::Now, false, false),
    // Trading Recipes (TF p.387) and Way of the Turtle p.139: size = risk% x fill / N of the account, one position at a time (as cov_turtle_*)
    ("cov_tf_mechanica_89_13", W::Money, false, false), ("cov_wott_donchian_trend", W::Money, false, false),
    // Kestner Strategy 3 p.242: "each unit = one full position, returns add up per unit": every unit is 1x the position's starting value
    ("lkqts_cb_pyr", W::Money, false, false),
    // Kaeppel (Stock Market Seasonality) 2:1 leverage = a daily-reset leveraged fund (Table 1.1 p.11): one day per trade, 2x the account value
    ("kpss_uhts", W::Money, false, false), ("kpss_uumds", W::Money, false, false),
    // Q417 (K4, 2 Dec 2026): the other Kaeppel systems of the same family that hold the Dow at 2:1 on some days (the same daily-reset leveraged-fund reading, kpss.rs trades())
    ("kpss_ujbs", W::Money, false, false), ("kpss_utcm", W::Money, false, false), ("kpss_uecs", W::Money, false, false), ("kpss_lopl", W::Money, false, false), ("kpss_jusb", W::Money, false, false),
];
/// Q417 (lane K2): ids that ran on the single-position engine before and still do wherever that engine accepts them; the units
/// account takes over only where its guard refused ("exposure exceeds the supported unit allocation"), so
/// every result that existed before is byte-identical and only the refused pairs are new.
pub const FALLBACK: &[&str] = &["atm03_cmo_srsi", "brooks_breakout_mode", "cov_tf_mechanica_89_13", "cov_wott_donchian_trend", "kpss_uhts", "kpss_uumds", "lkqts_cb_pyr", "stad2_addiv", "kpss_ujbs", "kpss_utcm", "kpss_uecs", "kpss_lopl", "kpss_jusb"];
pub fn is_fallback(id: &str) -> bool { FALLBACK.contains(&id) }
/// The guard message of `trade_validation::check` that the units account answers.
/// R4 #419: only the EXPOSURE guard; "positions overlap" stays refused (the tcdt rows' cumulative unstated count is 6 > the #400 cap).
pub fn refused_by_guard(e: &str) -> bool { e.contains("exposure exceeds the supported unit allocation") }
pub fn is_units(id: &str) -> bool { !is_fallback(id) && RULES.iter().any(|r| r.0 == id) }

/// One unit: the position (group) it belongs to, its money weight of the group's starting value, and its own trade
/// (one leg, its own exit).
#[derive(Clone, Debug)]
pub struct Unit { pub g: usize, pub w: f64, pub t: Trade, pub te: u8, pub tx: u8, pub now: bool, pub off: f64 }

/// The moment of a fill in its bar: 0 at the open, 1 at an intraday level, 2 at the close (`close_first`: open = close).
fn when(px: f64, o: f64, c: f64, close_first: bool) -> u8 {
    match (px == o, px == c) { (true, true) => if close_first { 2 } else { 0 }, (true, false) => 0, (false, true) => 2, _ => 1 }
}

/// Split the module's positions into units. `one`: the whole run is one position (every unit the same quantity as the
/// run's first unit, sized once from the starting value). `close` tells a unit stopped on the last bar from one still open;
/// `open` and `close` give each fill its moment in the bar (`when`).
pub fn units(trades: &[Trade], w: W, per_leg: bool, one: bool, open: &[f64], close: &[f64]) -> Result<Vec<Unit>, String> {
    let mut out = Vec::new();
    let first = trades.iter().filter_map(|t| t.legs.first()).min_by_key(|l| l.i).map(|l| l.px);
    for (g, t) in trades.iter().enumerate() {
        let Some(p0) = (if one { first } else { t.legs.first().map(|l| l.px) }) else { return Err("calculation_unavailable: a position has no unit".into()) };
        let g = if one { 0 } else { g };
        let n = t.legs.len();
        if !t.exits.is_empty() && !(per_leg && t.exits.len() == n) {
            return Err("calculation_unavailable: partial exits of a multi-unit position are not mapped to its units. No performance is published.".into());
        }
        for (k, l) in t.legs.iter().enumerate() {
            let mw = match w { W::Qty => l.w * l.px / p0, W::Money | W::Now => l.w };
            let (exit_i, exit_px) = if t.exits.is_empty() { (t.exit_i, t.exit_px) } else { (t.exits[k].0, t.exits[k].1) };
            let last = exit_i == t.exit_i && (t.exits.is_empty() || close.get(exit_i) == Some(&exit_px));
            let reason = if n > 1 { format!("unit {} of {} · {}", k + 1, n, t.reason) } else { t.reason.clone() };
            let at = |v: &[f64], i: usize| v.get(i).copied().unwrap_or(f64::NAN);
            let te = when(l.px, at(open, l.i), at(close, l.i), t.entry_kind == "close");
            // a unit added to a position on the bar the position opens fills after its first unit (the module's leg order)
            let te = if k > 0 && l.i == t.legs[0].i { te.max(when(t.legs[0].px, at(open, l.i), at(close, l.i), t.entry_kind == "close")) } else { te };
            let tx = when(exit_px, at(open, exit_i), at(close, exit_i), false);
            let tx = if exit_i == l.i { tx.max(te) } else { tx }; // a unit cannot leave before it fills
            out.push(Unit { g, w: mw, te, tx, now: w == W::Now, off: 0.0, t: Trade { dir: t.dir, legs: vec![Leg { i: l.i, px: l.px, w: 1.0 }], exit_i, exit_px, reason,
                entry_kind: t.entry_kind, signal_i: if last { t.signal_i } else { exit_i }, open: t.open && last, exits: vec![] } });
        }
    }
    Ok(out)
}

/// The account over bars from..=to (see the module doc). Units outside the window are dropped.
pub fn account(close: &[f64], units: &[Unit], from: usize, to: usize, cost: f64) -> crate::options::Account {
    let mut u: Vec<&Unit> = units.iter().filter(|u| u.t.legs[0].i >= from && u.t.exit_i <= to && u.t.exit_i >= u.t.legs[0].i).collect();
    u.sort_by_key(|u| (u.t.legs[0].i, u.g));
    let run = |cost: f64| {
        let n = to - from + 1;
        let (mut eq, mut alloc, mut e0) = (vec![0.0; n], vec![0.0; u.len()], std::collections::HashMap::new());
        // P21 (futures upthrust units): `px` is on the context's back-adjusted scale; the unit's own prices are those of the contract held at its entry (adjusted + its offset; 0 for every other card, so those sums are unchanged)
        let pnl = |j: usize, a: f64, px: f64| a * u[j].t.dir * ((px + u[j].off) / u[j].t.legs[0].px - 1.0);
        let mut cash = 1.0;
        let mut ruin = None;
        // R4 #992: (most units held at once, sum and highest of the daily leverage, days with a position)
        let (mut most, mut sum, mut top, mut days, mut at_top) = (0usize, 0.0, 0.0f64, 0usize, 0.0);
        let mut live = vec![false; u.len()];
        // a fill's place in its bar: (moment, exits before entries, unit order)
        let key = |j: usize, exit: bool| if exit { (u[j].tx, 0u8, j) } else { (u[j].te, 1u8, j) };
        for k in from..=to {
            // exits of units held from earlier bars wait until every fill earlier in the bar is done
            let mut wait: Vec<usize> = (0..u.len()).filter(|&j| alloc[j] > 0.0 && u[j].t.legs[0].i < k && u[j].t.exit_i == k).collect();
            let mut ins: Vec<usize> = (0..u.len()).filter(|&j| u[j].t.legs[0].i == k).collect();
            ins.sort_by_key(|&j| key(j, false));
            for (n, &j) in ins.iter().enumerate() {
                let kj = key(j, false);
                wait.retain(|&q| if key(q, true) < kj { cash += pnl(q, alloc[q], u[q].t.exit_px - u[q].off) - alloc[q] * cost; live[q] = false; false } else { true });
                // a new position is sized at the value at its first fill: cash plus every unit still open, marked at this price
                let px = u[j].t.legs[0].px - u[j].off;
                let v0 = *e0.entry(if u[j].now { usize::MAX - j } else { u[j].g }).or_insert_with(|| cash + (0..u.len())
                    .filter(|&q| live[q] && u[q].t.legs[0].i < k).map(|q| pnl(q, alloc[q], px)).sum::<f64>()
                    + (0..u.len()).filter(|&q| live[q] && u[q].t.legs[0].i == k).map(|q| pnl(q, alloc[q], px)).sum::<f64>());
                if v0 <= 0.0 { continue; }
                alloc[j] = u[j].w * v0;
                cash -= alloc[j] * cost;
                live[j] = true;
                most = most.max(live.iter().filter(|&&l| l).count());
                if u[j].t.exit_i == k {
                    // out on its entry bar: now, unless a later entry of this bar comes before its exit
                    if ins.get(n + 1).is_some_and(|&q| key(q, false) < key(j, true)) { wait.push(j); }
                    else { cash += pnl(j, alloc[j], u[j].t.exit_px - u[j].off) - alloc[j] * cost; live[j] = false; }
                }
            }
            for q in wait { cash += pnl(q, alloc[q], u[q].t.exit_px - u[q].off) - alloc[q] * cost; live[q] = false; }
            let e = cash + (0..u.len()).filter(|&j| live[j]).map(|j| pnl(j, alloc[j], close[k])).sum::<f64>();
            eq[k - from] = e;
            if e <= 0.0 { ruin = Some(k); eq[k - from..].fill(0.0); break; }
            if live.contains(&true) {
                let v = (0..u.len()).filter(|&j| live[j]).map(|j| alloc[j] * (close[k] + u[j].off) / u[j].t.legs[0].px).sum::<f64>() / e;
                sum += v; days += 1;
                if v > top { top = v; at_top = e; }
            }
        }
        // never above 1.0 times as printed (one decimal): no note
        let leverage = (top >= 1.05).then(|| crate::options::Leverage { units: most, mean: sum / days as f64, max: top, at_max: at_top });
        (eq, alloc, ruin, leverage)
    };
    let (equity, alloc, ruin, leverage) = run(cost);
    let (gross, _, _, _) = run(0.0);
    let (mut trades, mut allocs) = (vec![], vec![]);
    for (j, x) in u.iter().enumerate() {
        if alloc[j] <= 0.0 { continue; }
        let mut t = x.t.clone();
        if let Some(k) = ruin { if t.exit_i > k { t.exit_i = k; t.exit_px = close[k] + x.off; t.signal_i = k; t.open = false; t.reason = format!("{} · account wiped out", t.reason); } }
        trades.push(t);
        allocs.push(alloc[j]);
    }
    crate::options::Account { trades, alloc: allocs, equity, gross, ruin, model: MODEL, basis: BASIS, leverage, turnover: Vec::new() }
}

/// The run note of a leveraged run (R4 #992 (2)), sent as `leverage_note`.
pub fn leverage_note(l: &crate::options::Leverage) -> String {
    format!("Holds up to {} unit{} at once: on average {:.1} times the account, at most {:.1} times. No borrowing cost or margin call is included.{}", l.units, if l.units == 1 { "" } else { "s" }, l.mean, l.max,
        if l.max > 12.0 && l.at_max < 0.1 { " The highest figure falls on a day when the account was almost empty." } else { "" })
}

/// The run of a multi-unit rule (None = not one of them).
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, cost: f64, p: &Params) -> Option<Result<crate::options::Account, String>> {
    if is_fallback(id) { return None; }
    run_any(id, x, from, to, cost, p)
}
/// P21: the units cards that run on Norgate futures with per-unit entry-contract pricing (Crabel upthrusts, T-bond 1978-87).
pub const FUTURES_UNITS: &[&str] = &["tcdt_ut1", "tcdt_ut2", "tcdt_ut3", "tcdt_ut4", "tcdt_ut5", "tcdt_oc_spring", "tdwrb_1x", "tdwrb_15x", "tdwrb_2x", "ggeai_mom_3_6_12", "lkqts_meo"];
/// The units run of a FALLBACK id (called only after the single-position engine refused it).
pub fn run_refused(id: &str, x: &Ctx, from: usize, to: usize, cost: f64, p: &Params) -> Option<Result<crate::options::Account, String>> {
    // R4 #419: never on a futures context (normalized_run rebases futures prices; this account marks the context closes)
    if !is_fallback(id) || crate::futures::ctx_market(x).is_some() { return None; }
    run_any(id, x, from, to, cost, p)
}
fn run_any(id: &str, x: &Ctx, from: usize, to: usize, cost: f64, p: &Params) -> Option<Result<crate::options::Account, String>> {
    let &(_, w, per_leg, one) = RULES.iter().find(|r| r.0 == id)?;
    Some((|| {
        let _fut1 = x.r.first().is_some_and(|r| crate::fut1::applies(id, &r.ticker)).then(crate::fut1::units_scope);
        let trades = crate::connors::run(id, x, from, to, p).ok_or("Strategy implementation unavailable")?;
        if let Some(e) = crate::fut1::take_refusal() { return Err(e); }
        // Q536 (FUT1 units): the unit moments and the account run on the back-adjusted futures open / close; each unit's own prices are those of the contract held at its entry bar (adjusted - that bar's offset), the unit marked at adjusted close + its offset (the P21 pattern)
        let scale = if _fut1.is_some() { crate::fut1::take_scale() } else { None };
        // P21 (user decision 1 Dec 2026): the five Crabel upthrust cards on Norgate futures price each unit on the contract held at its entry (futures::raw_basis, R4 #301):
        // legs and exit shifted by the entry-bar offset, the unit marked at back-adjusted close + that offset; every other id and context is untouched
        let on_futures = FUTURES_UNITS.contains(&id) && crate::futures::ctx_market(x).is_some();
        let trades = if on_futures { crate::futures::raw_basis(x, trades)?.0 } else { trades };
        let (uo, uc) = scale.as_ref().map_or((&x.o, &x.c), |s| (&s.o, &s.c));
        let mut u = units(&trades, w, per_leg, one, uo, uc)?;
        if let Some(s) = &scale { for z in u.iter_mut() { let e = s.off[z.t.legs[0].i]; z.t.legs[0].px -= e; z.t.exit_px -= e; z.off = -e; } }
        if on_futures { for x1 in u.iter_mut() { x1.off = crate::futures::trade_offset(x, &x1.t); } }
        if let Some(j) = u.iter().position(|u| { let (l, t) = (&u.t.legs[0], &u.t);
            l.i < from || t.exit_i > to || t.exit_i < l.i || ![-1.0, 1.0].contains(&t.dir) || !(l.px.is_finite() && l.px > 0.0 && t.exit_px.is_finite() && t.exit_px > 0.0 && u.w.is_finite() && u.w > 0.0) }) {
            return Err(format!("calculation_unavailable: Unit{}: invalid prices, weight, direction or dates. No performance is published.", j + 1));
        }
        Ok(account(uc, &u, from, to, cost))
    })())
}

/// The ids are listed with their books' own reviews (stad, stad2, tcdt, rcmm); bwntd/bwtc2 and vixr keep their own entries.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!((def.book, def.id), ("stad", "stad2_obv" | "stad2_stoch") | ("stad2", "stad8_stampede" | "stad9_luxor" | "stad13_luxor")
        | ("tcdt", "tcdt_ut1" | "tcdt_ut2" | "tcdt_ut3" | "tcdt_ut4" | "tcdt_ut5") | ("rcmm", "rcmm_20" | "rcmm_55") | ("atm00", "atm00_fourplay")),
    label: "The books tested these systems on futures or stocks (Omega Research STAD 1998-2000, Crabel T-Bond upthrusts 1978-87, Market Millions, Active Trader's Fourplay on the Dow stocks 1990-2000); runs on indices, ETFs and single stocks (US and India) are a declared application. Positions hold more than one unit, sized as printed (multi-unit account).",
    basis: "Lane K43 (decision 211): the printed rules of STAD Vol 2 pp.29-48 (OBV, Stochastics: 100/200 and 200/400 shares, OBV Properties tab 'Allow multiple entries', 4 entries), Vol 8 pp.89-99 (Stampede, MaximumEntries 10), Vol 9 pp.29-38 and Vol 13 pp.75-86 (LUXOR, 3 entries); Crabel pp.261-265 (every upthrust counted, overlapping three-day shorts); Market Millions pp.36-49 (1% risk units, 4-unit 1/2 ATR matrix); Active Trader Trading System Lab Jun 2000 p.49 (Fourplay: 100 shares at the 50-day cross, 100 more at +1%, +2%, +4% ... from the entry; lane K44, check K44w/k44_ref.py). Run on the multi-unit account (books::units); independent check authors/titles-1030/K43w/k43_ref.py.",
};

#[cfg(test)]
mod tests {
    use super::*;
    fn tr(dir: f64, legs: &[(usize, f64, f64)], exit_i: usize, exit_px: f64) -> Trade {
        Trade { dir, legs: legs.iter().map(|&(i, px, w)| Leg { i, px, w }).collect(), exit_i, exit_px, reason: "x".into(), entry_kind: "stop",
            signal_i: exit_i, open: false, exits: vec![] }
    }
    fn close(v: &[f64]) -> Vec<f64> { v.to_vec() }
    /// no opens: every fill off the close counts as an intraday level
    fn nan(c: &[f64]) -> Vec<f64> { vec![f64::NAN; c.len()] }

    /// One position at a time, one unit each: exactly the single-position engine (main.rs equity_curve), costs included.
    #[test]
    fn sequential_single_units_equal_the_single_position_engine() {
        let c = close(&[100., 102., 101., 105., 104., 103., 108., 110.]);
        let t = vec![tr(1., &[(1, 101.5, 1.)], 3, 104.), tr(-1., &[(3, 104., 1.)], 5, 102.5), tr(1., &[(6, 107., 1.)], 7, 110.)];
        for cost in [0.0, 0.001] {
            let a = account(&c, &units(&t, W::Qty, false, false, &nan(&c), &c).unwrap(), 0, 7, cost);
            let want = crate::equity_curve(&c, &t, 0, 7, cost);
            assert!(a.equity.iter().zip(&want).all(|(x, y)| (x - y).abs() < 1e-12), "{:?} {:?}", a.equity, want);
        }
    }

    /// Hand-built pyramid: units of 1, 1 and 2 contracts at 100, 110, 120 (Qty), all out at 115.
    #[test]
    fn pyramid_units_are_sized_in_quantity_from_the_first_fill() {
        let c = close(&[100., 100., 110., 120., 115.]);
        let t = vec![tr(1., &[(1, 100., 1.), (2, 110., 1.), (3, 120., 2.)], 4, 115.)];
        let a = account(&c, &units(&t, W::Qty, false, false, &nan(&c), &c).unwrap(), 0, 4, 0.0);
        // allocations: 1.0, 1.1, 2.4 (2 contracts at 120 vs 1 at 100); P&L at 115 = +0.15 +0.0455 -0.1 (per allocation)
        assert!(a.alloc.iter().zip([1.0, 1.1, 2.4]).all(|(x, y)| (x - y).abs() < 1e-12), "{:?}", a.alloc);
        let want = [1.0, 1.0, 1.1, 1.3, 1.1];
        assert!(a.equity.iter().zip(want).all(|(x, y)| (x - y).abs() < 1e-12), "{:?}", a.equity);
        assert_eq!(a.trades.len(), 3);
        assert!(a.trades[2].reason.starts_with("unit 3 of 3"));
        // the same position in Money weights holds 1/1/2 of the starting value instead
        let m = account(&c, &units(&t, W::Money, false, false, &nan(&c), &c).unwrap(), 0, 4, 0.0);
        assert!(m.alloc.iter().zip([1.0, 1.0, 2.0]).all(|(x, y)| (x - y).abs() < 1e-12));
    }

    /// R4 #992: two units of the starting value each at 100; the closes 100, 110, 90 give 2.0, 2.2/1.2 and 1.8/0.8 times.
    #[test]
    fn leverage_is_position_value_over_account_value_at_the_close() {
        let c = close(&[100., 100., 110., 90., 90.]);
        let t = vec![tr(1., &[(1, 100., 1.), (1, 100., 1.)], 4, 90.)];
        let l = account(&c, &units(&t, W::Qty, false, false, &nan(&c), &c).unwrap(), 0, 4, 0.0).leverage.unwrap();
        assert_eq!(l.units, 2);
        assert!((l.mean - (2.0 + 2.2 / 1.2 + 1.8 / 0.8) / 3.0).abs() < 1e-12 && (l.max - 2.25).abs() < 1e-12, "{l:?}");
        assert!(leverage_note(&l).starts_with("Holds up to 2 units at once: on average 2.0 times the account, at most 2.2 times."));
        // one unit of the whole account is never above 1.0 times: no note
        let one = vec![tr(1., &[(1, 100., 1.)], 4, 90.)];
        assert_eq!(account(&c, &units(&one, W::Qty, false, false, &nan(&c), &c).unwrap(), 0, 4, 0.0).leverage, None);
    }

    /// R4 #992 (6): above 12 times, the extra sentence only when the account was below 10 % of its start that day.
    #[test]
    fn leverage_note_says_almost_empty_only_when_it_was() {
        let empty = " The highest figure falls on a day when the account was almost empty.";
        let note = |closes: &[f64], n: usize| {
            let c = close(closes);
            let t = vec![tr(1., &vec![(1, 100., 1.); n], closes.len() - 1, closes[closes.len() - 1])];
            let l = account(&c, &units(&t, W::Qty, false, false, &nan(&c), &c).unwrap(), 0, closes.len() - 1, 0.0).leverage.unwrap();
            assert!(l.max > 12.0, "{l:?}");
            leverage_note(&l)
        };
        // 2 units, close 51: account 0.02, position 1.02 -> 51 times
        assert!(note(&[100., 100., 51., 60.], 2).ends_with(empty));
        // 14 units at a flat price: 14 times with the whole account there
        assert!(!note(&[100., 100., 100., 100.], 14).contains(empty));
    }

    /// Hand-built overlap: a second independent position opens while the first is open; it is sized at the account value
    /// at its fill (the first marked at that price), and both are marked together.
    #[test]
    fn overlapping_positions_are_sized_at_the_value_at_their_fill_and_marked_together() {
        let c = close(&[100., 104., 106., 103., 101.]);
        let t = vec![tr(-1., &[(1, 104., 1.)], 4, 101.), tr(-1., &[(2, 106., 1.)], 3, 103.)];
        let a = account(&c, &units(&t, W::Qty, false, false, &nan(&c), &c).unwrap(), 0, 4, 0.0);
        let v0 = 1.0 - (106. / 104. - 1.); // first short marked at 106
        assert!((a.alloc[1] - v0).abs() < 1e-12);
        let want = [1.0, 1.0, 1.0 - (106. / 104. - 1.), 1.0 - (103. / 104. - 1.) - v0 * (103. / 106. - 1.), 1.0 - (101. / 104. - 1.) - v0 * (103. / 106. - 1.)];
        assert!(a.equity.iter().zip(want).all(|(x, y)| (x - y).abs() < 1e-12), "{:?}", a.equity);
    }

    /// Units leaving at different prices (rcmm per-leg pieces), then a reversal at the price of the last exit.
    #[test]
    fn per_leg_exits_and_same_bar_reversal() {
        let c = close(&[100., 101., 103., 102., 99., 98.]);
        let mut t0 = tr(1., &[(1, 101., 0.5), (2, 102., 0.5)], 4, 100.75);
        t0.exits = vec![(4, 100., 0.5), (3, 101.5, 0.5)];
        let t1 = tr(-1., &[(4, 100., 1.)], 5, 98.);
        let u = units(&[t0, t1], W::Money, true, false, &nan(&c), &c).unwrap();
        assert_eq!((u[1].t.exit_i, u[1].t.exit_px), (3, 101.5));
        let a = account(&c, &u, 0, 5, 0.0);
        let e2 = 1.0 + 0.5 * (103. / 101. - 1.) + 0.5 * (103. / 102. - 1.);
        let cash3 = 1.0 + 0.5 * (101.5 / 102. - 1.);
        let v0 = cash3 + 0.5 * (100. / 101. - 1.);
        let want = [1.0, 1.0, e2, cash3 + 0.5 * (102. / 101. - 1.), v0 * 1.01, v0 * 1.02];
        assert!(a.equity.iter().zip(want).all(|(x, y)| (x - y).abs() < 1e-12), "{:?} {:?}", a.equity, want);
        assert!((a.alloc[2] - v0).abs() < 1e-12);
    }

    /// Leverage can wipe the account out: the run ends that day, open units close at that close, later units are dropped.
    #[test]
    fn a_leveraged_loss_wipes_the_account_out() {
        let c = close(&[100., 100., 70., 60., 80.]);
        let t = vec![tr(1., &[(1, 100., 2.), (1, 100., 2.)], 3, 60.), tr(1., &[(4, 80., 1.)], 4, 80.)];
        let a = account(&c, &units(&t, W::Qty, false, false, &nan(&c), &c).unwrap(), 0, 4, 0.0);
        assert_eq!(a.ruin, Some(2));
        assert_eq!(a.trades.len(), 2);
        assert!(a.trades.iter().all(|t| t.exit_i == 2 && t.exit_px == 70.));
        assert!(a.equity[2..].iter().all(|v| *v == 0.0));
    }

    /// One position for the whole run (vixr_all): every signal is the same quantity, never resized, even after a gain.
    #[test]
    fn one_position_runs_keep_a_fixed_quantity_per_signal() {
        let c = close(&[100., 110., 120., 120., 125.]);
        let t = vec![tr(1., &[(1, 110., 1.)], 3, 120.), tr(-1., &[(2, 120., 1.)], 4, 125.)];
        let a = account(&c, &units(&t, W::Qty, false, true, &nan(&c), &c).unwrap(), 0, 4, 0.0);
        assert!((a.alloc[1] - 120. / 110.).abs() < 1e-12, "{:?}", a.alloc); // same quantity as the first signal
        let want = [1.0, 1.0, 1.0 + 10. / 110., 1.0 + 10. / 110., 1.0 + 10. / 110. - 5. / 110.];
        assert!(a.equity.iter().zip(want).all(|(x, y)| (x - y).abs() < 1e-12), "{:?}", a.equity);
    }

    /// R4 #265 (lane K68): a position opened at the open is sized before another position's exit later that day is
    /// booked (that unit is marked at the entry price); a position opened on the close is sized after it, as before.
    #[test]
    fn open_entries_are_sized_before_later_exits_of_the_same_day() {
        let (o, c) = (vec![100., 100., 108., 104.], close(&[100., 100., 110., 105.]));
        let a_pos = { let mut t = tr(1., &[(1, 100., 0.5)], 2, 112.); t.entry_kind = "close"; t }; // out at a 112 limit on bar 2
        let at_open = vec![a_pos.clone(), { let mut t = tr(1., &[(2, 108., 0.5)], 3, 105.); t.entry_kind = "open"; t }];
        let a = account(&c, &units(&at_open, W::Money, false, false, &o, &c).unwrap(), 0, 3, 0.0);
        assert_eq!(a.alloc.len(), 2);
        assert!((a.alloc[1] - 0.5 * (1.0 + 0.5 * (108. / 100. - 1.))).abs() < 1e-12, "{:?}", a.alloc); // 0.52: A marked at 108
        let want = [1.0, 1.0, 1.06 + 0.52 * (110. / 108. - 1.), 1.06 + 0.52 * (105. / 108. - 1.)];
        assert!(a.equity.iter().zip(want).all(|(x, y)| (x - y).abs() < 1e-12), "{:?}", a.equity);
        // the same second position entered on bar 2's close: A's exit is booked first (0.53)
        let at_close = vec![a_pos, { let mut t = tr(1., &[(2, 110., 0.5)], 3, 105.); t.entry_kind = "close"; t }];
        let b = account(&c, &units(&at_close, W::Money, false, false, &o, &c).unwrap(), 0, 3, 0.0);
        assert!((b.alloc[1] - 0.53).abs() < 1e-12, "{:?}", b.alloc);
        // an exit AT the open (a gap through the limit) is booked before an entry at that open
        let gap = vec![tr(1., &[(1, 100., 0.5)], 2, 108.), { let mut t = tr(1., &[(2, 108., 0.5)], 3, 105.); t.entry_kind = "open"; t }];
        let g = units(&gap, W::Money, false, false, &o, &c).unwrap();
        assert_eq!((g[0].tx, g[1].te), (0, 0));
        assert!((account(&c, &g, 0, 3, 0.0).alloc[1] - 0.52).abs() < 1e-12);
        // an add listed on the bar its position opens on the close fills after that first unit, not at its own level
        let mut p = tr(-1., &[(2, 110., 1.), (2, 109., 1.)], 3, 105.); p.entry_kind = "close";
        assert_eq!(units(&[p], W::Qty, false, false, &o, &c).unwrap().iter().map(|u| u.te).collect::<Vec<_>>(), vec![2, 2]);
    }

    /// Q417: W::Now sizes every scale-in at the account value at its own fill (atm03_cmo_srsi: "10 percent of the current
    /// account equity"), W::Money at the position's first fill; the fallback list is the 28 ids and nothing else is affected.
    #[test]
    fn now_weights_use_the_value_at_each_units_own_fill() {
        let c = close(&[100., 100., 110., 120., 120.]);
        let t = vec![tr(1., &[(1, 100., 0.1), (2, 110., 0.1)], 4, 120.)];
        let a = account(&c, &units(&t, W::Now, false, false, &nan(&c), &c).unwrap(), 0, 4, 0.0);
        assert!((a.alloc[0] - 0.1).abs() < 1e-12 && (a.alloc[1] - 0.101).abs() < 1e-12, "{:?}", a.alloc); // 1.01 = 1 + 0.1 x 10%
        let m = account(&c, &units(&t, W::Money, false, false, &nan(&c), &c).unwrap(), 0, 4, 0.0);
        assert!((m.alloc[1] - 0.1).abs() < 1e-12, "{:?}", m.alloc);
        assert!(is_fallback("kpss_uhts") && !is_units("kpss_uhts") && is_fallback("kpss_utcm") && is_units("tcdt_ut1") && FALLBACK.len() == 13 && !is_fallback("tcdt_2bnr_p80_h5"));
        assert!(FALLBACK.iter().all(|id| RULES.iter().any(|r| r.0 == *id)));
        assert!(refused_by_guard("calculation_unavailable: Trade3: exposure exceeds the supported unit allocation; x") && !refused_by_guard("needs_data") && !refused_by_guard("calculation_unavailable: Trade9: positions overlap or an earlier open position was not closed"));
    }

    #[test]
    fn unmapped_partial_exits_are_refused() {
        let mut t = tr(1., &[(1, 100., 1.), (2, 101., 1.)], 4, 102.);
        t.exits = vec![(3, 101., 0.5), (4, 103., 0.5)];
        assert!(units(&[t], W::Qty, false, false, &[100.; 5], &[100.; 5]).is_err());
    }
}
