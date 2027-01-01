//! Q416 (R4 #416, K1): India day-trade cards re-opened on the NIFTY / NIFTYBANK FUT1 1-minute futures series.
//! The cash-index minute result of these cards is withdrawn (decisions #177a, #231, #234, #255: stale component prints, no tradable India minute series).
//! The vault now holds the first-month futures minutes (lane DI: NIFTY 50 2018-12-28.., NIFTYBANK 2023-09-06.., nearest-expiry continuous, NOT back-adjusted,
//! the card runs on a difference back-adjusted series built at each contract change of FUT1.days.csv from the exchange's closes in FUT1.rolls.csv, see back_adjust). The card's own rule then runs on futures daily bars built from those minutes (the
//! sprfs / acbff_fut_ path) with the futures minutes as the intraday source; trades are mapped back to the index rows. Declared adaptation (R4 #340), UNVERIFIED.
//! Only (id, India context) pairs the engine refuses today are opened: no cash-minute fill is ever used and no served result changes.
use crate::connors::{Ctx, Params, Trade};
use std::cell::Cell;

/// Pilot (Q416, 25 Nov 2026): ids with an independent, roll-aware reference at 0 mismatches on the FUT1 bars (K1/fut1/fut1_ref2.py, ref_as51.py); dropped after the lead's 18:05 decision: tdperl_rebo (no minute-order reference), stad2_adxdiff (registered reference cannot be imported, rule too long to rebuild), rwmts_15m_5m_rsi (the registered K53 reference does not reproduce the engine even on SPY cash minutes), jmls_bar_breakout (both pairs held by the India-better test, overnight carry across futures rolls).
pub const REOPEN: &[&str] = &["jb30d_gap_tick", // R4 #1075: the book's futures rule on NIFTY futures minutes
    "as51_ema_scalp", "bfmm_esl", "sdtcp_donchian", "jkbk_safe", "tcdt_idp1", "msadd_n_can_ha",
    // batch chunk 1 (Q416 batch, 25 Nov 2026): daily-bar rules, roll-aware references at 0 mismatches
    "bfmm_nql", "dgmf_gap3", "fgosc_crossover", "hbqts_parabolic_stop", "jkbk_starting_point", "krftj_pro", "lkcpt_rsimild", "msadd_n_can_pl", "nkms2_small_triangle_breakout", "rgc_runaway_gap_f5", "rinadz_rsi9",
    // batch chunk 2 (Q416 batch, 26 Nov 2026): daily-bar rules, roll-aware references at 0 mismatches
    "rpdt_range_bo", "tscom_imaster", "upg18_safer2005", "vrsdd_double_doji", "wwnc_dmi",
    // batch chunk 3 (Q416 batch, 26 Nov 2026): K72 DAILY as51 rules, roll-aware references at 0 mismatches
    "as51_donchian_pb", "as51_fractal_sma",
    // batch fut1c chunk A (Q416c, 26 Nov 2026): references written from the source text, 0 mismatches
    "tcdt_idp2", "lwmdc_open_up_oc", "rgc_runaway_gap",
    // fut1c chunk B (Q416c, 26 Nov 2026): same-day minute rule with day-reset state, registered K53 reference on the raw FUT1 minutes at 0 mismatches
    "stad7_idbo",
    // fut1c chunk C (probe list: K3 Q416c-K3.tsv PUBLISH ids)
    "lg3k_tr_day",
    // fut1c chunk D (probe list)
    "djcs_pct_reversal",
    // fut1c chunk F (Q416c, 26 Nov 2026): references written from the book code (Art Collins, TradeStationFormulas.doc Tables 18.4, 20.3, 42.3, 44.2, 44.3)
    "acbff_eight_stop33", "acbff_eight_stop66", "acbff_six_stop66", "acbff_six_q66", "acbff_six_q66_v2",
    // Q427 (27 Nov 2026): references written from the source text
    "bllstr_fma_1_50_1", "kets_stoch_sig_stop",
    // Q536 (K2, 2 Dec 2026): the 9 INDIA231 minute-resolved pairs, on the futures minutes (pairs: Q536_PAIRS only; the other NIFTY pairs of these ids keep their cash-minute result)
    "ltcoat_coat_tails", "stad2_adxdiff", "wwnc_tbp", "lgtt30_tt30", "ss_hist_vol_crabel", "cov_turtle_s1",
    // Q536 sweep batch C1 (K2, 2 Dec 2026): M3_SPX daily rules, registered references on the back-adjusted FUT1 bars at 0 mismatches (K2q536/ref_C.out)
    "msws_hanging_man_hammer_mfi", "qsfund_trendline", "scjleq_vol", "sdtcp_nr7id", "slct_ct_formula", "tbabc_powertool", "tdperl_clop_short", "tttt1_tradetimer",
    // Q536 sweep batch B (minute-resolved SPX179 cards): futures minutes shifted by the roll offset, see Q536_MIN
    "bfmmx_nql4",
    // Q536 sweep batch C2 (K2): STAD daily/EP6 rules, K43 stad_ref.py (written from the Omega Research STAD text) on the same back-adjusted bars at 0 mismatches (K2q536/ref_stad.out)
    "stad1_maco", "stad2_ccibb", "stad3_bdsr", "stad5_dsdb", "stad7_masr", "stad9_dyf", "stad9_nohurry", "stad9_redrover",
    // Q536 sweep batch D (K2): the multi-unit STAD card stad9_luxor and stad13_luxor (reference rerun at the card default ADXLength 15: K2q536/ref_luxor13_q536.py), units account on the entry contract (MULTI)
    "stad9_luxor", "stad13_luxor",
    // Q536: atm01_deep_pockets, EP6 minute-resolved (Q536_MIN), K62w reference on the day-shifted futures minutes (K2q536/ref_ep6mm_q536.py)
    "atm01_deep_pockets",
    // Q536 sweep batch E (K2): lgsc_sstda_fpo, minute-resolved (EP6), R2D reference lgsc_ref.py on the adjusted bars
    "lgsc_sstda_fpo",
    // Q536 sweep batch F (K2): same-day minute rule of the K70 family, raw futures minutes like as51_ema_scalp, K72 reference
    "as51_st_pivot",
    // Q536 sweep batch G (K2): same-day minute cards of the laneb references (VOLPAT, Collins open-relative), raw futures minutes
    "lgvp_volpat", "acbff_open_rel",
    // Q536 sweep batch I (K2): Murakami 30-minute MA cross (carried across days; futures minutes shifted by the roll offset, Q536_MIN), NIFTY 50 only (NIFTY_ONLY), K39 reference
    "jmls_ma_cross_30m",
    // 17 Dec 2026 (K2, lead order 07:31): Eichberger RSI stop-and-reverse on the N-minute bars of the futures minutes (carried across days, shifted by the roll offset like jmls), NIFTY 50 only, own reference eichb_fut1_ref.py
    "eichb_rsi_sar",
    // R4 #1047 (lane K6): Kirkpatrick opening gap, a day trade, NIFTY 50 only, raw futures minutes like as51_ema_scalp, own reference
    "kdta_gap_3bar",
    // K6 (R4 #1093): Shannon's trend-alignment trade on the futures minutes (held over nights, shifted by the roll offset like jmls), NIFTY 50 only
    // R4 #1199 (lane K6): Crabel stretch, a day trade after daily setups: back-adjusted futures days, minutes shifted by the roll offset (Q536_MIN), NIFTY 50 only
    "tamnt_trend_alignment", "kdta_crabel_stretch", "kftsm_zones",
    // R4 #1323b (lane K5): Kleinman natural numbers on futures minutes, held overnight, NIFTY 50 and NIFTYBANK
    "nctg_nnm", "jjmtafm_pivot_day",
    // R4 #1198 (lane K6): Kleinman reversal-day system on futures minutes, NIFTY 50 only
    "kltmv_reversal_day",
    // R4 #1410 (lane K4): TD Spring, held over days, its two stops walked on the shifted futures minutes (Q536_MIN)
    "tdnmtt_spring_lv_pr",
    // R4 #1194 (lane K2): Farley day cards, raw futures minutes, NIFTY 50 only
    "fmstk_stealth_break", "fmstk_fhrb", "fmstk_first_session", "fmstk_fh_failure", "fmstk_reverse_break", "fmstk_failure_of_failure", "fmstk_eleven_am",
    // R4 #1197 (lane K2): Person pivot day trades, raw futures minutes, NIFTY 50 only
    "jpcppt_pivot_fade", "jpcppt_pivot_break", "jpcppt_pivot_retest", "jpcppt_day_pivot", "jpcppt_jackhammer"];
