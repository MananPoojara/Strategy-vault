//! Admission checks for publishing backtests. Coding a rule is not proof that its data or P&L is ready.
use crate::{connors::{Ctx, Params, Status, StrategyDef}, books};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Issue {
    pub status: &'static str,
    pub note: String,
}
/// Display wording only: replaces the gate's internal audit shorthand with plain words.
pub fn plain_gate_reason(reason:&str)->String {
    [("checker: changed verified -> withheld W1.","The independent re-check changed this from matched to withheld."),
     ("checker: ","Independent re-check: "),
     (" (B_fixed_amount)",""),
     ("Blocks: B_stale_open (opening gap).","It also trades at the opening price after a gap."),
     ("path_check ","Same-day check, "),
     ("same_day_logret_share","share of gain from same-day trades")]
        .iter().fold(reason.to_string(),|s,(from,to)|s.replace(from,to))
}
fn issue(status: &'static str, note: impl Into<String>) -> Option<Issue> {
    Some(Issue { status, note: note.into() })
}

// ---------------------------------------------------------------- VIX India (user request 24 Oct 2026)
/// Rules that read the VIX open (today's, or up to two VIX bars back). India VIX opens are real only where 1-minute
/// India VIX exists (from 2015-01-09; staged file india-vix-ohlc-20261024); other days carry NaN, never the close.
pub fn reads_vix_open(def:&crate::connors::StrategyDef)->bool {
    matches!(def.id,"vix2"|"vix7"|"spmt_vix2"|"spmt_vix7"|"ststw_vix_rsi"|"vixr_cvr1"|"vixr_cvr5_1d"|"vixr_cvr5_3d"|"vixr_cvr7"|"vixr_cvr9"|"vixr_cvr10"|"vixr_all"
        |"ptjmt_cvr1"|"ptjmt_cvr5"|"ats_cvr1"|"ats_cvr_equities")
        || def.needs_series.iter().any(|s|matches!(*s,"VIX.Open"|"VIX_OHLC.Open"))
}
/// The rules read the VIX open of today and of up to two earlier VIX bars (CVR 7 reads two back).
const VIX_OPEN_LOOKBACK:usize=2;
const US_REAL_VIX_OPEN_FROM:&str="1992-01-01";
fn india(ctx:&Ctx)->bool {ctx.native_market==Some(crate::baskets::Market::India) || ctx.r.first().is_some_and(|r|r.ticker.starts_with("NIFTY"))}
fn vix_open_gap(ctx:&Ctx,def:&crate::connors::StrategyDef,from:usize,to:usize)->Option<Issue> {
    if !reads_vix_open(def) {return None;}
    if !india(ctx) { // the served CBOE VIX has close-only bars (open = close) before 1992 (STC IX VIX (2)/(7) had no such check)
        return ctx.r.get(from).filter(|r|r.date.as_str()<US_REAL_VIX_OPEN_FROM).and_then(|_|issue("needs_data",format!("This rule reads the VIX open; the served CBOE VIX history has close-only bars (open = close) before {US_REAL_VIX_OPEN_FROM}. Choose a later start; close-only bars are not used as opens.")));
    }
    let (Some(o),Some(first))=(ctx.series("VIX.Open"),ctx.vix.first) else {return None};
    let gaps:Vec<usize>=(from.saturating_sub(VIX_OPEN_LOOKBACK).max(first)..=to.min(o.len().saturating_sub(1))).filter(|&i|!o[i].is_finite()).collect();
    let &g=gaps.last()?;
    issue("needs_data",format!("The VIX open is missing on {} ({} day(s) in this period, the rule also reads the two days before its start). Real India VIX opens come from 1-minute India VIX (the first minute after NSE's 09:15 opening print) and run from 2015-01-09; NSE's daily India VIX open repeats the previous close and is not used. Choose a period after that day; no open is filled or estimated.",ctx.r[g].date,gaps.len()))
}
/// Auto-end: a VIX-open rule ends on the last day with a real VIX open when only the final days lack one (the 1-minute
/// India VIX ends before the daily NSE bars do). Earlier gaps are left to readiness / auto_start.
pub fn vix_open_end(ctx:&Ctx,def:&crate::connors::StrategyDef,to:usize)->(usize,Option<String>) {
    let Some(o)=ctx.series("VIX.Open").filter(|_|reads_vix_open(def) && india(ctx) && ctx.vix.first.is_some_and(|f|f<to) && to<ctx.r.len()) else {return (to,None)};
    match (0..=to).rev().find(|&i|o[i].is_finite()) {
        Some(end) if end<to && end>ctx.vix.first.unwrap_or(0) => (end,Some(format!("Ended {}: the real VIX open (1-minute India VIX) is available to that day; the later daily bars open at the previous close, so they are not used.",ctx.r[end].date))),
        _ => (to,None),
    }
}
// ---------------------------------------------------------------- end VIX India

/// R4 #361 (1) + Q9 (18 Nov 2026): cards whose arithmetic over the breadth / TRIN series is a FIXED look-back (a streak of N closes, a
/// today-vs-yesterday ratio, a level test, an N-day simple average that blanks for exactly N bars) with no cumulative or EMA state carried
/// through the gap: a missing INTERIOR day blanks the signal for that look-back (NaN compares false, nothing is filled) so it must not
/// move the start. Leading gaps still refuse and auto-start says so. Each id is read in its module (see authors/backlog-1118/Q9/FINAL.md).
/// Q572 (3 Dec 2026): nfgu_r2_metals reads the DTB3 print of the bar before (R4 #861; a bond-market holiday carries the older print, release::published); a day without it makes no new signal (nfgu.rs keeps the stops).
/// Q571 (3 Dec 2026, R4 #415 applied): ftfed_small_large reads DTB3 only as the last published value within six bars of each month end (rotation.rs), so a bond-market holiday carries no information.
/// K4 (21 Dec 2026): fkpp_permanent builds its bill index from the last DTB3 print within eight bars (rotation.rs bills()), so a bond-market holiday carries no information.
/// K2 (22 Dec 2026): fidmm_ema04 builds the same bill index (rotation.rs bills(), last DTB3 print within eight bars) for its cash leg, so a bond-market holiday carries no information.
/// Q575 (7 Dec 2026): mzwws_prime_rate and stad5_im2 compare each DPRIME print with the last one seen, so a bond-market holiday carries no information.
// K1 (23 Dec 2026): rubpi_floor0 reads the last published DTB3 print (rotation.rs bills()), so a bond-market holiday carries no information.
// K2 (23 Dec 2026): javivol_skew_trade reads the last DTB3 print within ten bars before the day, so a bond-market holiday carries no information.
// K2 (24 Dec 2026): lwpro_bond_opens gives no signal on a day when &ZB has no bar that day or the day before, so a bond-market holiday carries no information.
// K2 (24 Dec 2026): rgt_cbo_dollar sends no entry order while its Dollar Index window has a missing day.
// K2 (24 Dec 2026): hbqts_fvx takes the last DGS5 print on a bond-market holiday (AmiBroker Foreign() default).
// K2 (24 Dec 2026): phbt_vix_bb_weekly takes the last VXO close of each week, so a day without one is not a gap.
// K1 (24 Dec 2026): apta_monetary averages the yield prints a week has (apta.rs), so a bond-market holiday carries no information.
// K4 (24 Dec 2026): maetf_ultimate averages DGS10/DTB3 by month like maetf_composite_rates (R4 #372), so a bond-market holiday carries no information.
// K6 (24 Dec 2026, R4 #727): the masmt 2:1 cards accrue DPRIME/DTB3 at the last print within ten bars (masmt.rs lagged), so a bond-market holiday carries no information.
// K6 (25 Dec 2026): mzwws_double_barreled tests a ten-day A/D sum (fixed look-back).
// K4 (25 Dec 2026, R4 #813): jctra carries the bond's last close over a day without a bond bar.
// K8 (25 Dec 2026): apwms_ma10_nyse is a 10-day average; a day Norgate $NYA lacks blanks that window and the position is kept.
// K6 (25 Dec 2026, R4 #854): mrina_im_groups takes the last group close of each week; a week without one gives no signal (mrina.rs).
// K5 (28 Dec 2026, R4 #1073): ss_arms_index_5ma_nse is a 5-day average of the day's TRIN (books/ss.rs, not filled); a missing breadth day blanks that window (no order), and the day-count exit still runs.
// K5 (28 Dec 2026, R4 #1080): ss_arms_index_5ma is the same 5-day TRIN average on NYSE breadth; 2019-08-20 has no TRIN, which blanks that window only (no order, day-count exit still runs).
// K1 (28 Dec 2026, R4 #1080): the two cmtl2 NYSE volume cards run their window over the days that have volumes (R4 #933), nothing filled; the position is kept on a blank day.
// K1 (1 Jan 2027): fgsmc_trin_extreme reads one day's TRIN (no signal on a blank day), fgsmc_nasdaq_share averages the days that have both volumes,
const GAP_FIXED_WINDOW:&[&str]=&["cmtl2_supply_demand_volume","cmtl2_adv_volume_brackets","jcmtt_trin","jcmtt_vix","ss_arms_index_5ma","ss_arms_index_5ma_nse","masmt_merriman_lev","masmt_vl4_lev","mrina_im_groups","jctra_intermarket_ma","jctra_intermarket_three","apwms_ma10_nyse","apwms_osc10_28","mwusmg_best_alpha","mzwws_double_barreled","ptjmt_cvr4","ptjmt_cvr4_friday","masmt_vakkur_lev_seasonal","masmt_vakkur_lev_all","masmt_pres_lev2","masmt_pres_lbm","masmt_pres_optimal","rgc_tb_xau_div","rgc_tb_uty_div","rgc_cl_xoi_div","rgc_gc_xau_dm","rgc_ga1909","wmny_bond_band","phbt_vix_bb_weekly","hbqts_fvx","javivol_skew_trade","rgt_cbo_dollar","lwpro_bond_opens","nfgu_r2_metals","pring120_rule","weir_ten_year_10pct","mzwws_prime_rate","stad5_im2","ftfed_small_large","gadm_gem","gadm_abs_sp500","gadm_appb_abs","gadm_rel_acwi","gadm_ma10_sp500","fkpp_permanent","fkpp_permanent_yearly","fidmm_ema04","rubpi_floor0","mwusmg_401k_rotation","kdta_adr191","trin4","trin4_12","trin3_10","trin3_11","trin2_11","spmt_trin_1","spmt_trin_2","spmt_trin_3","spmt_trin_4","spmt_trin_5","ats_trin_thrust","ptjmt_trin_thrusts","scarms_265","kdta_arms265","kdta_arms_ext","kdta_arms10ma","ndbrm_trin40","scarmx_21_55","apwms_trin5","apwms_updown_vol","apwms_ad10","mbhfe_tbill_roc","mbhfe_tbond_roc","mbhfe_yield_curve","arebta_d_djta","arebta_d_hlr10","arebta_d_hlr30","arebta_d_pt10y","arebta_e_durspd","arebta_tt_pt10y","arebta_ti_vl","arebta_ti_hlr30","arebta_e_pt10y","maetf_rising_rates","maetf_yield_curve","cgscy_yield_curve","apbtm_weekly_breadth","maetf_composite_rates","vkyld_cash","nfgu_pal_model","mbhfe_sp_40wk_rates","apta_monetary","lkqts_rate_timing","mpts_crb_gold","mbhfe_bond_bill_utility","mbhfe_crb_roc","ndbrm_nasdaq_ad","maetf_ultimate","fgsmc_trin_extreme","fgsmc_nasdaq_share"];
// K2 (24 Dec 2026, lead 05:31): these cards carry the position over a day without a VIX bar (books::rhvix), so an interior VIX gap must not move the start.
const VIX_GAP_CARRY:&[&str]=&["rhvix_ma_vix","rhvix_gld_vix"];
// K6 (29 Dec 2026, R4 #1176; girules added by K4): these cards read a monthly series (one value per month, books::full_series), so the day-by-day
// check does not fit it: a month missing inside the run refuses, and the run ends one month after the last value.
const MONTHLY:&[(&str,&str)]=&[("mptae_govt_baa","BAA_M"),("mptae_comm_diff","MPTAE_COMM_M24"),("mptae_ctry_diff","MPTAE_CTRY_M24"),("girules_earnings_aaa","SPCOMP_M"),("wmny_pe_5_21m","SPCOMP_M"),("girules_earnings_aaa","AAA_M"),("girules_credit_spread","BAA_M"),("weir_yield_composite","BAA_M"),("weir_yield_composite","AAA_M"),("skmi_pe10","SPCOMP_M")];
fn month(d:&str)->i32 {d[..4].parse::<i32>().unwrap_or(0)*12+d[5..7].parse::<i32>().unwrap_or(1)-1}
fn month_text(m:i32)->String {format!("{:04}-{:02}",m.div_euclid(12),m.rem_euclid(12)+1)}
/// The reason a run over `from`..=`to` (dates) cannot read the monthly series, if any.
fn monthly_issue(name:&str,series:&BTreeMap<String,f64>,from:&str,to:&str)->Option<String> {
    let have:std::collections::BTreeSet<i32>=series.iter().filter(|x|x.1.is_finite()).map(|x|month(x.0)).collect();
    let (Some(&first),Some(&last))=(have.first(),have.last()) else {return Some(format!("Required monthly series {name} has no data."));};
    if month(from)<first {return Some(format!("Required monthly series {name} begins on {}-01. The selected period includes earlier months with no data; choose a fully covered period.",month_text(first)));}
    if let Some(m)=(month(from)..=month(to).min(last)).find(|m|!have.contains(m)) {return Some(format!("Required monthly series {name} has no value for {}; no value is estimated.",month_text(m)));}
    (month(to)>last+1).then(||format!("Required monthly series {name} ends in {}. The selected period runs more than one month past it; choose a fully covered period.",month_text(last)))
}
/// The last date a run may reach on the monthly series: the end of the month after its last value.
fn monthly_end(series:&BTreeMap<String,f64>)->Option<String> {series.iter().rev().find(|x|x.1.is_finite()).map(|x|format!("{}-31",month_text(month(x.0)+1)))}
/// Series a rule reads (shared by check and auto_end). The minute path reads no derived series.
fn required_series(def:&StrategyDef,p:&Params,minute_path:bool)->Vec<&'static str> {
    let mut required=if minute_path {vec![]} else {def.needs_series.to_vec()};
    if def.id=="oneils_short_50dma"&&p.get("ftd").is_none_or(|v|*v<0.5) {required.retain(|n|*n!=books::oneils::FTD);} // row 956: read only with the option
    if def.id=="oneils_short_50dma"&&p.get("bear").is_none_or(|v|*v<0.5) {required.retain(|n|*n!=books::oneils::BEAR);} // row 1529
    if def.id=="kmtldpp_sevenweek"&&p.get("tight").is_none_or(|v|*v<0.5) {required.retain(|n|*n!=books::kmtld::SPYC);} // row 1503
    if matches!(def.id,"kmtldpp_base_breakout"|"kmtldpp_50day_pullback")&&p.get("ftd").is_none_or(|v|*v<0.5) {required.retain(|n|*n!=books::kmtld::MDM_STATE);} // row 1496: read only with the option
    if def.id=="kmitc_buyable_gap_up"&&p.get("market").is_none_or(|v|*v<0.5) {required.retain(|n|*n!=books::kmtld::MDM_STATE);} // row 1528
    if def.id=="mkswt_cup"&&p.get("market").is_none_or(|v|*v<0.5) {required.retain(|n|*n!="SPX_CLOSE");} // R4 #1235 row 4960
    if def.id=="mpts_ma10m_long"&&p.get("both").is_none_or(|v|*v<0.5) {required.retain(|n|*n!="DJ_INDUSTRIAL");} // row 1232
    if def.id=="ndbrm_nasdaq_ad" {let drop=if p.get("nyse").is_some_and(|v|*v>=0.5) {"NASDAQ_"} else {"NYSE_"}; required.retain(|n|!n.starts_with(drop));} // row 1270
    if def.id=="mpts_sp_cp_yield" {let drop=if p.get("disc").is_some_and(|v|*v>=0.5) {"BOU_CP3M"} else {"BOU_DISCOUNT"}; required.retain(|n|*n!=drop);} // row 1249
    if def.id=="jsdow_capitulation" { // R4 #1267: each option trigger reads its own series
        match p.get("trigger").map_or(0,|v|v.round() as u8) {
            0=>{}
            t=>{required.retain(|n|*n!="NYSE_COMP"&&(t==1||*n!="DJ_INDUSTRIAL"));
                required.extend(match t {2=>&["VIX.Close"][..],3=>&["TRIN"],4=>&["NYSE_NEW_LOWS","NYSE_ADV_DEC.Advances","NYSE_ADV_DEC.Declines","NYSE_ADV_DEC.Unchanged"],_=>&[]});}
        }
    }
    crate::second::param_series(def.id,p,&mut required); // EP4 (K51): the XMKT column a parameter picks
    if crate::books::fixmix::has(def.id) {let held=crate::books::fixmix::funds(def.id,p);required.retain(|n|n.strip_prefix("ETF_").is_none_or(|t|held.iter().any(|h|t.split('.').next()==Some(h))));} // K4: only the funds of the chosen mix set the dates
    if def.id==books::ddiv::MIXES||def.id==books::bkmei_mix::ID {let held=if def.id==books::bkmei_mix::ID {books::bkmei_mix::funds(p)} else {books::ddiv::funds(p)};required.retain(|n|n.strip_prefix("ETF_").is_none_or(|t|held.iter().any(|h|t.split('.').next()==Some(h))));} // K5: the same for the chosen table
    if p.get("src").is_some_and(|v| v.round()==1.0) && (def.id.starts_with("otvt_cvr1") || def.id.starts_with("ptjmt_cvr")) {
        required.extend(["VXO_OHLC.Open","VXO_OHLC.High","VXO_OHLC.Low","VXO_OHLC.Close"]);
    }
    if (def.id=="arebta_d_br" || matches!(def.id,"arebta_d_djta"|"arebta_d_hlr10"|"arebta_d_hlr30"|"arebta_d_pt10y")) && p.get("ref").map_or(true,|v| v.round()!=1.0) {required.push("FOLLOWER_CLOSE");} // lane K78 (R4 #288 (2)): the SPX close as the S&P 500
    if def.id=="gadm_appb_abs" && p.get("asset").map_or(true, |v| v.round()!=1.) {required.retain(|n|*n!="ADJ_EFA");} // K6: only the EFA setting reads it
    if def.id=="fidmm_ema04" && p.get("cash").is_some_and(|v| *v<0.5) {required.retain(|n|*n!="DTB3");} // K2: cash=0 (no T-bill leg) needs no US rate, so the Indian indices can run it
    if def.id=="fgsmc_vix" && p.get("src").is_some_and(|v| v.round()==1.0) {required.retain(|n|*n!="VXO_OHLC.Close");required.push("VIX.Close");} // lane K75: today's VIX option
    if def.id=="mwusmg_best_alpha" {required.clear();} // R4 #1305: each fund joins and leaves on its own dates, so no fund file bounds the run
    if def.id=="rgc_fund_djia" {required.retain(|n|*n!="DGS30");} // K4: the yield-low buy is skipped where DGS30 has no value (card text), so its gaps do not move the start
    if def.id==crate::books::gibson::ID && p.get("ten_year").is_some_and(|v| *v>=0.5) {required.retain(|n|*n!="BOU_TB3M");required.push("DGS10");} // the option reads the 10-year yield instead of the bill
    required
}
/// Lane CV6 (R4 #340 / #365): on Indian instruments `fgsmc_vix` reads the India VIX close (VIX.Close) where the book's VXO close is not held; it never reads the open.
fn india_vxo_close(def:&StrategyDef,ctx:&Ctx,mut required:Vec<&'static str>)->Vec<&'static str> {
    if def.id=="kpdr_discount" { // R4 #921 point 9: one rate series per market
        let other=if crate::books::tselhs::india(ctx) {crate::books::kpdr::US_SERIES} else {crate::books::kpdr::SERIES};
        required.retain(|n|*n!=other);
    }
    if def.id=="fgsmc_vix" && crate::books::tselhs::india(ctx) {for n in required.iter_mut() {if *n=="VXO_OHLC.Close" {*n="VIX.Close";}}}
    required
}
/// Lane IN2 (R4 #340): the futures daily-volume series of an India index context, for the ids that opt in (connors::FUT_VOL_IDS).
fn fut_vol_of<'a>(ctx:&'a Ctx,def:&StrategyDef)->Option<&'a [f64]> {
    if !crate::connors::FUT_VOL_IDS.contains(&def.id) || !ctx.r.first().is_some_and(|r|r.ticker.starts_with("NIFTY")) {return None;}
    ctx.extra.get(crate::connors::FUT_VOL).map(|v|v.as_slice())
}
fn minute_path(ctx:&Ctx,def:&StrategyDef,p:&Params)->bool {crate::instrument_policy::intraday_p1(def) && p.get("path").map_or(true,|v| *v>=0.5)
    && !(crate::books::tcdt::same_day_orb(def.id) && crate::futures::ctx_market(ctx).is_some())} // R4 #921: daily bars decide a one-sided ORB

/// R4 #989: cards that decide on the FUT1 minutes in their own code (the #416 wrapper cards are fut1::applies).
const FUT_READERS:&[&str]=&[
    "aanto_trend_one", "tfcyu_gapfill", "tfcyu_stoch", "tfcyu_cross", "tfcyu_panic", "tfcyu_squeeze20", "tfcyu_tighten", "acbff_fut_2hl_2", "acbff_fut_2hl_3", "acbff_fut_5c1_perp", "acbff_fut_5c_perp",
    "acbff_fut_rx_filter", "adtfl_orb5", "adtfl_reversal5", "adtfl_vwap5", "adtfl_red_green5", "aktorb_orb5", "atm03_fut_or_rev", "atm04_fut_vomund",
    "atm10_fut_one_pct", "bbttw_fast_dance", "bellafiore_gman_pullback", "bk51362_m15", "bk51362_m30",
    "bytob_ten_oclock_bulls", "dmpub_epfft1", "dmpub_epfft5", "dmpub_fm4", "dmpub_poly4",
    "dturbo_ft", "jbudt_volspike", "kho5_sd_scalp", "ncfta_rsi_cross", "ndt1_neural_dt1",
    "ndt60_neural_dt60", "pvbs_cam_h4", "sdrbk_rbreaker", "sedt_open_trend_run", "sprfs_fut_hvr_nr4",
    "sprfs_fut_hvr_nr4ib", "sprfs_fut_nr4ib", "tdscal_scalper", "tmem_bounce", "tmem_escalator",
    "tmem_modesc", "tmem_opening", "tmem_wider", "ymgap_fade",
    "kftsm_early_patterns", "kftsm_orb_day", "ggcharts_stoch5"];