/// Q536 sweep: minute-resolved (EP6) cards opened on both India pairs; they get the Q536 label.
pub const Q536_MIN: &[&str] = &["kltmv_reversal_day", "tdnmtt_spring_lv_pr", "bfmmx_nql4", "lgsc_sstda_fpo", "jmls_ma_cross_30m", "atm01_deep_pockets", "eichb_rsi_sar", "tamnt_trend_alignment", "kdta_crabel_stretch", "kftsm_zones", "nctg_nnm", "jjmtafm_pivot_day"];
/// Ids re-opened on NIFTY 50 only (the NIFTYBANK pair was never withdrawn).
pub const NIFTY_ONLY: &[&str] = &["kltmv_reversal_day", "jmls_ma_cross_30m", "eichb_rsi_sar", "kdta_gap_3bar", "jb30d_gap_tick", "tamnt_trend_alignment", "kdta_crabel_stretch", "kftsm_zones", "nctg_nnm", "jjmtafm_pivot_day", "fmstk_stealth_break", "fmstk_fhrb", "fmstk_first_session", "fmstk_fh_failure", "fmstk_reverse_break", "fmstk_failure_of_failure", "fmstk_eleven_am", "jpcppt_pivot_fade", "jpcppt_pivot_break", "jpcppt_pivot_retest", "jpcppt_day_pivot", "jpcppt_jackhammer"];
/// Q536: the exact (id, ticker) pairs opened for the Q536 ids: the pairs the #231/#234/#255 withdrawal covers (intraday_ep6::INDIA231); a pair that runs on cash minutes today is not touched.
pub const Q536_IDS: &[&str] = &["ltcoat_coat_tails", "stad2_adxdiff", "wwnc_tbp", "lgtt30_tt30", "ss_hist_vol_crabel", "cov_turtle_s1"];
/// Q536: multi-leg cards run only inside the units account (books::units::run_any opens units_scope): every unit is then priced on the contract held at its own entry bar.
pub const MULTI: &[&str] = &["cov_turtle_s1", "stad9_luxor", "stad13_luxor"];
/// The futures-scale series of the last MULTI run, indexed like the India context: back-adjusted open / close (carried over days without futures minutes) and each bar's back-adjustment offset.
pub struct UnitsScale { pub o: Vec<f64>, pub c: Vec<f64>, pub off: Vec<f64> }
thread_local! { static UNITS_OK: Cell<bool> = const { Cell::new(false) }; static SCALE: std::cell::RefCell<Option<UnitsScale>> = const { std::cell::RefCell::new(None) }; }
pub struct UnitsGuard;
impl Drop for UnitsGuard { fn drop(&mut self) { UNITS_OK.with(|a| a.set(false)); } }
pub fn units_scope() -> UnitsGuard { UNITS_OK.with(|a| a.set(true)); SCALE.with(|c| *c.borrow_mut() = None); UnitsGuard }
pub fn take_scale() -> Option<UnitsScale> { SCALE.with(|c| c.borrow_mut().take()) }
/// Cards whose book code needs 50 bars of history (highestbar(c,50)): the futures series is short, so entries on the first 50 bars (incomplete look-backs) are dropped.
pub const WARMUP: &[&str] = &["acbff_eight_stop33", "acbff_eight_stop66", "acbff_six_stop66", "acbff_six_q66", "acbff_six_q66_v2"];
/// (id, ticker) pairs withheld by the #231/#234 India-better test against the tradable SPY result (average trade > 3x and > 0.003 pp, AND compounded > 10x): stad7_idbo / NIFTY 50 (26 Nov: avg +0.0571% vs SPY +0.0007%, compounded +146.3% vs -2.2%; K1/fut1c Q416C-B-INDIA-BETTER.txt); the 25 Nov re-run of the first six ids flagged none .
pub const FLAGGED: &[(&str, &str)] = &[("stad7_idbo", "NIFTY 50")];
thread_local! { static MSHIFT: std::cell::RefCell<std::collections::HashMap<String, f64>> = std::cell::RefCell::new(std::collections::HashMap::new()); }
/// Q536 (K2): the back-adjustment offset of the futures MINUTES of `date` while a FUT1 run of a minute-resolved (EP6) card is active (0 otherwise): adjusted minute = raw minute + the day's offset,
/// so the minute walk of a trade day sees the same price level as the back-adjusted daily bars the card trades on (a roll sits between days, never inside one).
pub fn minute_shift(date: &str) -> f64 { MSHIFT.with(|m| m.borrow().get(date).copied().unwrap_or(0.0)) }
/// A FUT1 re-opened run is active on this thread (the NIFTY 50 cash-minute rejection from intraday_w2b::NIFTY_BAD_FROM does not apply to futures minutes).
pub fn active() -> bool { ACTIVE.with(|a| a.get()) }
thread_local! { static ACTIVE: Cell<bool> = const { Cell::new(false) }; static REFUSAL: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) }; }
/// The runtime refusal set by reopen_with (R4 #419): main.rs turns it into the run's error instead of publishing a result.
thread_local! { static OFFSETS: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) }; }
/// R4 #421: the back-adjustment offset of bar `i` of the context being run (0 outside a FUT1 run). A percent level of a PRICE must be taken on the entry
/// contract's own price (adjusted price - the offset of the bar that fixed the reference), never on the back-adjusted price.
pub fn offset(i: usize) -> f64 { if !ACTIVE.with(|a| a.get()) { return 0.0; } OFFSETS.with(|o| o.borrow().get(i).copied().unwrap_or(0.0)) } // review L1: 0 unless a FUT1 run is active
/// Clears the per-run thread state when the run ends, also on a panic/unwind (review L1).
pub struct RunGuard;
impl Drop for RunGuard { fn drop(&mut self) { ACTIVE.with(|a| a.set(false)); OFFSETS.with(|o| o.borrow_mut().clear()); MSHIFT.with(|m| m.borrow_mut().clear()); } }
#[cfg(test)]
pub fn set_offsets_for_test(v: Vec<f64>) { ACTIVE.with(|a| a.set(!v.is_empty())); OFFSETS.with(|o| *o.borrow_mut() = v); }
/// R4 #423 (Q433, K3): opt-in per-bar raw-price offsets for a NORGATE futures context. For a card in futures::PERCENT_RAW run on a Norgate continuous contract,
/// offset(i) = back-adjusted close - unadjusted close of bar i (adjusted = raw + offset, the same convention and the same ACTIVE / drop-clear guards as the FUT1
/// run above), so a card's percent level can be taken on the entry contract's raw price. None (nothing set, offset() stays 0) for every other card, context
/// or nested run, which keeps every existing futures result bit-identical.
pub fn norgate_scope(id: &str, x: &Ctx) -> Option<RunGuard> {
    if ACTIVE.with(|a| a.get()) || !(crate::futures::percent_raw(id) || crate::books::lebfut::contract_grid(id, x)) { return None; }
    let raw = crate::futures::raw_close(x)?;
    // LOW (REV-1127i): a bar without a finite unadjusted close is an explicit refusal for a flagged card, never a silent zero offset
    if let Some(i) = (0..x.c.len()).find(|&i| !raw.get(i).is_some_and(|v| v.is_finite())) {
        REFUSAL.with(|f| *f.borrow_mut() = Some(format!("needs_data: no unadjusted futures close on {} (a percent level of {id} needs the entry contract's raw price)", x.r.get(i).map_or("?", |r| r.date.as_str()))));
        return None;
    }
    let off: Vec<f64> = (0..x.c.len()).map(|i| x.c[i] - raw[i]).collect();
    OFFSETS.with(|o| *o.borrow_mut() = off);
    ACTIVE.with(|a| a.set(true));
    Some(RunGuard)
}
#[cfg(test)]
pub fn norgate_scope_force(x: &Ctx) -> Option<RunGuard> { let raw = crate::futures::raw_close(x)?; OFFSETS.with(|o| *o.borrow_mut() = (0..x.c.len()).map(|i| x.c[i] - raw[i]).collect()); ACTIVE.with(|a| a.set(true)); Some(RunGuard) }
/// A card that cannot run the request leaves its reason here and returns None (hca11: a p.trade of another market).
pub fn refuse(msg: String) { REFUSAL.with(|r| *r.borrow_mut() = Some(msg)); }
pub fn take_refusal() -> Option<String> { REFUSAL.with(|r| r.borrow_mut().take()) }
pub fn applies(id: &str, ticker: &str) -> bool { REOPEN.contains(&id) && matches!(ticker, "NIFTY 50" | "NIFTYBANK") && !FLAGGED.contains(&(id, ticker)) && (!NIFTY_ONLY.contains(&id) || ticker == "NIFTY 50") && (!Q536_IDS.contains(&id) || crate::intraday_ep6::INDIA231.contains(&(id, ticker))) }
pub const ZONES_LABEL: &str = "FUT1 (R4 #1212, #340, UNVERIFIED), NIFTY 50 only: run on NIFTY near-month futures 10-minute bars and daily bars built from the futures minutes (tradable), not the cash index, from 2018-12-31; positions are held over days, prices back-adjusted at each contract change, returns on the contract held at entry.";
pub const Q536_LABEL: &str = "FUT1 (Q536, #340, UNVERIFIED): run on NIFTY / BANKNIFTY near-month futures minutes (tradable), not the cash index; window 2018-12 to 2026-11 (BANKNIFTY 2023-09 to 2026-08). The rule's same-day order of its stop and limit levels is decided on those futures minutes (shifted by each day's roll back-adjustment), the daily bars are futures bars (open = first minute, close = last minute before 15:30) back-adjusted at each contract change, and prices are shown on the contract held at entry. Contract changes at the exchange closes of the expiry day; the costs of the extra roll trade are not modelled. The gap is the difference of the two exchange daily closes on the expiry day, not the 15:29 minute price nor the settlement price; earlier prices are shifted by all later gaps, djcs_pct_reversal, bllstr_fma_1_50_1, stad1_maco and ss_hist_vol_crabel read the price of the contract held, any other rule that uses a percentage of the price or a fixed price level sees shifted prices. The cash-index minute result of this pair is withdrawn (decisions #231, #234, #255). A day with a complete session but no usable futures volume is a normal bar (R4 #851: the card reads no volume). Incomplete sessions (24 Feb 2022 NIFTY, 1 Dec 2023 BANKNIFTY) are left out, so look-backs and time exits span them. Across a contract change the exit price shown is on the entry contract's price scale, not a price that was quoted.";
pub const NNM_LABEL: &str = "FUT1 (Q536, #340, UNVERIFIED), NIFTY 50 only: run on NIFTY near-month futures 1-minute prices, from 2018-12-31 to the end of the futures minute file, back-adjusted at each contract change, prices on the contract held at entry. Positions are held overnight and carried over contract changes; the costs of the extra roll trade are not modelled. Complete sessions with no usable futures volume are used (R4 #851: the card reads no volume), incomplete ones left out.";
/// jmls_ma_cross_30m (Q536 sweep I): NIFTY 50 only, fills at bar closes, so its own label (the generic Q536_LABEL speaks of both pairs, stop / limit levels and the 2026-11 window).
pub const JMLS_LABEL: &str = "FUT1 (Q536, #340, UNVERIFIED), NIFTY 50 only: run on NIFTY near-month futures minutes, from 2018-12-31 to the end of the futures minute file, back-adjusted at each contract change, prices on the contract held at entry. Contract changes at the exchange closes of the expiry day; the costs of the extra roll trade are not modelled. The gap is the difference of the two exchange daily closes on the expiry day, not the 15:29 minute price nor the settlement price; earlier prices are shifted by all later gaps, djcs_pct_reversal, bllstr_fma_1_50_1, stad1_maco and ss_hist_vol_crabel read the price of the contract held, any other rule that uses a percentage of the price or a fixed price level sees shifted prices. Complete sessions with no usable futures volume are used (R4 #851), incomplete ones left out; the cash-index minute result for NIFTY 50 is withdrawn (#231). NIFTYBANK runs on cash-index minutes. Across a contract change the exit price shown is on the entry contract's price scale, not a price that was quoted.";
pub const NOTE: &str = "FUT1 ADAPTATION (R4 #416, #340, UNVERIFIED): on NIFTY 50 / NIFTYBANK this rule runs on the first-month futures 1-minute series (lane DI) and futures daily bars built from it (open = first minute, close = last minute before 15:30), never on cash-index minutes; the window is the days the futures file holds (NIFTY 50 from 2018-12-28, NIFTYBANK from 2023-09-06). The series is nearest-expiry continuous; for the multi-day daily-bar rules the signals and indicators run on a DIFFERENCE back-adjusted series (contract changes at the exchange closes of the expiry day: the gap = the next contract's close minus the old contract's close on that day, NSE F&O bhavcopy, is removed from all earlier bars, so the overnight move after it belongs to the trade; the costs of the extra roll trade are not modelled. The gap is the difference of the two exchange daily closes on the expiry day, not the 15:29 minute price nor the settlement price; earlier prices are shifted by all later gaps, djcs_pct_reversal, bllstr_fma_1_50_1, stad1_maco and ss_hist_vol_crabel read the price of the contract held, any other rule that uses a percentage of the price or a fixed price level sees shifted prices.), and prices are shown on the contract held at entry (adjusted price minus the entry bar's offset, as futures.rs does): a trade across a roll earns the adjusted points, never the roll gap. The same-day minute rules run on the raw minutes and take no entry on a roll day (their EMA carries the old contract's closes), and a same-day rule that reads several earlier daily bars takes no entry while that look-back contains a roll day (lgvp_volpat: 4 days). A run ends with the futures minute file. The book's market is not NSE index futures: no printed result is comparable. Across a contract change the exit price shown is on the entry contract's price scale, not a price that was quoted.";
pub const EICHB_LABEL: &str = "FUT1 (R4 #476, #340, UNVERIFIED), NIFTY 50 only: the RSI(14) 30 / 70 stop-and-reverse on 10-minute bars built from the NIFTY near-month futures minutes (9:15 to 15:29, tradable), not the cash index; the futures minutes of each day are lifted by that day's back-adjustment offset at each contract change so the RSI runs on one continuous series, and prices are shown on the contract held at entry. Contract changes at the exchange closes of the expiry day; the costs of the extra roll trade are not modelled. The gap is the difference of the two exchange daily closes on the expiry day, not the 15:29 minute price nor the settlement price; earlier prices are shifted by all later gaps, djcs_pct_reversal, bllstr_fma_1_50_1, stad1_maco and ss_hist_vol_crabel read the price of the contract held, any other rule that uses a percentage of the price or a fixed price level sees shifted prices. Complete sessions with no usable futures volume are used (R4 #851), incomplete ones left out; window from 2018-12 to the end of the futures minute file. The cash-index minute result of NIFTY 50 and every NIFTYBANK, stock or other run are refused. Across a contract change the exit price shown is on the entry contract's price scale, not a price that was quoted.";
pub const TAMNT_LABEL: &str = "FUT1 (R4 #1093, #340, UNVERIFIED), NIFTY 50 only: the trend-alignment trade on daily, 30-minute and 10-minute bars built from the NIFTY near-month futures minutes (tradable), not the cash index; positions are held over nights. Each day's minutes are lifted by that day's back-adjustment offset at each contract change (the exchange closes of the expiry day), and prices are shown on the contract held at entry; the cost of the extra roll trade is not modelled. Window: the days the futures file holds (from 2018-12-28).";
pub const PIVOT_LABEL: &str = "FUT1 (R4 #1234, #340, UNVERIFIED), NIFTY 50 only: the pivot-point rule on NIFTY near-month futures minutes (tradable), not the cash index; previous-day levels are futures daily bars built from those minutes, back-adjusted at each contract change, and prices are shown on the contract held at entry. Positions are held over nights; the cost of the extra roll trade is not modelled. Window: the days the futures file holds (from 2018-12-28).";
/// R4 #674 (#651): cards with a trade held over a day whose futures minutes are missing or incomplete (authors/k3-fix-1224 table).
const INCOMPLETE_DAY_CARDS: &[&str] = &["tdnmtt_spring_lv_pr", "aanto_trend_one", "acbff_fut_2hl_2", "acbff_fut_2hl_3", "acbff_fut_5c1_perp", "acbff_fut_5c_perp", "acbff_fut_rx_filter", "as51_donchian_pb", "as51_fractal_sma", "atm01_deep_pockets", "atm03_fut_or_rev", "atm10_fut_one_pct", "bfmm_esl", "bfmm_nql", "bfmmx_nql4", "bk51362_m15", "bk51362_m30", "bllstr_fma_1_50_1", "cov_turtle_s1", "dgmf_gap3", "djcs_pct_reversal", "eichb_rsi_sar", "fgosc_crossover", "hbqts_parabolic_stop", "jjmtafm_pivot_day", "jkbk_safe", "jkbk_starting_point", "jmls_ma_cross_30m", "kets_stoch_sig_stop", "krftj_pro", "lgsc_sstda_fpo", "lgtt30_tt30", "lkcpt_rsimild", "ltcoat_coat_tails", "msadd_n_can_ha", "msadd_n_can_pl", "msws_hanging_man_hammer_mfi", "ncfta_rsi_cross", "nkms2_small_triangle_breakout", "qsfund_trendline", "rinadz_rsi9", "rpdt_range_bo", "scjleq_vol", "sdtcp_donchian", "sdtcp_nr7id", "slct_ct_formula", "sprfs_fut_hvr_nr4", "sprfs_fut_hvr_nr4ib", "sprfs_fut_nr4ib", "stad13_luxor", "stad1_maco", "stad2_adxdiff", "stad2_ccibb", "stad3_bdsr", "stad5_dsdb", "stad7_masr", "stad9_dyf", "stad9_luxor", "stad9_nohurry", "stad9_redrover", "tbabc_powertool", "tdscal_scalper", "tscom_imaster", "tttt1_tradetimer", "vrsdd_double_doji", "wwnc_dmi", "wwnc_tbp"];
pub const INCOMPLETE_DAY_NOTE: &str = "On days when the futures minute file is missing or incomplete, the largest gain and largest loss inside a trade use only the prices held, so the two figures can differ from the real ones.";
/// `old` with the sentence appended for the listed cards (cached: policy() returns &'static str).
pub fn day_note(id: &str, old: &'static str) -> &'static str {
    if !INCOMPLETE_DAY_CARDS.contains(&id) { return old; }
    static C: std::sync::Mutex<std::collections::BTreeMap<String, &'static str>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
    C.lock().unwrap_or_else(|e| e.into_inner()).entry(id.to_string()).or_insert_with(|| Box::leak(format!("{old} {INCOMPLETE_DAY_NOTE}").into_boxed_str()))
}
/// The policy source_basis with the FUT1 label appended (cached: policy() returns &'static str).
pub fn basis(id: &str, old: &'static str) -> &'static str {
    static C: std::sync::Mutex<std::collections::BTreeMap<String, &'static str>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
    let mut m = C.lock().unwrap_or_else(|e| e.into_inner());
    m.entry(id.to_string()).or_insert_with(|| Box::leak(if id == "nctg_nnm" { format!("{old} {NNM_LABEL}") } else if id == "jjmtafm_pivot_day" { format!("{old} {PIVOT_LABEL}") } else if id == "kftsm_zones" { format!("{old} {ZONES_LABEL}") } else if id == "jmls_ma_cross_30m" { format!("{old} {JMLS_LABEL}") } else if id == "eichb_rsi_sar" { format!("{old} {EICHB_LABEL}") } else if id == "tamnt_trend_alignment" { format!("{old} {TAMNT_LABEL}") } else if Q536_IDS.contains(&id) || Q536_MIN.contains(&id) { format!("{old} {Q536_LABEL}") } else { format!("{old} {NOTE}") }.into_boxed_str()))
}
/// Cards that decide and fill inside one day on the raw FUT1 minutes (no roll can lie between their entry and exit): raw bars.
/// Q549 (K4 note 2): a same-day card whose entry reads the last N daily bars of the RAW futures series takes no entry on a day whose N-bar look-back (the day itself and the N-1 days before) contains a roll day (the first day of a new contract): lgvp_volpat reads the 3-day true range and 4 days of patterns. Other same-day cards read only the day itself or the previous day (roll day entries are dropped, so the previous day is on the same contract).
pub const LOOKBACK: &[(&str, usize)] = &[("lgvp_volpat", 4), ("fmstk_fhrb", 3), ("fmstk_stealth_break", 6), ("fmstk_reverse_break", 2), ("fmstk_failure_of_failure", 2), ("jpcppt_pivot_retest", 3), ("jpcppt_day_pivot", 4)];
pub const SAME_DAY: &[&str] = &["as51_ema_scalp", "stad7_idbo", "as51_st_pivot", "lgvp_volpat", "acbff_open_rel", "kdta_gap_3bar", "jb30d_gap_tick", "fmstk_stealth_break", "fmstk_fhrb", "fmstk_first_session", "fmstk_fh_failure", "fmstk_reverse_break", "fmstk_failure_of_failure", "fmstk_eleven_am", "jpcppt_pivot_fade", "jpcppt_pivot_break", "jpcppt_pivot_retest", "jpcppt_day_pivot", "jpcppt_jackhammer"];
/// date -> contract expiry from `<T>.FUT1.days.csv` (next to the minute file); empty when unreadable.
fn expiries(f: &crate::intraday::Minutes) -> std::collections::BTreeMap<String, String> {
    let p = f.file().to_string_lossy().replace(".m1.csv", ".days.csv");
    std::fs::read_to_string(p).map(|t| t.lines().skip(1).filter_map(|l| { let c: Vec<&str> = l.split(',').collect(); (c.len() > 1).then(|| (c[0].to_string(), c[1].to_string())) }).collect()).unwrap_or_default()
}
/// `<T>.FUT1.rolls.csv` (R4 #688, built from the NSE F&O bhavcopies): old expiry -> (new expiry, next contract's close - old contract's close on the old
/// one's expiry day).
type Rolls = std::collections::BTreeMap<String, (String, f64)>;
/// A missing file, a malformed row, a price that is not a positive number, a backwards or a repeated expiry: an error, never a partial table.
fn rolls(f: &crate::intraday::Minutes) -> Result<Rolls, String> {
    let p = f.file().to_string_lossy().replace(".m1.csv", ".rolls.csv");
    let t = std::fs::read_to_string(p).map_err(|_| "FUT1.rolls.csv is missing or unreadable".to_string())?;
    let mut r = Rolls::new();
    for (n, l) in t.lines().enumerate().skip(1) {
        let c: Vec<&str> = l.split(',').collect();
        let price = |i: usize| c.get(i).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0);
        let (Some(old), Some(new)) = (price(3), price(4)) else { return Err(format!("FUT1.rolls.csv line {} is malformed", n + 1)) };
        if c[2] <= c[1] || r.insert(c[1].to_string(), (c[2].to_string(), new - old)).is_some() { return Err(format!("FUT1.rolls.csv line {} repeats or reverses an expiry", n + 1)); }
    }
    Ok(r)
}
/// Sum of the differences from contract `from` to the later contract `to` (several expiries in a hole add up). No pair = an error, never another gap.
fn roll_gap(r: &Rolls, from: &str, to: &str) -> Result<f64, String> {
    let (mut e, mut sum) = (from, 0.0);
    while e != to {
        match r.get(e) {
            Some((n, g)) if n.as_str() > e && n.as_str() <= to => { sum += g; e = n; }
            _ => return Err(format!("FUT1.rolls.csv holds no pair of exchange closes for the contract change after the {e} expiry")),
        }
    }
    Ok(sum)
}
/// Exchange roll difference from `a`'s contract to `b`'s (0 when the same one); None without an expiry label or pair.
pub fn roll_between(f: &crate::intraday::Minutes, a: &str, b: &str) -> Option<f64> {
    let ex = expiries(f);
    let (a, b) = (ex.get(a)?, ex.get(b)?);
    if a == b { return Some(0.0); }
    roll_gap(&rolls(f).ok()?, a, b).ok()
}
/// Difference back-adjustment: a roll sits at row i when the day's expiry differs from the row before; its gap is the exchange's own difference on the
/// old contract's expiry day (R4 #688), so the overnight move after it stays in the series. Every earlier row is shifted by the sum of the later gaps;
/// offset[j] = that sum (adjusted = raw + offset[j]: the older contract is lifted to the new one's level; the latest contract is raw). Returns (adjusted rows, offsets, rolls).
fn back_adjust(rows: &[crate::Row], exp: &[String], r: &Rolls) -> Result<(Vec<crate::Row>, Vec<f64>, usize), String> {
    let n = rows.len();
    let mut off = vec![0.0; n];
    let (mut acc, mut count) = (0.0, 0);
    for j in (0..n).rev() {
        off[j] = acc;
        if j > 0 && exp[j] != exp[j - 1] { acc += roll_gap(r, &exp[j - 1], &exp[j])?; count += 1; }
    }
    let adj = rows.iter().zip(&off).map(|(r, o)| crate::Row { open: r.open + o, high: r.high + o, low: r.low + o, close: r.close + o, ..r.clone() }).collect();
    Ok((adj, off, count))
}
/// The futures minutes (before 15:30) a re-opened card walks; R4 #851: with the blank-volume sessions unless the card reads volume.
fn walk_minutes(id: &str, ticker: &str, f: &crate::intraday::Minutes) -> &'static crate::intraday::Minutes {
    if crate::books::sprfs::VOLUME_CARDS.contains(&id) { f.cut_at(15 * 60 + 30) } else { f.cut_with_blank_days(ticker, 15 * 60 + 30) }
}
/// Q561 (R4 #460): extra series of a ledger view: the back-adjustment offset of every bar.
pub const VIEW_OFF: &str = "FUT1.OFF";
/// Cards that build their own futures daily bars (books::sprfs::fut_daily_rows, raw front contract) outside the re-open wrapper.
fn futures_daily(id: &str) -> bool { id.starts_with("acbff_fut_") || id.starts_with("sprfs_fut_") || matches!(id, "atm03_fut_or_rev" | "atm04_fut_vomund" | "atm10_fut_one_pct") }
/// Q561 (R4 #460, K4 FINDING-1203): the context the LEDGER (MAE / MFE path) and the daily equity marks of a futures-daily or FUT1 re-open run read. The
/// trades are found on futures bars, so their excursions and open marks must come from futures bars too, not from the cash index rows: same bar
/// indices and dates as `x`; open / high / low / close = the futures daily bars the card ran on (back-adjusted for a multi-day re-open, raw for a
/// same-day re-open and for the futures-daily cards), a cash day without futures minutes carries the last futures close; `VIEW_OFF` lets
/// futures::trade_offset shift them to the contract held at each trade's entry; minutes = the futures minutes before 15:30. None for every other run.
/// Trades, fills, returns, buy and hold and the snapshots never read this view.
pub fn ledger_view<'a>(id: &str, x: &Ctx<'a>, from: usize, to: usize) -> Result<Option<Ctx<'a>>, String> {
    let Some(t) = x.r.first().map(|r| &r.ticker) else { return Ok(None) };
    if !matches!(t.as_str(), "NIFTY 50" | "NIFTYBANK") { return Ok(None); }
    let reopened = applies(id, t);
    if !reopened && !futures_daily(id) { return Ok(None); }
    let fail = |why: String| format!("calculation_unavailable: FUT1 prices inside the trades of {id}: {why}. No performance is published.");
    let unlabelled = || fail("FUT1.days.csv holds no expiry for a day of the run".into());
    let (rows, map) = crate::books::sprfs::fut_daily_rows(id, x, from, to);
    if rows.len() < 2 { return Ok(None); }
    let (mut adj, n) = (None, rows.len());
    let (use_rows, off) = if reopened && !SAME_DAY.contains(&id) {
        let ex = x.fut.map(expiries).unwrap_or_default();
        let e: Vec<String> = rows.iter().map(|r| ex.get(&r.date).cloned().unwrap_or_default()).collect();
        if e.iter().any(|s| s.is_empty()) { return Err(unlabelled()); }
        let Some(f) = x.fut else { return Ok(None) };
        let r = rolls(f).map_err(fail)?;
        let (a, o, _) = back_adjust(&rows, &e, &r).map_err(fail)?;
        adj = Some((e, r));
        (a, o)
    } else { (rows, vec![0.0; n]) };
    let mut v = Ctx::new(x.r, x.r, &[]);
    let mut all = vec![0.0; x.r.len()];
    for (k, r) in use_rows.iter().enumerate() {
        let i = map[k];
        (v.o[i], v.h[i], v.l[i], v.c[i], all[i]) = (r.open, r.high, r.low, r.close, off[k]);
        for j in i + 1..map.get(k + 1).map_or(to + 1, |n| *n) { (v.o[j], v.h[j], v.l[j], v.c[j], all[j]) = (r.close, r.close, r.close, r.close, off[k]); }
    }
    // R4 #651: a day the volume rule dropped still has futures prices: its high / low for the excursion path only (open / close stay
    // carried, so marks do not move). Each day takes the offset of its own contract.
    if let Some(f) = x.fut {
        let ex = expiries(f);
        for (k, &i) in map.iter().enumerate() {
            for j in i + 1..map.get(k + 1).map_or(to + 1, |n| *n) {
                let Some(m) = f.price_day(&x.r[j].date) else { continue };
                let o = match &adj { Some((e, r)) => off[k] - roll_gap(r, &e[k], ex.get(&x.r[j].date).ok_or_else(unlabelled)?).map_err(fail)?, None => off[k] };
                (v.h[j], v.l[j]) = (m.iter().map(|b| b.h).fold(f64::MIN, f64::max) + o, m.iter().map(|b| b.l).fold(f64::MAX, f64::min) + o);
            }
        }
    }
    v.extra.insert(VIEW_OFF.into(), all);
    v.fut = x.fut;
    v.minutes = x.fut.map(|f| walk_minutes(id, t, f));
    Ok(Some(v))
}