/// R4 #989 (7): (first day, last day, " futures" or "") of the 1-minute series a run of `def` reads here; check, auto_start and auto_end all use it.
fn minute_window<'a>(ctx:&Ctx<'a>,def:&StrategyDef,p:&Params)->Option<(&'a str,&'a str,&'static str)> {
    let fut=ctx.fut.filter(|_|FUT_READERS.contains(&def.id) || ctx.r.first().is_some_and(|r|crate::fut1::applies(def.id,&r.ticker)));
    if let Some(f)=fut {return Some((f.first(),f.last()," futures"));}
    let m=ctx.minutes?;
    // R4 #995: a WINDOW_ONLY card trades only the held minutes, so its yearly figures cover only those
    if crate::intraday_ep6::WINDOW_ONLY.contains(&def.id) && crate::intraday_ep6::on(def.id,p) {
        let (a,b)=crate::intraday_ep6::held(ctx.r,m.first(),m.last());
        return (a<b).then(||(ctx.r[a].date.as_str(),ctx.r[b-1].date.as_str(),""));
    }
    if def.id=="rlhhd_3pb" && crate::books::rlhhd::intraday(p) { // R4 #1258: the daily-filter option trades only the held minutes
        let (a,b)=crate::intraday_ep6::held(ctx.r,m.first(),m.last());
        return (a<b).then(||(ctx.r[a].date.as_str(),ctx.r[b-1].date.as_str(),""));
    }
    minute_path(ctx,def,p).then(||(m.first(),m.last(),""))
}

/// The END_SERIES entry of `def`, or the series the chosen setting makes the rule read instead.
fn end_series(ctx:&Ctx,def:&StrategyDef,p:&Params)->Vec<String> {
    let set=|k:&str|p.get(k).copied().unwrap_or(0.);
    let vol=|field:&str|vec![format!("{}.{field}",if set("src")>=0.5 {"VXO_OHLC"} else {"VIX"})];
    let pair=|a:&str,b:&str|vec![format!("PAIR.{a}.Close"),format!("PAIR.{b}.Close")];
    let kfat=|a:&str,b:&str|vec![books::kfatsp::key(a,"Close"),books::kfatsp::key(b,"Close")];
    match def.id {
        "phbt_vix_bb"|"phbt_vix_bb_macd"=>vol("Close"),
        "phbt_vix45_weekly"=>vol(if set("basis")>=0.5 {"Close"} else {"High"}),
        "aqfin_voting_pair"=>{let l=books::aqfin::PAIRS;let (a,b,_)=l[set("pair").round().clamp(0.,(l.len()-1) as f64) as usize];pair(a,b)}
        "kfat_stoch_pairs"=>{let (a,_,b,_)=books::kfatsp::PAIRS[books::kfatsp::pair_index(p)];kfat(a,b)}
        "kfat_ratio_trend"=>kfat("DELL-201310","HPQ"),
        "kfat_stress_cross"=>{let (a,b,_)=books::kfatsp::CROSS[books::kfatsp::cross_index(p)];kfat(a,b)}
        "kfat_stress_pairs"=>{let (a,b)=books::kfatsp::future_pair(books::kfatsp::future_index(p));kfat(a.0,b.0)}
        "vvqmm_pairs"=>books::vanvliet::PAIRS.iter().find(|t|ctx.r.first().is_some_and(|r|r.ticker==t.0)).map_or(vec![],|(_,_,l)|{let (a,b)=l[set("pair").round().clamp(0.,(l.len()-1) as f64) as usize];pair(a,b)}),
        _=>END_SERIES.iter().filter(|e|e.0==def.id).flat_map(|e|e.1).map(|n|n.to_string()).collect(),
    }
}
/// R4 #787: series a rule reads on its own (not in needs_series); the run ends at the earliest last real value of them.
const END_SERIES:&[(&str,&[&str])]=&[
    ("stad9_djnikkei",&["DJ_INDUSTRIAL"]),
    ("revdk_dow_pairs",&["DOWP.CVX","DOWP.DIS","DOWP.GT","DOWP.HPQ","DOWP.IBM","DOWP.MO","DOWP.RTX","DOWP.XOM"]),
    ("ecqt_gld_gdx_pair",&["GDX.Close"]),
    ("corlsh_gmf_pair",&["PAIR.GM.Close","PAIR.F.Close"]),
    ("pliuqt_zscore_pair",&["PAIR.GOOG.Close","PAIR.MSFT.Close"]),
    ("hmdma_pep_ko",&["PAIR.PEP.Close","PAIR.KO.Close"]),
    ("palpo_pairs_zscore",&["PAIR.PEP.Close","PAIR.KO.Close"]),
    ("polesa_cal_amr",&["POLE.CAL.Close","POLE.AMR.Close"]),
    ("revdk_rdsc_pair",&["RDSH.RD","RDSH.SC"]),
    ("stkch_gap_fgu_long",&["OPEN60_HIGH"]),
    ("stkch_gap_fgd_short",&["OPEN60_LOW"]),
    ("stkch_gap_fgu_short",&["OPEN60_LOW"]),
    ("ss_smart_money_index",&["OPEN60_CLOSE","LAST60_OPEN"]),
];
/// Auto-end (user request 2026-10-24, mirrors auto_start): when a required input (1-minute bars, option prices, a needed
/// series, the VIX, real India VIX opens) ends before the requested end, the run ends on the last date that input
/// covers, with a plain note. An end inside coverage is untouched; gaps inside the run are left to check / auto_start.
/// Nothing is filled or estimated and the strategy calculation is untouched.
pub fn auto_end(ctx:&Ctx,def:&StrategyDef,from:usize,to:usize,p:&Params)->(usize,Option<String>) {
    if to>=ctx.r.len() || from>=to {return (to,None);}
    let ticker=ctx.r[0].ticker.as_str();
    let upto=|last:&str| ctx.r[..=to].partition_point(|r|r.date.as_str()<=last).checked_sub(1);
    let mut ends:Vec<(Option<usize>,String)>=vec![];
    // first, so its wording wins over the plain VIX.Open series end on the same day
    if let (end,Some(_))=vix_open_end(ctx,def,to) {ends.push((Some(end),"real India VIX opens (from 1-minute India VIX)".into()));}
    let minutes=minute_path(ctx,def,p);
    if let Some((_,last,kind))=minute_window(ctx,def,p) {ends.push((upto(last),format!("1-minute{kind} bars for {ticker}")));}
    if let Some((_,last))=crate::options::coverage(def.id,ctx).filter(|_|crate::instrument_policy::options_p2(def)) {ends.push((upto(&last),format!("option prices for {ticker}")));}
    // R4 #781 round 2: the super model scores Value Line but does not require it (that would move the start to 1961); the run still ends with the series.
    for name in india_vxo_close(def,ctx,required_series(def,p,minutes)).into_iter().filter(|n|!event_column(n)).chain((def.id=="mzwws_super_model").then_some("VALUE_LINE_GEOM")) {
        if MONTHLY.contains(&(def.id,name)) {
            if let Some(last)=books::full_series(name).and_then(monthly_end) {ends.push((upto(&last),format!("{name} data (one month after its last value)")));}
        } else if let Some(v)=ctx.series(name) {ends.push(((0..=to.min(v.len().saturating_sub(1))).rev().find(|&i|v[i].is_finite()),format!("{name} data")));}
    }
    // R4 #1245: the release column stays finite for one release gap after the last report; this card ends on the report itself
    if def.id=="kltmv_report_straddle" {if let Some(v)=ctx.series("EMPSIT") {ends.push(((1..v.len()).rev().find(|&i|v[i].is_finite()&&v[i]!=v[i-1]),"employment report dates (EMPSIT)".into()));}}
    for name in &end_series(ctx,def,p) {
        if let Some(v)=ctx.series(name) {ends.push(((0..=to.min(v.len().saturating_sub(1))).rev().find(|&i|v[i].is_finite()),format!("{name} data")));}
    }
    if let Some(v)=fut_vol_of(ctx,def) {ends.push(((0..=to.min(v.len().saturating_sub(1))).rev().find(|&i|v[i].is_finite()),format!("futures volume figures for {ticker}")));}
    else if def.needs_volume && !crate::books::minervini::volume_gate_exempt(def.id,ctx.native_market.is_some()) {ends.push(((0..=to).rev().find(|&i|ctx.r[i].volume.is_some_and(|v|v.is_finite()&&v>0.)),format!("daily volume figures for {ticker}")));}
    // same condition as the ccl08 Liquidity Filter check in `check` (instrument and benchmark close x volume)
    if def.book==books::ccl08::BOOK && books::ccl08::reviewed_daily(def.id) && books::ccl08::params(def.id).is_some_and(|ps|ps.iter().any(|d|d.key=="lf")) && to<ctx.lf.len() {
        ends.push(((0..=to).rev().find(|&i|ctx.lf[i].is_finite()),format!("the Liquidity Filter inputs (close x volume of {ticker} and its benchmark)")));
    }
    if def.needs_vix && ctx.vix.first.is_some() {ends.push(((0..=to).rev().find(|&i|ctx.vix.has_bar(i)),"volatility-index (VIX) data".into()));}
    if let Some((_,last,why))=books::mhstp::window(def.id) {ends.push((upto(&last),if books::mhstp::OPEN_WINDOW.iter().any(|o|o.0==def.id) || books::mhstp::OPEN_WINDOW_OTHER.iter().any(|o|o.0==def.id) {format!("the published window ({why})")} else {"the published window (Harris book test window, R4 #294 (1))".into()}));} // lane F3; lane PF (R4 #328)
    if let Some(k)=crate::futures::first_nonpositive(def.id,ctx) {ends.push((k.checked_sub(1),format!("the positive unadjusted prices of {ticker} (on {} the unadjusted price is <= 0 and a % return has no base, R4 #316)",ctx.r[k].date)));} // lane X4
    if let Some((_,last))=crate::futures::window(def.id,ticker) {ends.push((upto(last),format!("the published window ({})",crate::futures::window_why(def.id,ticker))));} // lane F1C; lane PF (R4 #334)
    // lane K56 (EP5): a basket ranking rule ends where its basket's stock price files end
    if let Some(end)=books::rotation::basket_end(def.id,ctx,p) {ends.push((Some(end),format!("the {} basket's stock prices",books::rotation::basket_for(def.id,&ctx.r[0].ticker,p).unwrap_or("stock"))));}
    if let Some(end)=books::rotation::futures_end(def.id,ctx) {ends.push((Some(end),"the futures prices".into()));}
    let Some((end,what))=ends.into_iter().filter_map(|(e,w)|Some((e?,w))).filter(|(e,_)|*e<to).min_by_key(|(e,_)|*e) else {return (to,None)};
    if end<=from {return (to,None);} // nothing covered after the start: check refuses with the full message
    (end,Some(format!("Ended {}: {what} end then. The requested end {} is later; no prices are filled or estimated.",ctx.r[end].date,ctx.r[to].date)))
}

/// Longest gap-free span (user request 2026-10-26): the days in from..=to on which a series the rule reads (event
/// columns excluded) has no value, with the first such series name. A series missing everywhere is not a gap (check
/// refuses it with its own message). Used by main.rs admit() when auto_start alone cannot find a usable window.
pub fn series_gaps(ctx:&Ctx,def:&StrategyDef,from:usize,to:usize,p:&Params)->(Vec<usize>,Option<&'static str>) {
    let mut gaps=std::collections::BTreeSet::new();let mut first=None;
    for name in india_vxo_close(def,ctx,required_series(def,p,minute_path(ctx,def,p))).into_iter().filter(|n|!event_column(n)&&!MONTHLY.contains(&(def.id,*n))) {
        let Some(v)=ctx.series(name) else {continue};
        let before=gaps.len();
        gaps.extend((from..=to).filter(|&i|!v.get(i).is_some_and(|x|x.is_finite())));
        if gaps.len()>before && first.is_none() {first=Some(name);}
    }
    (gaps.into_iter().collect(),first)
}

/// A fill/stop column is intentionally empty when that event did not happen.
/// Its raw opening-range fields are still checked on every bar below.
fn event_column(name: &str) -> bool {
    ["LONG_FILLS", "SHORT_FILLS", "LONG_STOPS", "SHORT_STOPS", "VIXFILL_", "VIXUP_", "VIXDN_"].iter().any(|prefix| name.starts_with(prefix))
}

/// Auto-start (user request 2026-10-23): a run refused only because the data a rule needs begins later in the
/// window (VIX, volume, real opens, warm-up, stock coverage) or has its last gap later, starts at the first index
/// from which every check passes, with a plain note. `refuse(f)` is the full admission check for a run starting at
/// `f` and ending at `to`. Each start-dependent check only gets easier as the start moves later (later data start,
/// longer warm-up, fewer gaps left in the window), so the first passing start is found by bisection.
/// Refused unchanged: non-data refusals, no passing start, or a passing start that leaves too short a window.
/// Prices are never filled; the strategy calculation is untouched (indicators still read the earlier bars).
pub fn auto_start(ctx:&Ctx,from:usize,to:usize,requested:&str,refuse:impl Fn(usize)->Option<Issue>)->Result<(usize,Option<String>),Issue> {
    let Some(first)=refuse(from) else {return Ok((from,None))};
    if first.status!="needs_data" || to<=from {return Err(first);}
    // most rules need at least two bars; reviewed single-session rules may run on the last bar alone
    let Some(mut ok)=[to,to-1].into_iter().find(|&f|f>from && refuse(f).is_none()) else {
        // R1 audit (labels only): a "data begins on ..." / "volume missing" refusal at the requested start can hide a refusal that
        // holds from every start (fixed S&P points, a pair rule, dollar amounts ...). Name the reason that still refuses at the
        // latest start. The run is refused either way; only the text changes.
        let begins=first.note.contains(" begin on ") || first.note.contains("volume data is missing");
        return Err(if begins {refuse(to-1).filter(|i|i.note!=first.note).unwrap_or(first)} else {first});
    };
    let mut bad=from;
    while ok-bad>1 {let mid=(bad+ok)/2; if refuse(mid).is_some() {bad=mid} else {ok=mid}}
    // ponytail: fixed "usable window" floor (a year, or half a shorter request); make it a parameter if users ask
    let (want,got)=(to-from+1,to-ok+1);
    if got<250.min(want/2) {
        return Err(Issue{status:first.status,note:format!("{} Starting on the first fully covered date, {}, would leave only {got} trading day(s) in the selected period.",first.note,ctx.r[ok].date)});
    }
    let why=refuse(bad).map_or(first.note,|i|i.note);
    let reason=why.split(". ").next().unwrap_or(&why).trim_end_matches('.');
    Ok((ok,Some(format!("Started {}: {reason}. The requested start {requested} is earlier; no prices are filled or estimated.",ctx.r[ok].date))))
}