/// Intraday-chart cards that hold over days (R4 #839 group A / #851 (4)): no calculation change, only the sentence.
const CHART_CARDS: &[&str] = &["aanto_trend_one", "bk51362_m15", "bk51362_m30", "kftsm_zones", "rwmts_15m_5m_rsi", "rwmts_2h_rsi400", "rwmts_2h_stoch_cci", "rwmts_30m_rsi100h", "rwmts_30m_rsi_cross", "rwmts_60m_rsi_cross", "rwmts_60m_seven", "stad1_pivot_id", "stad2_bullbeater", "stad7_fibret"];
/// R4 #851 (4): the cards among them and among the daily futures cards that have resting stop / target orders (read from the code).
const RESTING_CARDS: &[&str] = &["tdnmtt_spring_lv_pr", "aanto_trend_one", "nctg_nnm", "acbff_eight_stop33", "acbff_eight_stop66", "acbff_fut_2hl_2", "acbff_fut_2hl_3", "acbff_fut_rx_filter", "acbff_six_q66", "acbff_six_q66_v2", "acbff_six_stop66", "as51_donchian_pb", "as51_fractal_sma", "atm01_deep_pockets", "atm10_fut_one_pct", "bfmm_esl", "bfmm_nql", "bfmmx_nql4", "bk51362_m15", "bk51362_m30", "cov_turtle_s1", "djcs_pct_reversal", "hbqts_parabolic_stop", "jjmtafm_pivot_day", "jkbk_safe", "jkbk_starting_point", "kets_stoch_sig_stop", "kftsm_zones", "krftj_pro", "lg3k_tr_day", "lgsc_sstda_fpo", "lgtt30_tt30", "ltcoat_coat_tails", "qsfund_trendline", "rgc_runaway_gap", "rgc_runaway_gap_f5", "rpdt_range_bo", "rwmts_15m_5m_rsi", "rwmts_2h_rsi400", "rwmts_2h_stoch_cci", "rwmts_30m_rsi100h", "rwmts_30m_rsi_cross", "rwmts_60m_rsi_cross", "rwmts_60m_seven", "scjleq_vol", "sdtcp_donchian", "sdtcp_nr7id", "slct_ct_formula", "sprfs_fut_hvr_nr4", "sprfs_fut_hvr_nr4ib", "sprfs_fut_nr4ib", "ss_hist_vol_crabel", "stad13_luxor", "stad1_maco", "stad1_pivot_id", "stad2_adxdiff", "stad2_bullbeater", "stad2_ccibb", "stad3_bdsr", "stad5_dsdb", "stad7_fibret", "stad7_masr", "stad9_dyf", "stad9_luxor", "stad9_nohurry", "stad9_redrover", "tbabc_powertool", "tdperl_clop_short", "tscom_imaster", "tttt1_tradetimer", "upg18_safer2005", "vrsdd_double_doji", "wwnc_dmi", "wwnc_tbp"];
/// R4 #851 (4): how many trades were held over a day the card does not use. Display only.
pub fn gap_note(id: &str, x: &Ctx, from: usize, to: usize, trades: &[Trade]) -> Option<String> {
    let t = &x.r.first()?.ticker;
    let india = matches!(t.as_str(), "NIFTY 50" | "NIFTYBANK");
    let daily = india && (futures_daily(id) || (applies(id, t) && !SAME_DAY.contains(&id)));
    if !daily && !CHART_CARDS.contains(&id) { return prev_day_note(id, x, from, to); }
    let futures = daily || (india && (id == "aanto_trend_one" || id.starts_with("bk51362_")));
    let m = if futures { x.fut } else { x.minutes }?;
    let no_volume = crate::books::sprfs::VOLUME_CARDS.contains(&id);
    let used = |i: usize| {
        let d = &x.r[i].date;
        if daily && !no_volume { m.fut_bar(t, d).is_some() } else if daily || (futures && id == "aanto_trend_one") { m.fut_day(d).is_some() } else { m.day(d).is_some() }
    };
    let first = (from..=to).find(|&i| used(i))?;
    let missing: Vec<bool> = (0..=to).map(|i| i > first && !used(i)).collect();
    let n = trades.iter().filter(|t| t.legs.first().is_some_and(|l| (l.i + 1..=t.exit_i.min(to)).any(|i| missing[i]))).count();
    let resting = if RESTING_CARDS.contains(&id) { "; resting stops and targets are not tested on such a day" } else { "" };
    let held = (n > 0).then(|| format!("{n} trade(s) were held over a day this card has no usable data for; the position is carried over it{resting}."));
    match (held, prev_day_note(id, x, from, to)) { (Some(a), Some(b)) => Some(format!("{a} {b}")), (a, b) => a.or(b) }
}

/// R4 #975 (5) (#851 (4)): a daily NIFTY futures card whose run holds the left-out 24 Feb 2022 says which day 25 Feb is compared with.
/// The other five have no previous-day level: they read today's open or range, or carry intraday bars.
fn prev_day_note(id: &str, x: &Ctx, from: usize, to: usize) -> Option<String> {
    let t = &x.r.first()?.ticker;
    if t != "NIFTY 50" || !(futures_daily(id) || applies(id, t)) || matches!(id, "as51_ema_scalp" | "stad7_idbo" | "acbff_open_rel" | "jmls_ma_cross_30m" | "eichb_rsi_sar") { return None; }
    let (f, days) = (x.fut?, x.r.get(from..=to)?);
    let out = days.iter().any(|r| r.date == "2022-02-24") && days.iter().any(|r| r.date == "2022-02-25") && f.fut_bar(t, "2022-02-24").is_none();
    out.then(|| "On NIFTY futures 24 Feb 2022 is left out (the minute file stops at 15:14), so 25 Feb 2022 is compared with 23 Feb.".to_string())
}

/// R4 #726 (2): the page sentence when a position is still open and the futures file holds no price on the run's last days. Display only.
pub fn hole_note(id: &str, x: &Ctx, from: usize, to: usize, trades: &[Trade]) -> Option<String> {
    let t = &x.r.first()?.ticker;
    let daily = futures_daily(id) || (applies(id, t) && !SAME_DAY.contains(&id));
    if !daily || !matches!(t.as_str(), "NIFTY 50" | "NIFTYBANK") || !trades.iter().any(|t| t.open) { return None; }
    let f = x.fut?;
    let last = (from..=to).rev().find(|&i| f.price_day(&x.r[i].date).is_some())?;
    if last == to { return None; }
    let valued = *crate::books::sprfs::fut_daily_rows(id, x, from, to).1.last()?;
    Some(format!("No futures prices from {} to {}; the open position is valued at the close of {}.", x.r[last + 1].date, x.r[to].date, x.r[valued].date))
}