#[cfg(test)]
mod adr191_gap_tests {
    use super::*;
    #[test]
    fn a_fixed_mix_requires_only_the_funds_it_holds() {
        let id=crate::books::fixmix::MODEL_MIX;
        let def=books::fixmix::catalogue().into_iter().find(|d|d.id==id).unwrap();
        let need=required_series(&def,&Params::new(),false);
        assert!(!need.iter().any(|n|n.starts_with("ETF_IJR")));
        for n in ["ETF_IJH.Close","ETF_IWC.Close","ETF_BIL.Close"] {assert!(need.contains(&n),"{n}");}
    }
    #[test]
    fn a_missing_breadth_day_does_not_block_adr191_but_still_blocks_adline() {
        let rows:Vec<crate::Row>=(0..100).map(|i|crate::Row {ticker:"DJI".into(),date:format!("2020-{:02}-{:02}",i/28+1,i%28+1),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        let mut ctx=Ctx::new(&rows,&rows,&[]);
        let mut adv=vec![2.0;100];adv[40]=f64::NAN;
        ctx.extra.insert("NYSE_ADV_DEC.Advances".into(),adv);ctx.extra.insert("NYSE_ADV_DEC.Declines".into(),vec![1.0;100]);
        let get=|id:&str|books::kdta::catalogue().into_iter().find(|d|d.id==id).unwrap();
        assert!(check(&ctx,&get("kdta_adr191"),0,99,&Params::new()).is_none());
        assert!(check(&ctx,&get("kdta_adline"),0,99,&Params::new()).unwrap().note.contains("is missing on 1 trading day"));
        // leading missing data (the series has not begun) still refuses, so auto-start reports it
        let mut lead=vec![2.0;100];for v in lead.iter_mut().take(10) {*v=f64::NAN;}lead[40]=f64::NAN;
        ctx.extra.insert("NYSE_ADV_DEC.Advances".into(),lead);ctx.extra.insert("NYSE_ADV_DEC.Declines".into(),vec![1.0;100]);
        assert!(check(&ctx,&get("kdta_adr191"),0,99,&Params::new()).unwrap().note.contains("is missing on 10 trading day"));
        assert!(check(&ctx,&get("kdta_adr191"),10,99,&Params::new()).is_none());
        // trailing missing data (after the series' last value) is NOT exempt: check() refuses and auto-end ends the run there with its note
        let mut tail=vec![2.0;100];for v in tail.iter_mut().skip(90) {*v=f64::NAN;}
        ctx.extra.insert("NYSE_ADV_DEC.Advances".into(),tail);ctx.extra.insert("NYSE_ADV_DEC.Declines".into(),vec![1.0;100]);
        // an EXPLICIT end past the series' last value must still refuse here and auto-end must say the series ended (no silent "no signals")
        assert!(check(&ctx,&get("kdta_adr191"),0,99,&Params::new()).unwrap().note.contains("is missing on 10 trading day"));
        assert!(check(&ctx,&get("kdta_adr191"),0,89,&Params::new()).is_none());
        assert!(check(&ctx,&get("kdta_adline"),0,99,&Params::new()).is_some());
        let (end,note)=auto_end(&ctx,&get("kdta_adr191"),0,99,&Params::new());
        assert_eq!(end,89);assert!(note.unwrap().starts_with(&format!("Ended {}:",ctx.r[89].date)));
    }
}


#[cfg(test)]
mod end_series_tests {
    use super::*;
    #[test]
    fn a_run_ends_with_the_shortest_series_the_rule_reads() {
        let rows:Vec<crate::Row>=(0..100).map(|i|crate::Row {ticker:"SPY".into(),date:format!("2020-{:02}-{:02}",i/28+1,i%28+1),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        let mut ctx=Ctx::new(&rows,&rows,&[]);
        let upto=|n:usize|{let mut v=vec![1.0;100];v[n+1..].fill(f64::NAN);v};
        for (name,last) in [("PAIR.PEP.Close",60),("PAIR.KO.Close",40),("VIX.Close",50),("OPEN60_HIGH",30)] {ctx.extra.insert(name.into(),upto(last));}
        for (def,end) in [(books::palomar::catalogue(),"palpo_pairs_zscore",40),(books::phbt::catalogue(),"phbt_vix_bb",50),(books::stkch::catalogue(),"stkch_gap_fgu_long",30)].map(|(c,id,end)|(c.into_iter().find(|d|d.id==id).unwrap(),end)) {
            assert_eq!(auto_end(&ctx,&def,0,99,&Params::new()).0,end,"{}",def.id);
        }
        // a setting that switches the series switches the cap
        for (name,last) in [("VXO_OHLC.Close",20),("VXO_OHLC.High",25),("PAIR.GEF.Close",70),("PAIR.GEF.B.Close",70),("PAIR.UAA.Close",45),("PAIR.UA.Close",46),("PAIR.XOM.Close",35),("PAIR.CVX.Close",36)] {ctx.extra.insert(name.into(),upto(last));}
        let cases=[(books::phbt::catalogue(),"phbt_vix_bb","src",1.0,20),(books::phbt::catalogue(),"phbt_vix45_weekly","src",1.0,25),(books::phbt::catalogue(),"phbt_vix45_weekly","basis",1.0,50),
            (books::aqfin::catalogue(),"aqfin_voting_pair","pair",0.0,70),(books::aqfin::catalogue(),"aqfin_voting_pair","pair",3.0,45),(books::vanvliet::catalogue(),"vvqmm_pairs","pair",0.0,40),(books::vanvliet::catalogue(),"vvqmm_pairs","pair",1.0,35)];
        for (c,id,k,v,end) in cases {
            let def=c.into_iter().find(|d|d.id==id).unwrap();
            assert_eq!(auto_end(&ctx,&def,0,99,&Params::from([(k.to_string(),v)])).0,end,"{id} {k}={v}");
        }
    }
}
#[cfg(test)]
mod super_model_end_tests {
    use super::*;
    #[test]
    fn the_super_model_ends_with_value_line() {
        let rows:Vec<crate::Row>=(0..100).map(|i|crate::Row {ticker:"SPX".into(),date:format!("2020-{:02}-{:02}",i/28+1,i%28+1),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        let mut ctx=Ctx::new(&rows,&rows,&[]);
        let mut vl=vec![1.0;100];vl[41..].fill(f64::NAN);
        ctx.extra.insert("VALUE_LINE_GEOM".into(),vl);
        let get=|id:&str|books::mzwws::catalogue().into_iter().find(|d|d.id==id).unwrap();
        assert_eq!(auto_end(&ctx,&get("mzwws_super_model"),0,99,&Params::new()).0,40);
        assert_eq!(auto_end(&ctx,&get("mzwws_monetary_model"),0,99,&Params::new()).0,99);
    }
}
#[cfg(test)]
mod gap_fixed_window_tests {
    use super::*;
    /// Q9: every declared id passes `check` with ONE interior gap in each series it reads, and still refuses a leading gap.
    #[test]
    fn declared_fixed_window_cards_pass_an_interior_gap_and_refuse_a_leading_one() {
        let rows:Vec<crate::Row>=(0..300).map(|i|crate::Row {ticker:"DJI".into(),date:format!("2020-{:02}-{:02}",i/28+1,i%28+1),open:100.,high:101.,low:99.,close:100.,volume:Some(1e6)}).collect();
        let defs=crate::connors::catalogue();
        for id in GAP_FIXED_WINDOW {
            let def=defs.iter().find(|d|d.id==*id).unwrap_or_else(|| panic!("{id} not in the catalogue"));
            // a rotation card is checked in its only published context, SPY; stad5_im2 / mzwws_prime_rate (Q575) and nfgu_r2_metals (Q572) on their own instruments, futures with unadjusted bars
            let used:Vec<crate::Row>=rows.iter().map(|r| {let mut r=r.clone(); if books::rotation::is_rotation(def.id) || matches!(*id,"ss_arms_index_5ma"|"pring120_rule"|"weir_ten_year_10pct") {r.ticker="SPY".into();} if *id=="kbttm_rotation" {r.ticker=crate::futures::COMP_TICKER.into();} if *id=="ss_arms_index_5ma_nse" {r.ticker="NIFTY 50".into();} if *id=="mpts_crb_gold" {r.ticker=crate::futures::CRB_TICKER.into();} if *id=="ndbrm_nasdaq_ad" {r.ticker=crate::futures::COMP_TICKER.into();} if matches!(*id,"stad5_im2"|"lwpro_bond_opens"|"jctra_intermarket_ma"|"jctra_intermarket_three") {r.ticker="S&P 500 (Norgate &SP)".into();} if *id=="wmny_bond_band" || *id=="mzwws_prime_rate" || *id=="mbhfe_crb_roc" || *id=="fidmm_ema04" || *id=="sgfun_prime_dow" {r.ticker="SPX".into();} if *id=="nfgu_r2_metals" {r.ticker="Silver (Norgate &SI)".into();} if *id=="mbhfe_bond_bill_utility" {r.ticker="US T-Bond (Norgate &ZB)".into();} r}).collect();
            let mut ctx=Ctx::new(&used,&used,&[]);
            if matches!(*id,"stad5_im2"|"lwpro_bond_opens"|"jctra_intermarket_ma"|"jctra_intermarket_three"|"nfgu_r2_metals"|"mbhfe_bond_bill_utility") {for (n,v) in [("RAW.Open",100.),("RAW.High",101.),("RAW.Low",99.),("RAW.Close",100.)] {ctx.extra.insert(n.to_string(),vec![v;300]);}}
            for n in required_series(def,&Params::new(),false) {
                let mut v=vec![1.5;300];v[150]=f64::NAN;ctx.extra.insert(n.to_string(),v);
            }
            let r=check(&ctx,def,0,299,&Params::new());
            assert!(r.as_ref().map_or(true,|i|!i.note.contains("is missing on")),"{id}: {:?}",r.map(|i|i.note));
            if def.id==crate::books::javivol::ID {continue;} // no option chain in this context; its DTB3 gap handling is tested in books::javivol::tests
            for n in required_series(def,&Params::new(),false) {
                let mut v=vec![1.5;300];for k in 0..5 {v[k]=f64::NAN;}ctx.extra.insert(n.to_string(),v);
            }
            if !required_series(def,&Params::new(),false).is_empty() {
                assert!(check(&ctx,def,0,299,&Params::new()).is_some_and(|i|i.note.contains("is missing on 5 trading day")),"{id} leading gap: {:?}",check(&ctx,def,0,299,&Params::new()).map(|i|i.note));
            }
            for n in required_series(def,&Params::new(),false) {
                let mut v=vec![1.5;300];for k in 290..300 {v[k]=f64::NAN;}ctx.extra.insert(n.to_string(),v);
            }
            if !required_series(def,&Params::new(),false).is_empty() {
                assert!(check(&ctx,def,0,299,&Params::new()).is_some_and(|i|i.note.contains("is missing on 10 trading day")),"{id} trailing gap inside the window refuses");
                // later refusals accepted: stad5_im2 is outside its published window on these 2020 dates; lwpro_bond_opens runs only on &SP and rgt_cbo_dollar only on &6J; the franc (Data2) of nfgu_r2_metals is not loaded in unit tests; jctra's &SP window ends 1995
                assert!(check(&ctx,def,0,289,&Params::new()).map_or(true,|i|(matches!(*id,"mrina_im_groups"|"stad5_im2"|"lwpro_bond_opens"|"rgt_cbo_dollar"|"rgc_tb_xau_div"|"rgc_tb_uty_div"|"rgc_cl_xoi_div"|"rgc_gc_xau_dm"|"rgc_ga1909"|"jctra_intermarket_ma"|"jctra_intermarket_three") && !i.note.contains("is missing on")) || i.note.contains("as a second data series")),"{id} window ending at the last value runs");
            }
        }
    }
}

#[cfg(test)]
mod short_course_readiness_tests {
    use super::*;
    #[test]
    fn momentum_uses_actual_preceding_states_and_does_not_reseed_bad_history() {
        let mut rows:Vec<crate::Row>=(0..100).map(|i|crate::Row {ticker:"RELIANCE".into(),date:format!("2020-{:02}-{:02}",i/28+1,i%28+1),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        for &id in books::kfsc::MOMENTUM_STOCK_IDS {
            let def=books::kfsc::catalogue().into_iter().find(|d|d.id==id).unwrap();let ctx=Ctx::new(&rows,&rows,&[]);let required=if id=="kfsc_macd" {1} else {12};
            assert_eq!(check(&ctx,&def,required-1,99,&Params::new()).unwrap().status,"needs_data");assert!(check(&ctx,&def,required,99,&Params::new()).is_none());
            assert_eq!(check(&ctx,&def,20,99,&Params::from([("kind".into(),0.)])).unwrap().status,"not_testable");
        }
        rows[0].close=f64::NAN;let ctx=Ctx::new(&rows,&rows,&[]);let def=books::kfsc::catalogue().into_iter().find(|d|d.id=="kfsc_macd").unwrap();
        assert!(check(&ctx,&def,20,99,&Params::new()).unwrap().note.contains("invalid closing prices"));
    }
    #[test]
    fn short_course_requires_real_warmup_and_exact_source_parameters() {
        let mut rows:Vec<crate::Row>=(0..100).map(|i|crate::Row {ticker:"RELIANCE".into(),date:format!("2020-{:02}-{:02}",i/28+1,i%28+1),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        for &id in books::kfsc::REVIEWED_STOCK_IDS {
            let def=books::kfsc::catalogue().into_iter().find(|d|d.id==id).unwrap();let ctx=Ctx::new(&rows,&rows,&[]);
            let warmup=if id=="kfsc_two_ma" {80} else {19};
            assert_eq!(check(&ctx,&def,warmup-1,99,&Params::new()).unwrap().status,"needs_data");
            assert!(check(&ctx,&def,warmup,99,&Params::new()).is_none());
            assert_eq!(check(&ctx,&def,80,99,&Params::from([("source_convention".into(),1.)])).unwrap().status,"not_testable");
        }
        rows[2].close=f64::NAN;let ctx=Ctx::new(&rows,&rows,&[]);
        let def=books::kfsc::catalogue().into_iter().find(|d|d.id=="kfsc_two_ma").unwrap();
        assert!(check(&ctx,&def,80,99,&Params::new()).unwrap().note.contains("warmup contains invalid"));
    }
}

#[cfg(test)]
mod chaikin_candidate_readiness_tests {
    use super::*;
    fn rows(ticker: &str) -> Vec<crate::Row> {
        (0..30).map(|i| crate::Row { ticker:ticker.into(), date:format!("2020-{:02}-{:02}", i/25+1, i%25+1), open:100., high:101., low:99., close:100., volume:None }).collect()
    }
    #[test]
    fn only_reviewed_symbols_with_valid_prefix_and_warmup_are_accepted() {
        let d=books::nkms2::catalogue().into_iter().find(|d|d.id==books::nkms2::CHAIKIN_ID).unwrap();
        for ticker in ["SPY", "NIFTY 50"] {
            let r=rows(ticker); let x=Ctx::new(&r,&r,&[]);
            assert_eq!(check(&x,&d,19,29,&Params::new()).unwrap().status,"needs_data");
            assert!(check(&x,&d,20,29,&Params::new()).is_none());
        }
        let r=rows("SPX");let x=Ctx::new(&r,&r,&[]);
        assert_eq!(check(&x,&d,20,29,&Params::new()).unwrap().status,"not_testable");
        let r=rows("SPY");let x=Ctx::new(&r,&r,&[]);
        assert_eq!(check(&x,&d,20,29,&Params::from([("reverse".into(),0.)])).unwrap().status,"not_testable");
        let mut r=rows("SPY");r[5].date=r[4].date.clone();let x=Ctx::new(&r,&r,&[]);
        assert_eq!(check(&x,&d,20,29,&Params::new()).unwrap().status,"needs_data");
        let mut r=rows("SPY");r[2].high=f64::NAN;let x=Ctx::new(&r,&r,&[]);
        assert_eq!(check(&x,&d,20,29,&Params::new()).unwrap().status,"needs_data");
        let mut r=rows("SPY");for v in &mut r {v.high=100.;v.low=100.;}let x=Ctx::new(&r,&r,&[]);
        assert_eq!(check(&x,&d,20,29,&Params::new()).unwrap().status,"needs_data");
    }
}

/// A price row no result may be computed on.
pub fn bad_bar(r: &crate::Row) -> bool { ![r.open,r.high,r.low,r.close].iter().all(|n| n.is_finite() && *n > 0.0) || r.low > r.high || r.open < r.low || r.open > r.high || r.close < r.low || r.close > r.high }

pub fn check(ctx: &Ctx, def: &StrategyDef, from: usize, to: usize, p: &Params) -> Option<Issue> {
    if let Some(why) = crate::books::basket_only(def.id) { return issue("not_testable", why); }
    check_basket(ctx, def, from, to, p)
}
/// Every check of `check` except "basket only": the ranked basket admits its members through this.
pub fn check_basket(ctx: &Ctx, def: &StrategyDef, from: usize, to: usize, p: &Params) -> Option<Issue> {
    // R4 #814 (4): say why before the missing-series message (NYSE_COMP is not loaded for Indian data).
    if crate::nse_holidays::is_india(ctx) { if let Some(issue)=crate::instrument_policy::us_signal_only(def,ctx.r.first().map_or("this instrument",|r|r.ticker.as_str()),false){return Some(issue);} }
    if matches!(def.id,"lbdt_swing_stoch") && ctx.r.first().map_or(true,|r|r.ticker!="SPY") { // lane K2: SPY 1-minute bars only
        return issue("not_testable","Le Beau and Lucas trade 30-minute S&P futures; the card is run on the 1-minute bars of SPY resampled to 30-minute bars, and every other symbol is refused.".to_string());
    }
    if def.id=="migdt_explosion" && ctx.r.first().map_or(true,|r|r.ticker!="SPY") { // lane K2: SPY 1-minute bars only
        return issue("not_testable","The Migliorino price-explosion system needs the order of the entry level and the stop inside the day, which daily bars cannot give; the card is run on the 1-minute bars of SPY only and every other symbol is refused.".to_string());
    }
    if crate::books::lsgst::live(def.id) && ctx.r.first().map_or(true,|r|r.ticker!="SPY") { // lane K2: SPY 1-minute bars only
        return issue("not_testable",format!("Not published on {}. The Master Plan entries and stops use the first 5 or 30 minutes of the day; the vault has minute bars only for SPY (R4 #476), so the card runs on SPY.",ctx.r.first().map_or("this ticker",|r|r.ticker.as_str())));
    }
    if def.id=="mnsl_open30" && ctx.r.first().map_or(true,|r|r.ticker!="SPY") { // lane K2: SPY 1-minute bars only
        return issue("not_testable","Busby's first-30-minute bar break is run on the 1-minute bars of SPY (reference bar 9:30-9:59 New York); every other symbol is refused.".to_string());
    }
    if def.id=="mbpb_balance" && ctx.r.first().map_or(true,|r|r.ticker!="SPY") { // lane K2: SPY 1-minute bars only
        return issue("not_testable","Harrison's balance-point rule is run on the 1-minute bars of SPY aggregated to 5-minute bars; every other symbol is refused.".to_string());
    }
    if def.id=="scagf_calendar" && !crate::futures::ctx_market(ctx).is_some_and(|m|books::scagf::CAL.iter().any(|r|r.0==m.sym)) { // lane K2: the book's twelve held outrights only
        return issue("not_testable","The ContiCommodity seasonal calendar is run on the Norgate continuous contracts of corn, oats, soybeans, soybean meal, wheat, live cattle, lean hogs, cocoa, coffee, cotton, orange juice and sugar; every other market is refused.".to_string());
    }
    if crate::books::tdwrb::reviewed(def.id) && !crate::futures::ctx_market(ctx).is_some_and(|m|crate::books::tdwrb::SYMS.contains(&m.sym)) { // lane K1: the study's futures markets only
        return issue("not_testable","The wide-range breakout study was made on 30 years of US daily futures; the card runs on the Norgate continuous contracts of those markets and every other symbol is refused.".to_string());
    }
    if def.id=="awsw_20pt" && ctx.r.first().map_or(true,|r|r.ticker!="SPY") { // lane K2: SPY 1-minute bars only
        return issue("not_testable","The 20-Point Rule is run on the 1-minute bars of SPY with the Norgate Dow close as the signal; every other symbol is refused.".to_string());
    }
    if def.id=="gurnf_chimp" && ctx.r.first().map_or(true,|r|r.ticker!="SPY") { // lane K2 19 Dec 2026 (R4 #501): the 1-minute bars of SPY only
        return issue("not_testable","The Chimpanzee Cross is run on the 1-minute bars of SPY (the book's market is the E-mini S&P 500); the NIFTY minutes are not opened for it, so every other symbol is refused.".to_string());
    }
    if def.id=="eichb_rsi_sar" && ctx.r.first().map_or(true,|r|r.ticker!="SPY" && !crate::fut1::applies(def.id,&r.ticker)) { // lane K2 REV-1216k: SPY 1-minute bars only
        return issue("not_testable","Eichberger's RSI stop-and-reverse is run on the 1-minute bars of SPY resampled to 10- or 20-minute bars (the book's market is the E-mini S&P 500). It also runs on NIFTY 50 on the near-month futures minutes (FUT1, tradable, #476). The NSE cash-index minutes are not a tradable series, so every other symbol is refused.".to_string());
    }
    if def.id=="tamnt_trend_alignment" && ctx.r.first().map_or(true,|r|r.ticker!="SPY" && !crate::fut1::applies(def.id,&r.ticker)) { // lane K6 R4 #1093: minutes held, no stock minutes
        return issue("not_testable","The trend-alignment trade is run on the 1-minute bars of SPY and, on NIFTY 50, on the near-month futures minutes (FUT1). The book trades stocks, for which no minute bars are held, so every other symbol is refused.".to_string());
    }
    if def.id=="nctg_nnm" && ctx.r.first().map_or(true,|r|!crate::fut1::applies(def.id,&r.ticker)) { // lane K5 R4 #1323b
        return issue("not_testable","The Natural Number Method is run only on the NIFTY 50 near-month futures 1-minute series (FUT1). The book trades US commodity futures, whose intraday bars are not held. NIFTYBANK is held: the order inside one minute cannot be known on 20% of its trades (#240). Every other symbol is refused.".to_string());
    }
    if def.id=="jjmtafm_pivot_day" && ctx.r.first().map_or(true,|r|r.ticker!="SPY" && !crate::fut1::applies(def.id,&r.ticker)) { // lane K5, R4 #1234
        return issue("not_testable","Murphy's intraday pivot rule is run on the 1-minute bars of SPY and, on NIFTY 50, on the near-month futures minutes (FUT1). No other symbol's minutes are used.".to_string());
    }
    if def.id=="ticbt_ma_sar" && ctx.r.first().map_or(true,|r|r.ticker!="SPY") { // lane K6 R4 #501
        return issue("not_testable","The Acar-Lequeux moving-average stop-and-reverse is run on the 1-minute bars of SPY resampled to N-minute bars (the book tests spot FX). It also runs on NIFTY 50 on the near-month futures minutes (FUT1, tradable, #476). The NSE cash-index minutes are not a tradable series, so every other symbol is refused.".to_string());
    }
    if let Some(note)=crate::books::ramtm::input_issue(def.id) {return issue("needs_data",note);} // lane K2: Anderson monthly input files
    if def.id=="schdt_official" { // lane K2: the Schannep Dow Theory card needs both Dow indices on the S&P 500 calendar; say so instead of "Strategy implementation unavailable"
        if ctx.r.first().map_or(true,|r|r.ticker!="SPX") {return issue("not_testable","Schannep's Dow Theory card reads the Dow Jones Industrial Average (DJI) rows beside the S&P 500; it runs on the actual S&P 500 index context (SPX) with the DJI rows loaded. Other symbols, stocks and baskets are not tested.".to_string());}
        if books::rotation::PRELOADED.get().is_none() {return issue("needs_data","The Dow rows (DJI) the card reads are not loaded for this run.".to_string());}
    }
    if def.book=="atrio" && !matches!(ctx.r.first().map(|r|r.ticker.as_str()),Some("DJI"|"SPX"|"NDX")) { // R1 audit: say why, instead of "Strategy implementation unavailable"
        return issue("needs_data",format!("The source workbook defines three self-trading markets, the Dow, the S&P 500 and the Nasdaq 100, with cross-index ratios; the card runs on DJI, SPX and NDX only. {} is outside that scope, and no ETF, stock or Indian index is substituted; no result is published.",ctx.r.first().map_or("this instrument",|r|r.ticker.as_str())));
    }
    if def.book=="apta" && matches!(def.id,"apta_nhnl"|"apta_nhnl_nse") {
        if let Some(note)=books::apta::nhnl_params_issue(p) {return issue("not_testable",note);}
        if let Some(note)=books::apta::nhnl_input_issue(def.id,ctx,from,to) {return issue("needs_data",note);}
    }
    if def.book == books::bstar_candidate::BOOK && def.id == books::bstar_candidate::ID {
        if !p.is_empty() { return issue("not_testable", "This source candidate accepts no alternate settings."); }
        if ctx.native_market.is_some() || !ctx.r.first().is_some_and(|r| matches!(r.ticker.as_str(), "NIFTY 50" | "SPY")) {
            return issue("not_testable", "This unverified candidate currently accepts actual NIFTY 50 and SPY contexts only; stocks, other indices and baskets need separate input review.");
        }
        if from < 35 || from >= to || to >= ctx.r.len() {
            return issue("needs_data", "The first crossover requires 36 actual closes, including 12 fully defined price-excess values and their prior comparison.");
        }
        if books::bstar_candidate::signals(ctx, from, to).is_err() {
            return issue("needs_data", "Close history is invalid, unordered or mixed, or decimal precision exceeds the supported range; no observations are filled or rounded.");
        }
    }
    if def.book == books::nkms2::BOOK && def.id == books::nkms2::CHAIKIN_ID {
        if !p.is_empty() { return issue("not_testable", "This source candidate accepts no alternate calculation, side or execution settings."); }
        let Some(first) = ctx.r.first() else { return issue("needs_data", "No price history supplied."); };
        if ctx.native_market.is_some() || !matches!(first.ticker.as_str(), "NIFTY 50" | "SPY") {
            return issue("not_testable", "R4 #353 limits this unverified research candidate to actual NIFTY 50 and SPY contexts; other symbols, stocks and baskets require separate review.");
        }
        if from < 20 || from >= to || to >= ctx.r.len() {
            return issue("needs_data", "The first signal needs 21 actual bars: ten seed ranges, ten more bars for ROC and a prior ROC for comparison.");
        }
        if ctx.r[..=to].iter().any(|r| r.ticker != first.ticker || !crate::baskets::valid_date(&r.date) || !r.open.is_finite() || r.open <= 0.0 || r.open < r.low || r.open > r.high) || ctx.r[..=to].windows(2).any(|w|w[0].date >= w[1].date) {
            return issue("needs_data", "Price history has invalid opens or dates, mixed symbols or duplicate/out-of-order observations; no bars are replaced or dropped.");
        }
        if books::nkms2::chaikin_volatility(&ctx.h[..=to], &ctx.l[..=to], &ctx.c[..=to]).is_err() {
            return issue("needs_data", "Actual high, low or close history is invalid, or the volatility calculation has a zero denominator; no prices or signals are filled.");
        }
    }
    // user-held NSE breadth / TRIN mappings: the hold note wins over any data-coverage message
    if let Some(i)=ctx.r.first().and_then(|r|crate::instrument_policy::nse_breadth_held(def,&r.ticker)) {return Some(i);}
    // decisions #177/#179: a withdrawn (rule, ticker) pair shows its tradable-vs-cash reason, never a coverage message
    if let Some(i)=ctx.r.first().and_then(|r|crate::instrument_policy::tradable_check_issue(def,&r.ticker,ctx.native_market.is_some())) {return Some(i);}
    // Q420 (R4 #420): a pair released by the #179 re-test is published on its clean window only; an earlier start is refused (auto_start moves it, with this note)
    if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::instrument_policy::m3_clean_from(def.id,&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
        return issue("needs_data",format!("The {} daily result of this rule is published from {cut} only (index data clean from {}; the #179 tradable-vs-cash check was re-run on that window, R4 #420): earlier opens, highs and lows come from stale component prints. Choose a start on or after {cut}.",r.ticker,&cut[..4]));
    }
    // connors-final: the optional p.43 universe filter has a $5 price test; on Indian prices it is not the book's filter
    if def.book==books::ststw::BOOK && books::ststw::stock_study(def.id) && p.get("universe").is_some_and(|v|*v>=0.5) && india(ctx) {
        return issue("not_testable","The p.43 universe filter keeps stocks priced above $5; on Indian (INR) prices that is not the book's filter. Use universe 0 (the test's own rules name no filter) on Indian instruments.");
    }
    if def.book==books::lkqts::BOOK && books::lkqts::stock_research_profile(def.id) {
        if let Some(note)=books::lkqts::validate_stock_research_profile(def.id,p) {return issue("not_testable",note);}
        if let Some(note)=books::lkqts::stock_research_history_issue(def.id,ctx,from,to) {return issue("needs_data",note);}
    }
    if crate::instrument_policy::reviewed_dema_index(def) {
        if let Some(note)=books::hbqts::reviewed::validate_dema_index(p){return issue("not_testable",note);}
        if from>to || books::hbqts::reviewed::dema_index_states(ctx,to).is_none(){return issue("needs_data","Actual QTS index history is unavailable or contains invalid OHLC, chronology or nonfinite DEMA states. The full supplied prefix is retained; observations are not dropped, filled or reseeded.");}
    }
    if def.book=="hbiab" && books::hbiab_reviewed::reviewed(def.id) {
        if let Some(note)=books::hbiab_reviewed::validate(def.id,p){return issue("not_testable",note);}
        if from>to||to>=ctx.r.len(){return issue("needs_data","Actual Bandy selected window unavailable");}
        if ctx.r[..=to].iter().any(|r|!crate::baskets::valid_date(&r.date)||![r.open,r.high,r.low,r.close].iter().all(|v|v.is_finite()&&*v>0.)||r.low>r.high||r.open<r.low||r.open>r.high||r.close<r.low||r.close>r.high)||ctx.r[..=to].windows(2).any(|w|w[0].date>=w[1].date||w[0].ticker!=w[1].ticker){return issue("needs_data","Full supplied Bandy indicator history contains invalid observations or chronology; no dropping, filling or reseeding is permitted");}
    }
    if def.book=="kfsc" && books::kfsc::reviewed_hv_rule(def.id) {
        if let Some(note)=books::kfsc::validate_hv(def.id,p) {return issue("not_testable",note);}
        if from<65 || to>=ctx.r.len() || from>to {return issue("needs_data","The selected high-volatility application requires 65 genuine true-range observations including the signal day, each with an actual preceding stock close: earliest eligible source index 65 (66 rows). No initial previous close or warmup is invented.");}
        if ctx.r[from-65..=to].iter().any(|r|!crate::baskets::valid_date(&r.date) || ![r.open,r.high,r.low,r.close].iter().all(|v|v.is_finite()&&*v>0.) || r.low>r.high || r.open<r.low || r.open>r.high || r.close<r.low || r.close>r.high) || ctx.r[from-65..=to].windows(2).any(|w|w[0].date>=w[1].date) {
            return issue("needs_data","Actual high-volatility warmup/selected observations contain invalid dates, chronology or OHLC. Required observations are not dropped, repaired or filled to manufacture results.");
        }
    }
    if def.book=="kfsc" && books::kfsc::reviewed_hv_rule(def.id) && !books::kfsc::hv_exact_supported(ctx,from,to) {
        return issue("needs_data","High-volatility exact decimal threshold comparisons exceed supported observed-price precision or arithmetic capacity. No epsilon, rounded threshold or fabricated signal is substituted.");
    }
    if def.book=="kfsc" && books::kfsc::reviewed_momentum_rule(def.id) {
        if let Some(note)=books::kfsc::validate_momentum(def.id,p) {return issue("not_testable",note);}
        let required=if def.id=="kfsc_macd" {1} else {12};
        if from<required {return issue("needs_data","This selected Short Course momentum application requires genuine preceding source observations for a crossing/turn: MACD needs a previous seeded state; DSM needs10-day momentum and two observable slope comparisons. Select a later test start; no prices or indicator history are invented.");}
        if ctx.r.iter().take(from).any(|r|!r.close.is_finite() || r.close<=0.) {
            return issue("needs_data","Actual Short Course momentum warmup contains invalid closing prices. The full source history is retained; invalid earlier values are not dropped, filled or reseeded to manufacture a result.");
        }
    }
    if def.book=="kfsc" && books::kfsc::reviewed_stock_rule(def.id) {
        if let Some(note)=books::kfsc::validate_reviewed(def.id,p) {return issue("not_testable",note);}
        let warmup=if def.id=="kfsc_two_ma" {80} else {19};
        if from<warmup {return issue("needs_data","This selected Short Course configuration requires actual earlier full-period observations (including both current and previous SMA80 for two_ma). Select a later test start; no indicator history is invented.");}
        if ctx.r.iter().take(from).any(|r|!r.close.is_finite() || r.close<=0.) {
            return issue("needs_data","Actual Short Course closing-price warmup contains invalid observations. Earlier rows are not filled, discarded or reseeded to manufacture a result.");
        }
    }
    if def.book==books::bllstr::BOOK && books::bllstr::reviewed_daily_index(def.id) {
        // An admitted zero-band ID must not expose a held band/holding/direction
        // variant through query parameters. Keep the reviewed contract explicit.
        let valid=|(key,value):(&String,&f64)| value.is_finite() && match key.as_str() {
            "short_ma" => *value==1.,
            "long_ma" => *value==50.,
            "band_pct" => *value==0.,
            "sell_short" => *value==1.,
            "hold" if def.id=="bllstr_fma_1_50_0" => *value==10.,
            _ => false,
        };
        if !p.iter().all(valid) {
            return issue("not_testable","This reviewed Brock admission covers only short MA 1, long MA 50, band 0%, sell_short 1 and, for FMA, a 10-observation hold. Changed or unknown parameters await separate source and ledger review; they cannot inherit default verification.");
        }
    }
    if def.book=="sbma" && books::sbma::next_reviewed_stock_rule(def.id) {
        if let Some(note)=books::sbma::validate_next_reviewed(def.id,p) {return issue("not_testable",note);}
    }
    if def.book=="sbma" && books::sbma::four_reviewed_stock_rule(def.id) {
        if let Some(note)=books::sbma::validate_four_reviewed(def.id,p) {return issue("not_testable",note);}
        let slow=if def.id=="sbma_x_15e30e" {30} else if def.id=="sbma_x_15e150e" {150} else {200};
        if from<slow {return issue("needs_data","This reviewed crossover requires actual earlier observations for both current and previous moving averages. Choose a later start with real warmup; no indicator history is invented.");}
        if ctx.r.iter().take(from).any(|r| ![r.open,r.high,r.low,r.close].iter().all(|v|v.is_finite()&&*v>0.) || r.low>r.high || r.open<r.low || r.open>r.high || r.close<r.low || r.close>r.high) {
            return issue("needs_data","Full supplied moving-average warmup contains invalid OHLC. Earlier rows are not discarded, repaired or reseeded to manufacture a result.");
        }
    }
    if def.book=="elcim" && def.id==books::elcim_account::ID {
        if let Some(note)=books::elcim_account::validate(p){return issue("not_testable",note);}
        // same warm-up test as elcim_account::run, here so auto_start can move the start to the first ready date
        if from<ctx.c.len() {
            let st=books::elcim_account::states(ctx);
            if !st.weekly_ready[from] || !st.ema13[from].is_finite() || !st.histogram[from].is_finite() {
                return issue("needs_data","The weekly 26-week moving average (27 completed weeks of actual data) and the daily indicator warm-up are not yet available at the selected start. No indicator history is invented.");
            }
        }
    }
    if def.id=="elcim_fi2" { // Elder block 2026-10-23: elcim_ts_fi (SafeZone stop) and eltfl_sroc (book rule has no stop) admitted
        return issue("source_review_required","Held: the Force Index section of Come Into My Trading Room (p.109-114) gives no entry order and no protective stop, and the book says a stop must be placed with every trade (p.169). The same signal with a stop is admitted as the Triple Screen version (elcim_ts_fi) and as Trading for a Living's Force Index rule (eltfl_fi2).");
    }
    if def.book=="sbma" && matches!(def.id,"sbma_sma50_long"|"sbma_x_5s20s") {
        let fill=p.get("fill").copied().unwrap_or(0.);
        if ![0.,1.].contains(&fill) {return issue("not_testable","Reviewed Burns fill must be 0 (idealized same-close research) or 1 (next actual open).");}
        let changed=if def.id=="sbma_sma50_long" {p.get("ma").is_some_and(|v|*v!=50.)} else {p.get("fast").is_some_and(|v|*v!=5.) || p.get("slow").is_some_and(|v|*v!=20.) || p.get("always_in").is_some_and(|v|*v!=0.)};
        if changed {return issue("not_testable","This bounded Burns admission covers only the independently checked default 50-SMA long or 5-SMA/20-SMA long/cash baseline. Other lengths/directions are separate research variants awaiting their own review; no changed result inherits default verification.");}
    }
    if def.book=="spmt" {
        if let Some(note)=books::spmt::hold_reason(def.id) {return issue("needs_data",note);}
        if books::spmt::reads_vix_ohlc(def.id) && ctx.r.get(from).is_some_and(|r|r.date.as_str()<books::spmt::REAL_VIX_OHLC_FROM) {
            return issue("needs_data",format!("VIX (2) and VIX (7) read the VIX open (VIX (7) also the high); the served CBOE VIX history has close-only bars before {}. Choose a later start.",books::spmt::REAL_VIX_OHLC_FROM));
        }
    }
    if def.book==books::vixr::BOOK && books::vixr::reviewed_daily(def.id) && ctx.r.get(from).is_some_and(|r|r.date.as_str()<books::vixr::REAL_VIX_OHLC_FROM) {
        return issue("needs_data",format!("The CVR rules read the VIX open, high and low; the served CBOE VIX history has close-only bars before {}. Choose a later start; close-only bars are not used as highs, lows or opens.",books::vixr::REAL_VIX_OHLC_FROM));
    }
    if def.book==books::ptjmt::BOOK && books::ptjmt::reviewed_daily(def.id) {
        if let Some(r)=ctx.r.get(from) {
            // NYSE-breadth rules on NIFTY 50: say why (US series only; the NSE version is held), not just "series missing"
            if r.ticker=="NIFTY 50" && !def.id.starts_with("ptjmt_cvr") && !def.id.ends_with("_nse") {
                return issue("needs_data","This version reads NYSE TRIN / NYSE advances-declines, a US market series; it is not run on NIFTY 50. The NYSE series measures another market (and its calendar differs from India), so it is not used for Indian instruments; the NSE-breadth twin card runs the same rule on the real NSE breadth held in the vault (R4 #340, labelled declared adaptation, UNVERIFIED).");
            }
            if def.id.starts_with("ptjmt_cvr") && r.date.as_str()<books::ptjmt::REAL_VIX_OHLC_FROM {
                return issue("needs_data",format!("The CVR rules read the VIX high and low (CVR I and V also the open); the served CBOE VIX history has close-only bars before {}. Choose a later start.",books::ptjmt::REAL_VIX_OHLC_FROM));
            }
            if let Some(cut)=books::ptjmt::reads_open(def.id).then(||crate::gate::real_open_from(&r.ticker)).flatten().filter(|c|r.date.as_str()<*c) {
                return issue("needs_data",format!("The 1.5% stop fills at the open when a bar gaps through it; {} opens are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
            }
        }
    }
    // Reviewed Street Smarts rules fill stops at a gapped open; where the gate does not already move the start to
    // the first real US index open, refuse earlier windows instead of using stale opens.
    if def.book==books::ss::BOOK && books::ss::reads_open(def.id) && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
        if let Some((row,cutoff))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))) {
            if row.date.as_str()<cutoff {return issue("needs_data",format!("This rule fills stop orders at the open when the market gaps through them. {} opens in this data are real only from {cutoff}; choose that start or later. Earlier stale opens are not used.",row.ticker));}
        }
    }
    // ---- Joe Ross block (authors/ross admission, 2026-10-23) ----
    // Every reviewed Ross rule reads the open (gap tests, gapped stop fills, day-4 open exit): refuse stale US index opens.
    if def.book.starts_with("jr_") && books::joe_ross_rules::reads_open(def.id) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This Joe Ross rule reads the opening price (gaps, stop fills at a gapped open); {} opens in this file are real only from {cut}. Choose a start on or after {cut}. Earlier stale opens are not used.",r.ticker));
        }
    }
    // ---- end Joe Ross block ----
    // ---- Bernstein g2: admitted 30 Days / Ultimate Day Trader / Compleat Day Trader II rules that read the open and
    // are not clamped by the gate (stop gaps, channel targets, FPO exits): refuse windows with stale US index opens.
    if crate::instrument_policy::bernstein_g2_reviewed(def) && (books::jb30d::reads_open(def.id) || books::jbudt::reads_open(def.id) || books::jbcdt2::reads_open(def.id))
        && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This rule fills stops or exits at the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}. Earlier stale opens are not used.",r.ticker));
        }
    }
    // ---- end Bernstein g2
    // open-all (23 Oct 2026): the Alpha avalanche sell limit fills at the open when the market gaps through it; refuse
    // windows that start where the index opens are stale (SPX/NDX/DJI).
    if def.id=="alpha_etf_avalanches_single" && crate::instrument_policy::open_all(def) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This rule's sell limit fills at the opening price when the market gaps through it; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
        }
    }
    // Bernstein (bernstein-g3): the admitted MAC pullback limit and the S&P day-of-week stop entries / first-profitable-
    // opening exits read the open; refuse windows that start where the index opens are stale.
    if ((def.book==books::jbsmsw::BOOK && books::jbsmsw::reads_open(def.id)) || (def.book==books::jbeft::BOOK && books::jbeft::reviewed_daily(def.id)) || def.id=="jbtifm_2000st") && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This rule's orders fill at the opening price when the market gaps through them; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
        }
    }
    // Admitted btp rules that read the open but are not clamped by the gate: refuse windows with stale index opens.
    if def.book==books::btp::BOOK && books::btp::reads_open(def.id) && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This rule's stop entries and gap tests read the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
        }
    }
    // Admitted cwin rules all read the open; the gate clamps all but the two-rule exit test, which is refused instead.
    if def.book==books::cwin::BOOK && books::cwin::reads_open(def.id) && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This rule's stop entries read the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
        }
    }
    // Larry Williams block (2026-10-23): admitted rules read the open; refuse SPX/NDX/DJI windows with stale opens.
    if crate::instrument_policy::lwilliams_reviewed(def) && books::lw_admit::reads_open(def.book,def.id) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This Larry Williams rule enters or exits at the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
        }
    }
    // Schwager block (2026-10-23): the course systems fill at the next open, the book systems when p.fill = 1; refuse
    // SPX/NDX/DJI windows with stale opens.
    if crate::instrument_policy::schwager_reviewed(def) && (def.book==books::jsats::BOOK || p.get("fill").is_some_and(|v|*v==1.0)) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This rule fills at the next day's opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
        }
    }
    // Bernstein g1 (jb624/jbssf): admitted rules that read the open refuse SPX/NDX/DJI windows with stale opens
    // unless the gate already moves the start (jb624_mac5).
    if crate::instrument_policy::bernstein_g1_reviewed(def) && (books::jb624::reads_open(def.id) || books::jbssf::reads_open(def.id)) && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
        if let Some((r,cut))=ctx.r.get(from).and_then(|r|crate::gate::real_open_from(&r.ticker).map(|c|(r,c))).filter(|(r,c)|r.date.as_str()<*c) {
            return issue("needs_data",format!("This rule's fills read the opening price (stops gapped through, limit or next-open fills, gap tests); {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
        }
    }
    // Admitted ws5 rules all read the open (stop entries, gap negation, gapped stops): refuse stale US index opens
    // where the gate does not already move the start; VIX III also needs real CBOE VIX highs and lows.
    if def.book==books::ws5::BOOK && books::ws5::reviewed_daily(def.id) {
        if let Some(r)=ctx.r.get(from) {
            if def.id=="ws5_vix_iii_reversal" && r.date.as_str()<books::ws5::REAL_VIX_OHLC_FROM {
                return issue("needs_data",format!("VIX III reads the VIX high and low; the served CBOE VIX history has close-only bars before {}. Choose a later start.",books::ws5::REAL_VIX_OHLC_FROM));
            }
            if let Some(cut)=crate::gate::real_open_from(&r.ticker).filter(|c|r.date.as_str()<*c && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open)) {
                return issue("needs_data",format!("This rule's stop entries, gap tests and gapped stops read the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
            }
        }
    }
    // Admitted ats rules: CVR I/III read the VIX open/high/low (close-only CBOE VIX before 1992); rules whose fills read the
    // traded instrument's open refuse windows with stale US index opens unless the gate already clamps the start.
    // Admitted Chairman's Club 2008 rules: CRDT limit fills read the open (refuse stale US index opens unless the gate clamps);
    // the Liquidity Filter needs actual instrument and benchmark volume over the whole window.
    if def.book==books::ccl08::BOOK && books::ccl08::reviewed_daily(def.id) {
        if let Some(r)=ctx.r.get(from) {
            if books::ccl08::day_trade(def.id) && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
                if let Some(cut)=crate::gate::real_open_from(&r.ticker).filter(|c|r.date.as_str()<*c) {
                    return issue("needs_data",format!("This day trade's limit fill reads the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
                }
            }
            if books::ccl08::params(def.id).is_some_and(|ps|ps.iter().any(|d|d.key=="lf")) && to<ctx.lf.len() && ctx.lf[from..=to].iter().any(|v|!v.is_finite()) {
                let miss:Vec<usize>=(from..=to).filter(|&i|!ctx.lf[i].is_finite()).collect();
                return issue("needs_data",format!("The Liquidity Filter (LF) needs actual close x volume of {} (20 days) and of the benchmark on the same dates (65 days); it is missing on {} day(s) of this window ({} to {}). Choose a window without those days.",r.ticker,miss.len(),ctx.r[miss[0]].date,ctx.r[*miss.last().unwrap()].date));
            }
        }
    }
    if def.book==books::ats::BOOK && books::ats::reviewed_daily(def.id) {
        if let Some(r)=ctx.r.get(from) {
            if matches!(def.id,"ats_cvr1"|"ats_cvr3"|"ats_cvr_equities") && r.date.as_str()<books::ats::REAL_VIX_OHLC_FROM && !(def.id=="ats_cvr1" && crate::futures::ctx_market(ctx).is_some()) { // R4 #441: on &SP the source is VXO (full OHLC from 1986)
                return issue("needs_data",format!("CVR I and III read the VIX open, high and low; the served CBOE VIX history has close-only bars before {}. Choose a later start.",books::ats::REAL_VIX_OHLC_FROM));
            }
            if books::ats::reads_open(def.id,p) && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
                if let Some(cut)=crate::gate::real_open_from(&r.ticker).filter(|c|r.date.as_str()<*c) {
                    return issue("needs_data",format!("This rule's stop or trailing-stop fills read the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
                }
            }
        }
    }
    // Admitted hfm/otvt rules: CVR I reads the VIX open/high/low (close-only CBOE VIX before 1992); CHADTP stop entries and
    // the labelled HV Thrust ATR trail read the traded instrument's open, so stale US index opens are refused.
    if (def.book==books::hfm::BOOK && books::hfm::reviewed_daily(def.id)) || (def.book==books::otvt::BOOK && books::otvt::reviewed_daily(def.id)) {
        if let Some(r)=ctx.r.get(from) {
            if def.id.starts_with("otvt_cvr1") && r.date.as_str()<books::otvt::REAL_VIX_OHLC_FROM {
                return issue("needs_data",format!("CVR I reads the VIX open, high and low; the served CBOE VIX history has close-only bars before {}. Choose a later start.",books::otvt::REAL_VIX_OHLC_FROM));
            }
            let opens=def.id=="hfm_chadtp" || books::otvt::reads_open(def.id,p);
            if opens && !crate::gate::get(def.id).is_some_and(|g|g.clamp_open) {
                if let Some(cut)=crate::gate::real_open_from(&r.ticker).filter(|c|r.date.as_str()<*c) {
                    return issue("needs_data",format!("This rule's stop-entry or trailing-stop fills read the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",r.ticker));
                }
            }
        }
    }
    // newrules-misc (2026-10-21): the STSTW VIX RSI rule reads the VIX open (close-only CBOE VIX before 1992); the Alvarez
    // Factor S&P-down-days filter needs the benchmark's close on every setup day and reads the traded instrument's open.
    // Say why NIFTY / stocks are not run (VIX open) before any VIX-coverage message.
    if let Some(i)=ctx.r.first().and_then(|r|crate::instrument_policy::ststw_symbol_issue(def,&r.ticker)) {return Some(i);}
    if def.book==books::ststw::BOOK && books::ststw::reviewed_daily(def.id) && ctx.r.get(from).is_some_and(|r|r.date.as_str()<books::ststw::REAL_VIX_OHLC_FROM) {
        return issue("needs_data",format!("The VIX RSI Strategy reads today's VIX open; the served CBOE VIX history has close-only bars before {}. Choose a later start.",books::ststw::REAL_VIX_OHLC_FROM));
    }
    if def.book==books::afactor::BOOK && def.id==books::afactor::SPX_DOWN && from<=to && to<ctx.r.len() {
        let (index,s)=(if ctx.r[0].ticker.starts_with("NIFTY") || ctx.native_market==Some(crate::baskets::Market::India) {"NIFTY 50 (standing in for the S&P 500)"} else {"S&P 500 (SPX)"},from.saturating_sub(1));
        if let Some(k)=(s..to).find(|&k|!ctx.bench_down[k].is_finite()) {
            return issue("needs_data",format!("The S&P-down-days filter reads the {index} close of every setup day; it is missing on {}. Choose a period the index covers; no closes are estimated.",ctx.r[k].date));
        }
        if let Some(cut)=crate::gate::real_open_from(&ctx.r[from].ticker).filter(|c|ctx.r[from].date.as_str()<*c) {
            return issue("needs_data",format!("This rule's 3% gap test and buy stop read the opening price; {} opens in this file are real only from {cut}. Choose a start on or after {cut}.",ctx.r[from].ticker));
        }
    }
    if def.book=="chbta2" && matches!(def.id,"ch_bta2_ma_stack"|"ch_bta2_65sma_ravi") {
        if let Some(note)=books::chbta2::validate_reviewed(def.id,p) {return issue("not_testable",note);}
    }
    if (def.book=="ehrs" && books::ehrs::reviewed_sinetrend(def.id)) || (def.book=="ehmd" && def.id=="ehmd_mama") {
        let invalid=if def.book=="ehrs" {books::ehrs::validate(def.id,p)} else {books::ehmd::validate(def.id,p)};
        if let Some(note)=invalid {return issue("not_testable",note);}
        let schema=if def.book=="ehrs" {books::ehrs::params(def.id)} else {books::ehmd::params(def.id)};
        let default_mbb=schema.as_ref().and_then(|s|s.iter().find(|d|d.key=="max_bars_back")).map_or(50.,|d|d.def);
        let mbb=p.get("max_bars_back").copied().unwrap_or(default_mbb) as usize;
        if from<mbb+5 {return issue("needs_data","The selected Ehlers start lacks actual MaxBarsBack plus CurrentBar>5 warmup. Earlier observed bars must remain loaded; no indicator history is invented.");}
        if ctx.r.iter().take(from).any(|r| ![r.open,r.high,r.low,r.close].iter().all(|v|v.is_finite()&&*v>0.) || r.low>r.high || r.open<r.low || r.open>r.high || r.close<r.low || r.close>r.high) {return issue("needs_data","Ehlers recursive indicator warmup contains invalid OHLC. No earlier prices are repaired or filled.");}
    }
    // atm00_fourplay: sized on the multi-unit account since lane K44 (books::units); the former calculation_unavailable hold is gone
    if def.id=="tdperl_rebo" && p.get("path").is_some_and(|v|*v<0.5) {return issue("needs_data","REBO requires source-supported stop/reversal sequencing. Daily OHLC cannot order both touched stop levels, and the current runner's one-reversal-per-day/skip-both-hit choices are not established by the reviewed source. Intraday execution evidence is required; no modeled path is published as fact.");}
    // #240: run on daily bars, these settings meet both REBO levels on 4-36 % of days (qualifier=1 alone never does)
    if def.id=="tdperl_rebo" && ["base","range","fade"].iter().any(|k|p.get(*k).is_some_and(|v|*v>=0.5)) {return issue("needs_data","These REBO settings (base, range, fade) run on daily bars, where both levels often trade on the same day and the order is unknown. No result is published.");}
    // #240: both sides qualify on 7-10 % of signal days (US stocks 7.6 %, US ETFs 7.3-10.1 %, Indian indices 6.5-9.7 %)
    if def.id=="tdnmtt_rel_retrace" && p.get("basis").is_some_and(|v|*v<0.5) {return issue("needs_data","The intraday break runs on daily bars, where the buy and sell levels both qualify on 7-10 % of signal days and the order is unknown. No result is published; The default (close beyond the level, then an open beyond it) can be run.");}
    if def.id=="ss_turtle_soup" {return issue("needs_data","Turtle Soup's recovery entry must follow the new low/high break. The current daily-bar runner uses final extrema to qualify entry and set its stop without establishing that sequence. Intraday or source-supported causal execution data is required.");}
    if def.id.starts_with("ss_study_") && p.get("overlap").is_some_and(|v|*v>0.) {return issue("calculation_unavailable","Overlapping study observations are not a sequential single-position account. Portfolio sizing and overlapping mark-to-market accounting are unsupported; equity, risk statistics and optimization are withheld in overlap mode.");}
    let usd_stock=ctx.native_market.is_some_and(|m|crate::instrument_policy::usd_price_rule_on_us_stock(def,m));
    if def.id.starts_with("r3r4_lowprice") && !usd_stock {return issue("not_testable",crate::instrument_policy::R3R4_LOWPRICE_HELD);}
    if def.book==books::chande::BOOK {
        if let Some(note)=books::chande::validate(def.id,p) {return issue("not_testable",note);}
    }
    // These runners still price options with Black-Scholes. Loading IV or changing
    // a catalogue badge must never enable their modeled performance in the app.
    if matches!(def.id,"otvt_cvr1_buy_puts") { // otvt_sector_options_overpriced: options phase 2 since lane I1 (R4 #303 (3)) // otvt_cvr1_sell_puts, otvt_diz_short_strangle (lane K54): options phase 2 (real prices)
        return issue("needs_data","This options runner uses a pricing model, not traded contract prices, and is disabled. Real prices of the exact contracts (strike, expiry and each leg) and a validated option-price implementation are required. Loading an IV or VIX series cannot enable this backtest.");
    }
    match def.status {
        Status::NeedsData(why) => return issue("needs_data", format!("Required data unavailable: {why}. No backtest results are published.")),
        Status::NotTestable(why) => return issue("not_testable", format!("Backtest unavailable: {why}. No rules or prices are invented to fill this gap.")),
        Status::Live => {}
    }
    if let Some(g) = crate::gate::get(def.id) {
        // A fixed-USD-amount withhold does not apply on a US stock, the amount's home (user decision 2026-10-21).
        if g.verdict == "withheld" && !crate::instrument_policy::reviewed_cash_rule(def) && !usd_stock && !(india(ctx) && crate::gate::india_reopened_on(def.id, ctx.native_market.is_some(), ctx.r.first().map_or("", |r| r.ticker.as_str()))) { // R4 #376: re-opened on Indian runs
            return issue("not_testable", format!("Withheld by the accuracy check: {} No results are published.", plain_gate_reason(g.reason)));
        }
        // bernstein-g3: the reviewed S&P day-of-week rules are limited to SPX by instrument_policy instead of the gate list.
        if let (Some(allowed), Some(row)) = (g.allowed.filter(|_|!crate::gate::allowed_labels_futures_form(def.id) && (crate::gate::home_only(def.id) || (!(def.book==books::jbeft::BOOK && books::jbeft::reviewed_daily(def.id)) && !crate::instrument_policy::open_all(def) && !crate::instrument_policy::vix_india(def) && !crate::instrument_policy::lwilliams_reviewed(def)
            && !(crate::instrument_policy::intraday_p1(def) && p.get("path").map_or(true,|v| *v>=0.5))))), ctx.r.get(from)) { // intraday phase 1: the minute path uses the market's own tick
            // Bernstein g1: the reviewed Friday-Monday system keeps its S&P points on SPX (instrument_policy limits it to SPX).
            let jb_spx=def.id=="jb624_fri_mon" && row.ticker=="SPX" && crate::instrument_policy::bernstein_g1_reviewed(def);
            if !allowed.contains(&row.ticker.as_str()) && !jb_spx {
                if def.id=="sixpk_awesome" {
                    return issue("not_testable",format!("Not published on {}. The +/-0.4 triggers are fixed S&P index points, so this rule runs on the S&P 500 index only.",row.ticker));
                }
                if def.book=="radge" && def.id=="radge_oc_long" {
                    return issue("not_testable",format!("This independently checked plain open-to-close research application is limited to NIFTY 50 and policy-qualified SPX prices. {} is outside that reviewed symbol scope; no result is published.",row.ticker));
                }
                // lane F3: a rotation rule has no fixed amounts; its `allowed` list only names the SPY calendar (books::rotation)
                // lane K56 (EP5): a basket ranking rule has no fixed amounts; its `allowed` list names the basket's index calendars
                if books::rotation::is_basket(def.id) && crate::preloaded_market(&row.ticker)==Some(crate::baskets::Market::India) {
                    return issue("not_testable", format!("Not published on {}. {}", row.ticker, books::rotation::INDIA_HELD));
                }
                if books::rotation::is_basket(def.id) {
                    return issue("not_testable", format!("Not published on {}. Stock-basket ranking: runs only in the basket's index context ({}); the index is the calendar and the benchmark, the trades are the basket stocks named in each trade.", row.ticker, allowed.join(", ")));
                }
                if def.id==books::ecqt::PAIR { // lane P1
                    return issue("not_testable", format!("Not published on {}. Chan's GLD/GDX pair holds both ETFs and runs only in the GLD context (GDX is the second leg). Open it on GLD for the results.", row.ticker));
                }
                if def.id=="hmdma_pep_ko" { // lane K2: two actual stocks on the SPY calendar
                    return issue("not_testable", format!("Not published on {}. The PEP / KO pairs trade holds two actual stocks and runs only on the SPY calendar; the index is the calendar and the benchmark, never a stand-in for the stocks.", row.ticker));
                }
                if def.id==books::vidpt::PAIR { // lane K5
                    return issue("not_testable", format!("Not published on {}. The cointegration pairs rule holds two actual stocks and runs only on the SPY calendar (SPY is the calendar and the benchmark, the trades are the two stocks). Open it on SPY for the results.", row.ticker));
                }
                if def.id==books::revdk::DOW { // lane K4
                    return issue("not_testable", format!("Not published on {}. The five Dow pairs hold actual stocks and run only on the SPY calendar (SPY is the calendar and the benchmark, the trades are the stocks). Open it on SPY for the results.", row.ticker));
                }
                if def.id==books::revdk::PAIR { // lane K4
                    return issue("not_testable", format!("Not published on {}. The Royal Dutch / Shell pair holds two actual stocks and runs only on the SPY calendar (SPY is the calendar and the benchmark, the trades are the two stocks). Open it on SPY for the results.", row.ticker));
                }
                if def.id==books::kfatsp::PAIR || def.id==books::kfatsp::RATIO || def.id==books::kfatsp::STRESS || def.id==books::kfatsp::FUT || books::kfatsp::is_neutral(def.id) { // lane K4
                    return issue("not_testable", format!("Not published on {}. The Kaufman stock pairs (airlines, home builders, Dell / HP, commodity and stock, futures pairs) hold two actual stocks and run only on the SPY calendar. Open it on SPY for the results.", row.ticker));
                }
                if def.id==books::aqfin::PAIR { // lane K5
                    return issue("not_testable", format!("Not published on {}. The voting / non-voting pairs rule holds two actual share classes and runs only on the SPY calendar (SPY is the calendar and the benchmark, the trades are the two stocks). Open it on SPY for the results.", row.ticker));
                }
                if def.id==books::pliuqt::PAIR { // lane K6
                    return issue("not_testable", format!("Not published on {}. The Google / Microsoft z-score pairs rule holds two actual stocks and runs only on the SPY calendar (SPY is the calendar and the benchmark, the trades are the two stocks). Open it on SPY for the results.", row.ticker));
                }
                if def.id==books::corlsh::PAIR { // lane K3
                    return issue("not_testable", format!("Not published on {}. The GM/Ford pairs trade holds two actual stocks and runs only on the SPY calendar (SPY is the calendar and the benchmark, the trades are GM and Ford). Open it on SPY for the results.", row.ticker));
                }
                if def.id=="vvqmm_pairs" || books::polesa::is_spread(def.id) || books::palomar::is_spread(def.id) { // lane P1: two actual stocks on the index calendar
                    return issue("not_testable", format!("Not published on {}. Pairs trade of two actual stocks (pair chosen by the vault): runs only on the SPY calendar (US pairs) or the NIFTY 50 calendar (India pairs); the index is the calendar and the benchmark, the trades are the two stocks named in each trade.", row.ticker));
                }
                if books::rotation::is_rotation(def.id) {
                    return issue("not_testable", format!("Not published on {}. Multi-ETF rotation: runs only in the SPY context (SPY is the calendar and benchmark; the rule holds the ETFs named in its trades). Open it on SPY for the results.", row.ticker));
                }
                if let Some(h)=crate::futures::held(def.id,&row.ticker) {return issue("not_testable",format!("Not published on {}: {h}. {}",row.ticker,g.reason));} // lane F1C (#240): a held market says why
                if matches!(def.id,"mkits_dax_disparity"|"mkits_yen_fut_vol"|"mkits_yen_fut_reg") { // R4 #645.4: percentage rules, not fixed amounts
                    return issue("not_testable", format!("Not published on {}: this percentage rule is written for one futures contract and reads its unadjusted prices and its companion series; it is run only on {}. {}", row.ticker, allowed.join(", "), g.reason));
                }
                if def.id=="ch_ntt_to_buy" { // the NYSE-breadth parent: say that the published NSE twin exists (R4 #306/#340)
                    return issue("not_testable", format!("Not published on {}: Chande & Kroll's thrust-oscillator buy reads NYSE breadth and runs on the US indices and ETFs {} (R4 #306). The NSE-breadth twin card ch_ntt_to_buy_nse runs the same rule on the real NSE breadth held in the vault and is published (R4 #340, labelled declared adaptation, UNVERIFIED).", row.ticker, allowed.join(", ")));
                }
                if def.id==books::hassett::ID { // the average needs price history from before 1950
                    return issue("not_testable", format!("Not published on {}. The rule compares the S&P 500's price/earnings ratio with its average since long before 1950, so it runs only on S&P 500 Index (Norgate $SPX).", row.ticker));
                }
                if def.id=="ndbrm_cpi_smoothing" { // lane K1
                    return issue("not_testable", format!("Not published on {}. Charts 2-23 and 3-5 time the Dow Jones Industrials with CPI inflation, so it runs only on DJI, the long Dow history and SPX.", row.ticker));
                }
                if def.id==books::mrbpw::JL {
                    return issue("not_testable", format!("Not published on {}. The book counts the Dow Jones Industrials, so it runs only on DJI, the long Dow history and SPX.", row.ticker));
                }
                if def.id==books::winston::ID {
                    return issue("not_testable", format!("Not published on {}. The book tests the rule on the S&P index, so it runs only on SPX, SPY and S&P 500 Index (Norgate $SPX).", row.ticker));
                }
                if def.id==books::pspec::YEAR {
                    return issue("not_testable", format!("Not published on {}. The table is a test on the stock market as a whole: it runs on stock indices (SPX, DJI, the long Dow history, NDX, the India NIFTY indices) and the broad US index ETFs SPY, QQQ, DIA, IWM and MDY only.", row.ticker));
                }
                if def.id==books::dnbb::DEC {
                    return issue("not_testable", format!("Not published on {}. The rule switches the S&P 500, so it runs only on SPX, SPY and S&P 500 Index (Norgate $SPX).", row.ticker));
                }
                if matches!(def.id,books::brussee::ID|books::gibson::ID|books::sdytm::DIV|books::ddiv::EPS|"mbsot_nhnl_tbill"|"mbsot_renshaw_divcon"|"mbsot_trim_yield") { // R4 #730: the S&P 500 price over S&P 500 dividends or earnings
                    return issue("not_testable", format!("Not published on {}. The rule divides the S&P 500's price by its dividends or earnings, so on any other price the figure means nothing: it runs only on SPX and on S&P 500 Index (Norgate $SPX).", row.ticker));
                }
                if def.id=="ndbrm_prime_reversal" { // lane K1
                    return issue("not_testable", format!("Not published on {}. Chart 4-8 times the Dow Jones Industrials with the prime rate, so it runs only on DJI, the long Dow history, SPX and NDX.", row.ticker));
                }
                if def.id=="mpts_crb_gold" { // lane K1: the CRB leg is the instrument itself
                    return issue("not_testable", format!("Not published on {}: the rule compares the CRB index with its own average and trades it, so it runs on {} only. {}", row.ticker, allowed.join(", "), g.reason));
                }
                if crate::futures::NTHEX_CARDS.contains(&def.id) { // R4 #693: a fund-only rule, no fixed amounts
                    return issue("not_testable", format!("Not published on {}: the book's rule trades a high-yield bond fund and is run only on {}. {}", row.ticker, allowed.join(", "), g.reason));
                }
                if def.id=="mbhfe_bond_bill_utility" { // lane K1: a bond model
                    return issue("not_testable", format!("Not published on {}: this is the book's bond-or-T-bill switch, so it runs on {} only. {}", row.ticker, allowed.join(", "), g.reason));
                }
                return issue("not_testable", format!("Not published on {}: this card runs only on {}. {}", row.ticker, if allowed.is_empty() { "an instrument this vault does not hold".to_string() } else { allowed.join(", ") }, g.reason));
            }
        }
    }
    if from >= ctx.r.len() || to >= ctx.r.len() || from > to || (from==to && !((def.book=="hbiab" && books::hbiab_reviewed::reviewed(def.id)) || crate::instrument_policy::reviewed_dema_index(def))) {
        return issue("needs_data", "No usable trading range is covered by the required data. Choose another period.");
    }
    let futures=crate::futures::ctx_market(ctx).is_some(); // lane F1 (#293): back-adjusted bars may be negative; the unadjusted ones must be positive
    if (futures && (from..=to).any(|i| crate::futures::invalid_bar(ctx,i))) || (!futures && ctx.r[from..=to].iter().any(bad_bar)) {
        return issue("needs_data", "The selected period contains invalid or incomplete OHLC market prices. Results are withheld until the source data is corrected.");
    }
    if let Some(v)=fut_vol_of(ctx,def) { // lane IN2 (R4 #340): futures volume as the volume proxy; a day without a verified figure stays a gap (the rule then makes no entry on it)
        let first=v.iter().position(|x|x.is_finite());
        if first.map_or(true,|f|from<f) {return issue("needs_data",format!("Required futures volume begins on {}. The selected period includes earlier days with no volume figure; choose a fully covered period.",first.map_or("(none)",|f|ctx.r[f].date.as_str())));}
    } else if def.needs_volume && !crate::books::minervini::volume_gate_exempt(def.id,ctx.native_market.is_some()) && ctx.r[from..=to].iter().any(|r| !r.volume.is_some_and(|v| v.is_finite() && v > 0.0)) {
        return issue("needs_data", "Required volume data is missing on one or more trading days in this period. A price-only index cannot substitute for this rule's volume or stock-universe filter.");
    }
    // ---- intraday phase 1: minute-path rules need this ticker's 1-minute bars over the whole window
    let minute_path=minute_path(ctx,def,p);
    if def.id=="rlhhd_3pb" && crate::books::rlhhd::intraday(p) && ctx.minutes.is_none() { return issue("needs_data","The 13-minute option needs 1-minute bars; none are loaded for this instrument."); }
    if minute_path && ctx.minutes.is_none() { return issue("needs_data","This day-trade rule needs real 1-minute bars to know which price came first during the day; none are loaded for this instrument. No daily-bar substitute is used."); }
    if let Some((first,last,kind))=minute_window(ctx,def,p) {
        let ticker=ctx.r[0].ticker.as_str();
        if ctx.r[from].date.as_str()<first { return issue("needs_data",if kind.is_empty() {format!("Required 1-minute bars begin on {first}. The selected period includes earlier days with no minute data; choose a fully covered period.")}
            else {format!("1-minute futures bars for {ticker} begin on {first}. The selected period includes earlier days with no futures minute data; choose a fully covered period.")}); }
        if ctx.r[to].date.as_str()>last { return issue("needs_data",format!("Required 1-minute{kind} bars end on {last}. The selected period runs past them; choose a period that ends by then (no later prices are estimated).")); }
    }
    // ---- end intraday phase 1
    // R4 #995 addendum: cards that take no entry before the index's opens are real show only that period
    if let Some(first)=books::bab80::shown_from(def.id,&ctx.r[0].ticker).or_else(||books::chbta2::shown_from(def.id,&ctx.r[0].ticker)) {
        if ctx.r[from].date.as_str()<first { return issue("needs_data",format!("{} opening prices are usable only from {first}, and this rule enters at the open or intraday, so earlier days are not traded. Choose a later start.",ctx.r[0].ticker)); }
    }
    // ---- options phase 2: option rules need this underlying's real option prices over the whole window
    if crate::instrument_policy::options_p2(def) {
        let Some((first,last))=crate::options::coverage(def.id,ctx) else { return issue("needs_data","This rule trades real option contracts, and no traded option prices are loaded for this instrument. The underlying's own price cannot stand in for an option's, so no result is published.") };
        if ctx.r[from].date.as_str()<first.as_str() { return issue("needs_data",format!("Option prices for this instrument begin on {first}. The selected period includes earlier days with no option prices; choose a fully covered period.")); }
        if ctx.r[to].date.as_str()>last.as_str() { return issue("needs_data",format!("Option prices for this instrument end on {last}. The selected period runs past them; choose a period that ends by then (no later prices are estimated).")); }
    }
    if def.id==crate::books::clasing::ID && india(ctx) { // lane K1 D056695
        return issue("not_testable","This rule reads the trend breadth of US stocks; there is no Indian equivalent in the source, so it runs on US instruments only (instrument policy).");
    }
    // lane K3 (lead 20:57 blocker): US published series (FRED DGS10/DTB3, held NYSE breadth) have no Indian counterpart, so an Indian context is refused by the instrument policy, never reported as missing data
    if matches!(def.id,"cgscy_yield_curve"|"capttm_haurlan"|"apbtm_weekly_breadth"|"apta_monetary"|"lkqts_rate_timing"|"hbqts_fvx"|"hbqts_diffusion"|"hbqts_zscore_diffusion") && india(ctx)
        || def.id=="apta_ad_roc" && india(ctx)
        || def.id=="apta_nasdaq_nyse_rs" && p.get("monetary").is_some_and(|&v|v>0.5) && india(ctx) {
        if def.id=="hbqts_zscore_diffusion" { return issue("not_testable","This rule reads a z-score index of US energy stocks; there is no Indian equivalent in the source, so it runs on US instruments only (instrument policy)."); }
        if def.id=="hbqts_diffusion" { return issue("not_testable","This rule reads the advance-decline counts of the current S&P 500 stocks; there is no Indian equivalent in the source, so it runs on US instruments only (instrument policy)."); }
        return issue("not_testable","This rule reads US published series (FRED Treasury yields, or the NYSE advance-decline counts); there is no Indian equivalent in the source, so it runs on US instruments only (instrument policy).");
    }
    if def.id=="rhvix_gld_vix" && crate::books::tselhs::india(ctx) { // K2 (lead 05:36)
        return issue("not_testable","The GLD / VIX ratio divides a US-dollar gold fund price by the CBOE VIX, and its levels 2.75 and 6.25 belong to that pair; it is not run on Indian instruments. Use SPX or SPY.");
    }
    // K6 (REV-1225-k6-gadm): the run starts at the chosen asset's first signal, not in cash on the years before it
    if def.id=="gadm_appb_abs" && ctx.r.first().is_some_and(|r|r.ticker=="SPY") {
        let asset=match p.get("asset").map_or(0.,|v|v.round()) as i64 {1=>"EFA",2=>"GLD",_=>"SPY"};
        let first=crate::books::rotation::PRELOADED.get().and_then(|d|d.get(asset)).and_then(|r|r.first());
        if let Some(k)=first.and_then(|f|crate::books::rotation::first_signal(&ctx.r.iter().map(|r|r.date.as_str()).collect::<Vec<_>>(),&f.date)) {
            if ctx.r[from].date<ctx.r[k].date { return issue("needs_data",format!("{asset} has its first 12-month signal at the month-end close of {}",ctx.r[k].date)); }
        }
    }
    let required=india_vxo_close(def,ctx,required_series(def,p,minute_path));
    if let Some(i)=crate::second::pair_issue(ctx,def.id,&required,p) {return Some(i);} // EP4 (#223 (7), #225): self-comparison, AccuTrack pair
    let missing=ctx.missing(&required);
    if !missing.is_empty() {
        return issue("needs_data",format!("Required market data is missing: {}. No chart, statistics, trades or optimization are available for this instrument.",missing.join(", ")));
    }
    // A series existing somewhere in history does not mean it covers the requested dates.
    for &name in &required {
        // Q5a (18 Nov 2026): kdta_adr191 sums advances and declines over 10 days; a day with no value only blanks the ratio for
        // 10 days (no signal, nothing filled), so a gap must not move the start past the last gap (it cut 1970-2005 to 2002-06-21..).
        if event_column(name) { continue; }
        if MONTHLY.contains(&(def.id,name)) {
            let note=books::full_series(name).map_or_else(||Some(format!("Required monthly series {name} has no data.")),|m|monthly_issue(name,m,&ctx.r[from].date,&ctx.r[to].date));
            if let Some(note)=note {return issue("needs_data",note);}
            continue;
        }
        let values=ctx.series(name).unwrap();
        let tolerant=GAP_FIXED_WINDOW.contains(&def.id);
        // only INTERIOR gaps (after the series' first value) are exempt; data that has not begun yet still refuses so auto-start says so
        let first_valid=if tolerant {values.iter().position(|v| v.is_finite()).unwrap_or(usize::MAX)} else {usize::MAX};
        let last_valid=if tolerant {values.iter().rposition(|v| v.is_finite()).unwrap_or(0)} else {0};
        // exempt only gaps STRICTLY BETWEEN the first and last finite values; data not begun / already ended still refuses (auto-start / auto-end say so)
        let gaps:Vec<_>=(from..=to).filter(|&i| !values.get(i).is_some_and(|v| v.is_finite()) && (!tolerant || i<first_valid || i>last_valid)).collect();
        if let Some(&first)=gaps.first() {
            let dates=values.iter().enumerate().filter(|(_,v)| v.is_finite()).map(|(i,_)| ctx.r[i].date.as_str()).collect::<Vec<_>>();
            return issue("needs_data",format!("Required series {name} is missing on {} trading day(s) in this period, first on {}. Loaded coverage: {} to {}. Choose a fully covered period; no missing prices are estimated.",gaps.len(),ctx.r[first].date,dates.first().unwrap_or(&"unknown"),dates.last().unwrap_or(&"unknown")));
        }
    }
    if let Some(i)=crate::second::carried_issue(ctx,&required,from,to) {return Some(i);} // EP4 (#223): >5% carried bars
    // VIX India block: say why a rule is held on Indian instruments before any VIX-coverage message
    if let Some(i)=ctx.r.first().and_then(|r|crate::instrument_policy::vix_india_held(def,&r.ticker,india(ctx))) {return Some(i);}
    if ((def.id=="ats_cvr1" || def.id.starts_with("ptjmt_cvr4")) && crate::futures::ctx_market(ctx).is_some()) || (crate::books::rbhetf::is_spread(def.id) && ctx.r.first().is_some_and(|r| r.ticker==crate::futures::SPX_TICKER)) { // R4 #441: on &SP the source is VXO (the book's OEX volatility index), not the served CBOE VIX; R4 #922 (2): the same for Hanna on S&P 500 Index
        let Some(v)=ctx.series("VXO_OHLC.Close") else { return issue("needs_data","VXO data required: this context reads the CBOE OEX volatility index (VXO_OHLC), and it is not loaded.") };
        if crate::books::rbhetf::is_spread(def.id) && crate::books::rbhetf::us_start(ctx).map_or(true,|k|from<k) { return issue("needs_data","Hanna's eight indices and the VXO are all held from 5 Mar 1997 (SOX and BTK start then). The selected period includes earlier days with no data; choose a fully covered period."); }
        let first=v.iter().position(|x|x.is_finite());
        if first.map_or(true,|k|from<k) { return issue("needs_data",format!("Required volatility-index data (VXO) begins on {}. The selected period includes earlier days with no data; choose a fully covered period.",first.map_or("(none)".to_string(),|k|ctx.r[k].date.clone()))); }
    } else if def.needs_vix {
        let Some(start)=ctx.vix.first else { return issue("needs_data","VIX data required: this strategy needs the daily volatility index (VIX) for this market, and that history is not loaded yet, so no backtest is shown. US markets: CBOE VIX data is pending and will be added. India: India VIX is used with NIFTY 50.") };
        if from < start { return issue("needs_data",format!("Required volatility-index data begins on {}. The selected period includes earlier days with no data; choose a fully covered period.",ctx.r[start].date)); }
        if start > to { return issue("needs_data","The selected period ends before the required volatility-index data begins. Choose another period."); }
        if let Some(i)=(from.max(start)..=to).find(|&i| !ctx.vix.has_bar(i) && !VIX_GAP_CARRY.contains(&def.id)) {
            return issue("needs_data",format!("Required volatility-index data is missing on {}. Results are withheld for this period.",ctx.r[i].date));
        }
    }
    if let Some(i)=vix_open_gap(ctx,def,from,to) {return Some(i);} // VIX India block
    // lane K40 (decision #207): Luisi's literal-points option is SPX only; Blackman's gold season is GLD only
    if let Some(note)=books::mhstp::window_issue(def.id,ctx,from,to) {return issue("needs_data",note);} // lane F3 (lead review): published window
    if let Some(k)=crate::futures::first_nonpositive(def.id,ctx).filter(|&k|k<=to) {return issue("needs_data",format!("Results are published only before {}: the unadjusted price is <= 0 that day, so a % return has no base (R4 #316).",ctx.r[k].date));} // lane X4
    if let Some(note)=crate::futures::window_issue(def.id,ctx,from,to) {return issue("needs_data",note);} // lane F1C (R4 #314 (3))
    if let Some(note)=crate::futures::data2_issue(def.id,ctx) {return issue("needs_data",note);} // lane F1C (REV-F1B M3)
    if let Some(note)=ctx.r.first().and_then(|r|books::scluisi::home(def.id,&r.ticker,p).or_else(||books::lwnl::row_home(def.id,&r.ticker,p)).or_else(||books::scblack::home(def.id,&r.ticker)).or_else(||books::hcta::home(def.id,&r.ticker)).or_else(||books::mkits::home(def.id,&r.ticker)).or_else(||crate::futures::home(def.id,&r.ticker)).or_else(||books::ftm::home(def.id,&r.ticker,p))) {
        return issue("not_testable",note);
    }
    if let Some(note)=books::otvt::gap(def.id,ctx,from,to,p) {
        return issue("needs_data",note);
    }
    None
}

/// Q32b (lane K4, 24 Nov 2026): cards that add to a position or overlap trades are refused by trade_validation only when the run
/// executes, so readiness said 'ready' and the run then answered calculation_unavailable. For these 28 ids admission now runs the same
/// structural check on the same trades over the FINAL window (after auto-start/auto-end, so no start or end date moves and a context
/// that has a result is unchanged). The status changes, never the calculation.
pub fn structural_issue(ctx:&Ctx,def:&StrategyDef,from:usize,to:usize,p:&Params)->Option<Issue> {
    if !STRUCTURAL_PROBE.contains(&def.id) {return None;}
    let t=crate::connors::run(def.id,ctx,from,to,p)?;
    let e=crate::trade_validation::check_structure(&t,from,to).err()?;
    issue("calculation_unavailable",e.trim_start_matches("calculation_unavailable: ").to_string())
}

/// Cards whose trades can exceed one unit of exposure (pyramiding) or overlap on a one-position account (Q32b ready_but_no_stats).
const STRUCTURAL_PROBE:&[&str]=&["atm03_cmo_srsi","cov_tf_mechanica_89_13","cov_wott_donchian_trend","kpss_jusb","kpss_lopl","kpss_uecs","kpss_uhts","kpss_ujbs","kpss_utcm","kpss_uumds","lkqts_cb_pyr","stad2_addiv",
    "tcdt_2bnr_m160_h2","tcdt_2bnr_m160_h5","tcdt_2bnr_m80_h2","tcdt_2bnr_m80_h5","tcdt_2bnr_p180_h2","tcdt_2bnr_p180_h5","tcdt_2bnr_p80_h2","tcdt_2bnr_p80_h5",
    "tcdt_3bnr_m160_h2","tcdt_3bnr_m160_h5","tcdt_3bnr_m80_h2","tcdt_3bnr_m80_h5","tcdt_3bnr_p160_h2","tcdt_3bnr_p160_h5","tcdt_3bnr_p80_h2","tcdt_3bnr_p80_h5"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn rel_retrace_intraday_break_is_refused() {
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);
        let def=books::tdnmtt::catalogue().into_iter().find(|d|d.id=="tdnmtt_rel_retrace").unwrap();
        assert!(check(&ctx,&def,0,4,&Params::from([("basis".to_string(),0.0)])).unwrap().note.contains("order is unknown"));
        assert!(check(&ctx,&def,0,4,&Params::new()).is_none_or(|i|!i.note.contains("order is unknown")));
    }
    #[test]
    fn rebo_daily_settings_with_unknown_order_are_refused() {
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);
        let def=books::tdperl::catalogue().into_iter().find(|d|d.id=="tdperl_rebo").unwrap();
        for k in ["base","range","fade"] {
            assert!(check(&ctx,&def,0,4,&Params::from([(k.to_string(),1.0)])).unwrap().note.contains("order is unknown"),"{k}");
        }
    }
    #[test]
    fn four_burns_requires_real_valid_prior_history_without_shortening_it() {
        let mut bars:Vec<Row>=(0..450).map(|i|Row{ticker:"AAPL".into(),date:format!("{i:04}"),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        for &id in books::sbma::FOUR_REVIEWED_STOCK_IDS {
            let def=books::sbma::catalogue().into_iter().find(|d|d.id==id).unwrap();
            let ctx=Ctx::new(&bars,&bars,&[]);
            assert!(check(&ctx,&def,250,449,&Params::new()).is_none());
            assert_eq!(check(&ctx,&def,2,449,&Params::new()).unwrap().status,"needs_data");
        }
        bars[1].close=f64::NAN;
        let ctx=Ctx::new(&bars,&bars,&[]);
        for &id in books::sbma::FOUR_REVIEWED_STOCK_IDS {
            let def=books::sbma::catalogue().into_iter().find(|d|d.id==id).unwrap();
            assert!(check(&ctx,&def,250,449,&Params::new()).unwrap().note.contains("Full supplied"));
        }
    }
    fn rows() -> Vec<Row> {
        (1..=5).map(|i| Row{ticker:"TEST".into(),date:format!("2020-01-0{i}"),open:100.0,high:101.0,low:99.0,close:100.0,volume:Some(1000.0)}).collect()
    }
    fn definition(id: &str) -> StrategyDef { crate::connors::catalogue().into_iter().find(|d| d.id==id).unwrap() }
    #[test]
    fn rotation_off_spy_says_multi_etf_rotation_not_fixed_amounts() {
        for &id in books::rotation::IDS.iter().filter(|id| **id!="kbttm_rotation") { // runs on the $COMP calendar, not SPY's
            for t in ["AGG","NIFTY 50","XLK"] {
                let mut r=rows();for x in r.iter_mut(){x.ticker=t.into();}
                let i=check(&Ctx::new(&r,&r,&r),&definition(id),0,4,&Params::new()).expect(id);
                assert_eq!(i.status,"not_testable","{id} {t}");
                assert!(i.note.contains("Multi-ETF rotation: runs only in the SPY context") && !i.note.contains("fixed point"),"{id} {t}: {}",i.note);
            }
        }
        // other `allowed` rules say which markets the card runs on, no reason of their own (R4 #922)
        let mut r=rows();for x in r.iter_mut(){x.ticker="SPY".into();}
        assert!(check(&Ctx::new(&r,&r,&r),&definition("rwtlc_rsix"),0,4,&Params::new()).unwrap().note.contains("this card runs only on")); // kftsm_pf: percent box since lane K75
    }
    #[test]
    fn reviewed_burns_only_accepts_default_long_cash_lengths_and_exact_fill_modes() {
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);
        for id in ["sbma_sma50_long","sbma_x_5s20s"] {
            let d=definition(id);
            for fill in [0.,1.] {assert!(check(&ctx,&d,0,4,&Params::from([("fill".into(),fill)])).is_none());}
            for fill in [-1.,0.5,2.,f64::NAN,f64::INFINITY] {
                assert_eq!(check(&ctx,&d,0,4,&Params::from([("fill".into(),fill)])).unwrap().status,"not_testable");
            }
        }
        for (id,key,value) in [("sbma_sma50_long","ma",49.),("sbma_sma50_long","ma",f64::NAN),
            ("sbma_x_5s20s","fast",6.),("sbma_x_5s20s","slow",21.),("sbma_x_5s20s","always_in",1.)] {
            let d=definition(id);let p=Params::from([(key.into(),value)]);
            assert_eq!(check(&ctx,&d,0,4,&p).unwrap().status,"not_testable");
        }
    }
    #[test]
    fn reviewed_brock_accepts_only_finite_exact_source_defaults() {
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);
        for id in ["bllstr_vma_1_50_0","bllstr_fma_1_50_0"] {
            let d=definition(id);assert!(check(&ctx,&d,0,4,&Params::new()).is_none());
            let defaults=crate::connors::params(id).into_iter().map(|p|(p.key.to_string(),p.def)).collect();
            assert!(check(&ctx,&d,0,4,&defaults).is_none());
        }
    }
    #[test]
    fn reviewed_brock_parameters_cannot_reach_held_source_variants() {
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);
        for id in ["bllstr_vma_1_50_0","bllstr_fma_1_50_0"] {
            let d=definition(id);
            for (key,value) in [("short_ma",2.),("short_ma",1.1),("long_ma",150.),("band_pct",1.),
                ("band_pct",-0.01),("sell_short",0.),("sell_short",0.5),("unknown",1.),("fill",1.)] {
                let e=check(&ctx,&d,0,4,&Params::from([(key.into(),value)])).expect("changed or unknown parameter must not inherit default source admission");
                assert_eq!(e.status,"not_testable");assert!(e.note.contains("reviewed"));
            }
            for key in ["short_ma","long_ma","band_pct","sell_short"] {
                for value in [f64::NAN,f64::INFINITY,f64::NEG_INFINITY] {
                    assert_eq!(check(&ctx,&d,0,4,&Params::from([(key.into(),value)])).unwrap().status,"not_testable");
                }
            }
        }
        let d=definition("bllstr_fma_1_50_0");
        for hold in [9.,10.1,11.,f64::NAN,f64::INFINITY] {
            assert_eq!(check(&ctx,&d,0,4,&Params::from([("hold".into(),hold)])).unwrap().status,"not_testable");
        }
    }
    #[test]
    fn spmt_partial_auxiliary_basket_and_inferred_options_exit_stay_held() {
        let r=rows();let mut ctx=Ctx::new(&r,&r,&r);
        for name in ["TRIN","ADV","TICK"] {ctx.extra.insert(name.into(),vec![1.0;r.len()]);}
        for id in ["spmt_multi5","spmt_multi9","spmt_mts","spmt_tick","spmt_eom_puts","spmt_dt_gapdown","spmt_dt_unch","spmt_dt_gapup"] {
            assert_eq!(check(&ctx,&definition(id),0,4,&Params::new()).unwrap().status,"needs_data");
        }
        // Second admission: VIX / breadth / EOM underlying rules run on covered data.
        for &id in books::spmt::REVIEWED_AUX {
            assert!(check(&ctx,&definition(id),0,4,&Params::new()).is_none(),"{id}");
        }
        let mut old=r.clone();for (i,x) in old.iter_mut().enumerate(){x.date=format!("1991-12-2{}",i+5);}
        let mut octx=Ctx::new(&old,&old,&old);
        for name in ["TRIN","ADV"] {octx.extra.insert(name.into(),vec![1.0;old.len()]);}
        for id in ["spmt_vix2","spmt_vix7"] {assert!(check(&octx,&definition(id),0,4,&Params::new()).unwrap().note.contains("close-only"),"{id}");}
        for id in ["spmt_vix200","spmt_vix4","spmt_trin_1"] {assert!(check(&octx,&definition(id),0,4,&Params::new()).is_none(),"{id}");}
        // Printed performance mismatch alone is not an executable-rule gap.
        for id in ["spmt_rsi2_4","spmt_rsi4_25","spmt_rsi_1"] {
            assert!(check(&ctx,&definition(id),0,4,&Params::new()).is_none());
        }
    }
    // ---- Joe Ross block (authors/ross admission, 2026-10-23) ----
    #[test]
    fn joe_ross_rules_refuse_stale_us_index_opens() {
        let at=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-01-0{}",i+2);}r};
        for (t,y,refused) in [("SPX","2013",true),("SPX","2014",false),("NDX","2000",true),("DJI","2015",true),("NIFTY 50","1995",false),("SPY","1994",false)] {
            for id in books::joe_ross_rules::REVIEWED { if crate::intraday_ep6::held_note(id,"SPY").is_some() || crate::intraday_ep6::held_note(id,t).is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
                let r=at(t,y);let ctx=Ctx::new(&r,&r,&r);
                assert_eq!(check(&ctx,&definition(id),0,4,&Params::new()).is_some(),refused||(crate::instrument_policy::m3_withdrawn(id,t)&&!crate::instrument_policy::m3_released(id,t)),"{id} {t} {y}"); // #179, Q420
            }
        }
    }
    // ---- end Joe Ross block ----
    #[test]
    fn schwager_open_fills_refuse_stale_index_opens() {
        let at=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-01-0{}",i+2);}r};
        let fill:Params=[("fill".to_string(),1.0)].into_iter().collect();
        for (t,y,id,p,refused) in [("SPX","2013","jsats_bo",Params::new(),true),("SPX","2014","jsats_bo",Params::new(),false),("NIFTY 50","1996","jsats_gap",Params::new(),false),
            ("SPX","1990","jscgf_wrd",Params::new(),false),("SPX","1990","jscgf_wrd",fill.clone(),true),("DJI","2015","sofmt_mlm",fill.clone(),true)] { // nmwbk_penny: held (K37, lead decision 197)
            let r=at(t,y);let ctx=Ctx::new(&r,&r,&r);
            assert_eq!(check(&ctx,&definition(id),0,4,&p).is_some(),refused,"{id} {t} {y}");
        }
    }
    #[test]
    fn bernstein_g1_open_rules_refuse_stale_index_opens_and_fri_mon_runs_on_spx() {
        let at=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-01-0{}",i+2);}r};
        for (t,y,id,refused) in [("SPX","2013","jb624_mac_sr",true),("SPX","2014","jb624_mac_sr",false),("DJI","2015","jb624_mac2_stop",true),("DJI","2015","jbssf_gap",false),("SPX","1990","jbssf_sp_jan",false),("NDX","2000","jb624_gap2",true),
            ("SPX","2013","jb624_mac2_sar",false),("SPX","1990","jbcaf_stoch_2575",false),("SPX","1990","jbssf_ma3",false),("NIFTY 50","2005","jb624_3hl",false),
            ("SPX","2013","jb624_mac5",false),("SPX","2013","jb624_fri_mon",true),("SPX","2014","jb624_fri_mon",false),("SPY","2014","jb624_fri_mon",true)] {
            let r=at(t,y);let ctx=Ctx::new(&r,&r,&r);
            assert_eq!(check(&ctx,&definition(id),0,4,&Params::new()).is_some(),refused||crate::intraday_ep6::held_note(id,t).is_some(),"{id} {t} {y}"); // K62 #246: jb624_fri_mon held
        }
    }
    #[test]
    fn bernstein_g2_open_reading_rules_refuse_stale_us_index_opens() {
        let at=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-01-0{}",i+2);}r};
        for (t,y,id,refused) in [("SPX","2013","jb30d_rev_buy_stop",true),("SPX","2014","jb30d_rev_buy_stop",false),("SPX","2013","jbcdt2_dbo_mon",true),
            ("SPX","2013","jb30d_cmc",true),("SPX","2013","jb30d_sp_seasonal",false),("SPX","2013","jbudt_mac_ad57",false),("SPX","2013","jbcdt2_mon_cc",false),("NIFTY 50","1996","jb30d_cmc",false)] {
            let r=at(t,y);let ctx=Ctx::new(&r,&r,&r);
            assert_eq!(check(&ctx,&definition(id),0,4,&Params::new()).is_some(),refused,"{id} {t} {y}");
        }
    }
    #[test]
    fn bernstein_g3_open_reading_rules_refuse_stale_us_index_opens() {
        let at=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-01-0{}",i+2);}r};
        for (t,y,id,refused) in [("SPX","2013","jbsmsw_mac_pullback",true),("SPX","2014","jbsmsw_mac_pullback",false),("DJI","2015","jbsmsw_mac_pullback",true),
            ("SPX","2013","jbsmsw_mom_ma",false),("SPX","2013","jbhsms_sp_0113",false),("SPX","2013","jbeft_dow_fm97",true),("SPX","2014","jbeft_dow_fm97",false),("SPX","2014","jbeft_dow_wt",false),("NDX","2000","jbtifm_2000st",true),("NDX","2001","jbtifm_2000st",false),("NDX","2000","jbtifm_ma_9_18",false),("SPX","2013","jbtywr_crude_outside",false)] {
            let r=at(t,y);let ctx=Ctx::new(&r,&r,&r);
            assert_eq!(check(&ctx,&definition(id),0,4,&Params::new()).is_some(),refused||crate::intraday_ep6::held_note(id,t).is_some(),"{id} {t} {y}"); // K62 #246: jbeft_dow held
        }
    }
    #[test]
    fn ss_open_reading_rules_refuse_stale_us_index_opens_unless_the_gate_clamps() {
        let at=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-01-0{}",i+2);}r};
        for (t,y,id,refused) in [("SPX","2013","ss_holy_grail",true),("SPX","2014","ss_holy_grail",false),("DJI","2015","ss_study_channel_2period_sar",true),
            ("NDX","2000","ss_id_nr4",true),("SPX","2013","ss_2_period_roc",false),("SPX","2013","ss_turtle_soup_plus_one",false),("NIFTY 50","2005","ss_holy_grail",false),("SPY","1994","ss_holy_grail",false)] {
            let r=at(t,y);let ctx=Ctx::new(&r,&r,&r);
            assert_eq!(check(&ctx,&definition(id),0,4,&Params::new()).is_some(),refused,"{id} {t} {y}");
        }
    }
    #[test]
    fn vixr_admitted_rules_refuse_close_only_vix_years() {
        let mut r=rows();for x in r.iter_mut(){x.ticker="SPX".into();}let ctx=Ctx::new(&r,&r,&r);
        let mut old=r.clone();for (i,x) in old.iter_mut().enumerate(){x.date=format!("1991-12-2{}",i+5);}
        let octx=Ctx::new(&old,&old,&old);
        for &id in books::vixr::REVIEWED_DAILY {
            assert!(check(&ctx,&definition(id),0,4,&Params::new()).is_none(),"{id}");
            assert_eq!(check(&octx,&definition(id),0,4,&Params::new()).unwrap().status,"needs_data","{id}");
        }
    }
    #[test]
    fn ptjmt_admitted_rules_refuse_close_only_vix_years_and_stale_spx_opens() {
        let mk=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-01-0{}",i+5);}r};
        let ok=|r:&Vec<crate::Row>,id:&str|{let mut ctx=Ctx::new(r,r,r);for s in definition(id).needs_series {ctx.extra.insert(s.to_string(),vec![1.0;r.len()]);}check(&ctx,&definition(id),0,4,&Params::new()).map(|i|i.status)};
        for &id in books::ptjmt::REVIEWED_DAILY {
            if id.ends_with("_nse") { // R4 #340: no longer held; the readiness check adds no VIX-year or stale-open refusal (symbol scope is in instrument_policy, the NSE series are in the data)
                // R1 audit: the twin is an Indian-market rule (open on Indian indices and stocks); US tickers are refused by the symbol layer
                for (t,y) in [("NIFTY 50","1991"),("NIFTY 50","2013"),("NIFTY 50","2014"),("NIFTYBANK","2013")] {assert_eq!(ok(&mk(t,y),id),None,"{id}");}
                for (t,y) in [("SPY","2014"),("SPX","2014")] {assert_eq!(ok(&mk(t,y),id),Some("needs_data"),"{id}");}
                continue;
            }
            let cvr=id.starts_with("ptjmt_cvr");
            assert_eq!(ok(&mk("SPY","1991"),id),cvr.then_some("needs_data"),"{id}");
            assert_eq!(ok(&mk("SPX","2013"),id),books::ptjmt::reads_open(id).then_some("needs_data"),"{id}");
            assert_eq!(ok(&mk("SPX","2014"),id),None,"{id}");
            assert_eq!(ok(&mk("SPY","2013"),id),None,"{id}");
        }
    }
    #[test]
    fn cwin_unclamped_rules_refuse_stale_index_opens() {
        let mk=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-06-0{}",i+1);}r};
        for &id in books::cwin::REVIEWED_DAILY {
            let d=definition(id);
            let guarded=!crate::gate::get(id).is_some_and(|g|g.clamp_open);
            assert_eq!(guarded,id=="cwin_window_two_rule_exit_test");
            let (old,new,spy)=(mk("SPX","2013"),mk("SPX","2014"),mk("SPY","1995"));
            if crate::intraday_ep6::held_note(id,"SPX").is_some() {continue;} // K63 #246: cwin_single_window's SPX result withdrawn (#179)
            assert_eq!(check(&Ctx::new(&old,&old,&old),&d,0,4,&Params::new()).is_some(),guarded,"{id}");
            assert!(check(&Ctx::new(&new,&new,&new),&d,0,4,&Params::new()).is_none(),"{id}");
            assert!(check(&Ctx::new(&spy,&spy,&spy),&d,0,4,&Params::new()).is_none(),"{id}");
        }
    }
    #[test]
    fn btp_open_reading_rules_refuse_stale_index_opens() {
        let mk=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-06-0{}",i+1);}r};
        for &id in books::btp::REVIEWED_DAILY { if crate::intraday_ep6::held_note(id,"SPY").is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
            let d=definition(id);
            let clamped=crate::gate::get(id).is_some_and(|g|g.clamp_open);
            let guarded=books::btp::reads_open(id) && !clamped;
            let (old,new,spy)=(mk("SPX","2013"),mk("SPX","2014"),mk("SPY","1995"));
            assert_eq!(check(&Ctx::new(&old,&old,&old),&d,0,4,&Params::new()).is_some(),guarded,"{id}");
            assert!(check(&Ctx::new(&new,&new,&new),&d,0,4,&Params::new()).is_none(),"{id}");
            assert!(check(&Ctx::new(&spy,&spy,&spy),&d,0,4,&Params::new()).is_none(),"{id}");
        }
    }
    #[test]
    fn ws5_rules_refuse_stale_index_opens_and_close_only_vix() {
        let mk=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-06-0{}",i+1);}r};
        for &id in books::ws5::REVIEWED_DAILY { if crate::intraday_ep6::held_note(id,"SPY").is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
            let d=definition(id);
            let guarded=!crate::gate::get(id).is_some_and(|g|g.clamp_open);
            let (old,new,spy)=(mk("SPX","2013"),mk("SPX","2014"),mk("SPY","1991"));
            let note=|r:&Vec<Row>|check(&Ctx::new(r,r,r),&d,0,4,&Params::new()).map(|i|i.note);
            assert_eq!(note(&old).is_some_and(|n|n.contains("opens in this file are real only from 2014")),guarded,"{id}");
            assert!(!note(&new).is_some_and(|n|n.contains("opening price")||n.contains("close-only")),"{id}");
            assert_eq!(note(&spy).is_some_and(|n|n.contains("close-only")),id=="ws5_vix_iii_reversal","{id}");
            if books::ws5::TIMING.contains(&id) {assert!(note(&new).is_some_and(|n|n.contains("Not published on SPX")),"{id}");} // K36 #196: $3 per SPY share, SPY only
            else {assert!(note(&new).is_none(),"{id}");}
        }
    }
    #[test]
    fn ccl08_day_trades_refuse_stale_index_opens_and_missing_lf() {
        let mk=|t:&str,y:&str,vol:Option<f64>|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-06-0{}",i+1);x.volume=vol;}r};
        let note=|r:&Vec<Row>,id:&str|check(&Ctx::new(r,r,r),&definition(id),0,4,&Params::new()).map(|i|i.note);
        // crdt3_long has no gate clamp: SPX before 2014 is refused for its open-reading fill
        assert!(note(&mk("SPX","2013",Some(1e6)),"ccl08_crdt3_long").is_some_and(|n|n.contains("opening price")));
        // LF needs 20/65 days of volume: a 5-bar file cannot supply it
        assert!(note(&mk("NIFTY 50","2015",Some(1e6)),"ccl08_crdt3_long").is_some_and(|n|n.contains("Liquidity Filter")));
        // CRDT II long and the TPS rules have no LF and no open read
        for id in ["ccl08_crdt2_long","ccl08_tps_long","ccl08_tps_research"] {assert!(note(&mk("SPX","2013",Some(1e6)),id).map_or(true,|n|!n.contains("opening price")&&!n.contains("Liquidity Filter")),"{id}");}
    }
    #[test]
    fn ats_admitted_rules_refuse_close_only_vix_and_stale_index_opens() {
        let mk=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-06-0{}",i+1);}r};
        let refused=|r:&Vec<Row>,id:&str,p:&Params|check(&Ctx::new(r,r,r),&definition(id),0,4,p).is_some_and(|i|i.note.contains("close-only")||i.note.contains("opening price"));
        let none=Params::new();let atr=Params::from([("exit".into(),1.0)]);
        for (t,y,id,p,want) in [("SPX","1991","ats_cvr1",&none,true),("SPX","1991","ats_cvr2",&none,false),("SPY","1991","ats_cvr_equities",&none,true),
            ("SPX","2013","ats_trin_thrust",&none,true),("SPX","2014","ats_trin_thrust",&none,false),("SPY","1995","ats_padi",&none,false),
            ("NDX","2000","ats_hv_thrust",&none,false),("NDX","2000","ats_hv_thrust",&atr,true),("NDX","2001","ats_hv_thrust",&atr,false),("NIFTY 50","2005","ats_hv_thrust",&atr,false)] {
            assert_eq!(refused(&mk(t,y),id,p),want,"{id} {t} {y}");
        }
    }
    #[test]
    fn hfm_otvt_admitted_rules_refuse_close_only_vix_and_stale_index_opens() {
        let mk=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-06-0{}",i+1);}r};
        let refused=|r:&Vec<Row>,id:&str,p:&Params|check(&Ctx::new(r,r,r),&definition(id),0,4,p).is_some_and(|i|i.note.contains("close-only")||i.note.contains("opening price"));
        let none=Params::new();
        for (t,y,id,p,want) in [("SPX","1991","otvt_cvr1_long",&none,true),("SPY","1991","otvt_cvr1_short",&none,true),("SPX","1993","otvt_cvr1_long",&none,false),
            ("SPX","2013","hfm_chadtp",&none,true),("SPX","2014","hfm_chadtp",&none,false),("SPY","1995","hfm_chadtp",&none,false),("NIFTY 50","2005","hfm_chadtp_nse",&none,false)] { // otvt_hv_thrust: held (K37, lead decision 197)
            assert_eq!(refused(&mk(t,y),id,p),want,"{id} {t} {y}");
        }
    }
    #[test]
    fn newrules_misc_guards() {
        let mk=|t:&str,y:&str|{let mut r=rows();for (i,x) in r.iter_mut().enumerate(){x.ticker=t.into();x.date=format!("{y}-06-0{}",i+1);}r};
        // VIX RSI: India runs on India VIX (VIX India block); close-only CBOE VIX before 1992
        let r=mk("NIFTY 50","2018");let i=check(&Ctx::new(&r,&r,&[]),&definition("ststw_vix_rsi"),0,4,&Params::new()).unwrap();
        assert!(i.note.contains("VIX data required"),"{}",i.note); // VIX India block (24 Oct 2026): India VIX opens are real from 2015
        let r=mk("SPY","1991");assert!(check(&Ctx::new(&r,&r,&r),&definition("ststw_vix_rsi"),0,4,&Params::new()).unwrap().note.contains("close-only"));
        // S&P-down-days: benchmark close needed on every setup day; stale SPX opens refused
        let d=definition("afactor_spx_down");
        let r=mk("AAPL","2005");assert!(check(&Ctx::new(&r,&r,&[]),&d,1,4,&Params::new()).is_none());
        let short:Vec<_>=r[2..].to_vec();
        assert!(check(&Ctx::new(&r,&short,&[]),&d,1,4,&Params::new()).unwrap().note.contains("missing on"));
        let r=mk("SPX","2005");assert!(check(&Ctx::new(&r,&r,&[]),&d,1,4,&Params::new()).unwrap().note.contains("opening price"));
        let r=mk("SPX","2015");assert!(check(&Ctx::new(&r,&r,&[]),&d,1,4,&Params::new()).is_none());
    }
    #[test]
    fn real_underlying_prices_can_be_backtested() {
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);
        assert!(check(&ctx,&definition("f1a"),0,4,&Params::new()).is_none());
    }
    #[test]
    fn modeled_options_are_blocked_even_with_real_underlying_and_iv() {
        let r=rows();let mut ctx=Ctx::new(&r,&r,&[]);
        ctx.extra.insert("IV30".into(),vec![20.0;5]);
        for id in ["otvt_diz_short_strangle","otvt_cvr1_sell_puts","otvt_cvr1_buy_puts","otvt_sector_options_overpriced"] { // no chain loaded: needs data
            assert_eq!(check(&ctx,&definition(id),0,4,&Params::new()).unwrap().status,"needs_data");
            let mut def=definition(id);def.status=Status::Live;
            assert_eq!(check(&ctx,&def,0,4,&Params::new()).unwrap().status,"needs_data");
        }
    }
    #[test]
    fn option_rules_need_real_option_prices() {
        // options phase 2: no chain loaded -> data gap; an underlying-derived series cannot enable an option rule
        for &id in crate::options::RULES {
            let mut r=rows();
            if id=="rvsw_long_tail_put" || id.starts_with("tywew_") {for x in r.iter_mut(){x.ticker="SPY".into();}} // lane K6: gate-allowed on index ETFs only
            if id=="fotol_calendar_spread" || id.starts_with("elm98_") {for x in r.iter_mut(){x.ticker="NIFTY 50".into();}} // lane K2: gate-allowed on NIFTY 50 / NIFTYBANK only
            if id.starts_with("as51_opt") {let t=if crate::books::as51ts::BNF_IDS.contains(&id) {"NIFTYBANK"} else {"NIFTY 50"}; for x in r.iter_mut(){x.ticker=t.into();}} // lanes F2 / F4: gate-allowed on NIFTY 50 / NIFTYBANK only; no weekly store loaded here
            let mut ctx=Ctx::new(&r,&r,&[]);
            ctx.extra.insert("OPT_ATM_PUT.Close".into(),vec![10.0;5]);
            let e=check(&ctx,&definition(id),0,4,&Params::new()).unwrap();
            assert_eq!(e.status,"needs_data","{id}");
        }
    }
    #[test]
    fn external_series_are_checked_in_the_selected_window() {
        let r=rows();let mut ctx=Ctx::new(&r,&r,&[]);let mut def=definition("trin4");
        def.id="trin4_gap_sensitive_probe"; // trin4 itself is gap-tolerant (GAP_FIXED_WINDOW); the probe keeps the series-gap refusal under test
        ctx.extra.insert("TRIN".into(),vec![1.0,1.0,f64::NAN,f64::NAN,f64::NAN]);
        let e=check(&ctx,&def,2,4,&Params::new()).unwrap();
        assert_eq!(e.status,"needs_data");assert!(e.note.contains("2020-01-03"));
        assert!(check(&ctx,&def,0,1,&Params::new()).is_none());
    }
    #[test]
    fn reviewed_chande_rejects_legacy_cash_stops_and_keeps_ntt_held() {
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);
        for id in ["ch_bta2_ma_stack","ch_bta2_65sma_ravi"] {
            let def=definition(id);
            assert!(check(&ctx,&def,0,4,&Params::new()).is_none());
            let p=Params::from([("stop_pts".into(),4.)]);
            assert!(check(&ctx,&def,0,4,&p).unwrap().note.contains("Futures dollar stops"));
        }
        for id in ["ch_ntt_vidya_cmo","ch_ntt_to_buy"] { // R4 #306: ch_ntt_to_buy is US-only; the NSE twin runs on the Nifty indices since R4 #340 (lane N1)
            assert!(crate::instrument_policy::check(&definition(id),"NIFTY 50",false).is_some());
        }
        assert!(crate::instrument_policy::check(&definition("ch_ntt_to_buy"),"SPY",false).is_none());
        assert!(crate::instrument_policy::check(&definition("ch_ntt_to_buy_nse"),"NIFTY 50",false).is_none());
    }
    #[test]
    fn volume_is_required_on_each_day_and_prices_must_be_valid() {
        let mut r=rows();r[2].volume=None;let ctx=Ctx::new(&r,&r,&[]);
        let mut def=definition("f1a");def.needs_volume=true;
        assert!(check(&ctx,&def,0,4,&Params::new()).unwrap().note.contains("volume"));
        let mut r=rows();r[3].close=200.0;let ctx=Ctx::new(&r,&r,&[]);
        assert!(check(&ctx,&definition("f1a"),0,4,&Params::new()).unwrap().note.contains("OHLC"));
    }
    #[test]
    fn invalid_period_and_discretionary_rules_cannot_emit_results() {
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);
        assert!(check(&ctx,&definition("f1a"),4,4,&Params::new()).is_some());
        assert!(check(&ctx,&definition("f1a"),0,9,&Params::new()).is_some());
        assert!(check(&ctx,&definition("f1a"),9,10,&Params::new()).is_some());
        assert_eq!(check(&ctx,&definition("oiss_intraday_exit_variant"),0,4,&Params::new()).unwrap().status,"not_testable");
    }
    #[test]
    fn ehlers_exact_ids_require_real_valid_warmup_and_valid_platform_settings() {
        let mut r:Vec<Row>=(0..100).map(|i|Row{ticker:"AAPL".into(),date:format!("{i:05}"),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        for id in ["ehrs_sinetrend","ehrs_sinetrend_trend","ehrs_sinetrend_cp115","ehrs_sinetrend_cp115_trend","ehmd_mama"] {
            let ctx=Ctx::new(&r,&r,&[]);let d=definition(id);
            assert_eq!(check(&ctx,&d,50,99,&Params::new()).unwrap().status,"needs_data");
            assert!(check(&ctx,&d,65,99,&Params::new()).is_none());
            let bad=Params::from([("max_bars_back".into(),50.5)]);
            assert_eq!(check(&ctx,&d,60,99,&bad).unwrap().status,"not_testable");
        }
        for id in ["ehrs_sinetrend_cp115","ehrs_sinetrend_cp115_trend"] {
            let ctx=Ctx::new(&r,&r,&[]);let d=definition(id);
            assert_eq!(check(&ctx,&d,61,99,&Params::new()).unwrap().status,"needs_data");
            assert!(check(&ctx,&d,62,99,&Params::new()).is_none());
            assert_eq!(check(&ctx,&d,65,99,&Params::from([("max_bars_back".into(),50.)])).unwrap().status,"not_testable");
        }
        r[2].close=f64::NAN;let ctx=Ctx::new(&r,&r,&[]);
        assert!(check(&ctx,&definition("ehmd_mama"),60,99,&Params::new()).unwrap().note.contains("warmup"));
    }
    #[test]
    fn volatility_data_must_cover_the_period_and_its_internal_days() {
        let r=rows();let mut def=definition("f1a");def.needs_vix=true;
        let ctx=Ctx::new(&r,&r,&[]);
        assert!(check(&ctx,&def,0,4,&Params::new()).is_some());
        let ctx=Ctx::new(&r,&r,&r[2..]);
        assert!(check(&ctx,&def,0,4,&Params::new()).unwrap().note.contains("2020-01-03"));
        assert!(check(&ctx,&def,2,4,&Params::new()).is_none());
        let vix=vec![r[0].clone(),r[1].clone(),r[3].clone(),r[4].clone()];
        let ctx=Ctx::new(&r,&r,&vix);
        assert!(check(&ctx,&def,0,4,&Params::new()).unwrap().note.contains("2020-01-03"));
    }
    #[test]
    fn changing_volatility_source_requires_all_of_that_sources_prices() {
        let r=rows();let mut ctx=Ctx::new(&r,&r,&r);let def=definition("ptjmt_cvr1");
        let p=Params::from([("src".into(),1.0)]);
        assert!(check(&ctx,&def,0,4,&p).unwrap().note.contains("VXO_OHLC"));
        for name in ["VXO_OHLC.Open","VXO_OHLC.High","VXO_OHLC.Low","VXO_OHLC.Close"] {
            ctx.extra.insert(name.into(),vec![20.0;5]);
        }
        assert!(check(&ctx,&def,0,4,&p).is_none());
        ctx.extra.get_mut("VXO_OHLC.Open").unwrap()[3]=f64::NAN;
        assert!(check(&ctx,&def,0,4,&p).unwrap().note.contains("2020-01-04"));
    }
    #[test]
    fn empty_execution_events_are_distinct_from_missing_daily_source_bars() {
        let r=rows();let mut ctx=Ctx::new(&r,&r,&[]);let mut def=definition("f1a");
        def.needs_series=&["OPEN15_HIGH","LONG_FILLS"];
        ctx.extra.insert("OPEN15_HIGH".into(),vec![101.0;5]);
        ctx.extra.insert("LONG_FILLS".into(),vec![f64::NAN,100.0,f64::NAN,f64::NAN,f64::NAN]);
        assert!(check(&ctx,&def,0,4,&Params::new()).is_none());
        ctx.extra.get_mut("OPEN15_HIGH").unwrap()[2]=f64::NAN;
        assert!(check(&ctx,&def,0,4,&Params::new()).unwrap().note.contains("OPEN15_HIGH"));
        def.status=Status::NeedsData("stock universe");
        assert_eq!(check(&ctx,&def,0,4,&Params::new()).unwrap().status,"needs_data");
    }
}

#[cfg(test)]
mod kestner_next_readiness_tests {
    use super::*;
    fn rows()->Vec<crate::Row> {(0..112).map(|i|crate::Row{ticker:"AAPL".into(),date:format!("2000-{:02}-{:02}",1+i/28,1+i%28),open:100.,high:101.,low:99.,close:100.,volume:None}).collect()}
    #[test]
    fn next_profile_input_checks_retain_history_and_exact_settings() {
        let r=rows();let ctx=Ctx::new(&r,&[],&[]);
        for &id in books::lkqts::NEXT_CANDIDATE_IDS {
            let d=books::lkqts::catalogue().into_iter().find(|d|d.id==id).unwrap();
            assert!(check(&ctx,&d,100,110,&Params::new()).is_none(),"{id}");
            assert_eq!(check(&ctx,&d,100,110,&Params::from([("unknown".into(),0.)])).unwrap().status,"not_testable");
            let mut bad=r.clone();bad[1].date=bad[0].date.clone();let badctx=Ctx::new(&bad,&[],&[]);
            assert_eq!(check(&badctx,&d,100,110,&Params::new()).unwrap().status,"needs_data");
            let mut future=r.clone();future[111].close=f64::NAN;let futurectx=Ctx::new(&future,&[],&[]);
            assert!(check(&futurectx,&d,100,110,&Params::new()).is_none(),"unused future row {id}");
        }
    }
}

#[cfg(test)]
mod auto_start_tests {
    use super::*;
    use crate::Row;
    fn bars(ticker:&str,n:usize)->Vec<Row> {
        (0..n).map(|i|Row{ticker:ticker.into(),date:format!("{}-{:02}-{:02}",2012+i/300,(i%300)/25+1,i%25+1),open:100.,high:101.,low:99.,close:100.,volume:Some(1000.)}).collect()
    }
    #[test]
    fn a_begins_on_refusal_does_not_hide_the_reason_that_holds_from_every_start() { // R1 audit: labels only
        let r=bars("SPY",400);let ctx=Ctx::new(&r,&r,&[]);
        let begin="Required 1-minute bars begin on 2013-01-01. The selected period includes earlier days with no minute data.";
        let e=auto_start(&ctx,0,399,"2012-01-01",|f|Some(Issue{status:"needs_data",note:if f<50 {begin.into()} else {"fixed S&P points: runs on SPX only.".into()}})).unwrap_err();
        assert_eq!(e.note,"fixed S&P points: runs on SPX only.");
        // a refusal that is only a start problem keeps its own text
        let e2=auto_start(&ctx,0,399,"2012-01-01",|_|Some(Issue{status:"needs_data",note:begin.into()})).unwrap_err();
        assert_eq!(e2.note,begin);
        // an unrelated first refusal is never replaced
        let e3=auto_start(&ctx,0,399,"2012-01-01",|f|Some(Issue{status:"needs_data",note:if f<50 {"no usable range".into()} else {"other".into()}})).unwrap_err();
        assert_eq!(e3.note,"no usable range");
    }
    fn def(id:&str)->StrategyDef {crate::connors::catalogue().into_iter().find(|d|d.id==id).unwrap()}
    fn run(ctx:&Ctx,d:&StrategyDef,from:usize,to:usize,p:&Params)->Result<(usize,Option<String>),Issue> {
        auto_start(ctx,from,to,&ctx.r[from].date,|f|check(ctx,d,f,to,p))
    }
    /// The auto-started run is admitted at the shifted start and refused one bar earlier.
    fn shifted(ctx:&Ctx,d:&StrategyDef,to:usize,p:&Params,want:usize,why:&str) {
        assert!(check(ctx,d,0,to,p).is_some_and(|i|i.status=="needs_data"),"{} must be refused at 0",d.id);
        let (start,note)=run(ctx,d,0,to,p).unwrap();
        assert_eq!(start,want,"{}",d.id);
        assert!(check(ctx,d,start,to,p).is_none() && check(ctx,d,start-1,to,p).is_some());
        let note=note.unwrap();
        assert!(note.starts_with(&format!("Started {}:",ctx.r[want].date)) && note.contains(why) && note.contains(&format!("requested start {}",ctx.r[0].date)),"{note}");
        // an explicit later start is untouched
        assert_eq!(run(ctx,d,want+7,to,p).unwrap(),(want+7,None));
    }
    #[test]
    fn impulse_starts_after_weekly_warmup() {
        let r=bars("NIFTY 50",1000);let ctx=Ctx::new(&r,&r,&[]);
        let d=def(crate::books::elcim_account::ID);
        let st=crate::books::elcim_account::states(&ctx);
        let want=(0..1000).find(|&i|st.weekly_ready[i]&&st.ema13[i].is_finite()&&st.histogram[i].is_finite()).unwrap();
        shifted(&ctx,&d,999,&Params::new(),want,"weekly 26-week moving average");
        // the run itself accepts the shifted start and still refuses one bar earlier
        assert!(crate::books::elcim_account::run(&ctx,want,999,0.,&Params::new()).is_ok());
        assert!(crate::books::elcim_account::run(&ctx,want-1,999,0.,&Params::new()).unwrap_err().starts_with("needs_data"));
    }
    #[test]
    fn vix_start_and_inner_gap() {
        let r=bars("NIFTY 50",1000);let vix:Vec<Row>=r[300..].iter().cloned().map(|mut x|{x.ticker="INDIAVIX".into();x}).collect();
        let ctx=Ctx::new(&r,&r,&vix);
        shifted(&ctx,&def("vix4"),999,&Params::new(),300,"volatility-index data begins");
        let gap:Vec<Row>=vix.iter().enumerate().filter(|(i,_)|*i!=200).map(|(_,x)|x.clone()).collect();
        let ctx=Ctx::new(&r,&r,&gap);
        shifted(&ctx,&def("vix4"),999,&Params::new(),501,"missing on");
        // a start that would leave too short a window is still refused, with the reason
        let late:Vec<Row>=vix[650..].to_vec();let ctx=Ctx::new(&r,&r,&late);
        let e=run(&ctx,&def("vix4"),0,999,&Params::new()).unwrap_err();
        assert!(e.note.contains("would leave only 50 trading day(s)"),"{}",e.note);
        // no VIX at all: refused unchanged
        let ctx=Ctx::new(&r,&r,&[]);
        assert!(run(&ctx,&def("vix4"),0,999,&Params::new()).unwrap_err().note.starts_with("VIX data required"));
    }
    #[test]
    fn volume_start() {
        let mut r=bars("TEST",1000);for x in &mut r[..200] {x.volume=None;}
        let ctx=Ctx::new(&r,&r,&[]);
        shifted(&ctx,&def("tps_stocks"),999,&Params::new(),200,"volume");
    }
    #[test]
    fn real_open_start() {
        let r=bars("SPX",1000);let ctx=Ctx::new(&r,&r,&[]);
        shifted(&ctx,&def("jr_ambush"),999,&Params::new(),600,"real only from 2014-01-01"); // jr_zulu on SPX is withdrawn by #179
    }
    #[test]
    fn warmup_start() {
        let r=bars("RELIANCE",100);let ctx=Ctx::new(&r,&r,&[]);
        shifted(&ctx,&def("kfsc_dsm"),99,&Params::new(),12,"genuine preceding source observations");
    }
    #[test]
    fn non_data_refusals_are_not_shifted() {
        let r=bars("TEST",1000);let ctx=Ctx::new(&r,&r,&[]);
        let p=Params::from([("short_ma".into(),2.)]);
        assert_eq!(run(&ctx,&def("bllstr_vma_1_50_0"),0,999,&p).unwrap_err().status,"not_testable");
    }
}

#[cfg(test)]
mod vix_india_tests { // VIX India block (24 Oct 2026)
    use super::*;
    use crate::Row;
    fn def(id:&str)->StrategyDef {crate::connors::catalogue().into_iter().find(|d|d.id==id).unwrap()}
    fn bars(ticker:&str,n:usize)->Vec<Row> {
        (0..n).map(|i|Row{ticker:ticker.into(),date:format!("{}-{:02}-{:02}",2012+i/300,(i%300)/25+1,i%25+1),open:100.,high:110.,low:99.,close:100.+(i%7) as f64,volume:Some(1000.)}).collect()
    }
    #[test]
    fn vix_open_rules_start_after_the_last_missing_open_and_end_at_the_last_real_one() {
        let r=bars("NIFTY 50",700);
        // India VIX: no real open before bar 300, on bar 330 and on the last 5 bars (NaN, never the close)
        let v:Vec<Row>=r.iter().enumerate().map(|(i,x)|Row{ticker:"INDIA VIX".into(),date:x.date.clone(),open:if i<300||i==330||i>=695 {f64::NAN} else {20.+(i%5) as f64},high:26.,low:18.,close:19.+(i%6) as f64,volume:None}).collect();
        let mut ctx=Ctx::new(&r,&r,&v);
        ctx.extra.insert("VIX.Open".into(),v.iter().map(|x|x.open).collect());
        let (d,close_only,p)=(def("vixr_cvr1"),def("vixr_cvr2"),Params::new());
        assert!(reads_vix_open(&d) && !reads_vix_open(&close_only) && reads_vix_open(&def("otvt_cvr1_long")));
        let (end,note)=vix_open_end(&ctx,&d,699);
        assert_eq!(end,694);assert!(note.unwrap().starts_with(&format!("Ended {}:",r[694].date)));
        let (end,note)=auto_end(&ctx,&d,0,699,&p);
        assert_eq!(end,694);assert_eq!(note.unwrap(),format!("Ended {}: real India VIX opens (from 1-minute India VIX) end then. The requested end {} is later; no prices are filled or estimated.",r[694].date,r[699].date));
        assert_eq!(auto_end(&ctx,&d,0,690,&p),(690,None),"an end inside coverage is untouched");
        assert_eq!(check(&ctx,&d,0,end,&p).unwrap().status,"needs_data");
        let (start,note)=auto_start(&ctx,0,end,&r[0].date,|f|check(&ctx,&d,f,end,&p)).unwrap();
        assert_eq!(start,333,"two bars of open lookback after the bar-330 gap");assert!(note.unwrap().contains(&format!("The VIX open is missing on {}",r[330].date)));
        assert!(check(&ctx,&d,332,end,&p).is_some() && check(&ctx,&d,333,694,&p).is_none() && check(&ctx,&d,333,695,&p).is_some());
        // close-only VIX rules are untouched by the missing opens
        assert_eq!(vix_open_end(&ctx,&close_only,699),(699,None));assert!(check(&ctx,&close_only,0,699,&p).is_none());
        // CBOE VIX (US): no India rule; close-only bars before 1992 are refused for the STC IX VIX-open rules too
        let us:Vec<Row>=(0..300).map(|i|Row{ticker:"SPX".into(),date:format!("1991-{:02}-{:02}",i/25+1,i%25+1),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        let uv:Vec<Row>=us.iter().map(|x|Row{ticker:"CBOE VIX".into(),date:x.date.clone(),open:20.,high:20.,low:20.,close:20.,volume:None}).collect();
        let mut uc=Ctx::new(&us,&us,&uv);uc.extra.insert("VIX.Open".into(),uv.iter().map(|x|x.open).collect());
        assert!(vix_open_gap(&uc,&def("vix2"),0,299).unwrap().note.contains("close-only bars"));assert_eq!(vix_open_end(&uc,&def("vix2"),299),(299,None));
    }
    #[test]
    fn vix_rules_run_on_indian_and_us_instruments_except_held_ties() {
        use crate::instrument_policy::{check as pol,check_native,vix_india,VIX_INDIA_RULES};
        let all=crate::connors::catalogue();
        for (book,id) in VIX_INDIA_RULES { if crate::intraday_ep6::held_note(id,"SPY").is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
            let d=all.iter().find(|d|d.id==*id&&d.book==*book).unwrap_or_else(||panic!("{book}:{id}"));
            assert!(vix_india(d) && (d.needs_vix || !d.needs_series.is_empty()));
            let held_in=*id=="vixr_all"; // CVR 11 open on India (IN1, #347); vixr_all opened on the three indices by lane N1 (stocks held)
            for t in ["NIFTY 50","NIFTYBANK","SPX","SPY"] {assert!(pol(d,t,false).is_none(),"{id} {t}");}
            assert_eq!(check_native(d,"RELIANCE",&crate::baskets::NativeEvidence::india_test_fixture()).is_none(),!held_in,"{id}");
            assert!(check_native(d,"AAPL",&crate::baskets::NativeEvidence::us_test_fixture()).is_none(),"{id}");
            assert_eq!(crate::instrument_policy::open_instrument_label(d),Some(crate::instrument_policy::VIX_INDIA_LABEL));
        }
        assert!(pol(all.iter().find(|d|d.id=="vixr_cvr11").unwrap(),"NIFTY 50",false).is_none());assert!(pol(all.iter().find(|d|d.id=="vixr_all").unwrap(),"NIFTY 50",false).is_none());
    }
}

#[cfg(test)]
mod auto_end_tests { // auto-end (24 Oct 2026): data that ends before the requested end
    use super::*;
    use crate::Row;
    fn def(id:&str)->StrategyDef {crate::connors::catalogue().into_iter().find(|d|d.id==id).unwrap()}
    fn bars(ticker:&str,n:usize)->Vec<Row> {
        (0..n).map(|i|Row{ticker:ticker.into(),date:format!("{}-{:02}-{:02}",2012+i/300,(i%300)/25+1,i%25+1),open:100.,high:110.,low:99.,close:100.+(i%7) as f64,volume:Some(1000.)}).collect()
    }
    /// Day-index files covering r[a..=b] (only the index decides first/last coverage).
    fn dir(tag:&str,r:&[Row],a:usize,b:usize,files:&[&str])->String {
        let d=std::env::temp_dir().join(format!("auto-end-{tag}-{}",std::process::id()));std::fs::create_dir_all(&d).unwrap();
        let idx:String=std::iter::once("Date,offset,bytes\n".to_string()).chain(r[a..=b].iter().map(|x|format!("{},0,0\n",x.date))).collect();
        for f in files {std::fs::write(d.join(f),if f.ends_with("idx.csv") {idx.as_str()} else {"Date,Expiry,PC,Strike,Bid,Ask\n"}).unwrap();}
        d.to_str().unwrap().into()
    }
    #[test]
    fn option_prices_end_moves_the_end_and_leaves_inside_ends_alone() {
        let r=bars("SPY",400);let p=Params::new();let d=def("mahrs_covered_calls");
        let ch=crate::options::Chain::load(&dir("opt",&r,0,349,&["SPY.opt.csv","SPY.optidx.csv"]),"SPY").unwrap();
        let mut ctx=Ctx::new(&r,&r,&[]);ctx.options=Some(Box::leak(Box::new(ch)));
        assert!(check(&ctx,&d,0,399,&p).unwrap().note.contains("Option prices for this instrument end on"));
        let (end,note)=auto_end(&ctx,&d,0,399,&p);
        assert_eq!(end,349);assert_eq!(note.unwrap(),format!("Ended {}: option prices for SPY end then. The requested end {} is later; no prices are filled or estimated.",r[349].date,r[399].date));
        assert!(check(&ctx,&d,0,end,&p).map_or(true,|i|!i.note.contains("end on")));
        assert_eq!(auto_end(&ctx,&d,0,300,&p),(300,None));
        assert_eq!(auto_end(&ctx,&d,360,399,&p),(399,None),"a period wholly after the data is refused by check, not shortened");
        assert_eq!(auto_end(&ctx,&def("vixr_cvr2"),0,399,&p),(399,None),"rules that read no options are untouched");
    }
    #[test]
    fn minute_bars_end_combines_with_auto_start() {
        let r=bars("SPY",400);let p=Params::new();let d=def("ss_momentum_pinball");
        let m=crate::intraday::Minutes::load(&dir("m1",&r,100,379,&["SPY.m1idx.csv"]),"SPY").unwrap();
        let mut ctx=Ctx::new(&r,&r,&[]);ctx.minutes=Some(Box::leak(Box::new(m)));
        assert!(check(&ctx,&d,0,399,&p).is_some());
        let (end,note)=auto_end(&ctx,&d,0,399,&p);
        assert_eq!(end,379);assert!(note.unwrap().starts_with(&format!("Ended {}: 1-minute bars for SPY end then.",r[379].date)));
        let (start,note)=auto_start(&ctx,0,end,&r[0].date,|f|check(&ctx,&d,f,end,&p)).unwrap();
        assert_eq!(start,100);assert!(note.unwrap().starts_with(&format!("Started {}: Required 1-minute bars begin on {}",r[100].date,r[100].date)));
        assert!(check(&ctx,&d,start,end,&p).is_none());
        assert_eq!(auto_end(&ctx,&d,0,399,&Params::from([("path".into(),0.)])),(399,None),"the daily path reads no minutes");
    }
    /// R4 #989: a run ends with the minutes it reads: futures readers with FUT1 (longer or shorter than cash), others with cash.
    #[test]
    fn futures_minute_cards_end_with_the_futures_file() {
        let r=bars("NIFTY 50",400);let p=Params::new();
        let load=|d:String|&*Box::leak(Box::new(crate::intraday::Minutes::load(&d,"NIFTY 50").unwrap()));
        for (cash,fut) in [(300,379),(379,300)] {
            let mut ctx=Ctx::new(&r,&r,&[]);
            ctx.minutes=Some(load(dir(&format!("c989-{cash}"),&r,0,cash,&["NIFTY_50.m1idx.csv"])));
            ctx.fut=Some(load(dir(&format!("f989-{fut}"),&r,100,fut,&["NIFTY_50.m1idx.csv"])));
            for id in ["adtfl_orb5","slct_ct_formula"] { // own reader, #416 wrapper
                let (end,note)=auto_end(&ctx,&def(id),0,399,&p);
                assert_eq!(end,fut,"{id}");assert!(note.unwrap().contains("1-minute futures bars for NIFTY 50 end then"));
                let (start,note)=auto_start(&ctx,0,end,&r[0].date,|f|check(&ctx,&def(id),f,end,&p)).unwrap();
                assert_eq!(start,100,"{id}");assert!(note.unwrap().contains("1-minute futures bars for NIFTY 50 begin on"),"{id}");
            }
            assert_eq!(auto_end(&ctx,&def("ss_momentum_pinball"),0,399,&p).0,cash);
        }
    }
    #[test]
    fn volume_end_moves_the_end_for_volume_rules_only() {
        let mut r=bars("SPX",400);for x in &mut r[380..] {x.volume=None;}
        let ctx=Ctx::new(&r,&r,&[]);let p=Params::new();
        let d=crate::connors::catalogue().into_iter().find(|d|d.needs_volume).unwrap();
        assert!(check(&ctx,&d,0,399,&p).is_some_and(|i|i.note.contains("volume")));
        let (end,note)=auto_end(&ctx,&d,0,399,&p);
        assert_eq!(end,379);assert!(note.unwrap().starts_with(&format!("Ended {}: daily volume figures for SPX end then.",r[379].date)));
        assert!(check(&ctx,&d,0,end,&p).map_or(true,|i|!i.note.contains("Required volume")));
        assert_eq!(auto_end(&ctx,&def("vixr_cvr2"),0,399,&p),(399,None));
    }
}

#[cfg(test)]
mod star_candidate_readiness_tests {
    use super::*;
    fn rows(ticker:&str)->Vec<crate::Row> {
        (0..45).map(|i|crate::Row {ticker:ticker.into(),date:format!("2020-{:02}-{:02}",i/25+1,i%25+1),open:100.,high:101.,low:99.,close:100.,volume:None}).collect()
    }
    #[test]
    fn scope_warmup_and_inputs_are_checked_without_admitting_other_symbols() {
        let d=books::bstar_candidate::catalogue().into_iter().next().unwrap();
        for ticker in ["NIFTY 50","SPY"] {
            let r=rows(ticker);let x=Ctx::new(&r,&r,&[]);
            assert_eq!(check(&x,&d,34,44,&Params::new()).unwrap().status,"needs_data");
            assert!(check(&x,&d,35,44,&Params::new()).is_none());
            assert_eq!(check(&x,&d,35,44,&Params::from([("side".into(),1.)])).unwrap().status,"not_testable");
        }
        for ticker in ["SPX","NIFTYBANK","RELIANCE"] {
            let r=rows(ticker);let x=Ctx::new(&r,&r,&[]);
            assert_eq!(check(&x,&d,35,44,&Params::new()).unwrap().status,"not_testable");
        }
        let r=rows("NIFTY 50");let mut x=Ctx::new(&r,&r,&[]);x.native_market=Some(crate::baskets::Market::India);
        assert_eq!(check(&x,&d,35,44,&Params::new()).unwrap().status,"not_testable");
        let mut r=rows("NIFTY 50");r[5].date=r[4].date.clone();let x=Ctx::new(&r,&r,&[]);
        assert_eq!(check(&x,&d,35,44,&Params::new()).unwrap().status,"needs_data");
        let mut r=rows("SPY");r[5].close=f64::NAN;let x=Ctx::new(&r,&r,&[]);
        assert_eq!(check(&x,&d,35,44,&Params::new()).unwrap().status,"needs_data");
    }
}

#[cfg(test)]
mod window_only_dates_tests {
    use super::*;
    #[test]
    fn window_only_run_starts_and_ends_with_the_held_minutes() {
        let dir=std::env::temp_dir().join(format!("r4995{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SPY.m1idx.csv"),"Date,offset,bytes\n2000-01-05,0,0\n2000-01-06,0,0\n").unwrap();
        let m:&'static crate::intraday::Minutes=Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(),"SPY").unwrap()));
        let rows:Vec<crate::Row>=(3..=7).map(|d|crate::Row{ticker:"SPY".into(),date:format!("2000-01-{d:02}"),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        let mut ctx=Ctx::new(&rows,&rows,&[]);ctx.minutes=Some(m);
        let def=crate::connors::catalogue().into_iter().find(|d|d.id=="cov_turtle_s1").unwrap();
        let mut p=Params::new();
        assert_eq!(minute_window(&ctx,&def,&p),Some(("2000-01-05","2000-01-06","")));
        assert_eq!(auto_end(&ctx,&def,2,4,&p).0,3);
        p.insert("order".into(),0.);
        assert_eq!(minute_window(&ctx,&def,&p),None);
    }
    #[test]
    fn late_start_cards_show_only_the_traded_period() {
        let mk=|t:&str|["2010-12-30","2010-12-31","2011-01-03","2011-01-04","2011-01-05"].map(|d|crate::Row {ticker:t.into(),date:d.into(),open:100.,high:101.,low:99.,close:100.,volume:None});
        let (nse,spx)=(mk("NIFTY 50"),mk("SPX"));
        for (id,book) in [("bab80_shortterm",books::bab80::catalogue()),("bab80_novapr_stop5k",books::bab80::catalogue()),("ch_bta2_65sma_ravi_x14",books::chbta2::catalogue())] {
            let d=book.into_iter().find(|d|d.id==id).unwrap();
            let p=Params::new();
            let ctx=Ctx::new(&nse,&nse,&[]);
            let (start,note)=auto_start(&ctx,0,4,&nse[0].date,|f|check(&ctx,&d,f,4,&p)).unwrap();
            assert_eq!(start,2,"{id}");assert!(note.unwrap().contains("usable only from 2011-01-01"),"{id}");
            let ctx=Ctx::new(&spx,&spx,&[]);
            assert!(check(&ctx,&d,0,4,&p).is_none_or(|i|!i.note.contains("usable only from")),"{id}");
        }
    }
}

#[cfg(test)]
mod monthly_series_tests {
    use super::*;
    #[test]
    fn a_missing_month_refuses_and_the_run_ends_a_month_after_the_last_value() {
        let m:BTreeMap<String,f64>=["2020-01-31","2020-02-29","2020-04-30"].iter().map(|d|(d.to_string(),1.0)).collect();
        assert!(monthly_issue("X",&m,"2020-01-15","2020-02-28").is_none());
        assert!(monthly_issue("X",&m,"2020-02-01","2020-05-29").unwrap().contains("no value for 2020-03"));
        assert!(monthly_issue("X",&m,"2020-04-01","2020-05-29").is_none());
        assert!(monthly_issue("X",&m,"2020-04-01","2020-06-01").unwrap().contains("ends in 2020-04"));
        assert!(monthly_issue("X",&m,"2019-12-31","2020-02-28").unwrap().contains("begins on 2020-01-01"));
        assert_eq!(monthly_end(&m).unwrap(),"2020-05-31");
    }
    #[test]
    fn only_the_named_cards_leave_the_daily_check() {
        let rows:Vec<crate::Row>=(1..29).map(|i|crate::Row {ticker:"SPY".into(),date:format!("2020-01-{i:02}"),open:100.,high:101.,low:99.,close:100.,volume:None}).collect();
        let mut ctx=Ctx::new(&rows,&rows,&[]);
        let mut monthly=vec![f64::NAN;28];monthly[27]=1.0;
        ctx.extra.insert("BAA_M".into(),monthly);ctx.extra.insert("DGS10".into(),vec![1.0;28]);
        let def=books::mptae::catalogue().into_iter().find(|d|d.id=="mptae_govt_baa").unwrap();
        // no FULL series in tests: the monthly path says so
        assert!(check(&ctx,&def,0,27,&Params::new()).unwrap().note.contains("monthly series BAA_M has no data"));
        let other=StrategyDef{id:"other_card",..def.clone()};
        assert!(check(&ctx,&other,0,27,&Params::new()).unwrap().note.contains("BAA_M is missing on 27 trading day"));
    }
}