/// Runs the card on the futures daily bars (+ futures minutes for the same-day rules) of an India context; None when the pair is not re-opened.
pub fn reopen(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ACTIVE.with(|a| a.get()) || !applies(id, &x.r.first()?.ticker) { return None; }
    reopen_with(id, x, from, to, &|y| crate::connors::run(id, y, 0, y.r.len() - 1, p))
}
/// The roll-aware wrapper; `run` is the card's own run on the prepared futures context (a closure so the wrapper can be tested on its own).
pub fn reopen_with(id: &str, x: &Ctx, from: usize, to: usize, run: &dyn Fn(&Ctx) -> Option<Vec<Trade>>) -> Option<Vec<Trade>> {
    REFUSAL.with(|f| *f.borrow_mut() = None); // a refusal left by an earlier run on this thread must never reach this id (every caller: backtest, units, readiness, baskets)
    let (rows, map) = crate::books::sprfs::fut_daily_rows(id, x, from, to);
    if rows.len() < 2 { return Some(vec![]); }
    let same_day = SAME_DAY.contains(&id);
    let ex = x.fut.map(expiries).unwrap_or_default();
    let e: Vec<String> = rows.iter().map(|r| ex.get(&r.date).cloned().unwrap_or_default()).collect();
    if e.iter().any(|s| s.is_empty()) { return Some(vec![]); } // no expiry table for a day: never guess a roll
    let roll_day: Vec<bool> = (0..rows.len()).map(|j| j > 0 && e[j] != e[j - 1]).collect();
    let (use_rows, off) = if same_day { (rows.clone(), vec![0.0; rows.len()]) } else {
        let r = x.fut.map_or_else(|| Ok(Rolls::new()), rolls);
        // the days after the last daily bar are read by the ledger view: their contract needs its pair too
        let tail = x.r[map[rows.len() - 1]..=to].iter().filter_map(|d| ex.get(&d.date)).max().unwrap_or(&e[rows.len() - 1]);
        match r.and_then(|r| roll_gap(&r, &e[rows.len() - 1], tail).and_then(|_| back_adjust(&rows, &e, &r))) {
            Ok((a, o, _)) => (a, o),
            Err(why) => { REFUSAL.with(|f| *f.borrow_mut() = Some(format!("calculation_unavailable: FUT1 re-opening of {id}: {why}. No performance is published."))); return Some(vec![]); }
        }
    };
    let mut y = Ctx::new(&use_rows, &use_rows, &[]);
    let walk = x.fut.map(|f| walk_minutes(id, &x.r[0].ticker, f));
    if same_day { y.minutes = walk; }
    // Q536: a minute-resolved (EP6) multi-day card walks the futures minutes (before 15:30) shifted by each day's back-adjustment offset, the order of its same-day levels is decided there
    if !same_day && (crate::intraday_ep6::IDS.contains(&id) || Q536_MIN.contains(&id)) {
        y.minutes = walk;
        MSHIFT.with(|m| *m.borrow_mut() = use_rows.iter().zip(&off).map(|(r, o)| (r.date.clone(), *o)).collect());
    }
    y.fut = x.fut;
    OFFSETS.with(|o| *o.borrow_mut() = off.clone());
    ACTIVE.with(|a| a.set(true));
    let guard = RunGuard;
    let r = run(&y);
    drop(guard);
    // same-day rules keep EMA state across days: no entry on a roll day (the first day of a new contract), where the state still holds the old contract's closes
    let r = r.map(|t| if WARMUP.contains(&id) { t.into_iter().filter(|z| z.legs[0].i >= 51).collect() } else { t });
    let back = LOOKBACK.iter().find(|(i, _)| *i == id).map_or(1, |(_, n)| *n);
    let r = r.map(|t| if same_day { t.into_iter().filter(|z| { let i = z.legs[0].i; !(i + 1 >= back && (i + 1 - back..=i).any(|j| roll_day[j])) }).collect() } else { t });
    if MULTI.contains(&id) {
        // Q536: a multi-leg trade is returned on the back-adjusted scale and only inside the units account, which prices each unit on its own entry contract from the scale below
        if !UNITS_OK.with(|a| a.get()) {
            REFUSAL.with(|f| *f.borrow_mut() = Some(format!("calculation_unavailable: FUT1 re-opening of {id}: its multi-unit trades are priced only inside the units account. No performance is published.")));
            return Some(vec![]);
        }
        let n = x.r.len();
        let (mut o, mut c, mut of) = (vec![f64::NAN; n], vec![f64::NAN; n], vec![0.0; n]);
        for (k, r) in use_rows.iter().enumerate() { o[map[k]] = r.open; c[map[k]] = r.close; of[map[k]] = off[k]; }
        for i in 1..n { if c[i].is_nan() { c[i] = c[i - 1]; } }
        SCALE.with(|s| *s.borrow_mut() = Some(UnitsScale { o, c, off: of }));
        return r.map(|t| reindex(x, t.clone(), t, &map));
    }
    // runtime guard (also in release builds, R4 #419): a multi-leg or scale-out trade would need its own entry-bar offset per leg; the cards in REOPEN open one
    // position per trade, so anything else is refused, never priced on one offset.
    if r.as_ref().is_some_and(|t| t.iter().any(|z| z.legs.len() != 1 || !z.exits.is_empty())) {
        REFUSAL.with(|f| *f.borrow_mut() = Some(format!("calculation_unavailable: FUT1 re-opening of {id}: a trade with more than one leg or a scale-out cannot be priced on the contract held at entry. No performance is published.")));
        return Some(vec![]);
    }
    // prices on the contract held at entry: adjusted price - the entry bar's offset (single-leg trades only, guarded above)
    r.map(|mut t| { let found = t.clone(); for z in &mut t { let o = off[z.legs[0].i]; for l in &mut z.legs { l.px -= o; } z.exit_px -= o; } reindex(x, found, t, &map) })
}

/// sprfs::remap back to the index rows, keeping the fill minutes the card registered on its futures bars.
fn reindex(x: &Ctx, found: Vec<Trade>, priced: Vec<Trade>, map: &[usize]) -> Vec<Trade> {
    let out = crate::books::sprfs::remap(priced, map);
    for (a, b) in found.iter().zip(&out) { crate::intraday::move_fill(&x.r[0].ticker, a, b); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connors::Leg;
    fn row(d: &str, o: f64, h: f64, l: f64, c: f64) -> crate::Row { crate::Row { ticker: "NIFTY 50".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn back_adjust_removes_the_gap() {
        let rows = vec![row("2020-01-01", 100., 101., 99., 100.), row("2020-01-02", 100., 101., 99., 100.), row("2020-01-03", 130., 131., 129., 130.), row("2020-01-06", 130., 131., 129., 130.)];
        let exp: Vec<String> = ["A", "A", "B", "B"].iter().map(|s| s.to_string()).collect();
        let (adj, off, rolls) = back_adjust(&rows, &exp, &pairs(&[("A", "B", 100., 130.)])).unwrap();
        assert_eq!((rolls, off), (1, vec![30., 30., 0., 0.]));
        assert!(adj.windows(2).all(|w| (w[1].open - w[0].close).abs() < 1e-9), "no gap left in the adjusted series");
    }
    fn pairs(v: &[(&str, &str, f64, f64)]) -> Rolls { v.iter().map(|(a, b, o, n)| (a.to_string(), (b.to_string(), n - o))).collect() }
    fn write_rolls(dir: &std::path::Path, v: &[(&str, &str, f64, f64)]) {
        let t: String = v.iter().map(|(a, b, o, n)| format!("{a},{a},{b},{o},{n},x.csv\n")).collect();
        std::fs::write(dir.join("NIFTY_50.FUT1.rolls.csv"), format!("date,old_expiry,new_expiry,old_close,new_close,source\n{t}")).unwrap();
    }
    /// R4 #688: the gap is the exchange's difference, the expiries inside a hole add up, a missing pair is an error.
    #[test]
    fn a_hole_over_several_rolls_adds_the_pairs_and_a_missing_pair_is_refused() {
        let rows = vec![row("2020-01-01", 100., 100., 100., 100.), row("2020-03-06", 150., 150., 150., 150.)];
        let exp: Vec<String> = ["A", "C"].iter().map(|s| s.to_string()).collect();
        let r = pairs(&[("A", "B", 100., 107.), ("B", "C", 120., 115.)]);
        assert_eq!(back_adjust(&rows, &exp, &r).unwrap().1, vec![2., 0.]);
        assert!(back_adjust(&rows, &exp, &pairs(&[("A", "B", 100., 107.)])).unwrap_err().contains("after the B expiry"));
        assert!(roll_gap(&r, "C", "A").is_err(), "never backwards");
    }
    /// R4 #703: a re-dated expiry is found by its days.csv label (not the date column); a missing, malformed, NaN or repeated row refuses
    /// the run and the ledger view, never the cash rows.
    #[test]
    fn rolls_file_re_dated_missing_and_bad_rows() {
        let dir = std::env::temp_dir().join(format!("fut1-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), "Date,Time,Open,High,Low,Close,Volume,OI\n2020-01-29,09:15,100,101,99,100,10,1\n2020-02-03,09:15,130,131,129,130,10,1\n").unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.days.csv"), "Date,expiry\n2020-01-29,2020-01-30\n2020-02-03,2020-02-27\n").unwrap();
        let cash: Vec<crate::Row> = ["2020-01-29", "2020-02-03"].iter().map(|d| row(d, 60., 65., 50., 60.)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let file = |body: &str| std::fs::write(dir.join("NIFTY_50.FUT1.rolls.csv"), format!("date,old_expiry,new_expiry,old_close,new_close,source\n{body}")).unwrap();
        // re-dated: the exchange closed the contract on 01-29, days.csv labels it 01-30
        file("2020-01-29,2020-01-30,2020-02-27,100,130,x.csv\n");
        assert_eq!(ledger_view("sdtcp_donchian", &x, 0, 1).unwrap().unwrap().c[0], 130.);
        let good = "2020-01-29,2020-01-30,2020-02-27,100,130,x.csv\n";
        for bad in [None, Some("short,row\n".to_string()), Some(good.replace("130", "nan")), Some(good.replace("100", "-1")), Some(format!("{good}{good}"))] {
            match &bad { Some(b) => file(b), None => std::fs::remove_file(dir.join("NIFTY_50.FUT1.rolls.csv")).unwrap() }
            let t = reopen_with("sdtcp_donchian", &x, 0, 1, &|_| panic!("the card must not run")).unwrap();
            let why = take_refusal().expect("refused");
            assert!(t.is_empty() && why.contains("FUT1.rolls.csv"), "{bad:?}: {why}");
            let e = ledger_view("sdtcp_donchian", &x, 0, 1).err().expect("an error, never the cash rows");
            assert!(e.starts_with("calculation_unavailable") && e.contains("FUT1.rolls.csv"), "{e}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// R4 #688 / #651 F1: a day of a third contract inside a hole takes that contract's own offset in the excursion path.
    #[test]
    fn a_third_contract_inside_a_hole_takes_its_own_offset() {
        let dir = std::env::temp_dir().join(format!("fut1-third-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), "Date,Time,Open,High,Low,Close,Volume,OI\n2020-01-01,09:15,100,101,99,100,10,1\n2020-02-03,09:15,110,111,105,110,,1\n2020-03-02,09:15,130,131,129,130,10,1\n").unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.days.csv"), "Date,expiry\n2020-01-01,A\n2020-02-03,B\n2020-03-02,C\n").unwrap();
        write_rolls(&dir, &[("A", "B", 100., 107.), ("B", "C", 110., 125.)]);
        let cash: Vec<crate::Row> = ["2020-01-01", "2020-02-03", "2020-03-02"].iter().map(|d| row(d, 60., 65., 50., 60.)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let v = ledger_view("sdtcp_donchian", &x, 0, 2).unwrap().unwrap();
        // offsets: A = 22, B = 15, C = 0
        assert_eq!((v.c[0], v.h[1], v.l[1], v.c[2]), (122., 126., 120., 130.));
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// Drives reopen_with on a real FUT1 minute file + FUT1.days.csv (written to a temp dir): expiry parsing, the daily bars built from the minutes,
    /// the roll day, the roll filter of the same-day rule and the price shift of a trade that spans the roll.
    #[test]
    fn reopen_on_a_real_fut1_roll_pays_no_gap_and_filters_roll_day_entries() {
        let dir = std::env::temp_dir().join(format!("fut1-roll-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // four days, two minutes each (09:15, 09:16), volume > 0; contract A on days 1-2, contract B from day 3 opening 30 points higher (the roll gap)
        let days = [("2020-01-01", 100.), ("2020-01-02", 100.), ("2020-01-03", 130.), ("2020-01-06", 130.)];
        let mut m = String::from("Date,Time,Open,High,Low,Close,Volume,OI\n");
        let mut d = String::from("Date,expiry,source,bars,first,last,volume_verified,vol_over_bhav_contracts,flag\n");
        for (i, (date, p)) in days.iter().enumerate() {
            m += &format!("{date},09:15,{p},{},{},{p},10,1\n{date},09:16,{p},{},{},{p},10,1\n", p + 1., p - 1., p + 1., p - 1.);
            d += &format!("{date},{},store,2,09:15,09:16,1,75.0,\n", if i < 2 { "2020-01-30" } else { "2020-02-27" });
        }
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), m).unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.days.csv"), d).unwrap();
        write_rolls(&dir, &[("2020-01-30", "2020-02-27", 100., 130.)]);
        let cash: Vec<crate::Row> = days.iter().map(|(date, p)| row(date, *p, p + 1., p - 1., *p)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        assert!(x.fut.is_some());
        let trade = |dir: f64, e: usize, xi: usize, epx: f64, xpx: f64| Trade { dir, legs: vec![Leg { i: e, px: epx, w: 1. }], exit_i: xi, exit_px: xpx, reason: "stub".into(), entry_kind: "close", signal_i: xi, open: false, exits: vec![] };
        // multi-day rule: a long from day 2 (index 1) to day 4 (index 3) across the roll; on the ADJUSTED rows both closes are 130 (no gap), so the trade earns 0
        let t = reopen_with("sdtcp_donchian", &x, 0, 3, &|y| { assert!((y.r[1].close - 130.).abs() < 1e-9 && (y.r[3].close - 130.).abs() < 1e-9, "the card sees the adjusted series: {:?}", y.r.iter().map(|r| r.close).collect::<Vec<_>>()); Some(vec![trade(1., 1, 3, y.r[1].close, y.r[3].close)]) }).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].px, t[0].exit_px), (100., 100.), "prices are shown on the contract held at entry (the old one: 100)");
        assert_eq!(t[0].ret(0.), 0.0, "no roll gap as profit");
        // the raw rows would have paid +30 on the same trade
        assert_eq!((cash[3].close - cash[1].close) / cash[1].close, 0.3);
        // same-day rule: raw rows; an entry on the roll day (index 2) is dropped, the others stay
        let s = reopen_with("as51_ema_scalp", &x, 0, 3, &|y| { assert!((y.r[2].open - 130.).abs() < 1e-9 && (y.r[1].close - 100.).abs() < 1e-9, "raw rows for the same-day rule"); Some(vec![trade(1., 1, 1, 100., 101.), trade(1., 2, 2, 130., 131.), trade(1., 3, 3, 130., 131.)]) }).unwrap();
        assert_eq!(s.iter().map(|z| z.legs[0].i).collect::<Vec<_>>(), vec![1, 3], "the roll-day entry is dropped");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R4 #726 (2): an open position before a hole at the end of the futures file gets the sentence with both dates; a closed one or a full file none.
    #[test]
    fn hole_note_names_both_dates_for_an_open_position() {
        let dir = std::env::temp_dir().join(format!("fut1-hole-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dates = ["2020-01-01", "2020-01-02", "2020-01-03", "2020-01-06"];
        let mut m = String::from("Date,Time,Open,High,Low,Close,Volume,OI\n");
        for d in &dates[..2] { m += &format!("{d},09:15,100,101,99,100,10,1\n"); }
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), m).unwrap();
        let cash: Vec<crate::Row> = dates.iter().map(|d| row(d, 60., 65., 50., 60.)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let mut t = vec![Trade { dir: 1., legs: vec![Leg { i: 0, px: 100., w: 1. }], exit_i: 1, exit_px: 100., reason: "open".into(), entry_kind: "close", signal_i: 1, open: true, exits: vec![] }];
        let got = hole_note("acbff_fut_5c_perp", &x, 0, 3, &t);
        assert_eq!(got.as_deref(), Some("No futures prices from 2020-01-03 to 2020-01-06; the open position is valued at the close of 2020-01-02."));
        assert_eq!(hole_note("acbff_fut_5c_perp", &x, 0, 1, &t), None, "no hole");
        t[0].open = false;
        assert_eq!(hole_note("acbff_fut_5c_perp", &x, 0, 3, &t), None, "nothing open");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Q561 (R4 #460, K4 FINDING-1203): the ledger view of a re-opened pair reads the futures bars on the contract held at entry, never the cash rows.
    #[test]
    fn ledger_view_marks_a_reopened_trade_on_the_held_contract() {
        let dir = std::env::temp_dir().join(format!("fut1-view-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // contract A on days 1-2 (around 100), contract B from day 3 opening 30 higher (the roll gap); the 4th cash day has no futures minutes
        let days = [("2020-01-01", 100., Some("A")), ("2020-01-02", 100., Some("A")), ("2020-01-03", 130., Some("B")), ("2020-01-06", 130., None), ("2020-01-07", 130., Some("B"))];
        let mut m = String::from("Date,Time,Open,High,Low,Close,Volume,OI\n");
        let mut d = String::from("Date,expiry,source,bars,first,last,volume_verified,vol_over_bhav_contracts,flag\n");
        for (date, p, c) in days { if let Some(c) = c { m += &format!("{date},09:15,{p},{},{},{p},10,1\n", p + 1., p - 1.); d += &format!("{date},{c},store,1,09:15,09:15,1,75.0,\n"); } }
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), m).unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.days.csv"), d).unwrap();
        write_rolls(&dir, &[("A", "B", 100., 130.)]);
        // cash rows far below the futures: any cash price in the path or the marks shows
        let cash: Vec<crate::Row> = days.iter().map(|(date, _, _)| row(date, 60., 65., 50., 60.)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let stub = |y: &Ctx| Some(vec![Trade { dir: 1., legs: vec![Leg { i: 1, px: y.r[1].close, w: 1. }], exit_i: y.r.len() - 1, exit_px: y.r[y.r.len() - 1].close, reason: "stub".into(), entry_kind: "close", signal_i: y.r.len() - 1, open: false, exits: vec![] }]);
        let t = reopen_with("sdtcp_donchian", &x, 0, 4, &stub).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].legs[0].px, t[0].exit_px), (1, 4, 100., 100.));
        let v = ledger_view("sdtcp_donchian", &x, 0, 4).unwrap().expect("a re-opened pair has a view");
        let pts = crate::accounting::path_points(&v, &t[0]);
        assert!(!pts.is_empty() && pts.iter().all(|p| p.1 >= 99. - 1e-9 && p.1 <= 101. + 1e-9), "every price on the entry contract: {pts:?}");
        let (mae, mfe, _) = crate::accounting::excursion(&v, &t[0]).unwrap();
        assert!((mae + 0.01).abs() < 1e-9 && (mfe - 0.01).abs() < 1e-9 && mae <= t[0].ret(0.) && t[0].ret(0.) <= mfe, "{mae} {mfe}");
        let marks = crate::futures::marks(&v, &t).unwrap();
        assert!((1..=4).all(|k| (marks[k] - 100.).abs() < 1e-9), "{marks:?}");
        assert!(crate::accounting::excursion(&x, &t[0]).unwrap().0 < -0.4, "the cash context is what the finding saw");
        // a futures-daily card reads the raw front contract: no adjustment, no shift
        let r = ledger_view("acbff_fut_2hl_2", &x, 0, 4).unwrap().unwrap();
        assert_eq!((r.c[1], r.c[2], r.c[3], r.c[4]), (100., 130., 130., 130.));
        assert!(ledger_view("conn_rsi2", &x, 0, 4).unwrap().is_none(), "no view for a cash run");
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn the_incomplete_day_sentence_is_added_once_and_only_to_listed_cards() {
        assert_eq!(day_note("aanto_trend_one", "x."), format!("x. {INCOMPLETE_DAY_NOTE}"));
        assert_eq!(day_note("conn_rsi2", "x."), "x.");
    }
    #[test]
    fn ledger_view_keeps_the_prices_of_a_blank_volume_day() {
        // R4 #651: day 2 has blank volume (dropped by the volume rule); the held trade's excursion still sees its low 80, the close stays carried
        let dir = std::env::temp_dir().join(format!("fut1-blank-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), "Date,Time,Open,High,Low,Close,Volume,OI\n2020-01-01,09:15,100,101,99,100,10,1\n2020-01-02,09:15,100,101,80,90,,1\n2020-01-03,09:15,100,101,99,100,10,1\n").unwrap();
        let cash: Vec<crate::Row> = ["2020-01-01", "2020-01-02", "2020-01-03"].iter().map(|d| row(d, 60., 65., 50., 60.)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let v = ledger_view("acbff_fut_2hl_2", &x, 0, 2).unwrap().unwrap();
        assert_eq!((v.h[1], v.l[1], v.c[1]), (101., 80., 100.));
        let t = Trade { dir: 1., legs: vec![Leg { i: 0, px: 100., w: 1. }], exit_i: 2, exit_px: 100., reason: "x".into(), entry_kind: "close", signal_i: 2, open: false, exits: vec![] };
        assert!((crate::accounting::excursion(&v, &t).unwrap().0 + 0.2).abs() < 1e-9);
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// R4 #851: a complete session with a blank volume column is a normal bar (entry, previous bar, gap through the stop),
    /// an incomplete one is not; a volume card keeps both out. Fails if fut_daily_rows goes back to fut_day.
    #[test]
    fn a_complete_blank_volume_day_is_a_bar_for_cards_reading_no_volume() {
        let dir = std::env::temp_dir().join(format!("fut1-851-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let day = |d: &str, n: u16, px: f64, vol: &str| (555..555 + n).map(|m| format!("{d},{:02}:{:02},{px},{px},{px},{px},{vol},1\n", m / 60, m % 60)).collect::<String>();
        // A: close 100. I: incomplete (90 minutes), far lower. B: complete, blank, -2% = signal. C: opens through the 1% stop.
        let body = day("2020-01-01", 375, 100., "10") + &day("2020-01-02", 90, 90., "") + &day("2020-01-03", 375, 98., "") + &day("2020-01-06", 375, 96., "10");
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), format!("Date,Time,Open,High,Low,Close,Volume,OI\n{body}")).unwrap();
        let cash: Vec<crate::Row> = ["2020-01-01", "2020-01-02", "2020-01-03", "2020-01-06"].iter().map(|d| row(d, 60., 65., 50., 60.)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let rows = |id: &str| crate::books::sprfs::fut_daily_rows(id, &x, 0, 3).1;
        assert_eq!((rows("atm10_fut_one_pct"), rows("atm04_fut_vomund")), (vec![0, 2, 3], vec![0, 3]));
        let t = crate::connors::run("atm10_fut_one_pct", &x, 0, 3, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (2, 98., 3, 96.));
        // the minute walk sees the blank day too, not the incomplete one
        let walk = walk_minutes("atm10_fut_one_pct", "NIFTY 50", x.fut.unwrap());
        assert!(walk.day("2020-01-03").is_some() && walk.day("2020-01-02").is_none() && x.fut.unwrap().day("2020-01-03").is_none());
        // the incomplete day is carried over, and the card says so
        let held = Trade { dir: 1., legs: vec![Leg { i: 0, px: 100., w: 1. }], exit_i: 3, exit_px: 96., reason: "x".into(), entry_kind: "close", signal_i: 0, open: false, exits: vec![] };
        let note = gap_note("atm10_fut_one_pct", &x, 0, 3, std::slice::from_ref(&held)).unwrap();
        assert!(note.starts_with("1 trade(s)"), "{note}");
        assert_eq!(gap_note("conn_rsi2", &x, 0, 3, &[held]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// REV-1225: a blank-volume day is a bar only with possible prices; NIFTYBANK reads the same rule; only a card with resting
    /// orders says they are not tested.
    #[test]
    fn blank_volume_days_need_valid_prices_and_the_note_names_resting_orders() {
        let dir = std::env::temp_dir().join(format!("fut1-851b-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let day = |d: &str, n: u16, vol: &str, bad: &str| (555..555 + n).map(|m| {
            let ohlc = if m == 600 && !bad.is_empty() { bad } else { "100,101,99,100" };
            format!("{d},{:02}:{:02},{ohlc},{vol},1\n", m / 60, m % 60)
        }).collect::<String>();
        let bad = ["0,101,0,100", "-1,101,-1,100", "100,inf,99,100", "100,99,101,100", "102,101,99,100", "100,101,99,98"];
        let mut body = day("2020-01-01", 375, "10", "") + &day("2020-01-02", 375, "", "") + &day("2020-01-03", 90, "", "");
        for (k, b) in bad.iter().enumerate() { body += &day(&format!("2020-02-0{}", k + 1), 375, "", b); }
        let path = dir.join("NIFTYBANK.FUT1.m1.csv");
        std::fs::write(&path, format!("Date,Time,Open,High,Low,Close,Volume,OI\n{body}")).unwrap();
        let m: &'static crate::intraday::Minutes = Box::leak(Box::new(crate::intraday::Minutes::scan_fut(path.to_str().unwrap()).unwrap()));
        assert!(m.fut_bar("NIFTYBANK", "2020-01-02").is_some_and(|(_, v)| v.is_none()));
        assert!(m.fut_bar("NIFTYBANK", "2020-01-03").is_none(), "incomplete session");
        for (k, b) in bad.iter().enumerate() { assert!(m.fut_bar("NIFTYBANK", &format!("2020-02-0{}", k + 1)).is_none(), "{b}"); }
        let cash: Vec<crate::Row> = ["2020-01-01", "2020-01-03", "2020-02-01"].iter().map(|d| row(d, 100., 101., 99., 100.))
            .map(|mut r| { r.ticker = "NIFTYBANK".into(); r }).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = Some(m);
        let held = [Trade { dir: 1., legs: vec![Leg { i: 0, px: 100., w: 1. }], exit_i: 2, exit_px: 100., reason: "x".into(), entry_kind: "close", signal_i: 0, open: false, exits: vec![] }];
        let note = |id: &str| gap_note(id, &x, 0, 2, &held);
        // the last row has no usable day after the first: both cards count the trade, only the one with a stop names it
        assert!(note("atm10_fut_one_pct").is_some_and(|n| n.contains("resting stops")));
        assert!(note("atm04_fut_vomund").is_some_and(|n| n.starts_with("1 trade(s)") && !n.contains("resting")));
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_run_over_24_feb_2022_names_the_day_25_feb_is_compared_with() {
        let dir = std::env::temp_dir().join(format!("fut1-975-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("NIFTY_50.FUT1.m1.csv");
        let body: String = ["2022-02-23", "2022-02-25"].iter().flat_map(|d| (555..930).map(move |m| format!("{d},{:02}:{:02},100,101,99,100,10,1\n", m / 60, m % 60))).collect();
        std::fs::write(&path, format!("Date,Time,Open,High,Low,Close,Volume,OI\n{body}")).unwrap();
        let cash: Vec<crate::Row> = ["2022-02-23", "2022-02-24", "2022-02-25"].iter().map(|d| row(d, 100., 101., 99., 100.)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(path.to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        assert!(gap_note("atm10_fut_one_pct", &x, 0, 2, &[]).is_some_and(|n| n.contains("compared with 23 Feb")));
        assert_eq!(gap_note("atm10_fut_one_pct", &x, 0, 0, &[]), None);
        for id in ["as51_st_pivot", "lgvp_volpat"] { assert!(gap_note(id, &x, 0, 2, &[]).is_some(), "{id}"); }
        assert_eq!(gap_note("stad7_idbo", &x, 0, 2, &[]), None);
        assert_eq!(gap_note("conn_rsi2", &x, 0, 2, &[]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_multi_leg_trade_is_refused_at_runtime() {
        let dir = std::env::temp_dir().join(format!("fut1-leg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let days = [("2020-01-01", 100.), ("2020-01-02", 100.), ("2020-01-03", 130.)];
        let mut m = String::from("Date,Time,Open,High,Low,Close,Volume,OI\n");
        let mut d = String::from("Date,expiry,source,bars,first,last,volume_verified,vol_over_bhav_contracts,flag\n");
        for (i, (date, p)) in days.iter().enumerate() {
            m += &format!("{date},09:15,{p},{},{},{p},10,1\n", p + 1., p - 1.);
            d += &format!("{date},{},store,1,09:15,09:15,1,75.0,\n", if i < 2 { "A" } else { "B" });
        }
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), m).unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.days.csv"), d).unwrap();
        write_rolls(&dir, &[("A", "B", 100., 130.)]);
        let cash: Vec<crate::Row> = days.iter().map(|(date, p)| row(date, *p, p + 1., p - 1., *p)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let two = Trade { dir: 1., legs: vec![Leg { i: 0, px: 130., w: 0.5 }, Leg { i: 1, px: 130., w: 0.5 }], exit_i: 2, exit_px: 130., reason: "stub".into(), entry_kind: "close", signal_i: 2, open: false, exits: vec![] };
        let r = reopen_with("sdtcp_donchian", &x, 0, 2, &|_| Some(vec![two.clone()])).unwrap();
        assert!(r.is_empty(), "no trades are published");
        let msg = take_refusal().expect("a refusal is set");
        assert!(msg.starts_with("calculation_unavailable:") && msg.contains("more than one leg"), "{msg}");
        assert!(take_refusal().is_none(), "taken once");
        // regression (review F1): a refusal set by one id and never taken must not reach the next id's run, whichever caller runs it
        reopen_with("sdtcp_donchian", &x, 0, 2, &|_| Some(vec![two.clone()])).unwrap();
        let next = reopen_with("djcs_pct_reversal", &x, 0, 2, &|_| Some(vec![])).unwrap();
        assert!(next.is_empty() && take_refusal().is_none(), "a stale refusal leaked into the next run");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn norgate_scope_refuses_a_missing_raw_price() {
        let mk = crate::futures::MARKETS.iter().find(|m| m.sym == "&LFT").unwrap();
        let t = crate::futures::ticker(mk);
        let r: Vec<crate::Row> = (0..3).map(|i| crate::Row { ticker: t.clone(), date: format!("2004-01-{:02}", 1 + i), open: 110., high: 111., low: 109., close: 110., volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), vec![100., f64::NAN, 102.]);
        let _ = take_refusal();
        assert!(norgate_scope("mhp_ftse_3_20040712", &x).is_none(), "no scope");
        let why = take_refusal().expect("explicit refusal");
        assert!(why.contains("2004-01-02") && why.starts_with("needs_data"), "{why}");
        assert_eq!(offset(1), 0.0);
    }
    /// Review M1 (R4 #421): a percent stop through reopen_with with a NON-constant offset vector [42, 42, 12, 12, 0, 0] (two rolls). The short is opened on bar 2
    /// (reset bar, offset 12) and the buy stop is hit on bar 4 (offset 0), after a roll: raw lowest low on the entry contract 127 -> level 127 x 1.02 = 129.54 on that
    /// contract = 141.54 on the adjusted series. Taking the percent at the hit bar's offset (140.76) or at bar 0's offset (139.94) gives different prices.
    #[test]
    fn percent_levels_use_the_reset_bars_offset_across_two_rolls() {
        let dir = std::env::temp_dir().join(format!("fut1-pct-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // (date, contract, raw open, high, low, close)
        let days = [("2020-01-01", "A", 100., 100., 100., 100.), ("2020-01-02", "A", 100., 100., 100., 100.), ("2020-01-03", "B", 130., 130., 128., 129.),
                    ("2020-01-06", "B", 129., 129., 127., 128.), ("2020-01-07", "C", 140., 142., 139.5, 141.), ("2020-01-08", "C", 141., 142., 141., 141.5)];
        let mut m = String::from("Date,Time,Open,High,Low,Close,Volume,OI\n");
        let mut d = String::from("Date,expiry,source,bars,first,last,volume_verified,vol_over_bhav_contracts,flag\n");
        for (date, c, o, h, l, cl) in days { m += &format!("{date},09:15,{o},{h},{l},{cl},10,1\n"); d += &format!("{date},{c},store,1,09:15,09:15,1,75.0,\n"); }
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), m).unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.days.csv"), d).unwrap();
        write_rolls(&dir, &[("A", "B", 100., 130.), ("B", "C", 128., 140.)]);
        let cash: Vec<crate::Row> = days.iter().map(|(date, _, o, h, l, c)| row(date, *o, *h, *l, *c)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let t = reopen_with("djcs_pct_reversal", &x, 0, 5, &|y| Some(crate::books::djcs::pct_reversal(y, 0, y.r.len() - 1, 2., 1.))).unwrap();
        assert_eq!(t.len(), 2, "{:?}", t.iter().map(|z| (z.legs[0].i, z.exit_i)).collect::<Vec<_>>());
        // short: entry on bar 2 (contract B, shown 129), exit 141.54 adjusted = 129.54 on contract B
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (-1., 2, 4));
        assert!((t[0].legs[0].px - 129.0).abs() < 1e-9 && (t[0].exit_px - 129.54).abs() < 1e-9, "{} {}", t[0].legs[0].px, t[0].exit_px);
        // long: entry on bar 4 (contract C, offset 0) at 141.54, marked open at the last close 141.5
        assert!((t[1].legs[0].px - 141.54).abs() < 1e-9 && (t[1].exit_px - 141.5).abs() < 1e-9, "{} {}", t[1].legs[0].px, t[1].exit_px);
        assert_eq!(offset(2), 0.0, "no offsets outside a run");
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// Review L1: a panic inside the card's run must not leave offsets or the ACTIVE flag behind.
    #[test]
    fn a_panicking_run_leaves_no_offsets_behind() {
        let dir = std::env::temp_dir().join(format!("fut1-pan-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let days = [("2020-01-01", 100.), ("2020-01-02", 100.), ("2020-01-03", 130.)];
        let mut m = String::from("Date,Time,Open,High,Low,Close,Volume,OI\n");
        let mut d = String::from("Date,expiry,source,bars,first,last,volume_verified,vol_over_bhav_contracts,flag\n");
        for (i, (date, p)) in days.iter().enumerate() { m += &format!("{date},09:15,{p},{p},{p},{p},10,1\n"); d += &format!("{date},{},store,1,09:15,09:15,1,75.0,\n", if i < 2 { "A" } else { "B" }); }
        std::fs::write(dir.join("NIFTY_50.FUT1.m1.csv"), m).unwrap();
        std::fs::write(dir.join("NIFTY_50.FUT1.days.csv"), d).unwrap();
        write_rolls(&dir, &[("A", "B", 100., 130.)]);
        let cash: Vec<crate::Row> = days.iter().map(|(date, p)| row(date, *p, *p, *p, *p)).collect();
        let mut x = Ctx::new(&cash, &cash, &[]);
        x.fut = crate::intraday::Minutes::scan_fut(dir.join("NIFTY_50.FUT1.m1.csv").to_str().unwrap()).map(|m| &*Box::leak(Box::new(m)));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reopen_with("djcs_pct_reversal", &x, 0, 2, &|_| { assert!(offset(0) == 30.0, "offsets visible inside the run"); panic!("card failed") })));
        assert!(r.is_err());
        assert_eq!(offset(0), 0.0, "offsets cleared after the unwind");
        assert!(!ACTIVE.with(|a| a.get()), "ACTIVE cleared after the unwind");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
